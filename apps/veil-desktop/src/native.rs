//! HWNDs and rendering resources stay on the message thread
#![allow(unsafe_op_in_unsafe_fn)]
use super::recovery::{Action, Journal};
use super::{actions::*, data::*, paint::Canvas};
use std::{
    cell::RefCell,
    ptr::{null, null_mut},
    sync::mpsc,
    time::Instant,
};
use veil_core::{Snapshot, ValueState, comparison::*};
use veil_platform::{Report, collect};
use windows_sys::{
    Win32::{
        Foundation::*,
        Globalization::GetUserDefaultUILanguage,
        Graphics::{Dwm::*, Gdi::*},
        System::{LibraryLoader::GetModuleHandleW, Registry::*, SystemInformation::GetLocalTime},
        UI::{Controls::*, HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
    },
    core::w,
};
const UPDATE: u32 = WM_APP + 1;
const DONE: u32 = WM_APP + 2;
const CELL: u32 = WM_APP + 4;
const CLICK: u32 = WM_APP + 3;
const TABLE: usize = 10;
const SEARCH: usize = 11;
const FIND: usize = 52;
const PANEL: usize = 12;
const PREPARE: usize = 50;
const CHANGE: usize = 17;
const APPLY: usize = 18;
const RESTORE: usize = 19;
const CLEAR: usize = 51;
const INSPECT: usize = 49;
const INSTALL: usize = 20;
const REMOVE: usize = 21;
const PREFS: [*const u16; 3] = [w!("Language"), w!("Appearance"), w!("Motion")];
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
fn bgr(c: u32) -> u32 {
    c.swap_bytes() >> 8
}
fn tr(zh: bool, s: &str) -> &str {
    s.split_once('|').map_or(s, |(a, b)| if zh { a } else { b })
}
struct Capture {
    snapshot: Snapshot,
    system: Readings,
    cues: ValueState,
    managed: Option<Journal>,
}
struct Outcome {
    plan: Option<ChangePlan>,
    capture: Option<Capture>,
    installed: Option<bool>,
    error: Option<String>,
}
fn work(id: usize, confirmed: Option<ChangePlan>) -> Outcome {
    let mut plan = None;
    use windows::Win32::System::Com::*;
    let init = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
    let mut installed = None;
    let mut capture = None;
    let error = match id {
        INSPECT => shortcut(None).map(|v| installed = Some(v)),
        PREPARE => prepare_change().map(|p| plan = Some(p)),
        CHANGE => confirmed
            .ok_or_else(|| "No confirmed change".into())
            .and_then(change),
        INSTALL | REMOVE => shortcut(Some(id == INSTALL)).map(|v| installed = Some(v)),
        APPLY => adjust(Action::Enable),
        RESTORE => adjust(Action::Restore),
        CLEAR => adjust(Action::Clear),
        _ => Ok(()),
    }
    .err()
    .map(|e| e.to_string());
    if id == 0 || error.is_some() && matches!(id, INSTALL | REMOVE) {
        installed = shortcut(None).ok()
    }
    if matches!(id, 0 | 13 | 14 | APPLY | RESTORE | CLEAR) {
        let (sender, receiver) = mpsc::channel();
        std::thread::spawn(move || {
            system_info(sender);
        });
        capture = collect(Report::Doctor).map(|snapshot| Capture {
            snapshot,
            system: {
                let mut values = std::array::from_fn(|_| ValueState::Failed);
                let deadline = Instant::now() + std::time::Duration::from_secs(5);
                while let Ok(partial) =
                    receiver.recv_timeout(deadline.saturating_duration_since(Instant::now()))
                {
                    values = partial
                }
                values
            },
            cues: cues()
                .map(|v| ValueState::Present(v.to_string()))
                .unwrap_or(ValueState::Failed),
            managed: journal().ok(),
        });
    }
    if init.is_ok() {
        unsafe { CoUninitialize() }
    }
    Outcome {
        plan,
        capture,
        installed,
        error,
    }
}
#[derive(Default)]
struct App {
    benchmark: bool,
    force_warp: bool,
    hwnd: HWND,
    page: usize,
    group: usize,
    query: String,
    filter: bool,
    expanded: Vec<String>,
    modules: Vec<Module>,
    rows: Vec<Row>,
    prefs: [usize; 3],
    zh: bool,
    dark: bool,
    hc: bool,
    fg: u32,
    bg: u32,
    sub: u32,
    scale: f32,
    installed: Option<bool>,
    managed: Option<Journal>,
    last: String,
    build: String,
    pending: Option<(usize, mpsc::Receiver<Outcome>)>,
    notice: String,
    detail: String,
    canvas: Option<Canvas>,
    labels: Vec<(i32, i32, i32, u32, String)>,
    font: HFONT,
    images: HIMAGELIST,
    start: Option<Instant>,
    column: usize,
    table_width: i32,
    reset_selection: bool,
    checks: Vec<Vec<Check>>,
    counts: [usize; 4],
}
thread_local! {static STATE:RefCell<App>=RefCell::new(App::default());}
impl App {
    fn px(&self, n: i32) -> i32 {
        (n as f32 * self.scale).round() as i32
    }
    fn dip(&self, n: i32) -> i32 {
        (n as f32 / self.scale).round() as i32
    }
    fn tint(&self, s: Check) -> u32 {
        if self.hc {
            return self.fg;
        }
        match (s, self.dark) {
            (Check::Match, true) => 0x65c69a,
            (Check::Match, false) => 0x146844,
            (Check::Mismatch, true) => 0xf07878,
            (Check::Mismatch, false) => 0xb42130,
            (Check::Incomplete, true) => 0xd4a65a,
            (Check::Incomplete, false) => 0x895300,
            (Check::Unsupported | Check::Unread, _) => self.sub,
            _ => self.fg,
        }
    }
    unsafe fn theme(&mut self) {
        self.scale = GetDpiForWindow(self.hwnd) as f32 / 96.;
        self.zh = match self.prefs[0] {
            1 => true,
            2 => false,
            _ => matches!(GetUserDefaultUILanguage(), 0x804 | 0x1004),
        };
        let mut hc = HIGHCONTRASTW {
            cbSize: size_of::<HIGHCONTRASTW>() as u32,
            ..Default::default()
        };
        SystemParametersInfoW(
            SPI_GETHIGHCONTRAST,
            hc.cbSize,
            (&mut hc as *mut HIGHCONTRASTW).cast(),
            0,
        );
        self.hc = hc.dwFlags & HCF_HIGHCONTRASTON != 0;
        let mut light = 1u32;
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            w!("AppsUseLightTheme"),
            RRF_RT_REG_DWORD,
            null_mut(),
            (&mut light as *mut u32).cast(),
            &mut 4,
        );
        self.dark = !self.hc && matches!((self.prefs[1], light), (2, _) | (0, 0));
        (self.bg, self.fg, self.sub) = if self.hc {
            (
                bgr(GetSysColor(COLOR_WINDOW)),
                bgr(GetSysColor(COLOR_WINDOWTEXT)),
                bgr(GetSysColor(COLOR_WINDOWTEXT)),
            )
        } else if self.dark {
            (0x111113, 0xeeeef0, 0xa1a1aa)
        } else {
            (0xfafafb, 0x19191d, 0x56565f)
        };
        DwmSetWindowAttribute(
            self.hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
            (&i32::from(self.dark) as *const i32).cast(),
            4,
        );
        let old = self.font;
        self.font = CreateFontW(
            -self.px(14),
            0,
            0,
            0,
            400,
            0,
            0,
            0,
            1,
            0,
            0,
            5,
            0,
            if self.zh {
                w!("Microsoft YaHei UI")
            } else {
                w!("Segoe UI Variable")
            },
        );
        for id in 1..64 {
            let h = self.child(id);
            if !h.is_null() {
                SendMessageW(h, WM_SETFONT, self.font as usize, 1);
            }
        }
        if !old.is_null() {
            DeleteObject(old);
        }
        let old_images = self.images;
        self.images = ImageList_Create(1, self.px(36), ILC_COLOR32, 1, 1);
        SendMessageW(
            self.child(TABLE),
            LVM_SETIMAGELIST,
            LVSIL_SMALL as usize,
            self.images,
        );
        if old_images != 0 {
            ImageList_Destroy(old_images);
        }
        let mut motion = 1i32;
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            (&mut motion as *mut i32).cast(),
            0,
        );
        if self.hc || self.prefs[2] == 2 || motion == 0 {
            self.start = None
        }
        self.canvas = None;
    }
    unsafe fn child(&self, id: usize) -> HWND {
        GetDlgItem(self.hwnd, id as i32)
    }
    unsafe fn place(&self, id: usize, x: i32, y: i32, width: i32, height: i32) {
        SetWindowPos(
            self.child(id),
            null_mut(),
            self.px(x),
            self.px(y),
            self.px(width.max(1)),
            self.px(height.max(1)),
            SWP_NOZORDER | SWP_SHOWWINDOW | SWP_NOACTIVATE,
        );
    }
    unsafe fn button(&self, id: usize, x: i32, y: i32, width: i32, s: &str, enabled: bool) {
        let h = self.child(id);
        SetWindowTextW(h, wide(tr(self.zh, s)).as_ptr());
        EnableWindow(h, enabled.into());
        self.place(id, x, y, width, 32);
    }
    fn text(&mut self, x: i32, y: i32, size: i32, c: u32, s: &str) {
        self.labels.push((x, y, size, c, tr(self.zh, s).into()))
    }
    unsafe fn start(&mut self, id: usize, confirmed: Option<ChangePlan>) {
        if self.pending.is_some() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        let hwnd = self.hwnd as usize;
        self.pending = Some((id, rx));
        self.notice = tr(
            self.zh,
            match id {
                CHANGE => "正在换面纱…|Changing veil…",
                INSTALL => "正在安装…|Installing…",
                REMOVE => "正在卸载…|Uninstalling…",
                14 | INSPECT => "正在检查…|Checking…",
                APPLY => "正在调整…|Adjusting…",
                RESTORE | CLEAR => "正在恢复…|Restoring…",
                _ => "正在读取…|Reading…",
            },
        )
        .into();
        std::thread::spawn(move || {
            let _ = tx.send(work(id, confirmed));
            PostMessageW(hwnd as HWND, DONE, 0, 0);
        });
    }
    unsafe fn finish(&mut self) {
        let Some((id, rx)) = self.pending.take() else {
            return;
        };
        let Ok(result) = rx.try_recv() else {
            self.notice = tr(self.zh, "操作失败，请重试|Operation failed. Try again").into();
            return;
        };
        if let Some(plan) = result.plan {
            self.notice.clear();
            if self.page == 0 && self.confirm(CHANGE) {
                self.detail.clear();
                self.start(CHANGE, Some(plan));
            }
            return;
        }
        if matches!(id, 0 | INSTALL | REMOVE | INSPECT) {
            self.installed = result.installed
        }
        if let Some(c) = result.capture {
            self.managed = c.managed;
            self.build = c
                .snapshot
                .platform_build
                .map_or_else(|| "—".into(), |v| v.to_string());
            let current = modules(
                c.snapshot,
                c.system,
                c.cues,
                self.managed == Some(Journal::Applied),
                &self.modules,
            );
            self.group = refreshed_group(&self.modules, self.group, &current);
            self.modules = current;
            self.reset_selection = true;
            self.counts = [0; 4];
            self.checks = self
                .modules
                .iter()
                .map(|m| {
                    m.fields
                        .iter()
                        .map(|f| {
                            let check = f.summary();
                            if f.configured.is_some() {
                                let n = match check {
                                    Check::Match => 1,
                                    Check::Mismatch => 2,
                                    Check::Incomplete => 3,
                                    _ => 0,
                                };
                                if n != 0 {
                                    self.counts[n] += 1;
                                    self.counts[0] += 1
                                }
                            }
                            check
                        })
                        .collect()
                })
                .collect();
            let mut t = SYSTEMTIME::default();
            GetLocalTime(&mut t);
            self.last = format!("{:02}:{:02}:{:02}", t.wHour, t.wMinute, t.wSecond);
            self.detail.clear();
        }
        if let Some(e) = result.error {
            if id == CHANGE && matches!(e.as_str(), "Conflict" | "NotFound") {
                self.detail = e;
                self.notice = tr(
                    self.zh,
                    "配置已变更，请重新确认|Configuration changed. Confirm again",
                )
                .into();
                return;
            }
            self.detail = e;
            self.notice = tr(
                self.zh,
                "操作失败，请检查权限和当前状态|Operation failed. Check access and current state",
            )
            .into()
        } else {
            self.notice = tr(
                self.zh,
                match id {
                    CHANGE => "换面纱完成|Veil changed",
                    INSTALL => "已安装|Installed",
                    REMOVE => "已卸载|Uninstalled",
                    APPLY => "已重新检查调整结果|Adjustments checked",
                    CLEAR => "已清除恢复记录|Recovery record cleared",
                    RESTORE => "已恢复|Restored",
                    14 | INSPECT => "检查完成|Check complete",
                    _ => "",
                },
            )
            .into()
        }
    }
    unsafe fn layout(&mut self) {
        let mut rc = RECT::default();
        GetClientRect(self.hwnd, &mut rc);
        let (w, h) = (self.dip(rc.right), self.dip(rc.bottom));
        if w < 500 || h < 300 {
            return;
        }
        let zh = self.zh;
        let free = !self.benchmark && self.pending.is_none();
        let supported = self.build.parse::<u32>().is_ok_and(|build| build >= 22631);
        let state = match self.installed {
            None => "状态未知|Unknown",
            Some(true) => "已安装|Installed",
            Some(false) => "未安装|Not Installed",
        };
        self.labels.clear();
        let focus = GetFocus();
        for id in 1..64 {
            let child = self.child(id);
            if !child.is_null() {
                ShowWindow(child, SW_HIDE);
            }
        }
        for (i, (x, s)) in [
            (24, "概览|Overview"),
            (144, "详细信息|Details"),
            (264, "系统调整|Adjustments"),
            (w - 136, "设置|Settings"),
        ]
        .into_iter()
        .enumerate()
        {
            self.button(i + 1, x, 12, 112, s, true);
        }
        let counts = self.counts;
        self.rows.clear();
        let action = self.adjustment();
        for (i, m) in self.modules.iter().enumerate() {
            for (f, &check) in m.fields.iter().zip(&self.checks[i]) {
                let show = match self.page {
                    0 => matches!(
                        f.id.as_str(),
                        "windows.build"
                            | "cpu.logical_active"
                            | "memory.installed_kib"
                            | "firmware.type"
                            | "storage.logical_drives"
                            | "keyboard.cues"
                    ),
                    1 => {
                        (self.group == 0 || self.group == i + 1)
                            && (!self.filter || check == Check::Mismatch)
                            && matches(f, &self.query)
                    }
                    2 => {
                        matches!(m.name, "安全与功能|Security")
                            || f.id == "windows.version"
                            || f.id.starts_with("sleep.")
                            || f.id == "keyboard.cues"
                            || f.id == "cpu.firmware_virtualization_reported"
                    }
                    _ => false,
                };
                if show {
                    self.rows.extend(rows(
                        f,
                        check,
                        self.page == 1,
                        self.expanded.contains(&f.id),
                        zh,
                    ))
                }
            }
        }
        let mut x = 24;
        let mut y = 180;
        match self.page {
            0 => {
                self.text(104, 72, 26, self.fg, "V E I L");
                self.text(104, 112, 13, self.sub, state);
                for (i, s) in [
                    "已检查|Checked",
                    "一致|Match",
                    "不一致|Mismatch",
                    "读取失败|Read Failed",
                ]
                .iter()
                .enumerate()
                {
                    let left = w - 468 + i as i32 * 112;
                    self.text(
                        left,
                        72,
                        27,
                        [
                            self.fg,
                            self.tint(Check::Match),
                            self.tint(Check::Mismatch),
                            self.tint(Check::Incomplete),
                        ][i],
                        &counts[i].to_string(),
                    );
                    self.text(left, 112, 12, self.sub, s);
                }
                self.text(24, 150, 15, self.fg, "关键数据|Key Information");
                self.button(13, w - 272, 144, 120, "重新读取|Read Again", free);
                self.button(15, w - 144, 144, 120, "查看全部 ›|View all ›", true);
                self.button(CHANGE, w - 152, h - 48, 128, "换面纱|Change Veil", free);
                self.text(
                    24,
                    h - 40,
                    12,
                    self.sub,
                    &format!(
                        "Windows  ·  {}  ·  x64      {}  {}",
                        self.build,
                        tr(zh, "最近读取|Last read"),
                        self.last
                    ),
                );
            }
            1 => {
                x = 200;
                y = 148;
                let total: usize = self.modules.iter().map(|m| m.fields.len()).sum();
                for i in 0..=self.modules.len() {
                    let (s, n) = if i == 0 {
                        ("全部|All", total)
                    } else {
                        let m = &self.modules[i - 1];
                        (m.name, m.fields.len())
                    };
                    self.button(
                        32 + i,
                        24,
                        72 + i as i32 * 40,
                        152,
                        &format!("{}    {n}", tr(zh, s)),
                        i != self.group,
                    );
                }
                self.text(
                    x,
                    70,
                    24,
                    self.fg,
                    if self.group == 0 {
                        "全部信息|All information"
                    } else {
                        self.modules[self.group - 1].name
                    },
                );
                self.place(SEARCH, w - 400, 68, 248, 32);
                SendMessageW(
                    self.child(SEARCH),
                    EM_SETCUEBANNER,
                    1,
                    wide(tr(zh, "搜索信息|Search information")).as_ptr() as isize,
                );
                self.button(13, w - 144, 68, 120, "重新读取|Read Again", free);
                self.button(
                    16,
                    x,
                    108,
                    188,
                    if self.filter {
                        "☑ 仅显示不一致项|☑ Mismatches only"
                    } else {
                        "☐ 仅显示不一致项|☐ Mismatches only"
                    },
                    true,
                );
                self.button(
                    22,
                    w - 296,
                    108,
                    116,
                    "复制数据|Copy data",
                    !self.rows.is_empty(),
                );
                self.button(
                    23,
                    w - 172,
                    108,
                    148,
                    "导出报告|Export Report",
                    !self.rows.is_empty(),
                );
            }
            2 => {
                self.text(24, 68, 24, self.fg, "系统调整|Adjustments");
                self.text(
                    24,
                    112,
                    14,
                    self.sub,
                    &format!(
                        "Windows  ·  Build {}  ·  x64    {}",
                        self.build,
                        if supported {
                            ""
                        } else {
                            tr(
                                zh,
                                "需要 Windows 11 23H2 或更高版本|Requires Windows 11 23H2+",
                            )
                        }
                    ),
                );
                self.button(14, w - 336, 68, 132, "重新检查|Check Again", free);
                self.button(
                    APPLY,
                    w - 196,
                    68,
                    172,
                    "一键调整|Apply Adjustments",
                    free && supported && action == Some(Action::Enable),
                );
                self.button(
                    RESTORE,
                    w - 196,
                    108,
                    172,
                    if action == Some(Action::Clear) {
                        "清除恢复记录|Clear recovery record"
                    } else {
                        "恢复快捷键设置|Restore underlines"
                    },
                    free && matches!(action, Some(Action::Restore | Action::Clear)),
                );
                let recovery = match self.managed {
                    Some(Journal::Applying | Journal::Restoring) => {
                        "操作中断，请检查设置并恢复|Interrupted. Check the setting and restore"
                    }
                    Some(Journal::Applied) => {
                        "已保存快捷键下划线的原始设置|Original underline preference saved"
                    }
                    None => {
                        "恢复记录不可用，请检查权限|Recovery record unavailable. Check permissions"
                    }
                    _ => "",
                };
                self.text(24, 140, 12, self.sub, recovery);
                y = 168;
            }
            _ => {
                self.text(24, 64, 24, self.fg, "设置|Settings");
                self.text(24, 110, 15, self.fg, "安装管理|Installation");
                self.text(
                    24,
                    142,
                    14,
                    self.sub,
                    &format!(
                        "{}    ·    {}",
                        tr(zh, "开始菜单快捷方式|Start menu shortcut"),
                        tr(zh, state)
                    ),
                );
                self.button(INSPECT, w - 408, 128, 136, "重新检查|Check Again", free);
                self.button(
                    INSTALL,
                    w - 264,
                    128,
                    116,
                    "安装|Install",
                    free && self.installed == Some(false),
                );
                self.button(
                    REMOVE,
                    w - 140,
                    128,
                    116,
                    "卸载|Uninstall",
                    free && self.installed == Some(true),
                );
                self.text(24, 188, 15, self.fg, "常规|General");
                for (i, (s, a, b)) in [
                    ("语言|Language", "简体中文", "English"),
                    ("外观|Appearance", "浅色|Light", "深色|Dark"),
                    ("界面动效|Motion", "开启|On", "关闭|Off"),
                ]
                .iter()
                .enumerate()
                {
                    let top = 218 + 44 * i as i32;
                    self.text(24, top + 6, 14, self.fg, s);
                    self.button(
                        24 + i,
                        w - 208,
                        top,
                        184,
                        ["跟随系统|System Default", a, b][self.prefs[i]],
                        true,
                    );
                }
                self.text(24, 364, 15, self.fg, "关于|About");
                self.text(
                    96,
                    401,
                    18,
                    self.fg,
                    concat!("VEIL    ", env!("CARGO_PKG_VERSION"), "    ·    x64"),
                );
                self.button(27, w - 352, 396, 144, "构建信息|Build details", true);
                self.button(
                    28,
                    w - 200,
                    396,
                    176,
                    "第三方许可证|Third-party licenses",
                    true,
                );
            }
        }
        let panel = !self.detail.is_empty();
        if self.page < 3 {
            let bottom = h - if panel { 164 } else { 64 };
            self.place(TABLE, x, y, w - x - 24, bottom - y);
            self.fill(w - x - 24);
            if self.page != 0 {
                self.button(
                    29,
                    w - 192,
                    h - 48,
                    168,
                    "技术详情|Technical Details",
                    !self.rows.is_empty(),
                )
            }
        }
        if panel {
            self.place(PANEL, x, h - 156, w - x - 68, 92);
            SetWindowTextW(self.child(PANEL), wide(&self.detail).as_ptr());
            self.button(30, w - 60, h - 156, 36, "×", true);
        }
        self.text(
            if self.page == 0 { 356 } else { 24 },
            h - 40,
            12,
            self.sub,
            &self.notice.clone(),
        );
        if IsChild(self.hwnd, focus) != 0
            && IsWindowVisible(focus) != 0
            && IsWindowEnabled(focus) != 0
        {
            SetFocus(focus);
        }
        RedrawWindow(
            self.hwnd,
            null(),
            null_mut(),
            RDW_INVALIDATE | RDW_ALLCHILDREN,
        );
    }
    unsafe fn fill(&mut self, width: i32) {
        let list = self.child(TABLE);
        let (selected, top) = if std::mem::take(&mut self.reset_selection) {
            self.column = 0;
            (0, 0)
        } else {
            (
                SendMessageW(list, LVM_GETNEXTITEM, usize::MAX, LVNI_SELECTED as isize),
                SendMessageW(list, LVM_GETTOPINDEX, 0, 0),
            )
        };
        SendMessageW(list, WM_SETREDRAW, 0, 0);
        SendMessageW(list, LVM_DELETEALLITEMS, 0, 0);
        SetWindowTheme(
            list,
            if self.dark {
                w!("DarkMode_Explorer")
            } else {
                null()
            },
            null(),
        );
        for msg in [LVM_SETBKCOLOR, LVM_SETTEXTBKCOLOR] {
            SendMessageW(list, msg, 0, bgr(self.bg) as isize);
        }
        SendMessageW(list, LVM_SETTEXTCOLOR, 0, bgr(self.fg) as isize);
        let fresh = self.table_width == 0;
        let available = self.px(width - 28);
        let resize = self.table_width != available;
        let old: [i32; 4] =
            std::array::from_fn(|i| SendMessageW(list, LVM_GETCOLUMNWIDTH, i, 0) as i32);
        let sum = old.iter().sum::<i32>().max(1);
        self.table_width = available;
        for (i, s) in [
            "信息项|Item",
            "真实值|Original",
            "设定值|Configured",
            "读取值|Observed",
        ]
        .iter()
        .enumerate()
        {
            let mut name = wide(tr(self.zh, s));
            let col = LVCOLUMNW {
                mask: LVCF_TEXT | if resize { LVCF_WIDTH } else { 0 },
                cx: if fresh {
                    available / 4
                } else {
                    (available * old[i] / sum).max(self.px(76))
                },
                pszText: name.as_mut_ptr(),
                ..Default::default()
            };
            SendMessageW(
                list,
                if fresh {
                    LVM_INSERTCOLUMNW
                } else {
                    LVM_SETCOLUMNW
                },
                i,
                (&col as *const LVCOLUMNW) as isize,
            );
        }
        for (i, row) in self.rows.iter().enumerate() {
            for (j, value) in row.cells.iter().enumerate() {
                let mut text = wide(value);
                let item = LVITEMW {
                    mask: LVIF_TEXT,
                    iItem: i as i32,
                    iSubItem: j as i32,
                    pszText: text.as_mut_ptr(),
                    ..Default::default()
                };
                SendMessageW(
                    list,
                    if j == 0 {
                        LVM_INSERTITEMW
                    } else {
                        LVM_SETITEMTEXTW
                    },
                    i,
                    (&item as *const LVITEMW) as isize,
                );
            }
        }
        let state = LVITEMW {
            state: LVIS_SELECTED | LVIS_FOCUSED,
            stateMask: LVIS_SELECTED | LVIS_FOCUSED,
            ..Default::default()
        };
        if !self.rows.is_empty() {
            SendMessageW(
                list,
                LVM_SETITEMSTATE,
                (selected.max(0) as usize).min(self.rows.len() - 1),
                (&state as *const LVITEMW) as isize,
            );
            if top > 0 {
                SendMessageW(list, LVM_SCROLL, 0, top * self.px(36) as isize);
            }
        }
        SendMessageW(list, WM_SETREDRAW, 1, 0);
        InvalidateRect(list, null(), 1);
    }
    unsafe fn selected(&self) -> Option<&Row> {
        self.rows.get(SendMessageW(
            self.child(TABLE),
            LVM_GETNEXTITEM,
            usize::MAX,
            LVNI_SELECTED as isize,
        ) as usize)
    }
    fn adjustment(&self) -> Option<Action> {
        let cues = self
            .modules
            .iter()
            .flat_map(|m| &m.fields)
            .find(|f| f.id == "keyboard.cues")?;
        Action::plan(self.managed?, cues.reads.first()?.raw()?.parse().ok()?)
    }
    unsafe fn confirm(&self, id: usize) -> bool {
        let (title, body, ok) = match id {
            CHANGE => (
                "换面纱|Change Veil",
                "将重新生成一套配置，替换当前配置。\n\n此操作与安装、卸载无关。|Generate a new configuration to replace the current one.\n\nInstallation is unaffected.",
                "确认更换|Change Veil",
            ),
            INSTALL => (
                "安装|Install",
                "为当前用户添加指向此文件的开始菜单快捷方式。请保留此文件。|Add a Start menu shortcut for this user. Keep this file in place.",
                "安装|Install",
            ),
            REMOVE => (
                "卸载|Uninstall",
                "仅移除此用户的开始菜单快捷方式。保留程序和配置。|Remove this user's shortcut. Keep the executable and configuration.",
                "卸载|Uninstall",
            ),
            APPLY => (
                "一键调整|Apply Adjustments",
                "显示快捷键下划线　关闭 → 开启\n当前用户 · 更易识别菜单快捷键 · 无需管理员权限或重启|Access key underlines   Off → On\nShow menu shortcuts for this user. No elevation or restart required.",
                "一键调整|Apply Adjustments",
            ),
            CLEAR => (
                "恢复|Restore",
                "快捷键下划线已关闭。仅清除此用户的恢复记录，无需重启。|Underlines are already off. Clear this user’s recovery record only. No restart required.",
                "恢复|Restore",
            ),
            _ => (
                "恢复|Restore",
                "显示快捷键下划线　开启 → 关闭\n当前用户 · 仅按 Alt 时显示 · 无需管理员权限或重启|Access key underlines   On → Off\nShow on Alt for this user. No elevation or restart required.",
                "恢复|Restore",
            ),
        };
        let [title, body, ok, cancel] =
            [title, body, ok, "取消|Cancel"].map(|s| wide(tr(self.zh, s)));
        let buttons = [
            TASKDIALOG_BUTTON {
                nButtonID: IDCANCEL,
                pszButtonText: cancel.as_ptr(),
            },
            TASKDIALOG_BUTTON {
                nButtonID: 101,
                pszButtonText: ok.as_ptr(),
            },
        ];
        let conf = TASKDIALOGCONFIG {
            cbSize: size_of::<TASKDIALOGCONFIG>() as u32,
            hwndParent: self.hwnd,
            pszWindowTitle: w!("VEIL"),
            pszMainInstruction: title.as_ptr(),
            pszContent: body.as_ptr(),
            cButtons: 2,
            pButtons: buttons.as_ptr(),
            nDefaultButton: IDCANCEL,
            dwFlags: TDF_ALLOW_DIALOG_CANCELLATION,
            ..Default::default()
        };
        let mut answer = 0;
        TaskDialogIndirect(&conf, &mut answer, null_mut(), null_mut()) == 0 && answer == 101
    }
    unsafe fn click(&mut self, id: usize) {
        if self.benchmark {
            return;
        }
        match id {
            FIND => {
                self.page = 1;
                self.detail.clear();
            }
            1..=4 | 15 => {
                self.page = if id == 15 { 1 } else { id - 1 };
                self.detail.clear();
                if id == 15 {
                    self.group = 0;
                    self.query.clear();
                    SetWindowTextW(self.child(SEARCH), w!(""));
                    self.filter = false;
                }
            }
            SEARCH => {
                let mut buf = [0; 512];
                let len = GetWindowTextW(self.child(SEARCH), buf.as_mut_ptr(), 512);
                self.query = String::from_utf16_lossy(&buf[..len as usize]).to_lowercase();
                self.detail.clear();
            }
            13 | 14 | INSPECT => {
                self.detail.clear();
                self.start(id, None)
            }
            16 => {
                self.filter = !self.filter;
                self.detail.clear()
            }
            CHANGE if self.page == 0 => self.start(PREPARE, None),
            APPLY..=REMOVE => {
                if IsWindowEnabled(self.child(id)) == 0 || IsWindowVisible(self.child(id)) == 0 {
                    return;
                }
                let id = if id == RESTORE && self.adjustment() == Some(Action::Clear) {
                    CLEAR
                } else {
                    id
                };
                if self.pending.is_none() && self.confirm(id) {
                    self.detail.clear();
                    self.start(id, None)
                }
            }
            22 | 23 | 31 => {
                if self.rows.is_empty() || id == 31 && self.selected().is_none() {
                    return;
                }
                let value = if id == 23 {
                    report(&self.rows, self.zh)
                } else if id == 31 {
                    self.selected()
                        .map_or(String::new(), |r| r.cell_text(self.column).to_owned())
                } else {
                    self.rows
                        .iter()
                        .map(Row::tab_separated)
                        .collect::<Vec<_>>()
                        .join("\r\n")
                };
                let done = if id == 23 {
                    export(self.hwnd, &value)
                } else {
                    copy(self.hwnd, &value)
                };
                self.notice = tr(
                    self.zh,
                    match (done, id) {
                        (true, 23) => "脱敏报告已导出|Redacted report exported",
                        (true, _) => "已复制|Copied",
                        _ => "操作未完成|Operation not completed",
                    },
                )
                .into();
            }
            24..=26 => {
                let n = id - 24;
                let v = (self.prefs[n] + 1) % 3;
                match save(PREFS[n], v as u32) {
                    Ok(()) => {
                        self.prefs[n] = v;
                        self.theme()
                    }
                    Err(e) => self.detail = e.to_string(),
                }
            }
            27 => {
                self.detail = format!(
                    "VEIL {}\r\nWindows 11 23H2+ · {} · {}\r\nRust · Direct2D · DirectWrite",
                    env!("CARGO_PKG_VERSION"),
                    std::env::consts::ARCH,
                    env!("VEIL_TARGET")
                )
            }
            28 => self.detail = include_str!("../licenses.txt").replace('\n', "\r\n"),
            29 => {
                if let Some(r) = self.selected() {
                    self.detail = format!("{}\r\n{}", r.cells.join("    "), r.detail)
                }
            }
            30 => self.detail.clear(),
            32..=48 if id - 32 <= self.modules.len() => {
                self.group = id - 32;
                self.detail.clear()
            }
            _ => return,
        }
        if matches!(id, 1..=4 | FIND | SEARCH | 15 | 16 | 32..=48) {
            self.reset_selection = true;
        }
        self.layout();
        match id {
            FIND => {
                SetFocus(self.child(SEARCH));
                SendMessageW(self.child(SEARCH), EM_SETSEL, 0, -1);
            }
            27..=29 if !self.detail.is_empty() => {
                SetFocus(self.child(PANEL));
            }
            30 | 15 | 32..=48 if self.page < 3 => {
                SetFocus(self.child(TABLE));
            }
            30 => {
                SetFocus(self.child(4));
            }
            _ => {}
        }
    }
    unsafe fn draw_button(&self, d: &NMCUSTOMDRAW) -> isize {
        if self.hc || d.dwDrawStage != CDDS_PREPAINT {
            return 0;
        }
        let id = d.hdr.idFrom;
        let selected = self.page + 1 == id || self.group + 32 == id;
        let disabled = IsWindowEnabled(d.hdr.hwndFrom) == 0;
        let hover = d.uItemState & (CDIS_HOT | CDIS_SELECTED) != 0;
        let primary = id == APPLY && !disabled;
        let (surface, line, accent) = if self.dark {
            (0x202023, 0x303035, 0xe4e4e7)
        } else {
            (0xf0f0f3, 0xdcdce2, 0x242429)
        };
        let fill = if primary {
            accent
        } else if hover || selected {
            line
        } else if !(5..32).contains(&id) {
            self.bg
        } else {
            surface
        };
        let fg = if primary {
            self.bg
        } else if disabled && !selected {
            self.sub
        } else if id == REMOVE {
            self.tint(Check::Mismatch)
        } else {
            self.fg
        };
        let dc = d.hdc;
        let mut rc = d.rc;
        let saved = SaveDC(dc);
        let bg = CreateSolidBrush(bgr(self.bg));
        FillRect(dc, &rc, bg);
        DeleteObject(bg);
        let brush = CreateSolidBrush(bgr(fill));
        SelectObject(dc, brush);
        SelectObject(dc, GetStockObject(NULL_PEN));
        RoundRect(
            dc,
            rc.left,
            rc.top,
            rc.right,
            rc.bottom,
            self.px(12),
            self.px(12),
        );
        SetBkMode(dc, TRANSPARENT as i32);
        SetTextColor(dc, bgr(fg));
        SelectObject(dc, self.font);
        let mut buf = [0; 128];
        let len = GetWindowTextW(d.hdr.hwndFrom, buf.as_mut_ptr(), 128);
        DrawTextW(
            dc,
            buf.as_ptr(),
            len,
            &mut rc,
            DT_SINGLELINE | DT_CENTER | DT_VCENTER | DT_NOPREFIX,
        );
        if GetFocus() == d.hdr.hwndFrom {
            InflateRect(&mut rc, -2, -2);
            DrawFocusRect(dc, &rc);
        }
        RestoreDC(dc, saved);
        DeleteObject(brush);
        CDRF_SKIPDEFAULT as isize
    }
    unsafe fn paint(&mut self) {
        let mut ps = PAINTSTRUCT::default();
        let dc = BeginPaint(self.hwnd, &mut ps);
        if self.canvas.is_none() {
            self.canvas = Canvas::new(
                windows::Win32::Foundation::HWND(self.hwnd),
                self.scale * 96.,
                self.force_warp,
            )
            .ok()
        }
        let t = if self.page == 0 {
            self.start
                .map_or(1400., |start| start.elapsed().as_secs_f32() * 1000.)
        } else {
            1400.
        };
        let fallback = !self
            .canvas
            .as_ref()
            .is_some_and(|c| c.draw(self.bg, &self.labels, self.zh, self.page, t).is_ok());
        if fallback {
            self.canvas = None;
            let brush = CreateSolidBrush(bgr(self.bg));
            FillRect(dc, &ps.rcPaint, brush);
            DeleteObject(brush);
            SetBkMode(dc, TRANSPARENT as i32);
            let old = SelectObject(dc, self.font);
            for (x, y, _, c, s) in &self.labels {
                SetTextColor(dc, bgr(*c));
                let v = wide(s);
                TextOutW(dc, self.px(*x), self.px(*y), v.as_ptr(), v.len() as i32 - 1);
            }
            SelectObject(dc, old);
        }
        if fallback && (self.page == 0 || self.page == 3) {
            let size = self.px(64);
            let icon = LoadImageW(
                GetModuleHandleW(null()),
                1 as _,
                IMAGE_ICON,
                size,
                size,
                LR_SHARED,
            );
            DrawIconEx(
                dc,
                self.px(24),
                self.px(if self.page == 0 { 64 } else { 380 }),
                icon,
                size,
                size,
                0,
                null_mut(),
                DI_NORMAL,
            );
        }
        EndPaint(self.hwnd, &ps);
        if self.benchmark
            && IsWindowVisible(self.hwnd) != 0
            && GetPropW(self.hwnd, w!("VEIL.FirstPaint")).is_null()
        {
            let mut time = FILETIME::default();
            windows_sys::Win32::System::SystemInformation::GetSystemTimePreciseAsFileTime(
                &mut time,
            );
            let ticks = ((time.dwHighDateTime as u64) << 32) | time.dwLowDateTime as u64;
            let backend = match &self.canvas {
                None => 3,
                Some(c) if c.warp => 2,
                _ => 1,
            };
            SetPropW(self.hwnd, w!("VEIL.Renderer"), backend as HANDLE);
            SetPropW(self.hwnd, w!("VEIL.FirstPaint"), ticks as HANDLE);
        }
        if !fallback && t < 1400. && IsIconic(self.hwnd) == 0 {
            InvalidateRect(self.hwnd, null(), 0);
        } else {
            self.start = None
        }
    }
}
use windows_sys::Win32::UI::{Accessibility::*, Controls::Dialogs::*};
unsafe fn export(hwnd: HWND, s: &str) -> bool {
    let mut file = [0u16; 1024];
    let mut cfg = OPENFILENAMEW {
        lStructSize: size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: hwnd,
        lpstrFile: file.as_mut_ptr(),
        nMaxFile: 1024,
        lpstrDefExt: w!("txt"),
        Flags: OFN_NOCHANGEDIR | OFN_OVERWRITEPROMPT | OFN_PATHMUSTEXIST,
        ..Default::default()
    };
    if GetSaveFileNameW(&mut cfg) == 0 {
        return false;
    }
    let n = file.iter().position(|v| *v == 0).unwrap_or(file.len());
    String::from_utf16(&file[..n]).is_ok_and(|p| std::fs::write(p, s).is_ok())
}
unsafe fn copy(hwnd: HWND, s: &str) -> bool {
    use windows_sys::Win32::System::{DataExchange::*, Memory::*};
    let v = wide(s);
    if OpenClipboard(hwnd) == 0 {
        return false;
    }
    let h = GlobalAlloc(GMEM_MOVEABLE, v.len() * 2);
    let mut ok = false;
    if !h.is_null() {
        let p = GlobalLock(h);
        if !p.is_null() {
            std::ptr::copy_nonoverlapping(v.as_ptr(), p.cast(), v.len());
            GlobalUnlock(h);
            ok = EmptyClipboard() != 0 && !SetClipboardData(13, h).is_null();
        }
        if !ok {
            GlobalFree(h);
        }
    }
    CloseClipboard();
    ok
}
unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wp: usize, lp: isize) -> isize {
    let post = |m, w, l| {
        PostMessageW(hwnd, m, w, l);
    };
    match msg {
        WM_CLOSE
            if STATE.with(|cell| {
                cell.try_borrow().map_or(true, |a| {
                    matches!(a.pending, Some((CHANGE..=REMOVE | CLEAR, _)))
                })
            }) =>
        {
            return 0;
        }
        WM_DESTROY => {
            RemovePropW(hwnd, w!("VEIL.FirstPaint"));
            RemovePropW(hwnd, w!("VEIL.Renderer"));
            PostQuitMessage(0);
            return 0;
        }
        WM_GETMINMAXINFO => {
            let dpi = GetDpiForWindow(hwnd) as i32;
            (*(lp as *mut MINMAXINFO)).ptMinTrackSize = POINT {
                x: 900 * dpi / 96,
                y: 560 * dpi / 96,
            };
            return 0;
        }
        WM_DPICHANGED => {
            let r = &*(lp as *const RECT);
            SetWindowPos(
                hwnd,
                null_mut(),
                r.left,
                r.top,
                r.right - r.left,
                r.bottom - r.top,
                SWP_NOZORDER,
            );
            post(UPDATE, 1, 0);
            return 0;
        }
        WM_SETTINGCHANGE | WM_SYSCOLORCHANGE => post(UPDATE, 1, 0),
        WM_SIZE if wp != SIZE_MINIMIZED as usize => post(UPDATE, 0, 0),
        WM_COMMAND => {
            let id = wp & 65535;
            if (id == SEARCH && wp >> 16 == EN_CHANGE as usize) || (id != SEARCH && wp >> 16 == 0) {
                post(CLICK, id, 0)
            }
            return 0;
        }
        WM_NOTIFY if lp != 0 => {
            let hdr = &*(lp as *const NMHDR);
            if hdr.code == NM_CUSTOMDRAW
                && hdr.idFrom != TABLE
                && hdr.idFrom > 0
                && hdr.hwndFrom == GetDlgItem(hwnd, hdr.idFrom as i32)
            {
                return STATE.with(|cell| {
                    cell.try_borrow()
                        .map_or(0, |a| a.draw_button(&*(lp as *const NMCUSTOMDRAW)))
                });
            }
            if hdr.idFrom == TABLE && hdr.hwndFrom == GetDlgItem(hwnd, TABLE as i32) {
                match hdr.code {
                    NM_CUSTOMDRAW => {
                        let d = &mut *(lp as *mut NMLVCUSTOMDRAW);
                        match d.nmcd.dwDrawStage {
                            CDDS_PREPAINT | CDDS_ITEMPREPAINT => {
                                return CDRF_NOTIFYITEMDRAW as isize;
                            }
                            s if s == CDDS_ITEMPREPAINT | CDDS_SUBITEM => {
                                STATE.with(|cell| {
                                    if let Ok(a) = cell.try_borrow()
                                        && let Some(r) = a.rows.get(d.nmcd.dwItemSpec)
                                    {
                                        d.clrText = bgr(match d.iSubItem {
                                            1 => a.sub,
                                            3 => a.tint(r.status),
                                            _ => a.fg,
                                        })
                                    }
                                });
                                return CDRF_NEWFONT as isize;
                            }
                            _ => {}
                        }
                    }
                    NM_CLICK => {
                        let e = &*(lp as *const NMITEMACTIVATE);
                        if e.iItem >= 0 {
                            post(WM_APP + 4, e.iItem as usize, e.iSubItem as isize);
                        }
                    }
                    NM_RETURN => post(WM_APP + 4, usize::MAX, 3),
                    _ => {}
                }
            }
        }
        WM_ERASEBKGND => return 1,
        WM_PAINT | UPDATE | DONE | CLICK | CELL => {
            let handled = STATE.with(|cell| {
                let Ok(mut a) = cell.try_borrow_mut() else {
                    return false;
                };
                if a.hwnd.is_null() {
                    return false;
                }
                match msg {
                    WM_PAINT => a.paint(),
                    UPDATE => {
                        if wp != 0 {
                            a.theme()
                        } else {
                            a.canvas = None
                        }
                        a.layout();
                    }
                    DONE => {
                        a.finish();
                        a.layout()
                    }
                    CLICK => {
                        if wp == 31 && (1..=4).contains(&lp) {
                            a.column = lp as usize - 1;
                        }
                        a.click(wp)
                    }
                    _ => {
                        a.column = (lp as usize).min(3);
                        let row = if wp == usize::MAX {
                            a.selected()
                        } else {
                            a.rows.get(wp)
                        };
                        if let Some(key) = row.and_then(|r| r.expand.clone()).filter(|_| lp == 3) {
                            if a.expanded.contains(&key) {
                                a.expanded.retain(|k| *k != key)
                            } else {
                                a.expanded.push(key)
                            }
                            a.layout()
                        } else if wp == usize::MAX {
                            a.click(29)
                        }
                    }
                }
                true
            });
            if handled {
                return 0;
            }
        }
        _ => {}
    }
    DefWindowProcW(hwnd, msg, wp, lp)
}
pub fn run() {
    unsafe {
        use windows::Win32::System::Com::*;
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let instance = GetModuleHandleW(null());
        let class = WNDCLASSW {
            lpfnWndProc: Some(proc),
            hInstance: instance,
            hIcon: LoadIconW(instance, 1 as _),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            lpszClassName: w!("VeilDesktop"),
            ..Default::default()
        };
        RegisterClassW(&class);
        InitCommonControlsEx(&INITCOMMONCONTROLSEX {
            dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
            dwICC: ICC_LISTVIEW_CLASSES | ICC_STANDARD_CLASSES,
        });
        let dpi = GetDpiForSystem() as i32;
        let hwnd = CreateWindowExW(
            WS_EX_CONTROLPARENT,
            class.lpszClassName,
            w!("VEIL"),
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            1120 * dpi / 96,
            720 * dpi / 96,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        if hwnd.is_null() {
            MessageBoxW(
                null_mut(),
                w!("Window creation failed"),
                w!("VEIL"),
                MB_ICONERROR,
            );
            return;
        }
        for id in (1usize..=4).chain(10..=30).chain(32..=INSPECT) {
            let (cls, style) = match id {
                TABLE => (
                    w!("SysListView32"),
                    LVS_REPORT | LVS_SHAREIMAGELISTS | LVS_SINGLESEL | LVS_SHOWSELALWAYS,
                ),
                SEARCH => (w!("EDIT"), WS_BORDER | ES_AUTOHSCROLL as u32),
                PANEL => (
                    w!("EDIT"),
                    WS_VSCROLL | ES_MULTILINE as u32 | ES_READONLY as u32 | ES_AUTOVSCROLL as u32,
                ),
                _ => (w!("BUTTON"), 0),
            };
            let h = CreateWindowExW(
                0,
                cls,
                null(),
                WS_CHILD | WS_TABSTOP | style,
                0,
                0,
                1,
                1,
                hwnd,
                id as HMENU,
                instance,
                null(),
            );
            if h.is_null() {
                MessageBoxW(
                    hwnd,
                    w!("Control creation failed"),
                    w!("VEIL"),
                    MB_ICONERROR,
                );
                return;
            }
            if id == SEARCH {
                SendMessageW(h, EM_SETLIMITTEXT, 511, 0);
            }
            if id == TABLE {
                SendMessageW(
                    h,
                    LVM_SETEXTENDEDLISTVIEWSTYLE,
                    0,
                    (LVS_EX_FULLROWSELECT | LVS_EX_DOUBLEBUFFER | LVS_EX_LABELTIP) as isize,
                );
            }
        }
        STATE.with(|cell| {
            let mut a = cell.borrow_mut();
            a.hwnd = hwnd;
            a.prefs = PREFS.map(|k| preference(k).unwrap_or(0).min(2) as usize);
            a.start = Some(Instant::now());
            a.theme();

            let mode = std::env::args_os().nth(1);
            a.force_warp = mode.as_deref() == Some(std::ffi::OsStr::new("--benchmark-warp"));
            a.benchmark =
                a.force_warp || mode.as_deref() == Some(std::ffi::OsStr::new("--benchmark-gui"));
            if a.benchmark {
                a.notice = "GUI benchmark".into()
            } else {
                a.start(0, None);
            }
            a.layout()
        });
        ShowWindow(hwnd, SW_SHOW);
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            if msg.message == WM_KEYDOWN {
                let list = GetDlgItem(hwnd, TABLE as i32);
                let search = GetDlgItem(hwnd, SEARCH as i32);
                let panel = GetDlgItem(hwnd, PANEL as i32);
                let ctrl = GetKeyState(VK_CONTROL as i32) < 0;
                if ctrl && msg.wParam == b'F' as usize {
                    PostMessageW(hwnd, CLICK, FIND, 0);
                    continue;
                }
                if ctrl && msg.wParam == b'A' as usize && (msg.hwnd == search || msg.hwnd == panel)
                {
                    SendMessageW(msg.hwnd, EM_SETSEL, 0, -1);
                    continue;
                }
                if msg.wParam == VK_F5 as usize {
                    for id in [13, 14, INSPECT] {
                        let button = GetDlgItem(hwnd, id as i32);
                        if IsWindowVisible(button) != 0 && IsWindowEnabled(button) != 0 {
                            PostMessageW(hwnd, CLICK, id, 0);
                            break;
                        }
                    }
                    continue;
                }
                if msg.wParam == VK_RETURN as usize && msg.hwnd == search {
                    SetFocus(list);
                    continue;
                }
                if msg.hwnd == list {
                    match msg.wParam {
                        13 => {
                            PostMessageW(hwnd, WM_APP + 4, usize::MAX, 3);
                            continue;
                        }
                        49..=52 if ctrl => {
                            SendMessageW(hwnd, CLICK, 31, msg.wParam as isize - 48);
                            continue;
                        }
                        67 if ctrl => {
                            SendMessageW(hwnd, CLICK, 31, 0);
                            continue;
                        }
                        _ => {}
                    }
                }
                if msg.wParam == 9 {
                    let next = GetNextDlgTabItem(
                        hwnd,
                        GetFocus(),
                        (GetKeyState(VK_SHIFT as i32) < 0).into(),
                    );
                    SetFocus(next);
                    continue;
                }
                if msg.wParam == 27 {
                    if IsWindowVisible(panel) != 0 {
                        PostMessageW(hwnd, CLICK, 30, 0);
                    } else if msg.hwnd == search {
                        SetWindowTextW(search, w!(""));
                        SetFocus(list);
                    }
                    continue;
                }
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        STATE.with(|cell| {
            let mut a = cell.borrow_mut();
            a.canvas = None;
            DeleteObject(a.font);
            ImageList_Destroy(a.images);
        });
        CoUninitialize();
    }
}

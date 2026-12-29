use veil_core::{Snapshot, ValueState, comparison::*};
pub fn label(id: &str) -> (&'static str, &'static str) {
    match id {
        "cpu.model" => ("处理器型号", "Processor model"),
        "cpu.cores" => ("物理核心总数", "Total CPU cores"),
        "gpu.model" => ("显示适配器型号", "Graphics adapter model"),
        "board.model" => ("主板型号", "Baseboard model"),
        "bios.version" => ("固件版本", "Firmware version"),
        "cpu.logical_active" => ("活动逻辑处理器", "Active logical processors"),
        "memory.installed_kib" => ("已安装内存 (KiB)", "Installed memory (KiB)"),
        "firmware.type" => ("固件类型", "Firmware"),
        "storage.logical_drives" => ("逻辑驱动器", "Logical drives"),
        "display.monitors" => ("显示器", "Monitors"),
        "ipv4.interfaces" => ("IPv4 接口", "IPv4 interfaces"),
        "ipv6.interfaces" => ("IPv6 接口", "IPv6 interfaces"),
        "network.interface" => ("网络接口", "Network interface"),
        "pnp.diskdrive" => ("磁盘设备", "Disk devices"),
        "pnp.display" => ("显示适配器", "Display adapters"),
        "pnp.usb" => ("USB 类设备", "USB devices"),
        "pnp.bluetooth" => ("蓝牙类设备", "Bluetooth devices"),
        "pnp.media" => ("多媒体设备", "Media devices"),
        "pnp.battery" => ("电池类设备", "Batteries"),
        "hypervisor.present" => ("检测到虚拟机监控程序", "Hypervisor present"),
        "updates.reboot_required" => ("Windows 更新需重启", "Restart required by Update"),
        "security.tpm_version" => ("TPM 版本", "TPM version"),
        "security.secure_boot_available" => {
            ("Secure Boot · 安全启动能力", "Secure Boot capability")
        }
        "security.firewall_health" => ("防火墙健康状态", "Firewall health"),
        "security.antivirus_health" => ("病毒防护健康状态", "Antivirus health"),
        "security.uac_health" => ("用户帐户控制健康状态", "UAC health"),
        "updates.settings_health" => ("自动更新设置健康状态", "Update settings health"),
        "security.vbs" => ("VBS · 基于虚拟化的安全性", "Virtualization-based security"),
        "security.memory_integrity_configured" => (
            "HVCI · 已配置内存完整性",
            "HVCI · Memory integrity configured",
        ),
        "security.memory_integrity_running" => (
            "HVCI · 内存完整性正在运行",
            "HVCI · Memory integrity running",
        ),
        "security.dma_protection_available" => ("DMA 保护可用", "DMA protection available"),
        "security.code_integrity_policy" => ("代码完整性策略", "Code integrity policy"),
        "feature.hyper_v" => ("Hyper-V 功能", "Hyper-V"),
        "feature.wsl" => (
            "适用于 Linux 的 Windows 子系统",
            "Windows Subsystem for Linux",
        ),
        "feature.virtual_machine_platform" => ("虚拟机平台", "Virtual Machine Platform"),
        "windows.version" => ("系统版本", "OS version"),
        "system.manufacturer" => ("电脑制造商", "Computer manufacturer"),
        "system.model" => ("电脑型号", "Computer model"),
        "windows.build" => ("Windows 内部版本", "Windows build"),
        "sleep.s3" => ("S3 睡眠支持", "S3 sleep"),
        "sleep.s4" => ("S4 休眠支持", "S4 hibernation"),
        "sleep.modern_standby" => ("现代待机支持", "Modern standby"),
        "cpu.firmware_virtualization_reported" => ("固件虚拟化报告值", "Firmware virtualization"),
        "keyboard.cues" => ("显示快捷键下划线", "Access key underlines"),
        _ => ("其他信息", "Other information"),
    }
}
pub fn group(id: &str) -> &'static str {
    match id.split('.').next().unwrap_or_default() {
        "cpu" => "处理器|Processor",
        "memory" => "内存|Memory",
        "network" | "ipv4" | "ipv6" => "网络|Network",
        "storage" => "存储|Storage",
        "pnp" if id == "pnp.diskdrive" => "存储|Storage",
        "gpu" | "pnp" | "display" => "设备|Devices",
        "security" | "feature" | "updates" | "hypervisor" => "安全与功能|Security",
        _ => "系统|System",
    }
}
// Sidebar index zero represents all modules
pub fn refreshed_group(old: &[Module], selected: usize, current: &[Module]) -> usize {
    selected
        .checked_sub(1)
        .and_then(|index| old.get(index))
        .and_then(|module| current.iter().position(|m| m.name == module.name))
        .map_or(0, |index| index + 1)
}

#[test]
fn selection_follows_the_module_across_refreshes() {
    let module = |name| Module {
        name,
        fields: vec![],
    };
    let old = [module("System"), module("Memory")];
    let new = [module("Memory"), module("Devices")];
    assert_eq!(refreshed_group(&old, 0, &new), 0);
    assert_eq!(refreshed_group(&old, 2, &new), 1);
    assert_eq!(refreshed_group(&old, 1, &new), 0);
    assert_eq!(refreshed_group(&old, 2, &[]), 0);
}

pub fn description(value: Option<String>) -> ValueState {
    match value {
        None => ValueState::Missing,
        Some(v) if v.trim().is_empty() || v.len() > 512 || v.chars().any(char::is_control) => {
            ValueState::Invalid
        }
        Some(v) => ValueState::Present(v),
    }
}
pub const SOURCES: [(&str, &str); 10] = [
    ("windows.build", "Win32_OperatingSystem.BuildNumber"),
    ("windows.version", "Win32_OperatingSystem.Version"),
    ("system.manufacturer", "Win32_ComputerSystem.Manufacturer"),
    ("system.model", "Win32_ComputerSystem.Model"),
    ("cpu.model", "Win32_Processor.Name"),
    ("cpu.cores", "Win32_Processor.NumberOfCores"),
    ("memory.installed_kib", "Win32_PhysicalMemory.Capacity"),
    ("board.model", "Win32_BaseBoard.Product"),
    ("bios.version", "Win32_BIOS.SMBIOSBIOSVersion"),
    ("gpu.model", "Win32_VideoController.Name"),
];
pub type Readings = [ValueState; SOURCES.len()];
pub fn total(values: impl Iterator<Item = Option<u64>>, unit: u64) -> ValueState {
    let mut sum = 0u64;
    for value in values {
        let Some(n) = value else {
            return ValueState::Missing;
        };
        if n == 0 || n % unit != 0 {
            return ValueState::Invalid;
        }
        let Some(next) = sum.checked_add(n) else {
            return ValueState::Invalid;
        };
        sum = next;
    }
    if sum == 0 {
        ValueState::Missing
    } else {
        ValueState::Present((sum / unit).to_string())
    }
}
pub fn models(values: impl Iterator<Item = Option<String>>) -> ValueState {
    let mut names = vec![];
    for value in values {
        match description(value) {
            ValueState::Present(v) => names.push(v),
            error => return error,
        }
    }
    names.sort();
    description((!names.is_empty()).then(|| names.join(" · ")))
}
#[test]
fn inventory_aggregates_do_not_silently_drop_missing_modules() {
    use ValueState::*;
    assert_eq!(
        total([Some(2048), Some(1024)].into_iter(), 1024),
        Present("3".into())
    );
    assert_eq!(total([Some(2048), None].into_iter(), 1024), Missing);
    assert_eq!(total([Some(1025)].into_iter(), 1024), Invalid);
    assert_eq!(total([Some(u64::MAX), Some(2)].into_iter(), 1), Invalid);
    assert_eq!(
        models([Some("B".into()), Some("A".into())].into_iter()),
        Present("A · B".into())
    );
    assert_eq!(models([None, Some("A".into())].into_iter()), Missing);
}
pub fn modules(
    snapshot: Snapshot,
    system: Readings,
    cues: ValueState,
    managed: bool,
    old: &[Module],
) -> Vec<Module> {
    let mut modules = Vec::<Module>::new();
    let mut add = |id: String, method: String, state: ValueState, stale: bool| {
        let name = group(&id);
        let i = modules
            .iter()
            .position(|m| m.name == name)
            .unwrap_or_else(|| {
                modules.push(Module {
                    name,
                    fields: vec![],
                });
                modules.len() - 1
            });
        let fields = &mut modules[i].fields;
        let singleton = id != "network.interface";
        let prior = old
            .iter()
            .flat_map(|m| &m.fields)
            .find(|f| singleton && f.id == id);
        let index = fields
            .iter()
            .position(|f| singleton && f.id == id)
            .unwrap_or_else(|| {
                let controlled = id == "keyboard.cues" && managed;
                let original = if controlled {
                    Some("false".into())
                } else {
                    prior.and_then(|f| f.original.clone())
                };
                fields.push(Field {
                    rule: if matches!(
                        id.as_str(),
                        "windows.build" | "memory.installed_kib" | "cpu.cores"
                    ) {
                        Rule::Unsigned
                    } else {
                        Rule::Exact
                    },
                    id,
                    original,
                    configured: controlled.then(|| "true".into()),
                    reads: vec![],
                });
                fields.len() - 1
            });
        let error = if stale {
            Some("Stale".into())
        } else {
            match &state {
                ValueState::Present(_) | ValueState::Unsupported => None,
                status => Some(format!("{status:?}")),
            }
        };
        let field = &mut fields[index];
        let mut read = ReadResult {
            method,
            state: Some(state),
            error,
            previous_valid: None,
        };
        if singleton {
            match field.check(&read) {
                Check::Incomplete => {
                    if let Some(prior) = prior {
                        let mut same = prior.reads.iter().filter(|r| r.method == read.method);
                        if let (Some(last), None) = (same.next(), same.next()) {
                            read.previous_valid = match prior.check(last) {
                                Check::Match | Check::Mismatch | Check::Unconfigured => {
                                    last.raw().map(str::to_owned)
                                }
                                _ => last.previous_valid.clone(),
                            };
                        }
                    }
                }
                Check::Match | Check::Mismatch | Check::Unconfigured
                    if field.original.is_none() =>
                {
                    field.original = read.raw().map(str::to_owned);
                }
                _ => {}
            }
        }
        field.reads.push(read);
    };
    let mut observations = snapshot.observations;
    observations.retain(|o| {
        o.scope == "host"
            && matches!(
                o.semantic,
                veil_core::Semantic::Capability
                    | veil_core::Semantic::RuntimeState
                    | veil_core::Semantic::Topology
            )
    });
    for (id, source) in [
        ("windows.build", "CurrentBuildNumber"),
        ("memory.installed_kib", "GetPhysicallyInstalledSystemMemory"),
    ] {
        if !observations
            .iter()
            .any(|o| o.field == id && o.source == source)
        {
            add(id.into(), source.into(), ValueState::Missing, false)
        }
    }
    for o in observations {
        let stale = o.freshness != veil_core::Freshness::Fresh;
        add(o.field, o.source, o.value_state, stale)
    }
    for ((id, source), state) in SOURCES.into_iter().zip(system) {
        add(id.into(), source.into(), state, false)
    }
    add(
        "keyboard.cues".into(),
        "SystemParametersInfoW".into(),
        cues,
        false,
    );
    modules
}
pub fn observed(f: &Field, check: Check, zh: bool) -> &str {
    match (check, zh) {
        (Check::Mismatch, true) => "不一致",
        (Check::Mismatch, false) => "Mismatch",
        (Check::Incomplete, true) => "检查不完整",
        (Check::Incomplete, false) => "Incomplete",
        (Check::Unread, _) => "—",
        (Check::Unsupported, true) => "不支持",
        (Check::Unsupported, false) => "Unsupported",
        _ => f.reads.iter().find_map(ReadResult::raw).unwrap_or("—"),
    }
}
pub fn matches(f: &Field, q: &str) -> bool {
    let (cn, en) = label(&f.id);
    cn.contains(q) || en.to_lowercase().contains(q) || f.id.contains(q)
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::time::UNIX_EPOCH;
    use veil_core::*;
    #[test]
    fn failed_reads_keep_only_the_last_valid_value_in_diagnostics() {
        let mut data = vec![];
        for value in ["bad", "22631", "22632", "invalid", "invalid", "22633"] {
            data = modules(
                Snapshot {
                    schema_version: 1,
                    capture_id: "x".into(),
                    captured_at: UNIX_EPOCH,
                    platform_build: None,
                    observations: vec![],
                },
                std::array::from_fn(|_| ValueState::Present(value.into())),
                ValueState::Missing,
                false,
                &data,
            );
            let f = &data[0].fields[0];
            let view = rows(f, f.summary(), true, true, false);
            assert_eq!(f.original.as_deref(), (value != "bad").then_some("22631"));
            assert_eq!(f.reads[0].previous_valid, None);
            assert_eq!(
                f.reads[1].previous_valid.as_deref(),
                (value == "invalid").then_some("22632")
            );
            if value == "invalid" {
                assert_eq!(view[2].status, Check::Incomplete);
                assert_eq!(view[2].cells[3], "Read Failed");
                assert!(view[2].detail.contains("Last valid reading    22632"));
                assert!(!report(&view, false).contains("22632"));
            }
        }
    }
    #[test]
    fn absent_native_read_is_incomplete_even_if_wmi_succeeds() {
        let data = modules(
            Snapshot {
                schema_version: 1,
                capture_id: "x".into(),
                captured_at: UNIX_EPOCH,
                platform_build: None,
                observations: vec![],
            },
            std::array::from_fn(|_| ValueState::Present("42".into())),
            ValueState::Missing,
            false,
            &[],
        );
        for id in ["windows.build", "memory.installed_kib"] {
            let f = data
                .iter()
                .flat_map(|m| &m.fields)
                .find(|f| f.id == id)
                .unwrap();
            assert_eq!(f.summary(), Check::Incomplete);
            assert_eq!(f.reads.len(), 2);
            assert_eq!(f.reads[1].raw(), Some("42"));
        }
    }
    #[test]
    fn unconfigured_build_keeps_both_sources_and_no_false_pass() {
        let item = |id: &str| Observation {
            device_ref: None,
            field: id.into(),
            semantic: Semantic::RuntimeState,
            source: if id == "memory.installed_kib" {
                "GetPhysicallyInstalledSystemMemory"
            } else {
                "CurrentBuildNumber"
            }
            .into(),
            scope: "host".into(),
            value_state: ValueState::Present("22631".into()),
            observed_at: UNIX_EPOCH,
            freshness: Freshness::Fresh,
        };
        let data = modules(
            Snapshot {
                schema_version: 1,
                capture_id: "1".into(),
                captured_at: UNIX_EPOCH,
                platform_build: None,
                observations: vec![
                    item("windows.build"),
                    item("memory.installed_kib"),
                    item("network.interface"),
                    item("network.interface"),
                ],
            },
            [
                ValueState::Failed,
                description(Some("10.0.22631".into())),
                description(None),
                description(Some("Model A".into())),
                ValueState::Missing,
                ValueState::Missing,
                ValueState::Failed,
                ValueState::Missing,
                ValueState::Missing,
                ValueState::Missing,
            ],
            ValueState::Present("false".into()),
            true,
            &[],
        );
        let f = &data[0].fields[0];
        let memory = &data[1].fields[0];
        assert_eq!(memory.reads.len(), 2);
        assert_eq!(memory.summary(), Check::Incomplete);
        let expanded = rows(memory, memory.summary(), true, true, true);
        assert_eq!(expanded[1].cells[3], "22631");
        assert_eq!(expanded[2].cells[3], "读取失败");
        assert_eq!(data[2].fields.len(), 2);
        assert_eq!(f.reads.len(), 2);
        assert_eq!(observed(f, f.summary(), true), "检查不完整");
        assert_eq!(f.check(&f.reads[0]), Check::Unconfigured);
        assert!(matches(f, "内部") && matches(f, "windows.build") && matches(f, "build"));
        assert_eq!(data[0].fields[2].summary(), Check::Incomplete);
        assert_eq!(data[0].fields[3].summary(), Check::Unconfigured);
        assert_eq!(description(Some("bad\0model".into())), ValueState::Invalid);
        let cues = data[0].fields.last().unwrap();
        assert_eq!(observed(cues, cues.summary(), false), "Mismatch");
    }
}

pub struct Row {
    // Only static, localized field names may enter the exported report
    report_name: Option<&'static str>,
    pub cells: [String; 4],
    pub status: Check,
    pub detail: String,
    pub expand: Option<String>,
}
impl Row {
    pub fn cell_text(&self, column: usize) -> &str {
        let value = self.cells[column].as_str();
        match column {
            3 if self.expand.is_some() => value
                .strip_prefix("▸  ")
                .or_else(|| value.strip_prefix("▾  "))
                .unwrap_or(value),
            0 if self.report_name.is_none() => value.strip_prefix("      ").unwrap_or(value),
            _ => value,
        }
    }

    pub fn tab_separated(&self) -> String {
        [0, 1, 2, 3].map(|column| self.cell_text(column)).join("\t")
    }
}

fn readable(s: &str, zh: bool) -> &str {
    match (s, zh) {
        ("true", true) => "是",
        ("false", true) => "否",
        ("true", false) => "Yes",
        ("false", false) => "No",
        ("Enabled", true) => "已启用",
        ("Disabled", true) => "已禁用",
        ("Absent", true) => "未安装",
        ("Running", true) => "正在运行",
        ("EnabledNotRunning", true) => "已启用，未运行",
        ("EnabledNotRunning", false) => "Enabled, not running",
        ("Good", true) => "正常",
        ("Poor", true) => "需检查",
        ("Snoozed", true) => "已暂停",
        ("Off", true) => "关闭",
        ("Enforced", true) => "强制执行",
        ("Audit", true) => "审核",
        _ => s,
    }
}
fn explanation(id: &str, zh: bool) -> &'static str {
    let (cn, en) = match id {
        "security.memory_integrity_configured" => (
            "表示系统是否配置了内存完整性。请对照运行状态确认是否生效。",
            "Check the running state separately to verify that the configured policy is active.",
        ),
        "security.memory_integrity_running" => (
            "表示内存完整性是否正在运行。配置和运行状态可能不同。",
            "Shows whether memory integrity is currently running. Configuration can differ.",
        ),
        "security.secure_boot_available" | "security.dma_protection_available" => (
            "此项仅报告系统支持的能力，实际启用状态尚未验证。",
            "This is a capability check. Activation remains unverified.",
        ),
        "security.vbs" => (
            "基于虚拟化的安全性可以已启用但尚未运行。此项为只读。",
            "VBS can be enabled without running. This check is read-only.",
        ),
        "updates.reboot_required" => (
            "仅反映 Windows 更新的重启请求，与 VEIL 设置调整无关。",
            "Only Windows Update restart requests are included.",
        ),
        "keyboard.cues" => (
            "显示菜单快捷键下划线。恢复时仅处理 VEIL 记录的当前用户设置。",
            "Show access key underlines. Restore affects only the recorded preference for this user.",
        ),
        "hypervisor.present" => (
            "显示系统是否检测到虚拟机监控程序。请单独查看 Hyper-V 功能状态。",
            "Shows hypervisor presence. Check the Hyper-V feature state separately.",
        ),
        id if id.starts_with("feature.") => (
            "可选功能的安装状态不能证明相应服务正在运行。",
            "Feature installation does not establish runtime status.",
        ),
        id if id.starts_with("sleep.") => (
            "此项为电源能力报告，实际睡眠和唤醒仍需实机测试。",
            "Power capability only. Verify sleep and resume on the device.",
        ),
        _ => return "",
    };
    if zh { cn } else { en }
}
pub fn rows(f: &Field, status: Check, details: bool, open: bool, zh: bool) -> Vec<Row> {
    let (cn, en) = label(&f.id);
    let name = if zh { cn } else { en };
    let mut info = format!("{name}\r\n{}", f.id);
    let note = explanation(&f.id, zh);
    if !note.is_empty() {
        info.push_str("\r\n");
        info.push_str(note)
    }
    let expandable = details && f.reads.len() > 1;
    let mut children = Vec::new();
    for read in &f.reads {
        let result = f.check(read);
        let raw = read.raw().unwrap_or(match result {
            Check::Unsupported => {
                if zh {
                    "不支持"
                } else {
                    "Unsupported"
                }
            }
            Check::Unread => "—",
            _ => {
                if zh {
                    "读取失败"
                } else {
                    "Read Failed"
                }
            }
        });
        let mut diagnostic = format!(
            "\r\n{}    {raw}    {:?}    {:?}    {}",
            read.method,
            read.state,
            result,
            read.error.as_deref().unwrap_or("")
        );
        if let Some(previous) = &read.previous_valid {
            let label = if zh {
                "上次有效读取"
            } else {
                "Last valid reading"
            };
            diagnostic.push_str(&format!("\r\n{label}    {previous}"));
        }
        info.push_str(&diagnostic);
        if expandable && open {
            let source = match read.method.as_str() {
                "CurrentBuildNumber" => {
                    if zh {
                        "注册表"
                    } else {
                        "Registry"
                    }
                }
                "Win32_PhysicalMemory.Capacity" => {
                    if zh {
                        "内存模块合计 (KiB)"
                    } else {
                        "Module total (KiB)"
                    }
                }
                "GetPhysicallyInstalledSystemMemory" => {
                    if zh {
                        "系统报告 (KiB)"
                    } else {
                        "System total (KiB)"
                    }
                }
                "Win32_OperatingSystem.BuildNumber" => "WMI",
                s => s,
            };
            let child_info = format!("{name}   {}{diagnostic}", f.id);
            children.push(Row {
                report_name: None,
                cells: [
                    format!("      {source}"),
                    String::new(),
                    String::new(),
                    if read.error.as_deref() == Some("Stale") {
                        if zh {
                            "旧数据".into()
                        } else {
                            "Stale".into()
                        }
                    } else if result == Check::Incomplete {
                        if zh { "读取失败" } else { "Read Failed" }.into()
                    } else {
                        raw.into()
                    },
                ],
                status: result,
                detail: child_info,
                expand: None,
            });
        }
    }
    let arrow = if !expandable {
        ""
    } else if open {
        "▾  "
    } else {
        "▸  "
    };
    let value = if f.reads.len() == 1 && status == Check::Mismatch {
        f.reads[0].raw().unwrap_or("—")
    } else {
        observed(f, status, zh)
    };
    let mut rows = vec![Row {
        report_name: Some(name),
        cells: [
            name.into(),
            readable(f.original.as_deref().unwrap_or("—"), zh).into(),
            readable(f.configured.as_deref().unwrap_or("—"), zh).into(),
            format!("{arrow}{}", readable(value, zh)),
        ],
        status,
        detail: info,
        expand: expandable.then(|| f.id.clone()),
    }];
    rows.extend(children);
    rows
}
#[test]
fn expansion_never_changes_the_parent() {
    let f = Field {
        id: "windows.build".into(),
        original: None,
        configured: Some("42".into()),
        rule: Rule::Unsigned,
        reads: ["42", "43"]
            .into_iter()
            .enumerate()
            .map(|(i, v)| ReadResult {
                method: i.to_string(),
                state: Some(ValueState::Present(v.into())),
                previous_valid: None,
                error: None,
            })
            .collect(),
    };
    let a = rows(&f, f.summary(), false, false, true);
    let mut b = rows(&f, f.summary(), true, true, true);
    assert_eq!(a.len(), 1);
    assert_eq!(b.len(), 3);
    assert_eq!(a[0].cells[3], "不一致");
    assert_eq!(b[0].cells[3], "▾  不一致");
    assert_eq!(b[1].status, Check::Match);
    assert_eq!(b[2].status, Check::Mismatch);
    assert_eq!(b[2].cells[3], "43");
    assert_eq!(b[0].cell_text(3), "不一致");
    assert_eq!(b[0].tab_separated(), a[0].tab_separated());
    assert_eq!(b[2].tab_separated(), "1\t\t\t43");
    b[2].cells[3] = "▸  literal".into();
    assert_eq!(b[2].cell_text(3), "▸  literal");
    assert!(b[0].detail.contains("43") && b[0].expand.is_some() && a[0].expand.is_none());
}

pub fn report(rows: &[Row], zh: bool) -> String {
    let mut out = String::from(if zh {
        "VEIL · 脱敏报告\r\n隐私保护未验证\r\n信息项\t一致性\r\n"
    } else {
        "VEIL · Redacted report\r\nPrivacy protection unverified\r\nItem\tConsistency\r\n"
    });
    for row in rows {
        let Some(name) = row.report_name else {
            continue;
        };
        let (cn, en) = match row.status {
            Check::Match => ("一致", "Match"),
            Check::Mismatch => ("不一致", "Mismatch"),
            Check::Incomplete => ("检查不完整", "Incomplete"),
            Check::Unread => ("未检查", "Not checked"),
            Check::Unsupported => ("不支持", "Unsupported"),
            Check::Unconfigured => ("未设定", "Not configured"),
        };
        out.push_str(name);
        out.push('\t');
        out.push_str(if zh { cn } else { en });
        out.push_str("\r\n");
    }
    out
}

#[test]
fn report_omits_values_methods_and_diagnostics_even_when_expanded() {
    let field = Field {
        id: "unknown-secret".into(),
        original: Some("original-secret".into()),
        configured: Some("target-secret".into()),
        rule: Rule::Exact,
        reads: ["method-secret", "other-secret"]
            .map(|method| ReadResult {
                method: method.into(),
                state: Some(ValueState::Present("value-secret".into())),
                previous_valid: None,
                error: None,
            })
            .into(),
    };
    for zh in [false, true] {
        let expanded = rows(&field, field.summary(), true, true, zh);
        let text = report(&expanded, zh);
        assert_eq!(
            text,
            report(&rows(&field, field.summary(), true, false, zh), zh)
        );
        assert!(!text.contains("secret"));
        assert!(text.contains(if zh { "不一致" } else { "Mismatch" }));
        assert!(text.contains(if zh { "未验证" } else { "unverified" }));
    }
}

#[test]
fn configured_security_does_not_imply_active_or_a_veil_target() {
    for (id, value) in [
        ("security.memory_integrity_configured", "true"),
        ("security.memory_integrity_running", "false"),
    ] {
        let f = Field {
            id: id.into(),
            original: None,
            configured: None,
            rule: Rule::Exact,
            reads: vec![ReadResult {
                method: "Win32_DeviceGuard".into(),
                state: Some(ValueState::Present(value.into())),
                previous_valid: None,
                error: None,
            }],
        };
        assert_eq!(f.summary(), Check::Unconfigured);
        let row = rows(&f, f.summary(), true, false, false).remove(0);
        assert_eq!(row.cells[2], "—");
        assert_eq!(row.cells[3], if value == "true" { "Yes" } else { "No" });
        assert!(matches(&f, "hvci") && row.detail.contains("running"));
    }
}

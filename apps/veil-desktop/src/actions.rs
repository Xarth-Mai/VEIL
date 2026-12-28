use std::{fs, io, path::PathBuf, ptr::null_mut};
use veil_core::ValueState;
use veil_platform::profiles::{Request, Summary, execute};
use windows::{
    Win32::{System::Com::*, UI::Shell::*},
    core::{HSTRING, Interface},
};
use windows_sys::{
    Win32::{System::Registry::*, UI::WindowsAndMessaging::*},
    core::w,
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const CURRENT: &str = "veil.current";
pub struct ChangePlan(Option<Summary>);
pub fn prepare_change() -> Result<ChangePlan> {
    let list = execute(Request::List).map_err(|e| format!("{e:?}"))?;
    Ok(ChangePlan(list.into_iter().find(|s| s.scope == CURRENT)))
}
pub fn change(plan: ChangePlan) -> Result<()> {
    let request = match &plan.0 {
        Some(s) => Request::Rotate(&s.id, s.revision),
        None => Request::CreateNew(CURRENT),
    };
    execute(request).map_err(|e| format!("{e:?}"))?;
    Ok(())
}
pub fn preference(key: *const u16) -> Result<u32> {
    let mut value = 0u32;
    let code = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\VEIL"),
            key,
            RRF_RT_REG_DWORD,
            null_mut(),
            (&mut value as *mut u32).cast(),
            &mut 4,
        )
    };
    match code {
        0 => Ok(value),
        2 => Ok(0),
        _ => Err(io::Error::from_raw_os_error(code as i32).into()),
    }
}
pub fn save(key: *const u16, v: u32) -> Result<()> {
    let code = unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            w!("Software\\VEIL"),
            key,
            REG_DWORD,
            (&v as *const u32).cast(),
            4,
        )
    };
    if code != 0 {
        return Err(io::Error::from_raw_os_error(code as i32).into());
    }
    Ok(())
}
pub fn cues() -> Result<bool> {
    let mut v = 0i32;
    if unsafe { SystemParametersInfoW(SPI_GETKEYBOARDCUES, 0, (&mut v as *mut i32).cast(), 0) } == 0
    {
        return Err(io::Error::last_os_error().into());
    }
    Ok(v != 0)
}
use super::recovery::{Action, Journal};
pub fn journal() -> Result<Journal> {
    Ok(Journal::decode(preference(w!("RestoreCuesOff"))?)?)
}
pub fn adjust(action: Action) -> Result<()> {
    use std::os::windows::fs::OpenOptionsExt;
    let path = known_folder(&FOLDERID_LocalAppData)?.join("VEIL.Adjustment.lock");
    let _lock = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .share_mode(0)
        .custom_flags(windows::Win32::Storage::FileSystem::FILE_FLAG_OPEN_REPARSE_POINT.0)
        .open(path)?;
    action.run(journal()?, cues, set_cues, |state| {
        save(w!("RestoreCuesOff"), state as u32)
    })
}
fn set_cues(enable: bool) -> Result<()> {
    if unsafe {
        SystemParametersInfoW(
            SPI_SETKEYBOARDCUES,
            0,
            usize::from(enable) as *mut _,
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
    } == 0
    {
        return Err(io::Error::last_os_error().into());
    }
    Ok(())
}
pub fn system_info(tx: std::sync::mpsc::Sender<super::data::Readings>) {
    #[derive(serde::Deserialize)]
    #[serde(rename_all = "PascalCase")]
    struct Os {
        build_number: String,
        version: String,
    }
    #[derive(serde::Deserialize)]
    #[serde(rename_all = "PascalCase")]
    struct Computer {
        manufacturer: Option<String>,
        model: Option<String>,
    }
    let mut values = std::array::from_fn(|_| ValueState::Failed);
    let Ok(conn) = wmi::WMIConnection::new() else {
        return;
    };
    if let Ok(mut rows) =
        conn.raw_query::<Os>("SELECT BuildNumber, Version FROM Win32_OperatingSystem")
        && rows.len() == 1
    {
        let os = rows.remove(0);
        values[0] = if os.build_number.parse::<u32>().is_ok() {
            ValueState::Present(os.build_number)
        } else {
            ValueState::Invalid
        };
        values[1] = super::data::description(Some(os.version));
    }
    if tx.send(values.clone()).is_err() {
        return;
    }
    if let Ok(mut rows) =
        conn.raw_query::<Computer>("SELECT Manufacturer, Model FROM Win32_ComputerSystem")
        && rows.len() == 1
    {
        let pc = rows.remove(0);
        values[2] = super::data::description(pc.manufacturer);
        values[3] = super::data::description(pc.model);
    }
    use super::data::{models, total};
    #[derive(serde::Deserialize)]
    #[serde(rename_all = "PascalCase")]
    struct Processor {
        name: Option<String>,
        number_of_cores: Option<u32>,
    }
    #[derive(serde::Deserialize)]
    struct Memory {
        #[serde(rename = "Capacity")]
        capacity: Option<u64>,
    }
    #[derive(serde::Deserialize)]
    struct Board {
        #[serde(rename = "Product")]
        product: Option<String>,
    }
    #[derive(serde::Deserialize)]
    struct Firmware {
        #[serde(rename = "SMBIOSBIOSVersion")]
        version: Option<String>,
    }
    #[derive(serde::Deserialize)]
    struct Video {
        #[serde(rename = "Name")]
        name: Option<String>,
    }
    if tx.send(values.clone()).is_err() {
        return;
    }
    if let Ok(rows) = conn.raw_query::<Processor>("SELECT Name, NumberOfCores FROM Win32_Processor")
    {
        values[5] = total(rows.iter().map(|p| p.number_of_cores.map(u64::from)), 1);
        values[4] = models(rows.into_iter().map(|p| p.name));
    }
    if tx.send(values.clone()).is_err() {
        return;
    }
    if let Ok(rows) = conn.raw_query::<Memory>("SELECT Capacity FROM Win32_PhysicalMemory") {
        values[6] = total(rows.into_iter().map(|m| m.capacity), 1024);
    }
    if tx.send(values.clone()).is_err() {
        return;
    }
    if let Ok(rows) = conn.raw_query::<Board>("SELECT Product FROM Win32_BaseBoard") {
        values[7] = models(rows.into_iter().map(|b| b.product));
    }
    if tx.send(values.clone()).is_err() {
        return;
    }
    if let Ok(rows) = conn.raw_query::<Firmware>("SELECT SMBIOSBIOSVersion FROM Win32_BIOS") {
        values[8] = models(rows.into_iter().map(|b| b.version));
    }
    if tx.send(values.clone()).is_err() {
        return;
    }
    if let Ok(rows) = conn.raw_query::<Video>("SELECT Name FROM Win32_VideoController") {
        values[9] = models(rows.into_iter().map(|v| v.name));
    }
    let _ = tx.send(values);
}
fn known_folder(id: &windows::core::GUID) -> Result<PathBuf> {
    unsafe {
        let p = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None)?;
        let path = p.to_string();
        CoTaskMemFree(Some(p.0.cast()));
        Ok(PathBuf::from(path?))
    }
}
pub fn shortcut(action: Option<bool>) -> Result<bool> {
    shortcut_at(&known_folder(&FOLDERID_Programs)?, action)
}
fn shortcut_at(folder: &std::path::Path, action: Option<bool>) -> Result<bool> {
    let path = folder.join("VEIL.lnk");
    let exe = std::env::current_exe()?;
    let link: IShellLinkW = unsafe { CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)? };
    let file: IPersistFile = link.cast()?;
    let exists = match fs::symlink_metadata(&path) {
        Ok(meta) if meta.is_file() => true,
        Ok(_) => return Err("Unexpected shortcut file type".into()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => false,
        Err(e) => return Err(e.into()),
    };
    if exists {
        let mut target = [0u16; 32768];
        unsafe {
            file.Load(&HSTRING::from(path.as_os_str()), STGM_READ)?;
            link.GetPath(&mut target, null_mut(), SLGP_RAWPATH.0 as u32)?;
            let mut args = [0u16; 256];
            link.GetArguments(&mut args)?;
            if args[0] != 0 {
                return Err("Unexpected shortcut arguments".into());
            }
        }
        let len = target.iter().position(|v| *v == 0).ok_or("Invalid link")?;
        if std::path::Path::new(&String::from_utf16(&target[..len])?) != exe {
            return Err("Different shortcut target".into());
        }
    }
    match action {
        None => return Ok(exists),
        Some(v) if v == exists => return Ok(exists),
        Some(true) => {
            let staging = folder.join(format!(".veil-{:?}", unsafe { CoCreateGuid()? }));
            fs::create_dir(&staging)?;
            let temp = staging.join("VEIL.lnk");
            let result = (|| -> Result<()> {
                unsafe {
                    link.SetPath(&HSTRING::from(exe.as_os_str()))?;
                    file.Save(&HSTRING::from(temp.as_os_str()), false)?;
                    // Publish without overwriting a shortcut created by another process
                    windows::Win32::Storage::FileSystem::MoveFileW(
                        &HSTRING::from(temp.as_os_str()),
                        &HSTRING::from(path.as_os_str()),
                    )?;
                }
                Ok(())
            })();
            if result.is_err()
                && let Err(e) = fs::remove_file(temp)
                && e.kind() != io::ErrorKind::NotFound
            {
                return Err(format!(
                    "Shortcut staging cleanup failed ({e}), install result {result:?}"
                )
                .into());
            }
            fs::remove_dir(staging)?;
            result?;
        }
        Some(false) => fs::remove_file(path)?,
    }
    let actual = shortcut_at(folder, None)?;
    if Some(actual) != action {
        return Err("Shortcut verification failed".into());
    }
    Ok(actual)
}

#[test]
fn shortcut_repair_and_removal_are_scoped() -> Result<()> {
    unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).ok()? };
    let dir = std::env::temp_dir().join(format!("veil-shortcut-test-{}", std::process::id()));
    fs::create_dir(&dir)?;
    let path = dir.join("VEIL.lnk");
    let interrupted = dir.join(format!(".veil-{}", std::process::id()));
    fs::create_dir(&interrupted)?;
    let leftover = interrupted.join("VEIL.lnk");
    fs::write(&leftover, b"unrelated")?;
    let run = |action| shortcut_at(&dir, action);
    assert!(!run(None)?);
    assert!(run(Some(true))?);
    let original = fs::read(&path)?;
    assert!(run(Some(true))?);
    assert_eq!(fs::read(&path)?, original);
    fs::remove_file(&path)?;
    assert!(run(Some(true))?);
    assert!(!run(Some(false))?);
    assert!(!run(Some(false))?);
    fs::write(&path, b"unrelated")?;
    for action in [None, Some(true), Some(false)] {
        assert!(run(action).is_err());
    }
    assert_eq!(fs::read(&path)?, b"unrelated");
    fs::remove_file(path)?;
    assert_eq!(fs::read(&leftover)?, b"unrelated");
    fs::remove_file(leftover)?;
    fs::remove_dir(interrupted)?;
    fs::remove_dir(dir)?;
    unsafe { CoUninitialize() };
    Ok(())
}

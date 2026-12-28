use std::{fs, io, path::PathBuf, ptr::null_mut};
use veil_core::ValueState;
use veil_platform::profiles::{Request, execute};
use windows::{
    Win32::{System::Com::*, UI::Shell::*},
    core::{HSTRING, Interface},
};
use windows_sys::{
    Win32::{System::Registry::*, UI::WindowsAndMessaging::*},
    core::w,
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
pub fn change() -> Result<()> {
    let scope = "veil.current";
    let list = execute(Request::List).map_err(|e| format!("{e:?}"))?;
    let req = match list.iter().find(|s| s.scope == scope) {
        Some(s) => Request::Rotate(&s.id, s.revision),
        None => Request::Create(scope),
    };
    execute(req).map_err(|e| format!("{e:?}"))?;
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
pub fn managed() -> Result<bool> {
    Ok(preference(w!("RestoreCuesOff"))? == 1)
}
pub fn adjust(enable: bool) -> Result<()> {
    if managed()? == enable {
        return Err("Adjustment record changed".into());
    }
    if cues()? == enable {
        if !enable {
            return save(w!("RestoreCuesOff"), 0);
        }
        return Err("Setting changed".into());
    }
    if enable {
        save(w!("RestoreCuesOff"), 1)?
    }
    if unsafe {
        SystemParametersInfoW(
            SPI_SETKEYBOARDCUES,
            0,
            usize::from(enable) as *mut _,
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
    } == 0
    {
        let error = io::Error::last_os_error();
        if enable && matches!(cues(), Ok(false)) {
            save(w!("RestoreCuesOff"), 0)?
        }
        return Err(error.into());
    }
    if cues()? != enable {
        return Err("Verification failed".into());
    }
    if !enable {
        save(w!("RestoreCuesOff"), 0)?
    }
    Ok(())
}
pub fn build() -> ValueState {
    #[derive(serde::Deserialize)]
    struct Os {
        #[serde(rename = "BuildNumber")]
        build: String,
    }
    let result = wmi::WMIConnection::new()
        .and_then(|conn| conn.raw_query::<Os>("SELECT BuildNumber FROM Win32_OperatingSystem"));
    match result {
        Ok(mut rows) if rows.len() == 1 => match rows.remove(0).build {
            s if s.parse::<u32>().is_ok() => ValueState::Present(s),
            _ => ValueState::Invalid,
        },
        _ => ValueState::Failed,
    }
}
fn programs() -> Result<PathBuf> {
    unsafe {
        let p = SHGetKnownFolderPath(&FOLDERID_Programs, KF_FLAG_DEFAULT, None)?;
        let path = p.to_string();
        CoTaskMemFree(Some(p.0.cast()));
        Ok(PathBuf::from(path?))
    }
}
pub fn shortcut(action: Option<bool>) -> Result<bool> {
    let folder = programs()?;
    let path = folder.join("VEIL.lnk");
    let exe = std::env::current_exe()?;
    let link: IShellLinkW = unsafe { CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)? };
    let file: IPersistFile = link.cast()?;
    let exists = path.try_exists()?;
    if exists {
        let mut target = [0u16; 32768];
        unsafe {
            file.Load(&HSTRING::from(path.as_os_str()), STGM_READ)?;
            link.GetPath(&mut target, null_mut(), SLGP_RAWPATH.0 as u32)?;
        }
        let len = target.iter().position(|v| *v == 0).ok_or("Invalid link")?;
        if std::path::Path::new(&String::from_utf16(&target[..len])?) != exe {
            return Err("Different shortcut target".into());
        }
    }
    match action {
        None => return Ok(exists),
        Some(v) if v == exists => return Err("Shortcut changed".into()),
        Some(true) => {
            let staging = folder.join(format!(".veil-{}", std::process::id()));
            fs::create_dir(&staging)?;
            let temp = staging.join("VEIL.lnk");
            let result = (|| -> Result<()> {
                unsafe {
                    link.SetPath(&HSTRING::from(exe.as_os_str()))?;
                    file.Save(&HSTRING::from(temp.as_os_str()), false)?;
                }
                fs::hard_link(&temp, &path)?;
                Ok(())
            })();
            let _ = fs::remove_file(temp);
            let _ = fs::remove_dir(staging);
            result?;
        }
        Some(false) => fs::remove_file(path)?,
    }
    let actual = shortcut(None)?;
    if Some(actual) != action {
        return Err("Shortcut verification failed".into());
    }
    Ok(actual)
}

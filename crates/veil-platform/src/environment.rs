use veil_core::ValueState::{self, *};

fn optional_state(code: Option<u32>) -> ValueState {
    match code {
        Some(1) => Present("Enabled".into()),
        Some(2) => Present("Disabled".into()),
        Some(3) => Present("Absent".into()),
        Some(4) | None => Missing,
        _ => Invalid,
    }
}

fn virtualization_state(code: Option<u32>) -> ValueState {
    match code {
        Some(0) => Present("Disabled".into()),
        Some(1) => Present("EnabledNotRunning".into()),
        Some(2) => Present("Running".into()),
        None => Missing,
        _ => Invalid,
    }
}

fn capability(values: Option<&[u32]>, id: u32) -> ValueState {
    match values {
        None | Some([]) => Missing,
        Some(list) if list.len() > 1 && list.contains(&0) => Invalid,
        Some(list) => Present(list.contains(&id).to_string()),
    }
}

#[test]
fn installation_runtime_and_missing_capabilities_stay_distinct() {
    assert_eq!(optional_state(Some(1)), Present("Enabled".into()));
    assert_eq!(
        virtualization_state(Some(1)),
        Present("EnabledNotRunning".into())
    );
    assert_eq!(optional_state(Some(4)), Missing);
    assert_eq!(virtualization_state(Some(3)), Invalid);
    assert_eq!(capability(None, 2), Missing);
    assert_eq!(capability(Some(&[]), 2), Missing);
    assert_eq!(capability(Some(&[0, 2]), 2), Invalid);
    assert_eq!(capability(Some(&[1, 2]), 2), Present("true".into()));
    assert_eq!(capability(Some(&[1, 2]), 3), Present("false".into()));
}

#[cfg(all(windows, target_arch = "x86_64"))]
pub(crate) mod native {
    use super::*;
    use serde::Deserialize;
    use std::{
        sync::mpsc,
        thread,
        time::{Duration, Instant},
    };
    use windows::Win32::System::{
        Com::{CLSCTX_INPROC_SERVER, CoCreateInstance},
        UpdateAgent::{ISystemInformation, SystemInformation},
    };
    use wmi::{WMIConnection, WMIError};

    #[derive(Deserialize)]
    #[serde(rename_all = "PascalCase")]
    struct Computer {
        hypervisor_present: Option<bool>,
    }

    #[derive(Deserialize)]
    #[serde(rename_all = "PascalCase")]
    struct Feature {
        name: String,
        install_state: Option<u32>,
    }

    #[derive(Deserialize)]
    #[serde(rename_all = "PascalCase")]
    struct Guard {
        virtualization_based_security_status: Option<u32>,
        security_services_running: Option<Vec<u32>>,
        available_security_properties: Option<Vec<u32>>,
        code_integrity_policy_enforcement_status: Option<u32>,
    }

    fn error(e: &WMIError) -> ValueState {
        match e {
            WMIError::HResultError { hres } => match *hres as u32 {
                0x80070005 | 0x80041003 => AccessDenied,
                0x8004100e | 0x80041010 => Unsupported,
                _ => Failed,
            },
            _ => Failed,
        }
    }

    fn single<T>(rows: Result<Vec<T>, WMIError>) -> Result<T, ValueState> {
        let mut rows = rows.map_err(|e| error(&e))?;
        match rows.len() {
            0 => Err(Missing),
            1 => Ok(rows.pop().unwrap()),
            _ => Err(Invalid),
        }
    }

    fn reboot() -> ValueState {
        // SAFETY: WMI initializes COM on this worker and the interface stays on it
        let result = unsafe {
            CoCreateInstance::<_, ISystemInformation>(
                &SystemInformation,
                None,
                CLSCTX_INPROC_SERVER,
            )
            .and_then(|info| info.RebootRequired())
        };
        match result {
            Ok(flag) => Present(flag.as_bool().to_string()),
            Err(e) => error(&e.into()),
        }
    }

    const FIELDS: [(&str, &str); 9] = [
        ("hypervisor.present", "Win32_ComputerSystem"),
        ("updates.reboot_required", "ISystemInformation"),
        ("security.vbs", "Win32_DeviceGuard"),
        ("security.memory_integrity_running", "Win32_DeviceGuard"),
        ("security.dma_protection_available", "Win32_DeviceGuard"),
        ("security.code_integrity_policy", "Win32_DeviceGuard"),
        ("feature.hyper_v", "Win32_OptionalFeature"),
        ("feature.wsl", "Win32_OptionalFeature"),
        ("feature.virtual_machine_platform", "Win32_OptionalFeature"),
    ];

    fn query(tx: mpsc::Sender<ValueState>) {
        let cim = WMIConnection::new();
        let hypervisor = match &cim {
            Ok(conn) => single::<Computer>(
                conn.raw_query("SELECT HypervisorPresent FROM Win32_ComputerSystem"),
            )
            .map(|row| {
                row.hypervisor_present
                    .map_or(Missing, |v| Present(v.to_string()))
            })
            .unwrap_or_else(|e| e),
            Err(e) => error(e),
        };
        if tx.send(hypervisor).is_err() || tx.send(reboot()).is_err() {
            return;
        }
        let connection = WMIConnection::with_namespace_path(r"ROOT\Microsoft\Windows\DeviceGuard");
        let guard = single::<Guard>(connection.and_then(|conn| {
            conn.raw_query(
                "SELECT VirtualizationBasedSecurityStatus, SecurityServicesRunning, \
                            AvailableSecurityProperties, CodeIntegrityPolicyEnforcementStatus \
                            FROM Win32_DeviceGuard",
            )
        }));
        let fields = match guard {
            Err(e) => std::array::from_fn(|_| e.clone()),
            Ok(row) => [
                virtualization_state(row.virtualization_based_security_status),
                capability(row.security_services_running.as_deref(), 2),
                capability(row.available_security_properties.as_deref(), 3),
                match row.code_integrity_policy_enforcement_status {
                    Some(0) => Present("Off".into()),
                    Some(1) => Present("Audit".into()),
                    Some(2) => Present("Enforced".into()),
                    Some(_) => Invalid,
                    None => Missing,
                },
            ],
        };
        for value in fields {
            if tx.send(value).is_err() {
                return;
            }
        }
        let features = match cim {
            Ok(conn) => conn.raw_query::<Feature>(
                "SELECT Name, InstallState FROM Win32_OptionalFeature \
                  WHERE Name='Microsoft-Hyper-V-All' OR Name='Microsoft-Windows-Subsystem-Linux' \
                  OR Name='VirtualMachinePlatform'",
            ),
            Err(e) => Err(e),
        };
        for name in [
            "Microsoft-Hyper-V-All",
            "Microsoft-Windows-Subsystem-Linux",
            "VirtualMachinePlatform",
        ] {
            let value = match &features {
                Err(e) => error(e),
                Ok(rows) => {
                    let mut found = rows.iter().filter(|r| r.name.eq_ignore_ascii_case(name));
                    match (found.next(), found.next()) {
                        (Some(row), None) => optional_state(row.install_state),
                        (None, None) => Missing,
                        _ => Invalid,
                    }
                }
            };
            if tx.send(value).is_err() {
                return;
            }
        }
    }

    pub(crate) fn collect(mut emit: impl FnMut(&str, &str, ValueState)) {
        // The CLI owns one worker per invocation and exits even if a provider stalls
        let deadline = Instant::now() + Duration::from_secs(8);
        let (tx, rx) = mpsc::channel();
        let _worker = thread::Builder::new().spawn(move || query(tx));
        let mut results = std::iter::from_fn(|| {
            rx.recv_timeout(deadline.saturating_duration_since(Instant::now()))
                .ok()
        })
        .fuse();
        for (field, source) in FIELDS {
            emit(field, source, results.next().unwrap_or(Failed));
        }
    }
}

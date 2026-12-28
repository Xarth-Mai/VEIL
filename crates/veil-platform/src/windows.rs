use super::Report;
use std::{
    ptr::null_mut,
    time::{SystemTime, UNIX_EPOCH},
};
use veil_core::{Freshness, Observation, Semantic, Snapshot, ValueState};
use windows_sys::{
    Win32::{
        Devices::DeviceAndDriverInstallation::*,
        Foundation::{
            ERROR_ACCESS_DENIED, ERROR_FILE_NOT_FOUND, ERROR_NO_MORE_ITEMS, ERROR_NOT_SUPPORTED,
            ERROR_SUCCESS,
        },
        NetworkManagement::IpHelper::{
            FreeMibTable, GetIfTable2, GetIpStatisticsEx, MIB_IPSTATS_LH,
        },
        Networking::WinSock::{AF_INET, AF_INET6},
        Storage::FileSystem::GetLogicalDrives,
        System::{
            Power::{GetPwrCapabilities, SYSTEM_POWER_CAPABILITIES},
            Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW},
            SystemInformation::{
                FirmwareTypeBios, FirmwareTypeUefi, GetFirmwareType,
                GetPhysicallyInstalledSystemMemory,
            },
            Threading::{
                ALL_PROCESSOR_GROUPS, GetActiveProcessorCount, IsProcessorFeaturePresent,
                PF_VIRT_FIRMWARE_ENABLED,
            },
        },
        UI::WindowsAndMessaging::{GetSystemMetrics, SM_CMONITORS},
    },
    core::{GUID, w},
};

fn error(code: u32) -> ValueState {
    match code {
        ERROR_ACCESS_DENIED => ValueState::AccessDenied,
        ERROR_FILE_NOT_FOUND => ValueState::Missing,
        ERROR_NOT_SUPPORTED => ValueState::Unsupported,
        _ => ValueState::Failed,
    }
}

fn last_error() -> ValueState {
    error(
        std::io::Error::last_os_error()
            .raw_os_error()
            .unwrap_or_default() as u32,
    )
}

fn build() -> Result<u32, ValueState> {
    let mut buffer = [0u16; 16];
    let mut bytes = size_of_val(&buffer) as u32;
    // SAFETY: static terminated names and a writable UTF-16 buffer sized in bytes
    let result = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            w!("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion"),
            w!("CurrentBuildNumber"),
            RRF_RT_REG_SZ,
            null_mut(),
            buffer.as_mut_ptr().cast(),
            &mut bytes,
        )
    };
    if result != ERROR_SUCCESS {
        return Err(error(result));
    }
    let digits = buffer[..bytes as usize / 2]
        .strip_suffix(&[0])
        .ok_or(ValueState::Invalid)?;
    String::from_utf16_lossy(digits)
        .parse()
        .ok()
        .filter(|n| *n > 0)
        .ok_or(ValueState::Invalid)
}

fn interfaces(family: u16) -> ValueState {
    let mut stats = MIB_IPSTATS_LH::default();
    // SAFETY: stats is writable and the call retains no pointers
    match unsafe { GetIpStatisticsEx(&mut stats, family.into()) } {
        ERROR_SUCCESS => ValueState::Present(stats.dwNumIf.to_string()),
        code => error(code),
    }
}

fn class_count(class: &GUID) -> ValueState {
    // SAFETY: one valid setup class, a sized output record and a single release after enumeration
    unsafe {
        let set = SetupDiGetClassDevsW(class, std::ptr::null(), null_mut(), DIGCF_PRESENT);
        if set == -1 {
            return last_error();
        }
        let mut device = SP_DEVINFO_DATA {
            cbSize: size_of::<SP_DEVINFO_DATA>() as u32,
            ..Default::default()
        };
        let mut count = 0;
        let result = loop {
            if SetupDiEnumDeviceInfo(set, count, &mut device) == 0 {
                let code = std::io::Error::last_os_error()
                    .raw_os_error()
                    .unwrap_or_default() as u32;
                break if code == ERROR_NO_MORE_ITEMS {
                    ValueState::Present(count.to_string())
                } else {
                    error(code)
                };
            }
            if count == 4096 {
                break ValueState::Failed;
            }
            count += 1;
        };
        if SetupDiDestroyDeviceInfoList(set) == 0 {
            return last_error();
        }
        result
    }
}

fn network_rows(mut emit: impl FnMut(ValueState)) {
    const LIMIT: usize = 512;
    let mut table = null_mut();
    // SAFETY: Windows initializes the table pointer on success
    let code = unsafe { GetIfTable2(&mut table) };
    if code != ERROR_SUCCESS {
        emit(error(code));
        return;
    }
    if table.is_null() {
        emit(ValueState::Failed);
        return;
    }
    // SAFETY: the API supplies NumEntries contiguous rows, valid until FreeMibTable
    unsafe {
        let count = (*table).NumEntries as usize;
        let rows = (&raw const (*table).Table)
            .cast::<windows_sys::Win32::NetworkManagement::IpHelper::MIB_IF_ROW2>();
        for index in 0..count.min(LIMIT) {
            let row = &*rows.add(index);
            emit(super::interface_summary(row.Type, row.Mtu, row.OperStatus));
        }
        FreeMibTable(table.cast());
        if count > LIMIT {
            emit(ValueState::Failed);
        } else if count == 0 {
            emit(ValueState::Missing);
        }
    }
}

pub fn collect(report: Report) -> Snapshot {
    use Semantic::{Capability, RuntimeState, Topology};
    use ValueState::{Invalid, Present, Unsupported};

    let captured_at = SystemTime::now();
    let version = build();
    let mut observations = Vec::new();
    let mut record = |field: &str, semantic, source: &str, value_state| {
        observations.push(Observation {
            device_ref: None,
            field: field.into(),
            semantic,
            source: source.into(),
            scope: "host".into(),
            value_state,
            observed_at: SystemTime::now(),
            freshness: Freshness::Fresh,
        });
    };
    record(
        "windows.build",
        RuntimeState,
        "CurrentBuildNumber",
        match &version {
            Ok(n) => Present(n.to_string()),
            Err(e) => e.clone(),
        },
    );
    if report != Report::Environment {
        // SAFETY: documented scalar arguments and stack-local output buffers
        unsafe {
            let processors = GetActiveProcessorCount(ALL_PROCESSOR_GROUPS);
            record(
                "cpu.logical_active",
                Topology,
                "GetActiveProcessorCount",
                if processors == 0 {
                    last_error()
                } else {
                    Present(processors.to_string())
                },
            );
            let mut kib = 0;
            record(
                "memory.installed_kib",
                Capability,
                "GetPhysicallyInstalledSystemMemory",
                if GetPhysicallyInstalledSystemMemory(&mut kib) == 0 {
                    last_error()
                } else if kib == 0 {
                    Invalid
                } else {
                    Present(kib.to_string())
                },
            );
            let mut firmware = 0;
            record(
                "firmware.type",
                Capability,
                "GetFirmwareType",
                if GetFirmwareType(&mut firmware) == 0 {
                    last_error()
                } else if firmware == FirmwareTypeUefi {
                    Present("UEFI".into())
                } else if firmware == FirmwareTypeBios {
                    Present("BIOS".into())
                } else {
                    Unsupported
                },
            );
            let drives = GetLogicalDrives();
            record(
                "storage.logical_drives",
                Topology,
                "GetLogicalDrives",
                if drives == 0 {
                    last_error()
                } else {
                    Present(drives.count_ones().to_string())
                },
            );
            let monitors = GetSystemMetrics(SM_CMONITORS);
            record(
                "display.monitors",
                Topology,
                "GetSystemMetrics",
                if monitors <= 0 {
                    ValueState::Failed
                } else {
                    Present(monitors.to_string())
                },
            );
        }
        record(
            "ipv4.interfaces",
            Topology,
            "GetIpStatisticsEx",
            interfaces(AF_INET),
        );
        record(
            "ipv6.interfaces",
            Topology,
            "GetIpStatisticsEx",
            interfaces(AF_INET6),
        );
        for (field, class) in [
            ("pnp.diskdrive", GUID_DEVCLASS_DISKDRIVE),
            ("pnp.display", GUID_DEVCLASS_DISPLAY),
            ("pnp.usb", GUID_DEVCLASS_USB),
            ("pnp.bluetooth", GUID_DEVCLASS_BLUETOOTH),
            ("pnp.media", GUID_DEVCLASS_MEDIA),
            ("pnp.battery", GUID_DEVCLASS_BATTERY),
        ] {
            record(
                field,
                Topology,
                "SetupDiEnumDeviceInfo",
                class_count(&class),
            );
        }
        network_rows(|state| record("network.interface", RuntimeState, "GetIfTable2", state));
    }
    if report != Report::Inventory {
        let mut power = SYSTEM_POWER_CAPABILITIES::default();
        // SAFETY: writable output lives for the duration of the call
        let available = unsafe { GetPwrCapabilities(&mut power) };
        for (field, value) in [
            ("sleep.s3", power.SystemS3),
            ("sleep.s4", power.SystemS4),
            ("sleep.modern_standby", power.AoAc),
        ] {
            record(
                field,
                Capability,
                "GetPwrCapabilities",
                if available {
                    Present(value.to_string())
                } else {
                    ValueState::Failed
                },
            );
        }
        // SAFETY: scalar feature query with no pointer arguments
        let enabled = unsafe { IsProcessorFeaturePresent(PF_VIRT_FIRMWARE_ENABLED) };
        record(
            "cpu.firmware_virtualization_reported",
            RuntimeState,
            "IsProcessorFeaturePresent",
            Present((enabled != 0).to_string()),
        );
        super::environment::native::collect(|field, source, state| {
            let kind = if matches!(
                field,
                "security.dma_protection_available"
                    | "security.secure_boot_available"
                    | "security.tpm_version"
            ) {
                Capability
            } else {
                RuntimeState
            };
            record(field, kind, source, state);
        });
    }
    Snapshot {
        schema_version: 1,
        capture_id: format!(
            "{}-{}",
            std::process::id(),
            captured_at
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        ),
        captured_at,
        platform_build: version.ok(),
        observations,
    }
}

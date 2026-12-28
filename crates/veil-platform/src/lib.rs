#[cfg(any(test, all(windows, target_arch = "x86_64")))]
mod environment;
use veil_core::Snapshot;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Report {
    Inventory,
    Environment,
    Doctor,
}

#[cfg(all(windows, target_arch = "x86_64"))]
mod windows;

pub fn collect(report: Report) -> Option<Snapshot> {
    #[cfg(all(windows, target_arch = "x86_64"))]
    return Some(windows::collect(report));

    #[cfg(not(all(windows, target_arch = "x86_64")))]
    {
        let _ = report;
        None
    }
}

#[cfg(any(test, all(windows, target_arch = "x86_64")))]
fn interface_summary(kind: u32, mtu: u32, status: i32) -> veil_core::ValueState {
    use veil_core::ValueState;
    if kind == 0 || mtu == 0 || !(1..=7).contains(&status) {
        return ValueState::Invalid;
    }
    ValueState::Present(format!("type={kind} mtu={mtu} oper_status={status}"))
}

#[test]
fn interface_rows_expose_only_numeric_properties() {
    use veil_core::ValueState;
    assert_eq!(
        interface_summary(6, 1500, 1),
        ValueState::Present("type=6 mtu=1500 oper_status=1".into())
    );
    for (kind, mtu, status) in [(0, 1500, 1), (6, 0, 1), (6, 1500, 8)] {
        assert_eq!(interface_summary(kind, mtu, status), ValueState::Invalid);
    }
}

pub mod profiles;

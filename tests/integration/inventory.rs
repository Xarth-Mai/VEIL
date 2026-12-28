#[path = "../fixtures/inventory.rs"]
mod inventory;

use veil_core::{Freshness, ValueState};

#[test]
fn diagnostics_hide_values_but_preserve_failure_states() {
    let snapshot = inventory::partial_snapshot();
    let diagnostics: Vec<_> = snapshot
        .observations
        .iter()
        .map(|item| format!("{:?}", item.value_state))
        .collect();
    assert_eq!(
        diagnostics,
        ["Present(<redacted>)", "Missing", "AccessDenied"]
    );
    assert_ne!(
        snapshot.observations[1].value_state,
        ValueState::Present(String::new())
    );
    assert_eq!(snapshot.observations[0].freshness, Freshness::Cached);
}

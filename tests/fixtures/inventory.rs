use std::time::{Duration, UNIX_EPOCH};
use veil_core::{Freshness, Observation, Semantic, Snapshot, ValueState};

pub fn partial_snapshot() -> Snapshot {
    let captured_at = UNIX_EPOCH + Duration::from_secs(1_800_000_000);
    let observation = |device: &str, value_state| Observation {
        device_ref: Some(device.into()),
        field: "serial".into(),
        semantic: Semantic::PhysicalIdentity,
        source: "synthetic".into(),
        scope: "fixture".into(),
        value_state,
        observed_at: captured_at,
        freshness: Freshness::Fresh,
    };
    Snapshot {
        schema_version: 1,
        capture_id: "sample".into(),
        captured_at,
        platform_build: None,
        observations: vec![
            Observation {
                freshness: Freshness::Cached,
                observed_at: captured_at - Duration::from_secs(60),
                ..observation("a", ValueState::Present("synthetic-serial".into()))
            },
            observation("b", ValueState::Missing),
            observation("c", ValueState::AccessDenied),
        ],
    }
}

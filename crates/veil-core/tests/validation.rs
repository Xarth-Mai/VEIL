use std::time::UNIX_EPOCH;
use veil_core::{
    Freshness, Mapping, Observation, Profile, ProfileState, Semantic, Snapshot,
    ValidationStatus::*, ValueState,
};

fn profile() -> Profile {
    Profile {
        schema_version: 1,
        profile_id: "test".into(),
        scope_id: "app".into(),
        revision: 2,
        derivation_version: 1,
        created_at: UNIX_EPOCH,
        state: ProfileState::Active,
        mappings: vec![Mapping {
            device_ref: "device".into(),
            field: "id".into(),
            pseudonym: "sample".into(),
        }],
    }
}

fn reading(source: &str, value: &str) -> Observation {
    Observation {
        device_ref: Some("device".into()),
        field: "id".into(),
        semantic: Semantic::ApplicationPseudonym,
        scope: "app".into(),
        source: source.into(),
        value_state: ValueState::Present(value.into()),
        observed_at: UNIX_EPOCH,
        freshness: Freshness::Fresh,
    }
}

fn snapshot(observations: Vec<Observation>) -> Snapshot {
    Snapshot {
        schema_version: 1,
        capture_id: "capture".into(),
        captured_at: UNIX_EPOCH,
        platform_build: None,
        observations,
    }
}

#[test]
fn only_comparable_evidence_can_establish_a_match() {
    let mut data = snapshot(vec![
        Observation {
            semantic: Semantic::PhysicalIdentity,
            ..reading("physical", "native")
        },
        Observation {
            scope: "other".into(),
            ..reading("other", "different")
        },
        Observation {
            device_ref: None,
            ..reading("ambiguous", "different")
        },
        Observation {
            field: "another".into(),
            ..reading("field", "different")
        },
        Observation {
            device_ref: Some("other".into()),
            ..reading("other-device", "different")
        },
    ]);
    let check = |s: &Snapshot| profile().validate_mapping("app", 2, "device", "id", &["a"], s);
    assert_eq!(check(&data).status, Unknown);
    data.observations.push(reading("a", "sample"));
    assert_eq!(check(&data).status, Consistent);
    assert_eq!(check(&data).evidence_refs, ["capture#5"]);
    data.observations.push(reading("b", "different"));
    assert_eq!(check(&data).status, Mismatch);
    data.observations.reverse();
    assert_eq!(check(&data).status, Mismatch);
}

#[test]
fn incomplete_or_duplicate_evidence_cannot_pass() {
    let check = |items| {
        profile()
            .validate_mapping("app", 2, "device", "id", &["a"], &snapshot(items))
            .status
    };
    for state in [
        ValueState::Missing,
        ValueState::Failed,
        ValueState::Invalid,
        ValueState::AccessDenied,
        ValueState::Present(String::new()),
    ] {
        assert_eq!(
            check(vec![
                reading("a", "sample"),
                Observation {
                    value_state: state,
                    ..reading("b", "")
                }
            ]),
            Unknown
        );
    }
    for freshness in [Freshness::Cached, Freshness::Stale] {
        assert_eq!(
            check(vec![Observation {
                freshness,
                ..reading("a", "different")
            }]),
            Unknown
        );
    }
    assert_eq!(
        check(vec![reading("a", "sample"), reading("a", "sample")]),
        Unknown
    );
    assert_eq!(
        check(vec![Observation {
            value_state: ValueState::Unsupported,
            ..reading("a", "")
        }]),
        Unsupported
    );
}

#[test]
fn inactive_wrong_scope_and_wrong_revision_expose_no_evidence() {
    let data = snapshot(vec![reading("a", "sample")]);
    let mut p = profile();
    for (scope, rev) in [("other", 2), ("app", 1)] {
        let result = p.validate_mapping(scope, rev, "device", "id", &["a"], &data);
        assert_eq!(result.status, Unknown);
        assert!(result.evidence_refs.is_empty());
    }
    for state in [ProfileState::Draft, ProfileState::Retired] {
        p.state = state;
        assert_eq!(
            p.validate_mapping("app", 2, "device", "id", &["a"], &data)
                .status,
            Unknown
        );
    }
}

#[test]
fn explicitly_unsupported_methods_do_not_vote() {
    let mut data = snapshot(vec![
        reading("a", "sample"),
        Observation {
            value_state: ValueState::Unsupported,
            ..reading("b", "")
        },
    ]);
    let check = |s: &Snapshot| profile().validate_mapping("app", 2, "device", "id", &["a", "b"], s);
    assert_eq!(check(&data).status, Consistent);
    data.observations[0] = reading("a", "different");
    assert_eq!(check(&data).status, Mismatch);
    data.schema_version = 2;
    assert_eq!(check(&data).status, Unsupported);
}

#[test]
fn duplicate_or_missing_mapping_never_selects_a_default() {
    let mut p = profile();
    let data = snapshot(vec![reading("a", "sample")]);
    p.mappings.extend(profile().mappings);
    for reason in ["invalid_mapping", "missing_mapping"] {
        let result = p.validate_mapping("app", 2, "device", "id", &["a"], &data);
        assert_eq!(result.status, Unknown);
        assert_eq!(result.reason_code, reason);
        assert!(result.evidence_refs.is_empty());
        p.mappings.clear();
    }
}

#[test]
fn missing_expected_methods_cannot_be_replaced_by_unrelated_success() {
    let mut data = snapshot(vec![reading("a", "sample")]);
    let check = |methods: &[&str], data: &Snapshot| {
        profile().validate_mapping("app", 2, "device", "id", methods, data)
    };
    for methods in [&[][..], &[""], &["a", "a"]] {
        assert_eq!(check(methods, &data).reason_code, "invalid_method_contract");
    }
    let methods = &["a", "b"];
    assert_eq!(check(methods, &data).status, Unknown);
    data.observations.push(reading("other", "sample"));
    assert_eq!(check(methods, &data).status, Unknown);
    data.observations[0] = reading("a", "different");
    assert_eq!(check(methods, &data).status, Mismatch);
    data.observations = vec![reading("b", "sample"), reading("a", "sample")];
    assert_eq!(check(methods, &data).status, Consistent);
}

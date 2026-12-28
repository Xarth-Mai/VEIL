use crate::{
    Freshness, Profile, ProfileState, Semantic, Snapshot, ValidationResult, ValidationStatus,
    ValueState,
};
use std::collections::HashSet;

impl Profile {
    /// Compare an already authorized mapping with independently collected evidence
    pub fn validate_mapping(
        &self,
        scope: &str,
        revision: u64,
        device: &str,
        field: &str,
        expected_methods: &[&str],
        snapshot: &Snapshot,
    ) -> ValidationResult {
        use ValidationStatus::{Consistent, Mismatch, Unknown, Unsupported};
        let mut result = ValidationResult {
            field: field.into(),
            scope: scope.into(),
            status: Unknown,
            evidence_refs: Vec::new(),
            reason_code: "profile_unavailable".into(),
        };
        if !matches!(self.state, ProfileState::Active)
            || self.scope_id != scope
            || self.revision != revision
            || [scope, device, field, &self.profile_id, &snapshot.capture_id]
                .iter()
                .any(|v| v.trim().is_empty())
        {
            return result;
        }
        if self.schema_version != 1 || snapshot.schema_version != 1 {
            result.status = Unsupported;
            result.reason_code = "unsupported_schema".into();
            return result;
        }
        let mut mappings = self
            .mappings
            .iter()
            .filter(|m| m.device_ref == device && m.field == field);
        let Some(mapping) = mappings.next() else {
            result.reason_code = "missing_mapping".into();
            return result;
        };
        if mapping.pseudonym.trim().is_empty() || mappings.next().is_some() {
            result.reason_code = "invalid_mapping".into();
            return result;
        }

        // The method contract comes from the caller, never from the evidence itself
        let mut pending = HashSet::new();
        if expected_methods.is_empty()
            || expected_methods
                .iter()
                .any(|&m| m.trim().is_empty() || !pending.insert(m))
        {
            result.reason_code = "invalid_method_contract".into();
            return result;
        }
        let mut incomplete = false;
        use crate::comparison::{Check, aggregate};
        let mut checks = Vec::new();
        for (index, item) in snapshot.observations.iter().enumerate() {
            if item.semantic != Semantic::ApplicationPseudonym
                || item.scope != scope
                || item.field != field
                || item.device_ref.as_deref() != Some(device)
            {
                continue;
            }
            result
                .evidence_refs
                .push(format!("{}#{index}", snapshot.capture_id));
            if item.freshness != Freshness::Fresh || item.source.trim().is_empty() {
                incomplete = true;
                continue;
            }
            if !pending.remove(item.source.as_str()) {
                incomplete = true;
            }
            checks.push(match &item.value_state {
                ValueState::Present(value) if value == &mapping.pseudonym => Check::Match,
                ValueState::Present(value) if !value.trim().is_empty() => Check::Mismatch,
                ValueState::Unsupported => Check::Unsupported,
                _ => Check::Incomplete,
            });
        }
        if incomplete || !pending.is_empty() {
            checks.push(Check::Incomplete)
        }
        let (status, reason) = match aggregate(checks) {
            Check::Mismatch => (Mismatch, "value_mismatch"),
            Check::Unsupported => (Unsupported, "unsupported_observation"),
            Check::Match => (Consistent, "fresh_match"),
            _ => (Unknown, "incomplete_evidence"),
        };
        result.status = status;
        result.reason_code = reason.into();
        result
    }
}

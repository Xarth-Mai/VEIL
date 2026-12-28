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

        let mut sources = HashSet::new();
        let mut incomplete = false;
        let mut mismatch = false;
        let mut unsupported = 0;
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
            if !sources.insert(&item.source) {
                incomplete = true;
            }
            match &item.value_state {
                ValueState::Present(value) if !value.trim().is_empty() => {
                    mismatch |= value != &mapping.pseudonym;
                }
                ValueState::Unsupported => unsupported += 1,
                _ => incomplete = true,
            }
        }
        let (status, reason) = if mismatch {
            (Mismatch, "value_mismatch")
        } else if incomplete || sources.is_empty() {
            (Unknown, "incomplete_evidence")
        } else if unsupported == sources.len() {
            (Unsupported, "unsupported_observation")
        } else if unsupported > 0 {
            (Unknown, "partial_support")
        } else {
            (Consistent, "fresh_match")
        };
        result.status = status;
        result.reason_code = reason.into();
        result
    }
}

#![forbid(unsafe_code)]

use std::time::SystemTime;
pub mod comparison;
mod validation;

pub struct Snapshot {
    pub schema_version: u32,
    pub capture_id: String,
    pub captured_at: SystemTime,
    pub platform_build: Option<u32>,
    pub observations: Vec<Observation>,
}

pub struct Observation {
    /// None when the device cannot be correlated reliably
    pub device_ref: Option<String>,
    pub field: String,
    pub semantic: Semantic,
    pub source: String,
    pub scope: String,
    pub value_state: ValueState,
    pub observed_at: SystemTime,
    pub freshness: Freshness,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Semantic {
    PhysicalIdentity,
    ApplicationPseudonym,
    Capability,
    Topology,
    RuntimeState,
    HistoricalRecord,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Freshness {
    Fresh,
    Cached,
    Stale,
}

// Keep diagnostic formatting limited to the state even for synthetic values
#[derive(Clone, PartialEq, Eq)]
pub enum ValueState {
    Present(String),
    Missing,
    Unsupported,
    AccessDenied,
    Invalid,
    Failed,
}

impl std::fmt::Debug for ValueState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Present(_) => "Present(<redacted>)",
            Self::Missing => "Missing",
            Self::Unsupported => "Unsupported",
            Self::AccessDenied => "AccessDenied",
            Self::Invalid => "Invalid",
            Self::Failed => "Failed",
        })
    }
}

pub struct Profile {
    pub schema_version: u32,
    pub profile_id: String,
    pub scope_id: String,
    pub revision: u64,
    pub derivation_version: u32,
    pub created_at: SystemTime,
    pub state: ProfileState,
    pub mappings: Vec<Mapping>,
}

pub struct Mapping {
    pub device_ref: String,
    pub field: String,
    pub pseudonym: String,
}

pub enum ProfileState {
    Draft,
    Active,
    Retired,
}

pub struct ValidationResult {
    pub field: String,
    pub scope: String,
    pub status: ValidationStatus,
    pub evidence_refs: Vec<String>,
    pub reason_code: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ValidationStatus {
    Native,
    Consistent,
    Mismatch,
    Unsupported,
    Unknown,
    Pending,
}

pub struct OperationPlan {
    pub operation_id: String,
    pub expected_revision: u64,
    pub steps: Vec<String>,
    pub preconditions: Vec<String>,
    pub restart_required: bool,
}

pub struct OperationResult {
    pub operation_id: String,
    pub status: OperationStatus,
    pub completed_steps: Vec<String>,
    pub error_code: Option<String>,
}

impl OperationResult {
    pub fn recovery_required(&self) -> bool {
        matches!(self.status, OperationStatus::RecoveryRequired)
    }
}

pub enum OperationStatus {
    Succeeded,
    Failed,
    RecoveryRequired,
}

#[test]
fn failure_after_successful_rollback_needs_no_further_recovery() {
    let mut result = OperationResult {
        operation_id: "sample".into(),
        status: OperationStatus::Failed,
        completed_steps: vec![],
        error_code: Some("install_failed".into()),
    };
    assert!(!result.recovery_required());
    result.status = OperationStatus::RecoveryRequired;
    assert!(result.recovery_required());
}

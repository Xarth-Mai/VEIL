# VEIL — Development handbook

**Version:** 0.2 draft  
**Status:** Pre-implementation; no capability or compatibility claim  
**Target:** Windows 11 x64, explicitly tested builds only  
**Audience:** Maintainers and authorized enterprise IT teams

Read [Product specification](SPEC.md), [Design system](DESIGN.md), [Motion specification](MOTION.md), and [Responsible use](RESPONSIBLE-USE.md) alongside this handbook.

## 1. Engineering contract

VEIL pursues best-effort minimization of unnecessary hardware identity disclosure in authorized enterprise workflows. Privacy coverage, consistency, stability, native functionality, and recovery are measured separately. An unsupported operation is not a successful one.

The initial implementation delivers native read-only inventory, scoped identity profiles, authorized application integration, local environment reporting, and reversible management of VEIL-owned components. An isolated managed workspace may be integrated when an appropriate supported boundary exists.

Arbitrary host-wide identity substitution and concealment from arbitrary user-mode or kernel-mode inspection are not established capabilities. A native Windows host with an untrusted kernel is outside the confidentiality guarantee. Do not add global interception, kernel tampering, concealed components, security-control bypass, or unsigned driver deployment to close this gap.

VEIL is an enterprise tool, not a gaming tool. Do not use it alongside games. Gaming compatibility, anti-cheat behavior, ban avoidance, non-detection, and game-specific adaptation are outside development, testing, and support scope.

### Priority and release gate

| ID | Priority | Requirement |
| --- | --- | --- |
| R01 | P0 | Explicit authorization and documented privacy boundary |
| R02 | P0 | Accurate inventory with source and freshness metadata |
| R03 | P0 | Stable scoped identifiers across restart, repair and supported upgrade |
| R04 | P0 | Equivalent observations agree or report a mismatch |
| R05 | P0 | Raw identity is restricted and redacted by default |
| R06 | P0 | Native devices, storage, IPv4/IPv6 and recovery remain functional |
| R07 | P0 | Verified, idempotent installation, repair and rollback |
| R08 | P0 | Unsupported capabilities and failed observations remain visible |
| R09 | P0 | Least privilege, authenticated administration and auditable changes |
| R10 | P1 | Repeatable standalone deployment on additional supported builds |
| R11 | P1 | Integration with an approved enterprise workspace |
| R12 | P2 | Enterprise image packaging using the same deployment engine |

P0 failures block a release. Track each capability as Planned, Implemented or Verified; mark implementation and verification separately when evidence is incomplete. Planned features do not count as passed tests.

## 2. Repository and ownership

Start with a small Rust workspace. Split crates only where a stable dependency boundary exists.

```text
VEIL/
  Cargo.toml
  Cargo.lock
  rust-toolchain.toml
  crates/
    veil-core/        # types, profiles, validation, operation planning
    veil-platform/    # Windows adapters and protected local storage
    veil-cli/         # command-line entry point
  apps/
    veil-desktop/     # native GUI; framework decision pending
  tests/
    fixtures/         # synthetic and redacted data
    integration/
  assets/
  docs/
```

Core must not depend on Windows APIs or UI. Platform owns operating-system calls. CLI and GUI use the same core contracts. Add a separate service/protocol crate only after a persistent, authorized application integration or administrative lifecycle actually requires it. No custom driver is needed for the initial milestone.

Preferred foundations: Rust, Windows bindings via the `windows` crate, Serde for versioned JSON, structured diagnostics, and platform-provided protected storage. Pin the toolchain and resolved dependencies in version control; minimize direct dependencies and document their purpose. Native GUI candidates are WinUI 3 and WPF; select one after a small accessibility, packaging and motion feasibility spike. Do not maintain two GUI implementations.

## 3. Domain model

Use explicit typed records rather than an unstructured string dictionary.

| Type | Required members |
| --- | --- |
| Snapshot | schema_version, capture_id, captured_at, platform_build, observations |
| Observation | device_ref, field, semantic, source, scope, value_state, observed_at |
| Profile | schema_version, profile_id, scope_id, revision, derivation_version, created_at, mappings |
| ValidationResult | field, scope, status, evidence_refs, reason_code |
| OperationPlan | operation_id, expected_revision, steps, preconditions, restart_required |
| OperationResult | operation_id, status, completed_steps, error_code, recovery_required |

Values distinguish Present, Missing, Unsupported, AccessDenied, Invalid and Failed. A missing serial is not an empty serial. A cached value is not a fresh observation. Original physical identities, application pseudonyms, capabilities, topology, runtime state and historical records use separate semantic types.

Use UTC timestamps and explicit schema versions. Treat UUIDs, serials, MAC addresses and other unique identifiers as sensitive. Normalize only according to the field's documented semantics; preserve raw values separately only when authorized and necessary. Never infer identity from display names or enumeration order. Uncertain device correlation must remain unresolved.

## 4. Inventory and platform integration

Implement a read-only collector interface. Each collector returns observations and structured per-device errors; one failed collector does not invalidate unrelated results.

| Domain | Supported starting interface | Treatment |
| --- | --- | --- |
| System and firmware | Windows firmware information and documented CIM classes | Native inventory |
| Device properties | SetupAPI / Configuration Manager | Native inventory |
| CPU and memory | Documented system information APIs and CIM | Preserve capabilities |
| Storage | Documented storage information interfaces and CIM | Native inventory; preserve data |
| Graphics and displays | DXGI and documented device properties | Preserve capabilities |
| Network | IP Helper API | Native configuration and connectivity |
| Security and environment | Documented Windows status interfaces | Read-only reporting |

Inventory is for authorized asset management and diagnostic comparison, not a catalog of interception targets. Do not modify host identifiers to force agreement. Preserve device matching, security attestation, native hardware capabilities, storage geometry, networking and servicing semantics.

Implementation order: synthetic collectors, one real collector at a time, then aggregation. Bound response sizes and execution time. Use cancellation and a bounded refresh queue. Return partial results on ordinary collection errors. Do not request elevation simply because a property is unavailable.

## 5. Identity profile lifecycle

A profile is an enterprise application identity namespace, not a claim to be the manufacturer's serial number or an OS-issued identifier.

Generate a random scoped identifier once and persist it for the authorized asset and scope. Reuse the saved mapping across reboots and repairs. Use cryptographically secure randomness and an opaque application namespace. Do not derive identifiers by editing a few characters of the original hardware serial. Where an organization explicitly needs deterministic derivation, evaluate a keyed, domain-separated construction through independent security review before release.

The default generation strategy is persisted random assignment because stability does not require recalculating an identity from sensitive hardware on every boot. Hardware changes require an explicit retain, rebind or retire decision; do not silently regenerate an existing profile.

Lifecycle: Draft -> Active -> Retired. A pending migration retains the previous valid revision until successful commit. A retired profile cannot be silently reused for another asset. Scope and profile revision are validated on every read or write.

Store the protected mapping separately from ordinary configuration. Use Windows-provided protected storage in the correct user or service security context plus restrictive ACLs. Do not place raw identifiers, keys or complete mappings in plaintext configuration, diagnostic logs or public fixtures. Export redacted metadata by default; authorized backup and restoration of sensitive records require a separate protected format and explicit operator approval.

## 6. Consistency and privacy assessment

Compare only observations of the same semantic field, device and declared scope. Validate observations independently of desired configuration. A native serial and an enterprise pseudonym are intentionally different, not a mismatch.

| Status | Rule |
| --- | --- |
| Native | Field intentionally remains native |
| Consistent | Applicable fresh observations agree with the scoped profile |
| Mismatch | Comparable fresh observations disagree |
| Unsupported | No supported mechanism or observation exists |
| Unknown | Missing, stale, failed or ambiguous evidence |
| Pending | An authorized operation or refresh has not completed |

Coverage is an evidence register, not a claim of universal hiding. Record field category, declared boundary, authorized observation source, privacy treatment, verification outcome and limitation. Native host exposure outside the managed scope remains explicitly disclosed. Do not convert a missing observation into a privacy success.

Privacy assessment considers participating clients, untrusted ordinary applications, administrators and kernel-privileged components as different trust levels. Data shared with a client is no longer confidential from that client. The native host and its trusted kernel are outside a scoped client's confidentiality boundary. An arbitrary privileged observer cannot be excluded by this architecture.

For stronger isolation, evaluate separately managed hardware or a supported isolated/remote enterprise workspace. No new isolation technology is assumed to be available on the initial target host.

## 7. Application contract and access control

The initial CLI is local and read-only by default. Proposed interface:

```text
veil inventory
veil profile list
veil profile create --scope <authorized-scope>
veil profile show <profile-id>
veil validate <profile-id>
veil environment
veil report export --redacted
veil doctor
```

These are proposed VEIL commands, not existing binaries. The first milestone implements inventory, environment and doctor; profile and validation commands follow in milestone two.

When a persistent service is justified, expose only typed operations such as GetInventorySummary, GetScopedIdentity, ValidateProfile and GetOperationStatus. Administrative profile mutation and deployment require independently authorized operations. Resolve the caller's Windows security context on the server; do not trust a caller-provided role or scope. Local-only named pipes must use restrictive access controls, reject remote clients, and enforce per-request authorization. Bound message sizes, request lifetimes and concurrency. Never expose arbitrary command execution, registry write, driver loading or memory access over IPC.

Protocol messages include protocol_version, request_id and typed payload. Responses include status and stable error_code; raw OS errors are available only in restricted diagnostics. Reject unknown commands, incompatible versions and malformed input.

## 8. Environment contract

Distinguish actual state from the target estate's externally managed configuration. A target value is descriptive, not an instruction for VEIL to change a security setting.

| Area | Treatment |
| --- | --- |
| VBS / HVCI | Record actual state; no dependency on either feature; externally managed configuration only |
| Hyper-V / WSL2 | Not required by initial release; report availability and runtime separately |
| VT-x / AMD-V; VT-d / IOMMU | Report independently where reliably observable; preserve firmware configuration |
| Secure Boot / TPM / kernel code integrity | Preserve native trust, report state and release prerequisites |
| Defender / Firewall / UAC / SmartScreen | Read-only security posture reporting |
| Windows Update | Report state; preserve supported servicing and recovery |
| IPv4 / IPv6, Ethernet, Wi-Fi, Bluetooth, USB, storage, GPU, sleep | Preserve and regression-test |
| Third-party security products | No adaptation or interference |

The requested estate description lists VBS, HVCI and Hyper-V as disabled and VT-d / IOMMU as enabled. These are externally supplied environment preferences, not instructions to change a device, installation gates or a requirement to weaken its protections. The enterprise controls its security posture through authorized external processes. VEIL does not disable protections, change firmware security configuration, bypass driver trust, suppress security tools or implement unsupported extended update pauses. Unsupported or ambiguous state is displayed as Unknown rather than fabricated.

No kernel module is planned for the initial release. Any later legitimate integration proposal requires documented necessity, a supported interface, normal trusted signing, independent review and a dedicated test plan. Without a trusted signing path, a kernel component cannot ship.

## 9. Deployment and recovery

Implement standalone deployment first. Use the same validated package for any future enterprise image integration. Treat package trust and profile continuity as independent gates.

Lifecycle: Absent -> Installing -> Ready -> Repairing -> Ready, with Failed and RecoveryRequired for incomplete operations. Activation of an application profile is separate from installation.

Each mutating operation follows:

1. Inspect current state and ownership; acquire an exclusive operation lock.
2. Generate a plan with expected revision, preconditions, affected VEIL-owned resources and restart needs.
3. Verify package integrity, authorization and backup availability.
4. Persist a durable operation journal before applying changes.
5. Apply each supported step and verify its postcondition.
6. Commit only after all mandatory checks pass.
7. On failure, restore previously verified VEIL-owned state or mark RecoveryRequired.
8. Release the lock and emit a redacted result.

Repair is idempotent; it must not regenerate profiles, overwrite user-owned data or undo unrelated administration. A second repair after success should make no changes. Uninstall removes only resources owned by VEIL; sensitive profile retention or deletion is an explicit choice. Interrupted operations are resumed or recovered from the journal on the next invocation. Protect backups and validate their schema and authenticity before restoration.

Do not ship a production installer until the distribution trust path, upgrade behavior and failure recovery have been verified.

## 10. Desktop implementation

Keep the existing [Quiet Precision design system](DESIGN.md) and [Reveal & Shine motion](MOTION.md). Dark Mode only. Respect keyboard navigation, DPI scaling, contrast and Reduced Motion. The 1400 ms launch motion must not impose a mandatory loading delay.

| Page | Required behavior |
| --- | --- |
| Identity | Grouped inventory; original restricted, desired scoped, observed and status; refresh, filters, provenance, redacted copy/export |
| Deployment | Package and profile revision, verified health, operation preview, install/repair/restore/uninstall and actionable failures |
| System | Actual environment state, capability, management authority, freshness and restart indication |

Bind views to typed snapshots; do not populate successful statuses from mock data in a production build. Long operations run outside the UI thread and expose cancellation where safe. Do not elevate the entire GUI. Do not add a control for an unsupported or out-of-scope operation.

## 11. Test strategy

Use synthetic fixtures in source control; do not publish real device identities. Run integration tests on explicitly authorized isolated Windows test systems. Distinguish unit, integration, native hardware and release evidence.

| Test ID | Scenario | Pass condition |
| --- | --- | --- |
| T01 | Missing, invalid, duplicate and ambiguous inventory | No panic; precise status and provenance |
| T02 | Partial collector failure and stale data | Independent results remain available; Unknown is visible |
| T03 | Repeated profile read, restart and repair | Same scoped ID and revision |
| T04 | Different authorized scopes | Separate mappings; unauthorized scope access denied |
| T05 | Hardware change or schema migration | Explicit decision; no silent reassignment or data loss |
| T06 | Equivalent observations disagree | Mismatch, evidence and reason reported |
| T07 | Redacted export and logs | No original identifiers, credentials or keys |
| T08 | Invalid package, malformed input, unauthorized IPC | Rejected without partial state change |
| T09 | Interrupted install / repair / uninstall | Journal recovery or actionable RecoveryRequired |
| T10 | Repeated repair | No unnecessary writes or profile regeneration |
| T11 | Native hardware and IPv4/IPv6 regression | No newly introduced functionality loss |
| T12 | Unsupported build or unavailable platform capability | No unsupported mutation; accurate result |
| T13 | GUI keyboard, DPI, contrast, Reduced Motion | Usable and accessible; startup not artificially delayed |
| T14 | Scope and documentation review | No game support, evasion capability or unsupported privacy claim |

Each result records build, architecture, VEIL revision, test ID, outcome, redacted evidence and reviewer. NotRun and Blocked are distinct from Pass. Do not test games or anti-cheat behavior as part of this project.

## 12. Milestones and definition of done

| Milestone | Deliverables | Exit criteria |
| --- | --- | --- |
| M0 — Foundation | Workspace, toolchain lock, CI, core types, fixtures | Formatting, lint and unit tests pass; no Windows dependency in core |
| M1 — Inventory | Windows read-only adapters, CLI, environment report | T01–T02 and relevant T07/T11/T12 evidence |
| M2 — Identity | Scoped profile store, protected mappings, validator | T03–T07 pass for declared application scope |
| M3 — Integration | Authorized local application interface if justified | T04, T08 pass; independent access-control review |
| M4 — Deployment | Package verification, journal, repair and recovery | T09–T12 pass on the supported test baseline |
| M5 — Desktop | Three views, design tokens, launch motion | T13 passes; UI shows real verified states |
| M6 — Release | Supported build matrix, evidence register, operator guide | All applicable P0 tests pass; no unresolved P0 limitations |

CI baseline: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, and a Windows x64 build. Add GUI build and tests after framework selection. Native hardware and interrupted deployment evidence require a dedicated test environment; a hosted CI success is not sufficient.

Every change includes relevant tests, updates to affected contracts, and a redaction and privilege review. Keep pull requests small. Do not create placeholder drivers, empty service abstractions or speculative extension points.

## 13. Open decisions and hard blockers

- Select the first Windows 11 x64 build after confirming availability and support in the authorized test estate.
- Confirm the actual participating application or isolated workspace and its data-flow requirements. Without this, there is no validated identity presentation boundary.
- Select the GUI framework and installer format through a focused feasibility spike.
- Agree on sensitive profile retention, recovery and authorized scope enrollment.
- Establish a trusted distribution path before production rollout.
- General host-wide substitution and confidentiality against arbitrary kernel inspection remain unsupported. Lack of a trusted driver signing path blocks any custom kernel release.

A privacy requirement that cannot be implemented with supported mechanisms must remain an explicit product limitation or lead to a change in the deployment boundary. It must not be represented as a completed feature.

## 14. Primary technical references

- [Microsoft: system information APIs](https://learn.microsoft.com/en-us/windows/win32/api/sysinfoapi/)
- [Microsoft: device instance properties](https://learn.microsoft.com/en-us/windows-hardware/drivers/install/accessing-device-instance-properties--windows-vista-and-later-)
- [Microsoft: GetAdaptersAddresses](https://learn.microsoft.com/en-us/windows/win32/api/iphlpapi/nf-iphlpapi-getadaptersaddresses)
- [Microsoft: named pipe security and access rights](https://learn.microsoft.com/en-us/windows/win32/ipc/named-pipe-security-and-access-rights)
- [Microsoft: kernel-mode code signing and integrity](https://learn.microsoft.com/en-us/windows/security/operating-system-security/driver-security/kernel-mode-code-signing-and-integrity)

These references describe platform interfaces and trust requirements, not evidence that VEIL has implemented or validated them.

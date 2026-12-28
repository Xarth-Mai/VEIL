# VEIL — Development handbook

**Version:** 0.3 draft
**Status:** Native desktop development build, native acceptance pending
**Target:** Windows 11 23H2 (22631) or newer, x64, explicitly tested builds only
**Audience:** Maintainers and authorized enterprise IT teams

Read [Product specification](SPEC.md), [Design system](DESIGN.md), [Motion specification](MOTION.md), and [Responsible use](RESPONSIBLE-USE.md) alongside this handbook.

## 1. Engineering contract

VEIL pursues best-effort minimization of unnecessary hardware identity disclosure in authorized enterprise workflows. Privacy coverage, consistency, stability, native functionality, and recovery are measured separately. An unsupported operation is not a successful one.

**Planned** — Minimize disclosure at the point of access on physical Windows hosts, including offline collection. Do not depend on application opt-in, isolated workspaces, exclusive virtualization or telemetry destination lists. Outbound controls are supplementary

**Implemented** — The user-mode desktop reads selected inventory and environment data, manages one local configuration and offers limited reversible actions. No application delivery or host-wide identity protection has been verified

Arbitrary host-wide identity substitution and concealment from arbitrary user-mode or kernel-mode inspection are not established capabilities. A native Windows host with an untrusted kernel is outside the confidentiality guarantee. Do not add global interception, kernel tampering, concealed components, security-control bypass, or unsigned driver deployment to close this gap.

VEIL is an enterprise tool, not a gaming tool. Do not use it alongside games. Gaming compatibility, anti-cheat behavior, ban avoidance, non-detection, and game-specific adaptation are outside development, testing, and support scope.

### Priority and release gate

| ID | Priority | Requirement |
| --- | --- | --- |
| R01 | P0 | Explicit authorization and documented privacy boundary |
| R02 | P0 | Accurate inventory with source and freshness metadata |
| R03 | P0 | Stable current configuration across restart, repair and supported upgrade |
| R04 | P0 | Equivalent observations agree or report a mismatch |
| R05 | P0 | Raw identity is restricted and redacted by default |
| R06 | P0 | Native devices, storage, IPv4/IPv6 and recovery remain functional |
| R07 | P0 | Verified, idempotent installation, repair and rollback |
| R08 | P0 | Unsupported capabilities and failed observations remain visible |
| R09 | P0 | Least privilege, authenticated administration and auditable changes |
| R10 | P1 | Repeatable standalone deployment on additional supported builds |
| R11 | P0 | Verify exposure independently of comparison results for each claimed field and observer |
| R12 | P2 | Enterprise image packaging using the same deployment engine |

P0 failures block a release. Track each capability as Planned, Implemented or Verified; mark implementation and verification separately when evidence is incomplete. Planned features do not count as passed tests.

## 2. Repository and ownership

**Implemented** — `veil-core` contains platform-independent records, `veil-platform` uses Windows-only `windows-sys` bindings for local read-only queries, and `veil-cli` renders summaries. Run `cargo test --locked --workspace` for synthetic and command tests

**Verification** — Windows CI is configured to exercise command routing and basic collection on a hosted runner. Windows 11 hardware evidence for T01, T02, T07, T11 and T12 is still pending. The layout below includes planned components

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
    veil-desktop/     # Rust desktop using core and platform directly
  tests/
    fixtures/         # synthetic and redacted data
    integration/
  assets/
  docs/
```

Core must not depend on Windows APIs or UI. Platform owns operating-system calls. CLI and GUI use the same core contracts. Add a separate service/protocol crate only after a persistent, authorized application integration or administrative lifecycle actually requires it. No custom driver is needed for the initial milestone.

Preferred foundations: Rust, Windows bindings via the `windows` crate, Serde for versioned JSON, structured diagnostics, and platform-provided protected storage. Pin the toolchain and resolved dependencies in version control; minimize direct dependencies and document their purpose.

## 3. Domain model

Use explicit typed records rather than an unstructured string dictionary.

| Type | Required members |
| --- | --- |
| Snapshot | schema_version, capture_id, captured_at, platform_build, observations |
| Observation | device_ref, field, semantic, source, scope, value_state, observed_at |
| Module | Populated category and its fields |
| Field | Identity, original reference, optional configured target, semantic rule and expected reads |
| ReadResult | Method, raw observation, acquisition state, freshness evidence, error and derived check |
| Profile | schema_version, profile_id, scope_id, revision, derivation_version, created_at, mappings |
| ValidationResult | field, scope, status, evidence_refs, reason_code |
| OperationPlan | operation_id, expected_revision, steps, preconditions, restart_required |
| OperationResult | operation_id, status, completed_steps, error_code, recovery_required |

Values distinguish Present, Missing, Unsupported, AccessDenied, Invalid and Failed. A missing serial is not an empty serial. A cached value is not a fresh observation. Original physical identities, application pseudonyms, capabilities, topology, runtime state and historical records use separate semantic types.

Core records use `SystemTime` for absolute instants and track freshness separately from observation time. Derive `recovery_required` from `OperationStatus::RecoveryRequired` to avoid conflicting flags. Use UTC timestamps and explicit schema versions. Treat UUIDs, serials, MAC addresses and other unique identifiers as sensitive. Normalize only according to the field's documented semantics; preserve raw values separately only when authorized and necessary. Never infer identity from display names or enumeration order. Uncertain device correlation must remain unresolved.

## 4. Inventory and platform integration

Apply [SPEC §3.1](SPEC.md#31-attribute-catalog) before adding any identifier. Assess only persistent globally assigned identifiers of internal hardware, internal storage, built-in network adapters and the Windows installation. Verify the assignment scheme. Preserve genuine models, capacities, versions and functionality

Distinguish GPT disk and unique partition GUIDs from partition type GUIDs, disk and partition numbers, MBR signatures and ordinary volume serials. Assess qualifying volume GUIDs separately. Preserve boot, mount and recovery metadata. Separate current and permanent network addresses. A locally assigned address cannot establish protection of a permanent address

Exclude local PnP identities, peripherals and removable storage, accounts, applications, browsers, enterprise enrollment and trust material. Redact embedded sensitive values. Aggregate capability counts remain separate from identity comparisons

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

## 5. Current configuration lifecycle

The desktop uses one current set under `veil.current`. Within the desktop, only confirmed Change Veil may create or replace it. Default to Cancel and disable repeat submissions. Keep developer draft operations out of the desktop. A revision change alone does not prove privacy coverage

**Implemented for drafts** — The local scope is one Windows user on one computer. A generic Credential Manager target named `VEIL.Draft.v1:<label>` contains versioned JSON encoded with Serde. The system RNG supplies a stable 128-bit management ID and four independent 128-bit application aliases for system, storage, network and display. Existing v1 records stay unchanged until explicit rotation writes schema v2 under the same credential target. A non-shared lock file under Local AppData serializes VEIL writers. Busy or inaccessible storage returns an error. Invalid records block creation. The limit is 256 drafts. The zeroize crate clears temporary secret buffers

**Trust boundary** — Treat other processes running as the same user as able to read or change these drafts. The label and management ID are non-secret metadata. Deleting the credential loses the draft. Enrollment, migration, backup, retirement and application access remain pending. Neither an application identity nor a physical asset binding can be inferred from a label

The existing display alias is a local schema field. It does not authorize peripheral identity collection or modification

Generate a random scoped identifier once and persist it for the authorized asset and scope. Reuse the saved mapping across reboots and repairs. Use cryptographically secure randomness and an opaque application namespace. Do not derive identifiers by editing a few characters of the original hardware serial. Where an organization explicitly needs deterministic derivation, evaluate a keyed, domain-separated construction through independent security review before release.

The default generation strategy is persisted random assignment because stability does not require recalculating an identity from sensitive hardware on every boot. Hardware changes require an explicit retain, rebind or retire decision; do not silently regenerate an existing profile.

Draft, Active and Retired are internal model states. Never expose preset, draft or history management. Retain the previous valid revision through migration and reject stale updates

Store the protected mapping separately from ordinary configuration. Use Windows-provided protected storage in the correct user or service security context plus restrictive ACLs. Do not place raw identifiers, keys or complete mappings in plaintext configuration, diagnostic logs or public fixtures. Export redacted metadata by default; authorized backup and restoration of sensitive records require a separate protected format and explicit operator approval.

## 6. Consistency and privacy assessment

**Implemented in core** — `Profile::validate_mapping` compares a single active mapping against a supplied snapshot after the caller has authorized access. Pass the expected method names from the field contract independently of the returned observations. Empty, duplicate or missing methods cannot establish agreement. A fresh disagreement takes precedence over incomplete readings. Duplicate sources, stale values and failed reads prevent a successful match. Explicitly unsupported methods abstain. An empty set of applicable methods never passes. Evidence references use the capture ID and observation index within that snapshot only

**Implemented** — The desktop derives field summaries from independent method slots. Windows build uses registry and WMI observations with no configured target. WMI supplies OS version, computer manufacturer and model, CPU names and core count, memory module capacities, board model, firmware version and graphics adapter names. Compare installed memory in KiB. Incomplete module data must never produce a partial total. Desktop reports export only field names and comparison outcomes, with privacy explicitly unverified. This exercises multi-source display only. The first successful session reference for an unambiguous field is not a permanent hardware baseline

**Acceptance** — Apply [SPEC §4](SPEC.md#4-consistency-and-observation). Compare only equivalent fresh evidence. Preserve raw values and normalize only by declared field rules. A mismatch outranks incomplete evidence. Failed, stale, missing expected or duplicate observations cannot pass. Explicitly inapplicable methods abstain. Distinguish an entirely unread field from one with no applicable method. Require at least one applicable match and no failures for green. Exclude untargeted fields from comparison totals

Compare only observations of the same semantic field, device and declared scope. Validate observations independently of desired configuration. A native serial and an enterprise pseudonym are intentionally different, not a mismatch.

The following statuses belong to the mapping validator. Desktop summaries follow the field rules above

| Status | Rule |
| --- | --- |
| Native | Field intentionally remains native |
| Consistent | Applicable fresh observations agree with the scoped profile |
| Mismatch | Comparable fresh observations disagree |
| Unsupported | No supported mechanism or observation exists |
| Unknown | Missing, stale, failed or ambiguous evidence |
| Pending | An authorized operation or refresh has not completed |

Assess ordinary applications, administrators and kernel components separately. Disclose known host exposure outside the tested scope

Record Windows build, VEIL revision, field, observer privilege, method, timestamp and redacted outcome. Unauthorized disclosure fails privacy acceptance even with matching results or blocked uploads. Missing evidence stays unverified. Never extrapolate coverage to other methods or observers

### 6.1 Known NDIS exposure risk (P0, T04)

For built-in Ethernet and Wi-Fi, [NDIS distinguishes permanent and current MAC addresses](SPEC.md#53-platform-backend). A change to the current address can leave the permanent hardware identifier exposed locally. This risk exists independently of outbound telemetry. No unauthorized collection or transmission has been confirmed on the target estate

Record separate T04 outcomes for each address by Windows build, adapter model, driver version and observer privilege. Use redacted evidence only. Fail privacy acceptance if an unauthorized observer obtains the permanent address, even if the current address matches its target. An unavailable reading leaves coverage unverified. T11 connectivity results cannot substitute for T04 privacy evidence

## 7. Application contract and access control

The initial CLI runs locally without elevation. Implemented commands:

```text
veil inventory
veil environment
veil doctor
```

- Inventory reports active logical processors, installed memory in KiB, firmware type, logical drive count, visible monitor count and IP interface counts by family. SetupAPI counts present disk, display, USB, Bluetooth, media and battery class entries up to 4096 per class. These are setup class entries and can include virtual devices. The interface table also reports numeric type, MTU and operational status for up to 512 interfaces, including virtual interfaces. Additional rows cause a partial result. Names, addresses and stable identifiers are excluded from snapshots. Counts do not establish connectivity, physical device identity or hardware health
- Environment reports the Windows build, S3, S4 and Modern Standby capabilities and the firmware virtualization feature flag. This flag does not establish IOMMU or hypervisor state. The `wmi` crate reads hypervisor presence, VBS state, independent memory integrity configuration and runtime, DMA protection availability, code integrity policy and three optional feature installation states. The `windows` bindings read the Windows Update Agent reboot flag. An eight-second shared deadline preserves completed results when a provider stalls. An installed WSL feature does not prove WSL2 runtime availability. DMA protection availability does not establish the firmware IOMMU setting. The reboot flag covers Windows Update only
- TPM Base Services supplies only the TPM version. Secure Boot availability is a capability reading. Windows Security Center supplies aggregate health for firewall, antivirus, UAC and automatic updates. If its service is unavailable the result stays unknown. These observations do not identify providers or authorize configuration changes
- Doctor runs both sets of queries once and counts fresh readings. All reports include the build when available. A missing build leaves `platform_build` unset. Each result reports its source and freshness. Further device classes, cancellation and time limits remain open
- Exit codes are 0 for complete readings, 1 for output failure, 2 for usage errors, 3 for unsupported platforms and 4 for incomplete readings. No build has been qualified for release

Implemented draft and reporting commands:

```text
veil profile list [--json]
veil profile rotate <id> --revision <number>
veil profile create --scope <label>
veil profile show <profile-id>
veil validate <profile-id>
veil report export --redacted [--json]
```

Scope labels contain 1–64 lowercase ASCII letters, digits, periods, underscores or hyphens and start with a letter or digit. Creation and rotation acquire the same lock. Rotation validates the selected management ID and revision and replaces all four aliases with one credential write. No previous set is retained. List and show expose management IDs and revisions. Local JSON listing additionally returns the scope label and alias count. Reports never include this metadata. Validation of an existing draft returns Unknown (exit 4). Redacted export writes the same diagnostic summary as doctor to stdout without accessing the vault. Storage errors return exit 1

**M3 local read contract** — The Rust desktop calls the shared platform library directly on a worker. It needs no companion CLI or service. The CLI JSON contract remains available for developer diagnostics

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

### 8.1 Custom driver decision

**Current baseline — zero VEIL drivers.** Count only new VEIL kernel binaries. Windows and OEM drivers remain installed. The physical-host privacy objective is unresolved. There is no validated driver count for universal coverage

| Requirement | New drivers | Decision |
| --- | --- | --- |
| Inventory, comparison, local storage, UI and shortcut lifecycle | 0 | Existing user-mode libraries cover the implemented operations |
| Internal device and storage diagnostics | 0 | Use supported read-only interfaces. No OEM replacements or per-device filters justified |
| Network identity assessment | 0 | No packet-processing requirement. NDIS filtering and WFP traffic policies do not establish local identifier confidentiality |
| Future read-only diagnostic unavailable through supported user-mode APIs | 0 approved, 1 candidate | Evaluate one KMDF software driver only if a documented kernel interface supplies the missing diagnostic and the driver model fits |
| Confidentiality against arbitrary privileged observers | Undetermined | No supported design demonstrated. Do not promise coverage or budget one driver per component |

**M3 decision record** — Reproduce the specific diagnostic gap on an authorized Windows 11 host. Record the expected result, user-mode evidence, supported interface, caller privileges, failure behavior and why the additional kernel risk is justified. Reject proposals without a supported contract. Keep application logic, configuration and comparison in user mode

**Before driver testing** — Require independent review, restricted access, bounded read-only requests and negative tests for invalid callers and malformed input. Use an isolated test system with an approved test-signing process. No BYOVD, unsigned loading or weakening of production protections

**M4 and M6** — If approved, qualify installation, removal, rollback, restart and device compatibility on each target build. Trusted Microsoft signing is mandatory before production deployment of a new kernel component. It does not block user-mode development or unsigned offline builds. Signing does not establish privacy coverage. No kernel package is part of the current single-EXE distribution

## 9. Deployment and recovery

**Implemented** — One x64 executable with embedded icon and manifest. Settings rechecks the per-user Start menu link and can reinstall a missing link. Repeat operations preserve an existing matching state. Refuse unexpected file types, arguments or targets. Preserve the configuration on uninstall

**Planned** — Enterprise maintenance and interrupted operation recovery remain release gates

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

**Implemented** — Rust and windows-rs with a Win32 message loop, Direct2D, DirectWrite and a native report list. See [Design](DESIGN.md) for the field comparison contract. Inventory runs on a worker. Installation, user preferences and current local configuration are separate from collection

Follow [SPEC §8](SPEC.md#8-desktop-interface). Use Overview, Details, Adjustments and Settings with right-aligned Settings. Share one snapshot, summary and four columns. Expand multiple sources only in Details. Navigation, search and filtering never recollect. Keep technical identifiers and errors in selectable details

Reserve Change Veil for Overview. Confirm component changes independently in Settings and disable both actions for unknown or busy states. Adjustments previews scope, privilege, impact and restart requirements before confirmation. Record outcomes and recheck after adjustment or restoration. Never declare success while a restart is pending

Target one x64 MSVC executable without an external UI runtime. Verify system defaults, Chinese and English, light and dark themes, Per-Monitor V2, keyboard access, high contrast and reduced motion. Preserve Reveal & Shine. Test GPU rendering, WARP fallback, display-paced animation and on-demand idle drawing. Measure GUI-only size ≤ 3 MB, idle working set ≤ 20 MB, near-zero idle CPU and first paint ≤ 300 ms

**Verification pending** — Build from a Visual Studio x64 developer shell as described in the README. Run `./tests/windows/desktop.ps1 path/to/VEIL.exe -GuiReport target/gui.json` on an isolated Windows desktop for a read-only smoke test. The script first runs --benchmark-gui and --benchmark-warp with collection and actions disabled. It measures process creation to completion of the first visible parent paint, idle working set and CPU time over three seconds. The forced WARP run checks software presentation. Record a cold launch separately from warm runs. The normal interactive run measures the combined process after collection

## 11. Test strategy

Use synthetic fixtures in source control; do not publish real device identities. Run integration tests on explicitly authorized isolated Windows test systems. Distinguish unit, integration, native hardware and release evidence.

| Test ID | Scenario | Pass condition |
| --- | --- | --- |
| T01 | Missing, invalid, duplicate and ambiguous inventory | No panic; precise status and provenance |
| T02 | Partial collector failure and stale data | Independent results remain available; Unknown is visible |
| T03 | Repeated profile read, restart and repair | Same scoped ID and revision |
| T04 | Physical-host exposure by field and observer | Unauthorized disclosure fails, missing evidence stays unverified, exclusions never count as protected |
| T05 | Hardware change or schema migration | Explicit decision; no silent reassignment or data loss |
| T06 | Mixed methods, pending, unsupported and stale evidence | Strict all-pass, mismatch priority and identical summaries across views |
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
| M2 — Identity | Persistent local set, protected mappings, field comparison | T03–T07 with separate evidence of persistence and exposure |
| M3 — Integration | Physical-host exposure assessment and driver decision | T04 and T08, independent access review and documented limitations |
| M4 — Deployment | Package verification, journal, repair and recovery | T09–T12 pass on the supported test baseline |
| M5 — Desktop | Four views, design tokens, launch motion | T13 passes; UI shows real verified states |
| M6 — Release | Supported build matrix, evidence register, operator guide | All applicable P0 tests pass; no unresolved P0 limitations |

CI runs formatting, Clippy, workspace tests, the Windows x64 release build and a native desktop smoke test. The artifact is unsigned

Every change includes relevant tests, updates to affected contracts, and a redaction and privilege review. Keep pull requests small. Do not create placeholder drivers, empty service abstractions or speculative extension points.

### Acceptance record

| Target | Qualification | Evidence required before release |
| --- | --- | --- |
| Linux x64 development host | Build and synthetic checks only | Rust tests, cross-target checks, desktop contract tests and PE inspection |
| Hosted Windows x64 | CI configured, no acceptance implied | Record the job URL and exact commit, navigation results and resource measurements |
| Windows 11 x64 enterprise test estate | No build qualified | Record build and edition, relevant device matrix, operator authorization and all applicable T01–T14 results |

For each candidate use a new evidence register alongside the build artifacts. Record the revision, SHA-256 digests, architecture, OS build, reviewer, test ID, result and redacted evidence location. Use Pass, Fail, NotRun or Blocked. A revision increment alone does not demonstrate application delivery. Never mark missing evidence as Pass

At the exact source revision, run `python tests/acceptance.py init target/VEIL.exe target/acceptance.json` once per candidate and Windows build. CI supplies a blank register with its executable. Keep completed copies outside the build tree. Supply redacted evidence references, reviewer names and the authorization reference. Copy the entire cold-run JSON object from a fresh GUI report into `gui`. Use a unique output path per run. The register checks the SHA-256 and Windows build, applies both numeric budgets to the default hardware run and requires separate forced WARP presentation measurements. CI samples are diagnostic only. Under T13 document cold launch conditions, review idle CPU for both modes and attach accessibility evidence

T04 requires the separate `exposure` matrix as well as the reviewer decision. For every category and observer, link redacted evidence covering every relevant field and device, including the method, time and applicable adapter model and driver. Keep raw identifiers out of the register. A network entry can use `NotApplicable` with an explicit `reason` and evidence of absence or exclusion under §3.1 of the product specification. An inaccessible reading is Blocked, never evidence of absence

Run `python tests/acceptance.py check target/VEIL.exe target/acceptance.json` from the same revision. A nonzero exit blocks qualification. A complete register still needs independent review of its evidence, build provenance and signing. The tool checks the file digest and recorded revision but cannot establish that the binary came from the checkout

### Operator recovery

1. Verify the enterprise source and candidate identity before opening a package. Unsigned development packages remain restricted to disposable authorized test machines. Preserve the original executable and record the existing non-secret profile revision
2. Use Settings to remove the shortcut before moving the executable. Resolve unexpected shortcut targets manually
3. Use Adjustments to restore the recorded access key preference before removing the program. Preserve credentials independently

## 13. Open decisions and hard blockers

- Qualify Windows 11 23H2 (22631) x64 and later builds on approved hardware
- Establish a supported physical-host privacy boundary with independent evidence for each claimed field and observer
- Qualify native accessibility, rendering fallback and recovery on the supported Windows build.
- Resolve retention and recovery for the current configuration
- Establish a trusted distribution path before production rollout.
- General host-wide substitution and confidentiality against arbitrary kernel inspection remain unsupported. Lack of a trusted driver signing path blocks any custom kernel release.

A privacy requirement that cannot be implemented with supported mechanisms must remain an explicit product limitation or lead to a change in the deployment boundary. It must not be represented as a completed feature.

## 14. Primary technical references

- [Microsoft: optional feature installation state](https://learn.microsoft.com/en-us/windows/win32/cimwin32prov/win32-optionalfeature)
- [Microsoft: Device Guard observation fields](https://learn.microsoft.com/en-us/windows/security/hardware-security/enable-virtualization-based-protection-of-code-integrity)
- [Microsoft: TPM device version](https://learn.microsoft.com/en-us/windows/win32/api/tbs/nf-tbs-tbsi_getdeviceinfo)
- [Microsoft: Windows Security Center health](https://learn.microsoft.com/en-us/windows/win32/api/wscapi/nf-wscapi-wscgetsecurityproviderhealth)
- [Microsoft: Windows Update reboot requirement](https://learn.microsoft.com/en-us/windows/win32/api/wuapi/nf-wuapi-isysteminformation-get_rebootrequired)
- [Microsoft: system information APIs](https://learn.microsoft.com/en-us/windows/win32/api/sysinfoapi/)
- [Microsoft: device instance properties](https://learn.microsoft.com/en-us/windows-hardware/drivers/install/accessing-device-instance-properties--windows-vista-and-later-)
- [Microsoft: GetAdaptersAddresses](https://learn.microsoft.com/en-us/windows/win32/api/iphlpapi/nf-iphlpapi-getadaptersaddresses)
- [Microsoft: named pipe security and access rights](https://learn.microsoft.com/en-us/windows/win32/ipc/named-pipe-security-and-access-rights)
- [Microsoft: kernel-mode code signing and integrity](https://learn.microsoft.com/en-us/windows/security/operating-system-security/driver-security/kernel-mode-code-signing-and-integrity)
- [Microsoft driver security checklist](https://learn.microsoft.com/en-us/windows-hardware/drivers/driversecurity/driver-security-checklist)
- [Microsoft driver model selection](https://learn.microsoft.com/en-us/windows-hardware/drivers/gettingstarted/choosing-a-driver-model)
- [Microsoft NDIS filter drivers](https://learn.microsoft.com/en-us/windows-hardware/drivers/network/ndis-filter-drivers)
- [Microsoft Windows Filtering Platform architecture](https://learn.microsoft.com/en-us/windows-hardware/drivers/network/windows-filtering-platform-architecture-overview)
- [Microsoft driver signing policy](https://learn.microsoft.com/en-us/windows-hardware/drivers/install/kernel-mode-code-signing-policy--windows-vista-and-later-)

These references describe platform interfaces and trust requirements, not evidence that VEIL has implemented or validated them.

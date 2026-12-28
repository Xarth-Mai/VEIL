# VEIL — Product specification

**Version:** 0.2 draft  
**Status:** Desktop and MSI development build, native acceptance pending
**Target platform:** Windows x64  
**Audience:** Enterprise IT administrators and authorized endpoint operators

This specification describes proposed capabilities and acceptance criteria. The initial CLI has limited coverage and awaits Windows acceptance testing. All UI layouts and status examples referenced here are static design previews.

For implementation contracts, development milestones, concrete test cases and release gates, see the [Development handbook](DEVELOPMENT.md).

## 1. Product vision

VEIL is a lightweight local toolkit for enterprise hardware identity privacy, inventory and system environment management. Its privacy objective is best-effort reduction of unnecessary disclosure within a declared, supported boundary; unsupported host-wide coverage and privileged-observer limitations must be reported explicitly. It aims to reduce unnecessary disclosure of unique device identifiers in authorized business workflows, while preserving hardware capabilities and supporting predictable endpoint administration.

The privacy boundary must be explicitly defined: a participating enterprise application, managed workspace or supported virtualized environment. A physical Windows host is not assumed to provide an authoritative, globally replaceable hardware identity.

### Design principles

- **Stable:** Retain assigned identity profiles across restarts and repairs.
- **Consistent:** Compare observations of equivalent attributes within the declared scope.
- **Derived:** Preserve relevant non-sensitive hardware characteristics and assign stable pseudonymous identifiers rather than inventing arbitrary hardware.
- **Functional:** Preserve hardware capabilities and normal network operation.
- **Recoverable:** Support repeatable deployment, repair and rollback.
- **Minimal:** Use only necessary components and privileges.
- **Transparent:** Report unsupported, unknown and inconsistent states explicitly.
- **Accountable:** Require administrative authorization and preserve auditability.

## 2. Scope

### 2.1 Intended capabilities

- Local hardware inventory and identity comparison.
- Stable pseudonymous identities for participating enterprise applications and supported isolated workspaces.
- Configuration profiles, deployment health checks, repair and recovery.
- Local system capability and security-state reporting.
- Supported Windows feature and maintenance configuration.
- Redacted diagnostic reports.

### 2.2 Boundaries

VEIL is not intended to defeat access restrictions, software licensing, device bans, anti-cheat or security monitoring. Kernel signature bypass, concealed drivers or processes, unapproved kernel patching, automated weakening of endpoint security, and erasure or falsification of audit records are outside the project scope.

Third-party antivirus integration and compatibility tuning are outside the core product scope. The organization remains responsible for its endpoint security posture. See the development handbook for the requested estate description and its separation from product prerequisites.

### 2.3 Gaming and consumer software exclusion

- **Prohibited use:** VEIL must **not** be used alongside games (including normal, non-cheating gameplay sessions), for anti-cheat bypass, ban evasion, circumvention of service rules, or unauthorized modification of devices or third-party systems.
- **Permitted scope:** Intended exclusively for legitimate, explicitly authorized enterprise-owned environments for asset management, privacy research, and controlled testing.
- **Detection and account risk:** Even without cheating intent, games or security software may classify the environment as anomalous and refuse to launch, force exit, restrict accounts, or issue bans.
- **Development exclusion:** Gaming compatibility is not a feature, engineering objective, acceptance criterion or supported test target. No game-specific adaptation is planned.
- **No guarantees or evasion support:** VEIL provides no guarantee of compatibility, safety, non-detection, or ban avoidance, and offers no gaming support or evasion guidance. Do **not** disable security protections. This specification intentionally omits detection-evasion technical details, risk grading, and bypass steps.
- **Operational controls:** Never deploy without authorization, modify others' systems, or collect others' identifiers. Back up before changes, work in controlled isolated environments, and comply with software licenses, enterprise policies, and applicable laws. Consider data-loss and service-disruption risks; if anomalies occur, stop use and recover through normal vendor support or enterprise IT processes.

## 3. Identity model

### 3.1 Attribute catalog

The following catalog defines candidate inventory and profile fields, not a commitment that every field can be replaced.

| Category | Examples | Default treatment |
| --- | --- | --- |
| System | Manufacturer, model, UUID, serial | Inventory; scoped pseudonymous ID where supported |
| Baseboard | Manufacturer, product, version, serial | Preserve descriptive attributes; protect unique identifiers |
| BIOS / UEFI | Vendor, version, release date | Preserve native capabilities and metadata |
| CPU | Model, topology, features, processor ID | Preserve capabilities; assess identifier sensitivity |
| GPU | Vendor, model, device ID, unique identifier | Preserve capabilities and native hardware properties |
| Memory | Capacity, speed, manufacturer, serial | Preserve capabilities; protect unique identifiers |
| Storage | Model, capacity, firmware, serial, WWN | Preserve functionality; assess identity exposure |
| Network | Interface type, MAC, IP configuration | Supported network configuration; preserve connectivity |
| Display / USB | EDID, VID, PID, serial | Inventory and scope-dependent data minimization |
| OS | Machine identity, version | Preserve system-managed identity semantics |
| TPM | Keys, attestation, device health | Preserve native trust and attestation mechanisms |

### 3.2 Identity profile

An identity profile is versioned, persists across restarts and is scoped to an explicitly managed application or environment. Stable identifiers must not disclose original identifiers through trivial transformations. Hardware changes are detected and reported rather than silently regenerating an existing identity.

Physical capabilities are independent of identity presentation. CPU instruction support, memory capacity, storage geometry and GPU functionality must remain accurate where required for operation.

### 3.3 Data model

| Field | Meaning |
| --- | --- |
| Original | Authorized inventory baseline |
| Desired | Profile-defined identity or presentation |
| Observed | Actual value returned by a declared observation source |
| Scope | Application, workspace or native host |
| Status | Validation outcome |
| Provenance | Source and observation time |

Original values are sensitive. Restrict access, minimize retention and redact by default in exports and logs.

## 4. Consistency and observation

Identity consistency is a P0 requirement within the product's declared privacy boundary.

The validator compares semantically equivalent attributes, not arbitrary strings. A desired value is not evidence that a change has taken effect. The application must distinguish live observations, current persisted metadata, protected original baselines and historical records.

Read-only inventory may identify discrepancies among supported APIs, WMI/CIM and current system metadata. Differences must be reported with source provenance; system records are not rewritten merely to make observations agree. Legitimate differences in semantics are not failures.

| State | Meaning |
| --- | --- |
| Native | Native value retained |
| Consistent | Supported observations agree with the scoped profile |
| Mismatch | Equivalent observations differ |
| Unsupported | No supported mechanism exists |
| Unknown | Observation could not be verified |
| Pending | Activation, refresh or restart is required |

## 5. Architecture

```mermaid
flowchart TD
    GUI[Desktop GUI] --> Core[Identity and Configuration Core]
    GUI --> Deploy[Deployment Manager]
    Core --> Inventory[Read-only Inventory]
    Core --> Profiles[Scoped Identity Profiles]
    Core --> System[System Configuration]
    Deploy --> Backend[Supported Platform Interfaces]
    Inventory --> Backend
    Profiles --> Boundary[Managed Application or Workspace]
    System --> Backend
```

### 5.1 GUI

Displays identity comparisons, configuration, deployment and diagnostics. Ordinary viewing does not require elevated privileges. Authorized changes use a narrowly scoped privileged operation.

### 5.2 Identity and configuration core

Owns profile lifecycle, input validation, comparison, configuration persistence and access control. Avoid unnecessary services or processes.

### 5.3 Platform backend

Use documented Windows interfaces and supported workspace mechanisms. An optional kernel component may be evaluated for legitimate device inventory or supported platform integration only when a user-mode solution is insufficient. Any such component requires an independently reviewed purpose, a trusted loading path and platform-specific testing.

No unsigned kernel deployment mechanism is currently established. Secure Boot and Windows kernel code integrity are distinct constraints; a missing trusted signing path blocks kernel-component release.

### 5.4 Deployment manager

Handles versioned installation, integrity checks, repair, rollback and uninstall of VEIL-owned components. It must not change unrelated software or system history.

## 6. System environment

### 6.1 Functional requirements

| Capability | Requirement |
| --- | --- |
| IPv4 and IPv6 | Preserve |
| Ethernet and Wi-Fi | Preserve |
| Wi-Fi Direct and Bluetooth PAN | Preserve normal functionality |
| Bluetooth and USB | Preserve |
| Storage and GPU acceleration | Preserve |
| Sleep, hibernation and restart | Validate |
| TPM and BitLocker | Preserve native operation |
| Windows recovery environment | Preserve |
| Hyper-V / WSL2 | Optional; not required by VEIL |
| Third-party security products | Organization-managed; no dedicated integration |
| Windows servicing | Best-effort compatibility; maintenance windows permitted |

### 6.2 System configuration

Provide a unified local interface without requiring a domain controller, MDM server or remote service. Show current state, desired state where applicable, management authority, pending restart and verification outcome.

Supported non-security feature configuration may be applied individually or as a validated profile. Preview changes, require authorization, record results and permit restoration of VEIL-managed settings.

| Area | Scope |
| --- | --- |
| Windows Update | Report servicing state and pause expiry; use supported pause/resume and maintenance scheduling |
| Hyper-V and optional features | Inventory and supported feature management with dependency checks |
| CPU virtualization (VT-x / AMD-V) | Report firmware capability and availability |
| DMA virtualization (VT-d / AMD IOMMU) | Report independently of CPU virtualization |
| Windows hypervisor | Report actual runtime state separately from installed features |
| Secure Boot | Report state and compatibility |
| VBS / HVCI / memory integrity | Report actual state and deployment prerequisites |
| Kernel code integrity / driver trust | Report independently of HVCI |
| Defender / Firewall / UAC / SmartScreen | Report current state and security implications |
| IPv4 / IPv6 / WinRE | Validate availability |

Security settings may be managed by authorized external enterprise processes. VEIL does not automate their weakening or bypass their enforcement.

A 100-year update pause is not a supported Windows servicing guarantee. Preserve servicing components and recovery paths; do not make compatibility depend on blocking update endpoints or removing update services.

## 7. Deployment

Windows Installer is the initial standalone package format. Both options should reuse the same validated package, profile model and deployment logic.

| Option | Advantages | Trade-offs |
| --- | --- | --- |
| Standalone deployment | Simpler iteration; preserves existing applications and data | Existing configuration varies |
| Enterprise image integration | Reproducible baseline; easier controlled rollout | Image maintenance and validation overhead |

An installation image alone does not create a hardware privacy boundary. Initial deployment must identify the actual supported scope and distinguish existing host metadata from workspace identity.

### 7.1 Lifecycle

Install → initialize → validate → activate supported profile → observe → ready.

Stop or report degradation when prerequisites are unavailable. Do not claim successful activation if observations remain unverified.

### 7.2 One-click redeployment

The GUI must support repair of VEIL-owned components after accidental damage or a compatible OS upgrade. Repair is idempotent and preserves identity profiles and authorized backups. A compatible, trusted package must be available before redeployment.

Unknown or unsupported platform changes must produce a diagnostic outcome, not an unconditional retry.

### 7.3 Recovery

Restore changes owned by VEIL, retain user data, and verify the resulting state. Provide actionable errors, restart requirements and a rollback path. Do not delete unrelated configuration, audit data or historical records. Normal recovery capability is recorded here as a **design requirement only**; no low-level modification or recovery mechanism has been implemented or tested.

## 8. Desktop interface

Follow the **Quiet Precision** design language with Modern Minimal Desktop layout and Fluent 2 native interaction conventions across three primary views (`Identity`, `Deployment`, `System`). The UI is **Dark Mode only**—Light Mode is permanently excluded, VEIL does not follow the system light theme, and no theme toggle is provided. Accessibility requirements remain dark-mode contrast, Windows DPI scaling, keyboard navigation, and Reduced Motion. The first implementation uses WPF on .NET 10.

See [Design system](DESIGN.md) for color/typography/spacing tokens, accessibility requirements, and the static conceptual preview (`Identity – Hardware identity overview`, `Profile`, `Environment`, `Hardware Status`, `Local workspace · No remote connection`, `VEIL v0.1.0 · Design preview`). See [Motion specification](MOTION.md) for the non-blocking **Reveal & Shine** launch sequence (`1400 ms`, `ease-out`, Reduced Motion aware).

All UI layouts, metrics, and status values shown in documentation are **static preview content only** and do not claim implemented or verified functionality.

### 8.1 Identity

The main page is a comparison table.

| Property | Original | Desired | Observed | Status |
| --- | --- | --- | --- | --- |
| Workspace identifier | Restricted | Profile A | Profile A | Consistent |
| CPU capabilities | Native | Native | Native | Native |
| IPv6 | Enabled | Enabled | Enabled | Native |

Example values are illustrative only.

Support field grouping, difference filtering, refresh, source details and redacted copy/export. Original identifiers require appropriate authorization to reveal.

### 8.2 Deployment

Display installed component versions, package verification, profile version, backup availability, health and restart requirements.

Actions: install, activate/deactivate supported profiles, repair, restore, import/export and uninstall. Show confirmation for consequential operations and preserve the previous verified configuration until a replacement succeeds.

### 8.3 System

Display system version, platform capabilities, optional feature state, firmware virtualization, hypervisor runtime, network availability, servicing status and security posture.

Provide single-item and batch application of supported local configuration, with a change preview, dependency checks, result verification, recovery and restart indication.

## 9. Technology choices

| Area | Candidate |
| --- | --- |
| Core and deployment | Rust |
| GUI | WPF on .NET 10 |
| Optional trusted kernel component | WDK / KMDF; feasibility TBD |
| Configuration | Versioned JSON |
| Privileged IPC, if needed | Authenticated named pipes with restrictive ACLs |
| Secret and identifier storage | Windows-provided protected storage |
| Diagnostics | Structured logs / Windows Event Log |
| Distribution | Windows Installer MSI, trusted distribution pending |

Prefer a single user-mode application unless a demonstrated lifecycle requirement justifies a separate service. Do not add a kernel component merely to satisfy a proposed architecture.

## 10. Validation and release criteria

| Priority | Requirement |
| --- | --- |
| P0 | Documented enterprise authorization and privacy scope |
| P0 | Consistency of supported scoped identity observations |
| P0 | Stable profiles across restart and repair |
| P0 | Preservation of hardware capabilities, IPv4/IPv6 and user data |
| P0 | Clear GUI and reliable diagnostics |
| P0 | Idempotent redeployment and verified recovery |
| P0 | Trusted component loading and package verification |
| P1 | Multiple explicitly tested Windows builds |
| P1 | Repair after supported servicing events |
| P2 | Broader optional-feature compatibility |
| Out of scope | Third-party antivirus adaptation |

Acceptance testing must cover clean installation, existing installation, repeated repair, restart, failed deployment, rollback, uninstall and unsupported-platform handling. Test networking, storage integrity, access control and configuration migration in isolated environments before rollout.

## 11. Open decisions

- Initial Windows versions and supported builds.
- Exact privacy boundary and field support matrix.
- Whether a trusted kernel component is required and feasible.
- Profile storage and identity derivation policy.
- Standalone package versus enterprise image integration.
- Native acceptance of the WPF desktop and MSI maintenance workflow.
- Enterprise review and release verification process.

## 12. Responsibility

VEIL is shared as open-source software for authorized enterprise use. Operators must determine applicable legal, contractual, privacy and security requirements before deployment. The project does not grant permission to interfere with systems or services operated by others.

See [Responsible use](RESPONSIBLE-USE.md) and the [MPL-2.0 license](../LICENSE). The specification is not a certification, compliance guarantee or assurance of production readiness.

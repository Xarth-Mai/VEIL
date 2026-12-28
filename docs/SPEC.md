# VEIL — Product specification

**Version:** 0.3 draft
**Status:** Native desktop development build, native acceptance pending
**Target platform:** Windows 11 23H2 (22631) or newer, x64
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

Assess only persistent identifiers designed to distinguish an individual internal component, storage object or Windows installation globally. A GUID format, local uniqueness or persistence alone does not qualify a field. Confirm the issuing scheme before including a serial number. Leave uncertain cases unverified and never invent missing identifiers

This catalog defines privacy assessment scope. Inclusion does not establish collection, protection or replacement support

| Category | Assess when globally unique by design | Preserve outside identity comparison |
| --- | --- | --- |
| Internal hardware | System UUID and qualifying identifiers of the mainboard, firmware, CPU, memory modules and GPU | Manufacturer, model, firmware version, capacity, clock speed and capabilities |
| Internal storage | Drive identifiers such as WWNs and qualifying serials | Model, capacity, interface and firmware |
| GPT disk | Disk GUID (`DiskId`) | Disk number and MBR disk signature |
| GPT partition | Unique partition GUID (`PartitionId`) | Partition number (`PartitionNumber`), type GUID (`PartitionType`), size and offset |
| Volume | Persistent volume GUIDs meeting the scope rule | Drive letters, mount paths, file system type and ordinary format-generated volume serial numbers |
| Built-in Ethernet and Wi-Fi | Universally assigned MAC addresses, including the current address when it carries that identity | Locally administered addresses, interface indices, network configuration and link capabilities |
| Windows | Qualifying installation identifiers | OS edition, version and build |

A partition number locates a partition on a disk. A type GUID classifies partitions and can be shared by many of them. Only the unique partition GUID identifies the individual GPT partition for this assessment. Preserve on-disk metadata, boot behavior, mounting and recovery

Exclude PnP device instance IDs, hardware model IDs, bus locations and other local indices as independent identity fields. If a diagnostic string repeats an in-scope identifier, redact that value without treating the entire string as a new identity

Exclude all peripherals, including displays, USB devices, removable storage and Bluetooth accessories, even when they carry globally unique serials. Exclude accounts, applications, browsers, enterprise enrollment, TPM identities, keys and certificates. Preserve normal operation and trust relationships. Aggregate capability checks do not bring these identities into scope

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

Distribute one x64 executable. Installation and removal manage only the current user’s Start menu shortcut. Never rotate configuration during maintenance. Recovery and signed enterprise deployment require separate qualification

## 8. Desktop interface

Follow [Quiet Precision](DESIGN.md). Use Overview, Details, Adjustments and Settings. Only Details has module navigation. Read Again shares one snapshot between Overview and Details. Change Veil requires explicit confirmation and changes only the local set

## 9. Technology choices

| Area | Candidate |
| --- | --- |
| Core and deployment | Rust |
| GUI | Rust, Win32, Direct2D and DirectWrite |
| Optional trusted kernel component | WDK / KMDF; feasibility TBD |
| Configuration | Versioned JSON |
| Privileged IPC, if needed | Authenticated named pipes with restrictive ACLs |
| Secret and identifier storage | Windows-provided protected storage |
| Diagnostics | Structured logs / Windows Event Log |
| Distribution | Single x64 executable, trusted distribution pending |

Prefer a single user-mode application unless a demonstrated lifecycle requirement justifies a separate service. Do not add a kernel component merely to satisfy a proposed architecture.

## 10. Validation and release criteria

| Priority | Requirement |
| --- | --- |
| P0 | Documented enterprise authorization and privacy scope |
| P0 | Distinguish GPT disk and partition identities from shared type GUIDs and local numbers. Exclude peripherals and non-global identifiers from privacy totals |
| P0 | Verify exposure separately from consistency. Unauthorized disclosure fails privacy acceptance. Missing evidence cannot establish protection |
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

- Qualify the 22631 baseline and later builds.
- Exact privacy boundary and field support matrix.
- Whether a trusted kernel component is required and feasible.
- Profile storage and identity derivation policy.
- Standalone package versus enterprise image integration.
- Native acceptance of the native desktop and shortcut lifecycle.
- Enterprise review and release verification process.

## 12. Responsibility

VEIL is shared as open-source software for authorized enterprise use. Operators must determine applicable legal, contractual, privacy and security requirements before deployment. The project does not grant permission to interfere with systems or services operated by others.

See [Responsible use](RESPONSIBLE-USE.md) and the [MPL-2.0 license](../LICENSE). The specification is not a certification, compliance guarantee or assurance of production readiness.

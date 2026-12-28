# VEIL — Product specification

**Version:** 0.3 draft
**Status:** Native desktop development build, native acceptance pending
**Target platform:** Windows 11 23H2 (22631) or newer, x64
**Audience:** Enterprise IT administrators and authorized endpoint operators

**Planned** identifies a requirement. **Implemented** means a code path exists. **Verified** requires evidence for the stated build, platform, observer and scenario. Unit tests establish comparison behavior only

For implementation contracts, development milestones, concrete test cases and release gates, see the [Development handbook](DEVELOPMENT.md).

## 1. Product vision

VEIL is a lightweight local toolkit for enterprise hardware identity privacy, inventory and system environment management. Its privacy objective is best-effort reduction of unnecessary disclosure within a declared, supported boundary; unsupported host-wide coverage and privileged-observer limitations must be reported explicitly. It aims to reduce unnecessary disclosure of unique device identifiers in authorized business workflows, while preserving hardware capabilities and supporting predictable endpoint administration.

**Planned — physical host privacy.** Minimize disclosure of persistent global identifiers at the point of access, including offline collection by ordinary applications. Protection must not depend on individual applications opting in, a maintained telemetry destination list, a separate virtual desktop or exclusive use of virtualization hardware. Outbound controls are supplementary

**Current limitation.** The desktop collects selected readings and stores a local configuration. It does not change Windows hardware identities or establish host-wide confidentiality. Report coverage separately for ordinary applications, administrators and kernel components. Confidentiality against arbitrary kernel observers remains unresolved

### Design principles

- **Stable:** Retain the current configuration across restarts and repairs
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
- Stable local assignments with independently measured exposure on the physical host
- One current configuration, separate component maintenance and recovery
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

### 3.2 Current configuration

Persist one versioned set of random assignments in protected local storage. Reuse it across reads, restarts, upgrades and repairs. Never hard-code replacements or generate identifiers for absent devices. Report hardware changes and ambiguous correlations before reassignment

**Implemented** — 换面纱 (Change Veil) creates or replaces the local set for the current user. The store checks the expected revision on replacement. The existing aliases are local records only. Generating, saving or reading them back does not prove that another process observes them

### 3.3 Data model

| Object | Responsibility |
| --- | --- |
| Module | Group populated fields for a hardware or system category |
| Field | Define the item, device association, original reference, optional configured target, comparison rule and expected methods |
| ReadResult | Retain method, raw observation, acquisition state, freshness, error and independently derived comparison |

Keep acquisition and comparison states separate. Reserve a slot for each expected method. Never merge unrelated devices by field name. Preserve raw evidence for authorized technical inspection, minimize retention and redact sensitive values in exports and logs

## 4. Consistency and observation

### 4.1 Strict all-pass comparison

Compare fresh readings of the same device, field and scope against the configured target. Apply only field-defined equivalence rules, retaining the original representation. Compare opaque identifiers exactly. Unsupported methods abstain only when explicitly inapplicable. A failed expected method never abstains

| Condition in priority order | Summary | Tone |
| --- | --- | --- |
| Any applicable mismatch | 不一致 · Mismatch | Red |
| Failure, invalid evidence, stale data, duplicate source or partially completed check without mismatch | 检查不完整 · Incomplete | Amber |
| All applicable methods match and at least one applies | Actual value | Green |
| Applicable methods exist but none has been attempted | — | Gray |
| No applicable method | 不支持 · Unsupported | Gray |
| Valid observation without a configured target | Actual value, excluded from consistency totals | Neutral |

Derive the summary once per snapshot and share it across views. A single successful method displays its actual value even on mismatch. Multiple methods start collapsed. In Details, activate the Observed cell or arrow to show each method, value and independent tone. Keep inapplicable methods visible for inspection. Color only the observed result. Omit extra status columns, duplicate labels and pass percentages

### 4.2 Exposure acceptance

Record the field, observer, acquisition method, Windows build, VEIL revision and redacted result. An unauthorized disclosure fails the relevant privacy check even when other methods match. A blocked upload does not establish that local collection was prevented. Missing evidence stays unverified

**Implemented** — Windows build uses registry and WMI observations. Installed memory uses a system total and a WMI module total. Neither has a configured identity target. This exercises multi-source presentation only. Hardware identifier coverage and Windows 11 acceptance remain pending

## 5. Architecture

```mermaid
flowchart TD
    GUI[Desktop GUI] --> Core[Identity and Configuration Core]
    GUI --> Deploy[Deployment Manager]
    Core --> Inventory[Read-only Inventory]
    Core --> Profiles[Current Configuration]
    Core --> System[System Configuration]
    Deploy --> Backend[Supported Platform Interfaces]
    Inventory --> Backend
    Profiles --> Store[Protected Local Storage]
    System --> Backend
```

### 5.1 GUI

Displays identity comparisons, configuration, deployment and diagnostics. Ordinary viewing does not require elevated privileges. Authorized changes use a narrowly scoped privileged operation.

### 5.2 Identity and configuration core

Owns the current configuration lifecycle, input validation, comparison, configuration persistence and access control. Avoid unnecessary services or processes.

### 5.3 Platform backend

Keep collection, configuration and validation in user mode by default. **Planned evaluation only** — Require a documented gap in supported user-mode diagnostics before proposing a software driver. A software driver need not control physical hardware. No replacement OEM driver, dedicated network driver or driver per device is assumed

Any kernel proposal requires a supported Windows interface, least-privilege access, independent review, trusted Microsoft signing for deployment, isolated testing and verified rollback. Exclude vulnerable-driver loading (BYOVD) and signature bypass. Signing establishes eligibility for loading, not privacy coverage

**Known exposure risk — NDIS**. Windows network drivers report permanent and current MAC addresses separately in [NDIS adapter attributes](https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/miniportgeneralattributes/ns-miniportgeneralattributes-ndis_miniport_adapter_general_attributes). A built-in adapter’s permanent address may remain readable even when the current address changes. This can allow device correlation across address changes. Actual access by a given observer on Windows 11 23H2 and later remains unverified. A matching current address or a loaded driver cannot establish NDIS-wide protection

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

Only explicitly supported non-security settings may enter a batch adjustment. Preview changes, require authorization, record results and permit restoration of VEIL-managed settings.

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

Treat VBS, HVCI and Hyper-V disabled with VT-d or IOMMU enabled as an externally described test environment only. Never require these settings for startup, label enabled protections as failures or claim a capability is running merely because it is available

Security settings may be managed by authorized external enterprise processes. VEIL does not automate their weakening or bypass their enforcement.

A 100-year update pause is not a supported Windows servicing guarantee. Preserve servicing components and recovery paths; do not make compatibility depend on blocking update endpoints or removing update services.

## 7. Deployment

Distribute one x64 executable with no separate GUI runtime or companion collector. **Implemented** — Install and Uninstall manage only the current user’s Start menu shortcut. Keep the program file in place while registered. Maintenance never rotates or removes the current set. Signed deployment, repair and interrupted-operation recovery remain unverified

## 8. Desktop interface

Follow [Quiet Precision](DESIGN.md). Use exactly four top-level tabs with Settings at the right. Only Details has a sidebar. No preset, draft, profile history or separate About page

| Page | Contract |
| --- | --- |
| 概览 · Overview | Existing mark, wordmark and installation status in one row with checked, matched, mismatched and failed counts. Show selected fields, Read Again, View all, OS build and last read time |
| 详细信息 · Details | Populated modules with counts, fixed headers, scrolling, resizable columns, bilingual and field-ID search, mismatch filter, selection, copy, export and Technical Details |
| 系统调整 · Adjustments | Separate configured state, capability and runtime status. Check Again updates diagnostics. Preview current and proposed settings, impact, privileges and restart requirements before confirmation. Record results, support confirmed restoration and recheck changes. Show Restart Required while pending |
| 设置 · Settings | Confirm installation and removal separately. Enable only the applicable action and disable both while busy or unknown. Include language, appearance, motion, About, copyable build details and third-party licenses |

Use 信息项 (Item), 真实值 (Original), 设定值 (Configured) and 读取值 (Observed) throughout. Navigation, filtering and expansion reuse the snapshot. Keep expensive work asynchronous, distinguish old data after failure and prevent duplicate submissions

Place 换面纱 (Change Veil) only at the lower right of Overview as a secondary action without a refresh icon. Default focus to 取消 (Cancel). Show “将重新生成一套配置，替换当前配置。此操作与安装、卸载无关。” Require 确认更换 (Change Veil) and report the actual outcome

Default to system language, theme and motion. Support Simplified Chinese and English, independent light and dark palettes, high contrast, keyboard focus, assistive technology and Per-Monitor V2. Retain the original logo and [Reveal & Shine](MOTION.md). Respect reduced motion

### 8.1 Lightweight acceptance targets

Target Windows 11 23H2 build 22631 and newer on x64 with `x86_64-pc-windows-msvc`. Prefer GPU rendering with WARP fallback. Pace animation to the display and repaint only on demand at rest. Target a GUI executable ≤ 3 MB, idle working set ≤ 20 MB, near-zero idle CPU and cold start to first paint ≤ 300 ms. Measure the GUI separately from inventory and system tasks. These are targets pending native measurement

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
| P0 | Stable current configuration across restart and repair |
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
- Verify physical-host exposure per field and observer under section 4.2
- Whether a trusted kernel component is required and feasible.
- Qualify protected storage and recovery of persisted random assignments
- Qualify trusted single-executable distribution and recovery
- Desktop and shortcut lifecycle acceptance on Windows 11
- Enterprise review and release verification process.

## 12. Responsibility

VEIL is shared as open-source software for authorized enterprise use. Operators must determine applicable legal, contractual, privacy and security requirements before deployment. The project does not grant permission to interfere with systems or services operated by others.

See [Responsible use](RESPONSIBLE-USE.md) and the [MPL-2.0 license](../LICENSE). The specification is not a certification, compliance guarantee or assurance of production readiness.

<p align="center">
  <img src="assets/logo.svg" width="116" alt="VEIL logo">
</p>

<h1 align="center">V E I L</h1>

<p align="center">
  A lightweight, modern toolkit for Windows hardware identity privacy and system configuration.
</p>

<p align="center">
  <a href="LICENSE"><img alt="License: MPL-2.0" src="https://img.shields.io/badge/license-MPL--2.0-64748b?style=flat-square"></a>
  <img alt="Platform: Windows x64" src="https://img.shields.io/badge/platform-Windows%20x64-64748b?style=flat-square">
  <img alt="Status: Desktop development" src="https://img.shields.io/badge/status-desktop%20development-64748b?style=flat-square">
</p>

<p align="center">
  <a href="#overview">Overview</a> ·
  <a href="#design-goals">Design</a> ·
  <a href="#documentation">Docs</a> ·
  <a href="#responsible-use">Responsible use</a>
</p>

---

## Overview

VEIL is an open-source project designed for enterprise IT teams and authorized endpoint administrators.

It brings hardware identity inventory, scoped device privacy, local system configuration and deployment management into a compact desktop experience. Its focus is predictable, manageable operation without compromising the normal functionality of Windows and connected hardware.

> [!NOTE]
> The native Rust desktop targets Windows 11 23H2 (build 22631) or newer on x64. No Windows build has completed acceptance testing. Draft aliases remain local and are not delivered to applications

> [!WARNING]
> **Prohibited use:** Do **not** use VEIL alongside games (including normal, non-cheating gameplay sessions), for anti-cheat bypass, ban evasion, circumvention of service rules, or unauthorized modification of devices or third-party systems. It is intended solely for legitimate, explicitly authorized enterprise-owned environments (asset management, privacy research, and controlled testing). Even without cheating intent, games or security software may classify the environment as anomalous and refuse launch, force exit, restrict accounts, or issue bans. No guarantee of compatibility, safety, non-detection, or ban avoidance is provided. See [Responsible use](docs/RESPONSIBLE-USE.md).

## Desktop

The desktop ships as one executable. No external GUI runtime or separate collector is required. Keep the file in a stable location if you install its optional Start menu shortcut

- **Overview** shows key readings and comparison totals. Change Veil replaces the current local set after confirmation
- **Details** shares the snapshot. Click a multi-source Observed cell or press Enter on its row to inspect each method. Ctrl+F opens search. Enter moves from search to the table. F5 repeats the current page’s read-only check. Ctrl+C copies the selected cell. With the table focused, Ctrl+1 through Ctrl+4 copy Item, Original, Configured or Observed from the selected row. Copies omit expansion arrows and display indentation. Ctrl+A selects text in search or the details panel. Escape closes the panel or clears focused search. Technical Details opens selectable text. Copy includes visible values. Export Report includes only filtered field names and consistency outcomes, excludes raw values and diagnostics, and marks privacy protection unverified
- **Adjustments** inspects Windows posture. The only supported change is a reversible user preference for access key underlines
- **Settings** manages the shortcut, preferences, build details and third-party notices

## Run from source

Use an x64 Visual Studio developer shell with the Windows SDK, Rust and the MSVC target

```powershell
cargo build --locked --release --target x86_64-pc-windows-msvc -p veil-desktop
./target/x86_64-pc-windows-msvc/release/veil-desktop.exe
```

### Developer CLI

Use Rust with the pinned toolchain on Windows x64. Run these commands from the repository root without elevation in an authorized test environment

```powershell
cargo run --locked -p veil-cli -- inventory
cargo run --locked -p veil-cli -- environment
cargo run --locked -p veil-cli -- doctor
```

Inventory reports host aggregates and per-interface network properties without device identifiers. Environment reports selected capabilities. Doctor combines both and counts fresh results. Exit code `4` means partial results, `3` an unsupported platform, and `2` invalid arguments. A zero exit code only confirms that the requested readings were available

Use `veil report export --redacted` to write the diagnostic summary to standard output. It still includes system capabilities and network configuration statistics

### Developer-only local drafts

Use `veil profile create --scope <label>` to create a draft. Supply a non-sensitive, approved scope label. Windows Credential Manager stores a draft for the current user on this computer. Repeating the command returns the existing management ID. The label is visible in the credential target. Never use a hardware identifier or secret as a label

To replace the complete draft set, run `veil profile rotate <id> --revision <current-revision>`. This replaces all four random application aliases (system, storage, network and display) in one credential and increments the revision. The old set is not retained. A stale revision is rejected. Inventory refresh, program restart and repeat creation never rotate the set

Use `veil profile list` and `veil profile show <id>` to inspect management IDs and revisions. The CLI never prints the application pseudonym. `veil validate <id>` reports `Unknown` and exits with code 4 for drafts. No application receives an identity

## Design goals

| | |
| --- | --- |
| **Stable identity** | Persistent profiles for authorized applications and managed workspaces. |
| **Clear visibility** | Compare original, desired and observed attributes within a declared scope. |
| **Native functionality** | Preserve networking, storage and hardware capabilities, including IPv6. |
| **Simple administration** | A compact GUI for local configuration, deployment and diagnostics. |
| **Recoverable by design** | Repeatable repair, restoration and clean removal of managed components. |
| **Enterprise focus** | Explicit authorization, accountable administration and privacy-conscious diagnostics. |

## Product direction

The desktop calls the shared Rust inventory and validation libraries directly. VEIL does not claim universal hardware identity replacement

## Documentation

| Document | Description |
| --- | --- |
| [Product specification](docs/SPEC.md) | Requirements, enterprise scope, gaming exclusion, architecture and acceptance criteria |
| [Development handbook](docs/DEVELOPMENT.md) | Implementation contracts, architecture, milestones, test cases and release gates |
| [Brand identity](docs/BRAND.md) | Quiet Precision language, logo, palette and product voice |
| [Design system](docs/DESIGN.md) | Theme tokens, layout principles and static UI preview |
| [Motion specification](docs/MOTION.md) | **Reveal & Shine** launch sequence, timing tokens, Reduced Motion and [SVG preview](assets/motion/reveal-and-shine.svg) |
| [Responsible use](docs/RESPONSIBLE-USE.md) | Permitted enterprise scope, explicit prohibitions, risk warnings and legal notice |

## Responsible use

VEIL is shared as an independent open-source project for legitimate, explicitly authorized enterprise-owned environments (asset management, privacy research, and controlled testing). It must **not** be used alongside games (including normal gameplay), for anti-cheat bypass, ban evasion, service-rule circumvention, or unauthorized modification of devices or third-party systems.

You are responsible for obtaining explicit authorization, backing up before changes, operating in controlled isolated environments, and complying with applicable laws, licenses, and policies. Do not disable security protections; if anomalies occur, stop and recover through normal vendor support or enterprise IT. Gaming compatibility is not a development or testing objective. No game support, evasion guidance, or compatibility/safety/non-detection guarantee is provided.

The software is provided **AS IS**, without warranty, in accordance with the [Mozilla Public License 2.0](LICENSE) (Sections 6 and 7). Disclaimers do not exclude statutory liabilities that cannot legally be excluded, and do not substitute for genuine use restrictions. See [Responsible use](docs/RESPONSIBLE-USE.md) for full details.

## License

[Mozilla Public License 2.0](LICENSE).

VEIL is not affiliated with or endorsed by Microsoft.

---

<p align="center"><sub>VEIL · Identity &amp; environment management</sub></p>

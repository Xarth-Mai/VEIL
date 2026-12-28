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
  <img alt="Status: Design phase" src="https://img.shields.io/badge/status-design%20phase-64748b?style=flat-square">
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
> VEIL is currently in the design phase. The documentation describes planned capabilities, not a working release. No installation package or validated kernel driver is available yet.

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

VEIL is organized around three planned desktop views:

| View | Purpose |
| --- | --- |
| Identity | Hardware inventory, profile comparison and consistency status |
| Deployment | Component health, installation, repair and recovery |
| System | Windows environment, optional features and capability reporting |

The architecture favors user-mode components and documented platform interfaces. Any kernel component is subject to a trusted deployment path, technical review and validation. VEIL does not claim universal bare-metal hardware identity replacement.

## Documentation

| Document | Description |
| --- | --- |
| [Product specification](docs/SPEC.md) | Requirements, architecture, deployment and acceptance criteria |
| [Brand identity](docs/BRAND.md) | Logo, visual language and product voice |
| [Responsible use](docs/RESPONSIBLE-USE.md) | Intended enterprise use, operator responsibilities and legal notice |

## Responsible use

VEIL is shared as an independent open-source tool for legitimate enterprise and authorized administrative use. It is not a service for bypassing third-party security controls, licensing or access restrictions.

You are responsible for obtaining authorization, determining whether your use complies with applicable laws and agreements, and evaluating the consequences of deployment. You assume the risks of your own use and modifications, subject to applicable law.

The software is provided **AS IS**, without warranty, in accordance with the [Mozilla Public License 2.0](LICENSE). See Sections 6 and 7 of the license for the disclaimer of warranty and limitation of liability. No documentation can eliminate liabilities that cannot legally be excluded.

## License

[Mozilla Public License 2.0](LICENSE).

VEIL is not affiliated with or endorsed by Microsoft.

---

<p align="center"><sub>VEIL · Identity &amp; environment management</sub></p>

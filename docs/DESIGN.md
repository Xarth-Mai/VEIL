# Design system

- **Design language:** Quiet Precision
- **Appearance:** Dark Mode only (Light Mode permanently excluded; no theme toggle)
- **Desktop direction:** Modern Minimal Desktop + Fluent 2 native interaction
- **Status:** WPF implementation, visual acceptance pending

This document defines visual tokens, layout rules, component guidelines, and a static conceptual preview for VEIL. All interface examples, labels, and status values are illustrative preview content only and do not represent implemented software or verified capabilities.

## 1. Design principles

| Principle | Meaning |
| --- | --- |
| **Minimal** | Reduce decoration, visual noise, and unnecessary container nesting. |
| **Native** | Preserve standard Windows window chrome, snap layouts, controls, and Fluent 2 interaction conventions. |
| **Precise** | Maintain consistent alignment, crisp `1 px` rules, tabular spacing, and explicit state labels. |
| **Responsive** | Provide immediate visual feedback and avoid blocking user interaction or navigation. |
| **Accessible** | Ensure dark-mode contrast, Windows DPI scaling, full keyboard navigation, and Reduced Motion settings. |
| **Consistent** | Share one set of tokens for color, typography, spacing, borders, icons, and motion across every view. |

## 2. Design tokens

### 2.1 Color tokens

VEIL is **Dark Mode only**. Light Mode is permanently excluded: the application does not follow the system light theme and provides no theme toggle. VEIL uses Slate Gray and desaturated silver-gray neutrals on dark surfaces with minimal accent usage. Avoid large saturated fills or decorative gradients.

| Token | Value (Dark Mode) | Usage |
| --- | --- | --- |
| `color.canvas` | `#10141C` | Window background and outer shell |
| `color.surface` | `#1B222D` | Cards, panels, navigation rail, and rows |
| `color.slate` | `#64748B` | Brand mark, restrained emphasis, secondary chrome |
| `color.silver` | `#CBD5E1` | Primary brand wordmark and calm silver ink |
| `color.border` | `rgba(203, 213, 225, 0.12)` | Subtle `1 px` structural dividers and outlines |
| `color.text.primary` | `#E2E8F0` | Page titles, active values, primary labels |
| `color.text.muted` | `#94A3B8` | Descriptions, timestamps, footer metadata |

Keep dark-mode text and surface contrast at WCAG AA or higher, and never convey state through color alone—always pair semantic tones with explicit text labels and icons.

### 2.2 Typography

| Role | Font family | Size | Weight | Notes |
| --- | --- | --- | --- | --- |
| Page title | `Segoe UI Variable` | `24 px` | SemiBold | One clear title per view |
| Section heading | `Segoe UI Variable` | `14 px` | SemiBold | Subtle hierarchy without oversized banners |
| Base UI text | `Segoe UI Variable` | `13–14 px` | Regular | Labels, descriptions, table cells, navigation |
| Monospace values | `Cascadia Mono` | `13 px` | Regular | Identifiers, versions, paths, provenance values |
| Metadata / footer | `Segoe UI Variable` | `12 px` | Regular | Status bar and secondary notes |

Fallback stacks should resolve to standard system sans-serif and monospace fonts when primary fonts are unavailable.

### 2.3 Spacing, shape, and borders

| Token | Value |
| --- | --- |
| Spacing scale | `4 px`, `8 px`, `12 px`, `16 px`, `24 px`, `32 px` |
| Corner radius | `6–8 px` (controls `6 px`, cards/panels `8 px`) |
| Border width | `1 px` |
| Icon set | Lucide linear icons (`1.5 px`–`1.75 px` stroke, consistent size grid) |

Prefer clean whitespace and hairline `1 px` borders over heavy drop shadows or nested cards.

### 2.4 Motion tokens

| Interaction | Duration | Easing | Reference |
| --- | --- | --- | --- |
| Hover / micro-feedback | `120 ms` | `ease-out` | Buttons, nav items, table rows |
| Page / view transition | `180 ms` | `ease-out` | Switching between primary views |
| Launch sequence | `1400 ms` | `ease-out` | [Reveal & Shine](MOTION.md) |

## 3. Navigation structure

VEIL organizes all desktop functionality into three primary views:

| Navigation item | Scope |
| --- | --- |
| **Identity** | Hardware identity inventory, profile overview, and consistency status |
| **Deployment** | Component health, installation, repair, recovery, and package checks |
| **System** | Windows environment summary, optional features, and capability reporting |

Keep the navigation rail compact and calm. Avoid deep sub-menus, marketing banners, or status clutter.

## 4. Conceptual page preview (static)

> [!NOTE]
> The layout and values below are a **static design preview**. All profile names, states, and hardware entries are illustrative sample data and do **not** reflect a working build, active driver, or verified capability.

```text
┌──────────────────────────────────────────────────────────────────────┐
│  [V]  VEIL                                                   —  □  × │
├──────────────────┬───────────────────────────────────────────────────┤
│                  │  Identity – Hardware identity overview            │
│  > Identity      │                                                   │
│    Deployment    │  ┌──────────────────────┐ ┌─────────────────────┐ │
│    System        │  │ Profile              │ │ Environment         │ │
│                  │  │ Enterprise           │ │ Ready               │ │
│                  │  │ Default workspace    │ │ Validated           │ │
│                  │  └──────────────────────┘ └─────────────────────┘ │
│                  │                                                   │
│                  │  Hardware Status                                  │
│                  │  ┌──────────────────────────────────────────────┐ │
│                  │  │ System      · Preview placeholder            │ │
│                  │  │ Baseboard   · Preview placeholder            │ │
│                  │  │ Storage     · Preview placeholder            │ │
│                  │  │ Network     · Preview placeholder            │ │
│                  │  │ Graphics    · Preview placeholder            │ │
│                  │  └──────────────────────────────────────────────┘ │
├──────────────────┴───────────────────────────────────────────────────┤
│ Local workspace · No remote connection  VEIL v0.1.0 · Design preview │
└──────────────────────────────────────────────────────────────────────┘
```

### Canonical preview copy

| Region | Label | Sample value / sub-label |
| --- | --- | --- |
| Page header | `Identity – Hardware identity overview` | Primary preview heading |
| Summary card 1 | `Profile` | `Enterprise` · `Default workspace` |
| Summary card 2 | `Environment` | `Ready` · `Validated` |
| Status section | `Hardware Status` | `System`, `Baseboard`, `Storage`, `Network`, `Graphics` |
| Footer (left) | Workspace state | `Local workspace · No remote connection` |
| Footer (right) | Build label | `VEIL v0.1.0 · Design preview` |

## 5. Implementation notes and open items

- **UI framework:** WPF on .NET 10 uses the Windows dark theme, per-monitor DPI, keyboard controls and vector motion. The initial desktop uses Simplified Chinese strings.
- **Recovery representation:** Any repair or restore controls shown in future designs reflect planned design requirements only, not implemented or verified low-level modification paths.
- **Verification status:** Dark-mode contrast ratios, DPI scaling matrices, screen-reader announcements, and keyboard tab order have **not** yet been tested in an actual desktop build.

## Related documents

- [Brand identity](BRAND.md)
- [Motion specification](MOTION.md)
- [Product specification](SPEC.md)
- [Responsible use](RESPONSIBLE-USE.md)

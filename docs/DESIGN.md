# Quiet Precision

Windows 11 23H2 (22631) and newer, x64. Follow system appearance, UI language and animation settings by default. Support Simplified Chinese and English, independent light and dark palettes, high contrast and reduced motion. Preserve the [mark](../assets/logo.svg) and [Reveal & Shine](MOTION.md)

## Navigation

| Page | Content | Actions |
| --- | --- | --- |
| 概览 · Overview | Horizontal logo, installation state, totals and key readings | Read Again, View all, Change Veil |
| 详细信息 · Details | Populated modules, counts, shared four-column report | Search both languages or field ID, filter mismatches, expand, inspect, copy, export |
| 系统调整 · Adjustments | Environment and capabilities, separate from deployment | Check Again, preview, confirm, verify and restore supported settings |
| 设置 · Settings | Installation, language, appearance, motion and About | Install, Uninstall, build details and notices |

Use horizontal navigation with Settings at the right. Reserve the sidebar for Details. Keep one current configuration. Place 换面纱 (Change Veil) at the bottom right of Overview, with Cancel as the confirmation default. This action creates or rotates the local veil.current set. It has no effect on hardware or installation

## Comparison contract

Use 信息项 (Item), 真实值 (Original), 设定值 (Configured) and 读取值 (Observed). The current inventory uses the first successful reference in this session for unambiguous host fields. Never invent a baseline for uncorrelated devices. A missing target excludes the field from comparison totals

Each Module contains Fields. Register a ReadResult slot for every expected method, including pending reads. Preserve the method, raw value, acquisition state and error. Derive checks from the field rule and current target. Compare decimal Windows builds numerically and opaque values exactly. Keep underlying evidence available in Technical Details

| Applicable results | Observed | Tone |
| --- | --- | --- |
| Any mismatch | 不一致 · Mismatch | Red |
| Failure, invalid or partial evidence without mismatch | 检查不完整 · Incomplete | Amber |
| Every applicable method matches | Actual reading | Green |
| No reading yet | — | Neutral |
| No applicable method | 不支持 · Unsupported | Neutral |
| Successful read without target | Actual reading | Normal |

A single successful method shows its actual value even on mismatch. For multiple methods show the summary with a disclosure arrow in Details. Start collapsed and show individual values and tones on expansion. Explicitly unsupported methods abstain. Failure never counts as agreement. Do not show rates, extra columns or repeated badges. A match describes only the methods checked

Overview and Details share a snapshot. Search, filter, expansion and navigation never collect data. Windows build uses the registry and WMI. Installed memory uses the system total and the sum of reported module capacities in KiB. Both observations can share a firmware source. Scoped aliases are never inferred from host readings

## Presentation targets

- Default 1120 × 720 DIP, minimum 900 × 560, Per-Monitor V2, 24 DIP margins, 8 DIP gaps, 32 DIP controls and headers, 36 DIP rows, 160 DIP sidebar
- Segoe UI Variable and Microsoft YaHei UI, Cascadia Mono with Consolas fallback for technical values. Use 24 DIP page titles, 15 DIP sections, 26–28 DIP metrics, 14 DIP body, 13 DIP table and 12 DIP supporting text
- Dark canvas, navigation, control, divider, foreground, secondary, helper and primary button use #111113, #18181B, #202023, #28282C, #EEEEF0, #A1A1AA, #92929B and #E4E4E7. Match, mismatch and warning use #65C69A, #F07878 and #D4A65A
- Light canvas, control, divider, foreground and secondary use #FAFAFB, #F0F0F3, #DCDCE2, #19191D and #56565F. Match, mismatch and warning use #146844, #B42130 and #895300

## Acceptance pending

Verify keyboard navigation, screen readers, focus, text selection, DPI changes, themes, contrast, interrupted actions, device loss and WARP on Windows. Measure GUI startup separately from collection. Targets are at most 3 MB, 20 MB idle working set, near-zero idle CPU and 300 ms to first paint. Repaint on demand after the one-shot animation

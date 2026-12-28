# Motion specification

- **Signature Motion:** Reveal & Shine
- **Total duration:** `1400 ms` (`ease-out`)
- **Status:** Design specification and pure SVG preview

VEIL's motion reflects **Quiet Precision**: measured, restrained, and functional. Animation clarifies arrival and interaction state without spectacle, delay, or visual fatigue.

## 1. Signature Motion — Reveal & Shine

Preview asset: [`assets/motion/reveal-and-shine.svg`](../assets/motion/reveal-and-shine.svg)

<p align="center"><img src="../assets/motion/reveal-and-shine.svg" width="360" alt="VEIL Reveal & Shine motion preview"></p>

### 1.1 Timeline

| Window | Phase | Motion behavior |
| --- | --- | --- |
| `0–400 ms` | **Reveal** | Left semi-transparent ribbon (`opacity: 0.35`) grows downward along its vertical span using a clip mask. |
| `300–800 ms` | **Formation** | Right solid ribbon grows upward using a clip mask, interlocking smoothly into the geometric `V`. |
| `700–1100 ms` | **Illuminate** | The assembled mark subtly brightens to full resting clarity while the `VEIL` wordmark fades in. |
| `1000–1400 ms` | **Shine** | A restrained silver highlight (`#CBD5E1` gradient) sweeps across the **interior** of the two ribbon paths and settles cleanly at rest. |

### 1.2 Visual constraints

- Keep the highlight strictly clipped to the two exact logo ribbon paths (`<clipPath>`). No light spillover outside the silhouette.
- No rotation, bounce, overshoot, elastic easing, particles, scanlines, or neon glow.
- Author using vector paths, clip masks, opacity, and linear gradients only.
- Do **not** ship video files, GIFs, or third-party animation runtime libraries for this motion.

## 2. Playback & performance rules

- **Single play:** On formal application launch, play **Reveal & Shine** exactly once and rest on the final frame.
- **Non-blocking:** Never block initialization, add artificial delays, or force users to wait for the `1400 ms` sequence to finish before interacting.
- **Decoupled from loading:** If background initialization finishes earlier, transition cleanly without interrupting interaction. If initialization is still in progress after `1400 ms`, hold the final resting mark—do not loop the intro or invent filler animations.
- **Reduced Motion:** When the operating system requests reduced motion (e.g. `prefers-reduced-motion: reduce` or Windows Animation Effects disabled), display either the static resting mark immediately or a brief opacity-only fade-in (≤ `180 ms`) with no clip-growth or shine sweep. The SVG preview renders the static resting mark immediately under `prefers-reduced-motion: reduce`.

## 3. Interaction motion tokens

| Interaction | Duration | Easing | Behavior |
| --- | --- | --- | --- |
| Hover / focus | `120 ms` | `ease-out` | Subtle surface or border shift |
| View transition | `180 ms` | `ease-out` | Calm cross-fade between `Identity`, `Deployment`, and `System` |
| Launch sequence | `1400 ms` | `ease-out` | One-shot **Reveal & Shine** |

All interaction transitions inherit the same Reduced Motion respect and non-blocking requirement.

## 4. Technical notes and verification limits

- The preview SVG encodes pure CSS `@keyframes` inside `<style>` with zero JavaScript, zero external resources, and exact path geometry copied from [`assets/logo.svg`](../assets/logo.svg).
- **Reveal & Shine** targets VEIL's **Dark Mode only** palette (`#10141C` canvas, `#64748B` mark, `#CBD5E1` wordmark and highlight); Light Mode is permanently excluded.
- Non-animated SVG rasterizers fall back to the resting mark and wordmark by default.
- Frame pacing, GPU compositing smoothness, and native Windows Reduced Motion integration have **not** yet been tested inside a desktop application build.

## Related documents

- [Brand identity](BRAND.md)
- [Design system](DESIGN.md)
- [Product specification](SPEC.md)

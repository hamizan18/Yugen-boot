# Animation Engine

## Overview

Yugen Boot renders a simulated UEFI menu: it does not start an operating system. The frame loop in `main.rs` polls input, advances UI state using elapsed time, draws the scene and interface into a software back buffer, presents it with GOP BLT, then paces the next frame. It targets at most 30 frames per second; actual performance depends on firmware, display resolution and QEMU TCG.

## Timing and delta time

`timing::FrameClock` prefers the UEFI Timestamp protocol when it exposes a usable high-resolution counter. Otherwise, on x86_64 it calibrates the TSC against the firmware real-time clock across at least two seconds. Startup calibration is bounded and returns an error if a usable clock cannot be obtained. The fallback assumes a stable, synchronized TSC; CPU frequency behavior or virtual-machine migration can affect accuracy. Firmware RTC resolution, scheduling and adjustments also limit calibration accuracy.

`tick` reads the counter, handles its declared wrap, converts ticks to elapsed nanoseconds and retains fractional conversion remainder. Delta time is the measured time since the prior tick; it includes rendering and waiting. `pace` measures the work already done and asks UEFI to stall only for any remaining frame budget. The following tick measures actual elapsed time: the requested stall is never treated as elapsed time. Counter jumps that cannot be distinguished safely from a backward clock return an error.

## Interpolation and easing

`animation::progress` clamps progress to 0–1; a non-finite NaN starts at zero. `lerp` blends between two values. `smoothstep` eases in and out, while `ease_in` and `ease_out` are quadratic curves. UI state uses measured delta time for fades, the sliding selection and countdown. Large elapsed steps are carried across state transitions rather than depending on the number of frames rendered.

## Ambient scene and caching

`scene::Scene` caches a static sky gradient and reuses a separate scene buffer. To reduce software rasterization cost, the animated landscape fits within 512×320 while preserving aspect ratio; it is expanded to the native GOP back buffer using a precomputed horizontal map. UI, icons and typography are then rendered at native resolution. Animated elements are **not** baked into the cache:

- The moon uses a smooth pulse to vary its radius and brightness, with several translucent glow layers.
- Sixty deterministic particles drift at different speeds and sizes. Their opacity varies and fades near the vertical wrap boundary.
- Three mountain profiles move horizontally at different speeds. Each profile tiles at the screen edges; the renderer interpolates its height for each column and fills to the bottom of the screen.

Buffers and the horizontal scaling map are allocated once, not per frame. The lower-resolution landscape trades some edge sharpness for throughput; text remains native-resolution. `graphics.rs` clips drawing, blends glow and particles, and fades in place. Full-screen GOP BLT remains necessary for presentation; it does not guarantee vertical synchronization.

## UI state machine

`UiState` advances through `Intro`, `Menu`, `ToLoading`, `Loading` and `ToMenu`. Escape returns control to firmware from any phase. An input during the intro skips it and is consumed rather than also selecting an entry. In the menu, Up and Down wrap selection and pause the countdown. Enter or timeout captures the current selection and begins the transition. The loading screen shows the selected entry, `接続`, a rotating eight-dot spinner and a demo-mode notice. Enter returns through a transition to the paused menu. Transition phases ignore selection changes. Repeated Enter events require a 250 ms quiet interval; basic UEFI input does not expose key release, so this is a debounce rather than a guarantee about every firmware's repeat behavior.

The intro fades the landscape, then reveals the header, Japanese title, staggered menu entries, countdown and footer. `scene_dim` dims the scene for the intro and selection transition. Each menu item's colors interpolate independently while the highlighted bar slides between positions; rapid navigation changes its target without indexing outside the entry list. The progress bar uses the remaining elapsed time rather than frame count.

## Rendering pipeline

```text
UEFI keyboard → UI state → animation update
cached sky → animated scene → scale to GOP → dim/fade → native-resolution UI → GOP BLT
```

The graphics regression pattern is presented briefly before the animation starts. Firmware keyboard input is reset after that pattern, so keys typed during it are not accidentally applied to the intro or menu.

## Customization and performance

- Frame cap: `FRAME_DURATION` in `main.rs`.
- Landscape quality cap: `MAX_SCENE_WIDTH` and `MAX_SCENE_HEIGHT` in `main.rs`.
- Intro and selection durations: `INTRO_DURATION` and `TRANSITION_DURATION` in `ui.rs`.
- Countdown: `TIMEOUT_SECONDS` in `ui.rs`.
- Particle count, drift, fade and mountain speeds/profiles: `scene.rs`.
- Moon period, radius and glow opacity: `scene.rs`.
- Palette and design-space layout: color constants and `Layout` in `ui.rs`; landscape colors in `scene.rs`.

For an on-screen measured frame rate, build with `cargo build --locked --features profiling` and launch the resulting EFI in a virtual ESP. The optional overlay counts completed frame presentations over intervals of at least three measured seconds; it is absent from normal builds and adds some overhead. Do not use `scripts/run.ps1` to launch the profiling build: that script rebuilds the default configuration. Software rasterization, full-screen scaling and GOP BLT can be expensive; QEMU TCG performance is not a guarantee for other firmware. See `TEST_REPORT_M4.md` for measured observations and verification limits.

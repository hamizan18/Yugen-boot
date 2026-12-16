# Animation Engine

## Overview

Yugen Boot renders an animated UEFI menu and can hand selected EFI images to firmware. Fixture tests do not establish that a real OS boots. The frame loop in `main.rs` polls input, advances UI state using elapsed time, draws the scene and interface into a software back buffer, presents it with GOP BLT, then paces the next frame. The default cap is 30 FPS and is configurable; actual performance depends on firmware, resolution and QEMU TCG.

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

`UiState` manages intro, menu, transition, loading and return states. Escape returns control to firmware. Up and Down wrap selection and pause the optional countdown. Enter or timeout captures the selected entry; the loading transition leads to firmware image handoff. If the image returns or fails, its status is shown and automatic retry remains paused. A returned success is not an OS boot. Repeated Enter events require a 250 ms quiet interval; basic UEFI input does not expose key release.

The intro fades the landscape, then reveals the header, Japanese title, staggered menu entries, countdown and footer. `scene_dim` dims the scene for the intro and selection transition. Each menu item's colors interpolate independently while the highlighted bar slides between positions; rapid navigation changes its target without indexing outside the entry list. The progress bar uses the remaining elapsed time rather than frame count.

## Rendering pipeline

```text
UEFI keyboard → UI state → animation update
cached sky → animated scene → scale to GOP → dim/fade → native-resolution UI → GOP BLT
```

Normal startup presents a dark frame while discovery and timing initialize, then begins the intro. The old graphics regression pattern appears only when explicitly built with `--features graphics-test`; it is not shown in normal builds. Firmware keyboard input is reset after startup initialization so queued keys cannot accidentally select an entry.

## Customization and performance

- Frame cap: `fps_limit` in configuration (default 30).
- Landscape quality: `animation_quality` (`high` or `low`).
- Intro and selection durations: `INTRO_DURATION` and `TRANSITION_DURATION` in `ui.rs`.
- Countdown: `countdown_enabled` and `timeout_seconds` in configuration.
- Particle count, drift, fade and mountain speeds/profiles: `scene.rs`.
- Moon period, radius and glow opacity: `scene.rs`.
- Palette and design-space layout: color constants and `Layout` in `ui.rs`; landscape colors in `scene.rs`.

For an on-screen measured frame rate, build with `cargo build --locked --features profiling` and launch the resulting EFI in a virtual ESP. The optional overlay counts completed frame presentations over intervals of at least three measured seconds; it is absent from normal builds and adds some overhead. Do not use `scripts/run.ps1` to launch the profiling build: that script rebuilds the default configuration. Software rasterization, full-screen scaling and GOP BLT can be expensive; QEMU TCG performance is not a guarantee for other firmware. See `TEST_REPORT_M4.md` for measured observations and verification limits.

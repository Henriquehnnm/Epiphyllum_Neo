# Architecture research — Rust stack options

Date: 2026-12-16.

Action: `N0.A3.M2`.

This research records public documentation and technical criteria. It does not
create code and does not decide the stack alone; the final choice belongs to the
developer.

## 1. Decision criteria

1. **Presentation control**
   - Neo must own the game, asynchronous compute, presentation and image
     acquisition queues.
   - The presentation API must allow replacing the swapchain and controlling
     pacing.

2. **OpenGL/Vulkan parity**
   - No important feature may exist in only one backend.
   - Backends must share input frame, layout, filters, capture and metrics
     contracts.

3. **Android and GLES**
   - Activity lifecycle requires creating and destroying the surface on
     `Resumed` and `Suspended`.
   - GLES and Vulkan need distinct context paths.

4. **Maintenance and build cost**
   - The reference machine has 7.4 GiB of RAM and a fractional build.
   - Avoid large frameworks that over-abstract presentation.

5. **Clean-room**
   - Dependencies and frameworks are allowed if their license is in the
     inventory.
   - No solution may require reading emulator source code.

## 2. Window and events

### `winit`

Public documentation:

- creates windows and manages events;
- draws nothing;
- exposes raw window/display handles for OpenGL, Vulkan or other backends;
- has listed support for Android, desktop and more platforms.

Assessment:

- **Suitable** as the window and event layer.
- Keeps rendering under Neo control.

### Alternatives assessed

| Option | Note |
|---|---|
| `eframe` as a full framework | Simplifies window and events, but tends to hide surface and renderer; can make the interposer difficult |
| Integrated GUI graphics backend | Reduces swapchain and presentation control |
| Own native window layer | Increases maintenance and platform cost |

### Rejection criterion

Any framework will be rejected if it does not allow:

- creating a window without assuming swapchain ownership;
- exposing or allowing hooks for custom presentation;
- respecting Android lifecycle;
- coexisting with two graphics stacks.

## 3. GUI

### `egui`

The `egui` ecosystem documentation separates:

- `egui`: immediate-mode GUI library, platform- and render-agnostic;
- `egui-winit`: event, cursor, clipboard and window integration;
- `egui_glow`: renderer with `glow`;
- `egui-wgpu`: renderer with `wgpu`;
- `eframe`: framework combining window, loop and renderer.

Assessment:

- **Suitable:** `egui` + `egui-winit`.
- Neo keeps control of composition and presentation queue.
- `egui` can receive the tessellated mesh and compose it in the same
  presentation process, allowing overlay on the explicit queue.
- `eframe` should be avoided as the main controller because it abstracts
  presentation.

### Alternatives assessed

| Option | Note |
|---|---|
| Iced | Useful reactive model, but adds its own UI architecture |
| Slint | Own DSL and runtime; useful, more opaque for custom composition |
| Qt bindings | Reintroduces a large dependency not aligned with the Neo Rust target |
| Own GUI | High initial cost; only justified if `egui` blocks presentation |

### Rejection criterion

Any GUI will be rejected if it:

- assumes ownership of the surface or swapchain;
- prevents drawing the overlay on the chosen queue;
- requires a dedicated main thread incompatible with the Neo loop;
- makes telemetry and real/interpolated metrics difficult.

## 4. GPU — OpenGL

### `glutin` + `glow`

`glutin` documentation shows:

- OpenGL context and surface creation;
- no OpenGL bindings provided;
- Android support with the surface created on `Resumed` and destroyed on
  `Suspended`;
- integration with `winit`.

`glow` is the OpenGL/WebGL function layer used by the egui ecosystem.

Assessment:

- **Suitable** for OpenGL/GLES with low abstraction.
- Preserves access to state, mailbox/fences, contexts and render targets.
- Allows implementing filters, composition and capture like the Legacy
  contract.

### Alternatives assessed

| Option | Note |
|---|---|
| `wgpu` with a GL backend | Abstracts swapchain and queue; does not meet fine presentation control |
| Plain `gl` | Possible, but requires building native context and surface |
| Vulkan only | Violates immediate OpenGL/Vulkan parity |

### Rejection criterion

Any path will be rejected if it:

- hides context, surface or extensions;
- does not allow fences, mailbox or offscreen rendering;
- does not give access to texel fetch required by pass filters.

## 5. GPU — Vulkan

### `ash`

`ash` documentation shows:

- lightweight Vulkan wrapper;
- access to functions and extensions;
- focus on direct control of device, queues and swapchain.

Assessment:

- **Suitable** for Vulkan.
- Required because frame generation depends on replacing `VkSwapchainKHR` and
  on four explicit queues.

### Alternatives assessed

| Option | Note |
|---|---|
| `wgpu` | `wgpu::Surface` abstracts the swapchain; does not naturally expose replacement functions, a dedicated present queue and the full topology required by AMD FSR |
| Vulkanalia | Safer wrapper, but abstracts function loading more |
| Raw bindings | Costly and error-prone |

### Evidence of the `wgpu` limitation

The public wgpu presentation issue documents that WSI APIs have different
capabilities and that presentation abstraction is "leaky". Furthermore, AMD FSR
documentation requires replacement pointers for `vkGetSwapchainImagesKHR`,
`vkAcquireNextImageKHR`, `vkQueuePresentKHR` and swapchain create/destroy.

### Rejection criterion

Any Vulkan wrapper will be rejected if it:

- does not expose `vkCreateSwapchainKHR` and replacement pointers;
- does not allow distinct game, compute, present and acquisition queues;
- prevents per-queue submission callbacks;
- hides `VkSurfaceKHR`, device and queues.

## 6. Audio

### `cpal`

Public `cpal` documentation shows:

- low-level audio input/output library;
- streams on supported platforms;
- Android backend through AAudio;
- high-priority callback / dedicated thread;
- ALSA, CoreAudio, WASAPI and Web Audio support on other platforms.

Assessment:

- **Suitable** as the host audio layer.
- Neo keeps control of mixing, format and synchronization.

### Alternatives assessed

| Option | Note |
|---|---|
| `rodio` | Convenient playback layer, less aligned with the 3DS DSP |
| Native backends directly | High cost and per-platform code |
| `oboe` through FFI | Android-only alternative, does not solve desktop |

### Rejection criterion

Any path will be rejected if it:

- hides format, latency and callback;
- requires allocation per callback on the hot path;
- does not allow measuring delay and under/overruns;
- has no clear Android plan.

## 7. CLI and tools

In the future, the tooling layer must allow:

- `doctor`;
- headless test execution;
- manifest generation and validation;
- differential harness execution;
- telemetry reading.

`clap` is a natural candidate for declarative contracts and low dependency,
but the exact choice belongs to `N1.A3`.

## 8. Consequences for architecture

The research reinforces the following principles:

1. `winit` handles window and events.
2. `egui` handles interface, but not presentation.
3. `glutin` + `glow` provide OpenGL/GLES with control.
4. `ash` provides Vulkan with enough control for the interposer.
5. `cpal` provides low-level audio, with Android via AAudio.
6. The emulation core does not depend on these host choices.
7. Presentation is its own layer, with queues, pacing, capture and metrics.

## 9. Sources

- [Winit](https://docs.rs/winit/latest/winit)
- [Winit — feature matrix](https://github.com/rust-windowing/winit/blob/8fb7aa5cef1c3bee28730dc771c7ddb16ba47c66/FEATURES.md)
- [egui — architecture](https://github.com/emilk/egui/blob/main/ARCHITECTURE.md)
- [eframe — docs](https://docs.rs/eframe/latest/eframe/)
- [egui-wgpu — docs](https://docs.rs/egui-wgpu/latest/egui_wgpu/)
- [glutin](https://docs.rs/glutin/latest/glutin)
- [ash — docs](https://docs.rs/ash/latest/ash/)
- [cpal — docs](https://docs.rs/cpal/latest/cpal/)
- [cpal — Android/AAudio](https://docs.rs/cpal/latest/aarch64-linux-android/cpal/index.html)
- [wgpu issue #2869 — presentation](https://github.com/gfx-rs/wgpu/issues/2869)
- [AMD FSR — frame generation through swapchain](https://gpuopen.com/manuals/fsr_sdk/techniques/frame-interpolation-swap-chain/)
- [Previous frame generation research](fsr3_frame_generation.md)
</content>
# Epiphyllum Neo architecture

Date: 2026-12-16.

Action: `N0.A3`.

This document defines the target architecture of Neo. It is normative for the
next actions: `N1` onward must implement contracts compatible with it.

## 1. Permanent principles

1. **Core without host.** The emulation core does not know window, GUI, Android
   SDL, Vulkan or OpenGL.
2. **Own presentation.** The presentation layer belongs to Neo and controls
   queues, pacing, capture, overlay and fallback.
3. **OpenGL/Vulkan parity.** No essential feature may exist in only one of the
   two backends.
4. **Frame generation from the design.** Integrating presentation and frame
   generation early avoids redoing the pipeline later.
5. **Decoupled frontends.** Desktop, mobile and libretro must share the same
   core through stable contracts.
6. **Observability from the start.** Real and interpolated frames are distinct
   in metrics.
7. **Clean-room.** Third-party frameworks and libraries are allowed if their
   license is audited.
8. **Extreme performance, near-zero overhead.** Modernity is not enough: Neo
   must leave as much of the user's hardware as possible to the game. Host
   overhead stays as close to zero as possible — no unnecessary allocations,
   copies, locks, dynamic dispatch, synchronizations or host round-trips on
   the hot path; hardware capabilities are exploited wherever they measurably
   help, with deterministic fallbacks.

## 2. Chosen stack

### 2.1 Window and events

- **`winit`** to create windows and translate events.
- Neo does not use any application framework to control presentation.

### 2.2 User interface

- **`egui`** for immediate-mode interface.
- **`egui-winit`** for events, cursor and clipboard integration.
- Neo composes the UI mesh in its own presentation flow.
- **`eframe` is not used as the main controller**, because it tends to hide
  surface, loop and renderer.

### 2.3 OpenGL backend

- **`glutin`** for OpenGL/GLES context and surface.
- **`glow`** for OpenGL/WebGL functions.
- On Android, the surface is created only on `Resumed` and destroyed on
  `Suspended`.

### 2.4 Vulkan backend

- **`ash`** for Vulkan.
- Neo needs direct control of `VkSwapchainKHR`, queues, semaphores, fences and
  the replacement pointers required by AMD FSR.
- **`wgpu` is not adopted** for main presentation because it abstracts too much
  of the swapchain and queue topology.

### 2.5 Audio

- **`cpal`** as the host audio layer.
- Neo keeps control of mixing, format, callback and latency measurement.

### 2.6 CLI and tools

- In the future, CLI and harness will use declarative contracts; the exact CLI
  library choice belongs to `N1.A3`.

## 3. Platform strategy

Developer decision: **decoupled interface for future mobile and libretro**.

This means:

- the initial vertical slice remains verifiable on desktop;
- frontends are thin adapters over core contracts;
- Android and libretro cannot make the core know platform details;
- the UI and presentation pipeline accept multiple destinations;
- Android uses `winit` for windowing, `glutin`/`glow` or `ash` depending on the
  renderer, and `cpal` for audio;
- libretro will require a video, audio and input adapter, keeping the same core.

## 4. Layer diagram

```text
frontends
  desktop GUI | CLI | Android | libretro
      |
      v
host facade
  window, events, audio, clock, capture, persistent configuration
      |
      v
Neo core
  scheduler, CPU, memory map, loader, HLE, PICA200 GPU, DSP
      |
      v
renderers
  OpenGL via glutin/glow | Vulkan via ash
      |
      v
presentation
  composition, capture, pacing, interposer, frame generation, overlay
```

## 5. Architecture contracts

### 5.1 Core/host boundary

The core receives:

- loaded title and data paths;
- deterministic input frame;
- validated configuration;
- clock and scheduler;
- video and audio callbacks.

The core does not receive:

- `Window`, `WindowId`, raw GUI events;
- Vulkan/OpenGL instances;
- Android, SDL or libretro specific objects.

### 5.2 Renderer contract

Each renderer must implement a common set of operations:

- receive guest framebuffers per screen/eye;
- produce screen or eye surfaces;
- apply window adaptation filters;
- compose layout;
- capture the same filtered composition;
- deliver the composed frame to presentation;
- report capabilities, limits and fallback.

### 5.3 Presentation contract

Presentation must own:

- game queue;
- asynchronous compute queue;
- presentation queue;
- image acquisition queue;
- pacing;
- overlay/UI;
- image count and frames in flight;
- real and interpolated frame metrics.

### 5.4 Telemetry contract

Every frame must carry:

- sequence;
- real or interpolated type;
- emulation work time excluding frame limiter and vsync;
- presentation time and latency;
- backend and resolution;
- title and build.

### 5.5 Audio contract

Host audio must:

- expose a low-latency callback;
- allow a negotiated format;
- measure underruns/overruns;
- keep buffering outside the hot path;
- separate the 3DS DSP from host transport.

## 6. Target crate map

No empty crate should be created in advance. The map below is a target; each
crate enters when the corresponding action runs.

### 6.1 Core and utilities

| Target crate | Responsibility | May depend on |
|---|---|---|
| `neo-core` | types, errors, traits and basic invariants | no emulation or host |
| `neo-config` | global and per-game configuration, migration and defaults | `neo-core` |
| `neo-input` | deterministic input and device mapping | `neo-core` |
| `neo-telemetry` | logs, events, metrics and sample schema | `neo-core` |
| `neo-loader` | NCCH/CCI/ELF, title IDs and regions | `neo-core` |
| `neo-memory` | guest memory map, MMU/MPU and buses | `neo-core` |
| `neo-cpu-arm11` | ARM/Thumb, exceptions, CP15 and essential peripherals | `neo-core`, `neo-memory` |
| `neo-gpu` | PICA200 command list processing and renderer contracts | `neo-core` |
| `neo-dsp` | DSP, guest audio and mixer | `neo-core` |
| `neo-hle` | services, system loader and virtual filesystem | `neo-core`, `neo-memory`, `neo-loader` |
| `neo-system` | scheduler, system loop and public emulator API | core crates listed above |

### 6.2 Host, renderers and presentation

| Target crate | Responsibility | May depend on |
|---|---|---|
| `neo-audio-host` | host audio transport, callback and latency | `neo-dsp`, `neo-core` |
| `neo-fsr-sys` | AMD FSR SDK FFI boundary and build integration, isolated `unsafe` | Vulkan ABI definitions only (for example `ash` once introduced); no core dependency |
| `neo-frame-generation` | frame generation policy, camera, jitter and state | `neo-core`, `neo-gpu` |
| `neo-present` | composition, capture, queues, pacing and interposer | `neo-core`, `neo-gpu`, `neo-telemetry`, `neo-frame-generation`, `neo-fsr-sys` (safe wrapper), `ash` |
| `neo-renderer-gl` | OpenGL/GLES backend | `neo-gpu`, `neo-core`, `glutin`, `glow` |
| `neo-renderer-vk` | Vulkan backend | `neo-gpu`, `neo-core`, `ash` |
| `neo-frontend-facade` | host facade shared by frontends | `neo-system`, `neo-present`, `neo-audio-host`, `neo-config`, `neo-input`, `neo-telemetry` |
| `neo-frontend-desktop` | desktop frontend with `winit` and `egui` | `neo-frontend-facade`, renderers and presentation |
| `neo-frontend-android` | future Android adapter | `neo-frontend-facade` and renderers |
| `neo-frontend-libretro` | future libretro adapter | `neo-frontend-facade` |
| `neo-cli` | CLI, smoke tests and tools | `neo-frontend-facade`, `neo-telemetry`, test tools |
| `neo-difftest` | differential harness execution and comparison | `neo-frontend-facade`, `neo-telemetry` |

### 6.3 Dependency rules

1. `neo-core` does not depend on host, GUI, GPU API, host audio or emulation.
2. The core may depend on pure utilities, but never on `winit`, `egui`,
   `glutin`, `glow`, `ash`, `cpal`, Android or libretro.
3. `neo-renderer-gl` and `neo-renderer-vk` implement contracts defined in
   `neo-gpu`; they cannot be dependencies of the core.
4. `neo-present` depends on presentation abstractions and telemetry; concrete
   backends enter through traits, not through direct coupling to the core.
5. `neo-fsr-sys` is the only crate with third-party SDK FFI and concentrates
   `unsafe`; only `neo-present` may consume its safe wrapper. Renderers,
   frontends and core crates never see SDK types. Details are in
   [`fsr3_integration_contract.md`](fsr3_integration_contract.md).
6. Frontends depend on the facade, never the opposite.
7. `neo-difftest` runs Neo and Legacy as separate processes; there is no C++
   code dependency.
8. No graphics or UI dependency enters `neo-system` or emulation crates.
9. New crates may only be created when an action needs them.
10. The SDK build is out-of-tree from the pinned archive; portability patches,
   attribution and the pinned shader/permutation prerequisites follow
   [`fsr3_build_feasibility.md`](fsr3_build_feasibility.md).

## 7. Rejected alternatives

| Alternative | Reason |
|---|---|
| `eframe` as the main controller | Hides surface, loop and renderer; makes the interposer difficult |
| `wgpu` as the main path | Abstracts swapchain and queues; risk for the replacement required by FSR |
| Vulkan without OpenGL | Violates permanent parity |
| OpenGL without Vulkan | Violates permanent parity |
| Native audio on each platform | Excessive initial cost without architecture gain |
| GUI coupled to the core | Prevents desktop, Android and libretro from sharing the same core |

## 8. Recorded risks

- **OpenGL/Vulkan interoperability:** frame generation depends on the Vulkan
  path; the architecture separates renderer from presentation. `N1.A4`
  recorded the shared-memory and fallback paths in
  [`fsr3_integration_contract.md`](fsr3_integration_contract.md); capability
  probes, copy-cost measurement and parity validation remain for `N4.A5`.
- **Android:** decoupled frontends reduce rework, but lifecycle and packaging
  cost remain future work.
- **libretro:** the adapter cannot compromise the presentation contracts
  required by the first alpha.

## 9. Sources

- [`architecture_research.md`](architecture_research.md)
- [`licenses.md`](licenses.md)
- [`fsr3_frame_generation.md`](fsr3_frame_generation.md)
- [`fsr3_build_feasibility.md`](fsr3_build_feasibility.md)
- [`fsr3_integration_contract.md`](fsr3_integration_contract.md)
- [`fsr3_license_audit.md`](fsr3_license_audit.md)

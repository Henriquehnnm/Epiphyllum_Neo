# Presentation, interposer and frame generation

Date: 2026-12-16.

Action: `N0.A3`.

This document defines Neo presentation pipeline, explicit queues, swapchain
replacement contract and frame generation behavior. It is binding for `N1.A4`,
`N4.A4` and `N4.A5`.

## 1. Canonical pipeline

The order is the same as the Legacy product contract:

```text
guest framebuffers per screen/eye
  -> screen/eye surfaces
  -> window adaptation per screen/eye
  -> layout composition
  -> capture/dumping when requested
  -> composed real frame
  -> FSR presentation or normal presentation
```

Invariants:

1. Adaptation is applied once per screen/eye.
2. Final transport is not a filtering step.
3. Capture and video dumping use the same filtered composition.
4. An interpolated frame is never counted as a real frame.
5. Without support, normal presentation is used with a clear warning.

## 2. Target structures

### 2.1 Composed frame

The composed frame must carry:

- `sequence`: guest frame number;
- `kind`: real or interpolated;
- `eye_surfaces`: one entry per screen/eye;
- `layout`: dimensions, positions, stereo mode and opacities;
- `camera`: position, up, right, forward and resettable jitter;
- `present_time`: presentation target;
- `backend_handle`: opaque destination identifier;
- `capabilities`: features available on the current GPU/API.

### 2.2 Presentation boundary

`neo-present` receives composed frames and decides:

- present normally;
- present through the replacement swapchain;
- degrade with explicit warning;
- measure presentation, pacing and latency.

The GUI and capture do not access the swapchain directly.

## 3. Explicit queues

The architecture must maintain four queues:

1. **Game queue:** rendering, composition and FSR preparation.
2. **Asynchronous compute queue:** optional for auxiliary workloads.
3. **Presentation queue:** used by the replacement swapchain; must not be used
   by the Neo renderer.
4. **Image acquisition queue:** dedicated, preferably not used by the renderer.

Rules:

- The presentation queue is separate from the game queue.
- The acquisition queue is separate to avoid delaying semaphore signaling.
- Asynchronous compute is optional; if the interpolation path uses that queue,
   it must be tested and recorded.
- Per-queue submissions accept a callback, allowing ordered work without
  `waitIdle`.

## 4. Vulkan / AMD FSR integration

### 4.1 Role of `ash`

Neo uses `ash` because it needs:

- create and destroy `VkSwapchainKHR`;
- create queues and queue families;
- create semaphores, fences and command buffers;
- query and install replacement pointers;
- measure real present counts.

### 4.2 Role of `neo-fsr-sys`

`neo-fsr-sys` is the only SDK FFI boundary. It encapsulates:

- FFX context creation and destruction;
- configuration;
- query of replacement functions;
- interpolation recording callback;
- support and capability inspection.

It also owns the build of the pinned AMD SDK MIT sources, their versioned
portability patches and the isolated `unsafe` layer. No other crate may use
the SDK FFI directly. The binding contract is in
[`fsr3_integration_contract.md`](fsr3_integration_contract.md).

### 4.3 Target integration sequence

```text
1. Create instance, device and queues in `ash`.
2. Create the surface and initial Vulkan swapchain.
3. Create the FFX frame generation context through the swapchain.
4. Query replacement pointers.
5. Replace swapchain operations with the FFX path.
6. Compose the real frame into its own surface/texture.
7. Provide camera data and jitter to PrepareV2.
8. Record and dispatch interpolation.
9. Compose UI/overlay on the explicit queue.
10. Present through the replaced present pointer.
```

The `ffxConfigure` → `PrepareV2` → dispatch order must respect the API
requirement. Descriptor ownership, callbacks, queue rules, version pinning and
fallback mapping are defined in
[`fsr3_integration_contract.md`](fsr3_integration_contract.md).

### 4.4 Interpolation callback

Neo provides a callback that records interpolation into the appropriate command
buffer. The interpolation destination belongs to the presentation layer, not to
the guest renderer.

If recording fails:

- do not present uninitialized content;
- degrade to normal presentation;
- record the error and warn the user.

### 4.5 Pacing

- vsync off;
- pacing controlled by the presentation layer;
- when the driver offers assisted pacing, it may be used;
- metrics separate real frames, interpolated frames and frame limiter wait time.

## 5. OpenGL path

The OpenGL backend remains a first-class citizen. The pipeline must preserve
the same canonical order.

Target design:

1. `glutin/glow` renders and composes the real frame.
2. Composition produces one offscreen framebuffer per layout.
3. Presentation tries to present through the Vulkan layer when supported
   interoperability exists.
4. Without supported interoperability, normal OpenGL presentation is used.
5. Frame generation stays disabled in that case, with a clear warning and
   telemetry record.

Interoperability research completed in `N1.A4` is recorded in
[`fsr3_integration_contract.md`](fsr3_integration_contract.md) §4:

- Linux: external memory/semaphore path on the same physical device
  (`VK_KHR_external_memory_fd`/`VK_KHR_external_semaphore_fd` with GL
  `GL_EXT_memory_object_fd`/`GL_EXT_semaphore_fd` or the supported pair);
- Android: `AHardwareBuffer` shared-memory path on the same device;
- without a supported shared-memory pair, a staged copy path only if measured
  cost meets targets; otherwise normal OpenGL presentation with frame
  generation off and a clear warning;
- copy cost and GPU/driver limitations must be measured and recorded before
  claiming parity.

### Parity rule

While the complete OpenGL frame generation path is not validated, documentation
and UI must not claim full parity. Parity is a permanent target, not a current
assumption.

## 6. UI and overlay

- `egui` produces the UI mesh.
- UI composition occurs on the explicit presentation queue or game queue,
  depending on the replacement swapchain mode.
- UI is not drawn inside the guest renderer.
- UI must allow showing:
  - frame generation support;
  - latency;
  - real/interpolated state;
  - active fallback.

## 7. Capture, screenshot and video dumping

- Capture happens before FSR presentation.
- It reuses the composed frame and filters.
- Captures do not count as presentation.
- Video dumping must preserve layout, dimensions and shader identical to
  presentation.
- No dump is committed to the repository.

## 8. Camera, motion vectors and limitations

- Camera data is explicit and resettable.
- The 3DS does not produce motion vectors.
- The FSR line can use optical flow; lower quality is a known limitation.
- The two viewports/eyes and the 3D slider require their own camera data
  decision.
- Any limitation must appear in UI, telemetry and ledger.

## 9. Metrics and observability

Each presentation records:

- `guest_sequence`;
- `real_present_count`;
- `interpolated_present_count`;
- `frame_generation_enabled`;
- `present_backend`;
- `present_time_ms`;
- `pacing_wait_ms`;
- `latency_ms`;
- `fallback_reason`.

Rules:

- Average FPS and percentiles use real frames.
- Average latency and p95/p99 include frame generation cost when active.
- No performance metric counts an interpolated frame as emulator execution.

## 10. Mandatory fallbacks

| Condition | Behavior |
|---|---|
| Unsupported GPU/API | frame generation off, normal presentation, clear warning |
| Missing loader/FFX | normal fallback, recorded error |
| Missing required queues | do not create a frame generation path |
| OpenGL interoperability unavailable | normal OpenGL presentation, frame generation off with warning |
| Interpolation recording error | do not present garbage; degrade with warning |
| Measurement unavailable | metrics marked unknown, never invented |

## 11. Risks and mandatory research

- **OpenGL/Vulkan interoperability:** feasibility and cost must be measured
  before promising parity; the selected shared-memory and fallback paths are in
  [`fsr3_integration_contract.md`](fsr3_integration_contract.md) §4.
- **Linux/Android:** the path requires compiled MIT sources and an own layer,
  using the AMD API as the specification. The pinned SDK build evaluation and
  patch strategy are in
  [`fsr3_build_feasibility.md`](fsr3_build_feasibility.md).
- **Determinism:** differential tests must be able to disable pacing and frame
  generation.
- **Android lifecycle:** the surface is created on `Resumed` and destroyed on
  `Suspended`.

## 12. Sources

- [`architecture.md`](architecture.md)
- [`fsr3_frame_generation.md`](fsr3_frame_generation.md)
- [`fsr3_build_feasibility.md`](fsr3_build_feasibility.md)
- [`fsr3_integration_contract.md`](fsr3_integration_contract.md)
- [`fsr3_license_audit.md`](fsr3_license_audit.md)
- [AMD FSR — Frame Generation Swapchain](https://gpuopen.com/manuals/fsr_sdk/techniques/frame-interpolation-swap-chain/)
- [AMD FSR — Vulkan replacement functions](https://gpuopen.com/manuals/fsr_sdk/reference_documentation/structs/ffx_swapchain_replacement_functions/)

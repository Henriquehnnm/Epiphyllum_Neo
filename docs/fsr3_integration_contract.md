# FSR frame generation — crate and FFI integration contract

Date: 2026-12-17.

Action: `N1.A4`.

This document defines the crate boundaries, FFI boundary, swapchain
replacement contract and OpenGL/Vulkan interoperability plan for the
presentation layer that adopts the AMD FSR frame generation swapchain
replacement API. It is the design contract for later implementation actions
(`N4.A4`, `N4.A5`); no crate is created by this action.

Normative rules remain in [`AGENTS.md`](../AGENTS.md) §7 and
[`presentation.md`](presentation.md). Build feasibility and the pinned SDK
digest are in [`fsr3_build_feasibility.md`](fsr3_build_feasibility.md).

## 1. Crate boundaries

### 1.1 Ownership and dependency direction

| Crate | Responsibility | Allowed dependencies | Forbidden dependencies |
|---|---|---|---|
| `neo-fsr-sys` | Sole FFI boundary to the pinned AMD SDK C++ MIT sources; owns the C++ build, versioned portability patches, ABI layout checks and all `unsafe` for FFX calls | Vulkan ABI definitions needed by the SDK signatures (for example `ash` once introduced); C++ SDK sources at build time | `neo-core`, `neo-gpu`, `neo-telemetry`, `neo-present`, `neo-frame-generation`, renderers, frontends |
| `neo-frame-generation` | Pure policy and state: capability decisions, camera data and jitter, camera-cut/layout reset, frame-kind classification, pacing policy inputs, fallback reason; testable without GPU or SDK | `neo-core`, `neo-gpu` contracts | `neo-fsr-sys`, `ash`, `winit`, `egui`, renderers, frontends, host APIs |
| `neo-present` | Presentation pipeline: composition contract, capture ordering, explicit queue ownership, swapchain replacement interposer, UI composition queue, pacing, SDK context use through the safe wrapper of `neo-fsr-sys`, telemetry emission | `neo-core`, `neo-gpu`, `neo-telemetry`, `neo-frame-generation`, `neo-fsr-sys` (safe wrapper only), `ash` | none of the emulation core crates as direct SDK access |
| `neo-renderer-vk`, `neo-renderer-gl` | Render and compose guest screens/eyes into surfaces and deliver composed frames to presentation; report capabilities, limits, fallback | `neo-core`, `neo-gpu`, renderer stack | `neo-fsr-sys` |
| Frontends, `neo-cli`, `neo-difftest` | Host adapters and tooling | facade, presentation contract | `neo-fsr-sys` |

Rules:

1. `neo-fsr-sys` is the only crate that links the SDK, calls FFX entry points
   or exposes SDK constants and descriptors. Every `unsafe` operation on the
   FFI boundary lives there, inside a reviewed and documented module. The
   crate opts out of workspace `unsafe_code = "forbid"` explicitly; all other
   crates keep the workspace `forbid`.
2. Only `neo-present` consumes the safe API of `neo-fsr-sys`. Renderers,
   frontends and core crates never see SDK types.
3. `neo-frame-generation` stays independent from the SDK. Its tests can
   validate capability decisions, camera/jitter reset rules and real versus
   interpolated classification without a GPU.
4. Backends are selected at initialization, not per frame. The hot path has
   no dynamic dispatch or trait-object lookup added by the FFI boundary.
5. Crates are created only by the actions that implement them. `N1.A4`
   creates none; the contract above is binding when they enter.

### 1.2 Build and feature contract

- The SDK input is the externally extracted, SHA-256-verified SDK `2.4.0`
  archive described in [`fsr3_build_feasibility.md`](fsr3_build_feasibility.md).
  It is not committed to the repository.
- `neo-fsr-sys` owns an optional Cargo feature for the SDK build (for example
  `fsr-sdk`). With the feature off, or when the archive/toolchain prerequisite
  is absent, the crate exposes a disabled implementation with no GPU work and
  no FFI calls. The workspace must keep building and testing without the SDK
  archive; frontends receive a deterministic "frame generation unavailable"
  capability plus warning reason.
- With the feature on, `neo-fsr-sys` applies its versioned Neo portability
  patch series to the build copy, compiles the MIT sources for the target
  (Linux host or Android NDK) and links them statically. The Windows signed
  loader path is a separate future distribution path and is not used on
  Linux or Android.
- The crate owns hand-written `#[repr(C)]` Rust declarations/ABI checks for
  the pinned public headers. Any build-dependency (bindings generator,
  compiler driver, shader tool) must be audited in
  [`licenses.md`](licenses.md) before adoption; the FFI surface is checked
  against the pinned header layout by tests.
- Generated shader permutation headers/blobs are build outputs only. They are
  never committed and never loaded from user data or fetched at runtime.

### 1.3 Version and ABI pinning

- The contract targets the pinned SDK `2.4.0` public header set:
  `FFX_FRAMEGENERATION_SWAPCHAIN_VK_VERSION = 4.0.0` (as defined in
  `framegeneration/include/vk/ffx_api_framegeneration_vk.h`) and the
  analytical FSR 3.1.7 swapchain provider version string observed in that
  archive. Both are part of the pin; a change requires re-running the audit
  and updating this document.
- Context creation always links the version descriptors:
  `ffxCreateContextDescFrameGenerationSwapChainVersionVK` with the pinned
  swapchain version and `ffxCreateContextDescFrameGenerationVersion` with the
  pinned frame generation version.
- At initialization Neo queries the available provider/effect versions and
  requires the expected line. A missing descriptor, version mismatch,
  unsupported GPU/API or missing required queue disables frame generation and
  records a `fallback_reason`; it must never silently use another effect or a
  different ABI.
- No automatic update of the compiled SDK is performed at runtime on Linux or
  Android. The dependency is a pinned build input.

## 2. FFI boundary

### 2.1 Entry points

The only global FFX entry points exposed by `neo-fsr-sys` are the public
functions of `api/include/ffx_api.h`:

| Function | Role in Neo |
|---|---|
| `ffxCreateContext` | Create the swapchain replacement context (and, when used, the frame generation context) with descriptor chains. |
| `ffxDestroyContext` | Destroy a context; invalidates its replacement swapchain and callbacks. |
| `ffxConfigure` | Apply configuration: frame generation callbacks/enable state, UI resource registration, pacing tuning and wait callback, debug level. |
| `ffxQuery` | Query replacement function pointers, interpolation command buffer/texture, GPU memory usage, versions and capabilities. |
| `ffxDispatch` | Dispatch frame generation prepare work and swapchain present-wait/configuration work. |

Return code mapping: `ffxReturnCode_t` values `0..=7` map to an owned
`FsrError` enum (`Ok`, `Error`, `UnknownDescType`, `RuntimeError`,
`NoProvider`, `Memory`, `Parameter`, `ProviderNoSupportNewDescType`).
Unknown numeric codes are retained as an error value with the raw code.
Errors never cross the public Rust API as raw integers and never panic.

### 2.2 Descriptor chains and ownership

- All descriptor headers carry `type` and `pNext`; `neo-fsr-sys` provides
  typed builders that set the exact pinned discriminator values, validate
  chains and reject unsupported combinations before calling FFX.
- The SDK requires pointers supplied in creation descriptors (including the
  `VkSwapchainCreateInfoKHR` and `VkSwapchainKHR` storage) to remain live
  until `ffxDestroyContext`. The Rust API encodes this with owning storage
  and lifetimes; stack temporaries are not accepted for retained data.
- `VkAllocationCallbacks` is optional. If supplied, the same callbacks must
  be passed to `ffxCreateContext` and `ffxDestroyContext`; otherwise the SDK
  default allocator is used. Allocation is permitted at initialization,
  resize and context recreation only, never per presented frame.
- `neo-fsr-sys` owns no user data and no global mutable state. Each context
  is an opaque handle with an explicit lifetime; destroying a context
  releases every callback registration and replacement pointer associated
  with it.

### 2.3 Swapchain replacement surface

The contract adopts the pinned public API as the specification for the
interposer:

- `ffxCreateContextDescFrameGenerationSwapChainVK` supplies:
  - `physicalDevice` and `device`;
  - `swapchain` (`VkSwapchainKHR*`) and `createInfo`
    (`VkSwapchainCreateInfoKHR`);
  - the four explicit queue roles: `gameQueue`, `asyncComputeQueue`,
    `presentQueue`, `imageAcquireQueue`;
  - optional `VkAllocationCallbacks`.
- `ffxCreateContextDescFrameGenerationSwapChainModeVK` selects the
  composition mode. Neo prefers `composeOnPresentQueue = true` so UI and
  interpolated composition run on the explicit presentation queue and the
  game queue remains dedicated to emulation. If the presentation queue lacks
  the required capabilities for that mode, game-queue composition is used
  only when its queue topology was tested and recorded; otherwise frame
  generation is disabled with a visible warning.
- `ffxCreateContextDescFrameGenerationSwapChainVersionVK` pins the ABI as
  described in section 1.3.
- `ffxQueryDescSwapchainReplacementFunctionsVK` returns the replacement
  table Neo installs in its swapchain facade:
  - `pOutCreateSwapchainFFXAPI` (replacement of `vkCreateSwapchainKHR`);
  - `pOutDestroySwapchainFFXAPI` (replacement of `vkDestroySwapchainKHR`,
    called after context destruction);
  - `pOutGetSwapchainImagesKHR`;
  - `pOutAcquireNextImageKHR`;
  - `pOutQueuePresentKHR`;
  - `pOutSetHdrMetadataEXT`;
  - `pOutGetLastPresentCountFFXAPI`.
- `ffxQueryDescFrameGenerationSwapChainInterpolationCommandListVK` returns
  the `VkCommandBuffer` used to record interpolation commands.
- `ffxQueryDescFrameGenerationSwapChainInterpolationTextureVK` returns the
  destination interpolation texture owned by the presentation layer.
- `ffxQueryFrameGenerationSwapChainGetGPUMemoryUsageVK` and the pre-context
  `...GPU_MEMORY_USAGE_VK_V2` query expose GPU memory estimates for
  initialization checks and overlay metrics.
- `ffxConfigureDescFrameGenerationSwapChainRegisterUiResourceVK` registers
  the UI resource and its composition flags (premultiplied alpha and
  optional internal UI double buffering as pinned by the flags).
- `ffxConfigureDescFrameGenerationSwapChainKeyValueVK` sets the wait
  callback key and `FfxApiSwapchainFramePacingTuning`.

The replacement table is installed by `neo-present` as an explicit facade:
renderer and frontend code never call the raw `ash` swapchain functions
directly once the replacement path is active. Normal presentation uses the
same facade with the unmodified Vulkan functions when frame generation is
disabled, so the fallback is a backend selection at initialization and not a
per-frame branch.

### 2.4 Frame generation callbacks and descriptors

Neo follows the SDK 2.4 call contract:

1. Create context with swapchain descriptors above and configure frame
   generation through `ffxConfigureDescFrameGeneration`
   (`presentCallback`, `frameGenerationCallback`, enable flags, backbuffer
   format and generation rectangle).
2. Dispatch frame generation prepare work with
   `ffxDispatchDescFrameGenerationPrepareV2` (or the newer unified
   `ffxDispatchDescFrameGeneration` where the pinned provider uses it),
   including camera data, `frameID`, `reset`/jitter, `renderSize`,
   `frameTimeDelta` and optional depth/motion vector resources. Camera data
   is mandatory; if it is unavailable, dispatch is skipped and frame
   generation is disabled for that frame or session with a recorded reason.
   `frameID` increments by exactly one per generated frame; any jump resets
   the SDK state.
3. The provider invokes `presentCallback` for each present and
   `frameGenerationCallback` to record generation work. Neo never presents
   an uninitialized output; a callback or recording error returns a non-zero
   `ffxReturnCode_t`, disables the failed path and degrades to normal
   presentation with a warning.

Callback rules:

- Callbacks are plain C ABI functions with a user context pointer. The
  context points to preallocated presentation state whose lifetime exceeds
  the FFX context lifetime.
- The Rust trampoline catches no-unwind boundaries: no panic may cross into
  C++; an internal failure is converted to an error return code.
- Callback state must be `Send + Sync` because the SDK swapchain invokes
  callbacks from its own presentation/pacing threads. Synchronization uses
  preallocated atomics/queue-owned structures; no per-frame heap allocation.
- `FfxWaitCallbackFunc` uses a `wchar_t*` fence name in the C API. Rust does
  not pass `wchar_t` directly: the `neo-fsr-sys` adapter maps the pinned
  SDK call to an opaque Neo fence token/identifier, with platform width
  handled inside the C++ adapter, so Linux/Android `wchar_t` layout does not
  leak into public Rust types.
- `ffxConfigureDescGlobalDebug` controls SDK logging; Neo routes messages
  into its own logging boundary and never writes to stdout/stderr on the hot
  path.

## 3. Queues, composition, pacing and frame lifetime

### 3.1 Explicit queues

- **Game queue:** guest rendering, composition and FSR preparation work.
- **Presentation queue:** swapchain presentation and, when
  `composeOnPresentQueue` is selected, UI and interpolated composition.
  Must not be used by the emulation renderer for game rendering.
- **Image acquisition queue:** dedicated acquisition path so semaphore
  signaling is not delayed; preferably not shared with renderer work.
- **Asynchronous compute queue:** optional. It is supplied only when a
  compute-capable queue is available and the async path is explicitly
  enabled, tested and recorded. With async workloads disabled, no
  asynchronous queue work is assumed.

Submission ordering uses per-queue callbacks/fences and binary semaphores.
`vkQueueWaitIdle`/`vkDeviceWaitIdle` are forbidden on the presentation hot
path. The integration requires a queue topology check at initialization;
missing required queues or an unsupported composition mode disables frame
generation deterministically.

### 3.2 Pacing and UI composition

- Frame pacing uses vsync off and presentation-layer controlled timing
  (`FfxApiSwapchainFramePacingTuning` plus `ffxDispatchDesc...WaitForPresents`
  as exposed by the pinned provider). When a driver-assisted pacing path is
  available it may be used only after measurement; otherwise Neo pacing is
  authoritative.
- The swapchain provider creates internal pacing and UI/interpolated-present
  threads in the reference SDK. On Linux/Android the portability patch
  replaces Win32 primitives with portable primitives (or routes pacing
  through Neo's own layer) and preserves the public API behavior. Threads are
  created at initialization, never per frame.
- `egui` UI mesh is composed on the explicit presentation queue when
  `composeOnPresentQueue` is active; otherwise the tested game-queue mode is
  used. UI is never drawn inside the guest renderer. The UI resource is
  registered once and updated by copy/composition without per-frame
  allocations.
- Capture and video dumping occur on the composed real frame before FSR
  presentation, reuse the same filtered composition and never count as a
  presentation.

### 3.3 Image count and frames in flight

- Swapchain image count, replacement buffers, interpolation buffers and
  frames in flight are chosen at initialization knowing that an interpolated
  frame introduces an intermediate presented frame.
- Every image/semaphore/fence is owned by a preallocated slot with a fixed
  maximum frames-in-flight lifetime; presentation does not recycle an image
  until its GPU work has completed.
- Resize/recreation rebuilds slots after draining only the needed old
  resources, without waiting for GPU idle on unrelated queues.
- When frame generation is off, the facade uses normal presentation; any
  additional surface copy required by the replacement structure is measured
  and reported, never hidden.

### 3.4 Camera, jitter and geometry policy

- `neo-frame-generation` defines an explicit camera snapshot (position, up,
  right, forward, near, far, vertical FOV) supplied per real frame; camera
  data is mandatory for PrepareV2.
- Jitter is explicit and resettable: a subpixel offset plus reset flag is
  passed to the SDK; camera cuts, layout changes, resize and discontinuities
  set reset. Jitter is never inferred from guest memory or leaked across
  layouts.
- The 3DS two-viewport/stereo/3D-slider layout requires an explicit policy:
  each presented layout declares its stereo/eye composition. Frame
  generation is enabled only for a layout whose camera and interpolation
  rectangle are defined and tested; otherwise it is disabled with a warning
  rather than guessing eye cameras.
- The 3DS produces no game motion vectors. Neo does not fabricate motion
  vectors; the optical-flow path is used with optional depth resource,
  and the quality limitation is recorded in the compatibility ledger and UI.

## 4. OpenGL/Vulkan interoperability

Research outcome for the OpenGL path (permanent parity requirement,
`AGENTS.md` §7.1):

| Path | Mechanism | Status and fallback |
|---|---|---|
| Vulkan renderer | `ash` renders/composes the real frame into a Vulkan image; presentation uses the replacement swapchain facade directly | Primary path. Capability and queue checks at initialization; unsupported GPU/API disables frame generation with warning. |
| OpenGL renderer, Linux | Share composed real-frame textures with Vulkan through external memory/semaphore (`VK_KHR_external_memory_fd`/`VK_KHR_external_semaphore_fd` and GL `GL_EXT_memory_object_fd`/`GL_EXT_semaphore_fd`, or equivalent supported pair) on the same physical device | Zero-copy path where the driver exposes the matching extension pair. Capability probe at initialization; mismatch falls back. |
| OpenGL renderer, Android | Share via `AHardwareBuffer` (`VK_ANDROID_external_memory_android_hardware_buffer` and EGL/GL external-image path) on the same device | Capability probe at initialization; unsupported or incompatible formats fall back. |
| OpenGL renderer, no shared-memory support | Staged copy path if measured presentation/latency still meets targets; otherwise normal OpenGL presentation | Copy cost must be measured and reported. If unavailable or too costly, frame generation stays off with a visible warning and telemetry reason. |

Contract rules:

- OpenGL rendering/composition stays `glutin`/`glow`; it is never silently
  replaced by Vulkan rendering. Only the composed real frame (and UI/overlay
  resource) crosses to the Vulkan presentation path.
- Every interoperability path preserves layout, dimensions, filtering and
  capture identical to presentation; capture happens before FSR.
- Full OpenGL/Vulkan frame generation parity is claimed only after both
  paths pass capability, validation-layer and frame comparison tests.
  Until then UI and documentation must state the active path and fallback.
- Android lifecycle: surface create on `Resumed` and destroy on `Suspended`
  never leaks FFX contexts; the swapchain facade is rebuilt on resume.

## 5. Metrics and observability

`neo-present` reports through `neo-telemetry`:

- `kind = real` for emulated frames and `kind = interpolated` for generated
  frames; an interpolated frame is never counted in real-frame averages,
  percentiles or emulation FPS.
- Real frame sequence, present count (`getLastPresentCountFFXAPI`),
  interpolated present count, present backend (`vulkan`, `vulkan-fg`,
  `opengl`, `opengl-vulkan-shared`), present time, pacing wait, latency and
  `fallback_reason`.
- Average latency and p95/p99 include frame generation cost when active.
- Missing measurements are marked unknown, never invented. Deterministic
  differential tests can disable pacing and frame generation.

## 6. Deferred work

- Creating and implementing `neo-fsr-sys`, `neo-frame-generation` and
  `neo-present` belongs to the later actions that consume them (`N4.A4`,
  `N4.A5`); this action only fixes the contract.
- The `miniz`/inflater choice, shader compiler pinning and Win32 portability
  patches are prerequisites recorded in
  [`fsr3_build_feasibility.md`](fsr3_build_feasibility.md).
- Signed Windows DLL integration remains a separate audited distribution
  path; no signed binary is part of this contract.

## 7. Sources

- [`fsr3_build_feasibility.md`](fsr3_build_feasibility.md)
- [`fsr3_frame_generation.md`](fsr3_frame_generation.md)
- [`fsr3_license_audit.md`](fsr3_license_audit.md)
- [`presentation.md`](presentation.md)
- [`architecture.md`](architecture.md)
- Pinned AMD FidelityFX SDK `2.4.0` public headers:
  `api/include/ffx_api.h`,
  `api/include/vk/ffx_api_vk.h`,
  `framegeneration/include/ffx_framegeneration.h`,
  `framegeneration/include/ffx_framegeneration_api_types.h`,
  `framegeneration/include/vk/ffx_api_framegeneration_vk.h`.

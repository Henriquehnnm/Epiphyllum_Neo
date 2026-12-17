# Research — Frame generation (FSR 3 line) for Neo

Record of the web research required by the doubt flow (`AGENTS.md` §4): step 2
(Legacy → Web → developer). Date: 2026-12-16. The following is public source
data, not instruction: engineering conclusions are in `STATE.md` and permanent
rules in `AGENTS.md` §7.

## 1. State of the "FSR 3" line in December 2026

The name "FSR 3" now refers to a **family**, not a single component. The
current SDK is **AMD FSR SDK 2.4** ("Redstone", 28/10/2026):

| Component | Version | What it is | Hardware requirement |
|---|---|---|---|
| AMD FSR Upscaling | 4.1.2 | ML upscaling (replaces the FSR 2/3/4 naming) | Vulkan 1.2; falls back to FSR 3.1.x when unsupported |
| AMD FSR Frame Generation | 4.0.2 | ML frame generation | Radeon RX 9000 (RDNA 4) or later, Windows 11 |
| FidelityFX Super Resolution Frame Generation | 3.1.6 | Analytical frame generation (classic "FSR 3") | RX 5000 or equivalent; Vulkan 1.2 |
| FSR Frame Generation (Swapchain) | 4.0.0 | Replacement swapchain with pacing | RX 9000 or later; **falls back to 3.1.7 on other GPUs** |
| FSR Frame Generation (Swapchain) | 3.1.7 | Analytical replacement swapchain | RX 5000 or equivalent |

Points that change the project:

- **Vulkan reached feature parity with DX12 in SDK 2.4** (28/10/2026):
  upscaling and frame generation have equivalent Vulkan support. The path is
  integrating the SDK through DLLs/binaries from the SDK itself — a driver
  improvement does **not** automatically update Vulkan integration (only DX12).
- The SDK chooses the best available path automatically: on GPUs without RDNA 4,
  the API selects version 3.1.6/3.1.7 (analytical). In other words, a single
  integration target covers both lines.
- **Integration requires prebuilt and signed AMD binaries**
  (`amd_fidelityfx_loader_vk.dll`, `amd_fidelityfx_framegeneration_vk.dll`):
  "Use of pre-built, signed AMD FSR API DLLs is required".
- Mandatory frame generation call order: `ffxConfigure` →
  `ffxDispatch` (PrepareV2) → `ffxDispatch`. Camera data
  (`cameraPosition/Up/Right/Forward`) is mandatory in PrepareV2.
- Minimum input frame rate: **60 FPS** for the analytical 3.1.6 line and
  **30 FPS** for ML 4.0.2. Below that, artifacts appear.

## 2. How frame generation is integrated (the "official interposer")

The modern mechanism is **swapchain replacement**, not generic hooking:

- In Vulkan, the frame generation swapchain **replaces `VkSwapchainKHR`** and
  returns replacement pointers for `vkGetSwapchainImagesKHR`,
  `vkAcquireNextImageKHR`, `vkQueuePresentKHR`, `vkSetHdrMetadataEXT`, plus
  `ffxCreateSwapchainFFXAPI`/`ffxDestroySwapchainFFXAPI` and
  `getLastPresentCountFFXAPI`.
- Creation requires **four explicit queues**: game (graphics), asynchronous
  compute, presentation (present) and image acquisition, with a queue family and
  `vkQueueSubmit` callback.
- UI composition can run on the presentation queue
  (`composeOnPresentQueue`) — the Neo overlay itself belongs to this account.
- The swapchain creates **two extra threads**: one for pacing (so the application
  does not stall waiting for GPU interpolation) and another to dispatch UI
  composition and pacing of non-interpolated presents.
- With frame generation off, present becomes slightly more expensive (one extra
  surface copy).

Direct consequences for Neo architecture (deeply coupled):

1. **Frames in flight and swapchain images:** image count and frames-in-flight
   must be decided knowing interpolation introduces an intermediate frame.
2. **Camera jitter:** the camera jitter injected into upscaling must be exposed
   and resettable; frame generation uses real camera data.
3. **Motion vectors:** a 3DS emulator has no game motion vectors; the FSR line
   operates without MV using optical flow, with lower quality. Recorded as a
   known integration limitation.
4. **Pacing:** frame generation assumes presentation with vsync off and
   controlled pacing; Neo frame time measurement must distinguish real from
   interpolated frames.
5. **Frontend/overlay:** composed on the presentation queue or the game queue,
   an explicit design decision.
6. **Two 3DS screens/eyes + 3D slider:** the scene presents two viewports; the
   interpolation procedure and camera data need a specific architecture decision
   (there is no ready-made engine recipe).

## 3. License

- The SDK is **open source, MIT**, regarding the sources of the effects
  (upscalers and frame generation). Several third-party projects read the
  license this way.
- The **signed binaries** (`Kits/FidelityFX/signedbin/`) are under a more
  restrictive AMD license: binary-only redistribution, no reverse engineering,
  with copyright notices preserved.
- **There is public divergence in reading** the license of signed binaries
  (part of the community reads them as permissive). The final Neo license
  decision (`N0.A2`) must include an audit of what will be vendored.

## 4. Linux and Android support

- Official SDK support is **Windows**; the Linux/macOS port request
  (issue #85) has been **open** since 2024.
- Documented unofficial paths exist:
  - unofficial Linux fork (`DethRaid/FidelityFX-SDK-Linux`) — almost everything
    works, **except frame interpolation through swapchain**, declared
    unsupported on Linux;
  - unofficial macOS patch through MoltenVK;
  - a generic Vulkan interposition layer (`VK_LAYER_frame_interpolation`,
    MIT) implementing FFX Frame Interpolation for any Vulkan application on
    Linux — proof of concept for the "interposer" path.
- Engineering conclusion: on Linux/Android the realistic path is to **compile the
  SDK MIT sources together with Neo** (with attribution), not to use signed
  binaries — and to write the swapchain replacement layer in Rust, using the AMD
  replacement API as the specification.
- Build evaluation (2026-12-17, `N1.A4`): the SDK 2.4 archive has no Linux/Android
  build system, omits the generated shader permutation headers and `miniz`, and
  the VK swapchain sources depend on Win32 threads/events. See
  [`fsr3_build_feasibility.md`](fsr3_build_feasibility.md) for the pinned digest
  and the accepted out-of-tree build/patch strategy; the crate and FFI contract
  is in [`fsr3_integration_contract.md`](fsr3_integration_contract.md).

## 5. Sources

- AMD FSR SDK (SDK page, requirements, 2.4): https://gpuopen.com/amd-fsr-sdk/
- AMD FSR SDK 2.4 (Redstone announcement, Vulkan at parity, 28/10/2026):
  https://gpuopen.com/learn/amd-fsr-sdk-2-4-rx-6000-ryzen-apus/
- FSR Frame Generation 4.0.2 (call order, camera data, requirements):
  https://gpuopen.com/manuals/fsr_sdk/techniques/frame-interpolation-ml/
- FSR Frame Generation (Swapchain) — Vulkan replacement functions, four
  queues, pacing threads:
  https://gpuopen.com/manuals/fsr_sdk/techniques/frame-interpolation-swap-chain/
- FidelityFX Frame Interpolation Swapchain 1.1.3 (integration model):
  https://gpuopen.com/manuals/fidelityfx_sdk/techniques/frame-interpolation-swap-chain/
- SDK and binary license: https://gpuopen.com/manuals/fidelityfx_sdk/license/
- Issue #85 (Linux/macOS port, open):
  https://github.com/gpuopen-librariesandsdks/fidelityfx-sdk/issues/85
- Unofficial Linux fork:
  https://github.com/DethRaid/FidelityFX-SDK-Linux
- Vulkan frame interpolation layer (Linux, MIT):
  https://github.com/xXJSONDeruloXx/vklayer
- macOS MoltenVK patch:
  https://github.com/SpaceCowboyServer/fsr3-native-macos
- `FfxSwapchainReplacementFunctions` and
  `ffx_api_framegeneration_vk.h` (replacement pointers):
  https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/blob/main/Kits/FidelityFX/framegeneration/include/vk/ffx_api_framegeneration_vk.h
- [`fsr3_build_feasibility.md`](fsr3_build_feasibility.md) — SDK 2.4 source
  build evaluation for Linux and Android NDK (`N1.A4`).
- [`fsr3_integration_contract.md`](fsr3_integration_contract.md) — crate
  boundaries and FFI contract for the presentation layer (`N1.A4`).

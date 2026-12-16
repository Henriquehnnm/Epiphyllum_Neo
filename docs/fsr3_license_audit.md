# License and redistribution audit — AMD FSR SDK

Date: 2026-12-16.

Action: `N0.A2`.

This audit is documentation and distribution engineering. It records public
terms, integration obligations and consequences for Neo. It does not replace
legal advice and does not copy third-party source code.

## 1. Scope

The audit covers the **AMD FSR SDK 2.4** artifacts relevant to Neo:

- effects from `AMD FSR™ Upscaling 4.1.2` and
  `AMD FidelityFX™ Super Resolution 3.1.6`;
- frame generation effects from `AMD FSR™ Frame Generation 4.0.2`,
  `AMD FSR™ Frame Generation (Swapchain) 4.0.0`,
  `AMD FidelityFX™ Super Resolution Frame Generation 3.1.6` and
  `AMD FidelityFX™ Super Resolution Frame Generation (Swapchain) 3.1.7`;
- loader and DLLs `amd_fidelityfx_loader_vk.dll`,
  `amd_fidelityfx_upscaler_vk.dll` and
  `amd_fidelityfx_framegeneration_vk.dll`.

## 2. Public state of the FSR line in 2026

The "FSR 3" line remains a family inside **AMD FSR SDK 2.4** ("Redstone").
Components relevant to Neo are:

| Component | Version | Note |
|---|---:|---|
| AMD FSR Upscaling | 4.1.2 | ML; automatic fallback to 3.1.6 on unsupported hardware |
| AMD FSR Frame Generation | 4.0.2 | ML; Vulkan at parity with DX12 in SDK 2.4 |
| AMD FSR Frame Generation (Swapchain) | 4.0.0 | replaces `VkSwapchainKHR` |
| FidelityFX Frame Generation (Swapchain) | 3.1.7 | analytical fallback path |
| FidelityFX Frame Generation | 3.1.6 | analytical fallback path |

Documentation confirms that SDK 2.4 brings **Vulkan at feature parity with
DirectX 12** for upscaling and frame generation, with integration through the
SDK binaries. On other GPUs, the API selects the analytical 3.1.6/3.1.7 line.

## 3. License terms

The official AMD FSR SDK license page presents two distinct blocks:

1. A **binary-only** redistribution term, requiring notices and prohibiting
   reverse engineering.
2. An **MIT** term for the source files indicated in the SDK.

Practical consequence: the license cannot be treated as if the entire package
had a single term. Source files, headers, signed binaries and Neo-generated
binaries must remain separate in the provenance inventory.

For Neo:

- MIT sources may be studied, compiled and attributed;
- AMD signed DLLs must not be relicensed as Neo code;
- signed DLL redistribution requires keeping the applicable AMD term;
- reverse engineering of signed binaries is not allowed.

## 4. Technical integration obligation

SDK documentation states that official integration in SDK 2.4 uses the
`ffxCreateContext` path through a **signed loader** and that applications must
use the AMD-published signed DLLs. On Vulkan, the loader is
`amd_fidelityfx_loader_vk.dll`; effects are provided by
`amd_fidelityfx_upscaler_vk.dll` and `amd_fidelityfx_framegeneration_vk.dll`.

This is an official integration obligation, not merely a license right.

Consequences for Neo:

- Windows has a clear official path: use the signed loader and ship the
  binaries separately, with the applicable AMD terms.
- Linux and Android have no equivalent official support in this line; the
  route of compiling MIT sources and writing the own presentation layer remains
  the Neo working hypothesis.
- The hypothesis is no longer an "official AMD" integration and becomes an own
  implementation guided by the public API, with attribution preserved.

This distinction must remain explicit in architecture and provenance ledger:
using the API as a specification is distinct from embedding the official SDK.

## 5. Frame generation and swapchain

SDK 2.4 documentation confirms that, on Vulkan, the frame generation swapchain
replaces `VkSwapchainKHR` and returns replacement pointers for creation,
acquisition and presentation.

This keeps Neo permanent decisions in `AGENTS.md` §7:

- four explicit queues;
- own pacing;
- explicit-queue UI composition;
- an interpolated frame never counted as a real frame;
- clear fallback when the path is unsupported.

The audit also confirms the relevance of camera data and the `ffxConfigure` →
`PrepareV2` → dispatch order, already recorded in
[`fsr3_frame_generation.md`](fsr3_frame_generation.md).

## 6. Consequences for the Neo license

The chosen Neo license is **`MIT OR Apache-2.0`**.

It is compatible with the MIT terms of the SDK sources, provided that:

- Neo does not include AMD signed binaries in `LICENSE-MIT` or
  `LICENSE-APACHE`;
- each dependency keeps its own license;
- a third-party inventory with version, provenance, terms and files exists;
- Neo distribution documents the presence and absence of AMD effects.

Signed binaries, when used, are treated as third-party artifacts not covered by
the Neo license.

## 7. Risks and limitations

- **Linux/Android support:** official documentation consulted keeps the loader
  and signed DLL requirement and does not present full equivalent support for
  Linux/Android. The compiled MIT source path remains a technical hypothesis,
  not an AMD support promise.
- **Automatic version selection:** documentation describes automatic effect
  selection and driver update in some scenarios; Neo must allow pinning or
  disabling effects when reproducibility is affected.
- **No reverse engineering:** Neo may not derive behavior from these binaries
  through reverse engineering.
- **Public divergence:** divergence remains in public reading of some signed
  binaries; this project's conservative treatment separates them from the Neo
  license.

## 8. Sources

- [AMD FSR SDK — SDK page](https://gpuopen.com/amd-fsr-sdk/)
- [AMD FSR SDK 2.4 — "Redstone" announcement](https://gpuopen.com/learn/amd-fsr-sdk-2-4-rx-6000-ryzen-apus/)
- [AMD FSR SDK — introduction](https://gpuopen.com/manuals/fsr_sdk/getting-started/)
- [AMD FSR API — introduction](https://gpuopen.com/manuals/fsr_sdk/getting-started/ffx-api/)
- [AMD FSR SDK — license](https://gpuopen.com/manuals/fsr_sdk/license/)
- [Previous frame generation research](fsr3_frame_generation.md)
</content>
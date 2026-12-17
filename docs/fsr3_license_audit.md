# License and redistribution audit — AMD FSR SDK

Date: 2026-12-16. Updated: 2026-12-17 (`N1.A4`).

Action: `N0.A2`; source-build audit extended by `N1.A4`.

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

The `N1.A4` source-build audit is pinned to the SDK `2.4.0` archive
(`253,592,010` bytes) with SHA-256
`111f9b19c0c9b8a1f24d2a5104095b8e626f12deb4eca53cd0c29921aa1fd43a`. The
archive, extracted sources, generated shader permutation headers and compiled
outputs remain outside the repository. See
[`fsr3_build_feasibility.md`](fsr3_build_feasibility.md).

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

### 3.1 Text of the pinned `Kits/FidelityFX/docs/license.md`

The SDK archive does not contain a single uniform license file; it contains two
blocks in `Kits/FidelityFX/docs/license.md`:

1. The opening term, "The following license applies to all files except as
   noted below", is a **binary-only redistribution** term: copies may be
   distributed in binary form only, require reproduction of the copyright,
   permission notice and disclaimers, prohibit reverse engineering,
   decompilation or disassembly, and cap liability at US$10.
2. The block "These source files ... are subject to the following license"
   is the **MIT** license text. In this pinned archive the list contains 943
   bullet entries overall, including 306 under `Kits\FidelityFX`:

| `Kits\FidelityFX` area | Listed entries |
|---|---:|
| `upscalers` | 72 |
| `framegeneration` | 97 |
| `api` | 34 |
| `backend` | 7 |
| `docs` | 81 |
| `radiancecache` | 2 |
| `denoisers` | 2 |
| `readme.md` | 1 |
| `signedbin` | 10 |

The MIT-listed `Kits\FidelityFX` set includes the files needed to compile the
Vulkan path: `api/include/*`, `api/internal/*`, `backend/vk/*` (including
`ffx_vk.cpp` and `ffx_backends_vk.cpp`), `framegeneration/fsr3/internal/*`,
`framegeneration/fsr3/vk/*`, the frame-generation and upscaler HLSL shader
sources and the headers under `framegeneration/include/` and
`upscalers/include/`.

### 3.2 Signed binaries and public divergence

The list above includes the 10 `signedbin` entries (`*.dll` and `*.lib`) in
the archive's MIT block, while public documentation and other readings
describe signed binaries under the binary-only term. The archive's opening
binary-only term also states that it applies to all files except those noted
below, so the scope of MIT for prebuilt binaries is ambiguous in public
practice.

Neo keeps the conservative treatment already recorded in `N0.A2`:

- `signedbin` artifacts are **never** committed, vendored or treated as Neo
  code, independently of how the list is read;
- Neo does not rely on a signed binary on Linux or Android; the source build
  of MIT-listed files is the Linux/Android path;
- on Windows, prebuilt signed DLL redistribution remains a separate
  distribution artifact with AMD notices and the applicable terms preserved;
- no reverse engineering of signed binaries is performed.

### 3.3 Attribution checklist for compiled SDK sources

When the MIT-listed SDK sources are compiled (in the later integration action):

1. Preserve the AMD copyright line and MIT permission notice from every
   compiled source file; do not strip or replace file headers.
2. Ship the applicable AMD MIT license text, copyright notice and the
   source-file list (or an equivalent notice that covers the distributed
   files) with distributions that include the compiled SDK or its source
   patches.
3. Mark Neo's portability patches as modifications without removing the
   original AMD notices; keep the patch series and its provenance in the
   repository while keeping the patched SDK copy out of the repository.
4. Treat shader permutation headers/blobs generated from the AMD HLSL
   sources as build outputs derived from MIT-listed material: do not commit
   them, and include the AMD attribution in distribution notices when the
   generated shaders are shipped in binaries.
5. Keep the SDK source tree, generated artifacts and build outputs out of
   version control; record the pinned archive digest in build and
   distribution documentation.
6. Audit before use any dependency not covered by the SDK list, in particular
   `miniz` required by `ffx_blob_decompress.h` (the archive contains no
   `miniz.h` and `miniz` is not in the SDK license list).

Practical consequence: the license cannot be treated as if the entire package
has one term. Source files, headers, signed binaries, generated shader
outputs and Neo-generated binaries remain separate in the provenance
inventory.

For Neo:

- MIT-listed sources may be studied, compiled and attributed;
- AMD signed DLLs must not be relicensed as Neo code;
- signed DLL redistribution requires keeping the applicable AMD term;
- source patches and compiled SDK outputs preserve the AMD notices;
- reverse engineering of signed binaries is not allowed.

### 3.4 Third-party components declared by the SDK

`3rdpartynotice.md` declares vcpkg, DirectX 12 Agility SDK, Vulkan headers,
dxheaders, DXC, imgui, nlohmann json, Microsoft PIX, stb and vectormath for
the SDK samples/tools. Neo does not use the Windows sample build chain in the
Linux/Android source path; if any of these components becomes a direct build
dependency, it needs its own entry in [`licenses.md`](licenses.md). `miniz`
is not listed in the SDK notice file and is therefore an unaudited build
dependency at this point.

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
- Neo distribution documents the presence and absence of AMD effects;
- compiled SDK sources, Neo portability patches and generated shader outputs
  carry the AMD copyright and MIT notices and do not require relicensing of
  the SDK itself.

Signed binaries, when used, are treated as third-party artifacts not covered by
the Neo license. `N1.A4` adds no third-party file to the repository: the SDK
archive, extracted tree, generated permutation headers, `miniz` and signed
binary artifacts are all outside version control.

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
- **Public divergence:** divergence remains in public reading of the MIT
  block that lists the signed binaries; this project's conservative treatment
  keeps them out of the repository and separate from the Neo license.
- **Shader tooling provenance:** generating the missing permutation headers
  requires a shader compiler/tool outside the SDK archive; its license and
  provenance must be audited before it becomes a build input.
- **`miniz`:** required by the Vulkan backend's blob decompressor but absent
  from the archive; add an audited copy or an own decompressor before
  compiling that backend.

## 8. Sources

- [AMD FSR SDK — SDK page](https://gpuopen.com/amd-fsr-sdk/)
- [AMD FSR SDK 2.4 — "Redstone" announcement](https://gpuopen.com/learn/amd-fsr-sdk-2-4-rx-6000-ryzen-apus/)
- [AMD FSR SDK — introduction](https://gpuopen.com/manuals/fsr_sdk/getting-started/)
- [AMD FSR API — introduction](https://gpuopen.com/manuals/fsr_sdk/getting-started/ffx-api/)
- [AMD FSR SDK — license](https://gpuopen.com/manuals/fsr_sdk/license/)
- [Previous frame generation research](fsr3_frame_generation.md)
- [SDK 2.4 source build feasibility](fsr3_build_feasibility.md)
- [FSR integration and FFI contract](fsr3_integration_contract.md)
- Pinned AMD FidelityFX SDK `2.4.0` archive (SHA-256 in section 1):
  `Kits/FidelityFX/docs/license.md` and `3rdpartynotice.md`.

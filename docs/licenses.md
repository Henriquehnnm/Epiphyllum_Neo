# Epiphyllum Neo license and provenance

Date: 2026-12-16.

Action: `N0.A2`.

This document records the legal and provenance policy of Neo. It replaces the
absence of a license in the initial repository and serves as a reference for
distribution, packaging and future audit.

## 1. Neo license

- **Ownership:** `N0.A2`.
- **SPDX:** `MIT OR Apache-2.0`.
- **Files:**
  - [`LICENSE-MIT`](../LICENSE-MIT);
  - [`LICENSE-APACHE`](../LICENSE-APACHE);
  - [`NOTICE`](../NOTICE).

The recipient chooses MIT or Apache-2.0. It is not necessary to comply with
both.

The `MIT OR Apache-2.0` choice follows the Rust ecosystem convention and keeps
broad compatibility:

- projects needing an express patent grant can choose Apache-2.0;
- projects with GPLv2 compatibility constraints can use the MIT part;
- Rust crates, tools and documentation recognize the SPDX expression.

## 2. Contributions

Unless explicitly stated otherwise, intentional contributions to Neo are
licensed under the same `MIT OR Apache-2.0` terms, without additional clauses.

This follows Apache-2.0 section 5 and avoids adding a CLA without an explicit
developer decision.

For new Rust files, the intention is to use an SPDX identifier in the file
header, in the format:

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
```

Third-party files, generated files and material with specific notice
requirements must not receive the Neo identifier until their license is
resolved.

## 3. Provenance and clean-room

Neo is clean-room. This repository contains no source code from Epiphyllum C++,
Citra or Azahar.

Permanent consequences:

- knowledge sources: public documentation, published research and tests;
- the Epiphyllum C++ binary is the differential execution oracle;
- no Legacy code is copied, translated or transcribed;
- doubts only resolvable by Legacy source code go to the developer.

Third-party attribution is preserved even without code use. Any relevant
consultation to documentation, papers or reference projects for the product must
be recorded with source and date.

## 4. Third-party inventory

No third-party runtime dependency has been introduced. The workspace currently
contains only internal crates: `neo-core`, `neo-cpu-arm11`, `neo-telemetry`,
`neo-difftest` and `neo-cli`.

`neo-difftest` implements SHA-256 directly from the public FIPS 180-4
specification, so hashing adds no third-party crate, license or attribution
obligation.

The only third-party component already audited is the **AMD FSR SDK**. The
audit is in [`fsr3_license_audit.md`](fsr3_license_audit.md); its source-build
evaluation is in [`fsr3_build_feasibility.md`](fsr3_build_feasibility.md).

Operational summary:

| Artifact | License/restrictions | Treatment in Neo |
|---|---|---|
| SDK MIT-listed sources | MIT text for the listed files in `Kits/FidelityFX/docs/license.md` | may be studied, compiled and attributed; kept outside the Neo license and out of the repository |
| SDK headers | terms published by AMD | inventory and version pinned to the SDK `2.4.0` archive digest before integration |
| Pinned SDK archive (`2.4.0`, SHA-256 `111f9b19c0c9b8a1f24d2a5104095b8e626f12deb4eca53cd0c29921aa1fd43a`) | contains the AMD license files above | consumed out-of-tree at build time; never committed |
| Generated shader permutation headers/blobs | derived from MIT-listed HLSL sources | build outputs only; never committed; AMD attribution shipped with binaries |
| `miniz` (required by `ffx_blob_decompress.h`) | not in the SDK archive or notice file; pending audit | not adopted; audit a pinned copy or implement an own inflater before compiling the backend |
| AMD signed DLLs | AMD binary redistribution term; archive's MIT list also names these files, public reading diverges | not Neo code; never committed; separate distribution with notices, and not used on Linux/Android |
| Official SDK 2.4 integration | requires the signed loader | documented as an official path distinct from the own Linux/Android source-build implementation |

Neo-owned portability patches and the FFI/presentation contract are
documented in [`fsr3_integration_contract.md`](fsr3_integration_contract.md);
the repository contains no SDK source, archive, binary or generated shader
output in `N1.A4`.

## 5. Distribution rules

- No AMD signed DLL is covered by the Neo license.
- No binary, ROM, save, dump, shader cache or user data is committed.
- Redistribution of Neo documents which AMD effects are present and which
  fallback paths exist.
- GPU/API support and unsupported paths must be shown to the user, without
  silent degradation.
- Third-party builds and images keep their own terms and notices.

## 6. Compatibility with the FSR line

The `MIT OR Apache-2.0` choice does not incorporate or relicense the SDK.

For the FSR line, Neo must separate three things:

1. the license of its own Rust code;
2. licenses of third-party artifacts;
3. technical terms of official SDK use.

This is required because SDK documentation requires the signed loader for
official integration, while the Linux/Android Neo path depends on compiling MIT
sources and writing its own presentation layer over the public API.

## 7. Debt and pending items

- Pin and inventory any Rust dependency in `N1.A1`.
- Signed-binary treatment is fixed by `N1.A4` (see section 4): never
  committed, not relicensed, not used on Linux/Android and kept as a separate
  documented Windows distribution artifact.
- Before compiling the SDK in the integration action: audit the shader
  compiler/permutation-generation tool, resolve `miniz` (audited source or own
  inflater), preserve AMD copyright/MIT notices in Neo patches and distribution
  documents, and record every derived generated shader artifact.
- Record SDKs, models and weights as third parties before distributing them.
- Review licenses whenever a new backend, prebuilt asset or vendor enters the
  repository.

This document does not replace legal advice. It records the engineering
decision and known technical restrictions so redistribution does not happen
without information.

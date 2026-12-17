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
contains only internal crates: `neo-core`, `neo-telemetry`, `neo-difftest` and
`neo-cli`.

`neo-difftest` implements SHA-256 directly from the public FIPS 180-4
specification, so hashing adds no third-party crate, license or attribution
obligation.

The only third-party component already audited is the **AMD FSR SDK**. The
audit is in [`fsr3_license_audit.md`](fsr3_license_audit.md).

Operational summary:

| Artifact | License/restrictions | Treatment in Neo |
|---|---|---|
| SDK MIT sources | MIT | may be studied, compiled and attributed; kept outside the Neo license |
| SDK headers | terms published by AMD | must have inventory and version pinned before integration |
| AMD signed DLLs | AMD binary redistribution term, no reverse engineering | not Neo code; separate distribution with notices |
| Official SDK 2.4 integration | requires the signed loader | documented as an official path distinct from the own implementation |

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
- Decide the exact treatment of signed binaries in `N0.A3`, `N1.A4` and
  packaging.
- Record SDKs, models and weights as third parties before distributing them.
- Review licenses whenever a new backend, prebuilt asset or vendor enters the
  repository.

This document does not replace legal advice. It records the engineering
decision and known technical restrictions so redistribution does not happen
without information.

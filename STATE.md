# STATE.md — Current state (Epiphyllum Neo)

This file records the actual state, decisions, validations and exact resume
point. It does not replace the roadmap in `TODO.md` nor the rules in
`AGENTS.md`.

## Repository language rule

- All repository files must be written in international English.
- Chat output remains in Brazilian Portuguese.
- Details and exceptions: [`docs/language_policy.md`](docs/language_policy.md).

## Current position

- Phase: N2 — CPU ARM11 MPCore, in progress
- Action: `N2.A1` — ARM/Thumb decoder and vector tests
- Microaction: `N2.A1.M5` — Add vector tests, document the decoder and close
  the action (completed)
- Next microaction: none for `N2.A1`; after developer confirmation, open
  `N2.A2` — Interpreter, memory map and MMU/MPU.
- Branch: `master`, upstream `origin/master`
  (`https://github.com/Henriquehnnm/Epiphyllum_Neo.git`)
- Remote: configured on 2026-12-16.

## Progress

- Repository created in `~/Projetos/Rust/Epiphyllum_Neo`.
- Governance was created following the Epiphyllum C++ model (`AGENTS.md`,
  `TODO.md`, `STATE.md`, `.local_todo.md`), adapted to a greenfield Rust project.
- Provenance decided: **clean-room**; differential testing by running the C++
  binary.
- Active action: `N2.A1` — ARM/Thumb decoder and vector tests; `N2.A1.M5`
  completed and the action closed on 2026-12-20; phase `N2` remains in progress
  and awaits developer confirmation before `N2.A2`.
- License closed: `MIT OR Apache-2.0`, owned by `N0.A2`.
- Legal files created: `LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE` and
  `docs/licenses.md`.
- Architecture closed: `winit`, `egui`/`egui-winit`, `glutin`/`glow`, `ash` and
  `cpal`; decoupled frontends for future mobile and libretro.
- Code foundation started in `N1`: `neo-core`, workspace, CI and validation set.
- Phase `N0` was initially closed locally without a push because no remote was
  configured. After the remote was configured, history was pushed without
  `--force`.

## Environment

- Same machine as the C++ project: Intel Core i5-1135G7 (4C/8T), Intel Iris Xe
  (GT2), 7.4 GiB of RAM, Fedora Linux 45.
- Available Rust toolchain: `rustc 1.100.1 (20ddd0171 2026-11-25)` in PATH.
- Builds follow the machine rule: `CARGO_BUILD_JOBS=2`, `nice`, with no heavy
  parallel work alongside other loads.
- Epiphyllum C++ repository: `~/Projetos/C++/Epiphyllum` — the differential test
  oracle and the product that remains in distribution.

## Recorded decisions

### 2026-12-16 — Creation of Epiphyllum Neo (developer)

The developer authorized the creation of Neo: a modern Rust rewrite of the
emulator, maintained in parallel — the Epiphyllum C++ emulator is **not**
abandoned and remains a distribution product for the next 5 years. Neo runs at
its own pace, "slowly and steadily", until one day it works well enough to
replace the current codebase.

Recorded consequences:

- Neo does not block any C++ phase (F6/F7 and beyond).
- Main strategic gain: freedom of evolution and own provenance, without the
  burden of mandatory compatibility with Azahar/Citra.
- Neo development happens in its own session; the C++ repository records the
  decision in its `STATE.md`.

### 2026-12-16 — Neo provenance: clean-room (closed)

Developer decision, in response to `N0.A1.M2`. Neo is written **without reading
the code of the C++/Citra/Azahar emulators**. Permanent consequences:

- knowledge sources: public documentation (hardware, formats, services),
  published research and tests;
- the Epiphyllum C++ binary is used **only** as a differential execution oracle
  (same ROM, same input, comparing frames and audio); reading C++ code to write
  Neo modules is forbidden;
- the license remained open and belonged to `N0.A2`: with clean-room, an own
  license (for example, MIT/Apache-2.0) became possible; the choice was explicit
  from the developer;
- attribution: third-party research used in development continues documented and
  preserved, even in clean-room.

### 2026-12-16 — Vulkan and FSR 3 are permanent requirements (developer)

Developer decision, applied as an amendment to governance on 2026-12-16:

- **Vulkan is a first-class citizen** in Neo: feature, test and validation
  parity with OpenGL. Deliberate divergence from Legacy, where Vulkan scenarios
  were postponed to the RC.
- **FSR 3 line frame generation is a requirement of the first alpha**, delivered
  through a modern and clean presentation interposer. Developer justification:
  the feature is extremely tied to the code (presentation, pacing, queues,
  jitter, camera data, UI composition, image count) and fitting it later would
  mean redoing presentation.
- Permanent rules in `AGENTS.md` §7; research in
  `docs/fsr3_frame_generation.md`; roadmap adjusted (`N0.A3`, `N1.A4`,
  `N4.A5`, `N6.A1` and the Neo Alpha/Beta 1 definition).

### 2026-12-16 — Web research: FSR 3 line in December 2026

Step 2 of the doubt flow (`AGENTS.md` §4). Full sources are in
`docs/fsr3_frame_generation.md`. Summary of findings:

- "FSR 3" is now a family inside **AMD FSR SDK 2.4** ("Redstone", 28/10/2026):
  Upscaling 4.1.2 (ML), Frame Generation 4.0.2 (ML, requires RDNA 4 and
  Windows 11) and the analytical **3.1.6/3.1.7** line as universal fallback;
  the API chooses the path itself.
- **Vulkan reached feature parity with DX12 in SDK 2.4**; Vulkan integration is
  through binaries/SDK integrated into the application, not through a driver
  improvement.
- The modern mechanism is **replacement of `VkSwapchainKHR`** with replacement
  pointers (`vkGetSwapchainImagesKHR`, `vkAcquireNextImageKHR`,
  `vkQueuePresentKHR`, `vkSetHdrMetadataEXT`, create/destroy FFXAPI,
  getLastPresentCount), **four explicit queues** (game, asynchronous compute,
  presentation, image acquisition), two internal pacing/UI threads and UI
  composition assigned to a queue.
- Data requirements: mandatory call order (`ffxConfigure` →
  PrepareV2 → dispatch) and **mandatory camera data** in PrepareV2.
- Minimum input frame rate: 60 FPS (analytical) and 30 FPS (ML); below that
  there are artifacts — recorded as reinforcement that frame generation does not
  replace fixing performance.
- **License:** effect sources are MIT; the signed SDK binaries
  (`Kits/FidelityFX/signedbin/`) have a more restrictive AMD license
  (binary redistribution, no reverse engineering). There is public divergence in
  reading the binaries; the audit entered `N0.A2`.
- **Linux/Android:** no official support (issue #85 open since 2024).
  Documented unofficial paths: Linux fork (frame interpolation through
  swapchain explicitly unsupported), macOS/MoltenVK patch and a generic Vulkan
  interposition layer (MIT) that proves the "interposer" path.
- Consequence for Neo: on Linux/Android, compile the **MIT sources** of the SDK
  and write the own swapchain replacement layer, using the AMD API as the
  specification.

### 2026-12-16 — Neo license: `MIT OR Apache-2.0` (closed)

Developer decision when authorizing `N0.A2`. Neo is licensed as
**`MIT OR Apache-2.0`**, with declared ownership `N0.A2`.

Permanent consequences:

- `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE` are part of the repository;
- contribution policy: unless stated otherwise, contributions remain under the
  same dual terms;
- Rust files must use `SPDX-License-Identifier: MIT OR Apache-2.0` when
  possible, without overwriting third-party notices;
- third-party artifacts, notably the AMD FSR SDK, are not relicensed by this
  choice; the audit is in `docs/fsr3_license_audit.md`;
- while `N0.A3` was not closed, the license allowed own code but governance
  still limited work to governance, architecture and test tooling.

### 2026-12-16 — Neo target architecture (closed)

Developer decision when authorizing `N0.A3`.

- Window and events: **`winit`**.
- GUI: **`egui`** and **`egui-winit`**, without using `eframe` as the main
  controller.
- OpenGL: **`glutin`** + **`glow`**.
- Vulkan: **`ash`**, for swapchain control and the queues required by AMD FSR.
- Audio: **`cpal`**.
- Platform: decoupled frontends for future mobile and libretro.
- Normative documents: `docs/architecture.md`, `docs/presentation.md`,
  `docs/testing.md` and `docs/migration.md`.

Permanent consequence: presentation is its own layer and the core does not
depend on host, GUI, Vulkan, OpenGL or Android.

### 2026-12-16 — Legacy as absolute base and doubt flow

Developer decision, applied as an amendment to `N0.A1` (governance). The Legacy
repository (Epiphyllum C++, `~/Projetos/C++/Epiphyllum`) is the **absolute**
philosophical and technical base of Neo. When in doubt, the mandatory flow is,
in this order:

1. research in the Legacy repository (`STATE.md`, `TODO.md`, `docs/`, tests,
   configuration keys, commit history);
2. research on the Web (public documentation, published research, reference
   projects);
3. ask the developer.

The amendment coexists with clean-room because Legacy research is **knowledge**:
reading documentation, decisions, tests, specifications and observed behavior is
allowed and mandatory; transcribing source code remains forbidden. A doubt that
can only be resolved by reading source code goes directly to step 3. Recorded in
`AGENTS.md` §4 and in `README.md`.

### 2026-12-16 — Repository language migration to English (developer)

Developer decision when reopening phase `N0` as `N0.A4`:

- migrate all repository files to international English;
- adopt international English for all future files;
- keep chat output in Brazilian Portuguese;
- complete the migration before resuming `N1.A1`.

Policy: [`docs/language_policy.md`](docs/language_policy.md).

### 2026-12-17 — Extreme performance as a first-class goal (developer)

Developer decision, applied as a governance amendment: alongside modernity,
Neo's focus is **extreme performance — host overhead as close to zero as
possible; the better Neo leverages the hardware to run the game, the better**.
It is a first-order design goal, not a later optimization pass.

Recorded in:

- `AGENTS.md` §1 (identity and scope) and §6 (permanent technical rules:
  performance is part of correctness; measured, never guessed; hardware used as
  fully as the platform allows, with deterministic fallbacks);
- `docs/architecture.md` §1, permanent principle 8;
- `TODO.md` (macro alignment), `README.md` and `.local_todo.md` (locked
  decisions).

### 2026-12-17 — CLI and manifest serialization (`N1.A3`)

Developer decision applied while opening `N1.A3`: the initial CLI uses an own
deterministic command dispatcher and no third-party parser or serialization
crate. The manifest format is deterministic UTF-8 `key=value` text: one entry
per line, blank lines and `#` comments ignored, duplicate keys rejected except
repeatable `known_limitations`, and typed validation delegated to
`neo-difftest` after parsing. The workspace inventory remains internal-only:
`neo-core`, `neo-telemetry`, `neo-difftest` and `neo-cli`, with zero
third-party runtime dependencies. Revisit only with a measured or documented
need.

### 2026-12-17 — FSR SDK build and presentation contract (`N1.A4`)

Developer authorization to open `N1.A4` after closing `N1.A3`. Scope and
locked decisions recorded in `.local_todo.md`:

- The public AMD FidelityFX SDK `2.4.0` archive is pinned by SHA-256
  `111f9b19c0c9b8a1f24d2a5104095b8e626f12deb4eca53cd0c29921aa1fd43a`; the
  archive, extracted tree and build outputs stay outside version control.
- The action evaluates compiling the SDK MIT sources on Linux and the Android
  NDK and defines the crate/FFI/presentation contract. It does not vendor SDK
  sources, commit binaries, adopt signed DLLs on Linux/Android or create empty
  crates.
- The workspace keeps zero third-party runtime dependencies in this action;
  any new crate or dependency is introduced only when a later action needs it,
  with license and provenance recorded in `docs/licenses.md`.
- The presentation contract keeps the permanent rules of `AGENTS.md` §7:
  four explicit queues, own pacing and UI composition, interpolated frames
  distinct from real frames and a deterministic fallback with visible warning.

### 2026-12-17 — CPU ARM11 decoder scope (`N2.A1`)

Developer authorization to open phase `N2` and action `N2.A1` after closing
phase `N1` ("Pode prosseguir"). Scope and locked decisions recorded in
`.local_todo.md`:

- Target CPU is the ARM11 MPCore in the 3DS: ARMv6K with Jazelle, ARM and
  Thumb-1 instruction sets, ARMv6K DSP/media extensions and the pre-ARMv6T2
  32-bit `BL`/`BLX` Thumb pair. Thumb-2 and Jazelle bytecode are out of scope.
- `N2.A1` implements a decoder only: no instruction semantics, register file,
  memory map, exceptions, CP15 or scheduler. Those remain in `N2.A2`–`N2.A4`.
- The new `neo-cpu-arm11` crate is allocation-free on the decode path, keeps
  `#![forbid(unsafe_code)]` and adds no third-party dependency.
- VFPv2 coprocessor encodings are classified for later execution; floating
  point semantics are not implemented in this action.
- Test vectors come from public ARM architecture documentation; the Legacy C++
  binary remains a differential oracle only.

## N0.A1 history

| Microaction | Result | Commit |
|---|---|---|
| N0.A1.M1 | Governance structure created and repository initialized | `9b6aeb9` |
| N0.A1.M2 | Charter presented; provenance decided as clean-room; license kept open for `N0.A2` | `f55debb` |
| N0.A1.M3 | Coherence `AGENTS.md` ↔ `TODO.md` ↔ `STATE.md` ↔ `.local_todo.md` verified | `f55debb` |
| N0.A1 (amendment 1) | Legacy defined as the absolute philosophical and technical base; doubt flow Legacy → Web → developer | `860ae04` |
| N0.A1 (amendment 2) | Vulkan and FSR 3 line frame generation defined as permanent requirements; web research recorded in `docs/fsr3_frame_generation.md`; roadmap adjusted | `0bd8021` |
| N0.A1.M4 | Records corrected: amendment 2 commit, README status and license intention for `N0.A2` | `3b0f8da` |

### N0.A1 validation

- grep check: only one active action in the documents; phase `N0` has exactly
  the actions declared in `TODO.md`; no reference to a nonexistent action or
  microaction; `N0.A1.M*` numbering with no collision with the C++ roadmap.
- Push rule conditioned on the remote, and the local closing record accepted
  while there was no remote.
- No code created, consistent with the charter still incomplete (license).
- `N0.A1.M4`: `git diff --check` clean; only `.local_todo.md`, `README.md` and
  `STATE.md` changed; `N0.A2` not started; the `Dual MIT OR Apache-2.0` license
  remained only a recorded intention.

## N0.A2 history

| Microaction | Result | Commit |
|---|---|---|
| N0.A2.M1 | Action opened; license `MIT OR Apache-2.0` and ownership `N0.A2` recorded; mandatory audit defined | `a6f43ec` |
| N0.A2.M2 | AMD FSR SDK audit recorded; MIT sources, signed DLLs and loader obligation separated; Linux/Android impact documented | `e1c887d` |
| N0.A2.M3 | License materialized: `LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`, `docs/licenses.md` and README license section | `2c27dde` |
| N0.A2.M4 | Final validation and action conclusion: roadmap, documents and legal files coherent; no code created | `71f3ecf` |

## N0.A3 history

| Microaction | Result | Commit |
|---|---|---|
| N0.A3.M1 | Action opened; architectural scope and mandatory decisions recorded | `71021e2` |
| N0.A3.M2 | Stack research recorded in `docs/architecture_research.md`; `wgpu` assessed as insufficient for the swapchain control required by the interposer | `8ecec97` |
| N0.A3.M3 | Chosen stack: `winit`, `egui`/`egui-winit`, `glutin`/`glow`, `ash`, `cpal`; decoupled frontends for mobile and libretro | `5f24022` |
| N0.A3.M4 | Target crate map and dependency rules recorded in `docs/architecture.md`; no crate created | `b381a7f` |
| N0.A3.M5 | Presentation, explicit queues, AMD FSR interposer, capture, fallback and metrics defined in `docs/presentation.md` | `0bf16ce` |
| N0.A3.M6 | Vertical slice, differential manifest, metrics, forbidden artifacts and quality gates defined in `docs/testing.md` | `d947c88` |
| N0.A3.M7 | Migration contract, coexistence, save states, shader cache and cutover criterion defined in `docs/migration.md` | `cc80d96` |
| N0.A3.M8 | Final validation and action conclusion: roadmap, README and architecture documents coherent; no code created | `d9650f1` |

## N0 closure

| Step | Result | Commit |
|---|---|---|
| N0.CLOSE | Actions `N0.A1`–`N0.A3` validated; no push because no remote was configured; local record accepted | `b2ae117` |

## N1.A1 history

| Action | Microaction | Result | Commit |
|---|---|---|---|
| N1.A1 | M1 | Action opened; workspace scope and build restrictions recorded | `472da4f` |
| N1.A1 | R | Invalid migration artifacts removed from repository documents | `51519bb` |
| N1.A1 | M2 | Root workspace manifest, pinned toolchain, central lints, formatting and `.gitignore` created | `a2699ab` |
| N1.A1 | M3 | First `neo-core` crate created with shared error, result and frame types; five unit tests pass and all quality gates pass | `b2c0b03` |
| N1.A1 | M4 | CI, build documentation and complete validation added; formatting, Clippy warnings, tests and locked offline build pass | `51ff54e` |

## N1.A2 history

| Microaction | Result | Commit |
|---|---|---|
| N1.A2.M1 | Action opened; telemetry and differential harness scope recorded | `ce184f9` |
| N1.A2.M2 | Paused by the developer on 2026-12-16; partial `neo-telemetry` foundation preserved in local stash `N1.A2.M2 partial neo-telemetry` | `e4f2404` |
| N1.A2 (amendment) | Governance amended on 2026-12-17: extreme performance and near-zero overhead recorded as a permanent principle in `AGENTS.md`, `docs/architecture.md`, `TODO.md`, `README.md` and `.local_todo.md` | `920a24f` |
| N1.A2.M2 | Resumed on 2026-12-17; `neo-telemetry` completed with frame samples, logging boundary, real-frame metrics, deterministic text/CSV reports and bounded recorder; 18 tests pass and all quality gates pass | `ca83a2b` |
| N1.A2.M3 | `neo-difftest` created with versioned manifest validation, pure-Rust SHA-256 with NIST vectors, deterministic synthetic frame/audio generators and comparison primitives; 28 tests pass and no third-party dependency introduced | `62ae2f1` |
| N1.A2.M4 | New crates linked in `docs/build.md` and `docs/testing.md`; complete validation passed; action closed in `TODO.md` | `89d23c8` |

### N1.A2 validation (2026-12-17)

- `cargo fmt --all --check`: passed.
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`:
  passed.
- `cargo test --workspace`: passed, 51 tests (5 in `neo-core`, 18 in
  `neo-telemetry`, 28 in `neo-difftest`).
- `cargo build --workspace --locked --offline`: passed.
- `git diff --check`: clean.
- No third-party dependency introduced; `docs/licenses.md` records the internal
  crate inventory and pure-Rust SHA-256 provenance.

## N1.A3 history

| Microaction | Result | Commit |
|---|---|---|
| N1.A3.M1 | Action opened; CLI and test-target scope fixed with zero third-party dependencies and own deterministic `key=value` manifest format | `338da45` |
| N1.A3.M2 | `neo-cli` crate created with deterministic parser, `doctor`, `version` and `help` commands; 9 unit tests pass and no third-party dependency introduced | `6c02b51` |
| N1.A3.M3 | `synthetic-frame`, `compare-frame`, `telemetry-report` and `manifest validate` implemented with deterministic `key=value` parser; 24 CLI unit tests and all workspace quality gates pass | `b8de944` |
| N1.A3.M4 | Valid and invalid text manifest fixtures added with 8 CLI smoke integration tests invoking the built binary; 83 workspace tests pass | `0f1bf51` |
| N1.A3.M5 | CLI commands, manifest format and test-target usage documented in `docs/build.md` and `docs/testing.md`; complete validation passed; action closed in `TODO.md` | `36b0fd4` |

### N1.A3 validation (2026-12-17)

- `cargo fmt --all --check`: passed.
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`:
  passed.
- `cargo test --workspace`: passed, 83 tests (5 in `neo-core`, 18 in
  `neo-telemetry`, 28 in `neo-difftest`, 24 in `neo-cli` unit tests and 8 in
  `neo-cli` smoke integration tests).
- `cargo build --workspace --locked --offline`: passed.
- `git diff --check`: clean.
- No third-party dependency introduced; `docs/licenses.md` records the internal
  crate inventory and command-line tooling provenance.

## N1.A4 history

| Microaction | Result | Commit |
|---|---|---|
| N1.A4.M1 | Action opened; SDK archive pinned by SHA-256; build/FFI scope and evaluation boundaries recorded in `.local_todo.md` and `STATE.md`; no third-party artifact added | `e854c35` |
| N1.A4.M2 | `docs/fsr3_build_feasibility.md` records the pinned SDK 2.4 archive, toolchain/Vulkan availability, missing permutation headers and `miniz`, Win32 portability gaps, shader pipeline gaps and the out-of-tree build/patch strategy with deterministic fallback | `0d57537` |
| N1.A4.M3 | `docs/fsr3_integration_contract.md` defines crate boundaries, the isolated FFI surface, version pinning, callbacks, queue/pacing/frame-lifetime rules, OpenGL/Vulkan shared-memory and fallback paths; `docs/presentation.md` and `docs/architecture.md` aligned; no crate created | `49f2081` |
| N1.A4.M4 | `docs/fsr3_license_audit.md` records the pinned archive license structure (943 listed entries, 306 under `Kits\FidelityFX`, signed-binary divergence), attribution checklist and third-party notices; `docs/licenses.md` inventory updated; no SDK source, archive, binary or generated output committed | `4f91ee3` |
| N1.A4.M5 | Full validation passed; FSR docs cross-checked; `N1.A4` closed in `TODO.md` and phase `N1` closed; no third-party or generated artifact added | `492d71d` |

### N1.A4 validation (2026-12-17)

- `cargo fmt --all --check`: passed.
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`:
  passed.
- `cargo test --workspace`: passed, 83 tests (5 in `neo-core`, 18 in
  `neo-telemetry`, 28 in `neo-difftest`, 24 in `neo-cli` unit tests and 8 in
  `neo-cli` smoke integration tests).
- `cargo build --workspace --locked --offline`: passed.
- `git diff --check`: clean.
- Local documentation links checked; no missing link introduced by `N1.A4`.
- Repository inventory checked: no SDK archive, extracted source, generated
  permutation header, binary, shader output or `miniz` file committed; the
  workspace still has zero third-party dependencies and the same four internal
  crates.

## N1 closure

| Step | Result | Commit |
|---|---|---|
| N1.CLOSE | Phase `N1` closed after `N1.A4`; actions `N1.A1`–`N1.A4` complete; full validation passed (83 tests); phase pushed to `origin/master` without `--force` (`42d38c9..492d71d`) | `492d71d` |

## N2.A1 history

| Microaction | Result | Commit |
|---|---|---|
| N2.A1.M1 | Action opened; ARMv6K/Thumb-1 scope, decoder-only boundary, crate plan and no-third-party rule recorded in `.local_todo.md` and `STATE.md`; phase `N2` active | `18441ef` |
| N2.A1.M2 | `neo-cpu-arm11` crate created with allocation-free shared IR (registers, conditions, shifts, operands, addressing, instruction set/size, decode error); 8 unit tests; `docs/licenses.md` inventory updated; no third-party dependency | `5374467` |
| N2.A1.M3 (pause) | Paused by the developer on 2026-12-17 during M3; partial ARM decoder draft preserved in local stash `N2.A1.M3 partial ARM decoder`; M3 remains pending and unvalidated | previous commit |
| N2.A1.M3 | ARMv6K ARM-state decoder completed in `crates/neo-cpu-arm11/src/arm.rs`: data processing (immediate, register and shifted register), multiply/long multiply/`UMAAL`, halfword and dual signed multiplies, saturating and parallel/media families, extra load/store and dual transfer, word/byte and halfword/signed transfers, block transfer, branches and exchange forms, status-register access, hints, barriers, `SETEND`, `CPS`, `PLD`, `SRS`/`RFE`, `SVC`, coprocessor classes and deterministic rejection of `ARMv6T2`/`ARMv7` encodings; 41 unit tests; exported from `lib.rs`; full validation passed | `fa113ed` |
| N2.A1.M4 | ARMv6K Thumb-1 decoder completed in `crates/neo-cpu-arm11/src/thumb.rs`: immediate and register shifts, low-register add/subtract/move/compare and ALU operations, high-register operations and `BX`/`BLX`, sign/zero extension and byte reversal, register-offset and immediate load/store, PC- and SP-relative transfers, address generation and SP adjustment, `PUSH`/`POP`, `STMIA`/`LDMIA`, conditional/unconditional branches, `SVC`, `SETEND`, `CPS`, `BKPT`, and the pre-`ARMv6T2` `BL`/`BLX` halfword pair as one 32-bit instruction; instruction size and deterministic rejection of Thumb-2/reserved/`UNPREDICTABLE` encodings; 20 Thumb unit tests (61 crate total); exported from `lib.rs`; full validation passed | `30b07f7` |
| N2.A1.M5 | `docs/cpu_arm11.md` documents ARMv6K scope, public sources, crate architecture, instruction model boundary, test-vector strategy, validation set, non-goals and the differential-oracle plan; `crates/neo-cpu-arm11/tests/vectors.rs` adds 11 table-driven vector groups with field-level assertions for ARM and Thumb and undefined-encoding batteries; the vectors exposed and fixed the mistaken rejection of `B` with condition `AL`; `N2.A1` marked complete in `TODO.md`; full validation passed; awaiting developer confirmation before `N2.A2` | `4cd91b3` |

### N2.A1 validation (2026-12-20)

- `cargo fmt --all --check`: passed.
- `cargo clippy --workspace --all-targets --all-features --offline -- -D warnings`:
  passed.
- `cargo test --workspace --offline`: passed (155 tests: 24 `neo-cli` unit,
  8 CLI smoke, 5 `neo-core`, 61 `neo-cpu-arm11` unit, 11 `neo-cpu-arm11`
  vector integration, 28 `neo-difftest`, 18 `neo-telemetry`).
- `cargo build --workspace --locked --offline`: passed.
- `git diff --check`: clean.
- No third-party dependency added; workspace keeps zero runtime dependencies and
  `neo-cpu-arm11` keeps `#![forbid(unsafe_code)]` and allocation-free decoding.
- Vector-driven correction: `decode_branch_or_block` previously rejected `B`
  when `cond == AL`; ARM ARM `A8.8.18` encoding A1 permits every `cond != 1111`
  and `1111` belongs to the unconditional space, so the guard was removed and
  the unit and integration vectors now assert `B` with condition `Al`.

## N2.A1 closure

| Step | Result | Commit |
|---|---|---|
| N2.A1.CLOSE | Action `N2.A1` concluded after M1–M5; full validation passed (155 tests); pushed to `origin/master` without `--force` (`4b5f340..4cd91b3`); phase `N2` remains in progress awaiting developer confirmation before `N2.A2` | `4cd91b3` |

## N0.A4 history

| Microaction | Result | Commit |
|---|---|---|
| N0.A4.M1 | Action opened; language policy recorded in `docs/language_policy.md`; `TODO.md` and state updated | `21cf435` |
| N0.A4.M2 | Governance documents migrated to international English: `AGENTS.md`, `README.md` and `TODO.md` | `2eb5885` |
| N0.A4.M3 | State record migrated to international English | `20c3760` |
| N0.A4.M4 | Technical documentation migrated to international English: architecture, presentation, testing, migration, licenses and FSR research/audit | `e9c74c1` |
| N0.A4.M5 | Final validation and action conclusion: Portuguese prose markers absent; `docs/compatibility.md` recorded as a future `N7.A1` artifact; `N0` closed | `9a0c295` |

## N0 closure update

| Step | Result | Commit |
|---|---|---|
| N0 closure with remote | `N0.A4` concluded; phase `N0` closed and pushed to `origin/master` as `472da4f..9a0c295`, without `--force` | `9a0c295` |

## Pending items and risks

- **Parity never closes:** classic rewrite risk. Mitigation already recorded in
  `AGENTS.md`: differential testing against C++ as an oracle, per-title
  compatibility ledger and a demonstrable vertical slice in a short window
  (boot → homescreen → one playable game).
- **Cadence drift:** without minimum cadence, the parallel project dies. A
  quarter without a completed microaction is a sign of drift and must be
  recorded.
- **Provenance contamination:** choosing provenance in the middle of the project
  is the worst case; the decision is binary and must be explicit.
- **FSR SDK build prerequisites (`N1.A4`):** the shader compiler/permutation
  generation tool, `miniz`/own inflater, Win32 swapchain port and
  OpenGL/Vulkan shared-memory validation remain pending for the integration
  action; no SDK artifact is in the repository yet.
- **Data migration:** config, per-game adjustments, shader cache, save states
  and `EMU_DATA_DIR` need an early contract (`N0.A3`).
- **Decoder coverage (`N2.A1`):** ARMv6K includes media/DSP instructions and
  VFPv2 coprocessor encodings; the decoder must classify all of them even
  though execution arrives later. Thumb-2 must be rejected, not misdecoded.
- **Language migration:** the translation must preserve legal terms, roadmap
  decisions, source URLs and history without losing meaning.

## Decoder gaps deferred to later actions

The `N2.A1.M3` ARM decoder is complete for the decoder's stated scope and fails
closed on every malformed encoding exercised by the tests. The following
fine-grained `UNPREDICTABLE` register rules of secondary instruction families
are intentionally left for the execution actions (`N2.A2`–`N2.A4`) to enforce
when they touch those registers, and are recorded here so they are not lost:

- register restrictions of the packing and saturating media family
  (`PKHBT`/`PKHTB`, `SSAT`/`USAT`, `SSAT16`/`USAT16`, `USAD8`) beyond the
  fixed-field and media-family rules already applied;
- `LDC`/`STC` unprivileged `T` forms and the literal/base corner rules of the
  coprocessor memory class;
- coprocessor-space corner rules not covered by the fixed footprint checks
  (register aliasing in `MCRR`/`MRRC`, `Rt2 == Rt` and `r14`/`r15` pair rules
  in the dual coprocessor transfers).

## Exact stop point

`N2.A1` (ARM/Thumb decoder and vector tests) is complete and pushed on
2026-12-20: `N2.A1.M3`, `N2.A1.M4` and `N2.A1.M5` are committed on
`origin/master` without `--force`, `N2.A1` is marked complete in `TODO.md`, and
full workspace validation passed. Phase `N2` remains in progress. The next
action is `N2.A2` — Interpreter, memory map and MMU/MPU — and it must not start
until developer confirmation.

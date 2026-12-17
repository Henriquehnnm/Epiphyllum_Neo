# TODO.md — Implementation roadmap

This file defines the Neo macro roadmap in **Phases → Actions**. The
microactions of the active action belong exclusively to `.local_todo.md`.

## Roadmap rules

- An action may only start after the previous one is complete and confirmed by
  the developer.
- Only one action is active at a time.
- Each active action has its atomic microactions recorded in `.local_todo.md`.
- An action is marked complete only after its full validation.
- Phase closing requires a push and a record in `STATE.md`, according to
  `AGENTS.md`. Without a configured remote, the push is replaced by a local
  record.
- This file does not contain microactions or execution lists. Execution details
  belong to `.local_todo.md`; decisions belong to `STATE.md`.

## Macro alignment

Neo reuses the Epiphyllum Beta alignment as a quality mirror, with its own
deliverables. Extreme performance is a first-class goal from the first line of
code: host overhead as close to zero as possible, with the hardware used as
fully as possible for the game (`AGENTS.md` §1 and §6).

- **Neo Alpha/Beta 1**: reliable core — boot, homescreen and one commercial
  game playable end to end, with differential testing against C++, **Vulkan at
  feature parity with OpenGL and frame generation (FSR 3 line) integrated
  through the presentation interposer**.
- **Neo Beta 2**: measured parity on the target titles (Xenoblade Chronicles
  3D and Sonic & All-Stars Racing Transformed), with the same frame-drop limits
  as C++.
- **Neo Beta 3**: multiplatform distribution and data migration from
  Epiphyllum.
- **Neo RC/Stable**: candidate to replace the current codebase.

## N0 — Governance, charter and target architecture

**Objective:** establish the Neo workflow, close provenance and license
decisions, and design the vertical slice that defines what "replace" means.

**Phase status:** closed after `N0.A4`.

- [x] **N0.A1 — Initialize Neo governance**
  - Create `AGENTS.md`, `TODO.md`, `.local_todo.md` and `STATE.md`.
  - Define the Phases → Actions → Microactions hierarchy, commit rules and the
    "slowly and steadily" cadence.
  - Record the developer decision to create Neo in parallel.
  - Present the charter; provenance decided as **clean-room** on 2026-12-16.

- [x] **N0.A2 — Choose the Neo license**
  - Define the license with clean-room already closed (for example, MIT,
    Apache-2.0 or dual), plus third-party research attributions.
  - Record the impact on distribution, packaging and integrations.
  - Chosen license: **`MIT OR Apache-2.0`**, owned by `N0.A2`.
  - AMD FSR SDK audit recorded in `docs/fsr3_license_audit.md`.

- [x] **N0.A3 — Define the target architecture and vertical slice**
  - Choose graphics backends, frontend, audio and crate split.
  - Define the vertical slice: boot → homescreen → one playable game.
  - Define the presentation interposer architecture with frame generation
    (FSR 3 line) and the AMD SDK path: MIT sources compiled on
    Linux/Android, signed binaries on Windows, always through the swapchain
    replacement API.
  - Define the "replace" criterion and the data migration contract.
  - Chosen stack: `winit`, `egui`/`egui-winit`, `glutin`/`glow`, `ash`,
    `cpal`; decoupled frontends for future mobile and libretro.
  - Documents: `docs/architecture.md`, `docs/presentation.md`,
    `docs/testing.md` and `docs/migration.md`.

- [x] **N0.A4 — Migrate repository documentation to English**
  - Adopt international English for all future repository files.
  - Translate governance, state records and technical documentation.
  - Record the migration in `docs/language_policy.md`.
  - Require explicit developer confirmation before resuming `N1.A1`.
  - Validation: Portuguese prose markers absent; `docs/compatibility.md`
    recorded as a future `N7.A1` artifact.

## N1 — Technical foundation and tooling

**Objective:** Rust workspace, build, lint, CI, observability and the
differential test harness against C++.

**Phase status:** closed after `N1.A4`.

- [x] **N1.A1 — Cargo workspace and reproducible build**
  - Root workspace manifest, pinned Rust toolchain and central lints.
  - First `neo-core` crate with shared error, result and frame types.
  - CI and local validation set defined in `docs/build.md`.
- [x] **N1.A2 — Observability: logging, metrics and differential harness**
  - `neo-telemetry` with frame samples, structured logging boundary, real-frame
    metrics, deterministic text/CSV reports and bounded recorder.
  - `neo-difftest` with versioned manifest validation, pure-Rust SHA-256 and
    synthetic frame/audio comparison primitives.
  - Validation documentation linked in `docs/build.md` and `docs/testing.md`.
- [x] **N1.A3 — Minimal CLI and initial test target**
  - `neo-cli` executable with deterministic parser, `doctor`, `version` and
    `help` commands, no third-party dependency.
  - Synthetic frame generation/comparison, separate real/interpolated telemetry
    report and deterministic `key=value` manifest validation.
  - Metadata-only manifest fixtures and 8 binary smoke integration tests;
    CLI and manifest format documented in `docs/build.md` and
    `docs/testing.md`.
- [x] **N1.A4 — Prepare the AMD FSR frame generation SDK for Linux and Android**
  - Evaluate building the SDK 2.4+ MIT sources for Linux and the Android NDK,
    with attribution preserved and license audit.
  - Define the crates and the FFI of the presentation layer that will adopt the
    swapchain replacement API.
  - Reference research: `docs/fsr3_frame_generation.md`,
    `docs/fsr3_build_feasibility.md`,
    `docs/fsr3_integration_contract.md` and
    `docs/fsr3_license_audit.md`.

## N2 — CPU ARM11 MPCore

**Objective:** correct and tested interpreter, the base for everything else.

**Phase status:** in progress; active action `N2.A1`.

- [ ] **N2.A1 — ARM/Thumb decoder and vector tests**
  - ARMv6K (ARM11 MPCore) ARM and Thumb-1 decoding, including the pre-ARMv6T2
    `BL`/`BLX` pair; no Thumb-2 or Jazelle.
  - Decoder-only crate and public test vectors; execution, memory and CP15
    arrive in the following actions.
  - Reference: `docs/cpu_arm11.md` (created by `N2.A1.M5`).
- [ ] **N2.A2 — Interpreter, memory map and MMU/MPU**
- [ ] **N2.A3 — Timing, exceptions and cooperative scheduler**
- [ ] **N2.A4 — CP15 coprocessor and essential peripherals**

## N3 — System, loader and boot

**Objective:** load titles and reach the 3DS homescreen.

- [ ] **N3.A1 — NCCH/CCI/ELF loader, title IDs and regions**
- [ ] **N3.A2 — Minimal HLE services for boot**
- [ ] **N3.A3 — Virtual SDMC and save data**

## N4 — GPU PICA200

**Objective:** reproduce the New 3DS graphics pipeline, proven by differential
frame testing against C++.

- [ ] **N4.A1 — Command list processor and video memory**
- [ ] **N4.A2 — Rasterization and fixed-function (vertex lighting, blending)**
- [ ] **N4.A3 — Shader translation to the target backend**
- [ ] **N4.A4 — Presentation and screen composition**
  - The two 3DS viewports/eyes and the 3D slider in the output layout.
- [ ] **N4.A5 — Presentation interposer with frame generation**
  - Adopt the AMD swapchain replacement API: four queues (game, asynchronous
    compute, presentation, image acquisition), pacing and UI composition on an
    explicit queue.
  - Deterministic fallback when GPU/API is unsupported; an interpolated frame
    is never counted as a real frame in metrics.
  - Details: `docs/fsr3_frame_generation.md` and `AGENTS.md` §7.

## N5 — Audio, input and timing

**Objective:** audio DSP, mixing, input and clocks.

- [ ] **N5.A1 — DSP: ADPCM/AAC and mixing**
- [ ] **N5.A2 — Input, timing and audio synchronization**

## N6 — Frontend and configuration

**Objective:** usable interface, persistent configuration and per-game
adjustments.

- [ ] **N6.A1 — Frontend and persistent configuration**
  - Includes frame generation controls: on/off, support warning and latency
    indication, with the interpolated frame marked in the overlay.
- [ ] **N6.A2 — Per-game settings, hotkeys and debug tools**

## N7 — Commercial compatibility

**Objective:** measured and recorded parity on the target titles.

- [ ] **N7.A1 — Compatibility ledger and first playable title**
- [ ] **N7.A2 — Parity on target titles with FPS targets**

## N8 — Distribution and migration

**Objective:** packaging and the data migration path from Epiphyllum.

- [ ] **N8.A1 — Desktop and Android packaging**
- [ ] **N8.A2 — Epiphyllum data migration contract**

## N9 — Codebase replacement

**Objective:** decide and execute the cutover, with documented coexistence.

- [ ] **N9.A1 — Cutover criterion and C++ discontinuation plan**
- [ ] **N9.A2 — Cutover execution**

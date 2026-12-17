# Vertical slice, differential test and observability

Date: 2026-12-16.

Action: `N0.A3`.

This document defines how Neo proves that a microaction is correct and how the
vertical slice is measured. It replaces the missing quality criterion of the
initial repository.

## 1. Reference vertical slice

The Neo vertical slice is:

```text
load a 3DS title
  -> start ARM11 CPU and memory
  -> run minimal boot services
  -> reach the homescreen
  -> launch a commercial game
  -> present its screens with input and audio
  -> run the same scenario in Legacy
  -> compare frames, commands and audio
```

Measurable checkpoints:

1. **C1 — Identify title**
   - Loader accepts the title;
   - metadata, regions and hashes are available.

2. **C2 — Run ARM11**
   - decoder and interpreter pass known vectors;
   - memory and exceptions have tests.

3. **C3 — Boot to homescreen**
   - minimal HLE services start the system;
   - no video mode yet is acceptable, with a test video.

4. **C4 — Launch game**
   - one commercial title loads and produces audio/video;
   - deterministic input affects the game.

5. **C5 — Validated presentation**
   - screen layout, filters and capture use the same composition;
   - OpenGL and Vulkan follow the same contract.

6. **C6 — Differential proof**
   - same title, same input and configuration;
   - frames and audio compared with Legacy;
   - differences recorded by cause, not only by hash.

7. **C7 — Demonstrable frame generation**
   - Vulkan path with fallback;
   - metric separates real and interpolated frames.

## 2. Test strategy

### 2.1 Unit

- One test per module invariant.
- Known vectors whenever they exist.
- `Result` instead of `panic` on the execution path.
- No test depends on a GPU when logic is CPU-only.

### 2.2 Integration

- Each vertical slice must have a reproducible executable.
- Relevant presentation tests must run without a GPU when possible.
- GPU cases use synthetic capture and fixtures.

### 2.3 Differential testing against Legacy

Differential testing is mandatory when an oracle exists.

Rules:

- Run Neo and Legacy as separate processes.
- Never read Legacy source code to write tests.
- Compare frames by index and audio by sample.
- Missing oracle produces an explicit result, never silent success.

### 2.4 Dependency on Legacy movies

Legacy `.ctm` playback is documented as unreliable. Neo cannot depend on it.

The Neo harness will use one of these forms:

- own input replay;
- manual capture with manifest;
- synthetic fixtures with known hashes.

The choice must be recorded in every comparison manifest.

## 3. Differential manifest

Every differential case needs a versioned external manifest:

```text
title_id, title_name, title_hash
rom_path or rom_hash
legacy_binary, legacy_commit
neo_binary, neo_commit
backend, layout, resolution, filter, audio_config
input_source, input_hash
frame_indices or capture_window
comparison_mode
known_limitations
```

Rules:

- ROMs, dumps, saves and raw artifacts never enter Git.
- The manifest stores hashes and paths, not content.
- Every comparison must state tolerance and method.

Foundations are implemented in
[`crates/neo-difftest/src/manifest.rs`](../crates/neo-difftest/src/manifest.rs):
version `1`, required-field validation, hash and path validation, frame
selection exclusivity, `ComparisonMode` and capture windows. SHA-256 hashing is
in [`crates/neo-difftest/src/hash.rs`](../crates/neo-difftest/src/hash.rs),
built from FIPS 180-4 with known NIST vectors and no third-party crate.

The CLI reads the manifest as deterministic `key=value` text (one entry per
line, blank lines and `#` comments ignored, duplicate keys rejected except
repeatable `known_limitations`) through
[`crates/neo-cli/src/manifest_format.rs`](../crates/neo-cli/src/manifest_format.rs).
Metadata-only valid and invalid fixtures live in
[`crates/neo-cli/tests/fixtures`](../crates/neo-cli/tests/fixtures); invalid
manifests must exit non-zero with an explicit error.

## 4. Performance metrics

The report must calculate, using **real frames**:

- average FPS per recorded time;
- `p50`, `p95`, `p99`;
- `1% low`;
- `0.1% low`;
- maximum frame time;
- stdev;
- presentation time and latency when frame generation exists.

Rules:

- Emulation work time excludes frame limiter and vsync.
- An interpolated frame never counts as a real frame.
- Stall, shader compilation and cache events are recorded.
- Environment, build, scenario and limitations belong to the result.

Foundations are implemented in
[`crates/neo-telemetry/src/metrics.rs`](../crates/neo-telemetry/src/metrics.rs)
(real-frame metrics and deterministic text/CSV reports),
[`crates/neo-telemetry/src/recorder.rs`](../crates/neo-telemetry/src/recorder.rs)
(bounded preallocated recorder) and
[`crates/neo-telemetry/src/frame.rs`](../crates/neo-telemetry/src/frame.rs)
(frame samples with real/interpolated identity, capture and fallback records).
Synthetic frame and audio comparison primitives are in
[`crates/neo-difftest/src/compare.rs`](../crates/neo-difftest/src/compare.rs).

## 5. Initial measurement scenarios

Test architecture must support:

- low-cost control to detect CPU bottleneck;
- motion scenarios, because a static scene hides stalls;
- scenarios with and without filters;
- OpenGL and Vulkan scenarios;
- frame generation off as reference;
- supported and unsupported scenarios to prove fallback.

The roadmap target titles are Xenoblade Chronicles 3D and Sonic & All-Stars
Racing Transformed. Detailed scenarios are fixed when the core runs them.

## 6. Quality gates

A microaction is done only when:

1. the result exists and is verifiable;
2. relevant tests and checks pass;
3. metrics or logs were not invented;
4. `STATE.md` records the result;
5. the commit contains only the microaction change;
6. no forbidden artifact was committed.

## 7. Forbidden artifacts

Never commit:

- ROMs;
- saves;
- memory dumps;
- user configuration files;
- shader cache;
- raw captures;
- test binaries;
- third-party data without inventory and license.

## 8. Future tools

- `doctor`: environment, toolchain and capabilities.
- `difftest`: manifest, execution and comparison. Manifest validation, hashing
  and synthetic comparison foundations live in
  [`crates/neo-difftest`](../crates/neo-difftest).
- `perf-report`: telemetry reading and metric calculation. Frame model, metrics
  and bounded recorder live in
  [`crates/neo-telemetry`](../crates/neo-telemetry).
- `validate-rom`: metadata and hashes, without distributing data.

The initial command-line targets are implemented in
[`crates/neo-cli`](../crates/neo-cli): `doctor`, `synthetic-frame`,
`compare-frame`, `telemetry-report` and `manifest validate`. The CLI uses an
own deterministic parser and the `key=value` manifest format, with no
third-party parser or serialization crate. CLI smoke tests invoke the built
binary in [`crates/neo-cli/tests/cli_smoke.rs`](../crates/neo-cli/tests/cli_smoke.rs).

## 9. `N1` definition of done

At the end of `N1`, the harness must be ready to:

- generate a synthetic frame;
- record real/interpolated telemetry;
- run a CLI smoke test;
- compare a synthetic fixture;
- reject an invalid manifest without failing silently.

## 10. Sources

- [`architecture.md`](architecture.md)
- [`presentation.md`](presentation.md)
- [`../STATE.md`](../STATE.md)
- [`licenses.md`](licenses.md)

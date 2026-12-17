# Build and local validation

Date: 2026-12-16. Updated: 2026-12-17 (`N1.A3`).

Action: `N1.A1`; workspace state updated by `N1.A3`.

This document defines the local commands used to validate the Neo Rust
workspace on the reference machine.

## Requirements

- Rust toolchain `1.100.1`, pinned by [`rust-toolchain.toml`](../rust-toolchain.toml).
- `rustfmt` and `clippy` components, also selected by the toolchain file.
- No remote network access is required for the current workspace.

## Reference-machine build rule

The reference machine has 7.4 GiB of RAM. Local commands use fractional builds
and low process priority:

```bash
CARGO_BUILD_JOBS=2 nice cargo test --workspace
```

CI also runs with two build jobs. The `.cargo/config.toml` file keeps the local
job count at two by default.

## Complete validation set

Run the commands from the repository root:

```bash
cargo fmt --all --check
CARGO_BUILD_JOBS=2 nice cargo clippy --workspace --all-targets --all-features -- -D warnings
CARGO_BUILD_JOBS=2 nice cargo test --workspace
CARGO_BUILD_JOBS=2 nice cargo build --workspace --locked --offline
```

Each command has a specific role:

- `cargo fmt --all --check`: verifies formatting.
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`: denies
  Rust and Clippy warnings across the workspace central lints.
- `cargo test --workspace`: runs unit, integration and doc tests.
- `cargo build --workspace --locked --offline`: verifies the committed
  `Cargo.lock` without network access.

## Lock file policy

`Cargo.lock` is committed because the project plans binary artifacts and CI
reproducibility. New dependencies must be added deliberately, with license and
provenance recorded in [`licenses.md`](licenses.md). The current workspace has
no third-party dependency; internal crates are the only entries in
`Cargo.lock`.

## Artifacts and forbidden data

`target/`, dumps, captures and local artifacts must not be committed. The
current `.gitignore` excludes `target/`, `dumps/` and `captures/`.

ROMs, saves, memory dumps, user configuration, raw captures and shader caches
are forbidden in the repository.

## Current workspace state

- `neo-core`: dependency-free foundation crate with shared core errors, result
  types and frame identity types.
- `neo-telemetry`: observability crate with frame samples, structured logging
  boundary, real-frame performance metrics, deterministic text/CSV reports and
  a bounded frame recorder. See
  [`../crates/neo-telemetry`](../crates/neo-telemetry).
- `neo-difftest`: differential harness foundations with a versioned manifest
  model, pure-Rust SHA-256 hashing and deterministic synthetic frame/audio
  comparison primitives. See
  [`../crates/neo-difftest`](../crates/neo-difftest).
- `neo-cli`: executable crate with a deterministic command parser, synthetic
  test-target commands, telemetry reports, text manifest validation and smoke
  integration tests; see [`../crates/neo-cli`](../crates/neo-cli).

## Minimal CLI and test targets

`neo-cli` has no third-party parser or serialization dependency. Its
`manifest validate` command reads the deterministic `key=value` format used by
[`neo-difftest`](../crates/neo-difftest): one `key=value` per line, blank lines
and `#` comments ignored, duplicate keys rejected except repeatable
`known_limitations`. The manifest stores metadata, paths and hashes only —
never ROM content.

Commands:

```bash
cargo run -p neo-cli -- doctor
cargo run -p neo-cli -- synthetic-frame <seed> [width height]
cargo run -p neo-cli -- compare-frame <left_seed> <right_seed> [width height]
cargo run -p neo-cli -- telemetry-report [--format text|csv]
cargo run -p neo-cli -- manifest validate <path>
```

Test-target usage:

- `doctor` reports package, version, OS and architecture.
- `synthetic-frame` generates a deterministic RGBA8 `neo-difftest` frame and
  prints its dimensions and SHA-256 digest.
- `compare-frame` compares two synthetic frames and reports exactness, compared
  and differing pixels and maximum channel delta.
- `telemetry-report` records five real frames and one interpolated frame in
  `neo-telemetry`, separating both kinds in the metrics report.
- `manifest validate` exits with status `2` and an `error:` line on invalid
  input. Valid and invalid metadata-only fixtures live under
  [`../crates/neo-cli/tests/fixtures`](../crates/neo-cli/tests/fixtures).

## Automation

GitHub Actions runs the same validation set on pushes to `master` and on pull
requests:

- [`../../.github/workflows/ci.yml`](../../.github/workflows/ci.yml)
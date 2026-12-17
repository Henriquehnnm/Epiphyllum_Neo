# Epiphyllum Neo

**Epiphyllum Neo** is the modern Rust rewrite of the Epiphyllum emulator
(Nintendo 3DS emulator), maintained in parallel — the Epiphyllum C++ emulator
continues as a distribution product and is not abandoned.

Alongside modernity, Neo's goal is **extreme performance**: host overhead as
close to zero as possible, so the user's hardware is spent on running the
game. The closer to the metal the emulator goes, the better
(`AGENTS.md` §1 and §6; [`docs/architecture.md`](docs/architecture.md) §1).

Neo runs at its own pace, "slowly and steadily", with a long-term goal: one day
work well enough to replace the current codebase, with documented data
migration.

## Status

Governance and target architecture are closed. Provenance is closed to
clean-room and the license is closed to `MIT OR Apache-2.0`. The Rust workspace
foundation is in progress in `N1`.

## Build and validation

- [`docs/build.md`](docs/build.md) — local commands, toolchain and CI rules.

```bash
cargo fmt --all --check
CARGO_BUILD_JOBS=2 nice cargo clippy --workspace --all-targets --all-features -- -D warnings
CARGO_BUILD_JOBS=2 nice cargo test --workspace
CARGO_BUILD_JOBS=2 nice cargo build --workspace --locked --offline
```

## Governance documents

- [`AGENTS.md`](AGENTS.md) — permanent rules, workflow and restrictions.
- [`TODO.md`](TODO.md) — roadmap in phases and actions (`N0`–`N9`).
- [`STATE.md`](STATE.md) — real state, decisions and stop point.
- [`.local_todo.md`](.local_todo.md) — microactions of the active action.

## License

Licensed under either of

- Apache License, Version 2.0 ([`LICENSE-APACHE`](LICENSE-APACHE) or
  <http://www.apache.org/licenses/LICENSE-2.0>);
- MIT license ([`LICENSE-MIT`](LICENSE-MIT) or
  <http://opensource.org/licenses/MIT>);

at your option.

SPDX: `MIT OR Apache-2.0`.

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you shall be licensed as above, without any
additional terms or conditions.

The detailed provenance, contribution, AMD FSR and redistribution policy is in
[`docs/licenses.md`](docs/licenses.md).

## Architecture documents

- [`docs/architecture.md`](docs/architecture.md) — layers, target crates and stack.
- [`docs/presentation.md`](docs/presentation.md) — presentation, queues, interposer and frame generation.
- [`docs/testing.md`](docs/testing.md) — vertical slice, differential test and metrics.
- [`docs/migration.md`](docs/migration.md) — data migration, coexistence and cutover.
- [`docs/architecture_research.md`](docs/architecture_research.md) — stack research.
- [`docs/fsr3_frame_generation.md`](docs/fsr3_frame_generation.md) — frame generation research.
- [`docs/fsr3_license_audit.md`](docs/fsr3_license_audit.md) — legal audit of the AMD FSR SDK.
- [`docs/language_policy.md`](docs/language_policy.md) — repository language policy.

## Relationship with Epiphyllum C++

- C++ repository: `~/Projetos/C++/Epiphyllum` — the **Legacy repository**,
  absolute philosophical and technical base of Neo. When in doubt, the flow is:
  Legacy → Web → developer (details in `AGENTS.md` §4; reading is knowledge,
  never source-code transcription).
- The C++ binary is Neo's **differential test oracle**: same ROMs, same input,
  comparing frames and audio output.
- Neo does not block any C++ delivery, and no C++ delivery depends on Neo.

## Repository language

Repository files are written in international English. Chat output is always in
Brazilian Portuguese.

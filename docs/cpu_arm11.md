# ARM11 CPU decoder (`N2.A1`)

Date: 2026-12-20.

Action: `N2.A1` — ARM/Thumb decoder and vector tests.

This document defines the scope, architecture, public sources, test-vector
strategy, non-goals and differential-oracle plan of the `neo-cpu-arm11` crate.
Execution semantics, register state, memory, exceptions, CP15 and scheduling are
deliberately outside this action.

## 1. Scope and architecture level

The target CPU is the ARM11 `MPCore` processor in the Nintendo 3DS, an
`ARMv6K` implementation with the `Jazelle` bytecode extension.

The decoder accepts:

- the 32-bit ARM instruction set of `ARMv6K`, including the `ARMv6` media/DSP
  extensions, `UMAAL`, `LDREX`/`STREX` and their byte/halfword/dual forms,
  `CLREX`, `SWP`, `CPS`, `SETEND`, `SRS`/`RFE`, `PLD`, `CLZ`, `BKPT`, the hint
  instructions (`NOP`, `YIELD`, `WFE`, `WFI`, `SEV`, `DBG`), `BLX` (immediate
  and register), `BX`, `BXJ`, `SVC` and the coprocessor classes;
- the 16-bit Thumb-1 instruction set of `ARMv6K`, including low-register data
  processing, high-register operations, `BX`/`BLX`, sign/zero extension and
  byte reversal, register and immediate load/store forms, PC-relative and
  SP-relative transfers, stack and multiple transfers, branches and `SVC`,
  `SETEND`, `CPS` and `BKPT`;
- the pre-`ARMv6T2` 32-bit `BL`/`BLX` pair (`D12.2.2`), decoded as one 32-bit
  instruction with the first halfword in the high 16 bits of the raw word.

Coprocessor encodings, including the VFPv2 coprocessors `cp10`/`cp11`, are
classified structurally for later execution. Floating-point semantics are not
part of this action.

The decoder deterministically rejects:

- general Thumb-2 (`ARMv6T2`/`ARMv7`) encodings, including `IT`, `CBZ`/`CBNZ`,
  `MOVW`/`MOVT`, `MLS`, `RBIT`, `SDIV`/`UDIV`, `SBFX`/`BFI`/`BFC`/`UBFX`,
  `DMB`/`DSB`/`ISB`, `PLDW`/`PLI`, `ERET`, `HVC` and `SMC`;
- `Jazelle` bytecode execution (the `BXJ` instruction encoding itself is
  classified, its bytecode semantics are out of scope);
- unprivileged extra load/store encodings (`LDRHT`, `STRHT`, `LDRSBT`,
  `LDRSHT`) and all architecturally `UNDEFINED` or reserved encoding patterns;
- structurally `UNPREDICTABLE` encodings that the architecture documents for
  `ARMv6K`, such as empty register lists, `r15` as a target where forbidden,
  `BLX` (register) with `r15`, and fixed low-bit violations;
- unconditional coprocessor encodings for `cp10`/`cp11`, which are
  `UNDEFINED` in the unconditional space.

Fine-grained `UNPREDICTABLE` register aliasing rules of secondary families that
do not change the instruction class are deferred to the execution actions and
are listed in `STATE.md` so they are enforced where those registers exist.

## 2. Public sources and clean-room provenance

`N2.A1` is clean-room. No emulator source code (C++, Citra or Azahar) was read
or transcribed.

The encoding reference is public ARM architecture documentation:

- *ARM Architecture Reference Manual, ARMv7-A and ARMv7-R edition*
  (`ARM DDI 0406C.c`): chapters A5, A6 and A8 (encoding diagrams, tables A6-1
  through A6-8, instruction pseudocode and the `D12.2.2` 32-bit Thumb
  `BL`/`BLX` pair). Each encoding row is marked with its architecture variants;
  only rows applicable to `ARMv6K` were accepted and later variants were
  rejected.
- Public ARM11 `MPCore` documentation for the `ARMv6K` feature set and the
  `Jazelle` extension.

The Legacy Epiphyllum C++ binary remains a black-box differential oracle only;
it is not a source of decoder code or encodings.

## 3. Crate layout and architecture

The workspace crate [`crates/neo-cpu-arm11`](../crates/neo-cpu-arm11) has no
third-party dependency, declares `#![forbid(unsafe_code)]` and uses no heap
allocation on the decode path:

| File | Responsibility |
|---|---|
| `src/ir.rs` | Shared, execution-independent model: `Register`, `Condition`, `Shift`, `ShiftType`, `ShiftedRegister`, `Operand2`, `Offset`, `Addressing`, `InstructionSet`, `InstructionSize`, `DecodeError`. |
| `src/arm.rs` | `decode(u32) -> DecodeResult<ArmInstruction>` for the 32-bit ARM set and the `ArmKind` payloads. |
| `src/thumb.rs` | `decode(u16)` and `decode_pair(u16, u16)` for Thumb-1 and the `BL`/`BLX` pair, with `ThumbKind` payloads. |
| `tests/vectors.rs` | Table-driven public known-encoding vectors and undefined-encoding batteries. |

Decoder properties:

- **Pure and allocation-free:** both decoders are pure mappings from the raw
  encoding to a fixed-size decoded value. There is no interior mutability, no
  I/O and no dependency on execution state.
- **Raw preservation:** every accepted or rejected encoding keeps the original
  raw bits. For a Thumb pair, `raw == (first << 16) | second` in both accepted
  instructions and `DecodeError::Undefined`.
- **Instruction size:** Thumb returns `InstructionSize::Halfword` for 16-bit
  instructions and `InstructionSize::Word` for the `BL`/`BLX` pair, so a later
  interpreter advances `PC` by the returned size. ARM instructions are 32-bit.
- **Purity of failure:** undefined, reserved, unsupported and structurally
  `UNPREDICTABLE` encodings always return `DecodeError::Undefined`; the first
  halfword of a pair passed to `thumb::decode` alone returns
  `DecodeError::Truncated` with `needed == InstructionSize::Halfword`.
- **Fixed table-free hot path:** classification uses bit masks and small
  `match` expressions, with branch-predictable dispatch and no dynamic
  dispatch or per-instruction allocation.

## 4. Instruction model boundary

The decoded types describe only what a later interpreter needs:

- condition field (`Condition::Nv` identifies the ARM unconditional space and
  is interpreted before a normal predicate);
- register indices, immediates, shifted operands, addressing modes and
  register lists normalized to bit masks;
- operation class (data processing, multiply, media/DSP, load/store, block
  transfer, branch, coprocessor, status, hints, barriers, system operations);
- link/exchange flags and signed byte/word offsets for branches;
- coprocessor number and operation class, including VFPv2 `cp10`/`cp11`.

The model carries no register values, flags, memory or pipeline state. It does
not execute instructions, access memory, raise exceptions, access CP15 or model
timing.

## 5. Test-vector strategy

Validation is layered:

1. **Module unit tests** in `arm.rs`, `thumb.rs` and `ir.rs` cover each decoder
   branch, boundary encoding, field extraction, rejection rule and the shared
   type invariants.
2. **Public vector tables** in `tests/vectors.rs` use only the public API and
   known encodings taken from the encoding diagrams of the public ARM manual:
   - ARM data processing (immediate, rotated immediate, register-shifted),
     multiply, branch/`BL`/`BLX`, word/byte and literal transfers, block
     transfer, status transfer, coprocessor/VFPv2 classification and
     conditional execution;
   - Thumb immediate shifts, low-register add/subtract/move/compare, ALU
     operations, high-register operations, `BX`/`BLX`, register-offset and
     immediate transfers, literal and SP-relative transfers, extension and
     reversal, address generation and SP adjustment, `PUSH`/`POP`,
     `STMIA`/`LDMIA`, branches, `SVC`, `SETEND`, `CPS`, `BKPT` and the
     `BL`/`BLX` pair in both directions;
   - explicit undefined/unsupported vectors: Thumb-2 encodings, reserved
     Thumb patterns, `UDF`, empty register lists, structurally `UNPREDICTABLE`
     high-register forms, `BLX` with `pc`, invalid pair halfwords and
     `ARMv6T2`/`ARMv7` ARM families.
3. **Determinism checks:** the same raw bits produce the same decoded value or
   the same error on repeated calls.

All repository test data is encoded in source; no ROM, binary fixture, dump or
user data is needed or committed.

## 6. Validation set

Every microaction of `N2.A1` is validated from the workspace root with the
pinned toolchain and the reference-machine build limits (`CARGO_BUILD_JOBS=2`,
`nice`, offline):

```text
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features --offline -- -D warnings
cargo test --workspace --offline
cargo build --workspace --locked --offline
git diff --check
```

## 7. Non-goals

- Instruction semantics, register file, pipeline, memory map, exceptions,
  CP15/SCTLR, MMU/MPU and scheduling (`N2.A2`–`N2.A4`).
- Floating-point arithmetic or VFPv2 register semantics.
- Thumb-2 (`ARMv6T2`/`ARMv7`), NEON/Advanced SIMD, ARMv7-only instructions and
  Jazelle bytecode.
- Coprocessor instruction decoding beyond unambiguous classification: the
  execution action owns `UNPREDICTABLE` register-aliasing corners recorded in
  `STATE.md`.
- Any dependence on Legacy C++ source code or on third-party emulator code.

## 8. Differential-oracle plan

Decoder verification in `N2.A1` rests on public ARM encoding vectors and unit
tests because a decoder has no architectural side effects to compare by
running a binary.

Once `N2.A2` provides an interpreter, differential testing uses the Legacy
Epiphyllum C++ binary strictly as a black-box oracle:

- run both binaries on the same public or independently supplied test program
  and input, comparing architectural state at instruction boundaries and the
  resulting frames/audio on the same titles;
- record mismatches by instruction encoding and cause, adding a regression
  vector to `tests/vectors.rs` or to the execution test suite;
- preserve the compatibility ledger per title in `docs/compatibility.md`;
- never read Legacy C++ source code or copy its tables; the ARM manual remains
  the specification for expected behavior.

Until the interpreter exists, this oracle step is explicitly pending and is
not claimed as completed.

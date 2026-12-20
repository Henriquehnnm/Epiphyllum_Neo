// SPDX-License-Identifier: MIT OR Apache-2.0

//! ARM-state (`A32`) decoder for the `ARMv6K` instruction subset.
//!
//! The decoder classifies one 32-bit ARM instruction and returns its fields.
//! It executes nothing: registers, memory, coprocessor state, exceptions and
//! scheduling belong to the interpreter actions (`N2.A2`–`N2.A4`).
//!
//! # Accepted architecture level
//!
//! The Nintendo 3DS CPU is an ARM11 `MPCore` implementing `ARMv6K` with the
//! DSP/media extensions and Jazelle. This module accepts every ARM encoding
//! that is defined for `ARMv6K`, including:
//!
//! - data processing with immediate, register and shifted-register operands,
//!   including the `MOV`/`MVN` and shift aliases;
//! - multiply, long multiply, `UMAAL`, the halfword/mixed 16x32 multiply
//!   family and the saturating `QADD` family;
//! - the media instructions (parallel add/subtract, packing, saturation,
//!   reversal, byte/halfword extension and the dual signed multiplies);
//! - word/byte, halfword, signed byte/halfword, dual and exclusive load/store,
//!   block transfer and the aliases `POP`/`PUSH`;
//! - `ARMv6K` synchronization primitives (`LDREX`/`STREX` family, `CLREX`);
//! - branches, `BL`, the pre-`ARMv6T2` `BLX` immediate, `BX`, `BXJ` and
//!   `BLX` (register);
//! - status-register access (`MRS`, `MSR`), hints, `SETEND`, `CPS`, `PLD`,
//!   `SRS`, `RFE`, `BKPT`, `SVC` and `SWP`;
//! - the generic coprocessor classes (`CDP`, `MCR`, `MRC`, `LDC`, `STC`,
//!   `MCRR`, `MRRC`), which cover the `VFPv2` coprocessors `cp10`/`cp11` and
//!   the system control coprocessor `cp15`.
//!
//! `ARMv6T2`/`ARMv7`-only encodings are rejected deterministically, as are
//! encodings that the architecture documents as `UNDEFINED` and the
//! structurally malformed forms that would be `UNPREDICTABLE` on
//! `ARMv6K`.
//!
//! # Determinism
//!
//! [`decode`] is a pure function of its input: no allocation, no panic, no
//! interior mutability and no third-party dependency. The returned
//! [`ArmInstruction`] always carries the raw encoding so that a rejected or
//! rejected-looking encoding can be inspected.

// The `Arm` prefix is deliberate: the crate decodes two instruction sets and
// the prefix keeps the ARM and Thumb types apart.
#![allow(clippy::module_name_repetitions)]

use crate::ir::{
    Addressing, Condition, DecodeError, DecodeResult, InstructionSet, Offset, Operand2, Register,
    Shift, ShiftType, ShiftedRegister,
};

/// Decoded ARM instruction.
///
/// The structure is `Copy` and allocation-free; [`ArmInstruction::raw`] keeps
/// the exact 32-bit encoding that produced [`ArmInstruction::kind`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArmInstruction {
    /// Raw 32-bit encoding as fetched from memory.
    pub raw: u32,
    /// Decoded instruction.
    pub kind: ArmKind,
}

impl ArmInstruction {
    /// Wraps a raw encoding in its decoded form.
    #[must_use]
    pub const fn new(raw: u32, kind: ArmKind) -> Self {
        Self { raw, kind }
    }

    /// Returns the condition code of the instruction.
    #[must_use]
    pub fn condition(&self) -> Condition {
        condition_of(self.raw)
    }

    /// Returns the raw encoding.
    #[must_use]
    pub const fn raw(&self) -> u32 {
        self.raw
    }
}

/// Decoded ARM instruction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArmKind {
    /// Data-processing instruction (`AND` … `MVN`, tests and compares).
    DataProcessing(ArmDataProcessing),
    /// Multiply and multiply-accumulate (`MUL`, `MLA`, `UMAAL`).
    Multiply(ArmMultiply),
    /// Long multiply and multiply-accumulate.
    MultiplyLong(ArmMultiplyLong),
    /// Halfword and mixed 16x32 multiply family.
    HalfwordMultiply(ArmHalfwordMultiply),
    /// Saturating addition and subtraction (`QADD` family).
    Saturating(ArmSaturating),
    /// Parallel addition and subtraction (signed and unsigned).
    Parallel(ArmParallel),
    /// Packing, unpacking, saturation and reversal media instructions.
    Media(ArmMedia),
    /// Dual and most-significant-word signed multiplies.
    SignedMultiply(ArmSignedMultiply),
    /// Word or unsigned byte transfer.
    LoadStore(ArmLoadStore),
    /// Halfword, signed byte/halfword or dual transfer.
    ExtraLoadStore(ArmExtraLoadStore),
    /// Swap and exclusive access synchronization primitive.
    Sync(ArmSync),
    /// Load or store multiple registers.
    BlockTransfer(ArmBlockTransfer),
    /// Branch, branch with link and branch with link and exchange.
    Branch(ArmBranch),
    /// Coprocessor instruction.
    Coprocessor(ArmCoprocessor),
    /// Status-register access.
    Status(ArmStatus),
    /// Pipeline hint.
    Hint(ArmHint),
    /// Barrier instruction (`CLREX`).
    Barrier(ArmBarrier),
    /// Miscellaneous instructions.
    Misc(ArmMisc),
}

/// ALU operation of a data-processing instruction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AluOp {
    /// Bitwise `AND`.
    And,
    /// Bitwise exclusive `OR`.
    Eor,
    /// Subtract.
    Sub,
    /// Reverse subtract.
    Rsb,
    /// Add.
    Add,
    /// Add with carry.
    Adc,
    /// Subtract with carry.
    Sbc,
    /// Reverse subtract with carry.
    Rsc,
    /// Test (flags only, destination fixed to `r0`).
    Tst,
    /// Test equivalence (flags only, destination fixed to `r0`).
    Teq,
    /// Compare (flags only, destination fixed to `r0`).
    Cmp,
    /// Compare negative (flags only, destination fixed to `r0`).
    Cmn,
    /// Bitwise `OR`.
    Orr,
    /// Move (first operand fixed to `r0`).
    Mov,
    /// Bitwise bit clear.
    Bic,
    /// Bitwise `NOT` (first operand fixed to `r0`).
    Mvn,
}

impl AluOp {
    /// Decodes the four-bit `op` field.
    #[must_use]
    pub const fn from_bits(bits: u8) -> Self {
        match bits & 0x0F {
            0x0 => Self::And,
            0x1 => Self::Eor,
            0x2 => Self::Sub,
            0x3 => Self::Rsb,
            0x4 => Self::Add,
            0x5 => Self::Adc,
            0x6 => Self::Sbc,
            0x7 => Self::Rsc,
            0x8 => Self::Tst,
            0x9 => Self::Teq,
            0xA => Self::Cmp,
            0xB => Self::Cmn,
            0xC => Self::Orr,
            0xD => Self::Mov,
            0xE => Self::Bic,
            _ => Self::Mvn,
        }
    }

    /// Returns `true` when the instruction only updates the flags.
    #[must_use]
    pub const fn is_test(self) -> bool {
        matches!(self, Self::Tst | Self::Teq | Self::Cmp | Self::Cmn)
    }

    /// Returns `true` when the instruction ignores its first operand.
    #[must_use]
    pub const fn is_move(self) -> bool {
        matches!(self, Self::Mov | Self::Mvn)
    }
}

/// Data-processing instruction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArmDataProcessing {
    /// Condition code.
    pub condition: Condition,
    /// ALU operation.
    pub operation: AluOp,
    /// `S` bit: update the flags.
    pub set_flags: bool,
    /// Destination register (`Rd`); fixed to `r0` for tests and compares.
    pub destination: Register,
    /// First operand (`Rn`); fixed to `r0` for `MOV`/`MVN`.
    pub first: Register,
    /// Second operand.
    pub second: Operand2,
}

/// Multiply and multiply-accumulate operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MultiplyOp {
    /// `MUL`.
    Mul,
    /// `MLA`.
    Mla,
    /// `UMAAL` (unsigned multiply-accumulate-accumulate long).
    Umaal,
}

/// Multiply and multiply-accumulate instruction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArmMultiply {
    /// Condition code.
    pub condition: Condition,
    /// Operation.
    pub operation: MultiplyOp,
    /// `S` bit: update the flags.
    pub set_flags: bool,
    /// Destination register.
    pub destination: Register,
    /// Accumulator register (`r0` for `MUL` and `UMAAL`).
    pub accumulator: Register,
    /// Multiplicand register.
    pub multiplicand: Register,
    /// Multiplier register.
    pub multiplier: Register,
}

/// Long multiply and multiply-accumulate instruction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArmMultiplyLong {
    /// Condition code.
    pub condition: Condition,
    /// `true` for the signed (`SMULL`/`SMLAL`) forms.
    pub signed: bool,
    /// `true` when the result is accumulated (`UMLAL`/`SMLAL`).
    pub accumulate: bool,
    /// `S` bit: update the flags.
    pub set_flags: bool,
    /// High result register.
    pub high: Register,
    /// Low result register.
    pub low: Register,
    /// Multiplicand register.
    pub multiplicand: Register,
    /// Multiplier register.
    pub multiplier: Register,
}

/// Halfword and mixed 16x32 multiply operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HalfwordMultiplyOp {
    /// `SMLA<x><y>`.
    Smla {
        /// Multiply the high halfword of `Rn`.
        n_high: bool,
        /// Multiply the high halfword of `Rm`.
        m_high: bool,
    },
    /// `SMLAW<x>`.
    Smlaw {
        /// Multiply the high halfword of `Rm`.
        m_high: bool,
    },
    /// `SMULW<x>`.
    Smulw {
        /// Multiply the high halfword of `Rm`.
        m_high: bool,
    },
    /// `SMLAL<x><y>`.
    Smlal {
        /// Multiply the high halfword of `Rn`.
        n_high: bool,
        /// Multiply the high halfword of `Rm`.
        m_high: bool,
    },
    /// `SMUL<x><y>`.
    Smul {
        /// Multiply the high halfword of `Rn`.
        n_high: bool,
        /// Multiply the high halfword of `Rm`.
        m_high: bool,
    },
}

/// Halfword and mixed 16x32 multiply instruction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArmHalfwordMultiply {
    /// Condition code.
    pub condition: Condition,
    /// Operation.
    pub operation: HalfwordMultiplyOp,
    /// Destination register.
    pub destination: Register,
    /// Accumulator register; the encoding carries `r0` for the `SMUL` forms.
    pub accumulator: Register,
    /// Multiplicand register.
    pub multiplicand: Register,
    /// Multiplier register.
    pub multiplier: Register,
}

/// Saturating addition and subtraction operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SaturatingOp {
    /// `QADD`.
    Add,
    /// `QSUB`.
    Sub,
    /// `QDADD`.
    DoubleAdd,
    /// `QDSUB`.
    DoubleSub,
}

/// Saturating addition and subtraction instruction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArmSaturating {
    /// Condition code.
    pub condition: Condition,
    /// Operation.
    pub operation: SaturatingOp,
    /// Destination register.
    pub destination: Register,
    /// First operand register.
    pub first: Register,
    /// Second operand register.
    pub second: Register,
}

/// Parallel addition and subtraction operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ParallelOp {
    /// `SADD16`.
    SAdd16,
    /// `SASX`.
    SAsx,
    /// `SSAX`.
    SSax,
    /// `SSUB16`.
    SSub16,
    /// `SADD8`.
    SAdd8,
    /// `SSUB8`.
    SSub8,
    /// `QADD16`.
    QAdd16,
    /// `QASX`.
    QAsx,
    /// `QSAX`.
    QSax,
    /// `QSUB16`.
    QSub16,
    /// `QADD8`.
    QAdd8,
    /// `QSUB8`.
    QSub8,
    /// `SHADD16`.
    ShAdd16,
    /// `SHASX`.
    ShAsx,
    /// `SHSAX`.
    ShSax,
    /// `SHSUB16`.
    ShSub16,
    /// `SHADD8`.
    ShAdd8,
    /// `SHSUB8`.
    ShSub8,
    /// `UADD16`.
    UAdd16,
    /// `UASX`.
    UAsx,
    /// `USAX`.
    USax,
    /// `USUB16`.
    USub16,
    /// `UADD8`.
    UAdd8,
    /// `USUB8`.
    USub8,
    /// `UQADD16`.
    UqAdd16,
    /// `UQASX`.
    UqAsx,
    /// `UQSAX`.
    UqSax,
    /// `UQSUB16`.
    UqSub16,
    /// `UQADD8`.
    UqAdd8,
    /// `UQSUB8`.
    UqSub8,
    /// `UHADD16`.
    UhAdd16,
    /// `UHASX`.
    UhAsx,
    /// `UHSAX`.
    UhSax,
    /// `UHSUB16`.
    UhSub16,
    /// `UHADD8`.
    UhAdd8,
    /// `UHSUB8`.
    UhSub8,
}

/// Parallel addition and subtraction instruction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArmParallel {
    /// Condition code.
    pub condition: Condition,
    /// Operation.
    pub operation: ParallelOp,
    /// Destination register.
    pub destination: Register,
    /// First operand register.
    pub first: Register,
    /// Second operand register.
    pub second: Register,
}

/// Packing, unpacking, saturation and reversal operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MediaOp {
    /// `PKH`: pack halfword.
    Pkh,
    /// `SSAT`: signed saturating move with shift.
    Ssat,
    /// `SSAT16`: signed saturating move, two 16-bit lanes.
    Ssat16,
    /// `USAT`: unsigned saturating move with shift.
    Usat,
    /// `USAT16`: unsigned saturating move, two 16-bit lanes.
    Usat16,
    /// `REV`: byte-reverse word.
    Rev,
    /// `REV16`: byte-reverse packed halfword.
    Rev16,
    /// `REVSH`: byte-reverse signed halfword.
    Revsh,
    /// `SEL`: select bytes.
    Sel,
    /// `SXTB`/`SXTB16`/`SXTH` and `UXTB`/`UXTB16`/`UXTH` with `Rn == r15`.
    Extend {
        /// Sign-extend (`true`) or zero-extend (`false`).
        signed: bool,
        /// Extend a halfword instead of a byte.
        halfword: bool,
        /// Extend both halfwords.
        dual: bool,
    },
    /// `SXTAB`/`SXTAB16`/`SXTAH` and `UXTAB`/`UXTAB16`/`UXTAH`.
    ExtendAdd {
        /// Sign-extend (`true`) or zero-extend (`false`).
        signed: bool,
        /// Extend a halfword instead of a byte.
        halfword: bool,
        /// Extend both halfwords.
        dual: bool,
    },
}

/// Packing, unpacking, saturation and reversal instruction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArmMedia {
    /// Condition code.
    pub condition: Condition,
    /// Operation.
    pub operation: MediaOp,
    /// Destination register.
    pub destination: Register,
    /// Base register (`Rn`); equals `r15` for the plain extend forms.
    pub base: Register,
    /// Operand register (`Rm`).
    pub operand: Register,
    /// Rotate amount (0, 8, 16 or 24) of the extend forms.
    pub rotate: u8,
    /// Immediate amount of `PKH` and of the saturating forms.
    pub immediate: u8,
    /// Shift of the saturating forms.
    pub shift: Option<Shift>,
    /// Saturation bound of the saturating forms (1..=32 or 1..=16).
    pub bound: u8,
    /// `TB` flag of `PKH`.
    pub top_bottom: bool,
}

/// Dual and most-significant-word signed multiply operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SignedMultiplyOp {
    /// `SMLAD`.
    Smlad,
    /// `SMLADX`.
    Smladx,
    /// `SMUAD`.
    Smuad,
    /// `SMUADX`.
    Smuadx,
    /// `SMLSD`.
    Smlsd,
    /// `SMLSDX`.
    Smlsdx,
    /// `SMUSD`.
    Smusd,
    /// `SMUSDX`.
    Smusdx,
    /// `SMLALD`.
    Smlald,
    /// `SMLALDX`.
    SmlaldX,
    /// `SMLSLD`.
    Smlsld,
    /// `SMLSLDX`.
    SmlsldX,
    /// `SMMLA`.
    Smmla,
    /// `SMMLAR`.
    Smmlar,
    /// `SMMLS`.
    Smmls,
    /// `SMMLSR`.
    Smmlsr,
    /// `SMMUL`.
    Smmul,
    /// `SMMULR`.
    Smmulr,
}

/// Dual and most-significant-word signed multiply instruction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArmSignedMultiply {
    /// Condition code.
    pub condition: Condition,
    /// Operation.
    pub operation: SignedMultiplyOp,
    /// Destination register.
    pub destination: Register,
    /// High destination register of the 64-bit forms.
    pub second: Register,
    /// Accumulator register (`r0` when the operation has none).
    pub accumulator: Register,
    /// First operand register.
    pub first: Register,
    /// Second operand register.
    pub second_operand: Register,
}

/// Word or unsigned byte transfer.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArmLoadStore {
    /// Condition code.
    pub condition: Condition,
    /// `L` bit: load (`true`) or store (`false`).
    pub load: bool,
    /// `B` bit: byte (`true`) or word (`false`).
    pub byte: bool,
    /// Source or destination register (`Rt`).
    pub target: Register,
    /// Addressing mode.
    pub addressing: Addressing,
    /// Literal (PC-relative) form.
    pub literal: bool,
    /// Unprivileged form (`LDRT`/`STRT`/`LDRBT`/`STRBT`).
    pub unprivileged: bool,
}

/// Extra load/store operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExtraLoadStoreOp {
    /// `STRH`.
    StoreHalfword,
    /// `LDRH`.
    LoadHalfword,
    /// `STRD`.
    StoreDual,
    /// `LDRD`.
    LoadDual,
    /// `LDRSB`.
    LoadSignedByte,
    /// `LDRSH`.
    LoadSignedHalfword,
}

/// Halfword, signed byte/halfword or dual transfer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArmExtraLoadStore {
    /// Condition code.
    pub condition: Condition,
    /// Operation.
    pub operation: ExtraLoadStoreOp,
    /// Source or destination register (`Rt`).
    pub target: Register,
    /// Second transfer register (`Rt2`, decoded as `t + 1`).
    pub second: Register,
    /// Addressing mode.
    pub addressing: Addressing,
    /// Literal (PC-relative) form.
    pub literal: bool,
}

/// Synchronization primitive operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SyncOp {
    /// `SWP`.
    Swap,
    /// `SWPB`.
    SwapByte,
    /// `STREX`.
    StoreExclusive,
    /// `STREXB`.
    StoreExclusiveByte,
    /// `STREXD`.
    StoreExclusiveDual,
    /// `STREXH`.
    StoreExclusiveHalfword,
    /// `LDREX`.
    LoadExclusive,
    /// `LDREXB`.
    LoadExclusiveByte,
    /// `LDREXD`.
    LoadExclusiveDual,
    /// `LDREXH`.
    LoadExclusiveHalfword,
}

/// Swap and exclusive access synchronization primitive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArmSync {
    /// Condition code.
    pub condition: Condition,
    /// Operation.
    pub operation: SyncOp,
    /// Base register (`Rn`).
    pub base: Register,
    /// Source or destination register (`Rt`).
    pub target: Register,
    /// Status register of the store-exclusive forms (`Rd`).
    pub status: Register,
    /// Second register of the word/byte swap forms (`Rt2`).
    pub second: Register,
}

/// Load or store multiple registers operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BlockOp {
    /// Store multiple.
    Store,
    /// Load multiple.
    Load,
}

/// Addressing direction of a block transfer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BlockMode {
    /// Increment after (`IA`, the default).
    IncrementAfter,
    /// Increment before (`IB`).
    IncrementBefore,
    /// Decrement after (`DA`).
    DecrementAfter,
    /// Decrement before (`DB`).
    DecrementBefore,
}

/// Load or store multiple registers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArmBlockTransfer {
    /// Condition code.
    pub condition: Condition,
    /// Load or store.
    pub operation: BlockOp,
    /// Addressing direction.
    pub mode: BlockMode,
    /// Base register (`Rn`).
    pub base: Register,
    /// Register list; bit `i` selects `r<i>`.
    pub registers: u16,
    /// `W` bit: write the modified base back.
    pub writeback: bool,
    /// User-mode register transfer (`S` bit with the user-mode forms).
    pub user_registers: bool,
    /// Exception-return form (`LDM` with `S` bit and `r15` in the list).
    pub exception_return: bool,
}

/// Branch, branch with link and branch with link and exchange.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArmBranch {
    /// Condition code.
    pub condition: Condition,
    /// `L` bit: write the link register.
    pub link: bool,
    /// `true` for `BLX` (switch to Thumb state).
    pub exchange: bool,
    /// Signed word offset relative to the instruction address.
    pub offset: i32,
}

/// Coprocessor operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CoprocessorOp {
    /// `CDP`/`CDP2`.
    DataOperation,
    /// `MCR`/`MCR2`.
    RegisterToCoprocessor,
    /// `MRC`/`MRC2`.
    CoprocessorToRegister,
    /// `LDC`/`LDC2`.
    Load,
    /// `STC`/`STC2`.
    Store,
    /// `MCRR`/`MCRR2`.
    PairToCoprocessor,
    /// `MRRC`/`MRRC2`.
    PairToRegister,
}

/// Coprocessor instruction payload.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoprocessorKind {
    /// `CDP`/`CDP2`: coprocessor data operation.
    DataOperation {
        /// Coprocessor number.
        coprocessor: u8,
        /// Operation code 1.
        opcode1: u8,
        /// Operation code 2.
        opcode2: u8,
        /// Coprocessor destination register (`CRd`).
        destination: u8,
        /// Coprocessor source register (`CRn`).
        source: u8,
        /// Coprocessor operand register (`CRm`).
        operand: u8,
    },
    /// `MCR`/`MCR2`/`MRC`/`MRC2`: single-register transfer.
    Register {
        /// Coprocessor number.
        coprocessor: u8,
        /// `true` for `MRC` (coprocessor to ARM register).
        load: bool,
        /// Operation code 1.
        opcode1: u8,
        /// Operation code 2.
        opcode2: u8,
        /// ARM core register.
        target: Register,
        /// Coprocessor source register (`CRn`).
        source: u8,
        /// Coprocessor operand register (`CRm`).
        operand: u8,
    },
    /// `LDC`/`LDC2`/`STC`/`STC2`: coprocessor memory transfer.
    Memory {
        /// Coprocessor number.
        coprocessor: u8,
        /// `true` for `LDC`.
        load: bool,
        /// `true` for the long (`N`) transfer option.
        long: bool,
        /// Coprocessor register (`CRd`).
        destination: u8,
        /// Addressing mode.
        addressing: Addressing,
    },
    /// `MCRR`/`MCRR2`/`MRRC`/`MRRC2`: two-register transfer.
    Pair {
        /// Coprocessor number.
        coprocessor: u8,
        /// `true` for `MRRC`.
        load: bool,
        /// Operation code.
        opcode: u8,
        /// First ARM core register.
        target: Register,
        /// Second ARM core register.
        second: Register,
        /// Coprocessor operand register (`CRm`).
        operand: u8,
    },
}

/// Coprocessor instruction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArmCoprocessor {
    /// Condition code.
    pub condition: Condition,
    /// Operation class.
    pub operation: CoprocessorOp,
    /// Decoded payload.
    pub kind: CoprocessorKind,
}

/// Status-register operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StatusOp {
    /// `MRS`: move from `CPSR`/`SPSR`.
    MoveFrom,
    /// `MSR (register)`.
    MoveRegister,
    /// `MSR (immediate)`.
    MoveImmediate,
}

/// Status-register access.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArmStatus {
    /// Condition code.
    pub condition: Condition,
    /// Operation.
    pub operation: StatusOp,
    /// `R` bit: access `SPSR` instead of `CPSR`.
    pub spsr: bool,
    /// Destination register of `MRS`.
    pub target: Register,
    /// Source register of `MSR (register)`.
    pub source: Register,
    /// Rotated immediate of `MSR (immediate)`.
    pub immediate: u32,
    /// `mask<1>`: write the `NZCVQ` flags.
    pub write_nzcvq: bool,
    /// `mask<0>`: write the `GE`/`Q` bits.
    pub write_ge: bool,
}

/// Pipeline hint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Hint {
    /// `NOP`.
    Nop,
    /// `YIELD`.
    Yield,
    /// `WFE`.
    Wfe,
    /// `WFI`.
    Wfi,
    /// `SEV`.
    Sev,
    /// `DBG` (executes as `NOP` on `ARMv6K`).
    Debug {
        /// Hint option.
        option: u8,
    },
}

/// Pipeline hint instruction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArmHint {
    /// Condition code.
    pub condition: Condition,
    /// Hint class.
    pub hint: Hint,
}

/// Barrier instruction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArmBarrier {
    /// Condition code.
    pub condition: Condition,
    /// Barrier class.
    pub barrier: BarrierOp,
}

/// Barrier class.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BarrierOp {
    /// `CLREX`.
    ClearExclusive,
}

/// Miscellaneous instruction class.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MiscOp {
    /// `BX`.
    BranchExchange,
    /// `BXJ`.
    BranchExchangeJazelle,
    /// `BLX` (register).
    BranchLinkExchange,
    /// `CLZ`.
    CountLeadingZeroes,
    /// `BKPT`.
    Breakpoint,
    /// `SRS`.
    StoreReturnState {
        /// Write the modified base back.
        writeback: bool,
        /// Increment (`true`) or decrement (`false`) the base.
        increment: bool,
        /// Word order relative to the base.
        word_higher: bool,
        /// Target processor mode.
        mode: u8,
    },
    /// `RFE`.
    ReturnFromException {
        /// Write the modified base back.
        writeback: bool,
        /// Increment (`true`) or decrement (`false`) the base.
        increment: bool,
        /// Word order relative to the base.
        word_higher: bool,
    },
    /// `CPS`.
    ChangeProcessorState {
        /// Enable the selected interrupt mask bits.
        enable: bool,
        /// Disable the selected interrupt mask bits.
        disable: bool,
        /// Change the processor mode.
        change_mode: bool,
        /// Affect the asynchronous abort mask.
        affect_a: bool,
        /// Affect the IRQ mask.
        affect_i: bool,
        /// Affect the FIQ mask.
        affect_f: bool,
        /// New processor mode.
        mode: u8,
    },
    /// `SETEND`.
    SetEndianness {
        /// Select big endian.
        big_endian: bool,
    },
    /// `PLD`.
    PreloadData {
        /// Preload with intent to write.
        intent_to_write: bool,
        /// Addressing mode.
        addressing: Addressing,
    },
    /// `SVC`.
    SupervisorCall {
        /// Immediate carried by the instruction.
        immediate: u32,
    },
}

/// Miscellaneous instruction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArmMisc {
    /// Condition code.
    pub condition: Condition,
    /// Instruction class.
    pub operation: MiscOp,
}
/// Decodes one 32-bit ARM instruction.
///
/// The function is a pure mapping from the encoding to its decoded form. An
/// encoding that `ARMv6K` does not define, or that the architecture documents
/// as `UNDEFINED`, returns [`DecodeError::Undefined`]; the same encodings always
/// produce the same result.
///
/// # Errors
///
/// Returns [`DecodeError::Undefined`] when the encoding is not part of the
/// accepted `ARMv6K` subset.
pub fn decode(word: u32) -> DecodeResult<ArmInstruction> {
    let condition = condition_of(word);
    let kind = if condition == Condition::Nv {
        decode_unconditional(word)?
    } else {
        match (word >> 26) & 0x3 {
            0b00 => decode_data_processing_space(word)?,
            0b01 => {
                if (word & 0x0E00_0010) == 0x0600_0010 {
                    decode_media(word)?
                } else {
                    decode_word_byte(word)?
                }
            }
            0b10 => decode_branch_or_block(word)?,
            _ => decode_coprocessor_space(word)?,
        }
    };
    Ok(ArmInstruction { raw: word, kind })
}

/// Builds the deterministic rejection for an unsupported encoding.
fn undefined(word: u32) -> DecodeError {
    DecodeError::Undefined {
        set: InstructionSet::Arm,
        raw: word,
    }
}

/// Extracts the inclusive bit range `hi..=lo`.
fn bits(word: u32, hi: u32, lo: u32) -> u32 {
    (word >> lo) & ((1u32 << (hi - lo + 1)) - 1)
}

/// Wraps a four-bit encoding field as a register.
fn register(field: u32) -> Register {
    Register::from_encoding(byte_field(field, 3, 0))
}

/// Extracts an eight-bit encoding field, saturating instead of truncating.
fn byte_field(word: u32, hi: u32, lo: u32) -> u8 {
    u8::try_from(bits(word, hi, lo)).unwrap_or(u8::MAX)
}

/// Extracts a four-bit register field.
fn register_field(word: u32, hi: u32) -> Register {
    Register::from_encoding(byte_field(word, hi, hi - 3))
}

/// Extracts the sixteen-bit register list of a block transfer.
fn register_list(word: u32) -> u16 {
    u16::try_from(bits(word, 15, 0)).unwrap_or(0)
}

/// Rotates an eight-bit constant by the four-bit rotate field of `imm12`.
///
/// The rotate amount is twice the field value, so only even rotations exist.
fn expand_imm12(immediate: u32) -> u32 {
    let value = immediate & 0xFF;
    let rotate = ((immediate >> 8) & 0xF) * 2;
    value.rotate_right(rotate)
}

/// Extracts the condition code of an encoding.
fn condition_of(word: u32) -> Condition {
    Condition::from_bits(byte_field(word, 31, 28))
}

/// Decodes the two-bit shift type field.
fn shift_type(field: u32) -> ShiftType {
    match field & 0x3 {
        0b00 => ShiftType::Lsl,
        0b01 => ShiftType::Lsr,
        0b10 => ShiftType::Asr,
        _ => ShiftType::Ror,
    }
}

/// Builds an immediate shift, applying the zero-amount special cases.
fn immediate_shift(kind: ShiftType, amount: u8) -> Shift {
    match kind {
        ShiftType::Lsl => Shift::Immediate { kind, amount },
        ShiftType::Lsr | ShiftType::Asr => Shift::Immediate {
            kind,
            amount: if amount == 0 { 32 } else { amount },
        },
        ShiftType::Ror => {
            if amount == 0 {
                Shift::Rrx
            } else {
                Shift::Immediate { kind, amount }
            }
        }
    }
}

/// Builds an addressing mode from the common `P`/`U`/`W` triple.
fn addressing(
    base: Register,
    offset: Offset,
    add: bool,
    pre_indexed: bool,
    writeback: bool,
) -> Addressing {
    Addressing {
        base,
        offset,
        add,
        pre_indexed,
        writeback,
    }
}

/// Immediate addressing mode of a word/byte transfer.
fn word_offset(word: u32) -> Offset {
    if bits(word, 25, 25) == 0 {
        Offset::Immediate(bits(word, 11, 0))
    } else {
        Offset::Register(ShiftedRegister {
            reg: register_field(word, 3),
            shift: Some(immediate_shift(
                shift_type(bits(word, 6, 5)),
                byte_field(word, 11, 7),
            )),
        })
    }
}

/// Rejects the forms that the ARM encoding diagrams fix as `(0)` bits.
///
/// The ARM (`A1`) data-processing encodings of `ARMv6K` place no `UNPREDICTABLE`
/// restriction on `r13`/`r15` as an operand: only the fixed fields of the
/// encoding and the `S`-bit requirement of the test and compare forms are
/// deterministic.
fn rejects_data_processing(
    operation: AluOp,
    set_flags: bool,
    instruction: &ArmDataProcessing,
) -> bool {
    if operation.is_test() {
        // Tests and compares always update the flags and discard `Rd`.
        return !set_flags || instruction.destination.index() != 0;
    }
    if operation.is_move() {
        // `MOV`/`MVN` and their shift aliases fix `Rn` to `0000`.
        return instruction.first.index() != 0;
    }
    false
}

/// Data-processing and miscellaneous instruction space (`bits 27:26 == 00`).
fn decode_data_processing_space(word: u32) -> DecodeResult<ArmKind> {
    let op1 = byte_field(word, 24, 20);
    let op2 = byte_field(word, 7, 4);

    if op2 == 0b1001 {
        if op1 & 0x10 == 0 {
            decode_multiply(word)
        } else {
            decode_sync(word)
        }
    } else if bits(word, 25, 25) == 0 && matches!(op2, 0b1011 | 0b1101 | 0b1111) {
        decode_extra_load_store(word)
    } else if op1 & 0x19 == 0x10 {
        decode_misc(word)
    } else if bits(word, 25, 25) != 0 {
        decode_data_processing_immediate(word)
    } else if bits(word, 4, 4) != 0 {
        decode_data_processing_shifted(word)
    } else {
        decode_data_processing(word)
    }
}

/// Shared fields of the data-processing encodings.
fn data_processing(
    word: u32,
    condition: Condition,
    set_flags: bool,
    second: Operand2,
) -> ArmDataProcessing {
    ArmDataProcessing {
        condition,
        operation: AluOp::from_bits(byte_field(word, 24, 21)),
        set_flags,
        destination: register_field(word, 15),
        first: register_field(word, 19),
        second,
    }
}

/// Data-processing (register) encoding.
fn decode_data_processing(word: u32) -> DecodeResult<ArmKind> {
    let condition = condition_of(word);
    let set_flags = bits(word, 20, 20) != 0;
    let operation = AluOp::from_bits(byte_field(word, 24, 21));
    let amount = byte_field(word, 11, 7);
    let kind = shift_type(bits(word, 6, 5));
    let shifted = ShiftedRegister {
        reg: register_field(word, 3),
        shift: if kind == ShiftType::Lsl && amount == 0 {
            None
        } else {
            Some(immediate_shift(kind, amount))
        },
    };
    let instruction = data_processing(word, condition, set_flags, Operand2::Register(shifted));
    if !set_flags && operation.is_test() {
        return Err(undefined(word));
    }
    if operation.is_move() && instruction.first.index() != 0 {
        return Err(undefined(word));
    }
    if rejects_data_processing(operation, set_flags, &instruction) {
        return Err(undefined(word));
    }
    Ok(ArmKind::DataProcessing(instruction))
}

/// Data-processing (register-shifted register) encoding.
fn decode_data_processing_shifted(word: u32) -> DecodeResult<ArmKind> {
    let condition = condition_of(word);
    let set_flags = bits(word, 20, 20) != 0;
    let shifted = ShiftedRegister {
        reg: register_field(word, 3),
        shift: Some(Shift::Register {
            kind: shift_type(bits(word, 6, 5)),
            reg: register_field(word, 11),
        }),
    };
    let instruction = data_processing(word, condition, set_flags, Operand2::Register(shifted));
    if rejects_data_processing(instruction.operation, set_flags, &instruction) {
        return Err(undefined(word));
    }
    Ok(ArmKind::DataProcessing(instruction))
}

/// Data-processing (immediate) encoding, `MOVW`/`MOVT` rejection included.
fn decode_data_processing_immediate(word: u32) -> DecodeResult<ArmKind> {
    let condition = condition_of(word);
    if byte_field(word, 27, 20) == 0x32 {
        return decode_msr_immediate(word);
    }
    // `MOVW` (0b0011_0000) and `MOVT` (0b0011_0100) are ARMv6T2 only.
    if matches!(byte_field(word, 27, 20), 0x30 | 0x34) {
        return Err(undefined(word));
    }
    let set_flags = bits(word, 20, 20) != 0;
    let operation = AluOp::from_bits(byte_field(word, 24, 21));
    let immediate = expand_imm12(bits(word, 11, 0));
    let instruction = data_processing(word, condition, set_flags, Operand2::Immediate(immediate));
    if !set_flags && operation.is_test() {
        return Err(undefined(word));
    }
    if operation.is_move() && instruction.first.index() != 0 {
        return Err(undefined(word));
    }
    if rejects_data_processing(operation, set_flags, &instruction) {
        return Err(undefined(word));
    }
    Ok(ArmKind::DataProcessing(instruction))
}

/// `MSR (immediate)` and the pipeline hints share this encoding space.
fn decode_msr_immediate(word: u32) -> DecodeResult<ArmKind> {
    let condition = condition_of(word);
    // Hints occupy bits 19:16 == 0000, bits 15:12 == 1111, bits 11:8 == 0000.
    if (word & 0x000F_F000) == 0x0000_F000 && (word & 0x0000_0F00) == 0 {
        let option = byte_field(word, 7, 4);
        let hint = if option == 0b1111 {
            Hint::Debug {
                option: byte_field(word, 3, 0),
            }
        } else if option == 0b0000 {
            match bits(word, 3, 0) {
                0x1 => Hint::Yield,
                0x2 => Hint::Wfe,
                0x3 => Hint::Wfi,
                0x4 => Hint::Sev,
                // `0x0` is `NOP` and every other value is an unallocated hint
                // that behaves as `NOP`.
                _ => Hint::Nop,
            }
        } else {
            return Err(undefined(word));
        };
        return Ok(ArmKind::Hint(ArmHint { condition, hint }));
    }
    let mask = byte_field(word, 19, 18);
    if mask == 0 || bits(word, 17, 16) != 0 {
        return Err(undefined(word));
    }
    Ok(ArmKind::Status(ArmStatus {
        condition,
        operation: StatusOp::MoveImmediate,
        spsr: bits(word, 22, 22) != 0,
        target: Register::R0,
        source: Register::R0,
        immediate: expand_imm12(bits(word, 11, 0)),
        write_nzcvq: mask & 0b10 != 0,
        write_ge: mask & 0b01 != 0,
    }))
}

/// Miscellaneous space of `bits 27:24 == 0001`, `bit 23 == 0` and `bit 20 == 0`.
fn decode_misc(word: u32) -> DecodeResult<ArmKind> {
    let condition = condition_of(word);
    // `MSR (immediate)` and the hints share the `0011_0010` prefix of this
    // space even though they use the immediate form of the encoding.
    if byte_field(word, 27, 20) == 0x32 {
        return decode_msr_immediate(word);
    }
    match byte_field(word, 7, 4) {
        0b0000 => decode_status_register(word),
        0b0001 => decode_branch_exchange(word),
        0b0010 => decode_misc_encoding(word, condition, MiscOp::BranchExchangeJazelle, 0x012F_FF20),
        0b0011 => decode_misc_encoding(word, condition, MiscOp::BranchLinkExchange, 0x012F_FF30),
        0b0101 => decode_saturating(word),
        0b0111 => decode_breakpoint(word),
        0b1000 | 0b1010 | 0b1100 | 0b1110 => decode_halfword_multiply(word),
        _ => Err(undefined(word)),
    }
}

/// `BX` and `CLZ` share the low nibble `0b0001`.
fn decode_branch_exchange(word: u32) -> DecodeResult<ArmKind> {
    let condition = condition_of(word);
    if (word & 0x0FFF_FFF0) == 0x012F_FF10 {
        let target = register_field(word, 3);
        if target.is_pc() {
            return Err(undefined(word));
        }
        return Ok(ArmKind::Misc(ArmMisc {
            condition,
            operation: MiscOp::BranchExchange,
        }));
    }
    if (word & 0x0FFF_FFF0) == 0x016F_0F10 {
        let destination = register_field(word, 15);
        let operand = register_field(word, 3);
        if destination.is_pc() || operand.is_pc() {
            return Err(undefined(word));
        }
        return Ok(ArmKind::Misc(ArmMisc {
            condition,
            operation: MiscOp::CountLeadingZeroes,
        }));
    }
    Err(undefined(word))
}

/// Decodes a register branch by its fixed encoding footprint.
fn decode_misc_encoding(
    word: u32,
    condition: Condition,
    operation: MiscOp,
    footprint: u32,
) -> DecodeResult<ArmKind> {
    if (word & 0x0FFF_FFF0) != footprint {
        return Err(undefined(word));
    }
    let target = register_field(word, 3);
    if target.is_pc() {
        return Err(undefined(word));
    }
    Ok(ArmKind::Misc(ArmMisc {
        condition,
        operation,
    }))
}

/// `MRS` and `MSR (register)`.
fn decode_status_register(word: u32) -> DecodeResult<ArmKind> {
    let condition = condition_of(word);
    if (word & 0x0FBF_0FF0) == 0x010F_0000 {
        let target = register_field(word, 15);
        if bits(word, 3, 0) != 0 || target == Register::SP || target.is_pc() {
            return Err(undefined(word));
        }
        return Ok(ArmKind::Status(ArmStatus {
            condition,
            operation: StatusOp::MoveFrom,
            spsr: bits(word, 22, 22) != 0,
            target,
            source: Register::R0,
            immediate: 0,
            write_nzcvq: false,
            write_ge: false,
        }));
    }
    // `MSR (register)`: `cond 0001 0 R 10 mask 1111 0000 Rm`. The fixed
    // footprint keeps `bits 15:12 == 1111` and the `R` bit free, so the mask
    // must include those bits.
    if (word & 0x0FB0_FFF0) == 0x0120_F000 {
        let mask = byte_field(word, 19, 18);
        let source = register_field(word, 3);
        if mask == 0 || bits(word, 17, 16) != 0 || source.is_pc() {
            return Err(undefined(word));
        }
        return Ok(ArmKind::Status(ArmStatus {
            condition,
            operation: StatusOp::MoveRegister,
            spsr: bits(word, 22, 22) != 0,
            target: Register::R0,
            source,
            immediate: 0,
            write_nzcvq: mask & 0b10 != 0,
            write_ge: mask & 0b01 != 0,
        }));
    }
    Err(undefined(word))
}

/// `BKPT`; the encoding must carry the always condition.
fn decode_breakpoint(word: u32) -> DecodeResult<ArmKind> {
    if (word & 0x0FF0_00F0) != 0x0120_0070 {
        return Err(undefined(word));
    }
    let condition = condition_of(word);
    if !condition.is_always() {
        return Err(undefined(word));
    }
    Ok(ArmKind::Misc(ArmMisc {
        condition,
        operation: MiscOp::Breakpoint,
    }))
}

/// Saturating addition and subtraction (`QADD` family).
fn decode_saturating(word: u32) -> DecodeResult<ArmKind> {
    let condition = condition_of(word);
    if (word & 0x0F90_0FF0) != 0x0100_0050 {
        return Err(undefined(word));
    }
    let operation = match bits(word, 22, 21) {
        0b00 => SaturatingOp::Add,
        0b01 => SaturatingOp::Sub,
        0b10 => SaturatingOp::DoubleAdd,
        _ => SaturatingOp::DoubleSub,
    };
    let destination = register_field(word, 15);
    let first = register_field(word, 19);
    let second = register_field(word, 3);
    // `r15` is an `UNPREDICTABLE` operand of the saturating family.
    if destination.is_pc() || first.is_pc() || second.is_pc() {
        return Err(undefined(word));
    }
    Ok(ArmKind::Saturating(ArmSaturating {
        condition,
        operation,
        destination,
        first,
        second,
    }))
}

/// Multiply, `MLA`, `UMAAL` and the long multiplies.
fn decode_multiply(word: u32) -> DecodeResult<ArmKind> {
    let condition = condition_of(word);
    let operation = bits(word, 23, 20);
    let destination = register_field(word, 19);
    let accumulator = register_field(word, 15);
    let multiplicand = register_field(word, 3);
    let multiplier = register_field(word, 11);
    // `r15` is an `UNPREDICTABLE` operand of every ARMv6 multiply.
    let forbidden = |register: Register| register.is_pc();
    match operation {
        // `MUL` fixes `Ra` to `0000`; `MLA` requires any other value.
        0b0000 | 0b0001 => {
            let mul = operation == 0b0000;
            if mul == (accumulator.index() != 0) {
                return Err(undefined(word));
            }
            if forbidden(destination) || forbidden(multiplicand) || forbidden(multiplier) {
                return Err(undefined(word));
            }
            Ok(ArmKind::Multiply(ArmMultiply {
                condition,
                operation: MultiplyOp::Mul,
                set_flags: bits(word, 20, 20) != 0,
                destination,
                accumulator: Register::R0,
                multiplicand,
                multiplier,
            }))
        }
        0b0010 | 0b0011 => {
            if forbidden(destination)
                || forbidden(accumulator)
                || forbidden(multiplicand)
                || forbidden(multiplier)
            {
                return Err(undefined(word));
            }
            Ok(ArmKind::Multiply(ArmMultiply {
                condition,
                operation: MultiplyOp::Mla,
                set_flags: bits(word, 20, 20) != 0,
                destination,
                accumulator,
                multiplicand,
                multiplier,
            }))
        }
        0b0100 => {
            let low = accumulator;
            let high = destination;
            if forbidden(low)
                || forbidden(high)
                || forbidden(multiplicand)
                || forbidden(multiplier)
                || low == high
            {
                return Err(undefined(word));
            }
            Ok(ArmKind::Multiply(ArmMultiply {
                condition,
                operation: MultiplyOp::Umaal,
                set_flags: false,
                destination: high,
                accumulator: low,
                multiplicand,
                multiplier,
            }))
        }
        // `MLS` (op `0110`) is ARMv6T2 only and op `0101` is UNDEFINED; the
        // long multiplies occupy ops `100x` to `111x`.
        0b1000..=0b1111 => {
            // `RdHi == RdLo` is UNPREDICTABLE on every long multiply, as are
            // `r15` operands.
            if destination == accumulator
                || forbidden(destination)
                || forbidden(accumulator)
                || forbidden(multiplicand)
                || forbidden(multiplier)
            {
                return Err(undefined(word));
            }
            Ok(ArmKind::MultiplyLong(ArmMultiplyLong {
                condition,
                signed: operation >= 0b1100,
                accumulate: (operation & 0b0010) != 0,
                set_flags: bits(word, 20, 20) != 0,
                high: destination,
                low: accumulator,
                multiplicand,
                multiplier,
            }))
        }
        _ => Err(undefined(word)),
    }
}

/// Swap and exclusive access synchronization primitives.
fn decode_sync(word: u32) -> DecodeResult<ArmKind> {
    let condition = condition_of(word);
    let operation = bits(word, 23, 20);
    let base = register_field(word, 19);
    match operation {
        0b0000 | 0b0100 => {
            let target = register_field(word, 15);
            let second = register_field(word, 3);
            if bits(word, 11, 8) != 0
                || target == second
                || base == target
                || base == second
                || target.is_pc()
                || second.is_pc()
                || base.is_pc()
            {
                return Err(undefined(word));
            }
            Ok(ArmKind::Sync(ArmSync {
                condition,
                operation: if operation == 0b0000 {
                    SyncOp::Swap
                } else {
                    SyncOp::SwapByte
                },
                base,
                target,
                status: Register::R0,
                second,
            }))
        }
        0b1000 | 0b1010 | 0b1100 | 0b1110 => {
            let status = register_field(word, 15);
            let target = register_field(word, 3);
            // The store-exclusive forms reject a status register that aliases
            // the base or the source, and `r15` is `UNPREDICTABLE` as status,
            // source or base.
            if bits(word, 11, 4) != 0b1111_1001
                || status == base
                || status == target
                || status.is_pc()
                || target.is_pc()
                || base.is_pc()
            {
                return Err(undefined(word));
            }
            let sync_operation = match operation {
                0b1000 => SyncOp::StoreExclusive,
                0b1010 => SyncOp::StoreExclusiveDual,
                0b1100 => SyncOp::StoreExclusiveByte,
                _ => SyncOp::StoreExclusiveHalfword,
            };
            Ok(ArmKind::Sync(ArmSync {
                condition,
                operation: sync_operation,
                base,
                target,
                status,
                second: Register::R0,
            }))
        }
        _ => {
            let target = register_field(word, 15);
            if bits(word, 3, 0) != 0b1111 || target.is_pc() || base.is_pc() {
                return Err(undefined(word));
            }
            let sync_operation = match operation {
                0b1001 => SyncOp::LoadExclusive,
                0b1011 => SyncOp::LoadExclusiveDual,
                0b1101 => SyncOp::LoadExclusiveByte,
                _ => SyncOp::LoadExclusiveHalfword,
            };
            Ok(ArmKind::Sync(ArmSync {
                condition,
                operation: sync_operation,
                base,
                target,
                status: Register::R0,
                second: register(u32::from(target.index()) + 1),
            }))
        }
    }
}

/// Halfword and mixed 16x32 multiply family.
fn decode_halfword_multiply(word: u32) -> DecodeResult<ArmKind> {
    let condition = condition_of(word);
    if !matches!(byte_field(word, 27, 20), 0x10 | 0x12 | 0x14 | 0x16) {
        return Err(undefined(word));
    }
    let destination = register_field(word, 19);
    let accumulator = register_field(word, 15);
    let multiplicand = register_field(word, 3);
    let multiplier = register_field(word, 11);
    let m_high = bits(word, 6, 6) != 0;
    let n_high = bits(word, 5, 5) != 0;
    let family = bits(word, 23, 21);
    // `r15` is an `UNPREDICTABLE` operand of every form of the family.
    if destination.is_pc() || multiplicand.is_pc() || multiplier.is_pc() {
        return Err(undefined(word));
    }
    let operation = match family {
        0b000 => {
            // `SMLA<x><y>` accumulates into `Ra`.
            if accumulator.is_pc() {
                return Err(undefined(word));
            }
            HalfwordMultiplyOp::Smla { n_high, m_high }
        }
        0b001 => {
            // `bit 5` selects the result form; `SMULW` fixes `Ra` to `0000`.
            if bits(word, 5, 5) != 0 {
                if accumulator.index() != 0 {
                    return Err(undefined(word));
                }
                HalfwordMultiplyOp::Smulw { m_high }
            } else {
                if accumulator.is_pc() {
                    return Err(undefined(word));
                }
                HalfwordMultiplyOp::Smlaw { m_high }
            }
        }
        0b010 => {
            // `SMLAL<x><y>` reads the pair `RdHi`/`RdLo` and accumulates into
            // `RdLo`; the two halves must differ and neither may be `r15`.
            if accumulator.is_pc() || accumulator == destination {
                return Err(undefined(word));
            }
            HalfwordMultiplyOp::Smlal { n_high, m_high }
        }
        // `SMUL<x><y>` fixes `Ra` to `0000`.
        _ => {
            if accumulator.index() != 0 {
                return Err(undefined(word));
            }
            HalfwordMultiplyOp::Smul { n_high, m_high }
        }
    };
    Ok(ArmKind::HalfwordMultiply(ArmHalfwordMultiply {
        condition,
        operation,
        destination,
        accumulator,
        multiplicand,
        multiplier,
    }))
}

/// Extra load/store space (halfword, dual and signed byte/halfword).
fn decode_extra_load_store(word: u32) -> DecodeResult<ArmKind> {
    let condition = condition_of(word);
    let base = register_field(word, 19);
    let target = register_field(word, 15);
    let load = bits(word, 20, 20) != 0;
    let pre_indexed = bits(word, 24, 24) != 0;
    let writeback = bits(word, 21, 21) != 0;
    let add = bits(word, 23, 23) != 0;
    let literal = base.is_pc();
    // Post-indexed forms with writeback are the ARMv6T2 unprivileged variants.
    if !pre_indexed && writeback {
        return Err(undefined(word));
    }
    let offset = extra_offset(word);
    let (operation, dual) = extra_operation(word, load);
    let second = if dual {
        register(u32::from(target.index()) + 1)
    } else {
        Register::R0
    };
    if extra_forbidden(
        operation,
        base,
        target,
        second,
        literal,
        pre_indexed,
        writeback,
        load,
        dual,
        offset,
    ) {
        return Err(undefined(word));
    }
    Ok(ArmKind::ExtraLoadStore(ArmExtraLoadStore {
        condition,
        operation,
        target,
        second,
        addressing: addressing(base, offset, add, pre_indexed, writeback),
        literal,
    }))
}

/// Offset of an extra load/store, controlled by `bit 22`.
fn extra_offset(word: u32) -> Offset {
    if bits(word, 22, 22) != 0 {
        Offset::Immediate((bits(word, 11, 8) << 4) | bits(word, 3, 0))
    } else {
        Offset::Register(ShiftedRegister {
            reg: register_field(word, 3),
            shift: Some(immediate_shift(
                shift_type(bits(word, 6, 5)),
                byte_field(word, 11, 8),
            )),
        })
    }
}

/// Operation of an extra load/store, decoded from `bits 7:5` and `bit 20`.
fn extra_operation(word: u32, load: bool) -> (ExtraLoadStoreOp, bool) {
    match bits(word, 7, 5) {
        0b101 => (
            if load {
                ExtraLoadStoreOp::LoadHalfword
            } else {
                ExtraLoadStoreOp::StoreHalfword
            },
            false,
        ),
        0b110 => (
            if load {
                ExtraLoadStoreOp::LoadSignedByte
            } else {
                ExtraLoadStoreOp::LoadDual
            },
            !load,
        ),
        _ => (
            if load {
                ExtraLoadStoreOp::LoadSignedHalfword
            } else {
                ExtraLoadStoreOp::StoreDual
            },
            !load,
        ),
    }
}

/// Rejects the register combinations of an extra load/store that the
/// architecture documents as `UNPREDICTABLE`.
#[allow(clippy::too_many_arguments, clippy::fn_params_excessive_bools)]
fn extra_forbidden(
    operation: ExtraLoadStoreOp,
    base: Register,
    target: Register,
    second: Register,
    literal: bool,
    pre_indexed: bool,
    writeback: bool,
    load: bool,
    dual: bool,
    offset: Offset,
) -> bool {
    if literal {
        // Literal forms are pre-indexed, never write back and only load.
        let dual_conflict = dual && (target.index() & 1 != 0 || target.index() == 14);
        return !pre_indexed || writeback || !load || dual_conflict;
    }
    let operand = match offset {
        Offset::Register(shifted) => shifted.reg.index(),
        Offset::Immediate(_) => 16,
    };
    let writeback_conflict = || writeback && (base.is_pc() || base == target || base == second);
    // The dual forms pair `Rt` with `Rt2 = Rt + 1`, so `Rt` must be even and
    // must not be `r14`; `r15` is `UNPREDICTABLE` as target or second.
    let dual_conflict = dual
        && (target.index() & 1 != 0
            || target.index() == 14
            || second.is_pc()
            || operand == target.index()
            || operand == second.index());
    match operation {
        ExtraLoadStoreOp::StoreHalfword | ExtraLoadStoreOp::StoreDual => {
            target.is_pc() || operand == 15 || writeback_conflict() || dual_conflict
        }
        ExtraLoadStoreOp::LoadHalfword => target.is_pc() || operand == 15 || writeback_conflict(),
        ExtraLoadStoreOp::LoadDual => {
            target == Register::SP
                || second == Register::SP
                || operand == 15
                || writeback_conflict()
                || dual_conflict
        }
        ExtraLoadStoreOp::LoadSignedByte | ExtraLoadStoreOp::LoadSignedHalfword => {
            target.is_pc() || operand == 15 || writeback_conflict()
        }
    }
}

/// Word and unsigned byte transfer space (`bits 27:26 == 01` without media).
fn decode_word_byte(word: u32) -> DecodeResult<ArmKind> {
    let condition = condition_of(word);
    let load = bits(word, 20, 20) != 0;
    // `bit 22` is the `B` bit: the byte form of the transfer. `bit 4` is `0`
    // in this space because it selects the media instructions instead.
    let byte = bits(word, 22, 22) != 0;
    let base = register_field(word, 19);
    let target = register_field(word, 15);
    let pre_indexed = bits(word, 24, 24) != 0;
    let writeback_field = bits(word, 21, 21) != 0;
    let add = bits(word, 23, 23) != 0;
    let literal = base.is_pc();
    let unprivileged = !pre_indexed && writeback_field;
    let writeback = if pre_indexed {
        writeback_field
    } else {
        !unprivileged
    };
    let offset = word_offset(word);
    let forbidden = if unprivileged {
        target == Register::SP || target.is_pc() || base.is_pc() || base == target
    } else if literal {
        !pre_indexed || writeback_field || !load
    } else {
        let operand = match offset {
            Offset::Register(shifted) => shifted.reg.index(),
            Offset::Immediate(_) => 16,
        };
        let writeback_conflict = writeback && (base.is_pc() || base == target);
        if load {
            (byte && target.is_pc()) || operand == 15 || writeback_conflict
        } else {
            target.is_pc() || operand == 15 || writeback_conflict
        }
    };
    if forbidden {
        return Err(undefined(word));
    }
    Ok(ArmKind::LoadStore(ArmLoadStore {
        condition,
        load,
        byte,
        target,
        addressing: addressing(base, offset, add, pre_indexed && !unprivileged, writeback),
        literal: literal && !unprivileged,
        unprivileged,
    }))
}

/// Media instruction space (`bits 27:25 == 011` with `bit 4 == 1`).
fn decode_media(word: u32) -> DecodeResult<ArmKind> {
    if (word & 0x0F00_0000) == 0x0600_0000 {
        if bits(word, 23, 23) == 0 {
            decode_parallel(word)
        } else {
            decode_packing(word)
        }
    } else {
        decode_signed_multiply(word)
    }
}

/// Parallel addition and subtraction operations, grouped as plain,
/// saturating and halving, and split between signed and unsigned.
const PARALLEL_OPERATIONS: [ParallelOp; 36] = [
    ParallelOp::SAdd16,
    ParallelOp::SAsx,
    ParallelOp::SSax,
    ParallelOp::SSub16,
    ParallelOp::SAdd8,
    ParallelOp::SSub8,
    ParallelOp::QAdd16,
    ParallelOp::QAsx,
    ParallelOp::QSax,
    ParallelOp::QSub16,
    ParallelOp::QAdd8,
    ParallelOp::QSub8,
    ParallelOp::ShAdd16,
    ParallelOp::ShAsx,
    ParallelOp::ShSax,
    ParallelOp::ShSub16,
    ParallelOp::ShAdd8,
    ParallelOp::ShSub8,
    ParallelOp::UAdd16,
    ParallelOp::UAsx,
    ParallelOp::USax,
    ParallelOp::USub16,
    ParallelOp::UAdd8,
    ParallelOp::USub8,
    ParallelOp::UqAdd16,
    ParallelOp::UqAsx,
    ParallelOp::UqSax,
    ParallelOp::UqSub16,
    ParallelOp::UqAdd8,
    ParallelOp::UqSub8,
    ParallelOp::UhAdd16,
    ParallelOp::UhAsx,
    ParallelOp::UhSax,
    ParallelOp::UhSub16,
    ParallelOp::UhAdd8,
    ParallelOp::UhSub8,
];

/// Signed and unsigned parallel addition and subtraction.
fn decode_parallel(word: u32) -> DecodeResult<ArmKind> {
    let condition = condition_of(word);
    if bits(word, 11, 8) != 0b1111 {
        return Err(undefined(word));
    }
    let signed_offset = if bits(word, 22, 22) == 0 { 0 } else { 18 };
    let group = match bits(word, 21, 20) {
        0b01 => 0,
        0b10 => 1,
        0b11 => 2,
        _ => return Err(undefined(word)),
    };
    let kind = match bits(word, 7, 5) {
        0b000 => 0,
        0b001 => 1,
        0b010 => 2,
        0b011 => 3,
        0b100 => 4,
        0b111 => 5,
        _ => return Err(undefined(word)),
    };
    let index = usize::try_from(signed_offset + group * 6 + kind).unwrap_or(0);
    let destination = register_field(word, 15);
    let first = register_field(word, 19);
    let second = register_field(word, 3);
    // `r15` is an `UNPREDICTABLE` operand of the parallel family.
    if destination.is_pc() || first.is_pc() || second.is_pc() {
        return Err(undefined(word));
    }
    Ok(ArmKind::Parallel(ArmParallel {
        condition,
        operation: PARALLEL_OPERATIONS[index],
        destination,
        first,
        second,
    }))
}

/// Packing, unpacking, saturation and reversal media instructions.
fn decode_packing(word: u32) -> DecodeResult<ArmKind> {
    let condition = condition_of(word);
    let operation_bits = byte_field(word, 22, 20);
    let kind = byte_field(word, 7, 5);
    let base = register_field(word, 19);
    let destination = register_field(word, 15);
    let operand = register_field(word, 3);
    let media = match (operation_bits, kind) {
        (0b000, 0b000 | 0b010) => pack_halfword(condition, destination, base, operand, word),
        (0b000, 0b011) => extend_media(
            condition,
            destination,
            base,
            operand,
            rotate_amount(word),
            true,
            0b000u8,
        ),
        (0b000, 0b101) => plain_media(condition, destination, base, operand, MediaOp::Sel),
        (0b010 | 0b011, 0b000 | 0b010) => {
            saturating_media(condition, destination, base, operand, word, false)
        }
        (0b010, 0b001) => saturate_sixteen(condition, destination, base, operand, word, false),
        (0b010, 0b011) => extend_media(
            condition,
            destination,
            base,
            operand,
            rotate_amount(word),
            true,
            0b010u8,
        ),
        (0b011, 0b001) => plain_media(condition, destination, base, operand, MediaOp::Rev),
        (0b011, 0b011) => extend_media(
            condition,
            destination,
            base,
            operand,
            rotate_amount(word),
            true,
            0b011u8,
        ),
        (0b011, 0b101) => plain_media(condition, destination, base, operand, MediaOp::Rev16),
        (0b100, 0b011) => extend_media(
            condition,
            destination,
            base,
            operand,
            rotate_amount(word),
            false,
            0b100u8,
        ),
        (0b110 | 0b111, 0b000 | 0b010) => {
            saturating_media(condition, destination, base, operand, word, true)
        }
        (0b110, 0b001) => saturate_sixteen(condition, destination, base, operand, word, true),
        (0b110, 0b011) => extend_media(
            condition,
            destination,
            base,
            operand,
            rotate_amount(word),
            false,
            0b110u8,
        ),
        (0b111, 0b011) => extend_media(
            condition,
            destination,
            base,
            operand,
            rotate_amount(word),
            false,
            0b111u8,
        ),
        (0b111, 0b101) => plain_media(condition, destination, base, operand, MediaOp::Revsh),
        // `RBIT` is ARMv6T2 only, and every other combination of the packing
        // space is UNDEFINED.
        _ => return Err(undefined(word)),
    };
    Ok(ArmKind::Media(media))
}

/// Rotate amount of the extend forms, in bits.
fn rotate_amount(word: u32) -> u8 {
    byte_field(word, 11, 10) * 8
}

/// Media instruction without an immediate operand.
fn plain_media(
    condition: Condition,
    destination: Register,
    base: Register,
    operand: Register,
    operation: MediaOp,
) -> ArmMedia {
    ArmMedia {
        condition,
        operation,
        destination,
        base,
        operand,
        rotate: 0,
        immediate: 0,
        shift: None,
        bound: 0,
        top_bottom: false,
    }
}

/// `PKH`: pack halfword, with the rotate amount in `imm5` and the `TB` flag in
/// bit 6.
fn pack_halfword(
    condition: Condition,
    destination: Register,
    base: Register,
    operand: Register,
    word: u32,
) -> ArmMedia {
    ArmMedia {
        condition,
        operation: MediaOp::Pkh,
        destination,
        base,
        operand,
        rotate: 0,
        immediate: byte_field(word, 11, 7),
        shift: None,
        bound: 0,
        top_bottom: bits(word, 6, 6) != 0,
    }
}

/// `SSAT` and `USAT`: saturating move with an optional shift.
fn saturating_media(
    condition: Condition,
    destination: Register,
    base: Register,
    operand: Register,
    word: u32,
    unsigned: bool,
) -> ArmMedia {
    let shift_amount = byte_field(word, 11, 7);
    let top = bits(word, 6, 6) != 0;
    ArmMedia {
        condition,
        operation: if unsigned {
            MediaOp::Usat
        } else {
            MediaOp::Ssat
        },
        destination,
        base,
        operand,
        rotate: 0,
        immediate: shift_amount,
        shift: Some(immediate_shift(
            if top { ShiftType::Asr } else { ShiftType::Lsl },
            shift_amount,
        )),
        bound: byte_field(word, 20, 16).saturating_add(1),
        top_bottom: false,
    }
}

/// `SSAT16` and `USAT16`: saturating move of two 16-bit lanes.
fn saturate_sixteen(
    condition: Condition,
    destination: Register,
    base: Register,
    operand: Register,
    word: u32,
    unsigned: bool,
) -> ArmMedia {
    ArmMedia {
        condition,
        operation: if unsigned {
            MediaOp::Usat16
        } else {
            MediaOp::Ssat16
        },
        destination,
        base,
        operand,
        rotate: 0,
        immediate: 0,
        shift: None,
        bound: byte_field(word, 19, 16).saturating_add(1),
        top_bottom: false,
    }
}

/// Builds an extend or extend-and-add media instruction.
///
/// The `op1` field of the packing space selects the width of the extension:
/// `000` and `100` extend both halfwords, `011` and `111` extend a halfword and
/// the remaining values extend a byte. A base of `r15` selects the plain extend
/// form instead of the extend-and-add form.
fn extend_media(
    condition: Condition,
    destination: Register,
    base: Register,
    operand: Register,
    rotate: u8,
    signed: bool,
    operation_bits: u8,
) -> ArmMedia {
    let halfword = matches!(operation_bits, 0b011 | 0b111);
    let dual = matches!(operation_bits, 0b000 | 0b100);
    ArmMedia {
        condition,
        operation: if base == Register::PC {
            MediaOp::Extend {
                signed,
                halfword,
                dual,
            }
        } else {
            MediaOp::ExtendAdd {
                signed,
                halfword,
                dual,
            }
        },
        destination,
        base,
        operand,
        rotate,
        immediate: 0,
        shift: None,
        bound: 0,
        top_bottom: false,
    }
}

/// Dual and most-significant-word signed multiplies.
fn decode_signed_multiply(word: u32) -> DecodeResult<ArmKind> {
    let condition = condition_of(word);
    let family = byte_field(word, 22, 20);
    let kind = byte_field(word, 7, 5);
    let accumulator_is_pc = bits(word, 15, 12) == 0b1111;
    let swap = bits(word, 5, 5) != 0;
    let operation = match (family, kind) {
        (0b000, 0b000 | 0b001) => {
            if accumulator_is_pc {
                if swap {
                    SignedMultiplyOp::Smuadx
                } else {
                    SignedMultiplyOp::Smuad
                }
            } else if swap {
                SignedMultiplyOp::Smladx
            } else {
                SignedMultiplyOp::Smlad
            }
        }
        (0b000, 0b010 | 0b011) => {
            if accumulator_is_pc {
                if swap {
                    SignedMultiplyOp::Smusdx
                } else {
                    SignedMultiplyOp::Smusd
                }
            } else if swap {
                SignedMultiplyOp::Smlsdx
            } else {
                SignedMultiplyOp::Smlsd
            }
        }
        (0b100, 0b000 | 0b001) => {
            if swap {
                SignedMultiplyOp::SmlaldX
            } else {
                SignedMultiplyOp::Smlald
            }
        }
        (0b100, 0b010 | 0b011) => {
            if swap {
                SignedMultiplyOp::SmlsldX
            } else {
                SignedMultiplyOp::Smlsld
            }
        }
        (0b101, 0b000 | 0b001) => {
            if accumulator_is_pc {
                if swap {
                    SignedMultiplyOp::Smmulr
                } else {
                    SignedMultiplyOp::Smmul
                }
            } else if swap {
                SignedMultiplyOp::Smmlar
            } else {
                SignedMultiplyOp::Smmla
            }
        }
        (0b101, 0b110 | 0b111) => {
            if swap {
                SignedMultiplyOp::Smmlsr
            } else {
                SignedMultiplyOp::Smmls
            }
        }
        // Every other combination, including the ARMv7-only divide
        // instructions, is UNDEFINED.
        _ => return Err(undefined(word)),
    };
    let destination = register_field(word, 19);
    let accumulator = register_field(word, 15);
    let first = register_field(word, 3);
    let second_operand = register_field(word, 11);
    // `r15` is an `UNPREDICTABLE` operand of the dual and most-significant-word
    // multiplies.
    if destination.is_pc() || first.is_pc() || second_operand.is_pc() {
        return Err(undefined(word));
    }
    if matches!(
        operation,
        SignedMultiplyOp::Smlald
            | SignedMultiplyOp::SmlaldX
            | SignedMultiplyOp::Smlsld
            | SignedMultiplyOp::SmlsldX
            | SignedMultiplyOp::Smmls
            | SignedMultiplyOp::Smmlsr
    ) && destination == accumulator
    {
        return Err(undefined(word));
    }
    Ok(ArmKind::SignedMultiply(ArmSignedMultiply {
        condition,
        operation,
        destination,
        second: accumulator,
        accumulator,
        first,
        second_operand,
    }))
}

/// Branch, branch with link and block transfer space (`bits 27:26 == 10`).
fn decode_branch_or_block(word: u32) -> DecodeResult<ArmKind> {
    // `bit 25` splits the space into branches (`1`) and block transfers (`0`).
    // `BLX` (immediate) is unconditional, so it never reaches this function.
    if bits(word, 25, 25) != 0 {
        let condition = condition_of(word);
        let immediate = bits(word, 23, 0).cast_signed();
        return Ok(ArmKind::Branch(ArmBranch {
            condition,
            link: bits(word, 24, 24) != 0,
            exchange: false,
            offset: (immediate << 8) >> 6,
        }));
    }
    decode_block_transfer(word)
}

/// `BLX` immediate, the unconditional branch of the `ARMv6` branch pair.
fn decode_blx_immediate(word: u32) -> DecodeResult<ArmKind> {
    // `H == 1` is UNDEFINED in ARM state.
    if bits(word, 24, 24) != 0 {
        return Err(undefined(word));
    }
    let immediate = bits(word, 23, 0).cast_signed();
    let offset = (immediate << 8) >> 6;
    Ok(ArmKind::Branch(ArmBranch {
        condition: Condition::Nv,
        link: true,
        exchange: true,
        offset,
    }))
}

/// Load and store multiple registers.
fn decode_block_transfer(word: u32) -> DecodeResult<ArmKind> {
    let condition = condition_of(word);
    let base = register_field(word, 19);
    let registers = register_list(word);
    let load = bits(word, 20, 20) != 0;
    let writeback = bits(word, 21, 21) != 0;
    let user_mode = bits(word, 22, 22) != 0;
    let mode = if bits(word, 24, 24) == 0 {
        if bits(word, 23, 23) == 0 {
            BlockMode::DecrementAfter
        } else {
            BlockMode::IncrementAfter
        }
    } else if bits(word, 23, 23) == 0 {
        BlockMode::DecrementBefore
    } else {
        BlockMode::IncrementBefore
    };
    if base.is_pc() || registers == 0 {
        return Err(undefined(word));
    }
    // `ARMv6K` defines a block transfer whose base register is also in the list:
    // the value left in the base register is `UNKNOWN`, but the encoding is not
    // `UNPREDICTABLE` (it only became so in `ARMv7`). The base register cannot
    // be `r15` and the list cannot be empty, which is checked above.
    let exception_return = user_mode && load && (registers & 0x8000) != 0;
    Ok(ArmKind::BlockTransfer(ArmBlockTransfer {
        condition,
        operation: if load { BlockOp::Load } else { BlockOp::Store },
        mode,
        base,
        registers,
        writeback: writeback && !user_mode,
        user_registers: user_mode && !exception_return,
        exception_return,
    }))
}

/// Coprocessor and supervisor call space (`bits 27:26 == 11`).
fn decode_coprocessor_space(word: u32) -> DecodeResult<ArmKind> {
    let condition = condition_of(word);
    if bits(word, 27, 24) == 0b1111 {
        return Ok(ArmKind::Misc(ArmMisc {
            condition,
            operation: MiscOp::SupervisorCall {
                immediate: bits(word, 23, 0),
            },
        }));
    }
    if bits(word, 27, 25) == 0b110 {
        return decode_coprocessor_memory(word);
    }
    if bits(word, 27, 25) == 0b111 && bits(word, 24, 24) == 0 {
        return decode_coprocessor_register(word);
    }
    Err(undefined(word))
}

/// `LDC`/`STC` and the two-register coprocessor transfers.
fn decode_coprocessor_memory(word: u32) -> DecodeResult<ArmKind> {
    let condition = condition_of(word);
    let coprocessor = byte_field(word, 11, 8);
    match bits(word, 24, 20) {
        0b00100 => {
            let target = register_field(word, 15);
            let second = register_field(word, 19);
            if target.is_pc()
                || second.is_pc()
                || target == Register::SP
                || second == Register::SP
                || target == second
            {
                return Err(undefined(word));
            }
            let kind = CoprocessorKind::Pair {
                coprocessor,
                load: false,
                opcode: byte_field(word, 7, 4),
                target,
                second,
                operand: byte_field(word, 3, 0),
            };
            return Ok(ArmKind::Coprocessor(ArmCoprocessor {
                condition,
                operation: CoprocessorOp::PairToCoprocessor,
                kind,
            }));
        }
        0b00101 => {
            let target = register_field(word, 15);
            let second = register_field(word, 19);
            if target.is_pc() || second.is_pc() || target == second {
                return Err(undefined(word));
            }
            let kind = CoprocessorKind::Pair {
                coprocessor,
                load: true,
                opcode: byte_field(word, 7, 4),
                target,
                second,
                operand: byte_field(word, 3, 0),
            };
            return Ok(ArmKind::Coprocessor(ArmCoprocessor {
                condition,
                operation: CoprocessorOp::PairToRegister,
                kind,
            }));
        }
        _ => {}
    }
    let load = bits(word, 20, 20) != 0;
    // `P == U == D == W == 0` is UNDEFINED, and `P == 0 && U == 0 && D == 1 &&
    // W == 0` is the two-register transfer encoding.
    if bits(word, 24, 20) == 0b00000 || bits(word, 24, 20) == 0b00010 {
        return Err(undefined(word));
    }
    let base = register_field(word, 19);
    let add = bits(word, 23, 23) != 0;
    let pre_indexed = bits(word, 24, 24) != 0;
    // Post-indexed transfers always write the base back.
    let writeback = bits(word, 21, 21) != 0 || !pre_indexed;
    let kind = CoprocessorKind::Memory {
        coprocessor,
        load,
        long: bits(word, 22, 22) != 0,
        destination: byte_field(word, 15, 12),
        addressing: addressing(
            base,
            Offset::Immediate(bits(word, 7, 0) * 4),
            add,
            pre_indexed,
            writeback,
        ),
    };
    Ok(ArmKind::Coprocessor(ArmCoprocessor {
        condition,
        operation: if load {
            CoprocessorOp::Load
        } else {
            CoprocessorOp::Store
        },
        kind,
    }))
}

/// `CDP`/`MCR`/`MRC` coprocessor instructions.
fn decode_coprocessor_register(word: u32) -> DecodeResult<ArmKind> {
    let condition = condition_of(word);
    let coprocessor = byte_field(word, 11, 8);
    if bits(word, 4, 4) == 0 {
        let kind = CoprocessorKind::DataOperation {
            coprocessor,
            opcode1: byte_field(word, 23, 21),
            opcode2: byte_field(word, 7, 5),
            destination: byte_field(word, 15, 12),
            source: byte_field(word, 19, 16),
            operand: byte_field(word, 3, 0),
        };
        return Ok(ArmKind::Coprocessor(ArmCoprocessor {
            condition,
            operation: CoprocessorOp::DataOperation,
            kind,
        }));
    }
    let target = register_field(word, 15);
    let load = bits(word, 20, 20) != 0;
    if !load && target.is_pc() {
        return Err(undefined(word));
    }
    let kind = CoprocessorKind::Register {
        coprocessor,
        load,
        opcode1: byte_field(word, 23, 21),
        opcode2: byte_field(word, 7, 5),
        target,
        source: byte_field(word, 19, 16),
        operand: byte_field(word, 3, 0),
    };
    Ok(ArmKind::Coprocessor(ArmCoprocessor {
        condition,
        operation: if load {
            CoprocessorOp::CoprocessorToRegister
        } else {
            CoprocessorOp::RegisterToCoprocessor
        },
        kind,
    }))
}

/// Unconditional instruction space (`cond == 0b1111`).
fn decode_unconditional(word: u32) -> DecodeResult<ArmKind> {
    // `bit 27 == 0` selects the memory hints and miscellaneous instructions of
    // the unconditional space (`CPS`, `SETEND`, `PLD`, `CLREX`).
    if bits(word, 27, 27) == 0 {
        return decode_hint_space(word);
    }
    let operation = byte_field(word, 27, 20);
    // `BLX` immediate occupies the `101xxxxx` prefix.
    if operation & 0xE0 == 0xA0 {
        return decode_blx_immediate(word);
    }
    // `SRS` (`100xx1x0`) and `RFE` (`100xx0x1`) share the `100xxxxx` prefix.
    if operation & 0xE0 == 0x80 {
        return match operation & 0x05 {
            0x04 => decode_store_return_state(word),
            0x01 => decode_return_from_exception(word),
            _ => Err(undefined(word)),
        };
    }
    // Unconditional coprocessor instructions; `cp10`/`cp11` are UNDEFINED here.
    let coprocessor = byte_field(word, 11, 8);
    if coprocessor & 0x0E == 0x0A {
        return Err(undefined(word));
    }
    // `STC2`/`LDC2`/`MCRR2`/`MRRC2` occupy `110xxxxx`; the register forms
    // (`CDP2`/`MCR2`/`MRC2`) occupy `1110xxxx`. The `1111xxxx` prefix has no
    // unconditional encoding in this space and is UNDEFINED.
    if operation & 0xE0 == 0xC0 {
        return decode_coprocessor_memory(word);
    }
    if bits(word, 27, 24) == 0b1110 {
        return decode_coprocessor_register(word);
    }
    Err(undefined(word))
}

/// `SRS`: store return state.
fn decode_store_return_state(word: u32) -> DecodeResult<ArmKind> {
    // The fixed footprint is `1101 0000 0000 0101 0` in `bits 19:5`.
    if bits(word, 19, 16) != 0b1101 || bits(word, 15, 12) != 0 || bits(word, 11, 5) != 0b010_1000 {
        return Err(undefined(word));
    }
    Ok(ArmKind::Misc(ArmMisc {
        condition: Condition::Nv,
        operation: MiscOp::StoreReturnState {
            writeback: bits(word, 21, 21) != 0,
            increment: bits(word, 23, 23) != 0,
            word_higher: bits(word, 24, 24) == bits(word, 23, 23),
            mode: byte_field(word, 4, 0),
        },
    }))
}

/// `RFE`: return from exception.
fn decode_return_from_exception(word: u32) -> DecodeResult<ArmKind> {
    let base = register_field(word, 19);
    if base.is_pc() || (word & 0x0A00) != 0x0A00 {
        return Err(undefined(word));
    }
    Ok(ArmKind::Misc(ArmMisc {
        condition: Condition::Nv,
        operation: MiscOp::ReturnFromException {
            writeback: bits(word, 21, 21) != 0,
            increment: bits(word, 23, 23) != 0,
            word_higher: bits(word, 24, 24) == bits(word, 23, 23),
        },
    }))
}

/// Hints, `CPS`, `SETEND`, `PLD` and `CLREX` of the unconditional space.
fn decode_hint_space(word: u32) -> DecodeResult<ArmKind> {
    let condition = Condition::Nv;
    // `CPS`.
    if (word & 0x0FF1_FE20) == 0x0100_0000 {
        let imod = byte_field(word, 19, 18);
        let change_mode = bits(word, 17, 17) != 0;
        let affect_a = bits(word, 8, 8) != 0;
        let affect_i = bits(word, 7, 7) != 0;
        let affect_f = bits(word, 6, 6) != 0;
        let mode = byte_field(word, 4, 0);
        if bits(word, 5, 5) != 0 || bits(word, 16, 16) != 0 || bits(word, 15, 9) != 0 {
            return Err(undefined(word));
        }
        if change_mode && (!affect_a && !affect_i && !affect_f) && imod == 0b00 {
            return Ok(ArmKind::Misc(ArmMisc {
                condition,
                operation: MiscOp::ChangeProcessorState {
                    enable: false,
                    disable: false,
                    change_mode: true,
                    affect_a,
                    affect_i,
                    affect_f,
                    mode,
                },
            }));
        }
        if imod == 0b10 || imod == 0b11 {
            if !affect_a && !affect_i && !affect_f {
                return Err(undefined(word));
            }
            if mode != 0 && !change_mode {
                return Err(undefined(word));
            }
            return Ok(ArmKind::Misc(ArmMisc {
                condition,
                operation: MiscOp::ChangeProcessorState {
                    enable: imod == 0b10,
                    disable: imod == 0b11,
                    change_mode,
                    affect_a,
                    affect_i,
                    affect_f,
                    mode,
                },
            }));
        }
        return Err(undefined(word));
    }
    // `SETEND`.
    if (word & 0xFFFF_FDFF) == 0xF101_0000 && (word & 0xF000_0000) == 0xF000_0000 {
        return Ok(ArmKind::Misc(ArmMisc {
            condition,
            operation: MiscOp::SetEndianness {
                big_endian: bits(word, 9, 9) != 0,
            },
        }));
    }
    // `CLREX`: `cond 1111 0101 0111 1111 1111 0000 0001 1111`.
    if word == 0xF57F_F01F {
        return Ok(ArmKind::Barrier(ArmBarrier {
            condition,
            barrier: BarrierOp::ClearExclusive,
        }));
    }
    // `PLD` and `PLDW` are distinguished by the `R` bit in `bits 22:20`.
    let family = byte_field(word, 22, 20);
    if bits(word, 26, 24) == 0b101 && family == 0b101 {
        return decode_preload(word);
    }
    if bits(word, 26, 24) == 0b111 && family == 0b101 {
        return decode_preload(word);
    }
    Err(undefined(word))
}

/// `PLD` (preload data); `PLDW` and `PLI` are rejected.
fn decode_preload(word: u32) -> DecodeResult<ArmKind> {
    let base = register_field(word, 19);
    let add = bits(word, 23, 23) != 0;
    let literal = base.is_pc();
    let register_form = bits(word, 25, 25) != 0;
    // Both forms fix `bits 15:12` to `1111`; the register form also fixes
    // `bit 4` to `0`.
    if bits(word, 15, 12) != 0b1111 || (register_form && bits(word, 4, 4) != 0) {
        return Err(undefined(word));
    }
    let offset = if register_form {
        Offset::Register(ShiftedRegister {
            reg: register_field(word, 3),
            shift: Some(immediate_shift(
                shift_type(bits(word, 6, 5)),
                byte_field(word, 11, 7),
            )),
        })
    } else {
        Offset::Immediate(bits(word, 11, 0))
    };
    let operand = match offset {
        Offset::Register(shifted) => shifted.reg.index(),
        Offset::Immediate(_) => 16,
    };
    if operand == 15 || (literal && register_form) {
        return Err(undefined(word));
    }
    Ok(ArmKind::Misc(ArmMisc {
        condition: Condition::Nv,
        operation: MiscOp::PreloadData {
            intent_to_write: false,
            addressing: addressing(
                base,
                offset,
                add,
                bits(word, 24, 24) != 0,
                bits(word, 21, 21) != 0,
            ),
        },
    }))
}
#[cfg(test)]
#[allow(clippy::panic)]
mod tests {
    use super::*;
    use crate::ir::{DecodeError, InstructionSet, Register as R};

    /// Decodes and unwraps the instruction, panicking with the raw encoding.
    fn arm(word: u32) -> ArmInstruction {
        match decode(word) {
            Ok(instruction) => instruction,
            Err(error) => panic!("0x{word:08X} rejected: {error}"),
        }
    }

    /// Asserts that the encoding is rejected.
    fn reject(word: u32) {
        assert_eq!(
            decode(word),
            Err(DecodeError::Undefined {
                set: InstructionSet::Arm,
                raw: word,
            }),
            "0x{word:08X} must be undefined"
        );
    }

    #[test]
    fn decodes_bitwise_operations() {
        let instruction = arm(0xE001_0002);
        assert_eq!(instruction.raw(), 0xE001_0002);
        match instruction.kind {
            ArmKind::DataProcessing(data) => {
                assert_eq!(data.operation, AluOp::And);
                assert!(!data.set_flags);
                assert_eq!(data.destination, R::R0);
                assert_eq!(data.first, R::R1);
                assert_eq!(
                    data.second,
                    Operand2::Register(ShiftedRegister {
                        reg: R::R2,
                        shift: None,
                    })
                );
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn decodes_register_and_shifted_register_forms() {
        assert!(matches!(
            arm(0xE001_0182).kind,
            ArmKind::DataProcessing(ref data) if data.second == Operand2::Register(ShiftedRegister {
                reg: R::R2,
                shift: Some(Shift::Immediate {
                    kind: ShiftType::Lsl,
                    amount: 3
                }),
            })
        ));
        assert!(matches!(
            arm(0xE1A0_0271).kind,
            ArmKind::DataProcessing(ref data)
                if data.operation == AluOp::Mov
                    && data.second == Operand2::Register(ShiftedRegister {
                        reg: R::R1,
                        shift: Some(Shift::Register {
                            kind: ShiftType::Ror,
                            reg: R::R2
                        }),
                    })
        ));
        assert!(matches!(
            arm(0xE1A0_0061).kind,
            ArmKind::DataProcessing(ref data)
                if data.second == Operand2::Register(ShiftedRegister {
                    reg: R::R1,
                    shift: Some(Shift::Rrx),
                })
        ));
        assert!(matches!(
            arm(0xE1A0_0221).kind,
            ArmKind::DataProcessing(ref data)
                if data.second == Operand2::Register(ShiftedRegister {
                    reg: R::R1,
                    shift: Some(Shift::Immediate {
                        kind: ShiftType::Lsr,
                        amount: 4
                    }),
                })
        ));
        assert!(matches!(
            arm(0xE1A0_0241).kind,
            ArmKind::DataProcessing(ref data)
                if data.second == Operand2::Register(ShiftedRegister {
                    reg: R::R1,
                    shift: Some(Shift::Immediate {
                        kind: ShiftType::Asr,
                        amount: 4
                    }),
                })
        ));
        assert!(matches!(
            arm(0xE1A0_0261).kind,
            ArmKind::DataProcessing(ref data)
                if data.second == Operand2::Register(ShiftedRegister {
                    reg: R::R1,
                    shift: Some(Shift::Immediate {
                        kind: ShiftType::Ror,
                        amount: 4
                    }),
                })
        ));
    }

    #[test]
    fn expands_modified_immediates() {
        assert!(matches!(
            arm(0xE3A0_00FF).kind,
            ArmKind::DataProcessing(ref data) if data.second == Operand2::Immediate(0xFF)
        ));
        // `imm12 == 0x12F` is `0x2F` rotated right by two bits.
        assert!(matches!(
            arm(0xE3A0_012F).kind,
            ArmKind::DataProcessing(ref data) if data.second == Operand2::Immediate(0xC000_000B)
        ));
    }

    #[test]
    fn decodes_tests_and_compares() {
        assert!(matches!(
            arm(0xE351_0000).kind,
            ArmKind::DataProcessing(ref data)
                if data.operation == AluOp::Cmp && data.set_flags && data.destination == R::R0
        ));
        assert!(matches!(
            arm(0xE111_0002).kind,
            ArmKind::DataProcessing(ref data) if data.operation == AluOp::Tst
        ));
        assert!(matches!(
            arm(0xE131_0002).kind,
            ArmKind::DataProcessing(ref data) if data.operation == AluOp::Teq
        ));
        assert!(matches!(
            arm(0xE171_0002).kind,
            ArmKind::DataProcessing(ref data) if data.operation == AluOp::Cmn
        ));
        // A non-zero destination field is not an encoding of a test.
        reject(0xE151_1000);
        // A test with `S == 0` belongs to the miscellaneous space.
        reject(0xE301_0000);
    }

    #[test]
    fn decodes_every_data_processing_operation() {
        let words: [(u32, AluOp); 16] = [
            (0xE001_0002, AluOp::And),
            (0xE021_0002, AluOp::Eor),
            (0xE041_0002, AluOp::Sub),
            (0xE261_0004, AluOp::Rsb),
            (0xE081_0002, AluOp::Add),
            (0xE0A1_0002, AluOp::Adc),
            (0xE0C1_0002, AluOp::Sbc),
            (0xE0E1_0002, AluOp::Rsc),
            (0xE111_0002, AluOp::Tst),
            (0xE131_0002, AluOp::Teq),
            (0xE351_0000, AluOp::Cmp),
            (0xE171_0002, AluOp::Cmn),
            (0xE181_0002, AluOp::Orr),
            (0xE1A0_0001, AluOp::Mov),
            (0xE1C1_0002, AluOp::Bic),
            (0xE1E0_0001, AluOp::Mvn),
        ];
        for (word, operation) in words {
            match arm(word).kind {
                ArmKind::DataProcessing(data) => assert_eq!(data.operation, operation),
                other => panic!("0x{word:08X}: unexpected {other:?}"),
            }
        }
    }

    #[test]
    fn rejects_movew_and_movt() {
        reject(0xE300_0000);
        reject(0xE340_0000);
    }

    #[test]
    fn decodes_word_and_byte_transfers() {
        match arm(0xE591_0004).kind {
            ArmKind::LoadStore(load) => {
                assert!(load.load && !load.byte && !load.literal && !load.unprivileged);
                assert_eq!(load.target, R::R0);
                assert_eq!(load.addressing.base, R::R1);
                assert_eq!(load.addressing.offset, Offset::Immediate(4));
                assert!(load.addressing.add);
                assert!(load.addressing.pre_indexed);
                assert!(!load.addressing.writeback);
            }
            other => panic!("unexpected {other:?}"),
        }
        match arm(0xE491_0004).kind {
            ArmKind::LoadStore(load) => {
                assert!(load.load && !load.addressing.pre_indexed);
                assert!(load.addressing.writeback);
            }
            other => panic!("unexpected {other:?}"),
        }
        match arm(0xE5B1_0004).kind {
            ArmKind::LoadStore(load) => {
                assert!(load.addressing.pre_indexed && load.addressing.writeback);
            }
            other => panic!("unexpected {other:?}"),
        }
        match arm(0xE711_0102).kind {
            ArmKind::LoadStore(load) => {
                assert_eq!(
                    load.addressing.offset,
                    Offset::Register(ShiftedRegister {
                        reg: R::R2,
                        shift: Some(Shift::Immediate {
                            kind: ShiftType::Lsl,
                            amount: 2
                        }),
                    })
                );
                assert!(!load.addressing.add);
            }
            other => panic!("unexpected {other:?}"),
        }
        match arm(0xE711_0002).kind {
            ArmKind::LoadStore(load) => assert!(!load.addressing.add),
            other => panic!("unexpected {other:?}"),
        }
        match arm(0xE4B1_0004).kind {
            ArmKind::LoadStore(load) => {
                assert!(load.unprivileged);
                assert!(!load.addressing.pre_indexed);
                assert!(!load.addressing.writeback);
            }
            other => panic!("unexpected {other:?}"),
        }
        match arm(0xE59F_0004).kind {
            ArmKind::LoadStore(load) => {
                assert!(load.literal);
                assert_eq!(load.addressing.base, R::PC);
            }
            other => panic!("unexpected {other:?}"),
        }
        assert!(matches!(
            arm(0xE5D1_0004).kind,
            ArmKind::LoadStore(ref load) if load.byte && load.load
        ));
        assert!(matches!(
            arm(0xE581_0004).kind,
            ArmKind::LoadStore(ref load) if !load.byte && !load.load
        ));
    }

    #[test]
    fn rejects_unprivileged_word_transfer_forms() {
        // `r13` and `r15` are not valid targets of a `T` form.
        reject(0xE4B1_D004);
        reject(0xE4B1_F004);
        // The base register cannot alias the target either.
        reject(0xE4B0_0004);
    }

    #[test]
    fn decodes_extra_load_store_forms() {
        assert!(matches!(
            arm(0xE1D1_00B4).kind,
            ArmKind::ExtraLoadStore(ref load)
                if load.operation == ExtraLoadStoreOp::LoadHalfword
                    && load.addressing.offset == Offset::Immediate(4)
        ));
        assert!(matches!(
            arm(0xE191_00B2).kind,
            ArmKind::ExtraLoadStore(ref load) if load.operation == ExtraLoadStoreOp::LoadHalfword
        ));
        assert!(matches!(
            arm(0xE1C1_00B4).kind,
            ArmKind::ExtraLoadStore(ref load)
                if load.operation == ExtraLoadStoreOp::StoreHalfword
        ));
        assert!(matches!(
            arm(0xE1D1_00D4).kind,
            ArmKind::ExtraLoadStore(ref load)
                if load.operation == ExtraLoadStoreOp::LoadSignedByte
        ));
        assert!(matches!(
            arm(0xE1D1_00F4).kind,
            ArmKind::ExtraLoadStore(ref load)
                if load.operation == ExtraLoadStoreOp::LoadSignedHalfword
        ));
        match arm(0xE182_00D3).kind {
            ArmKind::ExtraLoadStore(load) => {
                assert_eq!(load.operation, ExtraLoadStoreOp::LoadDual);
                assert_eq!(load.target, R::R0);
                assert_eq!(load.second, R::R1);
            }
            other => panic!("unexpected {other:?}"),
        }
        assert!(matches!(
            arm(0xE1C2_00F3).kind,
            ArmKind::ExtraLoadStore(ref load)
                if load.operation == ExtraLoadStoreOp::StoreDual && load.second == R::R1
        ));
    }

    #[test]
    fn rejects_unprivileged_extra_load_store() {
        // `LDRHT` and `LDRSBT` are ARMv6T2 only.
        reject(0xE0F1_00B4);
        reject(0xE0F1_00D4);
        // An odd first register of a pair, and `r14` as the first of a pair,
        // make the second register `r15`.
        reject(0xE1C2_10D3);
        reject(0xE1C2_E0D3);
    }

    #[test]
    fn decodes_synchronization_primitives() {
        assert!(matches!(
            arm(0xE191_0F9F).kind,
            ArmKind::Sync(ref sync) if sync.operation == SyncOp::LoadExclusive
        ));
        assert!(matches!(
            arm(0xE182_0F91).kind,
            ArmKind::Sync(ref sync)
                if sync.operation == SyncOp::StoreExclusive && sync.status == R::R0
        ));
        assert!(matches!(
            arm(0xE1B1_0F9F).kind,
            ArmKind::Sync(ref sync) if sync.operation == SyncOp::LoadExclusiveDual
        ));
        assert!(matches!(
            arm(0xE1D1_0F9F).kind,
            ArmKind::Sync(ref sync) if sync.operation == SyncOp::LoadExclusiveByte
        ));
        assert!(matches!(
            arm(0xE1F1_0F9F).kind,
            ArmKind::Sync(ref sync) if sync.operation == SyncOp::LoadExclusiveHalfword
        ));
        assert!(matches!(
            arm(0xE1A2_0F91).kind,
            ArmKind::Sync(ref sync) if sync.operation == SyncOp::StoreExclusiveDual
        ));
        assert!(matches!(
            arm(0xE102_0091).kind,
            ArmKind::Sync(ref sync) if sync.operation == SyncOp::Swap && sync.second == R::R1
        ));
        // A status register aliasing the base or the source is UNPREDICTABLE.
        reject(0xE181_1F91);
    }

    #[test]
    fn decodes_multiply_family() {
        assert!(matches!(
            arm(0xE000_0291).kind,
            ArmKind::Multiply(ref mul)
                if mul.operation == MultiplyOp::Mul && mul.accumulator == R::R0
        ));
        assert!(matches!(
            arm(0xE020_3291).kind,
            ArmKind::Multiply(ref mul)
                if mul.operation == MultiplyOp::Mla && mul.accumulator == R::R3
        ));
        assert!(matches!(
            arm(0xE040_1392).kind,
            ArmKind::Multiply(ref mul) if mul.operation == MultiplyOp::Umaal
        ));
        assert!(matches!(
            arm(0xE080_1392).kind,
            ArmKind::MultiplyLong(ref mul)
                if !mul.signed && !mul.accumulate && mul.high == R::R0 && mul.low == R::R1
        ));
        assert!(matches!(
            arm(0xE0A0_1392).kind,
            ArmKind::MultiplyLong(ref mul) if !mul.signed && mul.accumulate
        ));
        assert!(matches!(
            arm(0xE0C0_1392).kind,
            ArmKind::MultiplyLong(ref mul) if mul.signed && !mul.accumulate
        ));
        assert!(matches!(
            arm(0xE0E0_1392).kind,
            ArmKind::MultiplyLong(ref mul) if mul.signed && mul.accumulate
        ));
        // `RdHi == RdLo` is UNPREDICTABLE on every long multiply.
        reject(0xE081_1392);
    }

    #[test]
    fn rejects_multiply_and_subtract() {
        reject(0xE060_3291);
    }

    #[test]
    fn decodes_halfword_multiplies() {
        assert!(matches!(
            arm(0xE100_3281).kind,
            ArmKind::HalfwordMultiply(ref mul)
                if matches!(mul.operation, HalfwordMultiplyOp::Smla { .. })
                    && mul.accumulator == R::R3
        ));
        assert!(matches!(
            arm(0xE140_1382).kind,
            ArmKind::HalfwordMultiply(ref mul)
                if matches!(mul.operation, HalfwordMultiplyOp::Smlal { .. })
        ));
        assert!(matches!(
            arm(0xE120_3281).kind,
            ArmKind::HalfwordMultiply(ref mul)
                if matches!(mul.operation, HalfwordMultiplyOp::Smlaw { .. })
        ));
        assert!(matches!(
            arm(0xE120_02A1).kind,
            ArmKind::HalfwordMultiply(ref mul)
                if matches!(mul.operation, HalfwordMultiplyOp::Smulw { .. })
                    && mul.accumulator == R::R0
        ));
        // `SMULBB` occupies its own `op1 == 0b011` encoding.
        assert!(matches!(
            arm(0xE160_0281).kind,
            ArmKind::HalfwordMultiply(ref mul)
                if matches!(mul.operation, HalfwordMultiplyOp::Smul { .. })
        ));
    }

    #[test]
    fn decodes_saturating_arithmetic() {
        for (word, operation) in [
            (0xE102_0051, SaturatingOp::Add),
            (0xE122_0051, SaturatingOp::Sub),
            (0xE142_0051, SaturatingOp::DoubleAdd),
            (0xE162_0051, SaturatingOp::DoubleSub),
        ] {
            match arm(word).kind {
                ArmKind::Saturating(sat) => assert_eq!(sat.operation, operation),
                other => panic!("0x{word:08X}: unexpected {other:?}"),
            }
        }
    }

    #[test]
    fn decodes_parallel_arithmetic() {
        let signed: [(u32, ParallelOp); 12] = [
            (0xE611_0F12, ParallelOp::SAdd16),
            (0xE611_0F32, ParallelOp::SAsx),
            (0xE611_0F52, ParallelOp::SSax),
            (0xE611_0F72, ParallelOp::SSub16),
            (0xE611_0F92, ParallelOp::SAdd8),
            (0xE611_0FF2, ParallelOp::SSub8),
            (0xE621_0F12, ParallelOp::QAdd16),
            (0xE621_0F32, ParallelOp::QAsx),
            (0xE621_0F72, ParallelOp::QSub16),
            (0xE631_0F12, ParallelOp::ShAdd16),
            (0xE631_0F92, ParallelOp::ShAdd8),
            (0xE631_0FF2, ParallelOp::ShSub8),
        ];
        let unsigned: [(u32, ParallelOp); 6] = [
            (0xE651_0F12, ParallelOp::UAdd16),
            (0xE651_0F32, ParallelOp::UAsx),
            (0xE651_0F52, ParallelOp::USax),
            (0xE651_0F72, ParallelOp::USub16),
            (0xE651_0F92, ParallelOp::UAdd8),
            (0xE651_0FF2, ParallelOp::USub8),
        ];
        let saturating: [(u32, ParallelOp); 5] = [
            (0xE661_0F12, ParallelOp::UqAdd16),
            (0xE661_0F32, ParallelOp::UqAsx),
            (0xE661_0F52, ParallelOp::UqSax),
            (0xE661_0F72, ParallelOp::UqSub16),
            (0xE661_0F92, ParallelOp::UqAdd8),
        ];
        let halving: [(u32, ParallelOp); 5] = [
            (0xE671_0F12, ParallelOp::UhAdd16),
            (0xE671_0F32, ParallelOp::UhAsx),
            (0xE671_0F52, ParallelOp::UhSax),
            (0xE671_0F72, ParallelOp::UhSub16),
            (0xE671_0FF2, ParallelOp::UhSub8),
        ];
        for (word, operation) in signed
            .into_iter()
            .chain(unsigned)
            .chain(saturating)
            .chain(halving)
        {
            match arm(word).kind {
                ArmKind::Parallel(parallel) => assert_eq!(parallel.operation, operation),
                other => panic!("0x{word:08X}: unexpected {other:?}"),
            }
        }
    }

    #[test]
    #[allow(clippy::too_many_lines)]
    fn decodes_media_packing_instructions() {
        assert!(matches!(
            arm(0xE6BF_0F31).kind,
            ArmKind::Media(ref media) if media.operation == MediaOp::Rev
        ));
        assert!(matches!(
            arm(0xE6BF_0FB1).kind,
            ArmKind::Media(ref media) if media.operation == MediaOp::Rev16
        ));
        assert!(matches!(
            arm(0xE6FF_0FB1).kind,
            ArmKind::Media(ref media) if media.operation == MediaOp::Revsh
        ));
        assert!(matches!(
            arm(0xE6AF_0F71).kind,
            ArmKind::Media(ref media)
                if media.operation == MediaOp::Extend {
                    signed: true,
                    halfword: false,
                    dual: false
                } && media.base == R::PC
        ));
        assert!(matches!(
            arm(0xE6BF_0F71).kind,
            ArmKind::Media(ref media)
                if media.operation == MediaOp::Extend {
                    signed: true,
                    halfword: true,
                    dual: false
                }
        ));
        assert!(matches!(
            arm(0xE6EF_0F71).kind,
            ArmKind::Media(ref media)
                if media.operation == MediaOp::Extend {
                    signed: false,
                    halfword: false,
                    dual: false
                }
        ));
        assert!(matches!(
            arm(0xE6A1_0072).kind,
            ArmKind::Media(ref media)
                if media.operation == MediaOp::ExtendAdd {
                    signed: true,
                    halfword: false,
                    dual: false
                } && media.base == R::R1
        ));
        assert!(matches!(
            arm(0xE6B1_0072).kind,
            ArmKind::Media(ref media)
                if media.operation == MediaOp::ExtendAdd {
                    signed: true,
                    halfword: true,
                    dual: false
                }
        ));
        assert!(matches!(
            arm(0xE6F1_0072).kind,
            ArmKind::Media(ref media)
                if media.operation == MediaOp::ExtendAdd {
                    signed: false,
                    halfword: true,
                    dual: false
                }
        ));
        assert!(matches!(
            arm(0xE681_0072).kind,
            ArmKind::Media(ref media)
                if media.operation == MediaOp::ExtendAdd {
                    signed: true,
                    halfword: false,
                    dual: true
                }
        ));
        assert!(matches!(
            arm(0xE681_0FB2).kind,
            ArmKind::Media(ref media) if media.operation == MediaOp::Sel
        ));
        assert!(matches!(
            arm(0xE681_0012).kind,
            ArmKind::Media(ref media) if media.operation == MediaOp::Pkh && !media.top_bottom
        ));
        match arm(0xE6A0_0011).kind {
            ArmKind::Media(media) => {
                assert_eq!(media.operation, MediaOp::Ssat);
                assert_eq!(media.bound, 1);
            }
            other => panic!("unexpected {other:?}"),
        }
        assert!(matches!(
            arm(0xE6A0_0F31).kind,
            ArmKind::Media(ref media)
                if media.operation == MediaOp::Ssat16 && media.bound == 1
        ));
        assert!(matches!(
            arm(0xE6E0_0011).kind,
            ArmKind::Media(ref media) if media.operation == MediaOp::Usat
        ));
        assert!(matches!(
            arm(0xE6E0_0F31).kind,
            ArmKind::Media(ref media)
                if media.operation == MediaOp::Usat16 && media.bound == 1
        ));
    }

    #[test]
    fn decodes_dual_signed_multiplies() {
        assert!(matches!(
            arm(0xE703_3112).kind,
            ArmKind::SignedMultiply(ref mul) if mul.operation == SignedMultiplyOp::Smlad
        ));
        assert!(matches!(
            arm(0xE700_F211).kind,
            ArmKind::SignedMultiply(ref mul) if mul.operation == SignedMultiplyOp::Smuad
        ));
        match arm(0xE750_32D1).kind {
            ArmKind::SignedMultiply(mul) => {
                assert_eq!(mul.operation, SignedMultiplyOp::Smmls);
                assert_eq!(mul.accumulator, R::R3);
            }
            other => panic!("unexpected {other:?}"),
        }
        match arm(0xE740_1112).kind {
            ArmKind::SignedMultiply(mul) => {
                assert_eq!(mul.operation, SignedMultiplyOp::Smlald);
                assert_eq!(mul.destination, R::R0);
                assert_eq!(mul.second, R::R1);
            }
            other => panic!("unexpected {other:?}"),
        }
        assert!(matches!(
            arm(0xE750_3211).kind,
            ArmKind::SignedMultiply(ref mul) if mul.operation == SignedMultiplyOp::Smmla
        ));
        assert!(matches!(
            arm(0xE750_F211).kind,
            ArmKind::SignedMultiply(ref mul) if mul.operation == SignedMultiplyOp::Smmul
        ));
    }

    #[test]
    fn rejects_armv6t2_and_v7_media_instructions() {
        // `RBIT`.
        reject(0xE6FF_0F31);
        // `SDIV` and `UDIV`.
        reject(0xE710_0211);
        reject(0xE730_0211);
    }

    #[test]
    fn decodes_block_transfers() {
        match arm(0xE8B0_0006).kind {
            ArmKind::BlockTransfer(block) => {
                assert_eq!(block.operation, BlockOp::Load);
                assert_eq!(block.mode, BlockMode::IncrementAfter);
                assert_eq!(block.base, R::R0);
                assert_eq!(block.registers, 0b110);
                assert!(block.writeback);
                assert!(!block.user_registers);
                assert!(!block.exception_return);
            }
            other => panic!("unexpected {other:?}"),
        }
        match arm(0xE92D_4010).kind {
            ArmKind::BlockTransfer(block) => {
                assert_eq!(block.operation, BlockOp::Store);
                assert_eq!(block.mode, BlockMode::DecrementBefore);
                assert_eq!(block.base, R::SP);
                assert_eq!(block.registers, 0x4010);
                assert!(block.writeback);
            }
            other => panic!("unexpected {other:?}"),
        }
        assert!(matches!(
            arm(0xE8D0_0006).kind,
            ArmKind::BlockTransfer(ref block) if block.user_registers
        ));
        assert!(matches!(
            arm(0xE8DD_8006).kind,
            ArmKind::BlockTransfer(ref block) if block.exception_return
        ));
        // An empty register list is UNPREDICTABLE, as is `r15` as the base.
        reject(0xE8B0_0000);
        reject(0xE8BF_0006);
    }

    #[test]
    fn accepts_block_transfer_with_base_in_list_on_armv6() {
        // `ARMv6K` defines a block transfer whose base register is also in the
        // list: the value left in the base register is `UNKNOWN`, but the
        // encoding is only `UNPREDICTABLE` from `ARMv7` on.
        match arm(0xE930_0001).kind {
            ArmKind::BlockTransfer(block) => {
                assert_eq!(block.mode, BlockMode::DecrementBefore);
                assert!(block.writeback);
                assert_eq!(block.base, R::R0);
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn decodes_branches() {
        match arm(0x1AFF_FFFE).kind {
            ArmKind::Branch(branch) => {
                assert_eq!(branch.condition, Condition::Ne);
                assert!(!branch.link);
                assert!(!branch.exchange);
                assert_eq!(branch.offset, -8);
            }
            other => panic!("unexpected {other:?}"),
        }
        assert!(matches!(
            arm(0xEB00_0001).kind,
            ArmKind::Branch(ref branch) if branch.link && branch.condition == Condition::Al
        ));
        match arm(0xFA00_0100).kind {
            ArmKind::Branch(branch) => {
                assert_eq!(branch.condition, Condition::Nv);
                assert!(branch.link && branch.exchange);
                assert_eq!(branch.offset, 0x400);
            }
            other => panic!("unexpected {other:?}"),
        }
        // `B` with the always condition is the normal unconditional branch.
        match arm(0xEAFF_FFFE).kind {
            ArmKind::Branch(branch) => {
                assert_eq!(branch.condition, Condition::Al);
                assert!(!branch.link && !branch.exchange);
                assert_eq!(branch.offset, -8);
            }
            other => panic!("unexpected {other:?}"),
        }
        // `BLX` with `H == 1` is UNDEFINED in ARM state.
        reject(0xFB00_0100);
    }

    #[test]
    fn decodes_supervisor_call() {
        assert!(matches!(
            arm(0xEF12_3456).kind,
            ArmKind::Misc(ref misc)
                if matches!(misc.operation, MiscOp::SupervisorCall { immediate: 0x0012_3456 })
        ));
    }

    #[test]
    fn decodes_coprocessor_instructions() {
        match arm(0xEE01_0F10).kind {
            ArmKind::Coprocessor(cop) => {
                assert_eq!(cop.operation, CoprocessorOp::RegisterToCoprocessor);
                match cop.kind {
                    CoprocessorKind::Register {
                        coprocessor,
                        load,
                        source,
                        target,
                        ..
                    } => {
                        assert_eq!(coprocessor, 15);
                        assert!(!load);
                        assert_eq!(source, 1);
                        assert_eq!(target, R::R0);
                    }
                    other => panic!("unexpected {other:?}"),
                }
            }
            other => panic!("unexpected {other:?}"),
        }
        match arm(0xEE11_0F10).kind {
            ArmKind::Coprocessor(cop) => {
                assert_eq!(cop.operation, CoprocessorOp::CoprocessorToRegister);
                match cop.kind {
                    CoprocessorKind::Register { load, .. } => assert!(load),
                    other => panic!("unexpected {other:?}"),
                }
            }
            other => panic!("unexpected {other:?}"),
        }
        match arm(0xEE00_0F00).kind {
            ArmKind::Coprocessor(cop) => {
                assert_eq!(cop.operation, CoprocessorOp::DataOperation);
                match cop.kind {
                    CoprocessorKind::DataOperation { coprocessor, .. } => {
                        assert_eq!(coprocessor, 15);
                    }
                    other => panic!("unexpected {other:?}"),
                }
            }
            other => panic!("unexpected {other:?}"),
        }
        match arm(0xEC91_0F04).kind {
            ArmKind::Coprocessor(cop) => {
                assert_eq!(cop.operation, CoprocessorOp::Load);
                match cop.kind {
                    CoprocessorKind::Memory { addressing, .. } => {
                        assert_eq!(addressing.base, R::R1);
                        assert_eq!(addressing.offset, Offset::Immediate(16));
                        assert!(!addressing.pre_indexed);
                        assert!(addressing.writeback);
                    }
                    other => panic!("unexpected {other:?}"),
                }
            }
            other => panic!("unexpected {other:?}"),
        }
        match arm(0xEC41_0F00).kind {
            ArmKind::Coprocessor(cop) => {
                assert_eq!(cop.operation, CoprocessorOp::PairToCoprocessor);
                match cop.kind {
                    CoprocessorKind::Pair { target, second, .. } => {
                        assert_eq!(target, R::R0);
                        assert_eq!(second, R::R1);
                    }
                    other => panic!("unexpected {other:?}"),
                }
            }
            other => panic!("unexpected {other:?}"),
        }
        assert!(matches!(
            arm(0xEC51_0F00).kind,
            ArmKind::Coprocessor(ref cop) if cop.operation == CoprocessorOp::PairToRegister
        ));
        // `MCR` cannot use `r15`.
        reject(0xEE01_FF10);
    }

    #[test]
    fn decodes_status_register_access() {
        assert!(matches!(
            arm(0xE10F_0000).kind,
            ArmKind::Status(ref status)
                if status.operation == StatusOp::MoveFrom && !status.spsr && status.target == R::R0
        ));
        assert!(matches!(
            arm(0xE14F_0000).kind,
            ArmKind::Status(ref status) if status.spsr
        ));
        match arm(0xE128_F000).kind {
            ArmKind::Status(status) => {
                assert_eq!(status.operation, StatusOp::MoveRegister);
                assert_eq!(status.source, R::R0);
                assert!(status.write_nzcvq && !status.write_ge);
            }
            other => panic!("unexpected {other:?}"),
        }
        match arm(0xE328_F000).kind {
            ArmKind::Status(status) => {
                assert_eq!(status.operation, StatusOp::MoveImmediate);
                assert!(status.write_nzcvq && !status.write_ge);
            }
            other => panic!("unexpected {other:?}"),
        }
        // A zero mask field is not an encoding.
        reject(0xE320_F100);
        // System-level (banked) forms are outside the decoder scope.
        reject(0xE122_F000);
    }

    #[test]
    fn decodes_hints() {
        for (word, hint) in [
            (0xE320_F000, Hint::Nop),
            (0xE320_F001, Hint::Yield),
            (0xE320_F002, Hint::Wfe),
            (0xE320_F003, Hint::Wfi),
            (0xE320_F004, Hint::Sev),
        ] {
            match arm(word).kind {
                ArmKind::Hint(decoded) => assert_eq!(decoded.hint, hint),
                other => panic!("0x{word:08X}: unexpected {other:?}"),
            }
        }
        assert!(matches!(
            arm(0xE320_F0F0).kind,
            ArmKind::Hint(ref hint) if hint.hint == Hint::Debug { option: 0 }
        ));
        // Unallocated hints behave as NOP.
        assert!(matches!(
            arm(0xE320_F005).kind,
            ArmKind::Hint(ref hint) if hint.hint == Hint::Nop
        ));
    }

    #[test]
    fn decodes_barrier_and_setendianness() {
        assert!(matches!(
            arm(0xF57F_F01F).kind,
            ArmKind::Barrier(ref barrier) if barrier.barrier == BarrierOp::ClearExclusive
        ));
        assert!(matches!(
            arm(0xF101_0000).kind,
            ArmKind::Misc(ref misc)
                if matches!(misc.operation, MiscOp::SetEndianness { big_endian: false })
        ));
        assert!(matches!(
            arm(0xF101_0200).kind,
            ArmKind::Misc(ref misc)
                if matches!(misc.operation, MiscOp::SetEndianness { big_endian: true })
        ));
    }

    #[test]
    fn decodes_processor_state_instructions() {
        assert!(matches!(
            arm(0xF10C_0080).kind,
            ArmKind::Misc(ref misc)
                if matches!(misc.operation, MiscOp::ChangeProcessorState { .. })
        ));
        assert!(matches!(
            arm(0xF102_0010).kind,
            ArmKind::Misc(ref misc)
                if matches!(
                    misc.operation,
                    MiscOp::ChangeProcessorState {
                        change_mode: true,
                        mode: 16,
                        ..
                    }
                )
        ));
        // `CPS` with `imod == 0b01` is UNPREDICTABLE.
        reject(0xF104_0080);
    }

    #[test]
    fn decodes_preload_data() {
        match arm(0xF5D1_F004).kind {
            ArmKind::Misc(misc) => match misc.operation {
                MiscOp::PreloadData {
                    intent_to_write,
                    addressing,
                } => {
                    assert!(!intent_to_write);
                    assert_eq!(addressing.base, R::R1);
                    assert_eq!(addressing.offset, Offset::Immediate(4));
                }
                other => panic!("unexpected {other:?}"),
            },
            other => panic!("unexpected {other:?}"),
        }
        assert!(matches!(
            arm(0xF7D1_F002).kind,
            ArmKind::Misc(ref misc)
                if matches!(misc.operation, MiscOp::PreloadData { .. })
        ));
        // `PLDW` and `PLI` are not part of ARMv6K.
        reject(0xF591_F004);
        reject(0xF4D1_F004);
        // The fixed fields of the PLD encodings are mandatory.
        reject(0xF5D1_0004);
        reject(0xF751_0002);
    }

    #[test]
    fn decodes_exception_instructions() {
        match arm(0xF8BD_0A00).kind {
            ArmKind::Misc(misc) => match misc.operation {
                MiscOp::ReturnFromException {
                    writeback,
                    increment,
                    ..
                } => {
                    assert!(writeback);
                    assert!(increment);
                }
                other => panic!("unexpected {other:?}"),
            },
            other => panic!("unexpected {other:?}"),
        }
        match arm(0xF86D_0513).kind {
            ArmKind::Misc(misc) => match misc.operation {
                MiscOp::StoreReturnState { mode, .. } => assert_eq!(mode, 19),
                other => panic!("unexpected {other:?}"),
            },
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn decodes_branch_and_exchange_forms() {
        assert!(matches!(
            arm(0xE12F_FF1E).kind,
            ArmKind::Misc(ref misc) if misc.operation == MiscOp::BranchExchange
        ));
        assert!(matches!(
            arm(0xE12F_FF20).kind,
            ArmKind::Misc(ref misc) if misc.operation == MiscOp::BranchExchangeJazelle
        ));
        assert!(matches!(
            arm(0xE12F_FF30).kind,
            ArmKind::Misc(ref misc) if misc.operation == MiscOp::BranchLinkExchange
        ));
        assert!(matches!(
            arm(0xE16F_0F11).kind,
            ArmKind::Misc(ref misc) if misc.operation == MiscOp::CountLeadingZeroes
        ));
        assert!(matches!(
            arm(0xE120_0070).kind,
            ArmKind::Misc(ref misc) if misc.operation == MiscOp::Breakpoint
        ));
        // `r15` is not a valid target register.
        reject(0xE12F_FF1F);
        // `BKPT` must be unconditional.
        reject(0x1120_0070);
    }

    #[test]
    fn rejects_undefined_and_unpredictable_encodings() {
        // `r15` is not a valid block transfer base, and an empty list is
        // UNPREDICTABLE.
        reject(0xE89F_0006);
        // The unconditional coprocessor space rejects `cp10`/`cp11`.
        reject(0xFC10_0A00);
        // `SVC` is conditional in ARM state; the `1111` prefix is not an
        // unconditional encoding.
        reject(0xFFF0_0000);
        reject(0xFFF1_0F00);
    }

    #[test]
    fn keeps_the_raw_encoding_of_rejected_and_accepted_forms() {
        let accepted = arm(0xE3A0_00FF);
        assert_eq!(accepted.raw(), 0xE3A0_00FF);
        let rejected = decode(0xE4B1_D004).expect_err("LDRT form must be rejected");
        match rejected {
            DecodeError::Undefined { set, raw } => {
                assert_eq!(set, InstructionSet::Arm);
                assert_eq!(raw, 0xE4B1_D004);
            }
            other => panic!("unexpected {other:?}"),
        }
    }
}

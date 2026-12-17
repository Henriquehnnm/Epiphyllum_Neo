// SPDX-License-Identifier: MIT OR Apache-2.0

//! Instruction-set-independent decoder types.
//!
//! These types describe registers, conditions, shifts, operands and addressing
//! modes shared by the ARM and Thumb decoders. They carry no execution state.

use core::fmt;

/// Result type returned by the decoders.
pub type DecodeResult<T> = core::result::Result<T, DecodeError>;

/// ARM register index (`r0`–`r15`).
///
/// The value is always in the range `0..=15`; [`Register::new`] rejects larger
/// indices.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Register(u8);

impl Register {
    /// `r0`.
    pub const R0: Self = Self(0);
    /// `r1`.
    pub const R1: Self = Self(1);
    /// `r2`.
    pub const R2: Self = Self(2);
    /// `r3`.
    pub const R3: Self = Self(3);
    /// `r4`.
    pub const R4: Self = Self(4);
    /// `r5`.
    pub const R5: Self = Self(5);
    /// `r6`.
    pub const R6: Self = Self(6);
    /// `r7`.
    pub const R7: Self = Self(7);
    /// `r8`.
    pub const R8: Self = Self(8);
    /// `r9`.
    pub const R9: Self = Self(9);
    /// `r10`.
    pub const R10: Self = Self(10);
    /// `r11`.
    pub const R11: Self = Self(11);
    /// `r12`.
    pub const R12: Self = Self(12);
    /// Stack pointer (`r13`).
    pub const SP: Self = Self(13);
    /// Link register (`r14`).
    pub const LR: Self = Self(14);
    /// Program counter (`r15`).
    pub const PC: Self = Self(15);

    /// Creates a register from a four-bit index.
    #[must_use]
    pub const fn new(index: u8) -> Option<Self> {
        if index < 16 { Some(Self(index)) } else { None }
    }

    /// Creates a register from the low four bits of `index`.
    ///
    /// This is the infallible form used by decoders after they have masked the
    /// encoding field.
    #[must_use]
    pub const fn from_encoding(index: u8) -> Self {
        Self(index & 0x0F)
    }

    /// Returns the register index (`0..=15`).
    #[must_use]
    pub const fn index(self) -> u8 {
        self.0
    }

    /// Returns `true` for the program counter.
    #[must_use]
    pub const fn is_pc(self) -> bool {
        self.0 == Self::PC.0
    }

    /// Returns `true` for the stack pointer.
    #[must_use]
    pub const fn is_sp(self) -> bool {
        self.0 == Self::SP.0
    }

    /// Returns `true` for the link register.
    #[must_use]
    pub const fn is_lr(self) -> bool {
        self.0 == Self::LR.0
    }
}

impl fmt::Debug for Register {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "r{}", self.0)
    }
}

impl fmt::Display for Register {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "r{}", self.0)
    }
}

/// ARM condition code.
///
/// [`Condition::Nv`] is the encoding `0b1111`. On `ARMv6K` it selects the
/// unconditional instruction space rather than a "never" predicate; decoders
/// must interpret it before applying a normal conditional execution rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Condition {
    /// Equal (`Z == 1`).
    Eq,
    /// Not equal (`Z == 0`).
    Ne,
    /// Carry set / unsigned higher or same (`C == 1`).
    Cs,
    /// Carry clear / unsigned lower (`C == 0`).
    Cc,
    /// Minus / negative (`N == 1`).
    Mi,
    /// Plus / positive or zero (`N == 0`).
    Pl,
    /// Overflow set (`V == 1`).
    Vs,
    /// Overflow clear (`V == 0`).
    Vc,
    /// Unsigned higher (`C == 1 && Z == 0`).
    Hi,
    /// Unsigned lower or same (`C == 0 || Z == 1`).
    Ls,
    /// Signed greater than or equal (`N == V`).
    Ge,
    /// Signed less than (`N != V`).
    Lt,
    /// Signed greater than (`Z == 0 && N == V`).
    Gt,
    /// Signed less than or equal (`Z == 1 || N != V`).
    Le,
    /// Always execute.
    Al,
    /// Unconditional instruction space.
    Nv,
}

impl Condition {
    /// Decodes the four-bit condition field.
    #[must_use]
    pub const fn from_bits(bits: u8) -> Self {
        match bits & 0x0F {
            0x0 => Self::Eq,
            0x1 => Self::Ne,
            0x2 => Self::Cs,
            0x3 => Self::Cc,
            0x4 => Self::Mi,
            0x5 => Self::Pl,
            0x6 => Self::Vs,
            0x7 => Self::Vc,
            0x8 => Self::Hi,
            0x9 => Self::Ls,
            0xA => Self::Ge,
            0xB => Self::Lt,
            0xC => Self::Gt,
            0xD => Self::Le,
            0xE => Self::Al,
            _ => Self::Nv,
        }
    }

    /// Returns the four-bit condition field.
    #[must_use]
    pub const fn bits(self) -> u8 {
        match self {
            Self::Eq => 0x0,
            Self::Ne => 0x1,
            Self::Cs => 0x2,
            Self::Cc => 0x3,
            Self::Mi => 0x4,
            Self::Pl => 0x5,
            Self::Vs => 0x6,
            Self::Vc => 0x7,
            Self::Hi => 0x8,
            Self::Ls => 0x9,
            Self::Ge => 0xA,
            Self::Lt => 0xB,
            Self::Gt => 0xC,
            Self::Le => 0xD,
            Self::Al => 0xE,
            Self::Nv => 0xF,
        }
    }

    /// Returns `true` when the condition is always executed.
    #[must_use]
    pub const fn is_always(self) -> bool {
        matches!(self, Self::Al)
    }
}

/// Shift kind used by shifted-register operands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ShiftType {
    /// Logical shift left.
    Lsl,
    /// Logical shift right.
    Lsr,
    /// Arithmetic shift right.
    Asr,
    /// Rotate right.
    Ror,
}

/// Shift applied to a register operand.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Shift {
    /// Immediate shift amount.
    Immediate {
        /// Shift kind.
        kind: ShiftType,
        /// Shift amount; zero has the architecture-defined special meaning for
        /// `LSR`, `ASR` and `ROR`.
        amount: u8,
    },
    /// Register-specified shift amount.
    Register {
        /// Shift kind.
        kind: ShiftType,
        /// Register holding the shift amount.
        reg: Register,
    },
    /// Rotate right with extend (`ROR #0` encoding).
    Rrx,
}

/// A register optionally shifted by an immediate or a register.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ShiftedRegister {
    /// Source register.
    pub reg: Register,
    /// Optional shift.
    pub shift: Option<Shift>,
}

/// Second operand of a data-processing instruction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Operand2 {
    /// Immediate value, already rotated to its final 32-bit form.
    Immediate(u32),
    /// Shifted register.
    Register(ShiftedRegister),
}

/// Offset used by a load/store addressing mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Offset {
    /// Immediate offset in bytes.
    Immediate(u32),
    /// Shifted register offset.
    Register(ShiftedRegister),
}

/// Addressing mode of a load/store instruction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Addressing {
    /// Base register.
    pub base: Register,
    /// Offset applied to the base.
    pub offset: Offset,
    /// `true` for addition, `false` for subtraction.
    pub add: bool,
    /// `true` for pre-indexed addressing, `false` for post-indexed.
    pub pre_indexed: bool,
    /// `true` when the base register is written back.
    pub writeback: bool,
}

/// Instruction set state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InstructionSet {
    /// 32-bit ARM state.
    Arm,
    /// 16-bit Thumb state.
    Thumb,
}

/// Size of a decoded instruction in memory.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InstructionSize {
    /// Two bytes (Thumb-1).
    Halfword,
    /// Four bytes (ARM or the Thumb `BL`/`BLX` pair).
    Word,
}

impl InstructionSize {
    /// Returns the size in bytes.
    #[must_use]
    pub const fn bytes(self) -> u32 {
        match self {
            Self::Halfword => 2,
            Self::Word => 4,
        }
    }
}

/// Deterministic decoder failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum DecodeError {
    /// The encoding is undefined or unsupported by the `ARMv6K` decoder.
    Undefined {
        /// Instruction set of the rejected encoding.
        set: InstructionSet,
        /// Raw encoding; Thumb pairs are stored with the first halfword in the
        /// high 16 bits.
        raw: u32,
    },
    /// A multi-halfword Thumb instruction needs another halfword.
    Truncated {
        /// Instruction set of the truncated encoding.
        set: InstructionSet,
        /// Number of bytes required to complete the instruction.
        needed: InstructionSize,
    },
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Undefined { set, raw } => {
                write!(f, "undefined {set:?} encoding 0x{raw:08X}")
            }
            Self::Truncated { set, needed } => {
                write!(f, "truncated {set:?} encoding, needs {needed:?}")
            }
        }
    }
}

impl core::error::Error for DecodeError {}

#[cfg(test)]
mod tests {
    use super::{
        Addressing, Condition, DecodeError, InstructionSet, InstructionSize, Offset, Operand2,
        Register, Shift, ShiftType, ShiftedRegister,
    };

    #[test]
    fn rejects_out_of_range_registers() {
        assert_eq!(Register::new(15), Some(Register::PC));
        assert_eq!(Register::new(16), None);
        assert_eq!(Register::from_encoding(0x1F), Register::PC);
    }

    #[test]
    fn classifies_named_registers() {
        assert!(Register::SP.is_sp());
        assert!(Register::LR.is_lr());
        assert!(Register::PC.is_pc());
        assert!(!Register::R0.is_pc());
    }

    #[test]
    fn round_trips_conditions() {
        for bits in 0..=0x0F {
            let condition = Condition::from_bits(bits);
            assert_eq!(condition.bits(), bits);
        }
    }

    #[test]
    fn reports_always_and_unconditional_spaces() {
        assert!(Condition::Al.is_always());
        assert!(!Condition::Nv.is_always());
        assert_eq!(Condition::from_bits(0x0F), Condition::Nv);
    }

    #[test]
    fn reports_instruction_sizes() {
        assert_eq!(InstructionSize::Halfword.bytes(), 2);
        assert_eq!(InstructionSize::Word.bytes(), 4);
    }

    #[test]
    fn formats_register_as_architecture_name() {
        assert_eq!(Register::R0.to_string(), "r0");
        assert_eq!(format!("{:?}", Register::PC), "r15");
    }

    #[test]
    fn constructs_shared_operand_forms() {
        let shifted = ShiftedRegister {
            reg: Register::R1,
            shift: Some(Shift::Immediate {
                kind: ShiftType::Lsl,
                amount: 3,
            }),
        };
        let operand = Operand2::Register(shifted);
        assert_eq!(operand, Operand2::Register(shifted));

        let addressing = Addressing {
            base: Register::SP,
            offset: Offset::Immediate(8),
            add: true,
            pre_indexed: true,
            writeback: false,
        };
        assert_eq!(addressing.offset, Offset::Immediate(8));
    }

    #[test]
    fn formats_decode_errors() {
        let undefined = DecodeError::Undefined {
            set: InstructionSet::Arm,
            raw: 0xDEAD_BEEF,
        };
        assert!(undefined.to_string().contains("0xDEADBEEF"));

        let truncated = DecodeError::Truncated {
            set: InstructionSet::Thumb,
            needed: InstructionSize::Halfword,
        };
        assert!(truncated.to_string().contains("Thumb"));
    }
}

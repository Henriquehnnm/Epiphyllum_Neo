// SPDX-License-Identifier: MIT OR Apache-2.0

//! Thumb-state decoder for the `ARMv6K` instruction subset.
//!
//! The decoder classifies the 16-bit Thumb-1 instruction set used by the
//! Nintendo 3DS ARM11 `MPCore` and the pre-`ARMv6T2` 32-bit `BL`/`BLX`
//! immediate pair. It executes nothing: registers, memory, exceptions and
//! scheduling belong to later interpreter actions.
//!
//! # Accepted architecture level
//!
//! `ARMv6K` accepts the `ARMv6` Thumb-1 instruction set plus the `BL`/`BLX`
//! immediate pair that is the only 32-bit Thumb instruction before
//! `ARMv6T2`. The decoder covers:
//!
//! - immediate shifts (`LSL`, `LSR`, `ASR`), register shifts and the low
//!   register data-processing operations;
//! - low-register add/subtract (register, 3-bit and 8-bit immediate), move,
//!   compare and move-immediate;
//! - high-register `ADD`, `CMP`, `MOV`, `BX` and `BLX` (register), including
//!   the stack-pointer forms of high-register `ADD`;
//! - sign/zero extension and byte reversal (`SXTB`, `SXTH`, `UXTB`, `UXTH`,
//!   `REV`, `REV16`, `REVSH`);
//! - register-offset and immediate load/store of words, bytes and halfwords,
//!   signed byte/halfword loads, PC-relative literal load and SP-relative
//!   load/store;
//! - address generation (`ADR`, `ADD` from `SP`) and `SP` adjustment;
//! - `PUSH`/`POP`, `STMIA`/`LDMIA`, conditional and unconditional branches,
//!   `SVC`, `SETEND`, `CPS` and `BKPT`;
//! - the pre-`ARMv6T2` `BL`/`BLX` pair as one 32-bit instruction with the
//!   halfword order of the architecture.
//!
//! `ARMv6T2` and later encodings (general Thumb-2, `IT`, `CBZ`/`CBNZ`, hints
//! and the 32-bit instruction set) and `Jazelle` bytecode are rejected
//! deterministically, as are encodings that the architecture documents as
//! `UNDEFINED` or as structurally `UNPREDICTABLE` on `ARMv6K`.
//!
//! # Encoding conventions
//!
//! For a 16-bit instruction [`ThumbInstruction::raw`] holds the halfword in
//! its low 16 bits and [`ThumbInstruction::size`] is
//! [`InstructionSize::Halfword`]. For a 32-bit `BL`/`BLX` pair [`raw`] holds
//! the first halfword in bits 31:16 and the second halfword in bits 15:0, and
//! `size` is [`InstructionSize::Word`]. The same convention applies to
//! [`DecodeError::Undefined::raw`] and [`DecodeError::Truncated`] uses
//! `needed == InstructionSize::Halfword` for a first halfword that requires
//! its second halfword.
//!
//! [`decode`] and [`decode_pair`] are pure functions: no allocation, no
//! panic, no interior mutability and no third-party dependency.
//!
//! [`raw`]: ThumbInstruction::raw

// The `Thumb` prefix is deliberate: the crate decodes two instruction sets
// and the prefix keeps the ARM and Thumb types apart.
#![allow(clippy::module_name_repetitions)]

use crate::ir::{
    Addressing, Condition, DecodeError, DecodeResult, InstructionSet, InstructionSize, Offset,
    Operand2, Register, Shift, ShiftType, ShiftedRegister,
};

/// Decoded Thumb instruction.
///
/// The structure is `Copy` and allocation-free. [`raw`] preserves the exact
/// encoding; see the module documentation for the 16-bit and 32-bit ordering
/// convention.
///
/// [`raw`]: ThumbInstruction::raw
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThumbInstruction {
    /// Raw encoding: low 16 bits for a halfword instruction, or the first
    /// halfword in bits 31:16 and the second in bits 15:0 for a pair.
    pub raw: u32,
    /// Encoded size in memory (`Halfword` or `Word`).
    pub size: InstructionSize,
    /// Decoded instruction.
    pub kind: ThumbKind,
}

impl ThumbInstruction {
    /// Wraps a raw encoding in its decoded form.
    #[must_use]
    pub const fn new(raw: u32, size: InstructionSize, kind: ThumbKind) -> Self {
        Self { raw, size, kind }
    }

    /// Returns the raw encoding.
    #[must_use]
    pub const fn raw(&self) -> u32 {
        self.raw
    }

    /// Returns the instruction size in memory.
    #[must_use]
    pub const fn size(&self) -> InstructionSize {
        self.size
    }
}

/// Decoded Thumb instruction class.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThumbKind {
    /// Low-register data processing, moves, compares, add/subtract and
    /// immediate shifts (`LSL`/`LSR`/`ASR` are `Mov` with a shifted operand).
    DataProcessing(ThumbDataProcessing),
    /// `BX` or `BLX` (register).
    BranchExchange(ThumbBranchExchange),
    /// Single word, byte or halfword load/store.
    LoadStore(ThumbLoadStore),
    /// Sign or zero extension (`SXTB`, `SXTH`, `UXTB`, `UXTH`).
    Extend(ThumbExtend),
    /// Byte-reversal instruction (`REV`, `REV16`, `REVSH`).
    Reverse(ThumbReverse),
    /// PC- or SP-relative address generation and SP adjustment.
    Address(ThumbAddress),
    /// Multiple register transfer (`PUSH`, `POP`, `STMIA`, `LDMIA`).
    BlockTransfer(ThumbBlockTransfer),
    /// Conditional or unconditional branch.
    Branch(ThumbBranch),
    /// Pre-`ARMv6T2` 32-bit `BL`/`BLX` immediate pair.
    LongBranch(ThumbLongBranch),
    /// Supervisor call (`SVC`).
    SupervisorCall(ThumbSupervisorCall),
    /// `SETEND`.
    SetEndianness(ThumbSetEndianness),
    /// `CPS`.
    Cps(ThumbCps),
    /// `BKPT`.
    Breakpoint(ThumbBreakpoint),
}

/// Thumb data-processing operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ThumbDataOp {
    /// Bitwise `AND`.
    And,
    /// Bitwise exclusive `OR`.
    Eor,
    /// Logical shift left by the low byte of a register.
    Lsl,
    /// Logical shift right by the low byte of a register.
    Lsr,
    /// Arithmetic shift right by the low byte of a register.
    Asr,
    /// Add with carry.
    Adc,
    /// Subtract with carry.
    Sbc,
    /// Rotate right by the low byte of a register.
    Ror,
    /// Test bits (`TST`, flags only).
    Tst,
    /// Reverse subtract (`RSB Rd, Rm, #0`).
    Rsb,
    /// Compare (`CMP`, flags only).
    Cmp,
    /// Compare negative (`CMN`, flags only).
    Cmn,
    /// Bitwise `OR`.
    Orr,
    /// Multiply (`MULS Rdm, Rn, Rdm`).
    Mul,
    /// Bitwise bit clear.
    Bic,
    /// Bitwise `NOT`.
    Mvn,
    /// Add.
    Add,
    /// Subtract.
    Sub,
    /// Move (also carries the immediate-shift forms when `second` is a
    /// shifted register).
    Mov,
}

/// Thumb data-processing instruction.
///
/// The Thumb-1 encodings in this class always update the condition flags
/// when `set_flags` is `true`; the high-register `ADD` and `MOV` forms carry
/// `set_flags == false`, and high-register `CMP` carries `set_flags == true`.
///
/// Field conventions follow the ARM data-processing model:
///
/// - binary operations use `destination == first` for the in-place Thumb
///   forms and `second` as the register or immediate operand;
/// - tests and compares fix `destination` to `r0` and use `first` as the
///   tested register;
/// - `MOV`/`MVN` fix `first` to `r0`;
/// - `RSB` uses `second == Operand2::Immediate(0)`;
/// - `MUL` uses `destination == Rdm`, `first == Rn` and `second == Rdm`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThumbDataProcessing {
    /// Operation.
    pub operation: ThumbDataOp,
    /// `true` when the condition flags are updated.
    pub set_flags: bool,
    /// Destination register.
    pub destination: Register,
    /// First operand register.
    pub first: Register,
    /// Second operand.
    pub second: Operand2,
}

/// `BX`/`BLX` register branch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThumbBranchExchange {
    /// `true` for `BLX` (link and switch to ARM state).
    pub link: bool,
    /// Register holding the branch target and instruction-set bit.
    pub register: Register,
}

/// Single-register load/store operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ThumbLoadStoreOp {
    /// Store word (`STR`).
    StoreWord,
    /// Load word (`LDR`).
    LoadWord,
    /// Store halfword (`STRH`).
    StoreHalfword,
    /// Load halfword (`LDRH`).
    LoadHalfword,
    /// Store byte (`STRB`).
    StoreByte,
    /// Load byte with zero extension (`LDRB`).
    LoadByte,
    /// Load byte with sign extension (`LDRSB`).
    LoadSignedByte,
    /// Load halfword with sign extension (`LDRSH`).
    LoadSignedHalfword,
}

/// Thumb single-register load/store instruction.
///
/// The addressing mode always has `add == true`, `pre_indexed == true` and
/// `writeback == false`; the Thumb-1 single load/store encodings have no
/// writeback or negative-offset form. Literal loads use `base == r15` and
/// set `literal == true`; the interpreter applies the `Align(PC, 4)` rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThumbLoadStore {
    /// Transfer operation.
    pub operation: ThumbLoadStoreOp,
    /// Source or destination register (`Rt`).
    pub target: Register,
    /// Addressing mode.
    pub addressing: Addressing,
    /// `true` for the PC-relative literal form.
    pub literal: bool,
}

/// Thumb sign/zero extension instruction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThumbExtend {
    /// `true` for sign extension (`SXT*`), `false` for zero extension (`UXT*`).
    pub signed: bool,
    /// `true` to extend a halfword, `false` to extend a byte.
    pub halfword: bool,
    /// Source register (`Rm`).
    pub source: Register,
    /// Destination register (`Rd`).
    pub destination: Register,
}

/// Thumb byte-reversal operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ThumbReverseOp {
    /// `REV`: reverse the four bytes of the word.
    Reverse,
    /// `REV16`: reverse the bytes in each halfword.
    Reverse16,
    /// `REVSH`: reverse the bytes of the low halfword and sign-extend.
    ReverseSignedHalfword,
}

/// Thumb byte-reversal instruction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThumbReverse {
    /// Reversal operation.
    pub operation: ThumbReverseOp,
    /// Source register (`Rm`).
    pub source: Register,
    /// Destination register (`Rd`).
    pub destination: Register,
}

/// Thumb address-generation instruction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThumbAddress {
    /// `ADR Rd, <label>`: PC-relative address using `Align(PC, 4)`.
    PcRelative {
        /// Destination register.
        destination: Register,
        /// Positive offset in bytes (multiple of four).
        offset: u32,
    },
    /// `ADD Rd, SP, #<imm>`: add a positive offset to `SP`.
    SpRelative {
        /// Destination register.
        destination: Register,
        /// Positive offset in bytes (multiple of four).
        offset: u32,
    },
    /// `ADD SP, #<imm>` or `SUB SP, #<imm>`.
    AdjustSp {
        /// `true` for subtraction.
        subtract: bool,
        /// Offset in bytes (multiple of four).
        offset: u32,
    },
}

/// Thumb block-transfer operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ThumbBlockTransferOp {
    /// `STMIA`: store ascending from the base register with writeback.
    StoreMultiple,
    /// `LDMIA`: load ascending from the base register, writing back unless
    /// the base register is in the list.
    LoadMultiple,
    /// `PUSH`: decrement-before store through `SP` with writeback.
    Push,
    /// `POP`: increment-after load through `SP` with writeback.
    Pop,
}

/// Thumb block-transfer instruction.
///
/// `registers` is a normalized register mask in which bit `i` selects
/// `r<i>`. For `PUSH`/`POP` the base is `SP` and the mask may contain bit 14
/// (`lr`) or bit 15 (`pc`); for `STMIA`/`LDMIA` the mask only covers
/// `r0`–`r7`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThumbBlockTransfer {
    /// Block-transfer operation.
    pub operation: ThumbBlockTransferOp,
    /// Base register (`SP` for `PUSH`/`POP`, `Rn` for `STMIA`/`LDMIA`).
    pub base: Register,
    /// Normalized register list.
    pub registers: u16,
    /// `true` when the base register is written back.
    pub writeback: bool,
}

/// Thumb 16-bit branch instruction.
///
/// `offset` is a signed byte offset relative to the instruction's `PC`
/// value (the address of the branch plus four). The unconditional form uses
/// `condition == Condition::Al`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThumbBranch {
    /// Condition code (`Al` for the unconditional `B` encoding).
    pub condition: Condition,
    /// Signed byte offset relative to `PC`.
    pub offset: i32,
}

/// Thumb pre-`ARMv6T2` 32-bit `BL`/`BLX` pair.
///
/// Both forms link (`link == true`) and carry a signed byte offset in the
/// range of the 23-bit immediate. The interpreter computes the target from
/// the `PC` value of the first halfword:
///
/// - `BL` (`exchange == false`): `target = PC + offset`, `LR = PC | 1`;
/// - `BLX` (`exchange == true`): `target = Align(PC, 4) + offset`,
///   `LR = PC` (with ARM state selected).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThumbLongBranch {
    /// `true` when the link register is updated (both `BL` and `BLX`).
    pub link: bool,
    /// `true` for `BLX` (branch to ARM state), `false` for `BL`.
    pub exchange: bool,
    /// Signed byte offset relative to `PC` (or `Align(PC, 4)` for `BLX`).
    pub offset: i32,
}

/// Thumb supervisor call (`SVC`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThumbSupervisorCall {
    /// Zero-extended 8-bit immediate.
    pub immediate: u32,
}

/// Thumb `SETEND` instruction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThumbSetEndianness {
    /// `true` selects big endian; `false` selects little endian.
    pub big_endian: bool,
}

/// Thumb `CPS` instruction (`CPSIE`/`CPSID`).
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThumbCps {
    /// `true` when the selected interrupt masks are enabled (`im == 0`).
    pub enable: bool,
    /// `true` when the selected interrupt masks are disabled (`im == 1`).
    pub disable: bool,
    /// Affect the asynchronous abort mask (`A`).
    pub affect_a: bool,
    /// Affect the IRQ mask (`I`).
    pub affect_i: bool,
    /// Affect the FIQ mask (`F`).
    pub affect_f: bool,
}

/// Thumb `BKPT` instruction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThumbBreakpoint {
    /// 8-bit breakpoint immediate.
    pub immediate: u8,
}

/// Decodes one 16-bit Thumb instruction.
///
/// A first halfword of the pre-`ARMv6T2` `BL`/`BLX` pair (`11110_iiii...`)
/// returns [`DecodeError::Truncated`] with `needed == Halfword`; pass the two
/// halfwords to [`decode_pair`] instead. Orphan second halfwords (`11101...`
/// and `11111...`) and all reserved or unsupported encodings return
/// [`DecodeError::Undefined`] with the halfword in `raw`.
///
/// # Errors
///
/// Returns [`DecodeError::Truncated`] for the first halfword of a
/// `BL`/`BLX` pair, or [`DecodeError::Undefined`] for an undefined,
/// reserved, unsupported or structurally `UNPREDICTABLE` encoding.
pub fn decode(halfword: u16) -> DecodeResult<ThumbInstruction> {
    let h = u32::from(halfword);
    let prefix = bits(h, 15, 11);
    if prefix == 0b11110 {
        return Err(DecodeError::Truncated {
            set: InstructionSet::Thumb,
            needed: InstructionSize::Halfword,
        });
    }
    if matches!(prefix, 0b11101 | 0b11111) {
        return Err(undefined(h));
    }
    let kind = decode_16(h)?;
    Ok(ThumbInstruction {
        raw: h,
        size: InstructionSize::Halfword,
        kind,
    })
}

/// Decodes one pre-`ARMv6T2` 32-bit Thumb `BL`/`BLX` pair.
///
/// `first` is the halfword at the lower address (encoding H1) and `second`
/// is the following halfword (encoding H2 for `BL`, H3 for `BLX`). The
/// returned [`ThumbInstruction::raw`] is
/// `(u32::from(first) << 16) | u32::from(second)`.
///
/// # Errors
///
/// Returns [`DecodeError::Undefined`] when `first` is not an H1 halfword,
/// when `second` is not an H2/H3 halfword matching it, or when `BLX` has
/// `op == 1` (architecturally `UNDEFINED`). The `raw` field of the error
/// carries the pair in the same first-then-second bit order.
pub fn decode_pair(first: u16, second: u16) -> DecodeResult<ThumbInstruction> {
    let raw = (u32::from(first) << 16) | u32::from(second);
    if (raw >> 27) != 0b11110 {
        return Err(undefined(raw));
    }
    let first = u32::from(first);
    let second = u32::from(second);
    let imm11_hi = bits(first, 10, 0);
    let kind = match bits(second, 15, 11) {
        0b11111 => {
            // H2: BL.
            let imm11_lo = bits(second, 10, 0);
            let offset = sign_extend((imm11_hi << 11) | imm11_lo, 22) << 1;
            ThumbKind::LongBranch(ThumbLongBranch {
                link: true,
                exchange: false,
                offset,
            })
        }
        0b11101 => {
            // H3: BLX; bit 0 (op) must be zero.
            if bits(second, 0, 0) != 0 {
                return Err(undefined(raw));
            }
            let imm10 = bits(second, 10, 1);
            let offset = sign_extend((imm11_hi << 10) | imm10, 21) << 2;
            ThumbKind::LongBranch(ThumbLongBranch {
                link: true,
                exchange: true,
                offset,
            })
        }
        _ => return Err(undefined(raw)),
    };
    Ok(ThumbInstruction {
        raw,
        size: InstructionSize::Word,
        kind,
    })
}

/// Builds the deterministic rejection for an unsupported encoding.
fn undefined(raw: u32) -> DecodeError {
    DecodeError::Undefined {
        set: InstructionSet::Thumb,
        raw,
    }
}

/// Extracts the inclusive bit range `hi..=lo`.
fn bits(word: u32, hi: u32, lo: u32) -> u32 {
    (word >> lo) & ((1u32 << (hi - lo + 1)) - 1)
}

/// Extracts an encoding field, saturating instead of truncating.
fn byte_field(word: u32, hi: u32, lo: u32) -> u8 {
    u8::try_from(bits(word, hi, lo)).unwrap_or(u8::MAX)
}

/// Extracts a three-bit low-register field.
fn low_register(word: u32, lo: u32) -> Register {
    Register::from_encoding(byte_field(word, lo + 2, lo))
}

/// Extracts a four-bit register field.
fn high_register(word: u32, hi: u32) -> Register {
    Register::from_encoding(byte_field(word, hi, hi - 3))
}

/// Sign-extends `width` low bits of `value`.
fn sign_extend(value: u32, width: u32) -> i32 {
    let shift = 32 - width;
    value.wrapping_shl(shift).cast_signed() >> shift
}

/// Builds an unshifted register operand.
fn register_operand(reg: Register) -> Operand2 {
    Operand2::Register(ShiftedRegister { reg, shift: None })
}

/// Builds a data-processing instruction.
fn data_processing(
    operation: ThumbDataOp,
    set_flags: bool,
    destination: Register,
    first: Register,
    second: Operand2,
) -> ThumbKind {
    ThumbKind::DataProcessing(ThumbDataProcessing {
        operation,
        set_flags,
        destination,
        first,
        second,
    })
}

/// Dispatches the 16-bit encoding space by its top five bits.
fn decode_16(h: u32) -> DecodeResult<ThumbKind> {
    match bits(h, 15, 11) {
        0b00000 => decode_shift_immediate(h, ShiftType::Lsl),
        0b00001 => decode_shift_immediate(h, ShiftType::Lsr),
        0b00010 => decode_shift_immediate(h, ShiftType::Asr),
        0b00011 => decode_add_sub_low(h),
        0b00100 => Ok(decode_move_immediate(h)),
        0b00101 => Ok(decode_compare_immediate(h)),
        0b00110 => Ok(decode_add_sub_imm8(h, ThumbDataOp::Add)),
        0b00111 => Ok(decode_add_sub_imm8(h, ThumbDataOp::Sub)),
        0b01000 => {
            if bits(h, 10, 10) == 0 {
                Ok(decode_data_processing_alu(h))
            } else {
                decode_high_register(h)
            }
        }
        0b01001 => Ok(decode_ldr_literal(h)),
        0b01010 | 0b01011 => Ok(decode_load_store_register(h)),
        0b01100 | 0b01101 => Ok(decode_load_store_imm(h, 2)),
        0b01110 | 0b01111 => Ok(decode_load_store_imm(h, 0)),
        0b10000 | 0b10001 => Ok(decode_load_store_imm(h, 1)),
        0b10010 | 0b10011 => Ok(decode_load_store_sp_relative(h)),
        0b10100 => Ok(decode_adr(h)),
        0b10101 => Ok(decode_add_sp_relative(h)),
        0b10110 | 0b10111 => decode_misc(h),
        0b11000 => decode_stmia(h),
        0b11001 => decode_ldmia(h),
        0b11010 | 0b11011 => decode_branch_or_svc(h),
        0b11100 => Ok(decode_unconditional_branch(h)),
        _ => Err(undefined(h)),
    }
}

/// Decodes `LSL`/`LSR`/`ASR` by immediate.
///
/// The operations are represented as `MOV` with a shifted register operand,
/// matching the ARM decoder model; `LSL #0` is `MOV` without a shift.
fn decode_shift_immediate(h: u32, kind: ShiftType) -> DecodeResult<ThumbKind> {
    let immediate = byte_field(h, 10, 6);
    let source = low_register(h, 3);
    let destination = low_register(h, 0);
    let shift = match kind {
        ShiftType::Lsl if immediate == 0 => None,
        ShiftType::Lsl => Some(Shift::Immediate {
            kind,
            amount: immediate,
        }),
        ShiftType::Lsr | ShiftType::Asr => Some(Shift::Immediate {
            kind,
            amount: if immediate == 0 { 32 } else { immediate },
        }),
        ShiftType::Ror => return Err(undefined(h)),
    };
    Ok(data_processing(
        ThumbDataOp::Mov,
        true,
        destination,
        Register::R0,
        Operand2::Register(ShiftedRegister { reg: source, shift }),
    ))
}

/// Decodes the low-register add/subtract register and 3-bit immediate forms.
fn decode_add_sub_low(h: u32) -> DecodeResult<ThumbKind> {
    let selector = bits(h, 10, 9);
    let destination = low_register(h, 0);
    let (operation, first, second) = match selector {
        0b00 => (
            ThumbDataOp::Add,
            low_register(h, 3),
            register_operand(low_register(h, 6)),
        ),
        0b01 => (
            ThumbDataOp::Sub,
            low_register(h, 3),
            register_operand(low_register(h, 6)),
        ),
        0b10 => (
            ThumbDataOp::Add,
            low_register(h, 3),
            Operand2::Immediate(bits(h, 8, 6)),
        ),
        0b11 => (
            ThumbDataOp::Sub,
            low_register(h, 3),
            Operand2::Immediate(bits(h, 8, 6)),
        ),
        _ => return Err(undefined(h)),
    };
    Ok(data_processing(operation, true, destination, first, second))
}

/// Decodes `MOVS Rd, #<imm8>`.
fn decode_move_immediate(h: u32) -> ThumbKind {
    data_processing(
        ThumbDataOp::Mov,
        true,
        low_register(h, 8),
        Register::R0,
        Operand2::Immediate(bits(h, 7, 0)),
    )
}

/// Decodes `CMP Rn, #<imm8>`.
fn decode_compare_immediate(h: u32) -> ThumbKind {
    data_processing(
        ThumbDataOp::Cmp,
        true,
        Register::R0,
        low_register(h, 8),
        Operand2::Immediate(bits(h, 7, 0)),
    )
}

/// Decodes the 8-bit immediate add/subtract (`ADD`/`SUB` T2).
fn decode_add_sub_imm8(h: u32, operation: ThumbDataOp) -> ThumbKind {
    let destination = low_register(h, 8);
    data_processing(
        operation,
        true,
        destination,
        destination,
        Operand2::Immediate(bits(h, 7, 0)),
    )
}

/// Decodes the low-register data-processing encodings (`010000`).
fn decode_data_processing_alu(h: u32) -> ThumbKind {
    let operation = match byte_field(h, 9, 6) {
        0x0 => ThumbDataOp::And,
        0x1 => ThumbDataOp::Eor,
        0x2 => ThumbDataOp::Lsl,
        0x3 => ThumbDataOp::Lsr,
        0x4 => ThumbDataOp::Asr,
        0x5 => ThumbDataOp::Adc,
        0x6 => ThumbDataOp::Sbc,
        0x7 => ThumbDataOp::Ror,
        0x8 => ThumbDataOp::Tst,
        0x9 => ThumbDataOp::Rsb,
        0xA => ThumbDataOp::Cmp,
        0xB => ThumbDataOp::Cmn,
        0xC => ThumbDataOp::Orr,
        0xD => ThumbDataOp::Mul,
        0xE => ThumbDataOp::Bic,
        _ => ThumbDataOp::Mvn,
    };
    let rm = low_register(h, 3);
    let rd = low_register(h, 0);
    match operation {
        ThumbDataOp::Tst | ThumbDataOp::Cmp | ThumbDataOp::Cmn => {
            data_processing(operation, true, Register::R0, rd, register_operand(rm))
        }
        ThumbDataOp::Rsb => data_processing(ThumbDataOp::Rsb, true, rd, rm, Operand2::Immediate(0)),
        ThumbDataOp::Mul => data_processing(ThumbDataOp::Mul, true, rd, rm, register_operand(rd)),
        ThumbDataOp::Mvn => data_processing(
            ThumbDataOp::Mvn,
            true,
            rd,
            Register::R0,
            register_operand(rm),
        ),
        _ => data_processing(operation, true, rd, rd, register_operand(rm)),
    }
}

/// Decodes the high-register operations and `BX`/`BLX` register (`010001`).
fn decode_high_register(h: u32) -> DecodeResult<ThumbKind> {
    let selector = bits(h, 9, 8);
    let high_bit = bits(h, 7, 7) != 0;
    let rm = high_register(h, 6);
    let rd = Register::from_encoding(byte_field(h, 2, 0) | (u8::from(high_bit) << 3));
    match selector {
        0b00 => decode_add_high(h, rd, rm),
        0b01 => {
            // CMP (high registers) T2.
            if (rd.index() < 8 && rm.index() < 8) || rd.is_pc() || rm.is_pc() {
                return Err(undefined(h));
            }
            Ok(data_processing(
                ThumbDataOp::Cmp,
                true,
                Register::R0,
                rd,
                register_operand(rm),
            ))
        }
        0b10 => Ok(data_processing(
            ThumbDataOp::Mov,
            false,
            rd,
            Register::R0,
            register_operand(rm),
        )),
        0b11 => {
            if bits(h, 2, 0) != 0 {
                return Err(undefined(h));
            }
            if high_bit && rm.is_pc() {
                return Err(undefined(h));
            }
            Ok(ThumbKind::BranchExchange(ThumbBranchExchange {
                link: high_bit,
                register: rm,
            }))
        }
        _ => Err(undefined(h)),
    }
}

/// Decodes high-register `ADD` and its `SP` special forms.
fn decode_add_high(h: u32, destination: Register, operand: Register) -> DecodeResult<ThumbKind> {
    if operand.is_sp() {
        // ADD (SP plus register) T1: ADD Rdm, SP, Rdm.
        return Ok(data_processing(
            ThumbDataOp::Add,
            false,
            destination,
            Register::SP,
            register_operand(destination),
        ));
    }
    if destination.is_sp() {
        // ADD (SP plus register) T2: ADD SP, Rm.
        return Ok(data_processing(
            ThumbDataOp::Add,
            false,
            Register::SP,
            Register::SP,
            register_operand(operand),
        ));
    }
    // The low-register form of ADD T2 is ARMv6T2 only and was UNPREDICTABLE
    // before it; `ADD pc, ... , pc` is UNPREDICTABLE.
    if (destination.index() < 8 && operand.index() < 8) || (destination.is_pc() && operand.is_pc())
    {
        return Err(undefined(h));
    }
    Ok(data_processing(
        ThumbDataOp::Add,
        false,
        destination,
        destination,
        register_operand(operand),
    ))
}

/// Builds the addressing mode shared by the Thumb-1 single transfers.
fn addressing(base: Register, offset: Offset) -> Addressing {
    Addressing {
        base,
        offset,
        add: true,
        pre_indexed: true,
        writeback: false,
    }
}

/// Decodes the register-offset load/store group (`0101`).
fn decode_load_store_register(h: u32) -> ThumbKind {
    let operation = match bits(h, 11, 9) {
        0b000 => ThumbLoadStoreOp::StoreWord,
        0b001 => ThumbLoadStoreOp::StoreHalfword,
        0b010 => ThumbLoadStoreOp::StoreByte,
        0b011 => ThumbLoadStoreOp::LoadSignedByte,
        0b100 => ThumbLoadStoreOp::LoadWord,
        0b101 => ThumbLoadStoreOp::LoadHalfword,
        0b110 => ThumbLoadStoreOp::LoadByte,
        _ => ThumbLoadStoreOp::LoadSignedHalfword,
    };
    let target = low_register(h, 0);
    let base = low_register(h, 3);
    let offset = low_register(h, 6);
    ThumbKind::LoadStore(ThumbLoadStore {
        operation,
        target,
        addressing: addressing(
            base,
            Offset::Register(ShiftedRegister {
                reg: offset,
                shift: None,
            }),
        ),
        literal: false,
    })
}

/// Decodes an immediate-offset word/byte/halfword transfer.
fn decode_load_store_imm(h: u32, scale: u32) -> ThumbKind {
    let load = bits(h, 11, 11) != 0;
    let operation = match (scale, load) {
        (2, false) => ThumbLoadStoreOp::StoreWord,
        (2, true) => ThumbLoadStoreOp::LoadWord,
        (1, false) => ThumbLoadStoreOp::StoreHalfword,
        (1, true) => ThumbLoadStoreOp::LoadHalfword,
        (_, false) => ThumbLoadStoreOp::StoreByte,
        _ => ThumbLoadStoreOp::LoadByte,
    };
    let target = low_register(h, 0);
    let base = low_register(h, 3);
    let offset = bits(h, 10, 6) << scale;
    ThumbKind::LoadStore(ThumbLoadStore {
        operation,
        target,
        addressing: addressing(base, Offset::Immediate(offset)),
        literal: false,
    })
}

/// Decodes the SP-relative immediate load/store (`1001`).
fn decode_load_store_sp_relative(h: u32) -> ThumbKind {
    let operation = if bits(h, 11, 11) != 0 {
        ThumbLoadStoreOp::LoadWord
    } else {
        ThumbLoadStoreOp::StoreWord
    };
    let target = low_register(h, 8);
    let offset = bits(h, 7, 0) << 2;
    ThumbKind::LoadStore(ThumbLoadStore {
        operation,
        target,
        addressing: addressing(Register::SP, Offset::Immediate(offset)),
        literal: false,
    })
}

/// Decodes the PC-relative literal load (`01001`).
fn decode_ldr_literal(h: u32) -> ThumbKind {
    let target = low_register(h, 8);
    let offset = bits(h, 7, 0) << 2;
    ThumbKind::LoadStore(ThumbLoadStore {
        operation: ThumbLoadStoreOp::LoadWord,
        target,
        addressing: addressing(Register::PC, Offset::Immediate(offset)),
        literal: true,
    })
}

/// Decodes `ADR Rd, <label>`.
fn decode_adr(h: u32) -> ThumbKind {
    ThumbKind::Address(ThumbAddress::PcRelative {
        destination: low_register(h, 8),
        offset: bits(h, 7, 0) << 2,
    })
}

/// Decodes `ADD Rd, SP, #<imm>`.
fn decode_add_sp_relative(h: u32) -> ThumbKind {
    ThumbKind::Address(ThumbAddress::SpRelative {
        destination: low_register(h, 8),
        offset: bits(h, 7, 0) << 2,
    })
}

/// Decodes the miscellaneous 16-bit instruction space (`1011`).
fn decode_misc(h: u32) -> DecodeResult<ThumbKind> {
    if (h & 0xFF80) == 0xB000 {
        return Ok(ThumbKind::Address(ThumbAddress::AdjustSp {
            subtract: false,
            offset: bits(h, 6, 0) << 2,
        }));
    }
    if (h & 0xFF80) == 0xB080 {
        return Ok(ThumbKind::Address(ThumbAddress::AdjustSp {
            subtract: true,
            offset: bits(h, 6, 0) << 2,
        }));
    }
    match h & 0xFFC0 {
        0xB200 => {
            return Ok(ThumbKind::Extend(ThumbExtend {
                signed: true,
                halfword: true,
                source: low_register(h, 3),
                destination: low_register(h, 0),
            }));
        }
        0xB240 => {
            return Ok(ThumbKind::Extend(ThumbExtend {
                signed: true,
                halfword: false,
                source: low_register(h, 3),
                destination: low_register(h, 0),
            }));
        }
        0xB280 => {
            return Ok(ThumbKind::Extend(ThumbExtend {
                signed: false,
                halfword: true,
                source: low_register(h, 3),
                destination: low_register(h, 0),
            }));
        }
        0xB2C0 => {
            return Ok(ThumbKind::Extend(ThumbExtend {
                signed: false,
                halfword: false,
                source: low_register(h, 3),
                destination: low_register(h, 0),
            }));
        }
        0xBA00 => {
            return Ok(ThumbKind::Reverse(ThumbReverse {
                operation: ThumbReverseOp::Reverse,
                source: low_register(h, 3),
                destination: low_register(h, 0),
            }));
        }
        0xBA40 => {
            return Ok(ThumbKind::Reverse(ThumbReverse {
                operation: ThumbReverseOp::Reverse16,
                source: low_register(h, 3),
                destination: low_register(h, 0),
            }));
        }
        0xBAC0 => {
            return Ok(ThumbKind::Reverse(ThumbReverse {
                operation: ThumbReverseOp::ReverseSignedHalfword,
                source: low_register(h, 3),
                destination: low_register(h, 0),
            }));
        }
        _ => {}
    }
    if (h & 0xFE00) == 0xB400 {
        return decode_push(h);
    }
    if (h & 0xFFF7) == 0xB650 {
        return Ok(ThumbKind::SetEndianness(ThumbSetEndianness {
            big_endian: bits(h, 3, 3) != 0,
        }));
    }
    if (h & 0xFFE8) == 0xB660 {
        if bits(h, 2, 0) == 0 {
            return Err(undefined(h));
        }
        let disable = bits(h, 4, 4) != 0;
        return Ok(ThumbKind::Cps(ThumbCps {
            enable: !disable,
            disable,
            affect_a: bits(h, 2, 2) != 0,
            affect_i: bits(h, 1, 1) != 0,
            affect_f: bits(h, 0, 0) != 0,
        }));
    }
    if (h & 0xFE00) == 0xBC00 {
        return decode_pop(h);
    }
    if (h & 0xFF00) == 0xBE00 {
        return Ok(ThumbKind::Breakpoint(ThumbBreakpoint {
            immediate: byte_field(h, 7, 0),
        }));
    }
    Err(undefined(h))
}

/// Decodes `PUSH {<registers>}`.
fn decode_push(h: u32) -> DecodeResult<ThumbKind> {
    let lr = bits(h, 8, 8) != 0;
    let mut registers = u16::try_from(bits(h, 7, 0)).unwrap_or(0);
    if lr {
        registers |= 1 << 14;
    }
    if registers == 0 {
        return Err(undefined(h));
    }
    Ok(ThumbKind::BlockTransfer(ThumbBlockTransfer {
        operation: ThumbBlockTransferOp::Push,
        base: Register::SP,
        registers,
        writeback: true,
    }))
}

/// Decodes `POP {<registers>}`.
fn decode_pop(h: u32) -> DecodeResult<ThumbKind> {
    let pc = bits(h, 8, 8) != 0;
    let mut registers = u16::try_from(bits(h, 7, 0)).unwrap_or(0);
    if pc {
        registers |= 1 << 15;
    }
    if registers == 0 {
        return Err(undefined(h));
    }
    Ok(ThumbKind::BlockTransfer(ThumbBlockTransfer {
        operation: ThumbBlockTransferOp::Pop,
        base: Register::SP,
        registers,
        writeback: true,
    }))
}

/// Decodes `STMIA Rn!, {<registers>}`.
fn decode_stmia(h: u32) -> DecodeResult<ThumbKind> {
    let registers = u16::try_from(bits(h, 7, 0)).unwrap_or(0);
    if registers == 0 {
        return Err(undefined(h));
    }
    Ok(ThumbKind::BlockTransfer(ThumbBlockTransfer {
        operation: ThumbBlockTransferOp::StoreMultiple,
        base: low_register(h, 8),
        registers,
        writeback: true,
    }))
}

/// Decodes `LDMIA Rn{!}, {<registers>}`.
fn decode_ldmia(h: u32) -> DecodeResult<ThumbKind> {
    let registers = u16::try_from(bits(h, 7, 0)).unwrap_or(0);
    if registers == 0 {
        return Err(undefined(h));
    }
    let base = low_register(h, 8);
    Ok(ThumbKind::BlockTransfer(ThumbBlockTransfer {
        operation: ThumbBlockTransferOp::LoadMultiple,
        base,
        registers,
        writeback: (registers & (1 << base.index())) == 0,
    }))
}

/// Decodes conditional `B` and `SVC`; `cond == 1110` is permanently
/// undefined (`UDF`) and is rejected.
fn decode_branch_or_svc(h: u32) -> DecodeResult<ThumbKind> {
    let condition = bits(h, 11, 8);
    let immediate = bits(h, 7, 0);
    match condition {
        0..=13 => Ok(ThumbKind::Branch(ThumbBranch {
            condition: Condition::from_bits(byte_field(h, 11, 8)),
            offset: sign_extend(immediate, 8) << 1,
        })),
        14 => Err(undefined(h)),
        _ => Ok(ThumbKind::SupervisorCall(ThumbSupervisorCall { immediate })),
    }
}

/// Decodes the unconditional `B` T2 encoding.
fn decode_unconditional_branch(h: u32) -> ThumbKind {
    ThumbKind::Branch(ThumbBranch {
        condition: Condition::Al,
        offset: sign_extend(bits(h, 10, 0), 11) << 1,
    })
}

#[cfg(test)]
#[allow(clippy::panic)]
mod tests {
    use super::*;
    use crate::ir::{DecodeError, InstructionSet, Register as R};

    /// Decodes and unwraps a 16-bit instruction.
    fn thumb(halfword: u16) -> ThumbInstruction {
        match decode(halfword) {
            Ok(instruction) => instruction,
            Err(error) => panic!("0x{halfword:04X} rejected: {error}"),
        }
    }

    /// Decodes and unwraps a 32-bit pair.
    fn pair(first: u16, second: u16) -> ThumbInstruction {
        match decode_pair(first, second) {
            Ok(instruction) => instruction,
            Err(error) => panic!("0x{first:04X} 0x{second:04X} rejected: {error}"),
        }
    }

    /// Asserts that a 16-bit encoding is rejected as undefined.
    fn reject(halfword: u16) {
        assert_eq!(
            decode(halfword),
            Err(DecodeError::Undefined {
                set: InstructionSet::Thumb,
                raw: u32::from(halfword),
            }),
            "0x{halfword:04X} must be undefined"
        );
    }

    /// Asserts that a pair encoding is rejected as undefined.
    fn reject_pair(first: u16, second: u16) {
        let raw = (u32::from(first) << 16) | u32::from(second);
        assert_eq!(
            decode_pair(first, second),
            Err(DecodeError::Undefined {
                set: InstructionSet::Thumb,
                raw,
            }),
            "0x{first:04X} 0x{second:04X} must be undefined"
        );
    }

    /// Extracts the data-processing payload of a decoded instruction.
    fn data(instruction: ThumbInstruction) -> ThumbDataProcessing {
        match instruction.kind {
            ThumbKind::DataProcessing(data) => data,
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn decodes_immediate_shifts() {
        let shifted = data(thumb(0x0048)); // LSLS r0, r1, #1
        assert_eq!(shifted.operation, ThumbDataOp::Mov);
        assert!(shifted.set_flags);
        assert_eq!(shifted.destination, R::R0);
        assert_eq!(shifted.first, R::R0);
        assert_eq!(
            shifted.second,
            Operand2::Register(ShiftedRegister {
                reg: R::R1,
                shift: Some(Shift::Immediate {
                    kind: ShiftType::Lsl,
                    amount: 1,
                }),
            })
        );

        let logical = data(thumb(0x0808)); // LSRS r0, r1, #32
        assert_eq!(logical.operation, ThumbDataOp::Mov);
        assert_eq!(
            logical.second,
            Operand2::Register(ShiftedRegister {
                reg: R::R1,
                shift: Some(Shift::Immediate {
                    kind: ShiftType::Lsr,
                    amount: 32,
                }),
            })
        );

        let arithmetic = data(thumb(0x1088)); // ASRS r0, r1, #2
        assert_eq!(
            arithmetic.second,
            Operand2::Register(ShiftedRegister {
                reg: R::R1,
                shift: Some(Shift::Immediate {
                    kind: ShiftType::Asr,
                    amount: 2,
                }),
            })
        );
    }

    #[test]
    fn decodes_lsl_zero_as_move_register() {
        let instruction = thumb(0x0008); // MOVS r0, r1
        assert_eq!(instruction.raw(), 0x0008);
        assert_eq!(instruction.size(), InstructionSize::Halfword);
        let moved = data(instruction);
        assert_eq!(moved.operation, ThumbDataOp::Mov);
        assert!(moved.set_flags);
        assert_eq!(moved.destination, R::R0);
        assert_eq!(moved.first, R::R0);
        assert_eq!(
            moved.second,
            Operand2::Register(ShiftedRegister {
                reg: R::R1,
                shift: None,
            })
        );
    }

    #[test]
    fn decodes_low_add_subtract_and_move_immediate() {
        let add_register = data(thumb(0x1888)); // ADDS r0, r1, r2
        assert_eq!(add_register.operation, ThumbDataOp::Add);
        assert!(add_register.set_flags);
        assert_eq!(add_register.destination, R::R0);
        assert_eq!(add_register.first, R::R1);
        assert_eq!(
            add_register.second,
            Operand2::Register(ShiftedRegister {
                reg: R::R2,
                shift: None,
            })
        );

        let sub_register = data(thumb(0x1A88)); // SUBS r0, r1, r2
        assert_eq!(sub_register.operation, ThumbDataOp::Sub);
        assert_eq!(sub_register.destination, R::R0);
        assert_eq!(sub_register.first, R::R1);

        let add_immediate = data(thumb(0x1C48)); // ADDS r0, r1, #1
        assert_eq!(add_immediate.operation, ThumbDataOp::Add);
        assert_eq!(add_immediate.destination, R::R0);
        assert_eq!(add_immediate.first, R::R1);
        assert_eq!(add_immediate.second, Operand2::Immediate(1));

        let sub_immediate = data(thumb(0x1E48)); // SUBS r0, r1, #1
        assert_eq!(sub_immediate.operation, ThumbDataOp::Sub);
        assert_eq!(sub_immediate.second, Operand2::Immediate(1));

        let moved = data(thumb(0x20FF)); // MOVS r0, #255
        assert_eq!(moved.operation, ThumbDataOp::Mov);
        assert_eq!(moved.destination, R::R0);
        assert_eq!(moved.first, R::R0);
        assert_eq!(moved.second, Operand2::Immediate(255));

        let compare = data(thumb(0x2901)); // CMP r1, #1
        assert_eq!(compare.operation, ThumbDataOp::Cmp);
        assert_eq!(compare.destination, R::R0);
        assert_eq!(compare.first, R::R1);
        assert_eq!(compare.second, Operand2::Immediate(1));

        let add8 = data(thumb(0x3001)); // ADDS r0, #1
        assert_eq!(add8.operation, ThumbDataOp::Add);
        assert_eq!(add8.destination, R::R0);
        assert_eq!(add8.first, R::R0);
        assert_eq!(add8.second, Operand2::Immediate(1));

        let sub8 = data(thumb(0x3801)); // SUBS r0, #1
        assert_eq!(sub8.operation, ThumbDataOp::Sub);
        assert_eq!(sub8.destination, R::R0);
        assert_eq!(sub8.first, R::R0);
        assert_eq!(sub8.second, Operand2::Immediate(1));
    }

    #[test]
    fn decodes_every_low_data_processing_operation() {
        let cases: [(u16, ThumbDataOp); 16] = [
            (0x4008, ThumbDataOp::And),
            (0x4048, ThumbDataOp::Eor),
            (0x4088, ThumbDataOp::Lsl),
            (0x40C8, ThumbDataOp::Lsr),
            (0x4108, ThumbDataOp::Asr),
            (0x4148, ThumbDataOp::Adc),
            (0x4188, ThumbDataOp::Sbc),
            (0x41C8, ThumbDataOp::Ror),
            (0x4208, ThumbDataOp::Tst),
            (0x4248, ThumbDataOp::Rsb),
            (0x4288, ThumbDataOp::Cmp),
            (0x42C8, ThumbDataOp::Cmn),
            (0x4308, ThumbDataOp::Orr),
            (0x4348, ThumbDataOp::Mul),
            (0x4388, ThumbDataOp::Bic),
            (0x43C8, ThumbDataOp::Mvn),
        ];
        for (halfword, operation) in cases {
            let instruction = thumb(halfword);
            assert_eq!(data(instruction).operation, operation);
            assert!(data(instruction).set_flags);
        }
    }

    #[test]
    fn decodes_data_processing_operand_roles() {
        let tst = data(thumb(0x4208)); // TST r0, r1
        assert_eq!(tst.destination, R::R0);
        assert_eq!(tst.first, R::R0);
        assert_eq!(
            tst.second,
            Operand2::Register(ShiftedRegister {
                reg: R::R1,
                shift: None,
            })
        );

        let rsb = data(thumb(0x4248)); // RSBS r0, r1, #0
        assert_eq!(rsb.operation, ThumbDataOp::Rsb);
        assert_eq!(rsb.destination, R::R0);
        assert_eq!(rsb.first, R::R1);
        assert_eq!(rsb.second, Operand2::Immediate(0));

        let mul = data(thumb(0x4348)); // MULS r0, r1, r0
        assert_eq!(mul.operation, ThumbDataOp::Mul);
        assert_eq!(mul.destination, R::R0);
        assert_eq!(mul.first, R::R1);
        assert_eq!(
            mul.second,
            Operand2::Register(ShiftedRegister {
                reg: R::R0,
                shift: None,
            })
        );

        let mvn = data(thumb(0x43C8)); // MVNS r0, r1
        assert_eq!(mvn.destination, R::R0);
        assert_eq!(mvn.first, R::R0);
        assert_eq!(
            mvn.second,
            Operand2::Register(ShiftedRegister {
                reg: R::R1,
                shift: None,
            })
        );
    }

    #[test]
    fn decodes_high_register_operations() {
        let add = data(thumb(0x4440)); // ADD r0, r8
        assert_eq!(add.operation, ThumbDataOp::Add);
        assert!(!add.set_flags);
        assert_eq!(add.destination, R::R0);
        assert_eq!(add.first, R::R0);
        assert_eq!(
            add.second,
            Operand2::Register(ShiftedRegister {
                reg: R::R8,
                shift: None,
            })
        );

        let compare = data(thumb(0x4588)); // CMP r8, r1
        assert_eq!(compare.operation, ThumbDataOp::Cmp);
        assert!(compare.set_flags);
        assert_eq!(compare.destination, R::R0);
        assert_eq!(compare.first, R::R8);
        assert_eq!(
            compare.second,
            Operand2::Register(ShiftedRegister {
                reg: R::R1,
                shift: None,
            })
        );

        let moved = data(thumb(0x4640)); // MOV r0, r8
        assert_eq!(moved.operation, ThumbDataOp::Mov);
        assert!(!moved.set_flags);
        assert_eq!(moved.destination, R::R0);
        assert_eq!(moved.first, R::R0);
        assert_eq!(
            moved.second,
            Operand2::Register(ShiftedRegister {
                reg: R::R8,
                shift: None,
            })
        );
    }

    #[test]
    fn decodes_stack_pointer_add_forms() {
        let t1 = data(thumb(0x4468)); // ADD r0, SP, r0? ADD Rdm, SP, Rdm
        assert_eq!(t1.operation, ThumbDataOp::Add);
        assert!(!t1.set_flags);
        assert_eq!(t1.destination, R::R0);
        assert_eq!(t1.first, R::SP);
        assert_eq!(
            t1.second,
            Operand2::Register(ShiftedRegister {
                reg: R::R0,
                shift: None,
            })
        );

        let t2 = data(thumb(0x44AD)); // ADD SP, r5
        assert_eq!(t2.destination, R::SP);
        assert_eq!(t2.first, R::SP);
        assert_eq!(
            t2.second,
            Operand2::Register(ShiftedRegister {
                reg: R::R5,
                shift: None,
            })
        );

        let sp_sp_sp = data(thumb(0x44ED)); // ADD SP, SP, SP
        assert_eq!(sp_sp_sp.destination, R::SP);
        assert_eq!(sp_sp_sp.first, R::SP);
        assert_eq!(
            sp_sp_sp.second,
            Operand2::Register(ShiftedRegister {
                reg: R::SP,
                shift: None,
            })
        );
    }

    #[test]
    fn rejects_unpredictable_high_register_forms() {
        // ADD with both destination and source in r0-r7 is ARMv6T2 only.
        reject(0x4400);
        // CMP with both registers low belongs to the low-register encoding.
        reject(0x4500);
        // CMP with the PC as either operand is UNPREDICTABLE.
        reject(0x4578);
        reject(0x4587);
        // ADD pc, ... , pc is UNPREDICTABLE.
        reject(0x44FF);
    }

    #[test]
    fn decodes_branch_and_exchange() {
        match thumb(0x4770).kind {
            ThumbKind::BranchExchange(branch) => {
                assert!(!branch.link);
                assert_eq!(branch.register, R::LR);
            }
            other => panic!("unexpected {other:?}"),
        }
        match thumb(0x4788).kind {
            ThumbKind::BranchExchange(branch) => {
                assert!(branch.link);
                assert_eq!(branch.register, R::R1);
            }
            other => panic!("unexpected {other:?}"),
        }
        // BX can use the PC; BLX with Rm == PC is UNPREDICTABLE.
        match thumb(0x4778).kind {
            ThumbKind::BranchExchange(branch) => {
                assert!(!branch.link);
                assert_eq!(branch.register, R::PC);
            }
            other => panic!("unexpected {other:?}"),
        }
        reject(0x47F8);
        // BX/BLX fix the low three bits to zero.
        reject(0x4701);
        reject(0x4781);
    }

    #[test]
    fn decodes_register_offset_loads_and_stores() {
        let loads: [(u16, ThumbLoadStoreOp); 8] = [
            (0x5088, ThumbLoadStoreOp::StoreWord),
            (0x5288, ThumbLoadStoreOp::StoreHalfword),
            (0x5488, ThumbLoadStoreOp::StoreByte),
            (0x5688, ThumbLoadStoreOp::LoadSignedByte),
            (0x5888, ThumbLoadStoreOp::LoadWord),
            (0x5A88, ThumbLoadStoreOp::LoadHalfword),
            (0x5C88, ThumbLoadStoreOp::LoadByte),
            (0x5E88, ThumbLoadStoreOp::LoadSignedHalfword),
        ];
        for (halfword, operation) in loads {
            match thumb(halfword).kind {
                ThumbKind::LoadStore(load) => {
                    assert_eq!(load.operation, operation);
                    assert_eq!(load.target, R::R0);
                    assert_eq!(load.addressing.base, R::R1);
                    assert_eq!(
                        load.addressing.offset,
                        Offset::Register(ShiftedRegister {
                            reg: R::R2,
                            shift: None,
                        })
                    );
                    assert!(load.addressing.add);
                    assert!(load.addressing.pre_indexed);
                    assert!(!load.addressing.writeback);
                    assert!(!load.literal);
                }
                other => panic!("unexpected {other:?}"),
            }
        }
    }

    #[test]
    fn decodes_immediate_and_sp_relative_transfers() {
        let load_word = match thumb(0x6848).kind {
            // LDR r0, [r1, #4]
            ThumbKind::LoadStore(load) => load,
            other => panic!("unexpected {other:?}"),
        };
        assert_eq!(load_word.operation, ThumbLoadStoreOp::LoadWord);
        assert_eq!(load_word.target, R::R0);
        assert_eq!(load_word.addressing.base, R::R1);
        assert_eq!(load_word.addressing.offset, Offset::Immediate(4));

        let store_byte = match thumb(0x7048).kind {
            // STRB r0, [r1, #1]
            ThumbKind::LoadStore(load) => load,
            other => panic!("unexpected {other:?}"),
        };
        assert_eq!(store_byte.operation, ThumbLoadStoreOp::StoreByte);
        assert_eq!(store_byte.addressing.offset, Offset::Immediate(1));

        let load_half = match thumb(0x8848).kind {
            // LDRH r0, [r1, #2]
            ThumbKind::LoadStore(load) => load,
            other => panic!("unexpected {other:?}"),
        };
        assert_eq!(load_half.operation, ThumbLoadStoreOp::LoadHalfword);
        assert_eq!(load_half.addressing.offset, Offset::Immediate(2));

        let sp_store = match thumb(0x9004).kind {
            // STR r0, [SP, #16]
            ThumbKind::LoadStore(load) => load,
            other => panic!("unexpected {other:?}"),
        };
        assert_eq!(sp_store.operation, ThumbLoadStoreOp::StoreWord);
        assert_eq!(sp_store.target, R::R0);
        assert_eq!(sp_store.addressing.base, R::SP);
        assert_eq!(sp_store.addressing.offset, Offset::Immediate(16));

        let literal = match thumb(0x4808).kind {
            // LDR r0, [PC, #32]
            ThumbKind::LoadStore(load) => load,
            other => panic!("unexpected {other:?}"),
        };
        assert_eq!(literal.operation, ThumbLoadStoreOp::LoadWord);
        assert_eq!(literal.target, R::R0);
        assert_eq!(literal.addressing.base, R::PC);
        assert_eq!(literal.addressing.offset, Offset::Immediate(32));
        assert!(literal.literal);
    }

    #[test]
    fn decodes_extend_and_reverse_instructions() {
        let extends: [(u16, bool, bool); 4] = [
            (0xB208, true, true),   // SXTH r0, r1
            (0xB248, true, false),  // SXTB r0, r1
            (0xB288, false, true),  // UXTH r0, r1
            (0xB2C8, false, false), // UXTB r0, r1
        ];
        for (halfword, is_signed, is_halfword) in extends {
            match thumb(halfword).kind {
                ThumbKind::Extend(extend) => {
                    assert_eq!(extend.signed, is_signed);
                    assert_eq!(extend.halfword, is_halfword);
                    assert_eq!(extend.source, R::R1);
                    assert_eq!(extend.destination, R::R0);
                }
                other => panic!("unexpected {other:?}"),
            }
        }

        let reverses: [(u16, ThumbReverseOp); 3] = [
            (0xBA08, ThumbReverseOp::Reverse),
            (0xBA48, ThumbReverseOp::Reverse16),
            (0xBAC8, ThumbReverseOp::ReverseSignedHalfword),
        ];
        for (halfword, operation) in reverses {
            match thumb(halfword).kind {
                ThumbKind::Reverse(reverse) => {
                    assert_eq!(reverse.operation, operation);
                    assert_eq!(reverse.source, R::R1);
                    assert_eq!(reverse.destination, R::R0);
                }
                other => panic!("unexpected {other:?}"),
            }
        }
    }

    #[test]
    fn decodes_address_generation() {
        assert_eq!(
            thumb(0xA008).kind,
            ThumbKind::Address(ThumbAddress::PcRelative {
                destination: R::R0,
                offset: 32,
            })
        );
        assert_eq!(
            thumb(0xA808).kind,
            ThumbKind::Address(ThumbAddress::SpRelative {
                destination: R::R0,
                offset: 32,
            })
        );
        assert_eq!(
            thumb(0xB004).kind,
            ThumbKind::Address(ThumbAddress::AdjustSp {
                subtract: false,
                offset: 16,
            })
        );
        assert_eq!(
            thumb(0xB084).kind,
            ThumbKind::Address(ThumbAddress::AdjustSp {
                subtract: true,
                offset: 16,
            })
        );
    }

    #[test]
    fn decodes_block_transfers() {
        match thumb(0xB508).kind {
            // PUSH {r3, lr}
            ThumbKind::BlockTransfer(block) => {
                assert_eq!(block.operation, ThumbBlockTransferOp::Push);
                assert_eq!(block.base, R::SP);
                assert_eq!(block.registers, (1 << 3) | (1 << 14));
                assert!(block.writeback);
            }
            other => panic!("unexpected {other:?}"),
        }
        match thumb(0xBD08).kind {
            // POP {r3, pc}
            ThumbKind::BlockTransfer(block) => {
                assert_eq!(block.operation, ThumbBlockTransferOp::Pop);
                assert_eq!(block.base, R::SP);
                assert_eq!(block.registers, (1 << 3) | (1 << 15));
                assert!(block.writeback);
            }
            other => panic!("unexpected {other:?}"),
        }
        match thumb(0xC108).kind {
            // STMIA r1!, {r3}
            ThumbKind::BlockTransfer(block) => {
                assert_eq!(block.operation, ThumbBlockTransferOp::StoreMultiple);
                assert_eq!(block.base, R::R1);
                assert_eq!(block.registers, 1 << 3);
                assert!(block.writeback);
            }
            other => panic!("unexpected {other:?}"),
        }
        match thumb(0xC908).kind {
            // LDMIA r1!, {r3}
            ThumbKind::BlockTransfer(block) => {
                assert_eq!(block.operation, ThumbBlockTransferOp::LoadMultiple);
                assert_eq!(block.base, R::R1);
                assert_eq!(block.registers, 1 << 3);
                assert!(block.writeback);
            }
            other => panic!("unexpected {other:?}"),
        }
        match thumb(0xC902).kind {
            // LDMIA r1, {r1}
            ThumbKind::BlockTransfer(block) => {
                assert_eq!(block.registers, 1 << 1);
                assert!(!block.writeback);
            }
            other => panic!("unexpected {other:?}"),
        }
        // Empty register lists are UNPREDICTABLE.
        reject(0xB400);
        reject(0xBC00);
        reject(0xC000);
        reject(0xC800);
    }

    #[test]
    fn decodes_branches_svc_and_unconditional_branch() {
        let conditional = thumb(0xD0FE); // BEQ .-4
        assert_eq!(conditional.size(), InstructionSize::Halfword);
        match conditional.kind {
            ThumbKind::Branch(branch) => {
                assert_eq!(branch.condition, Condition::Eq);
                assert_eq!(branch.offset, -4);
            }
            other => panic!("unexpected {other:?}"),
        }
        let positive = thumb(0xDD7F); // BLE .+254
        match positive.kind {
            ThumbKind::Branch(branch) => {
                assert_eq!(branch.condition, Condition::Le);
                assert_eq!(branch.offset, 254);
            }
            other => panic!("unexpected {other:?}"),
        }
        let svc = match thumb(0xDF12).kind {
            ThumbKind::SupervisorCall(svc) => svc,
            other => panic!("unexpected {other:?}"),
        };
        assert_eq!(svc.immediate, 0x12);
        let unconditional = match thumb(0xE7FE).kind {
            // B .-4
            ThumbKind::Branch(branch) => branch,
            other => panic!("unexpected {other:?}"),
        };
        assert_eq!(unconditional.condition, Condition::Al);
        assert_eq!(unconditional.offset, -4);
        // UDF (cond == 1110) is permanently undefined.
        reject(0xDE00);
    }

    #[test]
    fn decodes_system_miscellaneous_instructions() {
        match thumb(0xB658).kind {
            ThumbKind::SetEndianness(setend) => assert!(setend.big_endian),
            other => panic!("unexpected {other:?}"),
        }
        match thumb(0xB650).kind {
            ThumbKind::SetEndianness(setend) => assert!(!setend.big_endian),
            other => panic!("unexpected {other:?}"),
        }
        match thumb(0xB663).kind {
            // CPSIE i, f? A I F = 011, enable
            ThumbKind::Cps(cps) => {
                assert!(cps.enable);
                assert!(!cps.disable);
                assert!(!cps.affect_a);
                assert!(cps.affect_i);
                assert!(cps.affect_f);
            }
            other => panic!("unexpected {other:?}"),
        }
        match thumb(0xB672).kind {
            // CPSID i? im=1, A I F = 010
            ThumbKind::Cps(cps) => {
                assert!(!cps.enable);
                assert!(cps.disable);
                assert!(!cps.affect_a);
                assert!(cps.affect_i);
                assert!(!cps.affect_f);
            }
            other => panic!("unexpected {other:?}"),
        }
        // CPS with A:I:F == 000 is UNPREDICTABLE.
        reject(0xB660);
        reject(0xB670);
        match thumb(0xBE12).kind {
            ThumbKind::Breakpoint(bkpt) => assert_eq!(bkpt.immediate, 0x12),
            other => panic!("unexpected {other:?}"),
        }
        // SETEND fixes bit 4 and the low three bits.
        reject(0xB640);
        reject(0xB651);
    }

    #[test]
    fn rejects_thumb2_and_reserved_encodings() {
        // CBNZ/CBZ, unallocated 1011 patterns and IT/hints.
        reject(0xB100);
        reject(0xB300);
        reject(0xB900);
        reject(0xBB00);
        reject(0xB600);
        reject(0xB680);
        reject(0xBA80);
        reject(0xBF00);
        reject(0xBF10);
        // Orphan H2/H3 second halfwords.
        reject(0xE800);
        reject(0xF800);
        // First halfword of the pair requires a second halfword.
        assert_eq!(
            decode(0xF000),
            Err(DecodeError::Truncated {
                set: InstructionSet::Thumb,
                needed: InstructionSize::Halfword,
            })
        );
    }

    #[test]
    fn decodes_bl_pair() {
        let instruction = pair(0xF000, 0xF800);
        assert_eq!(instruction.raw(), 0xF000_F800);
        assert_eq!(instruction.size(), InstructionSize::Word);
        match instruction.kind {
            ThumbKind::LongBranch(branch) => {
                assert!(branch.link);
                assert!(!branch.exchange);
                assert_eq!(branch.offset, 0);
            }
            other => panic!("unexpected {other:?}"),
        }

        // Positive and negative offsets combining both halfwords.
        let forward = pair(0xF000, 0xF802);
        match forward.kind {
            ThumbKind::LongBranch(branch) => assert_eq!(branch.offset, 4),
            other => panic!("unexpected {other:?}"),
        }
        let high = pair(0xF7FF, 0xFFFF);
        match high.kind {
            ThumbKind::LongBranch(branch) => assert_eq!(branch.offset, -2),
            other => panic!("unexpected {other:?}"),
        }
        let maximum = pair(0xF3FF, 0xFFFF);
        match maximum.kind {
            ThumbKind::LongBranch(branch) => assert_eq!(branch.offset, 4_194_302),
            other => panic!("unexpected {other:?}"),
        }
        let minimum = pair(0xF400, 0xF800);
        match minimum.kind {
            ThumbKind::LongBranch(branch) => assert_eq!(branch.offset, -4_194_304),
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn decodes_blx_pair() {
        let instruction = pair(0xF000, 0xE800);
        assert_eq!(instruction.raw(), 0xF000_E800);
        assert_eq!(instruction.size(), InstructionSize::Word);
        match instruction.kind {
            ThumbKind::LongBranch(branch) => {
                assert!(branch.link);
                assert!(branch.exchange);
                assert_eq!(branch.offset, 0);
            }
            other => panic!("unexpected {other:?}"),
        }
        let forward = pair(0xF000, 0xE802); // BLX .+4
        match forward.kind {
            ThumbKind::LongBranch(branch) => {
                assert!(branch.link);
                assert!(branch.exchange);
                assert_eq!(branch.offset, 4);
            }
            other => panic!("unexpected {other:?}"),
        }
        let backward = pair(0xF7FF, 0xEFFE); // BLX .-4
        match backward.kind {
            ThumbKind::LongBranch(branch) => {
                assert!(branch.link);
                assert!(branch.exchange);
                assert_eq!(branch.offset, -4);
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn rejects_invalid_pairs() {
        // BLX with op == 1 is architecturally undefined.
        reject_pair(0xF000, 0xE801);
        // H1 must be followed by H2 or H3.
        reject_pair(0xF000, 0xBF00);
        reject_pair(0xF000, 0x0000);
        // H2/H3 cannot start an instruction pair.
        reject_pair(0xF800, 0xF800);
        reject_pair(0xE800, 0xF000);
    }
}

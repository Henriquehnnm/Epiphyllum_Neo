// SPDX-License-Identifier: MIT OR Apache-2.0

//! ARM11 `MPCore` (`ARMv6K`) decoder for Epiphyllum Neo.
//!
//! The crate decodes the 32-bit ARM instruction set and the 16-bit Thumb-1
//! instruction set used by the Nintendo 3DS ARM11 `MPCore`. It is deliberately
//! limited to decoding: instruction semantics, registers, memory, exceptions,
//! CP15 and scheduling belong to the interpreter and system actions.
//!
//! The decoder is allocation-free and has no third-party dependency. Every
//! decoded instruction preserves the raw encoding and the fields required by a
//! later interpreter.

#![forbid(unsafe_code)]

pub mod arm;
pub mod ir;
pub mod thumb;

pub use arm::{
    AluOp, ArmBarrier, ArmBlockTransfer, ArmBranch, ArmCoprocessor, ArmDataProcessing,
    ArmExtraLoadStore, ArmHint, ArmInstruction, ArmKind, ArmLoadStore, ArmMedia, ArmMisc,
    ArmMultiply, ArmMultiplyLong, ArmParallel, ArmSaturating, ArmSignedMultiply, ArmStatus,
    ArmSync, BarrierOp, BlockMode, BlockOp, CoprocessorKind, CoprocessorOp, ExtraLoadStoreOp,
    HalfwordMultiplyOp, Hint, MediaOp, MiscOp, MultiplyOp, ParallelOp, SaturatingOp,
    SignedMultiplyOp, StatusOp, SyncOp,
};
pub use ir::{
    Addressing, Condition, DecodeError, DecodeResult, InstructionSet, InstructionSize, Offset,
    Operand2, Register, Shift, ShiftType, ShiftedRegister,
};
pub use thumb::{
    ThumbAddress, ThumbBlockTransfer, ThumbBlockTransferOp, ThumbBranch, ThumbBranchExchange,
    ThumbBreakpoint, ThumbCps, ThumbDataOp, ThumbDataProcessing, ThumbExtend, ThumbInstruction,
    ThumbKind, ThumbLoadStore, ThumbLoadStoreOp, ThumbLongBranch, ThumbReverse, ThumbReverseOp,
    ThumbSetEndianness, ThumbSupervisorCall,
};

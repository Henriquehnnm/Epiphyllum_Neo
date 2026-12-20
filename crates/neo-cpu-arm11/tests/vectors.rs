// SPDX-License-Identifier: MIT OR Apache-2.0

//! Public known-encoding vectors for the `ARMv6K` decoder.
//!
//! Encodings are derived from the public ARM Architecture Reference Manual
//! (`ARM DDI 0406C.c`) encoding diagrams and pseudocode. Every vector asserts
//! the decoded fields, not only success, and undefined/unsupported encodings
//! are checked for deterministic rejection.

#![allow(clippy::panic)]

use neo_cpu_arm11::arm::decode as decode_arm;
use neo_cpu_arm11::thumb::decode as decode_thumb;
use neo_cpu_arm11::thumb::decode_pair;
use neo_cpu_arm11::{
    Addressing, AluOp, ArmInstruction, ArmKind, ArmLoadStore, Condition, CoprocessorKind,
    CoprocessorOp, DecodeError, InstructionSet, InstructionSize, Offset, Operand2, Register, Shift,
    ShiftType, ShiftedRegister, ThumbBlockTransferOp, ThumbDataOp, ThumbInstruction, ThumbKind,
    ThumbLoadStoreOp, ThumbReverseOp,
};

const R0: Register = Register::R0;
const R1: Register = Register::R1;
const R2: Register = Register::R2;
const R3: Register = Register::R3;
const R8: Register = Register::R8;
const SP: Register = Register::SP;
const LR: Register = Register::LR;
const PC: Register = Register::PC;

fn arm(word: u32) -> ArmInstruction {
    match decode_arm(word) {
        Ok(instruction) => instruction,
        Err(error) => panic!("0x{word:08X} rejected: {error}"),
    }
}

fn reject_arm(word: u32) {
    assert_eq!(
        decode_arm(word),
        Err(DecodeError::Undefined {
            set: InstructionSet::Arm,
            raw: word,
        }),
        "0x{word:08X} must be undefined"
    );
}

fn thumb(halfword: u16) -> ThumbInstruction {
    match decode_thumb(halfword) {
        Ok(instruction) => instruction,
        Err(error) => panic!("0x{halfword:04X} rejected: {error}"),
    }
}

fn reject_thumb(halfword: u16) {
    let raw = u32::from(halfword);
    assert_eq!(
        decode_thumb(halfword),
        Err(DecodeError::Undefined {
            set: InstructionSet::Thumb,
            raw,
        }),
        "0x{halfword:04X} must be undefined"
    );
}

fn pair(first: u16, second: u16) -> ThumbInstruction {
    match decode_pair(first, second) {
        Ok(instruction) => instruction,
        Err(error) => panic!("0x{first:04X} 0x{second:04X} rejected: {error}"),
    }
}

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

fn register_operand(reg: Register, shift: Option<Shift>) -> Operand2 {
    Operand2::Register(ShiftedRegister { reg, shift })
}

fn immediate_shift(kind: ShiftType, amount: u8) -> Shift {
    Shift::Immediate { kind, amount }
}

#[test]
fn arm_data_processing_vectors() {
    let vectors: [(u32, Condition, AluOp, bool, Register, Register, Operand2); 6] = [
        // MOV r0, #0
        (
            0xE3A0_0000,
            Condition::Al,
            AluOp::Mov,
            false,
            R0,
            R0,
            Operand2::Immediate(0),
        ),
        // MOV r0, #0xFF000000 (imm8 = 0xFF, rotate_imm = 4)
        (
            0xE3A0_04FF,
            Condition::Al,
            AluOp::Mov,
            false,
            R0,
            R0,
            Operand2::Immediate(0xFF00_0000),
        ),
        // ANDS r0, r1, r2
        (
            0xE011_0002,
            Condition::Al,
            AluOp::And,
            true,
            R0,
            R1,
            register_operand(R2, None),
        ),
        // ADDS r1, r2, r3, LSL #2
        (
            0xE092_1103,
            Condition::Al,
            AluOp::Add,
            true,
            R1,
            R2,
            register_operand(R3, Some(immediate_shift(ShiftType::Lsl, 2))),
        ),
        // CMP r1, #1
        (
            0xE351_0001,
            Condition::Al,
            AluOp::Cmp,
            true,
            R0,
            R1,
            Operand2::Immediate(1),
        ),
        // MOVEQ r0, #1
        (
            0x03A0_0001,
            Condition::Eq,
            AluOp::Mov,
            false,
            R0,
            R0,
            Operand2::Immediate(1),
        ),
    ];

    for (raw, condition, operation, set_flags, destination, first, second) in vectors {
        let instruction = arm(raw);
        assert_eq!(instruction.raw(), raw);
        assert_eq!(instruction.condition(), condition);
        match instruction.kind {
            ArmKind::DataProcessing(data) => {
                assert_eq!(data.condition, condition);
                assert_eq!(data.operation, operation);
                assert_eq!(data.set_flags, set_flags);
                assert_eq!(data.destination, destination);
                assert_eq!(data.first, first);
                assert_eq!(data.second, second);
            }
            other => panic!("0x{raw:08X}: unexpected {other:?}"),
        }
    }
}

#[test]
fn arm_multiply_and_branch_vectors() {
    // MUL r0, r1, r2 (A = 0, S = 0, Rd = r0, Rn = r0, Rs = r2, Rm = r1).
    let mul = arm(0xE000_0291);
    match mul.kind {
        ArmKind::Multiply(multiply) => {
            assert_eq!(multiply.condition, Condition::Al);
            assert_eq!(multiply.operation, neo_cpu_arm11::MultiplyOp::Mul);
            assert!(!multiply.set_flags);
            assert_eq!(multiply.destination, R0);
            assert_eq!(multiply.accumulator, R0);
            assert_eq!(multiply.multiplicand, R1);
            assert_eq!(multiply.multiplier, R2);
        }
        other => panic!("unexpected {other:?}"),
    }

    // B .+8
    match arm(0xEA00_0002).kind {
        ArmKind::Branch(branch) => {
            assert_eq!(branch.condition, Condition::Al);
            assert!(!branch.link);
            assert!(!branch.exchange);
            assert_eq!(branch.offset, 8);
        }
        other => panic!("unexpected {other:?}"),
    }

    // BL .+8
    match arm(0xEB00_0002).kind {
        ArmKind::Branch(branch) => {
            assert_eq!(branch.condition, Condition::Al);
            assert!(branch.link);
            assert!(!branch.exchange);
            assert_eq!(branch.offset, 8);
        }
        other => panic!("unexpected {other:?}"),
    }

    // BLX .+8 (unconditional encoding, H = 0)
    match arm(0xFA00_0002).kind {
        ArmKind::Branch(branch) => {
            assert_eq!(branch.condition, Condition::Nv);
            assert!(branch.link);
            assert!(branch.exchange);
            assert_eq!(branch.offset, 8);
        }
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn arm_load_store_and_block_vectors() {
    let lookup = arm(0xE591_0004); // LDR r0, [r1, #4]
    assert_eq!(lookup.condition(), Condition::Al);
    match lookup.kind {
        ArmKind::LoadStore(ArmLoadStore {
            condition,
            load,
            byte,
            target,
            addressing,
            literal,
            unprivileged,
        }) => {
            assert_eq!(condition, Condition::Al);
            assert!(load);
            assert!(!byte);
            assert_eq!(target, R0);
            assert_eq!(
                addressing,
                Addressing {
                    base: R1,
                    offset: Offset::Immediate(4),
                    add: true,
                    pre_indexed: true,
                    writeback: false,
                }
            );
            assert!(!literal);
            assert!(!unprivileged);
        }
        other => panic!("unexpected {other:?}"),
    }

    // LDR r0, [pc, #8]
    match arm(0xE59F_0008).kind {
        ArmKind::LoadStore(load) => {
            assert_eq!(load.addressing.base, PC);
            assert_eq!(load.addressing.offset, Offset::Immediate(8));
            assert!(load.literal);
        }
        other => panic!("unexpected {other:?}"),
    }

    // STMDB sp!, {r4, lr} (standard ARMv6K prologue)
    match arm(0xE92D_4010).kind {
        ArmKind::BlockTransfer(block) => {
            assert_eq!(block.operation, neo_cpu_arm11::BlockOp::Store);
            assert_eq!(block.mode, neo_cpu_arm11::BlockMode::DecrementBefore);
            assert_eq!(block.base, SP);
            assert_eq!(block.registers, 0x4010);
            assert!(block.writeback);
            assert!(!block.user_registers);
            assert!(!block.exception_return);
        }
        other => panic!("unexpected {other:?}"),
    }

    // LDMIA r0!, {r1, r2}
    match arm(0xE8B0_0006).kind {
        ArmKind::BlockTransfer(block) => {
            assert_eq!(block.operation, neo_cpu_arm11::BlockOp::Load);
            assert_eq!(block.mode, neo_cpu_arm11::BlockMode::IncrementAfter);
            assert_eq!(block.base, R0);
            assert_eq!(block.registers, 0b110);
            assert!(block.writeback);
        }
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn arm_status_and_coprocessor_vectors() {
    // MRS r0, CPSR
    match arm(0xE10F_0000).kind {
        ArmKind::Status(status) => {
            assert_eq!(status.operation, neo_cpu_arm11::StatusOp::MoveFrom);
            assert!(!status.spsr);
            assert_eq!(status.target, R0);
        }
        other => panic!("unexpected {other:?}"),
    }

    // MCR p10, 0, r0, c0, c0, 0: VFPv2 coprocessor class.
    match arm(0xEE00_0A10).kind {
        ArmKind::Coprocessor(coprocessor) => {
            assert_eq!(coprocessor.condition, Condition::Al);
            assert_eq!(coprocessor.operation, CoprocessorOp::RegisterToCoprocessor);
            match coprocessor.kind {
                CoprocessorKind::Register {
                    coprocessor: number,
                    load,
                    opcode1,
                    opcode2,
                    target,
                    source,
                    operand,
                } => {
                    assert_eq!(number, 10);
                    assert!(!load);
                    assert_eq!(opcode1, 0);
                    assert_eq!(opcode2, 0);
                    assert_eq!(target, R0);
                    assert_eq!(source, 0);
                    assert_eq!(operand, 0);
                }
                other => panic!("unexpected {other:?}"),
            }
        }
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn arm_undefined_and_unsupported_vectors() {
    let vectors = [
        0xE300_0000, // MOVW (ARMv6T2)
        0xE340_0000, // MOVT (ARMv6T2)
        0xE060_3291, // MLS (ARMv6T2)
        0xE6FF_0F31, // RBIT (ARMv6T2)
        0xE710_0211, // SDIV (ARMv7)
        0xE730_0211, // UDIV (ARMv7)
        0xFB00_0100, // BLX (immediate) with H == 1: UNDEFINED in ARM state
        0xFC10_0A00, // unconditional coprocessor cp10: UNDEFINED
        0xE4B1_D004, // LDRT with r13: UNPREDICTABLE
        0xE12F_FF1F, // BX with r15: UNPREDICTABLE
        0xE89F_0006, // LDM with r15 base: UNPREDICTABLE
        0xE8B0_0000, // LDM with empty register list: UNPREDICTABLE
        0xFFF0_0000, // SVC with cond == 1111 is not an ARMv6K encoding
    ];
    for word in vectors {
        reject_arm(word);
        // Deterministic rejection on repeated calls.
        reject_arm(word);
    }
}

#[test]
fn thumb_shift_and_low_register_vectors() {
    // LSLS r0, r1, #1
    match thumb(0x0048).kind {
        ThumbKind::DataProcessing(data) => {
            assert_eq!(data.operation, ThumbDataOp::Mov);
            assert!(data.set_flags);
            assert_eq!(data.destination, R0);
            assert_eq!(data.first, R0);
            assert_eq!(
                data.second,
                register_operand(R1, Some(immediate_shift(ShiftType::Lsl, 1)))
            );
        }
        other => panic!("unexpected {other:?}"),
    }

    // LSRS r0, r1, #32 (imm5 == 0 encodes a 32-bit shift)
    match thumb(0x0808).kind {
        ThumbKind::DataProcessing(data) => {
            assert_eq!(data.operation, ThumbDataOp::Mov);
            assert_eq!(
                data.second,
                register_operand(R1, Some(immediate_shift(ShiftType::Lsr, 32)))
            );
        }
        other => panic!("unexpected {other:?}"),
    }

    // ASRS r0, r1, #2
    match thumb(0x1088).kind {
        ThumbKind::DataProcessing(data) => {
            assert_eq!(
                data.second,
                register_operand(R1, Some(immediate_shift(ShiftType::Asr, 2)))
            );
        }
        other => panic!("unexpected {other:?}"),
    }

    // MOVS r0, r1 (LSL #0 special case)
    match thumb(0x0008).kind {
        ThumbKind::DataProcessing(data) => {
            assert_eq!(data.operation, ThumbDataOp::Mov);
            assert!(data.set_flags);
            assert_eq!(data.destination, R0);
            assert_eq!(data.first, R0);
            assert_eq!(data.second, register_operand(R1, None));
        }
        other => panic!("unexpected {other:?}"),
    }

    let low_vectors: [(u16, ThumbDataOp, Register, Register, Operand2); 5] = [
        // ADDS r0, r1, r2
        (0x1888, ThumbDataOp::Add, R0, R1, register_operand(R2, None)),
        // SUBS r0, r1, r2
        (0x1A88, ThumbDataOp::Sub, R0, R1, register_operand(R2, None)),
        // ADDS r0, r1, #1
        (0x1C48, ThumbDataOp::Add, R0, R1, Operand2::Immediate(1)),
        // SUBS r0, r1, #1
        (0x1E48, ThumbDataOp::Sub, R0, R1, Operand2::Immediate(1)),
        // MOVS r0, #255
        (0x20FF, ThumbDataOp::Mov, R0, R0, Operand2::Immediate(255)),
    ];
    for (halfword, operation, destination, first, second) in low_vectors {
        let instruction = thumb(halfword);
        assert_eq!(instruction.raw(), u32::from(halfword));
        assert_eq!(instruction.size(), InstructionSize::Halfword);
        match instruction.kind {
            ThumbKind::DataProcessing(data) => {
                assert_eq!(data.operation, operation);
                assert!(data.set_flags);
                assert_eq!(data.destination, destination);
                assert_eq!(data.first, first);
                assert_eq!(data.second, second);
            }
            other => panic!("0x{halfword:04X}: unexpected {other:?}"),
        }
    }
}

#[test]
fn thumb_alu_high_register_and_branch_exchange_vectors() {
    // EORS r0, r1
    match thumb(0x4048).kind {
        ThumbKind::DataProcessing(data) => {
            assert_eq!(data.operation, ThumbDataOp::Eor);
            assert!(data.set_flags);
            assert_eq!(data.destination, R0);
            assert_eq!(data.first, R0);
            assert_eq!(data.second, register_operand(R1, None));
        }
        other => panic!("unexpected {other:?}"),
    }

    // MULS r0, r1, r0
    match thumb(0x4348).kind {
        ThumbKind::DataProcessing(data) => {
            assert_eq!(data.operation, ThumbDataOp::Mul);
            assert_eq!(data.destination, R0);
            assert_eq!(data.first, R1);
            assert_eq!(data.second, register_operand(R0, None));
        }
        other => panic!("unexpected {other:?}"),
    }

    // ADD r0, r8 (high registers, no flag update)
    match thumb(0x4440).kind {
        ThumbKind::DataProcessing(data) => {
            assert_eq!(data.operation, ThumbDataOp::Add);
            assert!(!data.set_flags);
            assert_eq!(data.destination, R0);
            assert_eq!(data.first, R0);
            assert_eq!(data.second, register_operand(R8, None));
        }
        other => panic!("unexpected {other:?}"),
    }

    // MOV r0, r8 (high registers, no flag update)
    match thumb(0x4640).kind {
        ThumbKind::DataProcessing(data) => {
            assert_eq!(data.operation, ThumbDataOp::Mov);
            assert!(!data.set_flags);
            assert_eq!(data.destination, R0);
            assert_eq!(data.first, R0);
            assert_eq!(data.second, register_operand(R8, None));
        }
        other => panic!("unexpected {other:?}"),
    }

    // BX lr
    match thumb(0x4770).kind {
        ThumbKind::BranchExchange(branch) => {
            assert!(!branch.link);
            assert_eq!(branch.register, LR);
        }
        other => panic!("unexpected {other:?}"),
    }

    // BLX r1 (register)
    match thumb(0x4788).kind {
        ThumbKind::BranchExchange(branch) => {
            assert!(branch.link);
            assert_eq!(branch.register, R1);
        }
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn thumb_load_store_vectors() {
    let offsets: [(u16, ThumbLoadStoreOp); 8] = [
        (0x5088, ThumbLoadStoreOp::StoreWord),
        (0x5288, ThumbLoadStoreOp::StoreHalfword),
        (0x5488, ThumbLoadStoreOp::StoreByte),
        (0x5688, ThumbLoadStoreOp::LoadSignedByte),
        (0x5888, ThumbLoadStoreOp::LoadWord),
        (0x5A88, ThumbLoadStoreOp::LoadHalfword),
        (0x5C88, ThumbLoadStoreOp::LoadByte),
        (0x5E88, ThumbLoadStoreOp::LoadSignedHalfword),
    ];
    for (halfword, operation) in offsets {
        match thumb(halfword).kind {
            ThumbKind::LoadStore(load) => {
                assert_eq!(load.operation, operation);
                assert_eq!(load.target, R0);
                assert_eq!(
                    load.addressing,
                    Addressing {
                        base: R1,
                        offset: Offset::Register(ShiftedRegister {
                            reg: R2,
                            shift: None,
                        }),
                        add: true,
                        pre_indexed: true,
                        writeback: false,
                    }
                );
                assert!(!load.literal);
            }
            other => panic!("0x{halfword:04X}: unexpected {other:?}"),
        }
    }

    // LDR r0, [r1, #4]
    match thumb(0x6848).kind {
        ThumbKind::LoadStore(load) => {
            assert_eq!(load.operation, ThumbLoadStoreOp::LoadWord);
            assert_eq!(load.target, R0);
            assert_eq!(load.addressing.base, R1);
            assert_eq!(load.addressing.offset, Offset::Immediate(4));
        }
        other => panic!("unexpected {other:?}"),
    }

    // STR r0, [sp, #16]
    match thumb(0x9004).kind {
        ThumbKind::LoadStore(load) => {
            assert_eq!(load.operation, ThumbLoadStoreOp::StoreWord);
            assert_eq!(load.target, R0);
            assert_eq!(load.addressing.base, SP);
            assert_eq!(load.addressing.offset, Offset::Immediate(16));
        }
        other => panic!("unexpected {other:?}"),
    }

    // LDR r0, [pc, #32] (literal, Align(PC, 4) applied by the interpreter)
    match thumb(0x4808).kind {
        ThumbKind::LoadStore(load) => {
            assert_eq!(load.operation, ThumbLoadStoreOp::LoadWord);
            assert_eq!(load.target, R0);
            assert_eq!(load.addressing.base, PC);
            assert_eq!(load.addressing.offset, Offset::Immediate(32));
            assert!(load.literal);
        }
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn thumb_extend_reverse_address_and_block_vectors() {
    let extends: [(u16, bool, bool); 4] = [
        (0xB208, true, true),
        (0xB248, true, false),
        (0xB288, false, true),
        (0xB2C8, false, false),
    ];
    for (halfword, signed, halfword_extension) in extends {
        match thumb(halfword).kind {
            ThumbKind::Extend(extend) => {
                assert_eq!(extend.signed, signed);
                assert_eq!(extend.halfword, halfword_extension);
                assert_eq!(extend.source, R1);
                assert_eq!(extend.destination, R0);
            }
            other => panic!("0x{halfword:04X}: unexpected {other:?}"),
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
                assert_eq!(reverse.source, R1);
                assert_eq!(reverse.destination, R0);
            }
            other => panic!("0x{halfword:04X}: unexpected {other:?}"),
        }
    }

    // ADR r0, .+32
    assert_eq!(
        thumb(0xA008).kind,
        ThumbKind::Address(neo_cpu_arm11::ThumbAddress::PcRelative {
            destination: R0,
            offset: 32,
        })
    );
    // ADD r0, sp, #32
    assert_eq!(
        thumb(0xA808).kind,
        ThumbKind::Address(neo_cpu_arm11::ThumbAddress::SpRelative {
            destination: R0,
            offset: 32,
        })
    );
    // ADD sp, #16 and SUB sp, #16
    assert_eq!(
        thumb(0xB004).kind,
        ThumbKind::Address(neo_cpu_arm11::ThumbAddress::AdjustSp {
            subtract: false,
            offset: 16,
        })
    );
    assert_eq!(
        thumb(0xB084).kind,
        ThumbKind::Address(neo_cpu_arm11::ThumbAddress::AdjustSp {
            subtract: true,
            offset: 16,
        })
    );

    // PUSH {r3, lr}
    match thumb(0xB508).kind {
        ThumbKind::BlockTransfer(block) => {
            assert_eq!(block.operation, ThumbBlockTransferOp::Push);
            assert_eq!(block.base, SP);
            assert_eq!(block.registers, (1 << 3) | (1 << 14));
            assert!(block.writeback);
        }
        other => panic!("unexpected {other:?}"),
    }
    // POP {r3, pc}
    match thumb(0xBD08).kind {
        ThumbKind::BlockTransfer(block) => {
            assert_eq!(block.operation, ThumbBlockTransferOp::Pop);
            assert_eq!(block.base, SP);
            assert_eq!(block.registers, (1 << 3) | (1 << 15));
            assert!(block.writeback);
        }
        other => panic!("unexpected {other:?}"),
    }
    // STMIA r1!, {r3}
    match thumb(0xC108).kind {
        ThumbKind::BlockTransfer(block) => {
            assert_eq!(block.operation, ThumbBlockTransferOp::StoreMultiple);
            assert_eq!(block.base, R1);
            assert_eq!(block.registers, 1 << 3);
            assert!(block.writeback);
        }
        other => panic!("unexpected {other:?}"),
    }
    // LDMIA r1, {r1}: base in list disables writeback on ARMv6K.
    match thumb(0xC902).kind {
        ThumbKind::BlockTransfer(block) => {
            assert_eq!(block.operation, ThumbBlockTransferOp::LoadMultiple);
            assert_eq!(block.base, R1);
            assert_eq!(block.registers, 1 << 1);
            assert!(!block.writeback);
        }
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn thumb_branch_system_and_pair_vectors() {
    // BEQ .-4
    match thumb(0xD0FE).kind {
        ThumbKind::Branch(branch) => {
            assert_eq!(branch.condition, Condition::Eq);
            assert_eq!(branch.offset, -4);
        }
        other => panic!("unexpected {other:?}"),
    }
    // B .-4 (unconditional Thumb-1 branch)
    match thumb(0xE7FE).kind {
        ThumbKind::Branch(branch) => {
            assert_eq!(branch.condition, Condition::Al);
            assert_eq!(branch.offset, -4);
        }
        other => panic!("unexpected {other:?}"),
    }
    // SVC #0x12
    match thumb(0xDF12).kind {
        ThumbKind::SupervisorCall(svc) => assert_eq!(svc.immediate, 0x12),
        other => panic!("unexpected {other:?}"),
    }
    // SETEND BE and SETEND LE
    match thumb(0xB658).kind {
        ThumbKind::SetEndianness(setend) => assert!(setend.big_endian),
        other => panic!("unexpected {other:?}"),
    }
    match thumb(0xB650).kind {
        ThumbKind::SetEndianness(setend) => assert!(!setend.big_endian),
        other => panic!("unexpected {other:?}"),
    }
    // CPSIE if
    match thumb(0xB663).kind {
        ThumbKind::Cps(cps) => {
            assert!(cps.enable);
            assert!(!cps.disable);
            assert!(!cps.affect_a);
            assert!(cps.affect_i);
            assert!(cps.affect_f);
        }
        other => panic!("unexpected {other:?}"),
    }
    // BKPT #0x12
    match thumb(0xBE12).kind {
        ThumbKind::Breakpoint(breakpoint) => {
            assert_eq!(breakpoint.immediate, 0x12);
        }
        other => panic!("unexpected {other:?}"),
    }

    let pairs: [(u16, u16, bool, i32); 4] = [
        (0xF000, 0xF802, false, 4),  // BL .+4
        (0xF7FF, 0xFFFF, false, -2), // BL .-2
        (0xF000, 0xE802, true, 4),   // BLX .+4
        (0xF7FF, 0xEFFE, true, -4),  // BLX .-4
    ];
    for (first, second, exchange, offset) in pairs {
        let instruction = pair(first, second);
        let raw = (u32::from(first) << 16) | u32::from(second);
        assert_eq!(instruction.raw(), raw);
        assert_eq!(instruction.size(), InstructionSize::Word);
        match instruction.kind {
            ThumbKind::LongBranch(branch) => {
                assert!(branch.link);
                assert_eq!(branch.exchange, exchange);
                assert_eq!(branch.offset, offset);
            }
            other => panic!("0x{raw:08X}: unexpected {other:?}"),
        }
    }
}

#[test]
fn thumb_truncated_and_undefined_vectors() {
    // First halfword of a pair passed alone needs another halfword.
    assert_eq!(
        decode_thumb(0xF000),
        Err(DecodeError::Truncated {
            set: InstructionSet::Thumb,
            needed: InstructionSize::Halfword,
        })
    );

    let undefined_halfwords = [
        0xB100, // CBZ (Thumb-2)
        0xB900, // CBNZ (Thumb-2)
        0xBF00, // IT/NOP encoding (ARMv6T2/v7)
        0xBA80, // Unallocated
        0xDE00, // UDF (condition 1110)
        0x4400, // ADD low-low (high-register form is UNPREDICTABLE on ARMv6K)
        0x47F8, // BLX pc: UNPREDICTABLE
        0xB400, // PUSH with empty register list: UNPREDICTABLE
        0xB660, // CPS with A:I:F == 000: UNPREDICTABLE
        0xE800, // Orphan H3 second halfword
        0xF800, // Orphan H2 second halfword
    ];
    for halfword in undefined_halfwords {
        reject_thumb(halfword);
        reject_thumb(halfword);
    }

    let undefined_pairs = [
        (0xF000, 0xE801), // BLX with op == 1: architecturally UNDEFINED
        (0xF000, 0xBF00), // H1 followed by a non-pair halfword
        (0xF000, 0xA000), // H1 followed by a Thumb-2 first halfword
        (0xF000, 0x0000), // H1 followed by an unrelated halfword
        (0xF800, 0xF800), // H2 cannot start an instruction
        (0xE800, 0xF000), // H3 cannot start an instruction
    ];
    for (first, second) in undefined_pairs {
        reject_pair(first, second);
        reject_pair(first, second);
    }
}

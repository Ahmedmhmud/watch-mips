use std::fmt;

use crate::isa::{BranchOp, IOp, Instruction, ROp, Register};
use crate::opcodes::{
    FUNCT_ADD, FUNCT_AND, FUNCT_NOR, FUNCT_OR, FUNCT_SLT, FUNCT_SUB, FUNCT_SYS, FUNCT_XOR, OP_ADDI,
    OP_ANDI, OP_BEQ, OP_BNE, OP_J, OP_LW, OP_ORI, OP_R_TYPE, OP_SLTI, OP_SW,
};

/// Errors produced while encoding an instruction into a machine word.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EncodeError {
    /// `pc` is not a multiple of four.
    PcMisaligned { pc: u32 },
    /// A branch or jump target is not a multiple of four.
    TargetMisaligned { target: u32 },
    /// The branch offset does not fit in the signed 16-bit field, in words.
    BranchOutOfRange { offset: i64 },
    /// The jump target is outside the 256 MiB region reached from `pc + 4`.
    JumpRegionMismatch { pc: u32, target: u32 },
    /// The immediate does not fit the instruction's 16-bit field.
    ImmediateOutOfRange { value: i32 },
}

impl fmt::Display for EncodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PcMisaligned { pc } => {
                write!(f, "program counter {pc:#010X} is not word-aligned")
            }
            Self::TargetMisaligned { target } => {
                write!(f, "target address {target:#010X} is not word-aligned")
            }
            Self::BranchOutOfRange { offset } => {
                write!(f, "branch offset {offset} words is outside -32768..=32767")
            }
            Self::JumpRegionMismatch { pc, target } => write!(
                f,
                "jump target {target:#010X} is not in the same 256 MiB region as pc {pc:#010X}"
            ),
            Self::ImmediateOutOfRange { value } => {
                write!(f, "immediate {value} does not fit in 16 bits")
            }
        }
    }
}

impl std::error::Error for EncodeError {}

/// Encodes `instruction` as it would appear at address `pc`.
///
/// `pc` is the address of the instruction itself, not of the next instruction.
pub fn encode(instruction: Instruction, pc: u32) -> Result<u32, EncodeError> {
    if pc % 4 != 0 {
        return Err(EncodeError::PcMisaligned { pc });
    }

    match instruction {
        Instruction::R { op, rd, rs, rt } => Ok(encode_r(op, rd, rs, rt)),
        Instruction::I { op, rt, rs, imm } => encode_i(op, rt, rs, imm),
        Instruction::Branch { op, rs, rt, target } => encode_branch(op, rs, rt, target, pc),
        Instruction::Jump { target } => encode_jump(target, pc),
        Instruction::Syscall => Ok(((OP_R_TYPE as u32) << 26) | FUNCT_SYS as u32),
    }
}

fn encode_r(op: ROp, rd: Register, rs: Register, rt: Register) -> u32 {
    let funct = match op {
        ROp::Add => FUNCT_ADD,
        ROp::Sub => FUNCT_SUB,
        ROp::And => FUNCT_AND,
        ROp::Or => FUNCT_OR,
        ROp::Slt => FUNCT_SLT,
        ROp::Nor => FUNCT_NOR,
        ROp::Xor => FUNCT_XOR,
    };

    ((OP_R_TYPE as u32) << 26)
        | ((rs.index() as u32) << 21)
        | ((rt.index() as u32) << 16)
        | ((rd.index() as u32) << 11)
        | funct as u32
}

fn encode_i(op: IOp, rt: Register, rs: Register, imm: i32) -> Result<u32, EncodeError> {
    let (opcode, min, max) = match op {
        IOp::Addi => (OP_ADDI, -32768, 32767),
        IOp::Slti => (OP_SLTI, -32768, 32767),
        IOp::Andi => (OP_ANDI, 0, 0xFFFF),
        IOp::Ori => (OP_ORI, 0, 0xFFFF),
        IOp::Lw => (OP_LW, -32768, 32767),
        IOp::Sw => (OP_SW, -32768, 32767),
    };

    if !(min..=max).contains(&imm) {
        return Err(EncodeError::ImmediateOutOfRange { value: imm });
    }

    Ok(((opcode as u32) << 26)
        | ((rs.index() as u32) << 21)
        | ((rt.index() as u32) << 16)
        | (imm as u32 & 0xFFFF))
}

fn encode_branch(
    op: BranchOp,
    rs: Register,
    rt: Register,
    target: u32,
    pc: u32,
) -> Result<u32, EncodeError> {
    let opcode = match op {
        BranchOp::Beq => OP_BEQ,
        BranchOp::Bne => OP_BNE,
    };

    if target % 4 != 0 {
        return Err(EncodeError::TargetMisaligned { target });
    }

    let next_pc = pc.wrapping_add(4);
    let offset = (target as i64 - next_pc as i64) / 4;

    if !(-32768..=32767).contains(&offset) {
        return Err(EncodeError::BranchOutOfRange { offset });
    }

    Ok(((opcode as u32) << 26)
        | ((rs.index() as u32) << 21)
        | ((rt.index() as u32) << 16)
        | (offset as u32 & 0xFFFF))
}

fn encode_jump(target: u32, pc: u32) -> Result<u32, EncodeError> {
    if target % 4 != 0 {
        return Err(EncodeError::TargetMisaligned { target });
    }

    let next_pc = pc.wrapping_add(4);

    if target & 0xF000_0000 != next_pc & 0xF000_0000 {
        return Err(EncodeError::JumpRegionMismatch { pc, target });
    }

    Ok(((OP_J as u32) << 26) | ((target >> 2) & 0x03FF_FFFF))
}

#[cfg(test)]
mod tests {
    use super::{EncodeError, encode};
    use crate::asm::decode::decode;
    use crate::asm::parser::parse;
    use crate::isa::{BranchOp, IOp, Instruction, Register};

    fn asm(source: &str, pc: u32) -> u32 {
        encode(parse(source).unwrap(), pc).unwrap()
    }

    fn asm_err(source: &str, pc: u32) -> EncodeError {
        encode(parse(source).unwrap(), pc).unwrap_err()
    }

    fn reg(index: u8) -> Register {
        Register::from_index(index).unwrap()
    }

    #[test]
    fn encodes_r_type() {
        assert_eq!(asm("add $t0, $t1, $t2", 0), 0x012A_4020);
        assert_eq!(asm("sub $t0, $t1, $t2", 0), 0x012A_4022);
        assert_eq!(asm("and $s0, $s1, $s2", 0), 0x0232_8024);
        assert_eq!(asm("or $t0, $t1, $t2", 0), 0x012A_4025);
        assert_eq!(asm("xor $t0, $t1, $t2", 0), 0x012A_4026);
        assert_eq!(asm("nor $t0, $t1, $t2", 0), 0x012A_4027);
        assert_eq!(asm("slt $t0, $t1, $t2", 0), 0x012A_402A);
    }

    #[test]
    fn encodes_i_type() {
        assert_eq!(asm("addi $t0, $t1, -16", 0), 0x2128_FFF0);
        assert_eq!(asm("slti $t0, $t1, 32767", 0), 0x2928_7FFF);
        assert_eq!(asm("andi $t0, $t1, 0xFFFF", 0), 0x3128_FFFF);
        assert_eq!(asm("ori $t0, $t1, 0", 0), 0x3528_0000);
    }

    #[test]
    fn encodes_load_store() {
        assert_eq!(asm("lw $t0, 8($sp)", 0), 0x8FA8_0008);
        assert_eq!(asm("sw $t0, -4($sp)", 0), 0xAFA8_FFFC);
    }

    #[test]
    fn encodes_branch() {
        assert_eq!(asm("beq $t0, $t1, 0x1004", 0x1000), 0x1109_0000);
        assert_eq!(asm("bne $t0, $t1, 0x0FFC", 0x1000), 0x1509_FFFE);
        assert_eq!(asm("beq $t0, $t1, 4096", 0), 0x1109_03FF);
    }

    #[test]
    fn encodes_jump() {
        assert_eq!(asm("j 0x00400000", 0), 0x0810_0000);
        assert_eq!(asm("j 0x00400100", 0x0040_0000), 0x0810_0040);
    }

    #[test]
    fn encodes_syscall() {
        assert_eq!(asm("syscall", 0), 0x0000_000C);
        assert_eq!(asm("syscall", 0x0040_0000), 0x0000_000C);

        let fields = decode(asm("syscall", 0));

        assert_eq!(fields.opcode, 0x00);
        assert_eq!(fields.funct, 0x0C);
    }

    #[test]
    fn encodes_ra_in_every_register_field() {
        assert_eq!(asm("add $ra, $ra, $ra", 0), 0x03FF_F820);
        assert_eq!(asm("lw $ra, 0($ra)", 0), 0x8FFF_0000);
        assert_eq!(asm("beq $ra, $ra, 4", 0), 0x13FF_0000);
    }

    #[test]
    fn decode_recovers_encoded_fields() {
        let fields = decode(asm("addi $s3, $s4, -2", 0));

        assert_eq!(fields.opcode, 0x08);
        assert_eq!(fields.rs, reg(20));
        assert_eq!(fields.rt, reg(19));
        assert_eq!(fields.imm16, 0xFFFE);
        assert_eq!(fields.funct, 0x3E);

        let fields = decode(asm("add $t0, $t1, $t2", 0));

        assert_eq!(fields.opcode, 0x00);
        assert_eq!(fields.rs, reg(9));
        assert_eq!(fields.rt, reg(10));
        assert_eq!(fields.rd, reg(8));
        assert_eq!(fields.funct, 0x20);
        assert_eq!(fields.imm16, 0x4020);
    }

    #[test]
    fn rejects_misaligned_pc() {
        assert_eq!(
            asm_err("add $t0, $t1, $t2", 2),
            EncodeError::PcMisaligned { pc: 2 }
        );
        assert_eq!(
            asm_err("j 0x00400000", 6),
            EncodeError::PcMisaligned { pc: 6 }
        );
    }

    #[test]
    fn accepts_branch_offsets_at_the_boundary() {
        let pc = 0x0010_0000;

        assert_eq!(asm("beq $t0, $t1, 0x00120000", pc), 0x1109_7FFF);
        assert_eq!(asm("beq $t0, $t1, 0x000E0004", pc), 0x1109_8000);
    }

    #[test]
    fn rejects_branch_offsets_past_the_boundary() {
        let pc = 0x0010_0000;

        assert_eq!(
            asm_err("beq $t0, $t1, 0x00120004", pc),
            EncodeError::BranchOutOfRange { offset: 32768 }
        );
        assert_eq!(
            asm_err("beq $t0, $t1, 0x000E0000", pc),
            EncodeError::BranchOutOfRange { offset: -32769 }
        );
    }

    #[test]
    fn rejects_far_branch_at_pc_zero() {
        assert_eq!(
            asm_err("beq $t0, $t1, 0x00100000", 0),
            EncodeError::BranchOutOfRange { offset: 262143 }
        );
    }

    #[test]
    fn rejects_cross_region_jump() {
        assert_eq!(
            asm_err("j 0x10000000", 0),
            EncodeError::JumpRegionMismatch {
                pc: 0,
                target: 0x1000_0000,
            }
        );
    }

    #[test]
    fn rejects_misaligned_target() {
        let instruction = Instruction::Branch {
            op: BranchOp::Beq,
            rs: reg(8),
            rt: reg(9),
            target: 0x1002,
        };

        assert_eq!(
            encode(instruction, 0x1000),
            Err(EncodeError::TargetMisaligned { target: 0x1002 })
        );

        let instruction = Instruction::Jump { target: 0x1002 };

        assert_eq!(
            encode(instruction, 0),
            Err(EncodeError::TargetMisaligned { target: 0x1002 })
        );
    }

    #[test]
    fn rejects_out_of_range_immediates() {
        let out_of_range = Instruction::I {
            op: IOp::Addi,
            rt: reg(8),
            rs: reg(9),
            imm: 32768,
        };

        assert_eq!(
            encode(out_of_range, 0),
            Err(EncodeError::ImmediateOutOfRange { value: 32768 })
        );

        let negative_and = Instruction::I {
            op: IOp::Andi,
            rt: reg(8),
            rs: reg(9),
            imm: -1,
        };

        assert_eq!(
            encode(negative_and, 0),
            Err(EncodeError::ImmediateOutOfRange { value: -1 })
        );
    }
}

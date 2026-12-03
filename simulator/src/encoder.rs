use crate::isa::{BranchOp, IOp, Instruction, ROp, Register};

pub fn encode(instruction: &Instruction, pc: u32) -> u32 {
    match *instruction {
        Instruction::R { op, rd, rs, rt } => encode_r(op, rd, rs, rt),
        Instruction::I { op, rt, rs, imm } => encode_i(op, rt, rs, imm),
        Instruction::Branch { op, rs, rt, target } => encode_branch(op, rs, rt, target, pc),
        Instruction::Jump { target } => encode_jump(target),
    }
}

fn encode_r(op: ROp, rd: Register, rs: Register, rt: Register) -> u32 {
    let funct: u32 = match op {
        ROp::Add => 0x20,
        ROp::Sub => 0x22,
        ROp::And => 0x24,
        ROp::Or => 0x25,
        ROp::Slt => 0x2A,
        ROp::Nor => 0x27,
        ROp::Xor => 0x26,
    };

    ((rs.index() as u32) << 21) | ((rt.index() as u32) << 16) | ((rd.index() as u32) << 11) | funct
}

fn encode_i(op: IOp, rt: Register, rs: Register, imm: i32) -> u32 {
    let opcode: u32 = match op {
        IOp::Addi => 0x08,
        IOp::Slti => 0x0A,
        IOp::Andi => 0x0C,
        IOp::Ori => 0x0D,
        IOp::Lw => 0x23,
        IOp::Sw => 0x2B,
    };

    (opcode << 26)
        | ((rs.index() as u32) << 21)
        | ((rt.index() as u32) << 16)
        | (imm as u32 & 0xFFFF)
}

fn encode_branch(op: BranchOp, rs: Register, rt: Register, target: u32, pc: u32) -> u32 {
    let opcode: u32 = match op {
        BranchOp::Beq => 0x04,
        BranchOp::Bne => 0x05,
    };

    let offset = (target as i64 - (pc as i64 + 4)) / 4;

    (opcode << 26)
        | ((rs.index() as u32) << 21)
        | ((rt.index() as u32) << 16)
        | (offset as u32 & 0xFFFF)
}

fn encode_jump(target: u32) -> u32 {
    (0x02u32 << 26) | ((target >> 2) & 0x03FF_FFFF)
}

#[cfg(test)]
mod tests {
    use super::encode;
    use crate::parser::parse;

    fn asm(source: &str, pc: u32) -> u32 {
        encode(&parse(source).unwrap(), pc)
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
    }
}

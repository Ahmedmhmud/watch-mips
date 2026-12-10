#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize)]
pub struct Register(u8);

impl Register {
    pub const fn from_index(index: u8) -> Option<Register> {
        if index < 32 {
            Some(Register(index))
        } else {
            None
        }
    }

    /// Builds a register from the low five bits of a decoded field.
    pub(crate) const fn from_bits(bits: u8) -> Register {
        Register(bits & 0x1F)
    }

    pub const fn index(self) -> u8 {
        self.0
    }

    /// Accepts `"$t0"`, `"t0"`, and `"$8"`. The parser enforces the leading `$`.
    pub(crate) fn from_name(name: &str) -> Option<Register> {
        let name = name.strip_prefix('$').unwrap_or(name);
        if name.is_empty() {
            return None;
        }

        if name.bytes().all(|byte| byte.is_ascii_digit()) {
            return name.parse::<u8>().ok().and_then(Register::from_index);
        }

        let index = match name.to_ascii_lowercase().as_str() {
            "zero" => 0,
            "at" => 1,
            "v0" => 2,
            "v1" => 3,
            "a0" => 4,
            "a1" => 5,
            "a2" => 6,
            "a3" => 7,
            "t0" => 8,
            "t1" => 9,
            "t2" => 10,
            "t3" => 11,
            "t4" => 12,
            "t5" => 13,
            "t6" => 14,
            "t7" => 15,
            "s0" => 16,
            "s1" => 17,
            "s2" => 18,
            "s3" => 19,
            "s4" => 20,
            "s5" => 21,
            "s6" => 22,
            "s7" => 23,
            "t8" => 24,
            "t9" => 25,
            "k0" => 26,
            "k1" => 27,
            "gp" => 28,
            "sp" => 29,
            "s8" | "fp" => 30,
            "ra" => 31,
            _ => return None,
        };

        Some(Register(index))
    }

    pub fn name(self) -> &'static str {
        const NAMES: [&str; 32] = [
            "zero", "at", "v0", "v1", "a0", "a1", "a2", "a3", "t0", "t1", "t2", "t3", "t4", "t5",
            "t6", "t7", "s0", "s1", "s2", "s3", "s4", "s5", "s6", "s7", "t8", "t9", "k0", "k1",
            "gp", "sp", "fp", "ra",
        ];
        NAMES[self.0 as usize]
    }
}

impl std::fmt::Display for Register {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "${}", self.name())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ROp {
    Add,
    Sub,
    And,
    Or,
    Slt,
    Nor,
    Xor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IOp {
    Addi,
    Slti,
    Andi,
    Ori,
    Lw,
    Sw,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BranchOp {
    Beq,
    Bne,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Instruction {
    R {
        op: ROp,
        rd: Register,
        rs: Register,
        rt: Register,
    },
    I {
        op: IOp,
        rt: Register,
        rs: Register,
        imm: i32,
    },
    Branch {
        op: BranchOp,
        rs: Register,
        rt: Register,
        target: u32,
    },
    Jump {
        target: u32,
    },
    Syscall,
}

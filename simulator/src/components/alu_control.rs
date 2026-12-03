#[derive(Debug, PartialEq, Eq)]
pub enum AluOperation {
    Add,
    Sub,
    And,
    Or,
    Nor,
    Xor,
    Slt,
}

pub fn alu_control(alu_op: u8, funct: u32) -> AluOperation {
    match alu_op {
        0b000 => AluOperation::Add,
        0b001 => AluOperation::Sub,

        0b010 => {
            // R-Type: determine operation using funct
            match funct {
                0x20 => AluOperation::Add,
                0x22 => AluOperation::Sub,
                0x24 => AluOperation::And,
                0x25 => AluOperation::Or,
                0x27 => AluOperation::Nor,
                0x26 => AluOperation::Xor,
                0x2A => AluOperation::Slt,

                _ => panic!("Unsupported R-Type funct: {funct:#X}"),
            }
        }

        0b011 => AluOperation::And,
        0b100 => AluOperation::Or,
        0b101 => AluOperation::Slt,

        _ => panic!("Unsupported ALUOp: {alu_op:#05b}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_direct_operations() {
        assert_eq!(alu_control(0b000, 0), AluOperation::Add);
        assert_eq!(alu_control(0b001, 0), AluOperation::Sub);
        assert_eq!(alu_control(0b011, 0), AluOperation::And);
        assert_eq!(alu_control(0b100, 0), AluOperation::Or);
        assert_eq!(alu_control(0b101, 0), AluOperation::Slt);
    }

    #[test]
    fn test_r_type_operations() {
        assert_eq!(alu_control(0b010, 0x20), AluOperation::Add);
        assert_eq!(alu_control(0b010, 0x22), AluOperation::Sub);
        assert_eq!(alu_control(0b010, 0x24), AluOperation::And);
        assert_eq!(alu_control(0b010, 0x25), AluOperation::Or);
        assert_eq!(alu_control(0b010, 0x27), AluOperation::Nor);
        assert_eq!(alu_control(0b010, 0x26), AluOperation::Xor);
        assert_eq!(alu_control(0b010, 0x2A), AluOperation::Slt);
    }

    #[test]
    #[should_panic(expected = "Unsupported R-Type funct")]
    fn test_unsupported_funct() {
        alu_control(0b010, 0x30);
    }

    #[test]
    #[should_panic(expected = "Unsupported ALUOp")]
    fn test_unsupported_alu_op() {
        alu_control(0b110, 0);
    }
}

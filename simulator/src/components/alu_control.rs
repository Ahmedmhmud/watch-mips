use std::fmt;

use crate::asm::decode::DecodeError;
use crate::opcodes::{FUNCT_ADD, FUNCT_AND, FUNCT_NOR, FUNCT_OR, FUNCT_SLT, FUNCT_SUB, FUNCT_XOR};

/// The ALU operation requested by the control unit.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize)]
pub enum AluOp {
    #[default]
    Add,
    Sub,
    /// The operation is encoded in the R-type funct field.
    Funct,
    And,
    Or,
    Slt,
}

/// The concrete operation the ALU performs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AluOperation {
    Add,
    Sub,
    And,
    Or,
    Nor,
    Xor,
    Slt,
}

impl fmt::Display for AluOperation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::Add => "ADD",
            Self::Sub => "SUB",
            Self::And => "AND",
            Self::Or => "OR",
            Self::Nor => "NOR",
            Self::Xor => "XOR",
            Self::Slt => "SLT",
        };

        f.write_str(name)
    }
}

/// Resolves the ALU operation from the control unit's `alu_op` and the funct field.
///
/// `funct` is ignored unless `alu_op` is [`AluOp::Funct`].
pub fn alu_control(alu_op: AluOp, funct: u8) -> Result<AluOperation, DecodeError> {
    let operation = match alu_op {
        AluOp::Add => AluOperation::Add,
        AluOp::Sub => AluOperation::Sub,
        AluOp::And => AluOperation::And,
        AluOp::Or => AluOperation::Or,
        AluOp::Slt => AluOperation::Slt,

        AluOp::Funct => match funct {
            FUNCT_ADD => AluOperation::Add,
            FUNCT_SUB => AluOperation::Sub,
            FUNCT_AND => AluOperation::And,
            FUNCT_OR => AluOperation::Or,
            FUNCT_XOR => AluOperation::Xor,
            FUNCT_NOR => AluOperation::Nor,
            FUNCT_SLT => AluOperation::Slt,

            other => return Err(DecodeError::UnsupportedFunct(other)),
        },
    };

    Ok(operation)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_direct_operations() {
        assert_eq!(alu_control(AluOp::Add, 0), Ok(AluOperation::Add));
        assert_eq!(alu_control(AluOp::Sub, 0), Ok(AluOperation::Sub));
        assert_eq!(alu_control(AluOp::And, 0), Ok(AluOperation::And));
        assert_eq!(alu_control(AluOp::Or, 0), Ok(AluOperation::Or));
        assert_eq!(alu_control(AluOp::Slt, 0), Ok(AluOperation::Slt));
    }

    #[test]
    fn test_funct_is_ignored_for_direct_operations() {
        assert_eq!(alu_control(AluOp::Add, FUNCT_SUB), Ok(AluOperation::Add));
        assert_eq!(alu_control(AluOp::Slt, FUNCT_NOR), Ok(AluOperation::Slt));
    }

    #[test]
    fn test_r_type_operations() {
        assert_eq!(alu_control(AluOp::Funct, 0x20), Ok(AluOperation::Add));
        assert_eq!(alu_control(AluOp::Funct, 0x22), Ok(AluOperation::Sub));
        assert_eq!(alu_control(AluOp::Funct, 0x24), Ok(AluOperation::And));
        assert_eq!(alu_control(AluOp::Funct, 0x25), Ok(AluOperation::Or));
        assert_eq!(alu_control(AluOp::Funct, 0x27), Ok(AluOperation::Nor));
        assert_eq!(alu_control(AluOp::Funct, 0x26), Ok(AluOperation::Xor));
        assert_eq!(alu_control(AluOp::Funct, 0x2A), Ok(AluOperation::Slt));
    }

    #[test]
    fn test_unsupported_funct() {
        assert_eq!(
            alu_control(AluOp::Funct, 0x30),
            Err(DecodeError::UnsupportedFunct(0x30))
        );
    }

    #[test]
    fn test_display() {
        assert_eq!(AluOperation::Add.to_string(), "ADD");
        assert_eq!(AluOperation::Sub.to_string(), "SUB");
        assert_eq!(AluOperation::And.to_string(), "AND");
        assert_eq!(AluOperation::Or.to_string(), "OR");
        assert_eq!(AluOperation::Nor.to_string(), "NOR");
        assert_eq!(AluOperation::Xor.to_string(), "XOR");
        assert_eq!(AluOperation::Slt.to_string(), "SLT");
    }
}

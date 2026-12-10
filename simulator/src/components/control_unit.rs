use crate::asm::decode::DecodeError;
use crate::opcodes::{
    FUNCT_SYS, OP_ADDI, OP_ANDI, OP_BEQ, OP_BNE, OP_J, OP_LW, OP_ORI, OP_R_TYPE, OP_SLTI, OP_SW,
};

use super::alu_control::AluOp;

/// What the branch comparator tests, if the instruction branches.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize)]
pub enum BranchKind {
    #[default]
    None,
    /// Branch when the operands are equal (`beq`).
    Eq,
    /// Branch when the operands differ (`bne`).
    Ne,
}

/// How the 16-bit immediate is extended before it reaches the ALU.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize)]
pub enum ImmExt {
    #[default]
    Sign,
    Zero,
}

/// Control signals derived from the opcode.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize)]
pub struct ControlSignals {
    pub reg_dst: bool,
    pub alu_src: bool,
    pub mem_to_reg: bool,
    pub reg_write: bool,
    pub mem_read: bool,
    pub mem_write: bool,
    pub branch: BranchKind,
    pub jump: bool,
    pub alu_op: AluOp,
    pub ext: ImmExt,
    pub syscall: bool,
}

/// Decodes the control signals for a 6-bit opcode.
/// This function now gets also the funct field for 
/// R-type instructions to distinguish between syscall 
/// and other R-type instructions. 
pub fn control_unit(opcode: u8, funct: u8) -> Result<ControlSignals, DecodeError> {
    match opcode {
        OP_R_TYPE => match funct {
            FUNCT_SYS => Ok(ControlSignals {
                syscall: true,
                ..Default::default()
            }),

            _ => Ok(ControlSignals {
                reg_dst: true,
                reg_write: true,
                alu_op: AluOp::Funct,
                ..Default::default()
            }),
        },

        OP_ADDI => Ok(ControlSignals {
            alu_src: true,
            reg_write: true,
            alu_op: AluOp::Add,
            ..Default::default()
        }),

        OP_ANDI => Ok(ControlSignals {
            alu_src: true,
            reg_write: true,
            alu_op: AluOp::And,
            ext: ImmExt::Zero,
            ..Default::default()
        }),

        OP_ORI => Ok(ControlSignals {
            alu_src: true,
            reg_write: true,
            alu_op: AluOp::Or,
            ext: ImmExt::Zero,
            ..Default::default()
        }),

        OP_SLTI => Ok(ControlSignals {
            alu_src: true,
            reg_write: true,
            alu_op: AluOp::Slt,
            ..Default::default()
        }),

        OP_LW => Ok(ControlSignals {
            alu_src: true,
            mem_to_reg: true,
            reg_write: true,
            mem_read: true,
            alu_op: AluOp::Add,
            ..Default::default()
        }),

        OP_SW => Ok(ControlSignals {
            alu_src: true,
            mem_write: true,
            alu_op: AluOp::Add,
            ..Default::default()
        }),

        OP_BEQ => Ok(ControlSignals {
            branch: BranchKind::Eq,
            alu_op: AluOp::Sub,
            ..Default::default()
        }),

        OP_BNE => Ok(ControlSignals {
            branch: BranchKind::Ne,
            alu_op: AluOp::Sub,
            ..Default::default()
        }),

        OP_J => Ok(ControlSignals {
            jump: true,
            ..Default::default()
        }),

        other => Err(DecodeError::UnsupportedOpcode(other)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::opcodes::FUNCT_ADD;

    #[test]
    fn test_control_unit() {
        let test_cases = [
            // R-Type
            (
                OP_R_TYPE,
                ControlSignals {
                    reg_dst: true,
                    reg_write: true,
                    alu_op: AluOp::Funct,
                    ..Default::default()
                },
            ),
            // ADDI
            (
                OP_ADDI,
                ControlSignals {
                    alu_src: true,
                    reg_write: true,
                    ..Default::default()
                },
            ),
            // ANDI
            (
                OP_ANDI,
                ControlSignals {
                    alu_src: true,
                    reg_write: true,
                    alu_op: AluOp::And,
                    ext: ImmExt::Zero,
                    ..Default::default()
                },
            ),
            // ORI
            (
                OP_ORI,
                ControlSignals {
                    alu_src: true,
                    reg_write: true,
                    alu_op: AluOp::Or,
                    ext: ImmExt::Zero,
                    ..Default::default()
                },
            ),
            // SLTI
            (
                OP_SLTI,
                ControlSignals {
                    alu_src: true,
                    reg_write: true,
                    alu_op: AluOp::Slt,
                    ..Default::default()
                },
            ),
            // LW
            (
                OP_LW,
                ControlSignals {
                    alu_src: true,
                    mem_to_reg: true,
                    reg_write: true,
                    mem_read: true,
                    ..Default::default()
                },
            ),
            // SW
            (
                OP_SW,
                ControlSignals {
                    alu_src: true,
                    mem_write: true,
                    ..Default::default()
                },
            ),
            // BEQ
            (
                OP_BEQ,
                ControlSignals {
                    branch: BranchKind::Eq,
                    alu_op: AluOp::Sub,
                    ..Default::default()
                },
            ),
            // BNE
            (
                OP_BNE,
                ControlSignals {
                    branch: BranchKind::Ne,
                    alu_op: AluOp::Sub,
                    ..Default::default()
                },
            ),
            // J
            (
                OP_J,
                ControlSignals {
                    jump: true,
                    ..Default::default()
                },
            ),
        ];

        for (opcode, expected) in test_cases {
            assert_eq!(
                control_unit(opcode, FUNCT_ADD),
                Ok(expected),
                "opcode {opcode:#04X}"
            );
        }
    }

    #[test]
    fn test_syscall_sets_only_the_syscall_signal() {
        assert_eq!(
            control_unit(OP_R_TYPE, FUNCT_SYS),
            Ok(ControlSignals {
                syscall: true,
                ..Default::default()
            })
        );
    }

    #[test]
    fn test_ordinary_r_type_functs_are_not_syscalls() {
        let signals = control_unit(OP_R_TYPE, FUNCT_ADD).unwrap();

        assert!(!signals.syscall);
        assert!(signals.reg_write);
    }

    #[test]
    fn test_beq_and_bne_differ() {
        let beq = control_unit(OP_BEQ, 0).unwrap();
        let bne = control_unit(OP_BNE, 0).unwrap();

        assert_eq!(beq.branch, BranchKind::Eq);
        assert_eq!(bne.branch, BranchKind::Ne);
        assert_ne!(beq, bne);
    }

    #[test]
    fn test_only_logical_immediates_zero_extend() {
        for opcode in [OP_ADDI, OP_SLTI, OP_LW, OP_SW, OP_R_TYPE] {
            assert_eq!(control_unit(opcode, FUNCT_ADD).unwrap().ext, ImmExt::Sign);
        }

        for opcode in [OP_ANDI, OP_ORI] {
            assert_eq!(control_unit(opcode, 0).unwrap().ext, ImmExt::Zero);
        }
    }

    #[test]
    fn test_unsupported_opcode() {
        assert_eq!(
            control_unit(0x3F, 0),
            Err(DecodeError::UnsupportedOpcode(0x3F))
        );
    }
}

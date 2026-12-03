#[derive(Debug, Default, PartialEq, Eq)]
pub struct ControlSignals {
    pub reg_dst: bool,
    pub alu_src: bool,
    pub mem_to_reg: bool,
    pub reg_write: bool,
    pub mem_read: bool,
    pub mem_write: bool,
    pub branch: bool,
    pub jump: bool,
    pub alu_op: u8,
}

pub fn control_unit(opcode: u32) -> ControlSignals {
    match opcode {
        0x00 => ControlSignals {
            // R-Type
            reg_dst: true,
            reg_write: true,
            alu_op: 0b010,
            ..Default::default()
        },

        0x08 => ControlSignals {
            // ADDI
            alu_src: true,
            reg_write: true,
            alu_op: 0b000,
            ..Default::default()
        },

        0x0C => ControlSignals {
            // ANDI
            alu_src: true,
            reg_write: true,
            alu_op: 0b011,
            ..Default::default()
        },

        0x0D => ControlSignals {
            // ORI
            alu_src: true,
            reg_write: true,
            alu_op: 0b100,
            ..Default::default()
        },

        0x0A => ControlSignals {
            // SLTI
            alu_src: true,
            reg_write: true,
            alu_op: 0b101,
            ..Default::default()
        },

        0x23 => ControlSignals {
            // LW
            alu_src: true,
            mem_to_reg: true,
            reg_write: true,
            mem_read: true,
            alu_op: 0b000,
            ..Default::default()
        },

        0x2B => ControlSignals {
            // SW
            alu_src: true,
            mem_write: true,
            alu_op: 0b000,
            ..Default::default()
        },

        0x04 => ControlSignals {
            // BEQ
            branch: true,
            alu_op: 0b001,
            ..Default::default()
        },

        0x05 => ControlSignals {
            // BNE
            branch: true,
            alu_op: 0b001,
            ..Default::default()
        },

        0x02 => ControlSignals {
            // J
            jump: true,
            ..Default::default()
        },

        _ => {
            // Unsupported opcode
            ControlSignals::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_control_unit() {
        let test_cases = [
            // R-Type
            (
                0x00,
                ControlSignals {
                    reg_dst: true,
                    reg_write: true,
                    alu_op: 0b010,
                    ..Default::default()
                },
            ),
            // ADDI, ANDI, ORI, SLTI
            (
                0x08,
                ControlSignals {
                    alu_src: true,
                    reg_write: true,
                    ..Default::default()
                },
            ),
            (
                0x0C,
                ControlSignals {
                    alu_src: true,
                    reg_write: true,
                    alu_op: 0b011,
                    ..Default::default()
                },
            ),
            (
                0x0D,
                ControlSignals {
                    alu_src: true,
                    reg_write: true,
                    alu_op: 0b100,
                    ..Default::default()
                },
            ),
            (
                0x0A,
                ControlSignals {
                    alu_src: true,
                    reg_write: true,
                    alu_op: 0b101,
                    ..Default::default()
                },
            ),
            // LW, SW
            (
                0x23,
                ControlSignals {
                    alu_src: true,
                    mem_to_reg: true,
                    reg_write: true,
                    mem_read: true,
                    ..Default::default()
                },
            ),
            (
                0x2B,
                ControlSignals {
                    alu_src: true,
                    mem_write: true,
                    ..Default::default()
                },
            ),
            // BEQ, BNE
            (
                0x04,
                ControlSignals {
                    branch: true,
                    alu_op: 0b001,
                    ..Default::default()
                },
            ),
            (
                0x05,
                ControlSignals {
                    branch: true,
                    alu_op: 0b001,
                    ..Default::default()
                },
            ),
            // J
            (
                0x02,
                ControlSignals {
                    jump: true,
                    ..Default::default()
                },
            ),
        ];

        for (opcode, expected) in test_cases {
            assert_eq!(control_unit(opcode), expected);
        }
    }

    #[test]
    fn test_unsupported_opcode() {
        assert_eq!(control_unit(0x3F), ControlSignals::default());
    }
}

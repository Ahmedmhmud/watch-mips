use super::alu_control::AluOperation;

/// The result of an ALU operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AluResult {
    pub value: u32,
    pub zero: bool,
    pub overflow: bool,
}

pub fn alu(op: AluOperation, a: u32, b: u32) -> AluResult {
    let (value, overflow) = match op {
        AluOperation::Add => add(a, b),
        AluOperation::Sub => sub(a, b),
        AluOperation::And => and(a, b),
        AluOperation::Or => or(a, b),
        AluOperation::Nor => nor(a, b),
        AluOperation::Xor => xor(a, b),
        AluOperation::Slt => slt(a, b),
    };

    AluResult {
        value,
        zero: value == 0,
        overflow,
    }
}

fn add(a: u32, b: u32) -> (u32, bool) {
    let (result, overflow) = (a as i32).overflowing_add(b as i32);

    (result as u32, overflow)
}

fn sub(a: u32, b: u32) -> (u32, bool) {
    let (result, overflow) = (a as i32).overflowing_sub(b as i32);

    (result as u32, overflow)
}

fn and(a: u32, b: u32) -> (u32, bool) {
    (a & b, false)
}

fn or(a: u32, b: u32) -> (u32, bool) {
    (a | b, false)
}

fn nor(a: u32, b: u32) -> (u32, bool) {
    (!(a | b), false)
}

fn xor(a: u32, b: u32) -> (u32, bool) {
    (a ^ b, false)
}

fn slt(a: u32, b: u32) -> (u32, bool) {
    let value: bool = (a as i32) < (b as i32);

    (value as u32, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn result(value: u32, zero: bool, overflow: bool) -> AluResult {
        AluResult {
            value,
            zero,
            overflow,
        }
    }

    #[test]
    fn test_add() {
        assert_eq!(alu(AluOperation::Add, 5, 3), result(8, false, false));
        assert_eq!(alu(AluOperation::Add, 0, 0), result(0, true, false));
        assert_eq!(
            alu(AluOperation::Add, 0x7FFF_FFFF, 1),
            result(0x8000_0000, false, true)
        );
        assert_eq!(
            alu(AluOperation::Add, 0xFFFF_FFFF, 1),
            result(0, true, false)
        );
        assert_eq!(
            alu(AluOperation::Add, 0x8000_0000, 0x8000_0000),
            result(0, true, true)
        );
    }

    #[test]
    fn test_sub() {
        assert_eq!(alu(AluOperation::Sub, 10, 5), result(5, false, false));
        assert_eq!(alu(AluOperation::Sub, 5, 5), result(0, true, false));
        assert_eq!(
            alu(AluOperation::Sub, 0x8000_0000, 1),
            result(0x7FFF_FFFF, false, true)
        );
        assert_eq!(
            alu(AluOperation::Sub, 0, 1),
            result(0xFFFF_FFFF, false, false)
        );
        assert_eq!(
            alu(AluOperation::Sub, 0x7FFF_FFFF, 0xFFFF_FFFF),
            result(0x8000_0000, false, true)
        );
        assert_eq!(
            alu(AluOperation::Sub, 0x8000_0000, 0x7FFF_FFFF),
            result(1, false, true)
        );
    }

    #[test]
    fn test_and() {
        assert_eq!(
            alu(AluOperation::And, 0b1100, 0b1010),
            result(0b1000, false, false)
        );
        assert_eq!(
            alu(AluOperation::And, 0, 0xFFFF_FFFF),
            result(0, true, false)
        );
        assert_eq!(
            alu(AluOperation::And, 0xFFFF_FFFF, 0xFFFF_FFFF),
            result(0xFFFF_FFFF, false, false)
        );
    }

    #[test]
    fn test_or() {
        assert_eq!(
            alu(AluOperation::Or, 0b1100, 0b1010),
            result(0b1110, false, false)
        );
        assert_eq!(alu(AluOperation::Or, 0, 0), result(0, true, false));
        assert_eq!(
            alu(AluOperation::Or, 0xFFFF_FFFF, 0),
            result(0xFFFF_FFFF, false, false)
        );
    }

    #[test]
    fn test_nor() {
        assert_eq!(
            alu(AluOperation::Nor, 0b1100, 0b1010),
            result(!0b1110_u32, false, false)
        );
        assert_eq!(
            alu(AluOperation::Nor, 0, 0),
            result(0xFFFF_FFFF, false, false)
        );
        assert_eq!(
            alu(AluOperation::Nor, 0xFFFF_FFFF, 0),
            result(0, true, false)
        );
    }

    #[test]
    fn test_xor() {
        assert_eq!(
            alu(AluOperation::Xor, 0b1100, 0b1010),
            result(0b0110, false, false)
        );
        assert_eq!(alu(AluOperation::Xor, 5, 5), result(0, true, false));
        assert_eq!(
            alu(AluOperation::Xor, 0xFFFF_FFFF, 0),
            result(0xFFFF_FFFF, false, false)
        );
    }

    #[test]
    fn test_slt() {
        assert_eq!(alu(AluOperation::Slt, 5, 10), result(1, false, false));
        assert_eq!(alu(AluOperation::Slt, 10, 5), result(0, true, false));
        assert_eq!(
            alu(AluOperation::Slt, 0xFFFF_FFFF, 1),
            result(1, false, false)
        );
        assert_eq!(
            alu(AluOperation::Slt, 0x8000_0000, 0x7FFF_FFFF),
            result(1, false, false)
        );
        assert_eq!(
            alu(AluOperation::Slt, 0x7FFF_FFFF, 0x8000_0000),
            result(0, true, false)
        );
    }

    #[test]
    fn test_add_and_sub_match_wrapping_arithmetic() {
        let mut state = 0x1234_5678_u32;

        for _ in 0..1024 {
            let a = next(&mut state);
            let b = next(&mut state);

            assert_eq!(alu(AluOperation::Add, a, b).value, a.wrapping_add(b));
            assert_eq!(alu(AluOperation::Sub, a, b).value, a.wrapping_sub(b));
        }
    }

    fn next(state: &mut u32) -> u32 {
        *state ^= *state << 13;
        *state ^= *state >> 17;
        *state ^= *state << 5;

        *state
    }
}

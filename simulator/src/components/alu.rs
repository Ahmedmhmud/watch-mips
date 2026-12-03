use super::alu_control::AluOperation;

pub fn alu(op: AluOperation, a: u32, b: u32) -> (u32, bool, bool) {
    match op {
        AluOperation::Add => add(a, b),
        AluOperation::Sub => sub(a, b),
        AluOperation::And => and(a, b),
        AluOperation::Or => or(a, b),
        AluOperation::Nor => nor(a, b),
        AluOperation::Xor => xor(a, b),
        AluOperation::Slt => slt(a, b),
    }
}

fn add(a: u32, b: u32) -> (u32, bool, bool) {
    let a_signed: i32 = a as i32;
    let b_signed: i32 = b as i32;

    let (result, overflow) = a_signed.overflowing_add(b_signed);

    let zero: bool = result == 0;

    (result as u32, zero, overflow)
}

fn sub(a: u32, b: u32) -> (u32, bool, bool) {
    let a_signed: i32 = a as i32;
    let b_signed: i32 = b as i32;

    let (result, overflow) = a_signed.overflowing_sub(b_signed);

    let zero: bool = result == 0;

    (result as u32, zero, overflow)
}

fn and(a: u32, b: u32) -> (u32, bool, bool) {
    let result: u32 = a & b;
    let zero: bool = result == 0;

    (result, zero, false)
}

fn or(a: u32, b: u32) -> (u32, bool, bool) {
    let result: u32 = a | b;
    let zero: bool = result == 0;

    (result, zero, false)
}

fn nor(a: u32, b: u32) -> (u32, bool, bool) {
    let result: u32 = !(a | b);
    let zero: bool = result == 0;

    (result, zero, false)
}

fn xor(a: u32, b: u32) -> (u32, bool, bool) {
    let result: u32 = a ^ b;
    let zero: bool = result == 0;

    (result, zero, false)
}

fn slt(a: u32, b: u32) -> (u32, bool, bool) {
    let value: bool = (a as i32) < (b as i32);
    let result: u32 = value as u32;
    let zero: bool = result == 0;

    (result, zero, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    // ADD Tests
    #[test]
    fn test_add() {
        assert_eq!(alu(AluOperation::Add, 5, 3), (8, false, false));
        assert_eq!(alu(AluOperation::Add, 0, 0), (0, true, false));
        assert_eq!(
            alu(AluOperation::Add, 0x7FFFFFFF, 1),
            (0x80000000, false, true)
        );
        assert_eq!(alu(AluOperation::Add, 0xFFFFFFFF, 1), (0, true, false));
    }

    // SUB Tests
    #[test]
    fn test_sub() {
        assert_eq!(alu(AluOperation::Sub, 10, 5), (5, false, false));
        assert_eq!(alu(AluOperation::Sub, 5, 5), (0, true, false));
        assert_eq!(
            alu(AluOperation::Sub, 0x80000000, 1),
            (0x7FFFFFFF, false, true)
        );
        assert_eq!(alu(AluOperation::Sub, 0, 1), (0xFFFFFFFF, false, false));
    }

    // AND Tests
    #[test]
    fn test_and() {
        assert_eq!(
            alu(AluOperation::And, 0b1100, 0b1010),
            (0b1000, false, false)
        );
        assert_eq!(alu(AluOperation::And, 0, 0xFFFFFFFF), (0, true, false));
        assert_eq!(
            alu(AluOperation::And, 0xFFFFFFFF, 0xFFFFFFFF),
            (0xFFFFFFFF, false, false)
        );
    }

    // OR Tests
    #[test]
    fn test_or() {
        assert_eq!(
            alu(AluOperation::Or, 0b1100, 0b1010),
            (0b1110, false, false)
        );
        assert_eq!(alu(AluOperation::Or, 0, 0), (0, true, false));
        assert_eq!(
            alu(AluOperation::Or, 0xFFFFFFFF, 0),
            (0xFFFFFFFF, false, false)
        );
    }

    // NOR Tests
    #[test]
    fn test_nor() {
        assert_eq!(
            alu(AluOperation::Nor, 0b1100, 0b1010),
            (!0b1110_u32, false, false)
        );
        assert_eq!(alu(AluOperation::Nor, 0, 0), (0xFFFFFFFF, false, false));
        assert_eq!(alu(AluOperation::Nor, 0xFFFFFFFF, 0), (0, true, false));
    }

    // XOR Tests
    #[test]
    fn test_xor() {
        assert_eq!(
            alu(AluOperation::Xor, 0b1100, 0b1010),
            (0b0110, false, false)
        );
        assert_eq!(alu(AluOperation::Xor, 5, 5), (0, true, false));
        assert_eq!(
            alu(AluOperation::Xor, 0xFFFFFFFF, 0),
            (0xFFFFFFFF, false, false)
        );
    }

    // SLT Tests
    #[test]
    fn test_slt() {
        assert_eq!(alu(AluOperation::Slt, 5, 10), (1, false, false));
        assert_eq!(alu(AluOperation::Slt, 10, 5), (0, true, false));
        assert_eq!(alu(AluOperation::Slt, 0xFFFFFFFF, 1), (1, false, false));
        assert_eq!(
            alu(AluOperation::Slt, 0x80000000, 0x7FFFFFFF),
            (1, false, false)
        );
        assert_eq!(
            alu(AluOperation::Slt, 0x7FFFFFFF, 0x80000000),
            (0, true, false)
        );
    }
}

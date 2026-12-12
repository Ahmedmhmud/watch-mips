use simulator::{
    AluOp, AluOperation, BranchKind, ControlSignals, DecodeError, ImmExt, alu_control,
    control_unit, decode, encode, parse,
};

const PC: u32 = 0x0040_0000;

fn r_type() -> ControlSignals {
    ControlSignals {
        reg_dst: true,
        reg_write: true,
        alu_op: AluOp::Funct,
        ..Default::default()
    }
}

fn i_type(alu_op: AluOp, ext: ImmExt) -> ControlSignals {
    ControlSignals {
        alu_src: true,
        reg_write: true,
        alu_op,
        ext,
        ..Default::default()
    }
}

#[test]
fn pipeline_for_every_supported_instruction() {
    let cases = [
        ("add $t0, $t1, $t2", AluOperation::Add, r_type()),
        ("sub $t0, $t1, $t2", AluOperation::Sub, r_type()),
        ("and $t0, $t1, $t2", AluOperation::And, r_type()),
        ("or $t0, $t1, $t2", AluOperation::Or, r_type()),
        ("slt $t0, $t1, $t2", AluOperation::Slt, r_type()),
        ("nor $t0, $t1, $t2", AluOperation::Nor, r_type()),
        ("xor $t0, $t1, $t2", AluOperation::Xor, r_type()),
        (
            "addi $t0, $t1, 4",
            AluOperation::Add,
            i_type(AluOp::Add, ImmExt::Sign),
        ),
        (
            "slti $t0, $t1, 4",
            AluOperation::Slt,
            i_type(AluOp::Slt, ImmExt::Sign),
        ),
        (
            "andi $t0, $t1, 0xFFFF",
            AluOperation::And,
            i_type(AluOp::And, ImmExt::Zero),
        ),
        (
            "ori $t0, $t1, 0xFFFF",
            AluOperation::Or,
            i_type(AluOp::Or, ImmExt::Zero),
        ),
        (
            "lw $t0, 4($sp)",
            AluOperation::Add,
            ControlSignals {
                alu_src: true,
                mem_to_reg: true,
                reg_write: true,
                mem_read: true,
                alu_op: AluOp::Add,
                ..Default::default()
            },
        ),
        (
            "sw $t0, 4($sp)",
            AluOperation::Add,
            ControlSignals {
                alu_src: true,
                mem_write: true,
                alu_op: AluOp::Add,
                ..Default::default()
            },
        ),
        (
            "beq $t0, $t1, 0x00400004",
            AluOperation::Sub,
            ControlSignals {
                branch: BranchKind::Eq,
                alu_op: AluOp::Sub,
                ..Default::default()
            },
        ),
        (
            "bne $t0, $t1, 0x00400004",
            AluOperation::Sub,
            ControlSignals {
                branch: BranchKind::Ne,
                alu_op: AluOp::Sub,
                ..Default::default()
            },
        ),
        (
            "j 0x00400000",
            AluOperation::Add,
            ControlSignals {
                jump: true,
                ..Default::default()
            },
        ),
        (
            "syscall",
            AluOperation::Add,
            ControlSignals {
                syscall: true,
                ..Default::default()
            },
        ),
    ];

    for (source, expected_alu, expected_signals) in cases {
        let instruction = parse(source).unwrap();
        let word = encode(instruction, PC).unwrap();
        let decoded = decode(word);
        let signals = control_unit(decoded.opcode, decoded.funct).unwrap();

        assert_eq!(signals, expected_signals, "signals for `{source}`");
        assert_eq!(
            alu_control(signals.alu_op, decoded.funct),
            Ok(expected_alu),
            "alu operation for `{source}`"
        );
    }
}

#[test]
fn funct_is_ignored_for_non_r_type_instructions() {
    let instruction = parse("addi $t0, $t1, 0x2A").unwrap();
    let decoded = decode(encode(instruction, 0).unwrap());
    let signals = control_unit(decoded.opcode, decoded.funct).unwrap();

    assert_eq!(decoded.funct, 0x2A);
    assert_eq!(
        alu_control(signals.alu_op, decoded.funct),
        Ok(AluOperation::Add)
    );
}

#[test]
fn all_zero_word_is_rejected() {
    let decoded = decode(0x0000_0000);
    let signals = control_unit(decoded.opcode, decoded.funct).unwrap();

    assert_eq!(
        alu_control(signals.alu_op, decoded.funct),
        Err(DecodeError::UnsupportedFunct(0))
    );
}

#[test]
fn unsupported_opcode_is_rejected() {
    let decoded = decode(0xFC00_0000);

    assert_eq!(decoded.opcode, 0x3F);
    assert_eq!(
        control_unit(decoded.opcode, decoded.funct),
        Err(DecodeError::UnsupportedOpcode(0x3F))
    );
}

#[test]
fn unsupported_funct_is_rejected() {
    let decoded = decode(0x0000_0030);
    let signals = control_unit(decoded.opcode, decoded.funct).unwrap();

    assert_eq!(
        alu_control(signals.alu_op, decoded.funct),
        Err(DecodeError::UnsupportedFunct(0x30))
    );
}

#[test]
fn decode_exposes_every_field() {
    let fields = decode(encode(parse("add $t0, $t1, $t2").unwrap(), 0).unwrap());

    assert_eq!(fields.opcode, 0x00);
    assert_eq!(fields.rs.name(), "t1");
    assert_eq!(fields.rt.name(), "t2");
    assert_eq!(fields.rd.name(), "t0");
    assert_eq!(fields.funct, 0x20);
    assert_eq!(fields.imm16, 0x4020);
    assert_eq!(fields.addr26, 0x012A_4020 & 0x03FF_FFFF);
}

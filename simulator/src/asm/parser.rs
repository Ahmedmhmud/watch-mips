use std::ops::Range;

use tree_sitter::Node;

use crate::isa::{BranchOp, IOp, Instruction, ROp, Register};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    pub kind: ParseErrorKind,
    pub span: Range<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseErrorKind {
    EmptyInput,
    SyntaxError,
    UnknownMnemonic(String),
    WrongOperandCount { expected: usize, found: usize },
    ExpectedMnemonic,
    ExpectedRegister,
    InvalidRegister(String),
    ExpectedNumber,
    InvalidNumber(String),
    ImmediateOutOfRange { value: i64, min: i64, max: i64 },
    ExpectedComma,
    ExpectedMemoryOperand,
    TargetOutOfRange { value: i64 },
    TargetNotAligned { value: i64 },
    TrailingInput,
}

impl std::fmt::Display for ParseErrorKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyInput => write!(f, "empty input"),
            Self::SyntaxError => write!(f, "syntax error"),
            Self::UnknownMnemonic(name) => write!(f, "unknown instruction `{name}`"),
            Self::WrongOperandCount { expected, found } => {
                write!(f, "expected {expected} operands, found {found}")
            }
            Self::ExpectedMnemonic => write!(f, "expected an instruction mnemonic"),
            Self::ExpectedRegister => write!(f, "expected a register"),
            Self::InvalidRegister(name) => write!(f, "invalid register `{name}`"),
            Self::ExpectedNumber => write!(f, "expected a number"),
            Self::InvalidNumber(value) => write!(f, "invalid number `{value}`"),
            Self::ImmediateOutOfRange { value, min, max } => {
                write!(f, "immediate {value} is out of range {min}..={max}")
            }
            Self::ExpectedComma => write!(f, "expected `,`"),
            Self::ExpectedMemoryOperand => write!(f, "expected a memory operand like `8($sp)`"),
            Self::TargetOutOfRange { value } => write!(f, "target {value} is out of range"),
            Self::TargetNotAligned { value } => write!(f, "target {value} is not word-aligned"),
            Self::TrailingInput => write!(f, "unexpected trailing input"),
        }
    }
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} at bytes {}..{}",
            self.kind, self.span.start, self.span.end
        )
    }
}

impl std::error::Error for ParseError {}

pub fn parse(input: &str) -> Result<Instruction, ParseError> {
    let src = normalize(input);

    let mut parser = tree_sitter::Parser::new();
    parser
        .set_language(&tree_sitter_mips::LANGUAGE.into())
        .map_err(|_| ParseError {
            kind: ParseErrorKind::SyntaxError,
            span: 0..0,
        })?;

    let tree = parser.parse(&src, None).ok_or(ParseError {
        kind: ParseErrorKind::SyntaxError,
        span: 0..0,
    })?;
    let root = tree.root_node();

    if root.has_error() {
        return Err(syntax_error(root));
    }

    let instr = find_instruction(root)?;
    let mnemonic_node = instr.child_by_field_name("mnemonic").ok_or(ParseError {
        kind: ParseErrorKind::ExpectedMnemonic,
        span: node_span(instr),
    })?;
    let mnemonic = text(mnemonic_node, &src);
    let ops = operand_nodes(instr);

    match mnemonic.to_ascii_lowercase().as_str() {
        "add" => r_type(ROp::Add, &ops, &src),
        "sub" => r_type(ROp::Sub, &ops, &src),
        "and" => r_type(ROp::And, &ops, &src),
        "or" => r_type(ROp::Or, &ops, &src),
        "slt" => r_type(ROp::Slt, &ops, &src),
        "nor" => r_type(ROp::Nor, &ops, &src),
        "xor" => r_type(ROp::Xor, &ops, &src),
        "addi" => i_type(IOp::Addi, &ops, &src, -32768, 32767),
        "slti" => i_type(IOp::Slti, &ops, &src, -32768, 32767),
        "andi" => i_type(IOp::Andi, &ops, &src, 0, 65535),
        "ori" => i_type(IOp::Ori, &ops, &src, 0, 65535),
        "lw" => load_store(IOp::Lw, &ops, &src),
        "sw" => load_store(IOp::Sw, &ops, &src),
        "beq" => branch_type(BranchOp::Beq, &ops, &src),
        "bne" => branch_type(BranchOp::Bne, &ops, &src),
        "j" => {
            expect_operand_count(&ops, 1)?;
            Ok(Instruction::Jump {
                target: to_target(ops[0], &src)?,
            })
        }
        "syscall" => {
            expect_operand_count(&ops, 0)?;
            Ok(Instruction::Syscall)
        }
        _ => Err(unknown_mnemonic(mnemonic, mnemonic_node)),
    }
}

/// The grammar has no unary `+`, so replace `+` before a digit with a space.
/// The byte length is unchanged, so all spans still match the original input.
fn normalize(input: &str) -> Vec<u8> {
    let mut bytes = input.as_bytes().to_vec();

    for index in 0..bytes.len().saturating_sub(1) {
        if bytes[index] == b'+' && bytes[index + 1].is_ascii_digit() {
            bytes[index] = b' ';
        }
    }

    bytes
}

fn node_span(node: Node<'_>) -> Range<usize> {
    node.start_byte()..node.end_byte()
}

fn text<'a>(node: Node<'_>, src: &'a [u8]) -> &'a str {
    node.utf8_text(src).unwrap_or("")
}

/// Returns the first `ERROR` or `MISSING` node in the tree.
fn syntax_error(root: Node<'_>) -> ParseError {
    fn first<'tree>(node: Node<'tree>) -> Option<Node<'tree>> {
        if node.is_error() || node.is_missing() {
            return Some(node);
        }

        let mut cursor = node.walk();
        node.children(&mut cursor).find_map(first)
    }

    let node = first(root).unwrap_or(root);
    let span = if node.is_missing() {
        node.start_byte()..node.start_byte()
    } else {
        node_span(node)
    };

    ParseError {
        kind: ParseErrorKind::SyntaxError,
        span,
    }
}

/// Finds the single `instruction` node, rejecting labels, directives,
/// extra instructions, and empty input.
fn find_instruction<'tree>(root: Node<'tree>) -> Result<Node<'tree>, ParseError> {
    let mut instruction = None;
    let mut cursor = root.walk();

    for child in root.named_children(&mut cursor) {
        match child.kind() {
            "comment" => {}
            "instruction" if instruction.is_none() => instruction = Some(child),
            "instruction" => {
                return Err(ParseError {
                    kind: ParseErrorKind::TrailingInput,
                    span: node_span(child),
                });
            }
            _ => {
                return Err(ParseError {
                    kind: ParseErrorKind::ExpectedMnemonic,
                    span: node_span(child),
                });
            }
        }
    }

    instruction.ok_or(ParseError {
        kind: ParseErrorKind::EmptyInput,
        span: 0..0,
    })
}

/// Named children of the `operands` field, skipping comments.
fn operand_nodes(instr: Node<'_>) -> Vec<Node<'_>> {
    let Some(operands) = instr.child_by_field_name("operands") else {
        return Vec::new();
    };

    let mut cursor = operands.walk();
    operands
        .named_children(&mut cursor)
        .filter(|node| node.kind() != "comment")
        .collect()
}

fn expect_operand_count(ops: &[Node<'_>], expected: usize) -> Result<(), ParseError> {
    if ops.len() == expected {
        return Ok(());
    }

    let span = ops.first().map(|node| node_span(*node)).unwrap_or(0..0);
    Err(ParseError {
        kind: ParseErrorKind::WrongOperandCount {
            expected,
            found: ops.len(),
        },
        span,
    })
}

/// The grammar treats whitespace as a valid operand separator, so commas have
/// to be checked against the original source between the two operand spans.
fn require_comma(src: &[u8], left: Node<'_>, right: Node<'_>) -> Result<(), ParseError> {
    let between = &src[left.end_byte()..right.start_byte()];

    if between.contains(&b',') {
        Ok(())
    } else {
        Err(ParseError {
            kind: ParseErrorKind::ExpectedComma,
            span: left.end_byte()..right.start_byte(),
        })
    }
}

fn r_type(op: ROp, ops: &[Node<'_>], src: &[u8]) -> Result<Instruction, ParseError> {
    expect_operand_count(ops, 3)?;
    require_comma(src, ops[0], ops[1])?;
    require_comma(src, ops[1], ops[2])?;

    Ok(Instruction::R {
        op,
        rd: to_register(ops[0], src)?,
        rs: to_register(ops[1], src)?,
        rt: to_register(ops[2], src)?,
    })
}

fn i_type(
    op: IOp,
    ops: &[Node<'_>],
    src: &[u8],
    min: i64,
    max: i64,
) -> Result<Instruction, ParseError> {
    expect_operand_count(ops, 3)?;
    require_comma(src, ops[0], ops[1])?;
    require_comma(src, ops[1], ops[2])?;

    Ok(Instruction::I {
        op,
        rt: to_register(ops[0], src)?,
        rs: to_register(ops[1], src)?,
        imm: to_immediate(ops[2], src, min, max)?,
    })
}

fn branch_type(op: BranchOp, ops: &[Node<'_>], src: &[u8]) -> Result<Instruction, ParseError> {
    expect_operand_count(ops, 3)?;
    require_comma(src, ops[0], ops[1])?;
    require_comma(src, ops[1], ops[2])?;

    Ok(Instruction::Branch {
        op,
        rs: to_register(ops[0], src)?,
        rt: to_register(ops[1], src)?,
        target: to_target(ops[2], src)?,
    })
}

fn load_store(op: IOp, ops: &[Node<'_>], src: &[u8]) -> Result<Instruction, ParseError> {
    let Some((rt, rest)) = ops.split_first() else {
        return Err(ParseError {
            kind: ParseErrorKind::WrongOperandCount {
                expected: 2,
                found: 0,
            },
            span: 0..0,
        });
    };

    let (base, imm) = match rest {
        [memory] => {
            require_comma(src, *rt, *memory)?;
            memory_parts(*memory, src)?
        }
        // `lw $t0, 8 ( $sp )` arrives as three separate operands.
        [offset, memory] => {
            require_comma(src, *rt, *offset)?;
            let imm = to_immediate(*offset, src, -32768, 32767)?;
            (memory_base(*memory, src)?, imm)
        }
        _ => {
            return Err(ParseError {
                kind: ParseErrorKind::WrongOperandCount {
                    expected: 2,
                    found: ops.len(),
                },
                span: ops.last().map(|node| node_span(*node)).unwrap_or(0..0),
            });
        }
    };

    Ok(Instruction::I {
        op,
        rt: to_register(*rt, src)?,
        rs: base,
        imm,
    })
}

/// Parses `offset(base)` into the base register and offset (default `0`).
fn memory_parts(node: Node<'_>, src: &[u8]) -> Result<(Register, i32), ParseError> {
    if node.kind() != "parenthesized_expression" {
        return Err(ParseError {
            kind: ParseErrorKind::ExpectedMemoryOperand,
            span: node_span(node),
        });
    }

    let offset = match node.child_by_field_name("head") {
        Some(head) => to_immediate(head, src, -32768, 32767)?,
        None => 0,
    };

    Ok((memory_base(node, src)?, offset))
}

fn memory_base(node: Node<'_>, src: &[u8]) -> Result<Register, ParseError> {
    if node.kind() != "parenthesized_expression" {
        return Err(ParseError {
            kind: ParseErrorKind::ExpectedMemoryOperand,
            span: node_span(node),
        });
    }

    let Some(arguments) = node.child_by_field_name("arguments") else {
        return Err(ParseError {
            kind: ParseErrorKind::ExpectedMemoryOperand,
            span: node_span(node),
        });
    };

    let mut cursor = arguments.walk();
    let args: Vec<Node<'_>> = arguments
        .named_children(&mut cursor)
        .filter(|node| node.kind() != "comment")
        .collect();

    if args.len() != 1 {
        return Err(ParseError {
            kind: ParseErrorKind::ExpectedMemoryOperand,
            span: node_span(node),
        });
    }

    to_register(args[0], src)
}

fn to_register(node: Node<'_>, src: &[u8]) -> Result<Register, ParseError> {
    let raw = text(node, src);

    if !raw.starts_with('$') || !matches!(node.kind(), "register" | "macro_variable") {
        return Err(ParseError {
            kind: ParseErrorKind::ExpectedRegister,
            span: node_span(node),
        });
    }

    Register::from_name(raw).ok_or_else(|| ParseError {
        kind: ParseErrorKind::InvalidRegister(raw.to_string()),
        span: node_span(node),
    })
}

fn to_immediate(node: Node<'_>, src: &[u8], min: i64, max: i64) -> Result<i32, ParseError> {
    let value = to_number(node, src)?;

    if value < min || value > max {
        return Err(ParseError {
            kind: ParseErrorKind::ImmediateOutOfRange { value, min, max },
            span: node_span(node),
        });
    }

    Ok(value as i32)
}

fn to_target(node: Node<'_>, src: &[u8]) -> Result<u32, ParseError> {
    let value = to_number(node, src)?;

    if !(0..=u32::MAX as i64).contains(&value) {
        return Err(ParseError {
            kind: ParseErrorKind::TargetOutOfRange { value },
            span: node_span(node),
        });
    }

    if value % 4 != 0 {
        return Err(ParseError {
            kind: ParseErrorKind::TargetNotAligned { value },
            span: node_span(node),
        });
    }

    Ok(value as u32)
}

fn to_number(node: Node<'_>, src: &[u8]) -> Result<i64, ParseError> {
    let raw = text(node, src);
    let value = match node.kind() {
        "decimal" | "octal" => parse_decimal(raw),
        "hexadecimal" => parse_hex(raw),
        _ => None,
    };

    value.ok_or_else(|| ParseError {
        kind: match node.kind() {
            "decimal" | "octal" | "hexadecimal" | "binary" | "float" | "char" => {
                ParseErrorKind::InvalidNumber(raw.to_string())
            }
            _ => ParseErrorKind::ExpectedNumber,
        },
        span: node_span(node),
    })
}

fn parse_decimal(raw: &str) -> Option<i64> {
    let (negative, digits) = match raw.strip_prefix('-') {
        Some(digits) => (true, digits),
        None => (false, raw),
    };

    if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }

    let value = digits.parse::<i64>().ok()?;
    Some(if negative { -value } else { value })
}

fn parse_hex(raw: &str) -> Option<i64> {
    let (negative, digits) = match raw.strip_prefix('-') {
        Some(digits) => (true, digits),
        None => (false, raw),
    };
    let digits = digits
        .strip_prefix("0x")
        .or_else(|| digits.strip_prefix("0X"))?;

    if digits.is_empty() {
        return None;
    }

    let value = i64::from_str_radix(digits, 16).ok()?;
    Some(if negative { -value } else { value })
}

fn unknown_mnemonic(name: &str, node: Node<'_>) -> ParseError {
    ParseError {
        kind: ParseErrorKind::UnknownMnemonic(name.to_string()),
        span: node_span(node),
    }
}

#[cfg(test)]
mod tests {
    use super::{ParseErrorKind, parse};
    use crate::isa::{BranchOp, IOp, Instruction, ROp, Register};

    fn reg(index: u8) -> Register {
        Register::from_index(index).unwrap()
    }

    fn r(op: ROp, rd: u8, rs: u8, rt: u8) -> Instruction {
        Instruction::R {
            op,
            rd: reg(rd),
            rs: reg(rs),
            rt: reg(rt),
        }
    }

    fn i(op: IOp, rt: u8, rs: u8, imm: i32) -> Instruction {
        Instruction::I {
            op,
            rt: reg(rt),
            rs: reg(rs),
            imm,
        }
    }

    #[test]
    fn parses_add() {
        assert_eq!(parse("add $t0, $t1, $t2").unwrap(), r(ROp::Add, 8, 9, 10));
    }

    #[test]
    fn parses_all_r_ops() {
        let cases = [
            ("add", ROp::Add),
            ("sub", ROp::Sub),
            ("and", ROp::And),
            ("or", ROp::Or),
            ("slt", ROp::Slt),
            ("nor", ROp::Nor),
            ("xor", ROp::Xor),
        ];

        for (name, op) in cases {
            let src = format!("{name} $t0, $t1, $t2");
            assert_eq!(parse(&src).unwrap(), r(op, 8, 9, 10), "mnemonic {name}");
        }
    }

    #[test]
    fn parses_add_case_insensitively() {
        assert_eq!(
            parse("ADD $S0, $ZERO, $FP").unwrap(),
            r(ROp::Add, 16, 0, 30)
        );
    }

    #[test]
    fn parses_immediate_ops() {
        assert_eq!(
            parse("addi $t0, $t1, -0x10").unwrap(),
            i(IOp::Addi, 8, 9, -16)
        );
        assert_eq!(
            parse("slti $t0, $t1, -32768").unwrap(),
            i(IOp::Slti, 8, 9, -32768)
        );
        assert_eq!(
            parse("andi $t0, $t1, 0xFFFF").unwrap(),
            i(IOp::Andi, 8, 9, 65535)
        );
        assert_eq!(parse("ori $t0, $t1, 0").unwrap(), i(IOp::Ori, 8, 9, 0));
    }

    #[test]
    fn parses_plus_sign() {
        assert_eq!(parse("addi $t0, $t1, +5").unwrap(), i(IOp::Addi, 8, 9, 5));
        assert_eq!(
            parse("addi $t0, $t1, +0x10").unwrap(),
            i(IOp::Addi, 8, 9, 16)
        );
    }

    #[test]
    fn parses_memory_ops() {
        assert_eq!(parse("lw $t0, 8($sp)").unwrap(), i(IOp::Lw, 8, 29, 8));
        assert_eq!(parse("sw $t0, ($sp)").unwrap(), i(IOp::Sw, 8, 29, 0));
        assert_eq!(parse("lw $t0, 8 ( $sp )").unwrap(), i(IOp::Lw, 8, 29, 8));
        assert_eq!(parse("lw $t0, -4($sp)").unwrap(), i(IOp::Lw, 8, 29, -4));
    }

    #[test]
    fn parses_branch_and_jump() {
        assert_eq!(
            parse("beq $t0, $t1, 0x00400010").unwrap(),
            Instruction::Branch {
                op: BranchOp::Beq,
                rs: reg(8),
                rt: reg(9),
                target: 0x0040_0010,
            }
        );
        assert_eq!(
            parse("bne $t0, $t1, 4096").unwrap(),
            Instruction::Branch {
                op: BranchOp::Bne,
                rs: reg(8),
                rt: reg(9),
                target: 4096,
            }
        );
        assert_eq!(
            parse("j 0x00400000").unwrap(),
            Instruction::Jump {
                target: 0x0040_0000,
            }
        );
    }

    #[test]
    fn parses_leading_zero_as_decimal() {
        assert_eq!(parse("addi $t0, $t1, 012").unwrap(), i(IOp::Addi, 8, 9, 12));
    }

    #[test]
    fn parses_syscall() {
        assert_eq!(parse("syscall").unwrap(), Instruction::Syscall);
        assert_eq!(parse("SYSCALL").unwrap(), Instruction::Syscall);
        assert_eq!(parse("syscall # exit").unwrap(), Instruction::Syscall);
    }

    #[test]
    fn rejects_missing_comma() {
        let err = parse("add $t0 $t1 $t2").unwrap_err();
        assert_eq!(err.kind, ParseErrorKind::ExpectedComma);
    }

    #[test]
    fn rejects_missing_memory_comma() {
        let err = parse("lw $t0 8($sp)").unwrap_err();
        assert_eq!(err.kind, ParseErrorKind::ExpectedComma);
    }

    #[test]
    fn rejects_wrong_operand_count() {
        let err = parse("add $t0, $t1").unwrap_err();
        assert_eq!(
            err.kind,
            ParseErrorKind::WrongOperandCount {
                expected: 3,
                found: 2,
            }
        );
    }

    #[test]
    fn rejects_unknown_instruction() {
        let err = parse("li $t0, 5").unwrap_err();
        assert_eq!(err.kind, ParseErrorKind::UnknownMnemonic("li".to_string()));
    }

    #[test]
    fn rejects_empty_input() {
        let err = parse("   ").unwrap_err();
        assert_eq!(err.kind, ParseErrorKind::EmptyInput);
    }

    #[test]
    fn rejects_invalid_register() {
        let err = parse("add $t10, $t1, $t2").unwrap_err();
        assert_eq!(
            err.kind,
            ParseErrorKind::InvalidRegister("$t10".to_string())
        );
    }

    #[test]
    fn rejects_out_of_range_immediates() {
        let err = parse("addi $t0, $t1, 32768").unwrap_err();
        assert_eq!(
            err.kind,
            ParseErrorKind::ImmediateOutOfRange {
                value: 32768,
                min: -32768,
                max: 32767,
            }
        );

        let err = parse("andi $t0, $t1, -1").unwrap_err();
        assert_eq!(
            err.kind,
            ParseErrorKind::ImmediateOutOfRange {
                value: -1,
                min: 0,
                max: 65535,
            }
        );
    }

    #[test]
    fn rejects_bad_targets() {
        let err = parse("beq $t0, $t1, 2").unwrap_err();
        assert_eq!(err.kind, ParseErrorKind::TargetNotAligned { value: 2 });

        let err = parse("j -4").unwrap_err();
        assert_eq!(err.kind, ParseErrorKind::TargetOutOfRange { value: -4 });
    }

    #[test]
    fn rejects_unsupported_numbers() {
        let err = parse("addi $t0, $t1, 0b1010").unwrap_err();
        assert_eq!(
            err.kind,
            ParseErrorKind::InvalidNumber("0b1010".to_string())
        );

        let err = parse("addi $t0, $t1, 1.5").unwrap_err();
        assert_eq!(err.kind, ParseErrorKind::InvalidNumber("1.5".to_string()));
    }

    #[test]
    fn rejects_non_memory_load() {
        let err = parse("lw $t0, 8").unwrap_err();
        assert_eq!(err.kind, ParseErrorKind::ExpectedMemoryOperand);
    }

    #[test]
    fn rejects_labels_and_directives() {
        let err = parse(".text").unwrap_err();
        assert_eq!(err.kind, ParseErrorKind::ExpectedMnemonic);

        let err = parse("loop: add $t0, $t1, $t2").unwrap_err();
        assert_eq!(err.kind, ParseErrorKind::ExpectedMnemonic);
    }

    #[test]
    fn rejects_second_instruction() {
        let err = parse("add $t0, $t1, $t2\nsub $t0, $t1, $t2").unwrap_err();
        assert_eq!(err.kind, ParseErrorKind::TrailingInput);
    }

    #[test]
    fn rejects_syntax_errors() {
        let err = parse("add $t0, $t1,").unwrap_err();
        assert_eq!(err.kind, ParseErrorKind::SyntaxError);
    }

    #[test]
    fn parses_trailing_hash_comment() {
        assert_eq!(
            parse("add $t0, $t1, $t2 # add two registers").unwrap(),
            r(ROp::Add, 8, 9, 10)
        );
    }

    #[test]
    fn non_ascii_error_span_stays_within_input() {
        let source = "add $t0, $t1, $t2 ✓";
        let err = parse(source).unwrap_err();

        assert!(err.span.end <= source.len(), "{err:?}");
    }
}

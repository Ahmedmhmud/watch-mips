use std::fmt;

use crate::isa::Register;

/// Errors produced while turning a machine word into control signals.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeError {
    /// The 6-bit opcode is not part of the supported instruction subset.
    UnsupportedOpcode(u8),
    /// An R-type instruction uses a funct that is not supported.
    UnsupportedFunct(u8),
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedOpcode(opcode) => write!(f, "unsupported opcode {opcode:#04X}"),
            Self::UnsupportedFunct(funct) => write!(f, "unsupported funct {funct:#04X}"),
        }
    }
}

impl std::error::Error for DecodeError {}

/// The fields of a 32-bit instruction word, with no signedness applied.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub struct Decoded {
    pub opcode: u8,
    pub rs: Register,
    pub rt: Register,
    pub rd: Register,
    pub funct: u8,
    pub imm16: u16,
    pub addr26: u32,
}

/// Splits an instruction word into its fields.
pub fn decode(word: u32) -> Decoded {
    Decoded {
        opcode: (word >> 26) as u8,
        rs: Register::from_bits((word >> 21) as u8),
        rt: Register::from_bits((word >> 16) as u8),
        rd: Register::from_bits((word >> 11) as u8),
        funct: (word & 0x3F) as u8,
        imm16: word as u16,
        addr26: word & 0x03FF_FFFF,
    }
}

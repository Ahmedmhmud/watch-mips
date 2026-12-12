//! Opcode and funct field values for the supported MIPS subset.

pub(crate) const OP_R_TYPE: u8 = 0x00;
pub(crate) const OP_J: u8 = 0x02;
pub(crate) const OP_BEQ: u8 = 0x04;
pub(crate) const OP_BNE: u8 = 0x05;
pub(crate) const OP_ADDI: u8 = 0x08;
pub(crate) const OP_SLTI: u8 = 0x0A;
pub(crate) const OP_ANDI: u8 = 0x0C;
pub(crate) const OP_ORI: u8 = 0x0D;
pub(crate) const OP_LW: u8 = 0x23;
pub(crate) const OP_SW: u8 = 0x2B;

pub(crate) const FUNCT_SYS: u8 = 0x0C;
pub(crate) const FUNCT_ADD: u8 = 0x20;
pub(crate) const FUNCT_SUB: u8 = 0x22;
pub(crate) const FUNCT_AND: u8 = 0x24;
pub(crate) const FUNCT_OR: u8 = 0x25;
pub(crate) const FUNCT_XOR: u8 = 0x26;
pub(crate) const FUNCT_NOR: u8 = 0x27;
pub(crate) const FUNCT_SLT: u8 = 0x2A;

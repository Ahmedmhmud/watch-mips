use serde::Serialize;

use super::control_unit::ControlSignals;
use crate::asm::decode::Decoded;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum WaitingForInput {
    Int,
    Char,
}

#[derive(Debug, Clone, Serialize)]
pub struct Snapshot {
    // Instruction information
    pub decoded: Decoded,

    // Control signals
    pub control_signals: ControlSignals,

    // Wire values
    pub alu_result: u32,
    pub memory_output: u32,
    pub write_back_data: u32,
    pub next_pc: u32,

    // Register values after execution
    pub registers: [u32; 32],

    // Active wires and components
    pub active_wires: Vec<String>,
    pub active_components: Vec<String>,

    // Syscall information
    pub output: Option<String>,
    pub waiting_for_input: Option<WaitingForInput>,
}

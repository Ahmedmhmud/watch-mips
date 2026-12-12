use std::fmt;

use crate::active_components::active_components;
use crate::asm::decode::{DecodeError, decode};
use crate::asm::encoder::{EncodeError, encode};
use crate::asm::parser::parse;
use crate::components::alu::alu;
use crate::components::alu_control::alu_control;
use crate::components::control_unit::{BranchKind, ImmExt, control_unit};
use crate::components::instruction_mem::InstructionMem;
use crate::components::memory::{Memory, MemoryError};
use crate::components::mux::mux2;
use crate::components::register_file::RegisterFile;
use crate::components::result::{Snapshot, WaitingForInput};
use crate::components::sign_extend::sign_extend;
use crate::isa::Register;
use crate::syscall::{Action, SyscallError, syscall_action};
use crate::wires;

/// Errors produced while executing one instruction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExecuteError {
    Encode(EncodeError),
    Decode(DecodeError),
    Memory(MemoryError),
    Syscall(SyscallError),
    WaitingForInput,
    NoPendingRead,
    InvalidInput(&'static str),
}

impl fmt::Display for ExecuteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Encode(error) => write!(f, "encode error: {error}"),
            Self::Decode(error) => write!(f, "scope error: {error}"),
            Self::Memory(error) => write!(f, "memory error: {error}"),
            Self::Syscall(error) => write!(f, "syscall error: {error}"),
            Self::WaitingForInput => write!(f, "waiting for input: call provide_input first"),
            Self::NoPendingRead => write!(f, "no input was requested"),
            Self::InvalidInput(message) => write!(f, "invalid input: {message}"),
        }
    }
}

impl std::error::Error for ExecuteError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Encode(error) => Some(error),
            Self::Decode(error) => Some(error),
            Self::Memory(error) => Some(error),
            Self::Syscall(error) => Some(error),
            _ => None,
        }
    }
}

impl From<EncodeError> for ExecuteError {
    fn from(error: EncodeError) -> Self {
        Self::Encode(error)
    }
}

impl From<DecodeError> for ExecuteError {
    fn from(error: DecodeError) -> Self {
        Self::Decode(error)
    }
}

impl From<MemoryError> for ExecuteError {
    fn from(error: MemoryError) -> Self {
        Self::Memory(error)
    }
}

impl From<SyscallError> for ExecuteError {
    fn from(error: SyscallError) -> Self {
        Self::Syscall(error)
    }
}

pub struct Cpu {
    pc: u32,
    instruction_mem: InstructionMem,
    register_file: RegisterFile,
    data_mem: Memory,
    pending_read: Option<(Action, Snapshot)>,
}

impl Cpu {
    pub fn new() -> Self {
        Self {
            pc: 0,
            instruction_mem: InstructionMem::new(),
            register_file: RegisterFile::new(),
            data_mem: Memory::new(),
            pending_read: None,
        }
    }

    pub fn pc(&self) -> u32 {
        self.pc
    }

    pub fn execute(&mut self, input: &str) -> Result<Snapshot, ExecuteError> {
        if self.pending_read.is_some() {
            return Err(ExecuteError::WaitingForInput);
        }
        /*
         * this is holding Instruction now
         * We don't need to handle the parse error here as the
         * Frontend will never call this function with invalid input.
         */
        let parsed = parse(input).expect("frontend validates input before execute");
        // holding the instruction in binary form
        let encoded = encode(parsed, self.pc)?;
        // This has nothing to do wil the pipeline now but for future enhancements
        self.instruction_mem.load(encoded);
        // Now fr the decoding step
        let decoded = decode(encoded);
        // End of decoding step
        let normal_pc = self.pc.wrapping_add(4);

        // Execution stage
        //signals
        let control_signals = control_unit(decoded.opcode, decoded.funct)?;
        let alu_op = alu_control(control_signals.alu_op, decoded.funct)?;

        // Register file inputs
        let (read_data1, read_data2) = self.register_file.read(decoded.rs, decoded.rt);
        let write_reg = mux2(control_signals.reg_dst, decoded.rt, decoded.rd);

        // ALU inputs
        // Logical immediates are zero-extended, the rest sign-extended.
        let immediate = match control_signals.ext {
            ImmExt::Sign => sign_extend(decoded.imm16),
            ImmExt::Zero => decoded.imm16 as u32,
        };
        let alu_operand2 = mux2(control_signals.alu_src, read_data2, immediate);

        // ALU execution
        let alu_result = alu(alu_op, read_data1, alu_operand2);

        // handling branching & jumping logic
        let jump_addr = (normal_pc & 0xF000_0000) | (decoded.addr26 << 2);
        let branch_addr = normal_pc.wrapping_add(immediate << 2);
        let taken = match control_signals.branch {
            BranchKind::None => false,
            BranchKind::Eq => alu_result.zero,
            BranchKind::Ne => !alu_result.zero,
        };

        let branch_mux = mux2(taken, normal_pc, branch_addr);
        let next_pc = mux2(control_signals.jump, branch_mux, jump_addr);

        // Memory stage
        if control_signals.mem_write {
            self.data_mem.write(alu_result.value, read_data2)?;
        }

        let memory_output = if control_signals.mem_read {
            self.data_mem.read(alu_result.value)?
        } else {
            0
        };

        // Writeback stage
        let write_back_data = mux2(control_signals.mem_to_reg, alu_result.value, memory_output);
        self.register_file
            .write(write_reg, write_back_data, control_signals.reg_write);
        self.pc = next_pc;

        // Syscall handling
        let mut syscall_info = (-1, -1); // This means that it is not printing action
        let mut pending: Option<Action> = None;
        if control_signals.syscall {
            let v0 = self
                .register_file
                .read_one(Register::from_name("$v0").unwrap());
            let action = syscall_action(v0)?;
            match action {
                Action::PrintInt | Action::PrintChar => {
                    let a0 = self
                        .register_file
                        .read_one(Register::from_name("$a0").unwrap());
                    syscall_info = (v0 as i32, a0 as i32);
                }
                Action::ReadInt => {
                    pending = Some(Action::ReadInt);
                }
                Action::ReadChar => {
                    pending = Some(Action::ReadChar);
                }
                Action::EXIT => {
                    self.clear();
                }
            }
        }

        let output = match syscall_info.0 {
            1 => Some((syscall_info.1 as i32).to_string()),
            11 => char::from_u32(syscall_info.1 as u32).map(|c| c.to_string()),
            _ => None,
        };

        let active_wires = wires::active_wires(&control_signals, taken, alu_result.zero);
        let active_components = active_components(&control_signals);

        let waiting_for_input = match pending {
            Some(Action::ReadInt) => Some(WaitingForInput::Int),
            Some(Action::ReadChar) => Some(WaitingForInput::Char),
            _ => None,
        };

        let snapshot = Snapshot {
            decoded,
            control_signals,
            alu_result: alu_result.value,
            memory_output,
            write_back_data,
            next_pc: self.pc,
            registers: self.register_file.registers(),
            active_wires,
            active_components,
            output,
            waiting_for_input,
        };

        if let Some(kind) = pending {
            self.pending_read = Some((kind, snapshot.clone()));
        }
        Ok(snapshot)
    }

    pub fn clear(&mut self) {
        *self = Self::new();
    }

    pub fn provide_input(&mut self, value: &str) -> Result<Snapshot, ExecuteError> {
        let (kind, _) = self
            .pending_read
            .as_ref()
            .ok_or(ExecuteError::NoPendingRead)?;
        let word = match kind {
            Action::ReadInt => value
                .trim()
                .parse::<i32>()
                .map_err(|_| ExecuteError::InvalidInput("enter a whole number"))?
                as u32,
            _ => value.chars().next().unwrap_or('\n') as u32,
        };
        let (_, mut snapshot) = self
            .pending_read
            .take()
            .ok_or(ExecuteError::NoPendingRead)?;
        self.register_file
            .write(Register::from_name("$v0").unwrap(), word, true);
        snapshot.registers = self.register_file.registers();
        snapshot.waiting_for_input = None;
        Ok(snapshot)
    }
}

impl Default for Cpu {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::isa::Register;

    fn reg(index: u8) -> Register {
        Register::from_index(index).unwrap()
    }

    fn cpu_with(registers: &[(u8, u32)]) -> Cpu {
        let mut cpu = Cpu::new();

        for &(index, value) in registers {
            cpu.register_file.write(reg(index), value, true);
        }

        cpu
    }

    #[test]
    fn executes_r_type_and_advances_pc() {
        let mut cpu = cpu_with(&[(9, 7), (10, 5)]);

        let snapshot = cpu.execute("add $t0, $t1, $t2").unwrap();

        assert_eq!(snapshot.alu_result, 12);
        assert_eq!(snapshot.write_back_data, 12);
        assert_eq!(snapshot.next_pc, 4);
        assert_eq!(snapshot.registers[8], 12);
        assert_eq!(cpu.pc(), 4);
    }

    #[test]
    fn sign_extends_arithmetic_immediates() {
        let mut cpu = cpu_with(&[(9, 1)]);

        let snapshot = cpu.execute("addi $t0, $t1, -1").unwrap();

        assert_eq!(snapshot.alu_result, 0);
        assert_eq!(snapshot.registers[8], 0);
    }

    #[test]
    fn zero_extends_logical_immediates() {
        let mut cpu = cpu_with(&[(9, 0xFFFF_FFFF)]);

        let snapshot = cpu.execute("andi $t0, $t1, 0xFFFF").unwrap();

        assert_eq!(snapshot.alu_result, 0x0000_FFFF);
        assert_eq!(snapshot.registers[8], 0x0000_FFFF);
    }

    #[test]
    fn stores_and_loads_words() {
        let mut cpu = cpu_with(&[(8, 0xDEAD_BEEF), (29, 0x1000)]);

        cpu.execute("sw $t0, 0($sp)").unwrap();
        assert_eq!(cpu.data_mem.read(0x1000), Ok(0xDEAD_BEEF));

        let snapshot = cpu.execute("lw $t1, 0($sp)").unwrap();

        assert_eq!(snapshot.memory_output, 0xDEAD_BEEF);
        assert_eq!(snapshot.write_back_data, 0xDEAD_BEEF);
        assert_eq!(snapshot.registers[9], 0xDEAD_BEEF);
        assert_eq!(cpu.pc(), 8);
    }

    #[test]
    fn executes_instructions_sequentially() {
        let mut cpu = cpu_with(&[(9, 4)]);

        cpu.execute("addi $t0, $t1, 1").unwrap();
        let snapshot = cpu.execute("addi $t2, $t0, 1").unwrap();

        assert_eq!(snapshot.next_pc, 8);
        assert_eq!(snapshot.registers[8], 5);
        assert_eq!(snapshot.registers[10], 6);
    }

    #[test]
    fn taken_branch_skips_the_next_instruction() {
        let mut cpu = cpu_with(&[(8, 1), (9, 1)]);

        let snapshot = cpu.execute("beq $t0, $t1, 8").unwrap();

        assert_eq!(snapshot.next_pc, 8);
        assert_eq!(cpu.pc(), 8);
    }

    #[test]
    fn untaken_branch_falls_through() {
        let mut cpu = cpu_with(&[(8, 1), (9, 2)]);

        let snapshot = cpu.execute("beq $t0, $t1, 8").unwrap();

        assert_eq!(snapshot.next_pc, 4);
        assert_eq!(cpu.pc(), 4);
    }

    #[test]
    fn bne_branches_when_operands_differ() {
        let mut cpu = cpu_with(&[(8, 1), (9, 2)]);

        let snapshot = cpu.execute("bne $t0, $t1, 8").unwrap();

        assert_eq!(snapshot.next_pc, 8);
    }

    #[test]
    fn jump_uses_the_encoded_target() {
        let mut cpu = Cpu::new();

        let snapshot = cpu.execute("j 0x00400000").unwrap();

        assert_eq!(snapshot.next_pc, 0x0040_0000);
        assert_eq!(cpu.pc(), 0x0040_0000);
    }

    #[test]
    fn snapshot_contains_active_datapath_wires() {
        let mut cpu = cpu_with(&[(8, 1), (9, 1)]);

        let snapshot = cpu.execute("beq $t0, $t1, 8").unwrap();

        assert!(snapshot.active_wires.iter().any(|wire| wire == "and-pcsrc"));
        assert!(snapshot.active_wires.iter().any(|wire| wire == "branch"));
        assert!(
            snapshot
                .active_components
                .iter()
                .any(|component| component == "and-gate")
        );
    }

    #[test]
    fn snapshot_lights_the_zero_wire_when_the_alu_result_is_zero() {
        let mut cpu = cpu_with(&[(9, 5), (10, 5)]);

        let snapshot = cpu.execute("sub $t0, $t1, $t2").unwrap();

        assert_eq!(snapshot.alu_result, 0);
        assert!(snapshot.active_wires.iter().any(|wire| wire == "zero-and"));
    }

    #[test]
    fn snapshot_lights_the_branch_path_for_a_taken_bne() {
        let mut cpu = cpu_with(&[(8, 1), (9, 2)]);

        let snapshot = cpu.execute("bne $t0, $t1, 8").unwrap();

        assert_eq!(snapshot.next_pc, 8);
        assert!(snapshot.active_wires.iter().any(|wire| wire == "zero-and"));
        assert!(snapshot.active_wires.iter().any(|wire| wire == "and-pcsrc"));
    }

    #[test]
    fn misaligned_pc_reports_an_encode_error() {
        let mut cpu = Cpu::new();
        cpu.pc = 2;

        let error = cpu.execute("add $t0, $t1, $t2").unwrap_err();

        assert_eq!(
            error,
            ExecuteError::Encode(EncodeError::PcMisaligned { pc: 2 })
        );
        assert_eq!(cpu.pc(), 2);
    }

    #[test]
    fn misaligned_store_reports_a_memory_error() {
        let mut cpu = cpu_with(&[(8, 1), (29, 0x1000)]);

        let error = cpu.execute("sw $t0, 2($sp)").unwrap_err();

        assert_eq!(
            error,
            ExecuteError::Memory(MemoryError::UnalignedAccess { addr: 0x1002 })
        );
        assert_eq!(cpu.pc(), 0);
    }

    #[test]
    fn misaligned_load_reports_a_memory_error() {
        let mut cpu = cpu_with(&[(29, 0x1000)]);

        let error = cpu.execute("lw $t0, 2($sp)").unwrap_err();

        assert_eq!(
            error,
            ExecuteError::Memory(MemoryError::UnalignedAccess { addr: 0x1002 })
        );
        assert_eq!(cpu.pc(), 0);
    }

    #[test]
    fn clear_resets_the_cpu() {
        let mut cpu = cpu_with(&[(9, 4)]);

        cpu.execute("addi $t0, $t1, 1").unwrap();
        cpu.clear();

        assert_eq!(cpu.pc(), 0);
        assert_eq!(cpu.register_file.registers(), [0; 32]);
        assert_eq!(cpu.data_mem.read(0x1000), Ok(0));
    }

    #[test]
    fn read_int_syscall_waits_for_input_and_writes_v0() {
        let mut cpu = cpu_with(&[(2, 2)]);

        let snapshot = cpu.execute("syscall").unwrap();

        assert_eq!(snapshot.waiting_for_input, Some(WaitingForInput::Int));
        assert_eq!(snapshot.output, None);

        let snapshot = cpu.provide_input("42").unwrap();

        assert_eq!(snapshot.waiting_for_input, None);
        assert_eq!(snapshot.output, None);
        assert_eq!(snapshot.registers[2], 42);
    }

    #[test]
    fn read_char_syscall_accepts_the_first_character() {
        let mut cpu = cpu_with(&[(2, 12)]);

        let snapshot = cpu.execute("syscall").unwrap();

        assert_eq!(snapshot.waiting_for_input, Some(WaitingForInput::Char));
        assert_eq!(snapshot.output, None);

        let snapshot = cpu.provide_input("abc").unwrap();

        assert_eq!(snapshot.waiting_for_input, None);
        assert_eq!(snapshot.registers[2], 'a' as u32);
    }

    #[test]
    fn invalid_read_input_keeps_waiting() {
        let mut cpu = cpu_with(&[(2, 2)]);
        cpu.execute("syscall").unwrap();

        assert_eq!(
            cpu.provide_input("abc").unwrap_err(),
            ExecuteError::InvalidInput("enter a whole number")
        );
        assert!(cpu.pending_read.is_some());

        let snapshot = cpu.provide_input("-7").unwrap();

        assert_eq!(snapshot.registers[2], (-7i32) as u32);
    }

    #[test]
    fn execute_while_waiting_for_input_is_rejected() {
        let mut cpu = cpu_with(&[(2, 2)]);
        cpu.execute("syscall").unwrap();

        assert_eq!(
            cpu.execute("add $t0, $t1, $t2").unwrap_err(),
            ExecuteError::WaitingForInput
        );
    }

    #[test]
    fn provide_input_without_a_pending_read_is_rejected() {
        let mut cpu = Cpu::new();

        assert_eq!(
            cpu.provide_input("1").unwrap_err(),
            ExecuteError::NoPendingRead
        );
    }

    #[test]
    fn exit_reports_the_reset_pc() {
        let mut cpu = cpu_with(&[(2, 10)]);

        let snapshot = cpu.execute("syscall").unwrap();

        assert_eq!(snapshot.next_pc, 0);
        assert_eq!(cpu.pc(), 0);
    }
}

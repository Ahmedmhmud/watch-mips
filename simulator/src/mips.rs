use std::fmt;

use crate::isa::Register;
use crate::syscall::{syscall_action, Action, SyscallError};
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
use crate::components::result::Snapshot;
use crate::components::sign_extend::sign_extend;
use crate::wires;

/// Errors produced while executing one instruction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExecuteError {
    Encode(EncodeError),
    Decode(DecodeError),
    Memory(MemoryError),
    Syscall(SyscallError),
}

impl fmt::Display for ExecuteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Encode(error) => write!(f, "encode error: {error}"),
            Self::Decode(error) => write!(f, "scope error: {error}"),
            Self::Memory(error) => write!(f, "memory error: {error}"),
            Self::Syscall(error) => write!(f, "syscall error: {error}"),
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
}

impl Cpu {
    pub fn new() -> Self {
        Self {
            pc: 0,
            instruction_mem: InstructionMem::new(),
            register_file: RegisterFile::new(),
            data_mem: Memory::new(),
        }
    }

    pub fn pc(&self) -> u32 {
        self.pc
    }

    pub fn execute(&mut self, input: &str) -> Result<Snapshot, ExecuteError> {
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
        if control_signals.syscall {
            let v0 = self.register_file.read_one(Register::from_name("$v0").unwrap());
            let action = syscall_action(v0)?;
            match action {
                Action::PRINT_INT | Action::PRINT_CHAR => {
                    let a0 = self.register_file.read_one(Register::from_name("$a0").unwrap());
                    syscall_info = (v0, a0);
                },
                Action::READ_INT => {
                    
                },
                Action::READ_CHAR => {
                
                },
                Action::Exit => {
                    self.clear();
                }
            }
        }

        let active_wires = wires::active_wires(&control_signals, taken, alu_result.zero);
        let active_components = active_components(&control_signals);

        Ok(Snapshot {
            decoded,
            control_signals,
            alu_result: alu_result.value,
            memory_output,
            write_back_data,
            next_pc,
            registers: self.register_file.registers(),
            active_wires,
            active_components,
        })
    }

    pub fn clear(&mut self) {
        *self = Self::new();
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
}

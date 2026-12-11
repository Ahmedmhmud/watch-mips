use crate::isa::Register;

pub struct RegisterFile {
    registers: [u32; 32],
}

impl RegisterFile {
    pub fn new() -> Self {
        Self { registers: [0; 32] }
    }

    pub fn read(&self, r1: Register, r2: Register) -> (u32, u32) {
        let value1 = self.registers[r1.index() as usize];
        let value2 = self.registers[r2.index() as usize];

        (value1, value2)
    }

    pub fn read_one(&self, reg: Register) -> u32 {
        self.registers[reg.index() as usize]
    }

    pub fn write(&mut self, reg: Register, value: u32, enable: bool) {
        if enable && reg.index() != 0 {
            self.registers[reg.index() as usize] = value;
        }
    }

    pub fn registers(&self) -> [u32; 32] {
        self.registers
    }
}

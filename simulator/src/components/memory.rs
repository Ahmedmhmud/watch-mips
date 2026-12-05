use std::collections::HashMap;
use std::fmt;

pub struct Memory {
    data: HashMap<u32, u32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MemoryError {
    UnalignedAccess { addr: u32 },
}

impl fmt::Display for MemoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnalignedAccess { addr } => {
                write!(f, "Unaligned memory access at address {:#010X}", addr)
            }
        }
    }
}

impl std::error::Error for MemoryError {}

impl Memory {
    pub fn new() -> Self {
        Self {
            data: HashMap::new(),
        }
    }

    pub fn read(&self, addr: u32) -> Result<u32, MemoryError> {
        if addr % 4 != 0 {
            return Err(MemoryError::UnalignedAccess { addr });
        }
        Ok(*self.data.get(&addr).unwrap_or(&0))
    }

    pub fn write(&mut self, addr: u32, value: u32) -> Result<(), MemoryError> {
        if addr % 4 != 0 {
            return Err(MemoryError::UnalignedAccess { addr });
        }
        self.data.insert(addr, value);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{Memory, MemoryError};

    #[test]
    fn reads_uninitialized_word_as_zero() {
        let memory = Memory::new();

        assert_eq!(memory.read(0x1000), Ok(0));
    }

    #[test]
    fn writes_and_reads_word() {
        let mut memory = Memory::new();

        assert_eq!(memory.write(0x1000, 0xDEAD_BEEF), Ok(()));
        assert_eq!(memory.read(0x1000), Ok(0xDEAD_BEEF));
    }

    #[test]
    fn overwrites_existing_word() {
        let mut memory = Memory::new();

        memory.write(0x1000, 1).unwrap();
        memory.write(0x1000, 2).unwrap();

        assert_eq!(memory.read(0x1000), Ok(2));
    }

    #[test]
    fn keeps_words_independent() {
        let mut memory = Memory::new();

        memory.write(0x1000, 1).unwrap();
        memory.write(0x1004, 2).unwrap();

        assert_eq!(memory.read(0x1000), Ok(1));
        assert_eq!(memory.read(0x1004), Ok(2));
    }

    #[test]
    fn rejects_unaligned_read() {
        let memory = Memory::new();

        assert_eq!(
            memory.read(0x1002),
            Err(MemoryError::UnalignedAccess { addr: 0x1002 })
        );
    }

    #[test]
    fn rejects_unaligned_write() {
        let mut memory = Memory::new();

        assert_eq!(
            memory.write(0x1002, 1),
            Err(MemoryError::UnalignedAccess { addr: 0x1002 })
        );
    }

    #[test]
    fn unaligned_write_does_not_modify_memory() {
        let mut memory = Memory::new();

        assert!(memory.write(0x1002, 1).is_err());
        assert_eq!(memory.read(0x1000), Ok(0));
    }
}

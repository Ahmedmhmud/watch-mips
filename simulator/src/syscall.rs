use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Action {
    PrintInt = 1,
    ReadInt = 2,
    PrintChar = 11,
    ReadChar = 12,
    EXIT = 10,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SyscallError {
    UnsupportedCode { code: u32 },
}

impl fmt::Display for SyscallError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedCode { code } => {
                write!(f, "Unsupported syscall code: {}", code)
            }
        }
    }
}

impl std::error::Error for SyscallError {}

pub fn syscall_action(v0: u32) -> Result<Action, SyscallError> {
    match v0 {
        1 => Ok(Action::PrintInt),
        2 => Ok(Action::ReadInt),
        11 => Ok(Action::PrintChar),
        12 => Ok(Action::ReadChar),
        10 => Ok(Action::EXIT),
        _ => Err(SyscallError::UnsupportedCode { code: v0 }),
    }
}

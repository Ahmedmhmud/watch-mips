use crate::isa::Register;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Action {
    PRINT_INT,
    READ_INT,
    PRINT_CHAR,
    READ_CHAR,
    EXIT,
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
        1 => Ok(Action::PRINT_INT),
        2 => Ok(Action::READ_INT),
        11 => Ok(Action::PRINT_CHAR),
        12 => Ok(Action::READ_CHAR),
        10 => Ok(Action::EXIT),
        _ => Err(SyscallError::UnsupportedCode { code: v0 }),
    }
}

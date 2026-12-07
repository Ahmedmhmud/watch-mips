#[derive(Default)]
pub struct InstructionMem {
    word: u32,
}

impl InstructionMem {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn load(&mut self, word: u32) {
        self.word = word;
    }

    pub fn read(&self, _pc: u32) -> u32 {
        self.word
    }
}

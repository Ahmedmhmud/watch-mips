use std::collections::{HashMap, hash_map};

pub struct Memory{
    data:HashMap<u32,u32>,
}

impl Memory{
    pub fn new() -> Self{
        Self { 
            data: HashMap::new(),
        }
    }

    pub fn read(&self, addr: u32)-> u32{
        *self.data.get(&addr).unwrap_or(&0)
    }

    pub fn write(&mut self,addr: u32,value: u32){
        self.data.insert(addr, value);
    }
}
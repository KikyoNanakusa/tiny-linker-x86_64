use super::segment::{Flag, Type};

#[derive(Debug, Clone)]
pub struct ProgramHeader {
    pub r#type: Type, 
    pub flags: Vec<Flag>,
    pub offset: u64, 
    pub vaddr: u64, 
    pub paddr: u64, 
    pub filesz: u64, 
    pub memsz: u64, 
    pub align: u64
}



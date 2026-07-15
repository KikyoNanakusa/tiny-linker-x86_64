#[derive(Debug, Clone, Copy)]
#[repr(u32)]
pub enum Type {
    Load = 1,
}

#[derive(Debug, Clone, Copy)]
#[repr(u32)]
pub enum Flag {
    Executable = 0x1, 
    Writable = 0x2, 
    Readable = 0x4,
}

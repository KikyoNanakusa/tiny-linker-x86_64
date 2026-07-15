#[derive(Default, Debug, PartialEq, Eq, Clone, Copy)]
#[repr(u32)]
pub enum SectionType {
    #[default]
    Null = 0,
    ProgBits = 1,
    SymTab = 2,
    StrTab = 3,
    Rela = 4,
    Note = 7,
    NoBits = 8,
}

#[derive(Default, Debug, PartialEq, Eq, Clone, Copy)]
#[repr(u64)]
pub enum SectionFlag {
    #[default]
    None = 0,
    Write = 0x1,
    Alloc = 0x2,
    ExecInstr = 0x4,
}

#[derive(Default, Debug, PartialEq, Eq, Clone)]
pub struct Header {
    pub name_idx: u32,
    pub name: String,
    pub r#type: SectionType,
    pub flags: Vec<SectionFlag>,
    pub addr: u64,
    pub offset: u64,
    pub size: u64,
    pub link: u32,
    pub info: u32,
    pub addralign: u64,
    pub entsize: u64,
    pub data: Vec<u8>,
}

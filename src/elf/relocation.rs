#[derive(Default, Debug, PartialEq, Eq, Clone, Copy)]
#[repr(u32)]
pub enum RelocationType {
    #[default]
    Unknown = 0,
    X86_64Pc32 = 2,
    Aarch64AdrPrelLo21 = 274,
}

#[derive(Default, Debug, PartialEq, Eq, Clone, Copy)]
pub struct Info {
    pub r#type: RelocationType,
    pub symbol_index: u32,
}

#[derive(Default, Debug, PartialEq, Eq, Clone, Copy)]
pub struct Rela {
    pub offset: u64,
    pub info: Info,
    pub addend: i64,
}

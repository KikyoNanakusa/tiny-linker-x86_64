#[derive(Default, Debug, PartialEq, Eq, Clone, Copy)]
#[repr(u8)]
pub enum Binding {
    #[default]
    Local = 0,
    Global = 1,
}

#[derive(Default, Debug, PartialEq, Eq, Clone, Copy)]
#[repr(u8)]
pub enum SymbolType {
    #[default]
    NoType = 0,
    Object = 1,
    Func = 2,
    Section = 3,
    File = 4,
}

#[derive(Default, Debug, PartialEq, Eq, Clone, Copy)]
pub struct Info {
    pub r#type: SymbolType,
    pub binding: Binding,
}

#[derive(Default, Debug, PartialEq, Eq, Clone, Copy)]
#[repr(u8)]
pub enum Visibility {
    #[default]
    Default = 0,
    Internal = 1,
    Hidden = 2,
    Protected = 3,
}

#[derive(Default, Debug, PartialEq, Eq, Clone)]
pub struct Symbol {
    pub name: String,
    pub info: Info,
    pub other: Visibility,
    pub shndx: u16,
    pub value: u64,
    pub size: u64,
}

pub const SYMBOL_UNDEFINED: u16 = 0;

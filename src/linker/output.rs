use std::borrow::Cow;

use crate::elf::section::{SectionFlag, SectionType};
use crate::elf::symbol::{self, Binding};

#[derive(Debug, Clone)]
pub struct Section<'a> {
    pub name: Cow<'a, str>,
    pub r#type: SectionType,
    pub flags: Vec<SectionFlag>,
    pub addr: u64,
    pub offset: u64,
    pub size: u64,
    pub data: Cow<'a, [u8]>,
    pub align: u64,
}

#[derive(Debug, Clone)]
pub struct ResolvedSymbol {
    pub name: String,
    pub value: u64,
    pub size: u64,
    pub info: symbol::Info,
    pub section_index: u16,
    pub object_index: usize,
    pub is_defined: bool,
}

impl ResolvedSymbol {
    pub fn is_stronger_than(&self, other: &Self) -> bool {
        // Note: this is very simplified implementation
        match (self.info.binding, other.info.binding) {
            (Binding::Local, _) => true,
            (Binding::Global, Binding::Global) => false,
            (Binding::Global, Binding::Local) => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elf::symbol::SymbolType;

    fn make_symbol(binding: Binding, is_defined: bool) -> ResolvedSymbol {
        ResolvedSymbol {
            name: "test".to_string(),
            value: 0,
            size: 0,
            info: symbol::Info {
                binding,
                r#type: SymbolType::NoType,
            },
            section_index: if is_defined { 1 } else { 0 },
            object_index: 0,
            is_defined,
        }
    }

    #[test]
    fn is_stronger_than_returns_true_when_local_vs_global() {
        let local = make_symbol(Binding::Local, true);
        let global = make_symbol(Binding::Global, true);
        assert!(local.is_stronger_than(&global));
    }

    #[test]
    fn is_stronger_than_returns_false_when_global_vs_global() {
        let global1 = make_symbol(Binding::Global, true);
        let global2 = make_symbol(Binding::Global, true);
        assert!(!global1.is_stronger_than(&global2));
    }
}

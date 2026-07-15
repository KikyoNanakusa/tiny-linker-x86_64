use std::borrow::Cow;
use std::collections::HashMap;

use crate::elf::section::{SectionFlag, SectionType};
use crate::error::Result;

use super::Linker;
use super::output::{ResolvedSymbol, Section};

pub static BASE_ADDR: u64 = 0x400000;

/// alignment should be 2^n
/// if alignment is 8, (alignment - 1) will be 00000111 and !(alignment - 1) will be 11111000
/// Take the 'AND' with !(alignment - 1) means truncating the lower k bits.
pub fn align(value: u64, alignment: u64) -> u64 {
    (value + alignment - 1) & !(alignment - 1)
}

impl Linker {
    /// merge .text and .data
    pub fn merge_section(
        &self,
        resolved_symbols: &mut HashMap<String, ResolvedSymbol>,
        base_addr: u64,
    ) -> Result<Vec<Section<'static>>> {
        let mut raw_text_section = vec![];
        let mut raw_data_section = vec![];

        let mut text_offsets: HashMap<(usize, u16), usize> = HashMap::new();
        let mut data_offsets: HashMap<(usize, u16), usize> = HashMap::new();

        let mut text_current_offset = 0;
        let mut data_current_offset = 0;

        for (obj_index, obj) in self.objects.iter().enumerate() {
            for (section_index, section) in obj.section_headers.iter().enumerate() {
                match section.name.as_str() {
                    ".text" => {
                        text_offsets.insert((obj_index, section_index as u16), text_current_offset);
                        raw_text_section.extend_from_slice(&section.data);
                        text_current_offset += section.data.len();
                    }
                    ".data" => {
                        data_offsets.insert((obj_index, section_index as u16), data_current_offset);
                        raw_data_section.extend_from_slice(&section.data);
                        data_current_offset += section.data.len();
                    }
                    _ => {}
                }
            }
        }

        let text_offset = 0x100;
        let text_addr = align(base_addr + text_offset, 4);

        let text_section = Section {
            name: Cow::Borrowed(".text"),
            r#type: SectionType::ProgBits,
            flags: vec![SectionFlag::Alloc, SectionFlag::ExecInstr],
            addr: text_addr,
            offset: text_offset,
            size: raw_text_section.len() as u64,
            data: Cow::Owned(raw_text_section),
            align: 4,
        };

        let data_offset = text_offset + text_section.size;
        let page_size = 0x1000;
        let data_page = align(text_section.addr + text_section.size + 0x10000, page_size);
        let data_base_addr = data_page + (data_offset % page_size);

        let data_section = Section {
            name: Cow::Borrowed(".data"),
            r#type: SectionType::ProgBits,
            flags: vec![SectionFlag::Alloc, SectionFlag::Write],
            addr: data_base_addr,
            offset: data_offset,
            size: raw_data_section.len() as u64,
            data: Cow::Owned(raw_data_section),
            align: 4,
        };

        for symbol in resolved_symbols.values_mut() {
            if let Some(&offset) = text_offsets.get(&(symbol.object_index, symbol.section_index)) {
                symbol.value += text_section.addr + (offset as u64);
            } else if let Some(&offset) =
                data_offsets.get(&(symbol.object_index, symbol.section_index))
            {
                symbol.value += data_section.addr + (offset as u64);
            }
        }

        let mut output_sections = vec![text_section, data_section];

        self.apply_relocations(&mut output_sections, resolved_symbols)?;

        Ok(output_sections)
    }

    fn make_symbol_section(
        &self,
        offset: u64,
        resolved_symbols: &HashMap<String, ResolvedSymbol>,
    ) -> (Section<'static>, Section<'static>) {
        use crate::elf::symbol::{Binding, SymbolType};

        let mut strtab: Vec<u8> = vec![0];
        let mut symbol_name_offsets: HashMap<String, usize> = HashMap::new();

        for name in resolved_symbols.keys() {
            if name.is_empty() {
                continue;
            }
            symbol_name_offsets.insert(name.clone(), strtab.len());
            strtab.extend_from_slice(name.as_bytes());
            strtab.push(0);
        }

        let strtab_section = Section {
            name: Cow::Borrowed(".strtab"),
            r#type: SectionType::StrTab,
            flags: vec![],
            addr: 0,
            offset,
            size: strtab.len() as u64,
            data: Cow::Owned(strtab),
            align: 1,
        };

        let mut symtab: Vec<u8> = vec![];
        // symtab starts with null symbol (24 bytes)
        symtab.extend_from_slice(&[0u8; 24]);

        // add local symbols
        for symbol in resolved_symbols.values() {
            if symbol.info.binding != Binding::Local {
                continue;
            }
            if symbol.name.is_empty() || symbol.info.r#type == SymbolType::File {
                continue;
            }
            self.write_symbol_entry(&mut symtab, symbol, &symbol_name_offsets);
        }

        for symbol in resolved_symbols.values() {
            if symbol.info.binding == Binding::Local {
                continue;
            }
            if symbol.name.is_empty() || symbol.info.r#type == SymbolType::File {
                continue;
            }
            self.write_symbol_entry(&mut symtab, symbol, &symbol_name_offsets);
        }

        let symtab_offset = align(offset + strtab_section.size, 8);
        let symtab_section = Section {
            name: Cow::Borrowed(".symtab"),
            r#type: SectionType::SymTab,
            flags: vec![],
            addr: 0,
            offset: symtab_offset,
            size: symtab.len() as u64,
            data: Cow::Owned(symtab),
            align: 8,
        };

        (symtab_section, strtab_section)
    }

    /// receive a symbol and write concret data to the symtab
    fn write_symbol_entry(
        &self,
        symtab: &mut Vec<u8>,
        symbol: &ResolvedSymbol,
        name_offsets: &HashMap<String, usize>,
    ) {
        use crate::elf::symbol::Binding;

        // st_name (4 bytes)
        let name_offset = name_offsets.get(&symbol.name).copied().unwrap_or(0) as u32;
        symtab.extend_from_slice(&name_offset.to_le_bytes());

        // st_info (1 byte)
        let binding = match symbol.info.binding {
            Binding::Local => 0,
            Binding::Global => 1,
        };
        let st_type = symbol.info.r#type as u8;
        let st_info = (binding << 4) | st_type;
        symtab.push(st_info);

        // st_other (1 byte)
        symtab.push(0);

        // st_shndx (2 byte)
        // Note: This is super simplified logic.
        let shndx = if symbol.section_index == 0 {
            0u16
        } else {
            if symbol.value >= 0x410000 {
                // .data
                2u16
            } else {
                // .text
                1u16
            }
        };
        symtab.extend_from_slice(&shndx.to_le_bytes());

        // st_value (8 bytes)
        symtab.extend_from_slice(&symbol.value.to_le_bytes());

        // st_size (8 bytes)
        symtab.extend_from_slice(&symbol.size.to_le_bytes());
    }

    pub fn layout_sections(
        &self,
        resolved_symbols: &mut HashMap<String, ResolvedSymbol>,
    ) -> Result<(Vec<Section<'static>>, HashMap<String, usize>)> {
        let output_sections = self.merge_section(resolved_symbols, BASE_ADDR)?;

        let latest_offset =
            output_sections.last().unwrap().offset + output_sections.last().unwrap().size;
        let (symtab_section, strtab_section) =
            self.make_symbol_section(latest_offset, resolved_symbols);

        let mut shstrtab: Vec<u8> = vec![0];
        let mut section_name_offsets: HashMap<String, usize> = HashMap::new();

        for section in output_sections.iter() {
            section_name_offsets.insert(section.name.to_string(), shstrtab.len());
            shstrtab.extend_from_slice(section.name.as_bytes());
            shstrtab.push(0);
        }

        for name in [".strtab", ".symtab", ".shstrtab"] {
            section_name_offsets.insert(name.to_string(), shstrtab.len());
            shstrtab.extend_from_slice(name.as_bytes());
            shstrtab.push(0);
        }

        let shstrtab_section = Section {
            name: Cow::Borrowed(".shstrtab"),
            r#type: SectionType::StrTab,
            flags: vec![],
            addr: 0,
            offset: align(symtab_section.offset + symtab_section.size, 8),
            size: shstrtab.len() as u64,
            data: Cow::Owned(shstrtab),
            align: 1,
        };

        let mut all_sections = output_sections;
        all_sections.push(strtab_section);
        all_sections.push(symtab_section);
        all_sections.push(shstrtab_section);

        Ok((all_sections, section_name_offsets))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::linker::Linker;
    use crate::parser::Elf;

    #[test]
    fn align_returns_aligned_value_when_balue_not_aligned() {
        assert_eq!(align(0, 8), 0);
        assert_eq!(align(1, 8), 8);
        assert_eq!(align(6, 8), 8);
        assert_eq!(align(8, 8), 8);
        assert_eq!(align(9, 8), 16);

        assert_eq!(align(1, 4), 4);
        assert_eq!(align(4, 4), 4);
        assert_eq!(align(5, 4), 8);
    }

    #[test]
    fn layout_sections_returns_sections_with_correct_addresses() {
        let main_o = include_bytes!("../parser/fixtures/main.o");
        let sub_o = include_bytes!("../parser/fixtures/sub.o");

        let mut linker = Linker::default();
        linker.add_object("main.o".to_string(), Elf::parse(main_o).unwrap());
        linker.add_object("sub.o".to_string(), Elf::parse(sub_o).unwrap());

        let mut resolved = linker.resolve_symbols().unwrap();
        let (sections, _) = linker.layout_sections(&mut resolved).unwrap();

        let text = sections.iter().find(|s| s.name == ".text").unwrap();
        assert_eq!(text.addr, 0x400100);

        let data = sections.iter().find(|s| s.name == ".data").unwrap();
        assert!(data.addr > text.addr + text.size);

        let start = resolved.get("_start").unwrap();
        assert_eq!(start.value, 0x400100);

        let x = resolved.get("x").unwrap();
        assert!(x.value >= data.addr);
    }
}

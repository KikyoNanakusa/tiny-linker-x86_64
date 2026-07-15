use super::{ParseResult, helper};
use crate::elf::section::{Header, SectionType};
use crate::elf::symbol::{Binding, Info, Symbol, SymbolType, Visibility};
use crate::parser::error::ParseError;
use nom::Parser as _;
use nom::combinator::map_res;
use nom::multi::count;
use nom::number::complete::{le_u8, le_u16, le_u32, le_u64};

impl TryFrom<u8> for Info {
    type Error = ParseError;
    fn try_from(value: u8) -> Result<Self, Self::Error> {
        let binding = match value >> 4 {
            0 => Binding::Local,
            1 => Binding::Global,
            _ => return Err(ParseError::InvalidSymbolBinding(value)),
        };
        let r#type = match value & 0xf {
            0 => SymbolType::NoType,
            1 => SymbolType::Object,
            2 => SymbolType::Func,
            3 => SymbolType::Section,
            4 => SymbolType::File,
            _ => return Err(ParseError::InvalidSymbolType(value)),
        };
        Ok(Info { r#type, binding })
    }
}

impl TryFrom<u8> for Visibility {
    type Error = ParseError;
    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Default),
            1 => Ok(Self::Internal),
            2 => Ok(Self::Hidden),
            3 => Ok(Self::Protected),
            _ => Err(ParseError::InvalidSymbolVisibility(value)),
        }
    }
}

pub fn parse<'a>(raw: &'a [u8], section_headers: &'a [Header]) -> ParseResult<'a, Vec<Symbol>> {
    let Some(symtab) = section_headers
        .iter()
        .find(|h| h.r#type == SectionType::SymTab)
    else {
        return Ok((&[], vec![]));
    };

    let strtab = &section_headers[symtab.link as usize];
    let strtab_data = &raw[strtab.offset as usize..(strtab.offset + strtab.size) as usize];

    let entry_count = (symtab.size / symtab.entsize) as usize;

    let (rest, symbols) = count(
        |input| {
            let (rest, name_idx) = le_u32(input)?;
            let (rest, info) = map_res(le_u8, Info::try_from).parse(rest)?;
            let (rest, other) = map_res(le_u8, Visibility::try_from).parse(rest)?;
            let (rest, shndx) = le_u16(rest)?;
            let (rest, value) = le_u64(rest)?;
            let (rest, size) = le_u64(rest)?;

            let name = helper::get_string(strtab_data, name_idx as usize);
            let symbol = Symbol {
                name,
                info,
                other,
                shndx,
                value,
                size,
            };
            Ok((rest, symbol))
        },
        entry_count,
    )
    .parse(symtab.data.as_slice())?;

    Ok((rest, symbols))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elf::symbol::{Binding, SymbolType};

    #[test]
    fn parse_symbol() {
        let raw = include_bytes!("./fixtures/sub.o");
        let (_, elf_header) = crate::parser::header::parse(raw).unwrap();
        let (_, section_headers) = crate::parser::section::parse_headers(
            raw,
            elf_header.shoff as usize,
            elf_header.shstrndx as usize,
            elf_header.shnum as usize,
        )
        .unwrap();

        let (_, symbols) = parse(raw, &section_headers).unwrap();

        let x = symbols.iter().find(|s| s.name == "x").unwrap();
        assert_eq!(x.info.binding, Binding::Global);
        assert_eq!(x.info.r#type, SymbolType::Object);
        assert_eq!(x.size, 4);
    }
}

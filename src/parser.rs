pub mod error;
pub mod header;
pub mod helper;
pub mod relocation;
pub mod section;
pub mod symbol;

use error::ParseError;

use crate::elf::header::Header;
use crate::elf::relocation::Rela;
use crate::elf::section::Header as SectionHeader;
use crate::elf::symbol::Symbol;

pub type ParseResult<'a, T> = nom::IResult<&'a [u8], T, ParseError>;

#[derive(Debug)]
pub struct Elf {
    pub header: Header,
    pub section_headers: Vec<SectionHeader>,
    pub symbols: Vec<Symbol>,
    pub relocations: Vec<Rela>,
}

impl Elf {
    pub fn parse(raw: &[u8]) -> Result<Self, ParseError> {
        let (_, header) = header::parse(raw).map_err(|e| match e {
            nom::Err::Error(e) | nom::Err::Failure(e) => e,
            _ => ParseError::InvalidHeaderSize(0),
        })?;

        let (_, section_headers) = section::parse_headers(
            raw,
            header.shoff as usize,
            header.shstrndx as usize,
            header.shnum as usize,
        )
        .map_err(|e| match e {
            nom::Err::Error(e) | nom::Err::Failure(e) => e,
            _ => ParseError::InvalidHeaderSize(0),
        })?;

        let (_, symbols) = symbol::parse(raw, &section_headers).map_err(|e| match e {
            nom::Err::Error(e) | nom::Err::Failure(e) => e,
            _ => ParseError::InvalidHeaderSize(0),
        })?;

        let (_, relocations) = relocation::parse(&section_headers).map_err(|e| match e {
            nom::Err::Error(e) | nom::Err::Failure(e) => e,
            _ => ParseError::InvalidHeaderSize(0),
        })?;

        Ok(Self {
            header,
            section_headers,
            symbols,
            relocations,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_elf() {
        let raw = include_bytes!("./parser/fixtures/main.o");
        let elf = Elf::parse(raw).unwrap();

        assert_eq!(elf.header.r#type, crate::elf::header::Type::Rel);
        assert_eq!(elf.header.machine, crate::elf::header::Machine::X86_64);

        assert!(elf.symbols.iter().any(|s| s.name == "_start"));
        assert!(elf.symbols.iter().any(|s| s.name == "x"));

        assert_eq!(elf.relocations.len(), 1);
    }
}

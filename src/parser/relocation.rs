use super::ParseResult;
use crate::elf::relocation::{Info, Rela, RelocationType};
use crate::elf::section::{Header, SectionType};
use crate::parser::error::ParseError;
use nom::Parser as _;
use nom::combinator::map_res;
use nom::multi::count;
use nom::number::complete::{le_i64, le_u64};

impl TryFrom<u32> for RelocationType {
    type Error = ParseError;
    fn try_from(value: u32) -> Result<Self, Self::Error> {
        match value {
            274 => Ok(Self::Aarch64AdrPrelLo21),
            2 => Ok(Self::X86_64Pc32),
            _ => Err(ParseError::InvalidRelocationType(value)),
        }
    }
}

impl TryFrom<u64> for Info {
    type Error = ParseError;
    fn try_from(value: u64) -> Result<Self, Self::Error> {
        // lower 32bit is relocation type.
        let r#type = RelocationType::try_from((value & 0xffffffff) as u32)?;
        // upper 32bit is symbol index.
        let symbol_index = (value >> 32) as u32;
        Ok(Info {
            r#type,
            symbol_index,
        })
    }
}

pub fn parse(section_headers: &[Header]) -> ParseResult<'_, Vec<Rela>> {
    let Some(rela_section) = section_headers
        .iter()
        .find(|h| h.r#type == SectionType::Rela)
    else {
        return Ok((&[], vec![]));
    };

    let entry_count = (rela_section.size / rela_section.entsize) as usize;

    let (rest, relocations) = count(
        |input| {
            let (rest, offset) = le_u64(input)?;
            let (rest, info) = map_res(le_u64, Info::try_from).parse(rest)?;
            let (rest, addend) = le_i64(rest)?;

            let rela = Rela {
                offset,
                info,
                addend,
            };
            Ok((rest, rela))
        },
        entry_count,
    )
    .parse(rela_section.data.as_slice())?;
    Ok((rest, relocations))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elf::relocation::RelocationType;

    #[test]
    fn parse_relocations() {
        let raw = include_bytes!("./fixtures/main.o");
        let (_, elf_header) = crate::parser::header::parse(raw).unwrap();
        let (_, section_headers) = crate::parser::section::parse_headers(
            raw,
            elf_header.shoff as usize,
            elf_header.shstrndx as usize,
            elf_header.shnum as usize,
        )
        .unwrap();

        let (_, relocations) = parse(&section_headers).unwrap();

        assert_eq!(relocations.len(), 1);
        assert_eq!(relocations[0].offset, 3);
        assert_eq!(relocations[0].info.r#type, RelocationType::X86_64Pc32,);
    }
}

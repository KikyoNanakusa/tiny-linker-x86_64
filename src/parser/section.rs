use super::{ParseResult, helper};
use crate::elf::section::{Header, SectionFlag, SectionType};
use crate::parser::error::ParseError;
use nom::Parser as _;
use nom::combinator::map_res;
use nom::multi::count;
use nom::number::complete::{le_u32, le_u64};

impl TryFrom<u32> for SectionType {
    type Error = ParseError;
    fn try_from(value: u32) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Null),
            1 => Ok(Self::ProgBits),
            2 => Ok(Self::SymTab),
            3 => Ok(Self::StrTab),
            4 => Ok(Self::Rela),
            7 => Ok(Self::Note),
            8 => Ok(Self::NoBits),
            _ => Err(ParseError::InvalidSectionType(value)),
        }
    }
}

fn parse_flags(raw: &[u8]) -> ParseResult<'_, Vec<SectionFlag>> {
    let (rest, mask) = le_u64(raw)?;
    let mut flags = vec![];
    if mask & 0x1 != 0 {
        flags.push(SectionFlag::Write);
    }
    if mask & 0x2 != 0 {
        flags.push(SectionFlag::Alloc);
    }
    if mask & 0x4 != 0 {
        flags.push(SectionFlag::ExecInstr);
    }
    Ok((rest, flags))
}

pub fn parse_headers(
    raw: &[u8],
    shoff: usize,
    shstrndx: usize,
    shnum: usize,
) -> ParseResult<'_, Vec<Header>> {
    if shnum == 0 {
        return Ok((raw, vec![]));
    }

    let (rest, mut headers) = count(
        |input| {
            let (rest, name_idx) = le_u32(input)?;
            let (rest, r#type) = map_res(le_u32, SectionType::try_from).parse(rest)?;
            let (rest, flags) = parse_flags(rest)?;
            let (rest, addr) = le_u64(rest)?;
            let (rest, offset) = le_u64(rest)?;
            let (rest, size) = le_u64(rest)?;
            let (rest, link) = le_u32(rest)?;
            let (rest, info) = le_u32(rest)?;
            let (rest, addralign) = le_u64(rest)?;
            let (rest, entsize) = le_u64(rest)?;

            let data = if size > 0 && r#type != SectionType::NoBits {
                raw[offset as usize..(offset + size) as usize].to_vec()
            } else {
                vec![]
            };

            let header = Header {
                name_idx,
                name: String::new(),
                r#type,
                flags,
                addr,
                offset,
                size,
                link,
                info,
                addralign,
                entsize,
                data,
            };
            Ok((rest, header))
        },
        shnum,
    )
    .parse(&raw[shoff..])?;

    let shstrtab = &headers[shstrndx];
    let strtab_data = &raw[shstrtab.offset as usize..(shstrtab.offset + shstrtab.size) as usize];
    for header in headers.iter_mut() {
        header.name = helper::get_string(strtab_data, header.name_idx as usize);
    }

    Ok((rest, headers))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elf::section::SectionType;

    #[test]
    fn parse_section_headers() {
        let raw = include_bytes!("./fixtures/sub.o");
        let (_, elf_header) = crate::parser::header::parse(raw).unwrap();
        let (_, headers) = parse_headers(
            raw,
            elf_header.shoff as usize,
            elf_header.shstrndx as usize,
            elf_header.shnum as usize,
        )
        .unwrap();

        assert_eq!(headers.len(), 10);

        let text = headers.iter().find(|h| h.name == ".text").unwrap();
        assert_eq!(text.r#type, SectionType::ProgBits);

        let data = headers.iter().find(|h| h.name == ".data").unwrap();
        assert_eq!(data.r#type, SectionType::ProgBits);

        let symtab = headers.iter().find(|h| h.name == ".symtab").unwrap();
        assert_eq!(symtab.r#type, SectionType::SymTab);

        let note = headers
            .iter()
            .find(|h| h.name == ".note.gnu.property")
            .unwrap();
        assert_eq!(note.r#type, SectionType::Note);
    }
}

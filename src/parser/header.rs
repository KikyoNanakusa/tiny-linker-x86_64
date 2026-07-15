use super::ParseResult;
use crate::elf::header::{Class, Data, Header, Ident, IdentVersion, Machine, OSABI, Type, Version};

use crate::parser::error::ParseError;
use nom::Parser as _;
use nom::combinator::map_res;
use nom::multi::count;
use nom::number::complete::{le_u8, le_u16, le_u32, le_u64};

const ELF_MAGIC_NUMBER: [u8; 4] = [0x7f, 0x45, 0x4c, 0x46];
const ELF_IDENT_SIZE: usize = 16;

impl TryFrom<u8> for Class {
    type Error = ParseError;
    fn try_from(b: u8) -> Result<Self, Self::Error> {
        match b {
            0 => Ok(Self::None),
            1 => Ok(Self::Bit32),
            2 => Ok(Self::Bit64),
            _ => Err(ParseError::InvalidClass(b)),
        }
    }
}

impl TryFrom<u8> for Data {
    type Error = ParseError;
    fn try_from(b: u8) -> Result<Self, Self::Error> {
        match b {
            0 => Ok(Self::None),
            1 => Ok(Self::Lsb),
            2 => Ok(Self::Msb),
            _ => Err(ParseError::InvalidData(b)),
        }
    }
}

impl TryFrom<u8> for IdentVersion {
    type Error = ParseError;
    fn try_from(b: u8) -> Result<Self, Self::Error> {
        match b {
            0 => Ok(Self::None),
            1 => Ok(Self::Current),
            _ => Err(ParseError::InvalidIdentVersion(b)),
        }
    }
}

impl TryFrom<u8> for OSABI {
    type Error = ParseError;
    fn try_from(b: u8) -> Result<Self, Self::Error> {
        match b {
            0 => Ok(Self::SystemV),
            _ => Err(ParseError::InvalidOSABI(b)),
        }
    }
}

impl TryFrom<u16> for Type {
    type Error = ParseError;
    fn try_from(b: u16) -> Result<Self, Self::Error> {
        match b {
            0 => Ok(Self::None),
            1 => Ok(Self::Rel),
            2 => Ok(Self::Exec),
            3 => Ok(Self::Dyn),
            4 => Ok(Self::Core),
            _ => Err(ParseError::InvalidType(b)),
        }
    }
}

impl TryFrom<u16> for Machine {
    type Error = ParseError;
    fn try_from(b: u16) -> Result<Self, Self::Error> {
        match b {
            0 => Ok(Self::None),
            62 => Ok(Self::X86_64),
            183 => Ok(Self::AArch64),
            243 => Ok(Self::RiscV),
            _ => Err(ParseError::InvalidMachine(b)),
        }
    }
}

impl TryFrom<u32> for Version {
    type Error = ParseError;
    fn try_from(b: u32) -> Result<Self, Self::Error> {
        match b {
            0 => Ok(Self::None),
            1 => Ok(Self::Current),
            _ => Err(ParseError::InvalidVersion(b)),
        }
    }
}

fn parse_magic_number(raw: &[u8]) -> ParseResult<'_, ()> {
    if raw.len() < 4 {
        return Err(nom::Err::Error(ParseError::InvalidHeaderSize(
            raw.len() as u8
        )));
    }
    if raw[..4] != ELF_MAGIC_NUMBER {
        let input: [u8; 4] = raw[..4].try_into().unwrap();
        return Err(nom::Err::Error(ParseError::FileTypeNotELF(input)));
    }
    Ok((&raw[4..], ()))
}

fn parse_ident(raw: &[u8]) -> ParseResult<'_, Ident> {
    let (rest, _) = parse_magic_number(raw)?;

    let (rest, class) = map_res(le_u8, Class::try_from).parse(rest)?;
    let (rest, data) = map_res(le_u8, Data::try_from).parse(rest)?;
    let (rest, version) = map_res(le_u8, IdentVersion::try_from).parse(rest)?;
    let (rest, os_abi) = map_res(le_u8, OSABI::try_from).parse(rest)?;
    let (rest, abi_version) = le_u8(rest)?;
    let (rest, _) = count(le_u8, 7).parse(rest)?;

    let ident = Ident {
        class,
        data,
        version,
        os_abi,
        abi_version,
    };
    Ok((rest, ident))
}

pub fn parse(raw: &[u8]) -> ParseResult<'_, Header> {
    if raw.len() < ELF_IDENT_SIZE {
        return Err(nom::Err::Error(ParseError::InvalidHeaderSize(
            raw.len() as u8
        )));
    }

    let (rest, ident) = parse_ident(raw)?;
    let (rest, r#type) = map_res(le_u16, Type::try_from).parse(rest)?;
    let (rest, machine) = map_res(le_u16, Machine::try_from).parse(rest)?;
    let (rest, version) = map_res(le_u32, Version::try_from).parse(rest)?;
    let (rest, entry) = le_u64(rest)?;
    let (rest, phoff) = le_u64(rest)?;
    let (rest, shoff) = le_u64(rest)?;
    let (rest, flags) = le_u32(rest)?;
    let (rest, ehsize) = le_u16(rest)?;
    let (rest, phentsize) = le_u16(rest)?;
    let (rest, phnum) = le_u16(rest)?;
    let (rest, shentsize) = le_u16(rest)?;
    let (rest, shnum) = le_u16(rest)?;
    let (rest, shstrndx) = le_u16(rest)?;

    Ok((
        rest,
        Header {
            ident,
            r#type,
            machine,
            version,
            entry,
            phoff,
            shoff,
            flags,
            ehsize,
            phentsize,
            phnum,
            shentsize,
            shnum,
            shstrndx,
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elf::header::{Class, Data, Machine, Type};

    #[test]
    fn parse_elf_header() {
        let raw = include_bytes!("./fixtures/sub.o");
        let (_, header) = parse(raw).unwrap();
        assert_eq!(header.ident.class, Class::Bit64);
        assert_eq!(header.ident.data, Data::Lsb);
        assert_eq!(header.r#type, Type::Rel);
        assert_eq!(header.machine, Machine::X86_64);
        assert_eq!(header.shnum, 10);
    }

    #[test]
    fn invalid_magic_number() {
        let input: &[u8] = &[0u8; 64];
        let err = parse(input).unwrap_err();
        assert_eq!(
            err,
            nom::Err::Error(ParseError::FileTypeNotELF([0, 0, 0, 0]))
        )
    }
}

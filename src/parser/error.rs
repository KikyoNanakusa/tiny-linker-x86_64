use thiserror::Error;

#[derive(Debug, PartialEq, Error)]
pub enum ParseError {
    #[error("File type is not ELF: {0:?}")]
    FileTypeNotELF([u8; 4]),

    #[error("Invalid header size: {0}")]
    InvalidHeaderSize(u8),

    #[error("Invalid class: {0}")]
    InvalidClass(u8),

    #[error("Invalid data encoding: {0}")]
    InvalidData(u8),

    #[error("Invalid ident version: {0}")]
    InvalidIdentVersion(u8),

    #[error("Invalid OS/ABI: {0}")]
    InvalidOSABI(u8),

    #[error("Invalid type: {0}")]
    InvalidType(u16),

    #[error("Invalid machine: {0}")]
    InvalidMachine(u16),

    #[error("Invalid version: {0}")]
    InvalidVersion(u32),

    #[error("Invalid section type: {0}")]
    InvalidSectionType(u32),

    #[error("Invalid symbol binding: {0}")]
    InvalidSymbolBinding(u8),

    #[error("Invalid symbol type: {0}")]
    InvalidSymbolType(u8),

    #[error("Invalid visibility: {0}")]
    InvalidSymbolVisibility(u8),

    #[error("Invalid relocation type: {0}")]
    InvalidRelocationType(u32),
}

impl<I> nom::error::ParseError<I> for ParseError {
    fn from_error_kind(_input: I, _kind: nom::error::ErrorKind) -> Self {
        ParseError::InvalidHeaderSize(0)
    }

    fn append(_input: I, _kind: nom::error::ErrorKind, other: Self) -> Self {
        other
    }
}

impl<I> nom::error::FromExternalError<I, ParseError> for ParseError {
    fn from_external_error(_input: I, _kind: nom::error::ErrorKind, e: ParseError) -> Self {
        e
    }
}

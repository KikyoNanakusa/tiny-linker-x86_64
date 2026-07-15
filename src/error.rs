use thiserror::Error;

#[derive(Debug, Error)]
pub enum LinkerError {
    #[error("Dupulicate symbols: {symbols:?}")]
    DuplicateSymbol { symbols: Vec<String> },

    #[error("Unresolved symbols: {symbols:?}")]
    UnresolvedSymbols { symbols: Vec<String> },

    #[error("Missing entry point: _start")]
    MissingEntryPoint,

    #[error("Parse error: {0}")]
    Parse(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Relocation error: {message}")]
    RelocationError { message: String },

    #[error("Section not found: {name}")]
    SectionNotFound { name: String },
}

pub type Result<T> = std::result::Result<T, LinkerError>;

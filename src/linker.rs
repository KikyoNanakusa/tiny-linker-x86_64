pub mod output;
pub mod relocation;
pub mod section;
pub mod symbol;
pub mod writer; 

use std::io::Cursor;

use crate::error::{LinkerError, Result};
use crate::parser::Elf;

#[derive(Debug, Default)]
pub struct Linker {
    pub objects: Vec<Elf>,
    pub object_names: Vec<String>,
}

impl Linker {
    pub fn add_object(&mut self, name: String, obj: Elf) {
        self.object_names.push(name);
        self.objects.push(obj);
    }

    pub fn link_to_file(&mut self, inputs: Vec<Vec<u8>>) -> Result<Vec<u8>> {
        for (idx, input) in inputs.iter().enumerate() {
            let obj = Elf::parse(input).map_err(|e| LinkerError::Parse(format!("{:?}", e)))?;
            self.add_object(format!("input_{}", idx), obj);
        }

        let mut resolved_symbols = self.resolve_symbols()?;

        let (output_sections, section_name_offsets) = 
            self.layout_sections(&mut resolved_symbols)?;

        let mut out = Cursor::new(Vec::new());
        self.write_executable(
            &mut out, 
            resolved_symbols,
            output_sections,
            section_name_offsets,
        )?;

        Ok(out.into_inner())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn link_to_file_returns_valid_elf() {
        let main_o = include_bytes!("parser/fixtures/main.o").to_vec();
        let sub_o = include_bytes!("parser/fixtures/sub.o").to_vec();

        let mut linker = Linker::default();
        let output = linker.link_to_file(vec![main_o, sub_o]).unwrap();

        assert_eq!(&output[0..4], &[0x7f, b'E', b'L', b'F']);
        assert_eq!(output[16], 2);
    }
}

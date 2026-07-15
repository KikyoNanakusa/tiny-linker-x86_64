use std::collections::HashMap;

use crate::elf::relocation::RelocationType;
use crate::error::{LinkerError, Result};

use super::Linker;
use super::output::{ResolvedSymbol, Section};

impl Linker {
    pub fn apply_relocations(
        &self,
        output_sections: &mut [Section<'static>],
        resolved_symbols: &HashMap<String, ResolvedSymbol>,
    ) -> Result<()> {
        let section_indices: HashMap<String, usize> = output_sections
            .iter()
            .enumerate()
            .map(|(i, sec)| (sec.name.to_string(), i))
            .collect();

        for (obj_index, obj) in self.objects.iter().enumerate() {
            for reloc in &obj.relocations {
                self.process_relocation(
                    obj_index,
                    reloc,
                    output_sections,
                    &section_indices,
                    resolved_symbols,
                )?;
            }
        }

        Ok(())
    }

    fn process_relocation(
        &self,
        obj_index: usize,
        reloc: &crate::elf::relocation::Rela,
        output_sections: &mut [Section<'static>],
        section_indices: &HashMap<String, usize>,
        resolved_symbols: &HashMap<String, ResolvedSymbol>,
    ) -> Result<()> {
        match reloc.info.r#type {
            RelocationType::X86_64Pc32 => {
                let symbol_index = reloc.info.symbol_index as usize;
                if symbol_index >= self.objects[obj_index].symbols.len() {
                    return Err(LinkerError::RelocationError {
                        message: format!("Symbol index out of range: {}", symbol_index),
                    });
                }

                let symbol_name = &self.objects[obj_index].symbols[symbol_index].name;

                let resolved_symbol = resolved_symbols.get(symbol_name).ok_or_else(|| {
                    LinkerError::RelocationError {
                        message: format!("Symbol not resolved: {}", symbol_name),
                    }
                })?;

                let text_section_index =
                    section_indices
                        .get(".text")
                        .ok_or_else(|| LinkerError::SectionNotFound {
                            name: ".text".to_string(),
                        })?;

                let target_section = &mut output_sections[*text_section_index];

                if reloc.offset as usize >= target_section.data.len() {
                    return Err(LinkerError::RelocationError {
                        message: format!("Offset out of range: {}", reloc.offset),
                    });
                }

                let pos = reloc.offset as usize;
                if pos + 4 > target_section.data.len() {
                    return Err(LinkerError::RelocationError {
                        message: format!("Offset out of range: {}", reloc.offset),
                    });
                }

                // R_X86_64_PC32: S + A - P
                let place = target_section.addr + reloc.offset;
                let value = resolved_symbol.value as i64 + reloc.addend - place as i64;

                let value = i32::try_from(value).map_err(|_| LinkerError::RelocationError {
                    message: format!("PC32 relocation out of range: {value}"),
                })?;

                let data = target_section.data.to_mut();
                data[pos..pos + 4].copy_from_slice(&value.to_le_bytes());
            }
            _ => {
                return Err(LinkerError::RelocationError {
                    message: format!("Unsupoted relocation type: {:?}", reloc.info.r#type),
                });
            }
        }
        Ok(())
    }
}

use std::collections::HashMap;
use std::io::{Seek, SeekFrom, Write};

use crate::elf::header::{self, Class, Data, Ident, IdentVersion, Machine, OSABI, Type, Version};
use crate::elf::program_header::ProgramHeader;
use crate::elf::segment::{Flag, Type as SegmentType};
use crate::elf::symbol::Binding;
use crate::error::{LinkerError, Result};

use super::output::{ResolvedSymbol, Section};
use super::Linker;
use super::section::align;

impl Linker {
    pub fn write_executable<W: Write + Seek>(
        &self, 
        writer: &mut W, 
        resolved_symbols: HashMap<String, ResolvedSymbol>, 
        section_tables: Vec<Section<'static>>, 
        section_name_offsets: HashMap<String, usize>, 
    ) -> Result<()> {
        let entry = resolved_symbols
            .get("_start")
            .ok_or(LinkerError::MissingEntryPoint)?
            .value;

        let elf_header = self.create_elf_header(entry, &section_tables);
        writer.write_all(&elf_header.to_bytes())?;

        let program_headers = self.create_program_headers(&section_tables);
        self.write_program_headers(writer, &program_headers)?;

        self.write_sections(writer, &section_tables)?;

        writer.seek(std::io::SeekFrom::Start(elf_header.shoff))?;
        self.write_section_header(writer, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0)?;

        for section in section_tables.iter() {
            let name_offset = *section_name_offsets
                .get(section.name.as_ref())
                .unwrap_or(&0);

            let mut sh_flags: u64 = 0;
            for f in &section.flags {
                sh_flags |= *f as u64;
            }

            let (sh_link, sh_info) = if section.name == ".symtab" {
                let strtab_idx = section_tables
                    .iter()
                    .position(|s| s.name == ".strtab")
                    .map(|i| i + 1)
                    .unwrap_or(0) as u32;

                let local_count = resolved_symbols
                    .values()
                    .filter(|s| s.info.binding == Binding::Local)
                    .count() as u32
                    + 1;
                (strtab_idx, local_count)
            } else {
                (0, 0)
            };

            let sh_entsize = if section.name == ".symtab" { 24 } else { 0 };

            self.write_section_header(
                writer, 
                name_offset as u32, 
                section.r#type as u32, 
                sh_flags, 
                section.addr, 
                section.offset, 
                section.size, 
                sh_link, 
                sh_info, 
                section.align, 
                sh_entsize, 
            )?;
        }
        Ok(())
    }

    fn create_elf_header(
        &self, 
        entry: u64, 
        section_tables: &[Section<'static>],
    ) -> header::Header {
        let shoff = section_tables
            .iter()
            .map(|s| s.offset + align(s.size, 8))
            .max()
            .unwrap();

        // number of sections plus null section header
        let shnum = (section_tables.len() + 1) as u16;

        let shstrndx = section_tables
            .iter()
            .position(|s| s.name == ".shstrtab")
            .map(|i| (i + 1) as u16)
            .unwrap_or(0);

        header::Header {
            ident: Ident {
                class: Class::Bit64, 
                data: Data::Lsb, 
                version: IdentVersion::Current,
                os_abi: OSABI::SystemV, 
                abi_version: 0,
            },
            r#type: Type::Exec, 
            machine: Machine::X86_64, 
            version: Version::Current, 
            entry, 
            phoff: 64, 
            shoff, 
            flags: 0, 
            ehsize: 64, 
            phentsize: 56, 
            phnum: 2, 
            shentsize: 64, 
            shnum, 
            shstrndx, 
        }
    }

    fn create_program_headers(&self, output_sections: &[Section<'static>]) -> Vec<ProgramHeader> {
        let mut program_headers = Vec::new();

        for section in output_sections.iter() {
            match section.name.as_ref() {
                ".text" => {
                    let text_ph = ProgramHeader {
                        r#type: SegmentType::Load, 
                        flags: vec![Flag::Readable, Flag::Executable], 
                        offset: section.offset, 
                        vaddr: section.addr, 
                        paddr: section.addr, 
                        filesz: section.size, 
                        memsz: section.size, 
                        align: 0x10000, 
                    };
                    program_headers.push(text_ph);
                }
                ".data" => {
                    let data_ph = ProgramHeader {
                        r#type: SegmentType::Load, 
                        flags: vec![Flag::Readable, Flag::Writable], 
                        offset: section.offset, 
                        vaddr: section.addr, 
                        paddr: section.addr, 
                        filesz: section.size, 
                        memsz: section.size, 
                        align: 0x10000,
                    };
                    program_headers.push(data_ph);
                }
                _ => {}
            }
        }
        program_headers
    }

    fn write_program_headers<W: Write>(
        &self, 
        writer: &mut W, 
        headers: &[ProgramHeader]
    ) -> Result<()> {
        for ph in headers {
            let mut flag: u32 = 0; 
            for f in &ph.flags {
                flag |= *f as u32;
            }

            let bytes = [
                (ph.r#type as u32).to_le_bytes().as_slice(), 
                flag.to_le_bytes().as_slice(), 
                ph.offset.to_le_bytes().as_slice(),
                ph.vaddr.to_le_bytes().as_slice(),
                ph.paddr.to_le_bytes().as_slice(),
                ph.filesz.to_le_bytes().as_slice(),
                ph.memsz.to_le_bytes().as_slice(),
                ph.align.to_le_bytes().as_slice(),
            ]
            .concat();

            writer.write_all(&bytes)?;
        }

        Ok(())
    }

    fn write_sections<W: Write + Seek>(
        &self, 
        writer: &mut W, 
        sections: &[Section<'static>],
    ) -> Result<()> {
        for section in sections {
            writer.seek(SeekFrom::Start(section.offset))?;
            writer.write_all(section.data.as_ref())?;
        }

        Ok(())
    }

    fn write_section_header<W: Write>(
        &self, 
        writer: &mut W, 
        name: u32, 
        sh_type: u32, 
        sh_flags: u64, 
        sh_addr: u64, 
        sh_offset: u64, 
        sh_size: u64, 
        sh_link: u32, 
        sh_info: u32, 
        sh_addralign: u64, 
        sh_entsize: u64,
    ) -> Result<()> {
        let bytes = [
            name.to_le_bytes().as_slice(),
            sh_type.to_le_bytes().as_slice(),
            sh_flags.to_le_bytes().as_slice(),
            sh_addr.to_le_bytes().as_slice(),
            sh_offset.to_le_bytes().as_slice(),
            sh_size.to_le_bytes().as_slice(),
            sh_link.to_le_bytes().as_slice(),
            sh_info.to_le_bytes().as_slice(),
            sh_addralign.to_le_bytes().as_slice(),
            sh_entsize.to_le_bytes().as_slice(),
        ]
        .concat();

        writer.write_all(&bytes)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::linker::Linker;
    use crate::parser::Elf;
    use std::io::Cursor;

    #[test]
    fn write_executable_writes_valid_elf_header() {
        let main_o = include_bytes!("../parser/fixtures/main.o");
        let sub_o = include_bytes!("../parser/fixtures/sub.o");

        let mut linker = Linker::default();
        linker.add_object("main.o".to_string(), Elf::parse(main_o).unwrap());
        linker.add_object("sub.o".to_string(), Elf::parse(sub_o).unwrap());

        let mut resolved = linker.resolve_symbols().unwrap();
        let (sections, name_offsets) = linker.layout_sections(&mut resolved).unwrap();

        let mut output = Cursor::new(Vec::new());
        linker
            .write_executable(&mut output, resolved, sections, name_offsets)
            .unwrap();

        let bytes = output.into_inner();

        assert_eq!(&bytes[0..4], &[0x7f, b'E', b'L', b'F']);

        //filetype (EXEC = 0x0002 Little Endian)
        assert_eq!(bytes[16], 2);
        assert_eq!(bytes[17], 0);
    }
}

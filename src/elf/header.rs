#[derive(Default, Debug, PartialEq, Eq, Clone, Copy)]
#[repr(u8)]
pub enum Class {
    #[default]
    None = 0,
    Bit32 = 1,
    Bit64 = 2,
}

#[derive(Default, Debug, PartialEq, Eq, Clone, Copy)]
#[repr(u8)]
pub enum Data {
    #[default]
    None = 0,
    Lsb = 1, // little endian
    Msb = 2, // big endian
}

#[derive(Default, Debug, PartialEq, Eq, Clone, Copy)]
#[repr(u8)]
pub enum IdentVersion {
    #[default]
    None = 0,
    Current = 1,
}

#[derive(Default, Debug, PartialEq, Eq, Clone, Copy)]
#[repr(u8)]
pub enum OSABI {
    #[default]
    SystemV = 0,
}

#[derive(Default, Debug, PartialEq, Eq, Clone, Copy)]
pub struct Ident {
    pub class: Class,
    pub data: Data,
    pub version: IdentVersion,
    pub os_abi: OSABI,
    pub abi_version: u8,
}

#[derive(Default, Debug, PartialEq, Eq, Clone, Copy)]
#[repr(u16)]
pub enum Type {
    #[default]
    None = 0,
    Rel = 1,
    Exec = 2,
    Dyn = 3,
    Core = 4,
}

#[derive(Default, Debug, PartialEq, Eq, Clone, Copy)]
#[repr(u16)]
pub enum Machine {
    #[default]
    None = 0,
    X86_64 = 62,
    AArch64 = 183,
    RiscV = 243,
}

#[derive(Default, Debug, PartialEq, Eq, Clone, Copy)]
#[repr(u32)]
pub enum Version {
    #[default]
    None = 0,
    Current = 1,
}

#[derive(Default, Debug, PartialEq, Eq)]
pub struct Header {
    pub ident: Ident,
    pub r#type: Type,
    pub machine: Machine,
    pub version: Version,
    pub entry: u64,
    pub phoff: u64,
    pub shoff: u64,
    pub flags: u32,
    pub ehsize: u16,
    pub phentsize: u16,
    pub phnum: u16,
    pub shentsize: u16,
    pub shnum: u16,
    pub shstrndx: u16,
}

impl Header {
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(64);

        // magic number
        bytes.extend_from_slice(&[0x7f, b'E', b'L', b'F']);
        bytes.push(self.ident.class as u8);
        bytes.push(self.ident.data as u8);
        bytes.push(self.ident.version as u8);
        bytes.push(self.ident.os_abi as u8);
        bytes.push(self.ident.abi_version);
        bytes.extend_from_slice(&[0u8; 7]); // padding

        bytes.extend_from_slice(&(self.r#type as u16).to_le_bytes());
        bytes.extend_from_slice(&(self.machine as u16).to_le_bytes());
        bytes.extend_from_slice(&(self.version as u32).to_le_bytes());
        bytes.extend_from_slice(&self.entry.to_le_bytes());
        bytes.extend_from_slice(&self.phoff.to_le_bytes());
        bytes.extend_from_slice(&self.shoff.to_le_bytes());
        bytes.extend_from_slice(&self.flags.to_le_bytes());
        bytes.extend_from_slice(&self.ehsize.to_le_bytes());
        bytes.extend_from_slice(&self.phentsize.to_le_bytes());
        bytes.extend_from_slice(&self.phnum.to_le_bytes());
        bytes.extend_from_slice(&self.shentsize.to_le_bytes());
        bytes.extend_from_slice(&self.shnum.to_le_bytes());
        bytes.extend_from_slice(&self.shstrndx.to_le_bytes());
        bytes
    }

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_to_bytes_return_64_bytes() {
        let header = Header {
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
            entry: 0x400100, 
            phoff: 64, 
            shoff: 0x100, 
            flags: 0, 
            ehsize: 64, 
            phentsize: 56, 
            phnum: 2, 
            shentsize: 64, 
            shnum: 6, 
            shstrndx: 5, 
        };

        let bytes = header.to_bytes();
        assert_eq!(bytes.len(), 64);

        assert_eq!(&bytes[0..4], &[0x7f, b'E', b'L', b'F']);
    }
}

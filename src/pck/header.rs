use std::io::{self, Read, Write};

use crate::util::read_util::{self, read_u32, read_u64, skip};

pub const MAGIC: [u8; 4] = [0x47, 0x44, 0x50, 0x43];

#[derive(Default, Debug)]
pub struct PckHeader {
    pub pack_version: u32,
    pub godot_major: u32,
    pub godot_minor: u32,
    pub godot_patch: u32,
    pub pack_flags: u32,
    pub file_base_offset: u64,
    pub file_count: u32,
    pub dir_offset: Option<u64>,
}

impl PckHeader {
    pub fn parse<R: Read>(r: &mut R) -> io::Result<Self> {
        let mut magic = [0u8; 4];
        r.read_exact(&mut magic)?;
        if magic != MAGIC {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("bad magic: {:?}", magic),
            ));
        }
        let pack_version = read_util::read_u32(r)?;
        let godot_major = read_util::read_u32(r)?;
        let godot_minor = read_util::read_u32(r)?;
        let godot_patch = read_util::read_u32(r)?;
        let file_count;
        let (pack_flags, file_base_offset, dir_offset) = if pack_version == 2 {
            let flags = read_util::read_u32(r)?;
            let offset = read_util::read_u64(r)?;
            read_util::skip(r, 64)?;
            file_count = read_u32(r)?;
            (flags, offset, None)
        } else if pack_version == 1 {
            read_util::skip(r, 64)?;
            file_count = read_u32(r)?;
            (0, 0, None)
        } else {
            // V3: file_count lives at dir_offset, not immediately after the header.
            // The caller (read.rs) must seek to dir_offset and read file_count there.
            let flags = read_util::read_u32(r)?;
            let offset = read_util::read_u64(r)?;
            let dir_offset = read_u64(r)?;
            skip(r, 36)?;
            file_count = 0; // placeholder; read.rs overwrites this after seeking
            (flags, offset, Some(dir_offset))
        };

        Ok(Self {
            pack_version,
            godot_major,
            godot_minor,
            godot_patch,
            pack_flags,
            file_base_offset,
            file_count,
            dir_offset,
        })
    }

    pub fn write<W: Write>(&self, w: &mut W) -> io::Result<()> {
        w.write_all(&MAGIC)?;
        w.write_all(&self.pack_version.to_le_bytes())?;
        w.write_all(&self.godot_major.to_le_bytes())?;
        w.write_all(&self.godot_minor.to_le_bytes())?;
        w.write_all(&self.godot_patch.to_le_bytes())?;

        match self.pack_version {
            1 => {
                // V1: no pack_flags, no file_base_offset — just 64 reserved bytes
                w.write_all(&[0u8; 64])?;
            }
            2 => {
                w.write_all(&self.pack_flags.to_le_bytes())?;
                w.write_all(&self.file_base_offset.to_le_bytes())?;
                w.write_all(&[0u8; 64])?;
            }
            _ => {
                // V3+
                w.write_all(&self.pack_flags.to_le_bytes())?;
                w.write_all(&self.file_base_offset.to_le_bytes())?;
                let dir_off = self.dir_offset.unwrap_or(76);
                w.write_all(&dir_off.to_le_bytes())?;
                w.write_all(&[0u8; 36])?;
            }
        }
        w.write_all(&self.file_count.to_le_bytes())?;
        Ok(())
    }
}

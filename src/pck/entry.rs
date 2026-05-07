use std::io::{self, Read, Write};

use crate::util::read_util::{self, read_u32, read_u64};

pub struct PckEntry {
    pub path: String,
    pub offset: u64,
    pub size: u64,
    pub md5: [u8; 16],
    pub flags: u32,
}

impl PckEntry {
    pub fn parse<R: Read>(r: &mut R, pack_version: u32) -> io::Result<Self> {
        let path = read_util::read_string(r)?;
        let offset = read_util::read_u64(r)?;
        let size = read_u64(r)?;

        let mut md5 = [0u8; 16];
        r.read_exact(&mut md5)?;

        let flags = if pack_version >= 2 { read_u32(r)? } else { 0 };
        Ok(Self {
            path,
            offset,
            size,
            md5,
            flags,
        })
    }

    pub fn write<W: Write>(&self, w: &mut W, pack_version: u32) -> io::Result<()> {
        let path_bytes = self.path.as_bytes();
        let path_len = (path_bytes.len() + 1) as u32;
        w.write_all(&path_len.to_le_bytes())?;
        w.write_all(path_bytes)?;
        w.write_all(&[0u8])?;

        w.write_all(&self.offset.to_le_bytes())?;
        w.write_all(&self.size.to_le_bytes())?;
        w.write_all(&self.md5)?;

        if pack_version >= 2 {
            w.write_all(&self.flags.to_le_bytes())?;
        }

        Ok(())
    }

    /// Byte size of this entry as written in the PCK directory.
    /// V2/V3: 4 (path_len) + path + 1 (null) + 8 (offset) + 8 (size) + 16 (md5) + 4 (flags) = path.len() + 41
    /// V1:    same minus the 4-byte flags field = path.len() + 37
    pub fn len(&self, pack_version: u32) -> u64 {
        let path_bytes = self.path.as_bytes();
        let base = path_bytes.len() as u64 + 37; // 4+path+1+8+8+16
        if pack_version >= 2 { base + 4 } else { base }
    }
}

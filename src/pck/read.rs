use std::{
    fs::{self, File},
    io::{self, BufReader, Read, Seek},
    path::{Path, PathBuf},
};

use log::error;

use crate::{
    pck::{entry::PckEntry, header::PckHeader},
    util::read_util::read_u32,
};

pub fn resolve_offset(entry_offset: u64, header: &PckHeader) -> u64 {
    const PACK_REL_FILEBASE: u32 = 0b10;
    if header.pack_flags & PACK_REL_FILEBASE != 0 {
        entry_offset + header.file_base_offset
    } else {
        entry_offset
    }
}

pub fn list_with_out_header(
    path: &Path,
    result_header: &mut PckHeader,
) -> io::Result<Vec<PckEntry>> {
    let file = File::open(path)?;
    let mut reader = BufReader::new(file);

    let mut header = PckHeader::parse(&mut reader)?;

    // V3: file_count lives at dir_offset, not immediately after the fixed header.
    if let Some(dir_off) = header.dir_offset {
        reader.seek(io::SeekFrom::Start(dir_off))?;
        header.file_count = read_u32(&mut reader)?;
    }

    if header.file_count >= 1_000_000 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("unreasonable file count: {}", header.file_count),
        ));
    }

    let mut entries = Vec::with_capacity(header.file_count as usize);
    for _ in 0..header.file_count {
        entries.push(PckEntry::parse(&mut reader, header.pack_version)?);
    }
    *result_header = header;
    Ok(entries)
}

pub fn list(path: &Path) -> io::Result<Vec<PckEntry>> {
    let mut header = PckHeader::default();
    list_with_out_header(path, &mut header)
}

pub fn sanitize_path(res_path: &str) -> Option<PathBuf> {
    let stripped = match res_path.strip_prefix("res://") {
        Some(s) => s,
        None => res_path,
    };
    let p = Path::new(stripped);
    if p.components().any(|c| c.as_os_str() == "..") {
        return None;
    }
    Some(p.to_path_buf())
}

pub fn extract(source: &Path, output_dir: &Path) -> io::Result<()> {
    let file = File::open(source)?;
    let mut reader = BufReader::new(file);

    let mut header = PckHeader::parse(&mut reader)?;

    // V3: seek to dir_offset to read file_count
    if let Some(dir_off) = header.dir_offset {
        reader.seek(io::SeekFrom::Start(dir_off))?;
        header.file_count = read_u32(&mut reader)?;
    }

    if header.file_count >= 1_000_000 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("unreasonable file count: {}", header.file_count),
        ));
    }

    let mut entries = Vec::with_capacity(header.file_count as usize);
    for _ in 0..header.file_count {
        entries.push(PckEntry::parse(&mut reader, header.pack_version)?);
    }

    for entry in entries {
        const PACK_FILE_REMOVAL: u32 = 0b001;
        if entry.flags & PACK_FILE_REMOVAL != 0 {
            continue;
        }
        let actual_offset = resolve_offset(entry.offset, &header);

        let rel_path = match sanitize_path(&entry.path) {
            Some(p) => p,
            None => {
                error!("skipping unsafe path: {}", entry.path);
                continue;
            }
        };
        reader.seek(io::SeekFrom::Start(actual_offset))?;
        let mut data = vec![0u8; entry.size as usize];
        reader.read_exact(&mut data)?;
        let dest = output_dir.join(&rel_path);
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&dest, &data)?;
    }

    Ok(())
}

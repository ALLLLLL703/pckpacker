use std::{
    fs::{self, DirEntry, OpenOptions},
    io::{self, BufWriter, Write},
    os::unix::fs::MetadataExt,
    path::Path,
};

use log::error;

use crate::{
    pck::{entry::PckEntry, header::PckHeader},
    util::{
        args_util::Opts,
        path_util::{create_parent_dir_recursively, get_path_under_dir_recursively},
    },
};

pub fn create_pck(output_path: &Path, args: &Opts) -> io::Result<()> {
    let mut header = make_header(args);
    let entries = make_entries_v2_plus(args, &mut header)?;
    let file = OpenOptions::new()
        .create(true)
        .write(true)
        .read(true)
        .open(output_path)?;
    let mut w = BufWriter::new(file);
    write_data_in_v2_plus(output_path, entries, &mut header, &mut w, args)?;
    Ok(())
}

pub fn make_header(args: &Opts) -> PckHeader {
    PckHeader {
        pack_version: args.pck_version,
        godot_major: args.godot_version.major,
        godot_minor: args.godot_version.minor,
        godot_patch: args.godot_version.patch,
        pack_flags: 0x02,
        file_base_offset: 0x00,
        file_count: 0x00,
        dir_offset: if args.godot_version.major >= 3 {
            Some(100)
        } else {
            None
        },
    }
}

pub fn make_entries_v2_plus(args: &Opts, header: &mut PckHeader) -> io::Result<Vec<PckEntry>> {
    let mut result = vec![];
    if let Some(pack_dir) = &args.pack_dir {
        let source_path = Path::new(pack_dir.as_str());
        if !source_path.exists() || source_path.is_file() {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                format!(
                    "cannot found the file or {} is a file",
                    source_path.as_os_str().to_string_lossy()
                ),
            ));
        }
        let offset_base_value = match header.pack_version {
            3 => 0,
            2 => 0,
            1 => 96,
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "invalid pck version",
                ));
            }
        };

        let mut current_offset_v2_plus: u64 = offset_base_value;
        for path in get_path_under_dir_recursively(source_path)? {
            let file_size = match fs::metadata(&path) {
                Ok(ok) => ok.size(),
                Err(_) => {
                    error!(
                        "Error on get pck entry for file {}, skip it",
                        path.to_string_lossy()
                    );
                    continue;
                }
            };

            let pck_entry = PckEntry {
                flags: 0,
                md5: [0; 16],
                size: file_size,
                path: path.to_string_lossy().to_string(),
                offset: current_offset_v2_plus,
            };
            current_offset_v2_plus += file_size;
            result.push(pck_entry);
        }
    } else {
        error!("the program should have a source dir when adding resource to pck!");
        panic!()
    }

    for entry in &result {}

    Ok(result)
}

pub fn write_data_in_v2_plus<W: Write>(
    output_path: &Path,
    mut entries: Vec<PckEntry>,
    header: &mut PckHeader,
    w: &mut W,
    args: &Opts,
) -> io::Result<()> {
    header.file_count = (entries.len()) as u32;
    let mut entries_length: u64 = header.dir_offset.unwrap_or(100);
    for entry in &entries {
        entries_length += entry.len(header.pack_version);
    }
    header.file_base_offset = entries_length + 100;

    entries.sort_by(|a, b| a.offset.cmp(&b.offset));
    let pad_length = header.file_base_offset - entries_length;
    let pad_data = vec![0u8; pad_length as usize];
    header.write(w)?;
    for entry in &entries {
        entry.write(w, header.pack_version);
    }
    w.write_all(&pad_data)?;

    for entry in &entries {
        let file_path = Path::new(entry.path.as_str());
        let data = fs::read(file_path)?;
        w.write_all(&data)?;
    }

    Ok(())
}

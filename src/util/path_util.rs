use std::{
    fs, io,
    path::{Path, PathBuf},
};

/// require truely purely absolute path
pub fn create_parent_dir_recursively(path: &Path) -> io::Result<()> {
    let mut cur_path = path;
    let mut not_exists_paths = vec![];
    while let Some(parent) = cur_path.parent() {
        if !parent.exists() {
            not_exists_paths.push(parent);
        } else {
            break;
        }
        cur_path = parent;
    }
    for not_exist_yet in not_exists_paths.iter().rev() {
        fs::create_dir(not_exist_yet)?;
    }

    Ok(())
}

pub fn get_path_under_dir_recursively(path: &Path) -> io::Result<Vec<PathBuf>> {
    if !path.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("{} is not a dir!", path.to_string_lossy()),
        ));
    }
    let mut result = vec![];
    get_file_recursively(path.to_path_buf(), &mut result);
    Ok(result)
}
fn get_file_recursively(path: PathBuf, result: &mut Vec<PathBuf>) {
    if path.is_dir() && !path.is_symlink() {
        if let Ok(readdir) = fs::read_dir(path) {
            for newpath in readdir {
                if let Ok(entry) = newpath {
                    get_file_recursively(entry.path(), result);
                }
            }
        }
    } else if path.is_file() {
        result.push(path);
    }
}

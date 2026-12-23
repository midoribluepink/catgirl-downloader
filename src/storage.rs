use crate::error::AppError;
use std::path::{Path, PathBuf};
use std::{fs, io};

fn save_file(path: &Path, data: &[u8]) -> Result<(), io::Error> {
    fs::write(path, data)
}

pub(crate) fn read_file(path: &Path) -> Result<Vec<u8>, io::Error> {
    fs::read(path)
}

pub(crate) fn save_image(
    directory: &Path,
    filename: &str,
    data: &[u8],
) -> Result<PathBuf, AppError> {
    fs::create_dir_all(directory)?;

    let route = directory.join(filename);

    save_file(&route, data)?;

    Ok(route)
}

pub(crate) fn is_valid_filename(id: &str, extension: &str) -> bool {
    let id_is_valid = !id.is_empty()
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');

    let extension_is_valid = matches!(extension, "jpg" | "jpeg" | "png" | "webp" | "gif");

    id_is_valid && extension_is_valid
}

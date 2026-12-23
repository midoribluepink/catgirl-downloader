use crate::api::download_image;
use crate::error::AppError;
use std::path::{Path, PathBuf};
use std::{fs, io};

fn save_file(path: &Path, data: &[u8]) -> Result<(), io::Error> {
    fs::write(path, data)
}

pub(crate) fn read_file(path: &Path) -> Result<Vec<u8>, io::Error> {
    fs::read(path)
}

pub(crate) fn download_and_save(
    url: &str,
    directory: &Path,
    filename: &str,
) -> Result<PathBuf, AppError> {
    fs::create_dir_all(directory)?;

    let image = download_image(url)?;

    let route = directory.join(filename);

    save_file(&route, &image)?;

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

//! Local file storage and validation of API-derived filenames.
//!
//! File operations are independent of HTTP requests and image decoding.

use crate::error::AppError;
use std::path::{Path, PathBuf};
use std::{fs, io};

fn save_file(path: &Path, data: &[u8]) -> Result<(), io::Error> {
    fs::write(path, data)
}

/// Reads a file into an owned byte buffer.
///
/// # Errors
///
/// Returns an I/O error if the file cannot be opened or read.
pub(crate) fn read_file(path: &Path) -> Result<Vec<u8>, io::Error> {
    fs::read(path)
}

/// Writes image bytes to a file in the given directory and returns its path.
///
/// Creates missing directories and overwrites an existing destination file.
/// The caller is responsible for validating the filename before calling this function.
/// The supplied bytes are written without decoding or re-encoding the image.
///
/// # Errors
///
/// Returns [`AppError::File`] if creating directories or writing the file fails.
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

/// Checks whether an API-provided ID and extension satisfy the filename policy.
///
/// The ID must be nonempty and contain only ASCII alphanumeric characters,
/// hyphens, or underscores, excluding path separators and dots. The extension
/// must be one of `jpg`, `jpeg`, `png`, `webp`, or `gif` in lowercase, without
/// a leading dot.
///
/// This validates the filename components only; it does not inspect image data
/// or verify filesystem-specific restrictions.
pub(crate) fn is_valid_filename(id: &str, extension: &str) -> bool {
    let id_is_valid = !id.is_empty()
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');

    let extension_is_valid = matches!(extension, "jpg" | "jpeg" | "png" | "webp" | "gif");

    id_is_valid && extension_is_valid
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_filenames() {
        assert!(is_valid_filename("abc123", "jpg"));
        assert!(is_valid_filename("cat-girl_01", "png"));
        assert!(is_valid_filename("abc123", "webp"));
    }

    #[test]
    fn rejects_invalid_filenames() {
        assert!(!is_valid_filename("", "jpg"));
        assert!(!is_valid_filename("../catgirl", "jpg"));
        assert!(!is_valid_filename("cat girl", "png"));
        assert!(!is_valid_filename("abc123", "exe"));
        assert!(!is_valid_filename("abc123", "JPEG"));
        assert!(!is_valid_filename("猫", "jpg"));
        assert!(!is_valid_filename("abc123", ".png"));
    }
}

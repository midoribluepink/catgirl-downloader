//! Decoding of downloaded image data into an in-memory representation.
//!
//! The decoded image can be rendered by the caller without coupling the library
//! to a specific display mechanism.

use crate::AppError;

/// Decodes a borrowed byte slice into an owned dynamic image.
///
/// The image format is inferred from the contents of the byte slice.
///
/// # Errors
///
/// Returns [`AppError::Image`] if the format is unsupported or the image data
/// cannot be decoded.
pub(crate) fn decode_image(data: &[u8]) -> Result<image::DynamicImage, AppError> {
    let image = image::load_from_memory(data)?;
    Ok(image)
}

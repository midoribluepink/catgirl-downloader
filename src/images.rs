use crate::AppError;

pub(crate) fn decode_image(data: &[u8]) -> Result<image::DynamicImage, AppError> {
    let image = image::load_from_memory(data)?;
    Ok(image)
}

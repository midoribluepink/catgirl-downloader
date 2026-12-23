use std::io;

// Define error for the app

#[derive(Debug)]
pub enum AppError {
    Http(reqwest::Error),
    Json(serde_json::Error),
    File(io::Error),
    Image(image::ImageError),
    Terminal(viuer::ViuError),
    InvalidFilename,
}

impl From<reqwest::Error> for AppError {
    fn from(error: reqwest::Error) -> Self {
        AppError::Http(error)
    }
}

impl From<serde_json::Error> for AppError {
    fn from(error: serde_json::Error) -> Self {
        AppError::Json(error)
    }
}

impl From<io::Error> for AppError {
    fn from(error: io::Error) -> Self {
        AppError::File(error)
    }
}

impl From<image::ImageError> for AppError {
    fn from(error: image::ImageError) -> Self {
        AppError::Image(error)
    }
}

impl From<viuer::ViuError> for AppError {
    fn from(error: viuer::ViuError) -> Self {
        AppError::Terminal(error)
    }
}

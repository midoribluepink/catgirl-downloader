//! Shared error type for operations coordinated by the application layer.
//!
//! The `From` implementations allow underlying errors to propagate through `?`
//! while retaining their original error values.

use std::io;

/// Errors encountered while fetching, parsing, decoding, or saving images.
#[derive(Debug)]
pub enum AppError {
    /// An HTTP request, status, or response-body error.
    Http(reqwest::Error),
    /// A failure to deserialize the API response.
    Json(serde_json::Error),
    /// An I/O error from a file, directory, or other input/output operation.
    File(io::Error),
    /// A failure to decode image data.
    Image(image::ImageError),
    /// The response ID or extension failed the filename validation rules.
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

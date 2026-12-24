//! Reusable library for fetching, previewing, and saving catgirl images.
//!
//! [`App`] coordinates the current image and its lifecycle. The library handles
//! HTTP requests, response deserialization, image decoding, and file storage,
//! while callers provide their own user interface.

mod api;
mod app;
mod error;
mod images;
mod models;
mod storage;

pub use app::App;
pub use error::AppError;
pub use models::{Anime, ApiResponse, Artist, Attribution, Image, ImageFile, Source};

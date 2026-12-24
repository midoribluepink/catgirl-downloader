//! Application state and orchestration of image-related operations.
//!
//! [`App`] coordinates the API, image decoding, and storage modules, allowing
//! different user interfaces to reuse the same application logic.

use std::path::PathBuf;

use crate::api::{download_image, fetch_catgirl};
use crate::images::decode_image;
use crate::storage::{is_valid_filename, save_image};
use crate::{error::AppError, models::ApiResponse};

/// Manages the current API response, download configuration, and session state.
///
/// Each successful search replaces the current response. Image bytes are
/// downloaded on demand when the caller requests a preview or saves an image.
/// Network operations block the calling thread.
pub struct App {
    current_catgirl: Option<ApiResponse>,
    directory: PathBuf,
    api_url: String,
    running: bool,
}

impl App {
    /// Creates a running application with no current image.
    ///
    /// Takes ownership of the API endpoint and download directory for reuse
    /// throughout the session. Construction performs no I/O.
    ///
    /// # Examples
    ///
    /// ```
    /// use catgirl_downloader::App;
    /// use std::path::PathBuf;
    ///
    /// let mut app = App::new(
    ///     String::from("https://api.nekosia.cat/api/v1/images/catgirl?rating=safe"),
    ///     PathBuf::from("downloads"),
    /// );
    ///
    /// assert!(app.is_running());
    /// assert!(app.current_catgirl().is_none());
    /// app.quit();
    /// assert!(!app.is_running());
    /// ```
    pub fn new(api_url: String, directory: PathBuf) -> Self {
        Self {
            current_catgirl: None,
            directory,
            api_url,
            running: true,
        }
    }

    /// Reports whether the caller should continue the interactive session.
    pub fn is_running(&self) -> bool {
        self.running
    }

    /// Marks the session as stopped so the caller can exit its event loop.
    pub fn quit(&mut self) {
        self.running = false;
    }

    /// Borrows the current API response without cloning its metadata.
    ///
    /// Returns `None` until a search has successfully fetched and deserialized a response.
    pub fn current_catgirl(&self) -> Option<&ApiResponse> {
        self.current_catgirl.as_ref()
    }

    /// Fetches a response from the configured endpoint and makes it current.
    ///
    /// If fetching or deserializing fails, the previous response is retained.
    ///
    /// # Errors
    ///
    /// Returns [`AppError::Http`] for HTTP failures or [`AppError::Json`] if the
    /// response cannot be deserialized.
    ///
    /// # Panics
    ///
    /// Panics when called within an async runtime because the HTTP client is blocking.
    pub fn search_next(&mut self) -> Result<(), AppError> {
        let catgirl = fetch_catgirl(&self.api_url)?;
        self.current_catgirl = Some(catgirl);
        Ok(())
    }

    /// Downloads the original image and saves it in the configured directory.
    ///
    /// The filename is derived from the response ID and original file extension.
    /// Missing directories are created as needed, and an existing file at the
    /// destination is overwritten. The downloaded bytes are written as received.
    ///
    /// Returns `Ok(Some(path))` with the path of the saved file, or `Ok(None)`
    /// when no current response is available.
    ///
    /// # Errors
    ///
    /// Returns [`AppError::InvalidFilename`] if the ID or extension violates the
    /// filename rules, [`AppError::Http`] if downloading fails, or
    /// [`AppError::File`] if creating the directory or writing the file fails.
    ///
    /// # Panics
    ///
    /// Panics if the blocking HTTP download is attempted within an async runtime.
    pub fn save_current(&self) -> Result<Option<PathBuf>, AppError> {
        let Some(catgirl) = &self.current_catgirl else {
            return Ok(None);
        };

        if !is_valid_filename(&catgirl.id, &catgirl.image.original.extension) {
            return Err(AppError::InvalidFilename);
        }

        let filename = format!("{}.{}", catgirl.id, catgirl.image.original.extension);

        let image_data = download_image(&catgirl.image.original.url)?;

        let route = save_image(&self.directory, &filename, &image_data)?;

        Ok(Some(route))
    }

    /// Downloads and decodes the compressed image for display by the caller.
    ///
    /// Returns `Ok(Some(image))` with an owned decoded image ready for rendering,
    /// or `Ok(None)` when no current response is available. Each call downloads
    /// the compressed image anew.
    ///
    /// # Errors
    ///
    /// Returns [`AppError::Http`] if downloading fails or [`AppError::Image`] if
    /// the downloaded bytes cannot be decoded.
    ///
    /// # Panics
    ///
    /// Panics if the blocking HTTP download is attempted within an async runtime.
    pub fn current_preview(&self) -> Result<Option<image::DynamicImage>, AppError> {
        let Some(catgirl) = &self.current_catgirl else {
            return Ok(None);
        };

        let image_data = download_image(&catgirl.image.compressed.url)?;

        let image = decode_image(&image_data)?;

        Ok(Some(image))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_app() -> App {
        App::new(
            String::from("https://example.invalid"),
            PathBuf::from("test-downloads"),
        )
    }

    #[test]
    fn application_lifecycle() {
        let mut app = create_test_app();

        assert!(app.is_running());

        app.quit();

        assert!(!app.is_running());
    }

    #[test]
    fn handles_missing_selection() {
        let app = create_test_app();

        assert!(app.current_catgirl().is_none());

        assert!(matches!(app.save_current(), Ok(None)));
        assert!(matches!(app.current_preview(), Ok(None)));
    }
}

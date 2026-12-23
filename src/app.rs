use std::path::PathBuf;

use crate::api::{download_image, fetch_catgirl};
use crate::images::decode_image;
use crate::storage::{is_valid_filename, save_image};
use crate::{error::AppError, models::ApiResponse};

pub struct App {
    current_catgirl: Option<ApiResponse>,
    directory: PathBuf,
    api_url: String,
    running: bool,
}

impl App {
    pub fn new(api_url: String, directory: PathBuf) -> Self {
        Self {
            current_catgirl: None,
            directory,
            api_url,
            running: true,
        }
    }

    pub fn is_running(&self) -> bool {
        self.running
    }

    pub fn quit(&mut self) {
        self.running = false;
    }

    pub fn current_catgirl(&self) -> Option<&ApiResponse> {
        self.current_catgirl.as_ref()
    }

    pub fn search_next(&mut self) -> Result<(), AppError> {
        let catgirl = fetch_catgirl(&self.api_url)?;
        self.current_catgirl = Some(catgirl);
        Ok(())
    }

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

    pub fn current_preview(&self) -> Result<Option<image::DynamicImage>, AppError> {
        let Some(catgirl) = &self.current_catgirl else {
            return Ok(None);
        };

        let image_data = download_image(&catgirl.image.compressed.url)?;

        let image = decode_image(&image_data)?;

        Ok(Some(image))
    }
}

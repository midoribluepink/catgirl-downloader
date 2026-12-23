use std::path::PathBuf;

use crate::api::fetch_catgirl;
use crate::storage::{download_and_save, is_valid_filename};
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

        let route = download_and_save(&catgirl.image.original.url, &self.directory, &filename)?;

        Ok(Some(route))
    }
}

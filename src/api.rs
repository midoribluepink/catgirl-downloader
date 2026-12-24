//! Blocking HTTP requests and deserialization of API responses.
//!
//! The application layer uses this module to retrieve metadata and image bytes
//! independently of terminal rendering and file storage. Requests use Reqwest's
//! blocking client, which panics when invoked within an async runtime.

use crate::error::AppError;
use crate::models::ApiResponse;

/// Retrieves the response body as text so JSON deserialization can be handled separately.
///
/// # Errors
///
/// Returns an HTTP error if the request fails, the response has a client or
/// server error status, or the body cannot be read.
fn search_catgirl(url: &str) -> Result<String, reqwest::Error> {
    let response = reqwest::blocking::get(url)?.error_for_status()?;

    let body = response.text()?;

    Ok(body)
}

fn parse_response(json: &str) -> Result<ApiResponse, serde_json::Error> {
    serde_json::from_str(json)
}

/// Fetches and deserializes metadata from the configured API endpoint.
///
/// The response's `success` field is preserved as data without further validation.
///
/// # Errors
///
/// Returns [`AppError::Http`] for request or response-reading failures and
/// [`AppError::Json`] if the body cannot be deserialized as [`ApiResponse`].
pub(crate) fn fetch_catgirl(url: &str) -> Result<ApiResponse, AppError> {
    let response = search_catgirl(url)?;

    let catgirl = parse_response(&response)?;

    Ok(catgirl)
}

/// Downloads the entire response body as an owned byte buffer.
///
/// Image decoding and format validation are left to the caller when needed.
///
/// # Errors
///
/// Returns [`AppError::Http`] if the request fails, the response has a client
/// or server error status, or the body cannot be read.
pub(crate) fn download_image(url: &str) -> Result<Vec<u8>, AppError> {
    let response = reqwest::blocking::get(url)?.error_for_status()?;

    let image = response.bytes()?.to_vec();

    Ok(image)
}

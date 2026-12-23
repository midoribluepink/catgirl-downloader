use crate::error::AppError;
use crate::models::ApiResponse;

// This function searchs for a catgirl
fn search_catgirl(url: &str) -> Result<String, reqwest::Error> {
    let response = reqwest::blocking::get(url)?.error_for_status()?;

    let body = response.text()?;

    Ok(body)
}

fn parse_response(json: &str) -> Result<ApiResponse, serde_json::Error> {
    serde_json::from_str(json)
}

pub(crate) fn fetch_catgirl(url: &str) -> Result<ApiResponse, AppError> {
    let response = search_catgirl(url)?;

    let catgirl = parse_response(&response)?;

    Ok(catgirl)
}

pub(crate) fn download_image(url: &str) -> Result<Vec<u8>, reqwest::Error> {
    let response = reqwest::blocking::get(url)?.error_for_status()?;

    let image = response.bytes()?.to_vec();

    Ok(image)
}

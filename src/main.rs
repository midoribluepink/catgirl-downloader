use serde::Deserialize;
use std::path::{Path, PathBuf};
use std::{fs, io};

// Structures

#[derive(Debug, Deserialize)]
struct ImageFile {
    url: String,
    extension: String,
}

#[derive(Debug, Deserialize)]
struct Artist {
    username: Option<String>,
    profile: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Image {
    original: ImageFile,
    compressed: ImageFile,
}

#[derive(Debug, Deserialize)]
struct Anime {
    title: Option<String>,
    character: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Source {
    url: String,
}

#[derive(Debug, Deserialize)]
struct Attribution {
    artist: Artist,
    copyright: String,
}

#[derive(Debug, Deserialize)]
struct ApiResponse {
    success: bool,
    id: String,
    image: Image,
    category: String,
    tags: Vec<String>,
    rating: String,
    anime: Anime,
    attribution: Attribution,
    source: Source,
}

// Define error for the app

#[derive(Debug)]
enum AppError {
    Http(reqwest::Error),
    Json(serde_json::Error),
    File(std::io::Error),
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

// This function searchs for a catgirl
fn search_catgirl(url: &str) -> Result<String, reqwest::Error> {
    let response = reqwest::blocking::get(url)?.error_for_status()?;

    let body = response.text()?;

    Ok(body)
}

fn download_image(url: &str) -> Result<Vec<u8>, reqwest::Error> {
    let response = reqwest::blocking::get(url)?.error_for_status()?;

    let image = response.bytes()?.to_vec();

    Ok(image)
}

fn parse_response(json: &str) -> Result<ApiResponse, serde_json::Error> {
    serde_json::from_str(json)
}

fn fetch_catgirl(url: &str) -> Result<ApiResponse, AppError> {
    let response = search_catgirl(url)?;

    let catgirl = parse_response(&response)?;

    Ok(catgirl)
}

fn save_file(path: &Path, data: &[u8]) -> Result<(), io::Error> {
    fs::write(path, data)
}

fn read_file(path: &Path) -> Result<Vec<u8>, io::Error> {
    fs::read(path)
}

fn download_and_save(url: &str, directory: &Path, filename: &str) -> Result<PathBuf, AppError> {
    fs::create_dir_all(directory)?;

    let image = download_image(url)?;

    let route = directory.join(filename);

    save_file(&route, &image)?;

    Ok(route)
}

fn main() {
    let directory = Path::new("blocked.txt");

    let url = "https://api.nekosia.cat/api/v1/images/catgirl?rating=safe";

    let test_url =
        "https://raw.githubusercontent.com/python-pillow/Pillow/main/Tests/images/hopper.png";

    match download_and_save(test_url, directory, "prueba.png") {
        Ok(route) => {
            println!("Image saved successfully in: {}", route.display());
        }
        Err(error) => {
            eprintln!("Error: {:#?}", error);
        }
    }

    println!("========================");
    println!("Cat Girl Downloader - v0.1.0");
    println!("========================");

    println!("Searching for cat girls...");

    match fetch_catgirl(url) {
        Ok(catgirl) => {
            println!("Catgirl found!");
            println!("Success: {}", catgirl.success);
            println!("ID: {}", catgirl.id);
            println!("Category: {}", catgirl.category);
            println!("Rating: {}", catgirl.rating);

            match &catgirl.attribution.artist.username {
                Some(name) => {
                    println!("Artist: {}", name);
                }
                None => {
                    println!("Artist: Unknown");
                }
            }

            match &catgirl.anime.title {
                Some(title) => {
                    println!("Anime: {}", title);
                }
                None => {
                    println!("Anime: Unknown");
                }
            }

            match &catgirl.anime.character {
                Some(character) => {
                    println!("Character: {}", character);
                }
                None => {
                    println!("Character: Unknown");
                }
            }
            println!("Original image:");
            println!("{}", catgirl.image.original.url);

            println!("Compressed image:");
            println!("{}", catgirl.image.compressed.url);

            for tag in &catgirl.tags {
                println!("{}", tag);
            }
        }
        Err(AppError::Json(error)) => {
            eprintln!("JSON error: {error}");
        }
        Err(AppError::Http(error)) => {
            eprintln!("HTTP error: {error}");
        }
        Err(AppError::File(error)) => {
            eprintln!("FILE error: {error}");
        }
    }
}

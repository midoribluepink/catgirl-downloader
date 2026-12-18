use serde::Deserialize;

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

// This function searchs for a catgirl
fn search_catgirl(url: &str) -> Result<String, reqwest::Error> {
    let response = reqwest::blocking::get(url)?.error_for_status()?;

    let body = response.text()?;

    Ok(body)
}

fn parse_response(json: &str) -> Result<ApiResponse, serde_json::Error> {
    serde_json::from_str(json)
}

fn fetch_catgirl(url: &str) -> Result<ApiResponse, AppError> {
    let response = search_catgirl(url)?;

    let catgirl = parse_response(&response)?;

    Ok(catgirl)
}

fn main() {
    let url = "https://api.nekosia.cat/api/v1/images/catgirl?rating=safe";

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
    }
}

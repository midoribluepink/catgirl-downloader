use serde::Deserialize;
use std::io::Write;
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
    Image(image::ImageError),
    Terminal(viuer::ViuError),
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

fn show_catgirl_info(catgirl: &ApiResponse) {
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

fn show_welcome() {
    println!("========================");
    println!("Cat Girl Downloader - v0.1.0");
    println!("========================");
}

fn show_menu() {
    println!("[1] Search another catgirl");
    println!("[2] Show current information");
    println!("[3] Save current image");
    println!("[4] Display current image");
    println!("[0] Exit");
}

fn read_input() -> Result<Option<String>, io::Error> {
    let mut input = String::new();

    print!("Select an option: ");
    io::stdout().flush()?;

    let bytes_read = io::stdin().read_line(&mut input)?;

    if bytes_read == 0 {
        return Ok(None);
    }

    Ok(Some(input.trim().to_string()))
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

fn display_image(url: &str) -> Result<(), AppError> {
    let bytes = download_image(url)?;

    let image = image::load_from_memory(&bytes)?;

    let config = viuer::Config {
        absolute_offset: false,
        x: 0,
        y: 0,
        width: Some(40),
        height: Some(20),
        restore_cursor: false,
        ..Default::default()
    };

    viuer::print(&image, &config)?;

    Ok(())
}

fn clear_screen() -> Result<(), io::Error> {
    print!("\x1B[2J\x1B[H");
    io::stdout().flush()
}

fn is_valid_filename(id: &str, extension: &str) -> bool {
    let id_is_valid = !id.is_empty()
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');

    let extension_is_valid = matches!(extension, "jpg" | "jpeg" | "png" | "webp" | "gif");

    id_is_valid && extension_is_valid
}

fn run_app() -> Result<(), AppError> {
    let mut current_catgirl: Option<ApiResponse> = None;
    let directory = Path::new("downloads");

    let url = "https://api.nekosia.cat/api/v1/images/catgirl?rating=safe";

    clear_screen()?;

    show_welcome();

    loop {
        show_menu();

        let input = match read_input()? {
            Some(input) => input,
            None => break Ok(()),
        };

        clear_screen()?;

        match input.as_str() {
            "1" => {
                clear_screen()?;

                println!("Searching for catgirls...");

                match fetch_catgirl(url) {
                    Ok(catgirl) => {
                        clear_screen()?;

                        println!("Catgirl found");

                        if let Err(error) = display_image(&catgirl.image.compressed.url) {
                            eprintln!("Display error: {error:?}");
                        }

                        current_catgirl = Some(catgirl);
                    }
                    Err(error) => {
                        eprintln!("Search failed: {error:?}");
                    }
                }
            }
            "2" => match &current_catgirl {
                Some(catgirl) => {
                    show_catgirl_info(catgirl);
                }
                None => {
                    eprintln!("No catgirl available.");
                }
            },
            "3" => match &current_catgirl {
                Some(catgirl) => {
                    if is_valid_filename(&catgirl.id, &catgirl.image.original.extension) {
                        let filename =
                            format!("{}.{}", catgirl.id, catgirl.image.original.extension);

                        match download_and_save(&catgirl.image.original.url, directory, &filename) {
                            Ok(path) => {
                                println!("Catgirl successfully saved in {}", path.display());
                            }
                            Err(error) => {
                                eprintln!("Save error: {error:?}");
                            }
                        }
                    } else {
                        eprintln!("This catgirl does not have a valid filename!");
                    }
                }
                None => {
                    println!("No catgirl available.");
                }
            },
            "4" => match &current_catgirl {
                Some(catgirl) => match display_image(&catgirl.image.compressed.url) {
                    Ok(()) => (),
                    Err(error) => {
                        eprintln!("Display image error: {error:?}");
                    }
                },
                None => {
                    println!("No catgirl available.");
                }
            },
            "0" => break Ok(()),
            _ => println!("Invalid option"),
        }
    }
}

fn main() {
    match run_app() {
        Ok(()) => println!("Goodbye!"),
        Err(error) => eprintln!("Application error: {error:?}"),
    }
}

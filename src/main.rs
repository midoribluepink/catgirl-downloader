use std::io;
use std::io::Write;
use std::path::Path;

mod api;
mod error;
mod models;
mod storage;

use crate::api::download_image;
use crate::api::fetch_catgirl;
use crate::error::AppError;
use crate::models::ApiResponse;
use crate::storage::download_and_save;
use crate::storage::is_valid_filename;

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

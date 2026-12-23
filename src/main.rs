use std::io::{self, Write};
use std::path::PathBuf;

use catgirl_downloader::{ApiResponse, App, AppError, download_image};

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
    let mut app = App::new(
        String::from("https://api.nekosia.cat/api/v1/images/catgirl?rating=safe"),
        PathBuf::from("downloads"),
    );

    clear_screen()?;

    show_welcome();

    while app.is_running() {
        show_menu();

        let input = match read_input()? {
            Some(input) => input,
            None => return Ok(()),
        };

        clear_screen()?;

        match input.as_str() {
            "1" => {
                println!("Searching for catgirls...");

                match app.search_next() {
                    Ok(()) => {
                        clear_screen()?;
                        println!("Catgirl found!");

                        if let Some(catgirl) = app.current_catgirl()
                            && let Err(error) = display_image(&catgirl.image.compressed.url)
                        {
                            eprintln!("Failed to display image: {error:?}");
                        }
                    }
                    Err(error) => {
                        eprintln!("Search failed: {error:?}");
                    }
                }
            }
            "2" => match app.current_catgirl() {
                Some(catgirl) => {
                    show_catgirl_info(catgirl);
                }
                None => {
                    eprintln!("No catgirl available");
                }
            },
            "3" => match app.save_current() {
                Ok(Some(path)) => {
                    println!("Successfully saved image in: {}", path.display());
                }
                Ok(None) => {
                    eprintln!("No catgirl available.");
                }
                Err(error) => {
                    eprintln!("Save error: {error:?}");
                }
            },
            "4" => match app.current_catgirl() {
                Some(catgirl) => match display_image(&catgirl.image.compressed.url) {
                    Ok(()) => (),
                    Err(error) => {
                        eprintln!("Display error: {error:?}");
                    }
                },
                None => {
                    eprintln!("No catgirl available.")
                }
            },
            "0" => {
                app.quit();
            }
            _ => {
                println!("Invalid option");
            }
        }
    }

    Ok(())
}

fn main() {
    match run_app() {
        Ok(()) => println!("Goodbye!"),
        Err(error) => eprintln!("Application error: {error:?}"),
    }
}

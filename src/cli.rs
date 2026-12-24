//! Terminal user interface for the downloader.
//!
//! This module handles prompts, menu input, metadata presentation, image
//! rendering, and user-facing errors. It delegates image operations to [`App`].

use std::io::{self, Write};
use std::path::PathBuf;

use catgirl_downloader::{ApiResponse, App, AppError};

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

/// Reads one trimmed line from standard input after displaying the prompt.
///
/// Returns `Ok(None)` at end-of-file and `Ok(Some(input))` for a line, even if
/// trimming leaves it empty.
///
/// # Errors
///
/// Returns an I/O error if flushing the prompt or reading input fails.
///
/// # Panics
///
/// Panics if printing the prompt to standard output fails.
fn read_input() -> Result<Option<String>, io::Error> {
    let mut input = String::new();

    print!("Select an option: ");
    // Flush the prompt before blocking on input because it has no trailing newline.
    io::stdout().flush()?;

    let bytes_read = io::stdin().read_line(&mut input)?;

    if bytes_read == 0 {
        return Ok(None);
    }

    Ok(Some(input.trim().to_string()))
}

/// Renders a borrowed decoded image using the terminal renderer.
///
/// Relative positioning places the preview at the current cursor location.
///
/// # Errors
///
/// Returns a rendering error reported by `viuer`.
fn display_image(image: &image::DynamicImage) -> Result<(), viuer::ViuError> {
    let config = viuer::Config {
        absolute_offset: false,
        x: 0,
        y: 0,
        width: Some(40),
        height: Some(20),
        restore_cursor: false,
        ..Default::default()
    };

    viuer::print(image, &config)?;

    Ok(())
}

/// Clears the terminal and moves the cursor home using ANSI escape sequences.
///
/// This assumes the terminal interprets ANSI control sequences.
///
/// # Errors
///
/// Returns an I/O error if flushing standard output fails.
///
/// # Panics
///
/// Panics if printing the escape sequences to standard output fails.
fn clear_screen() -> Result<(), io::Error> {
    print!("\x1B[2J\x1B[H");
    io::stdout().flush()
}

/// Requests a preview and reports unavailable images or rendering failures
/// locally so the interactive session can continue.
fn show_current_preview(app: &App) {
    match app.current_preview() {
        Ok(Some(image)) => {
            if let Err(error) = display_image(&image) {
                eprintln!("Display error: {error:?}");
            }
        }
        Ok(None) => {
            eprintln!("No catgirl available");
        }
        Err(error) => {
            eprintln!("Image error: {error:?}");
        }
    }
}

/// Runs the interactive menu until the user quits or standard input reaches EOF.
///
/// Uses the safe-rated API endpoint and a downloads directory relative to the
/// working directory. Image-operation failures are reported inside the menu loop.
///
/// # Errors
///
/// Returns [`AppError::File`] when input or terminal flushing fails.
///
/// # Panics
///
/// May panic if writing to standard output or standard error through the
/// printing macros fails.
pub(crate) fn run_app() -> Result<(), AppError> {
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

                        show_current_preview(&app);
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
            "4" => show_current_preview(&app),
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

//! Command-line entry point for Cat Girl Downloader.
//!
//! Delegates the interactive session to the `cli` module and reports its final
//! outcome.

mod cli;

use crate::cli::run_app;

fn main() {
    match run_app() {
        Ok(()) => println!("Goodbye!"),
        Err(error) => eprintln!("Application error: {error:?}"),
    }
}

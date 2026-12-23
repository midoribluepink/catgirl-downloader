mod cli;

use crate::cli::run_app;

fn main() {
    match run_app() {
        Ok(()) => println!("Goodbye!"),
        Err(error) => eprintln!("Application error: {error:?}"),
    }
}

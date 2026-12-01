use std::fs;
use std::process;

fn main() {
    let directory = fs::read_dir("./").unwrap_or_else(|error| {
        eprintln!("Could not read directory: {error}");
        process::exit(1);
    });

    for entry_result in directory {
        match entry_result {
            Ok(entry) => println!("{entry:?}"),
            Err(error) => {
                eprintln!("Could not read entry: {error}");
            }
        }
    }
}

mod app;

use crate::app::helpers::{display_results, load_text};
use crate::app::trie::Trie;
use std::io::{self, Write};
use std::process;
use std::time::Instant;

const FILE_PATH: &str = "words_alpha.txt";
fn main() {
    let mut trie: Trie = Trie::new();
    let load = load_text(&mut trie, FILE_PATH);
    let word_count;
    let start = Instant::now();

    match load {
        Ok(count) => {
            word_count = count;
        }
        Err(e) => {
            eprintln!("Unable to load dicitonary: {e}");
            process::exit(1);
        }
    }

    let elapsed = start.elapsed();
    println!("──────────────────────────────────");
    println!("Rust Autocomplete ALPHA 0.0.1");
    println!("──────────────────────────────────");
    println!(" [+] Dictionary Status: ONLINE");
    println!(" [+] Indexing: {} words mapped", word_count);
    println!(" [+] Indexing Time: {:?}ms", elapsed.as_millis());
    println!(" [+] Command: Type ':exit' to quit");
    println!("──────────────────────────────────");

    let stdin = io::stdin();
    loop {
        print!("\nEnter prefix: ");

        io::stdout().flush().unwrap(); // to print a new line

        let mut input = String::new();
        if stdin.read_line(&mut input).is_err() {
            break;
        }

        let query = input.trim();
        let query = query.to_lowercase();

        if query == ":exit" {
            break;
        }

        if !query.is_empty() {
            let results = trie.suggest(&query);
            display_results(&query, results);
        }
    }
}

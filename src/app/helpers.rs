use std::{
    fs::File,
    io::{self, BufRead, BufReader},
};

use crate::app::trie::Trie;

pub fn load_text(trie: &mut Trie, file_path: &str) -> io::Result<usize> {
    let file = File::open(file_path)?;
    let reader = BufReader::new(file);
    let mut count = 0;

    for line in reader.lines() {
        let word = line?;
        let trimmed = word.trim();

        if !trimmed.is_empty() {
            trie.insert(&trimmed.to_lowercase());
            count += 1;
        }
    }

    Ok(count)
}

pub fn display_results(query: &str, suggestions: Vec<String>) {
    println!("Results for: {}", query);
    println!("──────────────────────────────────");

    let found_suggestions = suggestions.len();
    if found_suggestions == 0 {
        println!(" (No results found)");
        return;
    }

    let mut idx = 0;
    for word in suggestions {
        if idx > 10 {
            println!(" ... and {}", found_suggestions - 10);
            break;
        }

        println!("  > {}", word);
        idx += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn test_load_text_valid_file() -> io::Result<()> {
        let mut trie = Trie::new();
        let mut file = NamedTempFile::new()?;

        writeln!(file, "Apple")?;
        writeln!(file, "  ")?;
        writeln!(file, "BANANA")?;
        writeln!(file, "cherry")?;

        let count = load_text(&mut trie, file.path().to_str().unwrap())?;

        assert_eq!(count, 3);
        assert!(trie.contains("apple"));
        assert!(trie.contains("banana"));
        assert!(trie.contains("cherry"));
        Ok(())
    }

    #[test]
    fn test_load_text_file_not_found() {
        let mut trie = Trie::new();
        let result = load_text(&mut trie, "non_existent_file.txt");
        assert!(result.is_err());
    }
}

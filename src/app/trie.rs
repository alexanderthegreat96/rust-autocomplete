// implementing a tree data structure in rust
// for the auto-complete
// we could use a library
// but will do it from scratch

use std::collections::HashMap;

#[derive(Default, Debug)]
struct TrieNode {
    children: HashMap<char, TrieNode>,
    is_end_of_word: bool,
}

#[derive(Default, Debug)]
pub struct Trie {
    root: TrieNode,
}

impl TrieNode {
    fn get_child(&self, character: char) -> Option<&TrieNode> {
        self.children.get(&character)
    }

    fn add_child(&mut self, character: char) -> &mut TrieNode {
        self.children.entry(character).or_default()
    }
}

impl Trie {
    pub fn new() -> Self {
        Self::default()
    }

    // split the chars and insert them into the hashmap
    // each entry in the hashmap
    // points to a TrieNode
    // |c| => TrieNode
    // |D| => TrieNode
    pub fn insert(&mut self, word: &str) {
        let mut current_node: &mut TrieNode = &mut self.root;
        for c in word.chars() {
            current_node = current_node.add_child(c)
        }

        current_node.is_end_of_word = true;
    }

    // iterate throgh the chars
    // loop over the children and the children of children
    // check if is_end_of_word == true
    #[allow(dead_code)]
    pub fn contains(&self, word: &str) -> bool {
        let mut current_node = &self.root;
        for c in word.chars() {
            if let Some(next_node) = current_node.get_child(c) {
                current_node = next_node;
            } else {
                return false;
            }
        }
        current_node.is_end_of_word
    }

    // only checks the prefix
    // similar implementation with contains
    // except, we don't check for is_end_of_word
    #[allow(dead_code)]
    pub fn starts_with(&self, word: &str) -> bool {
        let mut current_node = &self.root;
        for c in word.chars() {
            if let Some(next_node) = current_node.get_child(c) {
                current_node = next_node;
            } else {
                return false;
            }
        }

        return true;
    }

    pub fn suggest(&self, query: &str) -> Vec<String> {
        let mut current_node = &self.root;
        for c in query.chars() {
            if let Some(next_node) = current_node.get_child(c) {
                current_node = next_node;
            } else {
                return Vec::new();
            }
        }

        let mut suggestions = Vec::new();
        let mut path = String::from(query);
        self.collect_words(current_node, &mut path, &mut suggestions);
        return suggestions;
    }

    fn collect_words(&self, node: &TrieNode, path: &mut String, output: &mut Vec<String>) {
        if node.is_end_of_word {
            output.push(path.clone());
        }

        for (&character, child_node) in &node.children {
            path.push(character);
            self.collect_words(child_node, path, output);
            path.pop();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_trie_insertion_and_contains() {
        let mut trie = Trie::new();
        trie.insert("apple");

        assert!(trie.contains("apple"), "Should find 'apple'");
        assert!(
            !trie.contains("app"),
            "Should not find 'app' as a full word yet"
        );
        assert!(!trie.contains("banana"), "Should not find 'banana'");
    }

    #[test]
    fn test_starts_with() {
        let mut trie = Trie::new();
        trie.insert("rustacean");

        assert!(trie.starts_with("rust"));
        assert!(trie.starts_with("rusta"));
        assert!(trie.starts_with("r"));
        assert!(!trie.starts_with("ruby"));
    }

    #[test]
    fn test_suggestions() {
        let mut trie = Trie::new();
        trie.insert("car");
        trie.insert("cart");
        trie.insert("cat");
        trie.insert("dog");

        let mut suggestions = trie.suggest("ca");
        suggestions.sort();
        assert_eq!(suggestions, vec!["car", "cart", "cat"]);
    }

    #[test]
    fn test_empty_string_and_root() {
        let mut trie = Trie::new();
        trie.insert("");

        assert!(trie.contains(""));
        assert!(trie.starts_with(""));
    }

    #[test]
    fn test_overlapping_words() {
        let mut trie = Trie::new();
        trie.insert("he");
        trie.insert("hello");

        assert!(trie.contains("he"));
        assert!(trie.contains("hello"));
        assert_eq!(trie.suggest("he").len(), 2);
    }
}

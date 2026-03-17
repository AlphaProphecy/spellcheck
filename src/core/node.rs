use nohash_hasher::IntMap;
use std::collections::HashMap;
use std::fmt::Debug;

#[derive(Clone)]
pub struct Node {
    terminus: bool,
    children: Option<IntMap<u8, Node>>,
}

impl Debug for Node {
    // Custom implementation to print the byte keys as ascii characters
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Node")
            .field("terminus", &self.terminus)
            .field(
                "children",
                &self.children.as_ref().map(|c| {
                    c.iter()
                        .map(|(&k, v)| (k as char, v))
                        .collect::<HashMap<_, _>>()
                }),
            )
            .finish()
    }
}

impl Node {
    pub fn new() -> Self {
        Node {
            terminus: false,
            children: None,
        }
    }

    pub fn insert(&mut self, value: &str) -> bool {
        if !value.is_ascii() {
            return false;
        }

        let value = value.to_ascii_lowercase();

        self._insert(&value);
        true
    }

    fn _insert(&mut self, value: &str) {
        if value.is_empty() {
            self.terminus = true;
            return;
        }

        if self.children.is_none() {
            self.children = Some(IntMap::default());
        }

        self.children
            .as_mut()
            .unwrap()
            .entry(value.as_bytes()[0])
            .or_insert_with(Node::new)
            ._insert(&value[1..])
    }

    pub fn contains(&self, value: &str) -> bool {
        if !value.is_ascii() {
            return false;
        }

        self._contains(&value.to_ascii_lowercase())
    }

    fn _contains(&self, value: &str) -> bool {
        if value.is_empty() {
            return self.terminus;
        }

        match &self.children {
            None => false,
            Some(t) => t
                .get(&value.as_bytes()[0])
                .map_or(false, |child| child._contains(&value[1..])),
        }
    }

    pub fn words(&self) -> Vec<String> {
        let mut result = Vec::new();
        self._collect_words("", &mut result);
        result
    }

    fn _collect_words(&self, prefix: &str, result: &mut Vec<String>) {
        if self.terminus {
            result.push(prefix.to_string());
        }

        if let Some(children) = &self.children {
            for (&byte, child) in children {
                let next_prefix = format!("{}{}", prefix, byte as char);
                child._collect_words(&next_prefix, result);
            }
        }
    }

    pub fn traverse(&self, prefix: &str) -> Option<&Node> {
        if !prefix.is_ascii() {
            return None;
        }

        self._traverse(prefix.as_bytes())
    }

    fn _traverse(&self, prefix: &[u8]) -> Option<&Node> {
        if prefix.is_empty() {
            return Some(self);
        }

        match &self.children {
            None => None,
            Some(children) => children
                .get(&prefix[0])
                .map_or(None, |child| child._traverse(&prefix[1..]))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_inserts() {
        let mut root = Node::new();
        assert!([
            "Hello",
            "howdy",
            "how",
            "World"
        ].iter().all(|s| root.insert(s)))
    }

    #[test]
    fn non_ascii_return_false() {
        let mut root = Node::new();
        assert!(![
            "ひらがな",
        ].iter().any(|s| root.insert(s)))
    }

    fn child_count(node: &Node) -> usize {
        match &node.children {
            None => 0,
            Some(t) => t.keys().count()
        }
    }

    #[test]
    fn non_ascii_dose_not_block() {
        let mut root = Node::new();
        for s in ["Hello", "morning", "ひらがな"] {
            root.insert(s);
        }

        assert!(child_count(&root) == 2);
    }

    #[test]
    fn contains_works() {
        let mut root = Node::new();
        for s in ["Hello", "howdy", "ひらがな"] {
            root.insert(s);
        }

        assert!(root.contains("Hello"));
        assert!(root.contains("howdy"));
        assert!(!root.contains("ひらがな"));
    }

    #[test]
    fn words_works() {
        let mut root = Node::new();
        for s in ["Hello", "howdy", "ひらがな"] {
            root.insert(s);
        }

        let words = root.words();
        assert!(words.contains(&"hello".to_string()));
        assert!(words.contains(&"howdy".to_string()));
        assert!(!words.contains(&"ひらがな".to_string()));
    }

    #[test]
    fn traverse_works() {
        let mut root = Node::new();
        root.insert("hello");

        let test_value = root.traverse("hell");
        assert!(test_value.is_some());
        assert!(test_value.unwrap().children.as_ref().unwrap().contains_key(&"o".as_bytes()[0]));
        assert!(root.traverse("he2").is_none());
    }

    #[test]
    fn traverse_non_ascii_returns_none() {
        let mut root = Node::new();
        root.insert("hello");

        assert!(root.traverse("ひらがな").is_none());
    }
}
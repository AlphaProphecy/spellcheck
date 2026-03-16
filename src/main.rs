use nohash_hasher::IntMap;
use std::collections::HashMap;
use std::fmt::Debug;

#[derive(Clone)]
struct Node {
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
    fn new() -> Self {
        Node {
            terminus: false,
            children: None,
        }
    }

    fn insert(&mut self, value: &str) -> bool {
        if value.is_empty() {
            self.terminus = true;
            return true;
        }

        if !value.is_ascii() {
            return false;
        }

        let value = value.to_ascii_lowercase();
        if self.children.is_none() {
            self.children = Some(IntMap::default());
        }

        self.children
            .as_mut()
            .unwrap()
            .entry(value.as_bytes()[0])
            .or_insert_with(Node::new)
            .insert(&value[1..]);

        true
    }
}

fn main() {
    let mut root = Node::new();
    root.insert("Hello");
    root.insert("howdy");
    root.insert("how");
    root.insert("World");
    root.insert("test-test");
    root.insert("ひらがな");
    println!("{:#?}", root);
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
        for s in ["Hello", "aowdy", "ひらがな"] {
            root.insert(s);
        }

        assert!(child_count(&root) == 2);
    }
}
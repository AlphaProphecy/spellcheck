use spellcheck_lib::core::node::Node;

fn main() {
    let mut root = Node::new();
    root.insert("Hello");
    root.insert("howdy");
    root.insert("how");
    root.insert("World");
    root.insert("test-test");
    root.insert("ひらがな");

    println!("Contains 'Hello': {}", root.contains("Hello"));
    println!("Contains 'ISDK': {}", root.contains("ISDK"));
    println!("Current words: {:?}", root.words());
}
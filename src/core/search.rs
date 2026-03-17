use crate::core::node::Node;

const DEFAULT_RESULTS_LIMIT: usize = 5;
const DEFAULT_MAX_DISTANCE: usize = 2;

#[derive(Debug, Clone)]
struct SearchOptions {
    results_limit: usize,
    max_distance: Option<usize>,
}

impl Default for SearchOptions {
    fn default() -> Self {
        SearchOptions {
            results_limit: DEFAULT_RESULTS_LIMIT,
            max_distance: Some(DEFAULT_MAX_DISTANCE),
        }
    }
}

impl Node {
    pub fn search(&self, prefix: &str, options: Option<SearchOptions>) -> Vec<String> {
        let options = options.unwrap_or_default();
        let mut results = Vec::new();

        let starting_node = match self.traverse(prefix) {
            Some(node) => node,
            None => return results,
        };

        !todo!("Implement search with options: {:?}", options);
        results
    }
}

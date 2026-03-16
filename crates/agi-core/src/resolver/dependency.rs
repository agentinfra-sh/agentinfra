use std::collections::{HashMap, HashSet, VecDeque};

use crate::errors::{AgiError, Result};

#[derive(Debug, Clone)]
pub struct DependencyGraph {
    /// Map from package name to its dependencies
    edges: HashMap<String, Vec<String>>,
}

impl DependencyGraph {
    pub fn new() -> Self {
        DependencyGraph {
            edges: HashMap::new(),
        }
    }

    pub fn add_package(&mut self, name: &str, dependencies: Vec<String>) {
        self.edges.insert(name.to_string(), dependencies);
    }

    pub fn has_package(&self, name: &str) -> bool {
        self.edges.contains_key(name)
    }

    pub fn dependencies_of(&self, name: &str) -> Option<&Vec<String>> {
        self.edges.get(name)
    }

    /// Topological sort using Kahn's algorithm.
    /// Returns packages in install order (dependencies first).
    /// Detects circular dependencies.
    pub fn topological_sort(&self) -> Result<Vec<String>> {
        // Build in-degree map for all known nodes
        let mut in_degree: HashMap<&str, usize> = HashMap::new();
        let mut all_nodes: HashSet<&str> = HashSet::new();

        // Collect all nodes (both packages and their deps)
        for (pkg, deps) in &self.edges {
            all_nodes.insert(pkg.as_str());
            for dep in deps {
                all_nodes.insert(dep.as_str());
            }
        }

        // Initialize in-degrees to 0
        for &node in &all_nodes {
            in_degree.insert(node, 0);
        }

        // Count in-degrees
        for deps in self.edges.values() {
            for dep in deps {
                if let Some(count) = in_degree.get_mut(dep.as_str()) {
                    *count += 1;
                }
            }
        }

        // Start with nodes that have in-degree 0
        let mut queue: VecDeque<&str> = VecDeque::new();
        for (&node, &degree) in &in_degree {
            if degree == 0 {
                queue.push_back(node);
            }
        }

        let mut result: Vec<String> = Vec::new();

        while let Some(node) = queue.pop_front() {
            result.push(node.to_string());

            if let Some(deps) = self.edges.get(node) {
                for dep in deps {
                    if let Some(count) = in_degree.get_mut(dep.as_str()) {
                        *count -= 1;
                        if *count == 0 {
                            queue.push_back(dep.as_str());
                        }
                    }
                }
            }
        }

        if result.len() != all_nodes.len() {
            // There's a cycle — find the nodes involved
            let result_set: HashSet<&str> = result.iter().map(|s| s.as_str()).collect();
            let cycle: Vec<String> = all_nodes
                .iter()
                .filter(|n| !result_set.contains(**n))
                .map(|n| n.to_string())
                .collect();
            return Err(AgiError::CircularDependency { cycle });
        }

        // Reverse: dependencies should come first (install order)
        // In Kahn's, nodes with no incoming edges come first — those are the
        // "root" packages. Dependencies (pointed to) come later.
        // For install order, we want deps first, so reverse.
        result.reverse();

        Ok(result)
    }
}

impl Default for DependencyGraph {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty_graph() {
        let graph = DependencyGraph::new();
        let result = graph.topological_sort().unwrap();
        assert!(result.is_empty());
    }

    #[test]
    fn test_single_package_no_deps() {
        let mut graph = DependencyGraph::new();
        graph.add_package("A", vec![]);
        let result = graph.topological_sort().unwrap();
        assert_eq!(result, vec!["A"]);
    }

    #[test]
    fn test_linear_chain() {
        // A depends on B, B depends on C
        let mut graph = DependencyGraph::new();
        graph.add_package("A", vec!["B".to_string()]);
        graph.add_package("B", vec!["C".to_string()]);
        graph.add_package("C", vec![]);

        let result = graph.topological_sort().unwrap();

        // C must come before B, B before A
        let pos = |name: &str| result.iter().position(|x| x == name).unwrap();
        assert!(pos("C") < pos("B"));
        assert!(pos("B") < pos("A"));
    }

    #[test]
    fn test_diamond_dependency() {
        // A -> B -> D, A -> C -> D
        let mut graph = DependencyGraph::new();
        graph.add_package("A", vec!["B".to_string(), "C".to_string()]);
        graph.add_package("B", vec!["D".to_string()]);
        graph.add_package("C", vec!["D".to_string()]);
        graph.add_package("D", vec![]);

        let result = graph.topological_sort().unwrap();

        let pos = |name: &str| result.iter().position(|x| x == name).unwrap();
        assert!(pos("D") < pos("B"));
        assert!(pos("D") < pos("C"));
        assert!(pos("B") < pos("A"));
        assert!(pos("C") < pos("A"));
    }

    #[test]
    fn test_circular_dependency() {
        let mut graph = DependencyGraph::new();
        graph.add_package("A", vec!["B".to_string()]);
        graph.add_package("B", vec!["C".to_string()]);
        graph.add_package("C", vec!["A".to_string()]);

        let result = graph.topological_sort();
        assert!(result.is_err());
        match result.unwrap_err() {
            AgiError::CircularDependency { cycle } => {
                assert!(cycle.contains(&"A".to_string()));
                assert!(cycle.contains(&"B".to_string()));
                assert!(cycle.contains(&"C".to_string()));
            }
            other => panic!("Expected CircularDependency, got {:?}", other),
        }
    }

    #[test]
    fn test_deep_tree() {
        // L0 -> L1 -> L2 -> L3 -> L4
        let mut graph = DependencyGraph::new();
        graph.add_package("L0", vec!["L1".to_string()]);
        graph.add_package("L1", vec!["L2".to_string()]);
        graph.add_package("L2", vec!["L3".to_string()]);
        graph.add_package("L3", vec!["L4".to_string()]);
        graph.add_package("L4", vec![]);

        let result = graph.topological_sort().unwrap();

        let pos = |name: &str| result.iter().position(|x| x == name).unwrap();
        assert!(pos("L4") < pos("L3"));
        assert!(pos("L3") < pos("L2"));
        assert!(pos("L2") < pos("L1"));
        assert!(pos("L1") < pos("L0"));
    }

    #[test]
    fn test_has_package() {
        let mut graph = DependencyGraph::new();
        graph.add_package("A", vec![]);
        assert!(graph.has_package("A"));
        assert!(!graph.has_package("B"));
    }

    #[test]
    fn test_dependencies_of() {
        let mut graph = DependencyGraph::new();
        graph.add_package("A", vec!["B".to_string(), "C".to_string()]);
        assert_eq!(
            graph.dependencies_of("A").unwrap(),
            &vec!["B".to_string(), "C".to_string()]
        );
        assert!(graph.dependencies_of("Z").is_none());
    }
}

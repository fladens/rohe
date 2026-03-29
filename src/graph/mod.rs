use anyhow::Result;
use tree_sitter::{Parser, Tree};
use walkdir::WalkDir;

use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
};

use crate::plugins::LanguagePlugin;

#[derive(Clone)]
pub struct Node {
    pub path: PathBuf,
    pub name: Option<String>,
    pub tree: Tree,
    pub edges: Vec<PathBuf>,
}

pub struct Graph {
    nodes: Vec<Node>,
    index: HashMap<PathBuf, usize>,
    parser: Parser,
    pub plugin: Box<dyn LanguagePlugin>,
}

impl Graph {
    pub fn new(plugin: Box<dyn LanguagePlugin>) -> Self {
        let mut parser = Parser::new();
        let language = plugin.language();
        parser.set_language(&language).unwrap();

        Self {
            parser,
            plugin,
            index: HashMap::new(),
            nodes: vec![],
        }
    }

    pub fn build(&mut self, path: PathBuf) -> Result<()> {
        let regex = self.plugin.file_regex();
        let root_path = path.clone();
        let mut changed_indexes: Vec<usize> = vec![];

        let walker = WalkDir::new(path).into_iter().filter_entry(|s| {
            s.file_type().is_dir() || // always recurse into directories
            s.path().to_str().map(|p| regex.is_match(p)).unwrap_or(false)
        });

        // We first need to walk all files in the root that match
        for entry in walker {
            if let Ok(entry) = entry
                && entry.file_type().is_file()
            {
                let path = entry.path();
                let path_buf = path.to_path_buf();

                match self.node(&path_buf) {
                    Ok((index, node)) => {
                        let mut new_node = node.clone();
                        let new_tree = self.parse_file(path, Some(&new_node.tree))?;

                        if new_node.tree.changed_ranges(&new_tree).count() > 0 {
                            changed_indexes.push(index)
                        }

                        new_node.tree = new_tree;
                        self.nodes[index] = new_node;
                    }
                    Err(_) => {
                        let tree = self.parse_file(path, None)?;

                        let node = Node {
                            path: path_buf,
                            // The name should possibly be taken from the tree if there is a module etc. in there
                            name: path.file_name().map(|s| s.to_string_lossy().to_string()),
                            tree,
                            edges: vec![],
                        };

                        let index = self.nodes.len();
                        self.index.insert(node.path.clone(), index);
                        self.nodes.push(node);

                        changed_indexes.push(index);
                    }
                }
            }
        }

        for index in changed_indexes {
            let mut node = self
                .nodes
                .get(index)
                .ok_or_else(|| anyhow::format_err!("item at '{:?}' not found", index))?
                .clone();

            let edges = self.plugin.extract_edges(&root_path, &node)?;
            node.edges = edges;

            self.nodes[index] = node;
        }

        Ok(())
    }

    pub fn node(&self, path: &PathBuf) -> Result<(usize, &Node)> {
        let index = self
            .index
            .get(path)
            .ok_or_else(|| anyhow::format_err!("item '{:?}' not found", path))?;

        let item = self
            .nodes
            .get(*index)
            .ok_or_else(|| anyhow::format_err!("item '{:?}' not found", path))?;

        Ok((*index, item))
    }

    fn parse_file(&mut self, file: &Path, old_tree: Option<&Tree>) -> Result<Tree> {
        let code = fs::read_to_string(file)?;

        self.parser
            .parse(code, old_tree)
            .ok_or_else(|| anyhow::format_err!("problem creating tree for '{:?}'", file))
    }
}

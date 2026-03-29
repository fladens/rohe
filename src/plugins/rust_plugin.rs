use anyhow::Result;
use regex::Regex;
use std::fs;
use std::path::PathBuf;
use tree_sitter::Language;
use tree_sitter::{Query, QueryCursor, StreamingIterator};

use crate::graph::Node;
use crate::plugins::LanguagePlugin;

pub struct RustPlugin {
    query: Query,
}

impl RustPlugin {
    pub fn new() -> Self {
        let query = Query::new(
            &tree_sitter_rust::LANGUAGE.into(),
            "(use_declaration) @import",
        )
        .unwrap();

        return Self { query };
    }
}

fn parse_use(import: String) -> Vec<String> {
    let multi_regex = Regex::new(r"^use (?<prefix>[^{]+)(?:{(?<inner>.*)})?;$").unwrap();
    let matches = multi_regex.captures(&import).unwrap();

    let prefix = matches.name("prefix").unwrap().as_str();

    match matches.name("inner") {
        None => return vec![prefix.to_string()],
        Some(inner) => {
            let names: Vec<&str> = inner.as_str().split(",").collect();

            return names
                .iter()
                .map(|s| format!("{}{}", prefix, s.trim()))
                .collect();
        }
    }
}

fn build_final_path(root: &PathBuf, path: String) -> Option<PathBuf> {
    let relative_path = format!("{}.rs", path);
    let mut final_path = root.clone();
    final_path.push(PathBuf::from(relative_path));

    if final_path.exists() {
        return Some(final_path.canonicalize().unwrap());
    }

    let relative_path = format!("{}/mod.rs", path);
    let mut final_path = root.clone();
    final_path.push(PathBuf::from(relative_path));

    if final_path.exists() {
        return Some(final_path.canonicalize().unwrap());
    }

    None
}

fn resolve_import(root_path: &PathBuf, import: String, path: &PathBuf) -> Option<PathBuf> {
    match import {
        s if s.starts_with("crate::") => {
            let path_str = s.replace("crate::", "").replace("::", "/");

            return build_final_path(root_path, path_str);
        }
        s if s.starts_with("self::") => {
            let new_import = s.replace("self::", "");

            return resolve_import(root_path, new_import, path);
        }
        s if s.starts_with("super::") => match path.parent() {
            Some(parent) => {
                let new_import = s.replace("super::", "");

                return resolve_import(root_path, new_import, &parent.to_path_buf());
            }
            None => return None,
        },
        _ => return None,
    }
}

impl LanguagePlugin for RustPlugin {
    fn name(&self) -> &str {
        "rust"
    }

    fn file_regex(&self) -> Regex {
        return Regex::new(r".+\.rs$").unwrap();
    }

    fn language(&self) -> Language {
        return tree_sitter_rust::LANGUAGE.into();
    }

    fn extract_edges(&self, root_path: &PathBuf, node: &Node) -> Result<Vec<PathBuf>> {
        // query the tree, resolve paths
        let source = fs::read_to_string(node.path.clone())?;
        let bytes = source.as_bytes();

        let mut cursor = QueryCursor::new();
        let matches = cursor.matches(&self.query, node.tree.root_node(), bytes);

        let mut imports: Vec<String> = vec![];

        matches.for_each(|item| {
            for capture in item.captures {
                let import = capture.node.utf8_text(bytes).unwrap().to_string();

                for i in parse_use(import) {
                    imports.push(i);
                }
            }
        });

        let mut paths = vec![];

        paths.extend(
            imports
                .iter()
                .filter_map(|import| resolve_import(root_path, import.clone(), &node.path)),
        );

        return Ok(paths);
    }
}

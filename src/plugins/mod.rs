use anyhow::Result;
use regex::Regex;
use std::path::PathBuf;
use tree_sitter::Language;

use crate::{graph::Node, plugins::rust_plugin::RustPlugin};

mod rust_plugin;

pub trait LanguagePlugin: Send + Sync {
    fn name(&self) -> &str;
    fn file_regex(&self) -> Regex;
    fn language(&self) -> Language;
    fn extract_edges(&self, root_path: &PathBuf, node: &Node) -> Result<Vec<PathBuf>>;
}

pub fn plugin(language: &str) -> Result<Box<dyn LanguagePlugin>> {
    match language {
        "rust" => Ok(Box::new(RustPlugin::new())),
        _ => Err(anyhow::format_err!("unknown language: {}", language)),
    }
}

use anyhow::Result;
use serde::Deserialize;
use serde_toml_merge::merge;
use std::{fs, path::PathBuf, str::FromStr};
use toml::Value;

use crate::agent::llm::Llm;

pub fn cli_dir() -> Result<PathBuf> {
    let home = dirs::home_dir().ok_or(anyhow::anyhow!("no home directory"))?;
    let path = home.join(".rohe");

    fs::create_dir_all(&path)?;

    Ok(path)
}

#[derive(Deserialize)]
pub struct Config {
    pub main: MainConfig,
    pub llm: Llm,
}

#[derive(Deserialize)]
pub struct MainConfig {
    pub context: Vec<String>,
}

fn read_toml_value(path: PathBuf) -> Result<Option<Value>> {
    if !path.exists() {
        return Ok(None);
    }

    let contents = std::fs::read_to_string(path)?;
    let value: Value = toml::from_str(&contents)?;

    Ok(Some(value))
}

pub fn config(project_path: PathBuf) -> Result<Config> {
    let project_config_path = project_path.join("rohe.toml");
    let global_config_path = cli_dir()?.join("rohe.toml");

    let project_config = read_toml_value(project_config_path)?;
    let global_config = read_toml_value(global_config_path)?;

    let merged = match (global_config, project_config) {
        (Some(glob), Some(proj)) => {
            merge(glob, proj).map_err(|e| anyhow::anyhow!("merge failed: {}", e))?
        }
        (Some(glob), None) => glob,
        (None, Some(proj)) => proj,
        (None, None) => anyhow::bail!("No config file found"),
    };

    let config: Config = merged.try_into()?;

    Ok(config)
}

impl Config {
    pub fn extract_context(&self) -> Result<String> {
        let mut result = String::from("");

        for file in &self.main.context {
            let path = PathBuf::from_str(file)
                .map_err(|e| anyhow::anyhow!("build path from string failed: {}", e))?;

            let content = fs::read_to_string(path)?;

            result.push_str(&content);
        }

        Ok(result)
    }
}

use anyhow::Result;
use std::{fs, path::PathBuf};

pub fn cli_dir() -> Result<PathBuf> {
    let home = dirs::home_dir().ok_or(anyhow::anyhow!("no home directory"))?;
    let path = home.join(".rohe");

    fs::create_dir_all(&path)?;

    Ok(path)
}

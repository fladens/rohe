use std::path::PathBuf;

use crate::{
    commands::execute_command,
    ipc::{self, handlers::new_project::NewProjectData},
};
use anyhow::Result;
use clap::Parser;

#[derive(Parser)]
pub struct Command {
    language: String,

    #[clap(name = "PATH", default_value = ".")]
    path: PathBuf,
}

impl Command {
    pub async fn execute(&self) -> Result<()> {
        execute_command(ipc::Command::NewProject(NewProjectData {
            root_path: self.path.clone(),
            language: self.language.clone(),
        }))
        .await
    }
}

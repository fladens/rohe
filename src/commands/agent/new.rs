use std::path::PathBuf;

use crate::{
    commands::execute_command,
    ipc::{self, handlers::new_agent::NewAgentData},
};
use anyhow::Result;
use clap::Parser;

#[derive(Parser)]
pub struct Command {
    #[clap(name = "PROJECT_ID")]
    project_id: String,

    #[clap(name = "FILE")]
    file: PathBuf,
}

impl Command {
    pub async fn execute(&self) -> Result<()> {
        execute_command(ipc::Command::NewAgent(NewAgentData {
            project_id: self.project_id.clone(),
            file: self.file.clone(),
        }))
        .await
    }
}

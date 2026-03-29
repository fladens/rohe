use std::path::PathBuf;

use crate::ipc;
use anyhow::Result;
use clap::Parser;

#[derive(Parser)]
pub struct Command {
    #[clap(name = "PATH", default_value = ".")]
    path: PathBuf,
}

impl Command {
    pub async fn execute(&self) -> Result<()> {
        ipc::send_command(ipc::Command::Stop).await?;

        tracing::info!("Server stopped");
        Ok(())
    }
}

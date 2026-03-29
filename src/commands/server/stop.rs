use crate::ipc;
use anyhow::Result;
use clap::Parser;

#[derive(Parser)]
pub struct Command {}

impl Command {
    pub async fn execute(&self) -> Result<()> {
        ipc::send_command(ipc::Command::Stop).await?;

        tracing::info!("Server stopped");
        Ok(())
    }
}

use crate::ipc;
use anyhow::Result;
use clap::Parser;

#[derive(Parser)]
pub struct Command {
    /// The root path, that Rohe assumes as
    #[clap(name = "Message")]
    message: String,
}

impl Command {
    pub async fn execute(&self) -> Result<()> {
        ipc::send_command(ipc::Command::Test {
            message: self.message.clone(),
        })
        .await?;

        tracing::info!("Send message \"{}\"", self.message);
        Ok(())
    }
}

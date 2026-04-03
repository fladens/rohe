use crate::ipc;
use anyhow::Result;
use clap::Parser;

#[derive(Parser)]
pub struct Command {
    #[clap(name = "PROJECT_ID")]
    id: String,
}

impl Command {
    pub async fn execute(&self) -> Result<()> {
        return ipc::subscribe(self.id.clone()).await;
    }
}

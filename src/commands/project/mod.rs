mod init;
mod resync;
mod subscribe;

use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Parser)]
pub struct Command {
    #[clap(subcommand)]
    subcommand: ProjectSubcommand,
}

#[derive(Subcommand)]
enum ProjectSubcommand {
    #[clap(name = "init")]
    Init(init::Command),

    #[clap(name = "subscribe")]
    Subscribe(subscribe::Command),

    #[clap(name = "resync")]
    Resync(resync::Command),
}

impl Command {
    pub async fn execute(&self) -> Result<()> {
        match &self.subcommand {
            ProjectSubcommand::Init(init) => init.execute().await,
            ProjectSubcommand::Subscribe(subscribe) => subscribe.execute().await,
            ProjectSubcommand::Resync(resync) => resync.execute().await,
        }
    }
}

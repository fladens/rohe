mod start;
mod stop;

use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Parser)]
pub struct Command {
    #[clap(subcommand)]
    subcommand: ServerSubcommand,
}

#[derive(Subcommand)]
enum ServerSubcommand {
    #[clap(name = "start")]
    Start(start::Command),

    #[clap(name = "stop")]
    Stop(stop::Command),
}

impl Command {
    pub async fn execute(&self) -> Result<()> {
        match &self.subcommand {
            ServerSubcommand::Start(start) => start.execute().await,
            ServerSubcommand::Stop(stop) => stop.execute().await,
        }
    }
}

mod new;
mod send;
mod state;

use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Parser)]
pub struct Command {
    #[clap(subcommand)]
    subcommand: AgentSubcommand,
}

#[derive(Subcommand)]
enum AgentSubcommand {
    #[clap(name = "new")]
    New(new::Command),

    #[clap(name = "send")]
    Send(send::Command),

    #[clap(name = "state")]
    State(state::Command),
}

impl Command {
    pub async fn execute(&self) -> Result<()> {
        match &self.subcommand {
            AgentSubcommand::New(new) => new.execute().await,
            AgentSubcommand::Send(send) => send.execute().await,
            AgentSubcommand::State(state) => state.execute().await,
        }
    }
}

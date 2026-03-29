use anyhow::Result;
use clap::Parser;

mod agent;
mod commands;
mod error;
mod graph;
mod helpers;
mod ipc;
mod plugins;
mod projects;

use crate::error::PrettyError;

#[derive(Parser)]
enum Cli {
    /// Manage the rohe background server
    #[clap(name = "server")]
    Server(crate::commands::server::Command),

    /// Manage rohe projects
    #[clap(name = "project")]
    Project(crate::commands::project::Command),

    /// Manage rohe agents
    #[clap(name = "agent")]
    Agent(crate::commands::agent::Command),

    /// Send a test message to the server
    #[clap(name = "test")]
    Test(crate::commands::test::Command),
}

impl Cli {
    async fn execute(&self) -> Result<()> {
        match self {
            Self::Agent(agent) => agent.execute().await,
            Self::Project(project) => project.execute().await,
            Self::Server(server) => server.execute().await,
            Self::Test(test) => test.execute().await,
        }
    }
}

async fn process(args: Cli) -> Result<()> {
    Cli::execute(&args).await?;

    Ok(())
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt().init();

    let args = Cli::parse();

    PrettyError::report(process(args).await);
}

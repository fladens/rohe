use crate::{
    commands::execute_command,
    ipc::{self, handlers::agent_state::AgentStateData},
};

use anyhow::Result;
use clap::Parser;

#[derive(Parser)]
pub struct Command {
    #[clap(name = "PROJECT_ID")]
    project_id: String,

    #[clap(name = "AGENT_ID")]
    agent_id: String,
}

impl Command {
    pub async fn execute(&self) -> Result<()> {
        execute_command(ipc::Command::AgentState(AgentStateData {
            agent_id: self.agent_id.clone(),
            project_id: self.project_id.clone(),
        }))
        .await
    }
}

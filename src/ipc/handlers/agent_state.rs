use crate::ipc::Response;
use crate::ipc::State;
use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct AgentStateData {
    pub project_id: String,
    pub agent_id: String,
}

pub async fn handle(state: State, data: AgentStateData) -> Result<Response> {
    let state_read = state.read().await;

    let project_read = state_read
        .projects
        .get(&data.project_id)
        .ok_or_else(|| anyhow::format_err!("project '{:?}' not found", data.project_id))?
        .read()
        .await;

    // Clone what we need, then drop the lock immediately
    let agent_read = project_read
        .agents
        .get(&data.agent_id)
        .ok_or_else(|| anyhow::format_err!("agent '{:?}' not found", data.agent_id))?
        .read()
        .await;

    Ok(Response::AgentState {
        conversation: agent_read.conversation.clone(),
        status: agent_read.status.clone(),
        result: agent_read.result.clone(),
    })
}

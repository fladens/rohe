use std::sync::Arc;

use crate::ipc::State;
use crate::{agent::Agent, ipc::Response};
use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct SendMessageData {
    pub project_id: String,
    pub agent_id: String,
    pub message: String,
}

pub async fn handle(state: State, data: SendMessageData) -> Result<Response> {
    tracing::info!("Send message to agent with id \"{:?}\"", data.agent_id);

    let agent_arc = {
        let state_read = state.read().await;

        let project_read = state_read
            .projects
            .get(&data.project_id)
            .ok_or_else(|| anyhow::format_err!("project '{:?}' not found", data.project_id))?
            .read()
            .await;

        let agent = project_read
            .agents
            .get(&data.agent_id)
            .ok_or_else(|| anyhow::format_err!("agent '{:?}' not found", data.agent_id))?;

        agent.write().await.add_message(data.message);

        Arc::clone(agent)
    };

    // Clone what we need, then drop the lock immediately
    Agent::send(agent_arc).await?;

    let state_read = state.read().await;

    let project_read = state_read
        .projects
        .get(&data.project_id)
        .ok_or_else(|| anyhow::format_err!("project '{:?}' not found", data.project_id))?
        .read()
        .await;

    let agent = project_read
        .agents
        .get(&data.agent_id)
        .ok_or_else(|| anyhow::format_err!("agent '{:?}' not found", data.agent_id))?;

    let agent_read = agent.read().await;

    Ok(Response::AgentState {
        conversation: agent_read.conversation.clone(),
        status: agent_read.status.clone(),
        result: agent_read.result.clone(),
    })
}

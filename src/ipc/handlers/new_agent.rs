use crate::ipc::State;
use crate::{agent::Agent, ipc::Response};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::{path::PathBuf, sync::Arc};
use tokio::sync::RwLock;

#[derive(Debug, Serialize, Deserialize)]
pub struct NewAgentData {
    pub project_id: String,
    pub file: PathBuf,
}

pub async fn handle(state: State, data: NewAgentData) -> Result<Response> {
    tracing::info!("Create a new agent at \"{:?}\"", data.file);

    let absolute = data.file.canonicalize()?;

    let (language, project_path) = {
        let state_read = state.read().await;

        let project_lock = state_read
            .projects
            .get(&data.project_id)
            .ok_or_else(|| anyhow::format_err!("project not found"))?;

        let project = project_lock.read().await;

        project.wait_for_graph().await?;

        let language = project.graph.as_ref().unwrap().plugin.name().to_string();

        (language, project.path.clone())
    };

    let agent = Agent::new(project_path, absolute, language).await?;
    let agent_id = agent.id.clone();

    // Clone what we need, then drop the lock immediately
    state
        .read()
        .await
        .projects
        .get(&data.project_id)
        .ok_or_else(|| anyhow::format_err!("project '{:?}' not found", data.project_id))?
        .write()
        .await
        .agents
        .insert(agent.id.clone(), Arc::new(RwLock::new(agent)));

    Ok(Response::AgentCreated { id: agent_id })
}

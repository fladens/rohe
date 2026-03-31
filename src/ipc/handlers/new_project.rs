use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::{collections::hash_map::Entry, path::PathBuf, sync::Arc};
use tokio::sync::RwLock;

use crate::{
    ipc::{Response, State},
    plugins::plugin,
    projects::Project,
};

#[derive(Debug, Serialize, Deserialize)]
pub struct NewProjectData {
    pub root_path: PathBuf,
    pub language: String,
}

pub async fn handle(state: State, data: NewProjectData) -> Result<Response> {
    if !data.root_path.exists() {
        anyhow::bail!("Path does not exist: {}", data.root_path.display());
    }

    if !data.root_path.is_dir() {
        anyhow::bail!("Path is not a directory: {}", data.root_path.display());
    }

    let absolute = data.root_path.canonicalize()?;
    let language_plugin = plugin(&data.language)?; // validate plugin exists upfront

    let project = Project::new(absolute.clone());
    let project_id = project.id.clone();
    let project_path = project.path.clone();
    let project_id_clone = project.id.clone();

    let mut state_write = state.write().await;
    match state_write.projects.entry(project_id.clone()) {
        Entry::Occupied(_) => anyhow::bail!("Project already exists"),
        Entry::Vacant(entry) => {
            entry.insert(RwLock::new(project));
        }
    }

    let state_clone = Arc::clone(&state);
    Project::build_initial_graph(state_clone, project_id, project_path, language_plugin);

    Ok(Response::ProjectCreated {
        id: project_id_clone,
    })
}

use anyhow::Result;
use nanoid::nanoid;
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, path::PathBuf, sync::Arc};
use tokio::{
    spawn,
    sync::{RwLock, broadcast},
    task::spawn_blocking,
};

use crate::{agent::Agent, graph::Graph, ipc::State, plugins::LanguagePlugin};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum Event {
    AgentStatusChanged { file: PathBuf, agent: Agent },
    GraphReady,
}

pub enum ProjectState {
    Building,
    Ready,
}

pub struct Project {
    pub id: String,
    pub agents: HashMap<String, Arc<RwLock<Agent>>>,
    pub event_tx: broadcast::Sender<Event>,
    pub path: PathBuf,
    pub state: ProjectState,
    pub graph: Option<Graph>,
}

impl Project {
    pub fn new(path: PathBuf) -> Self {
        let id = nanoid!(10);
        let (event_tx, _) = broadcast::channel(100);

        Self {
            id,
            agents: HashMap::new(),
            path,
            event_tx,
            state: ProjectState::Building,
            graph: None,
        }
    }

    pub async fn wait_for_graph(&self) -> Result<()> {
        let mut rx = self.event_tx.subscribe();

        if self.graph.is_some() {
            return Ok(());
        }

        loop {
            match rx.recv().await? {
                Event::GraphReady => return Ok(()),
                _ => continue,
            }
        }
    }

    pub fn build_initial_graph(
        state: State,
        project_id: String,
        path: PathBuf,
        language_plugin: Box<dyn LanguagePlugin>,
    ) {
        let (tx, rx) = tokio::sync::oneshot::channel::<Graph>();

        let state_clone = Arc::clone(&state);
        spawn(async move {
            if let Ok(graph) = rx.await {
                let state_read = state_clone.read().await;

                if let Some(project_lock) = state_read.projects.get(&project_id) {
                    let mut project = project_lock.write().await;

                    project.graph = Some(graph);
                    project.state = crate::projects::ProjectState::Ready;
                    project.event_tx.send(Event::GraphReady).ok();
                    tracing::info!("Project {:?} graph ready", project_id);
                }
            }
        });

        spawn_blocking(move || {
            let mut graph = Graph::new(language_plugin);
            graph.build(path).unwrap();

            tx.send(graph).ok();
        });
    }
}

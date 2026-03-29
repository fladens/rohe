use crate::agent::AgentStatus;
use crate::agent::Message;
use crate::ipc::handlers::agent_state::AgentStateData;
use crate::ipc::handlers::new_agent::NewAgentData;
use crate::ipc::handlers::new_project::NewProjectData;
use crate::ipc::handlers::send_message::SendMessageData;
use crate::projects::Event;
use crate::projects::Project;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::signal::unix::SignalKind;
use tokio::signal::unix::signal;
use tokio::sync::RwLock;

pub mod handlers;

pub struct ServerState {
    pub projects: HashMap<String, RwLock<Project>>,
}

pub type State = Arc<RwLock<ServerState>>;

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum Command {
    Stop,
    ProjectSubscribe { id: String },
    Test { message: String },
    NewProject(NewProjectData),
    NewAgent(NewAgentData),
    AgentState(AgentStateData),
    SendMessage(SendMessageData),
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum Response {
    Ok,
    ProjectCreated {
        id: String,
    },
    AgentCreated {
        id: String,
    },
    AgentState {
        conversation: Vec<Message>,
        status: AgentStatus,
        result: Option<String>,
    },
    Error {
        message: String,
    },
}

use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::TcpStream,
};

use crate::helpers::cli_dir;
use anyhow::Result;
use tokio_util::sync::CancellationToken;

pub async fn handle_connection(
    socket: TcpStream,
    token: CancellationToken,
    state: State,
) -> Result<()> {
    let (reader, mut writer) = socket.into_split();
    let mut lines = BufReader::new(reader).lines();

    while let Some(line) = lines.next_line().await? {
        let command: Command = serde_json::from_str(&line)?;

        tracing::debug!("Got a command request {:?}", command);

        if let Command::ProjectSubscribe { id } = command {
            handlers::project_subscribe::handle(state.clone(), id, writer).await?;

            return Ok(());
        }

        let response = match command {
            Command::Test { message } => {
                tracing::info!("Got a message \"{}\"", message);

                Response::Ok
            }
            Command::Stop => {
                token.cancel();

                tracing::info!("Got a stop request");

                Response::Ok
            }
            Command::ProjectSubscribe { .. } => unreachable!(),
            Command::NewProject(data) => handlers::new_project::handle(state.clone(), data).await?,
            Command::NewAgent(data) => handlers::new_agent::handle(state.clone(), data).await?,
            Command::SendMessage(data) => {
                handlers::send_message::handle(state.clone(), data).await?
            }
            Command::AgentState(data) => handlers::agent_state::handle(state.clone(), data).await?,
        };

        let mut json = serde_json::to_string(&response)?;
        json.push('\n');

        writer.write_all(json.as_bytes()).await?;
    }

    Ok(())
}

pub async fn send_command(command: Command) -> Result<Response> {
    let port = std::fs::read_to_string(cli_dir()?.join("port.txt"))?;
    let mut stream = TcpStream::connect(format!("127.0.0.1:{}", port.trim())).await?;

    // serialize and send
    let mut json = serde_json::to_string(&command)?;
    json.push('\n');
    stream.write_all(json.as_bytes()).await?;

    // read response
    let mut response_line = String::new();
    BufReader::new(stream).read_line(&mut response_line).await?;
    let response: Response = serde_json::from_str(&response_line)?;

    Ok(response)
}

pub async fn new_state() -> State {
    return Arc::new(RwLock::new(ServerState {
        projects: HashMap::new(),
    }));
}

pub async fn subscribe(id: String) -> Result<()> {
    let port = std::fs::read_to_string(cli_dir()?.join("port.txt"))?;
    let stream = TcpStream::connect(format!("127.0.0.1:{}", port.trim())).await?;

    let (reader, mut writer) = stream.into_split();

    // send subscribe command
    let mut json = serde_json::to_string(&Command::ProjectSubscribe { id })?;
    json.push('\n');
    writer.write_all(json.as_bytes()).await?;

    // loop reading events
    let mut lines = BufReader::new(reader).lines();
    let mut sigint = signal(SignalKind::interrupt())?;

    loop {
        tokio::select! {
            _ = sigint.recv() => {
                tracing::info!("Unsubscribing");
                break;
            }
            result = lines.next_line() => {
                match result? {
                    Some(line) => {
                        let event: Event = serde_json::from_str(&line)?;

                        let should_print = match &event {
                            Event::AgentStatusChanged { .. } => true,
                            Event::GraphReady => false,
                        };

                        if should_print {
                            println!("{}", serde_json::to_string(&event)?);
                        }
                    }
                    None => break,
                }
            }
        }
    }

    Ok(())
}

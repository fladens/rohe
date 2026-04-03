use std::{fs, path::PathBuf, sync::Arc};

use anyhow::Result;
use nanoid::nanoid;
use regex::Regex;
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

use crate::helpers::config;

use self::llm::Llm;

pub mod context;
pub mod llm;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AgentStatus {
    New,
    Processing,
    WaitsForInput,
    Done,
    Error,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum AgentResponse {
    Question {
        text: String,
    },
    Done {
        result: String,
    },
    ToolCall {
        name: String,
        input: serde_json::Value,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    role: Role,
    content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
enum Role {
    User,
    Assistant,
    System,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Agent {
    pub id: String,
    pub file_path: PathBuf,
    pub status: AgentStatus,
    pub conversation: Vec<Message>,
    pub result: Option<String>,
    llm: Llm,
}

fn strip_thinking(response: &str) -> String {
    // remove <thinking>...</thinking> blocks
    let re = Regex::new(r"(?s)<thinking>.*?</thinking>").unwrap();

    re.replace_all(response, "").trim().to_string()
}

impl Agent {
    pub async fn new(project_path: PathBuf, file_path: PathBuf, language: String) -> Result<Agent> {
        let content = fs::read_to_string(file_path.clone())?;
        let config = config(project_path)?;
        let llm = config.llm.clone();
        let system = context::initial_message(config, language, content).await?;

        let new_agent = Agent {
            id: nanoid!(10),
            conversation: vec![Message {
                role: Role::System,
                content: system,
            }],
            file_path,
            status: AgentStatus::Processing,
            result: None,
            llm,
        };

        Ok(new_agent)
    }

    pub fn add_message(&mut self, message: String) {
        self.conversation.push(Message {
            role: Role::User,
            content: message,
        });
    }

    pub async fn send(agent: Arc<RwLock<Agent>>) -> Result<()> {
        let (conversation, llm) = {
            let mut agent_write = agent.write().await;

            agent_write.status = AgentStatus::Processing;

            (agent_write.conversation.clone(), agent_write.llm.clone())
        };

        let raw_response = llm.call(&conversation).await?;
        let response = strip_thinking(&raw_response);
        let parsed: AgentResponse = serde_json::from_str(response.trim())?;

        {
            let mut agent_write = agent.write().await;

            agent_write.conversation.push(Message {
                role: Role::Assistant,
                content: raw_response,
            });

            match parsed {
                AgentResponse::Done { result } => {
                    agent_write.result = Some(result);
                    agent_write.status = AgentStatus::Done;
                }
                AgentResponse::Question { text } => {
                    tracing::info!("question from agent {}: {}", agent_write.id, text);

                    agent_write.status = AgentStatus::WaitsForInput;
                }
                AgentResponse::ToolCall { name, input } => {
                    // TODO: Call tool that LLM needs.
                }
            }
        }

        Ok(())
    }
}

use anyhow::Result;
use serde::{Deserialize, Serialize};

use crate::agent::Message;

mod anthropic;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Llm {
    Anthropic { api_key: String, model: String },
}

impl Llm {
    pub async fn call(&self, messages: &Vec<Message>) -> Result<String> {
        match self {
            Llm::Anthropic { api_key, model } => anthropic::call(api_key, model, messages).await,
        }
    }
}

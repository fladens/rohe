use anyhow::Result;
use serde::{Deserialize, Serialize};

use crate::agent::Message;

mod anthropic;
mod aws_bedrock;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Llm {
    Anthropic {
        api_key: String,
        model: String,
    },
    AwsBedrock {
        model: String,
        profile: Option<String>,
    },
}

impl Llm {
    pub async fn call(&self, messages: &Vec<Message>) -> Result<String> {
        match self {
            Llm::Anthropic { api_key, model } => anthropic::call(api_key, model, messages).await,
            Llm::AwsBedrock { model, profile } => {
                aws_bedrock::call(model, profile.clone(), messages).await
            }
        }
    }
}

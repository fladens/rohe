use anyhow::Result;
use reqwest::Client;
use serde::{Deserialize, Serialize};

use crate::agent::Message;

#[derive(Serialize)]
struct AnthropicRequest<'a> {
    model: &'a str,
    max_tokens: u32,
    messages: &'a Vec<Message>,
}

#[derive(Deserialize)]
struct AnthropicResponse {
    content: Vec<ContentBlock>,
}

#[derive(Deserialize)]
struct ContentBlock {
    #[serde(rename = "type")]
    block_type: String,
    text: Option<String>,
}

pub async fn call(api_key: &str, model: &str, messages: &Vec<Message>) -> Result<String> {
    let client = Client::new();

    let response = client
        .post("https://api.anthropic.com/v1/messages")
        .header("x-api-key", api_key)
        .header("anthropic-version", "2023-06-01")
        .header("content-type", "application/json")
        .json(&AnthropicRequest {
            model,
            max_tokens: 4096,
            messages,
        })
        .send()
        .await?
        .json::<AnthropicResponse>()
        .await?;

    // extract first text block
    let text = response
        .content
        .into_iter()
        .find(|b| b.block_type == "text")
        .and_then(|b| b.text)
        .ok_or_else(|| anyhow::format_err!("no text in response"))?;

    Ok(text)
}

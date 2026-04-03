use anyhow::Result;

use aws_sdk_bedrockruntime::{
    Client,
    types::{ContentBlock, ConversationRole, Message, SystemContentBlock},
};

use crate::agent::{Message as AgentMessage, Role};

fn role_to_aws_role(role: Role) -> Option<ConversationRole> {
    match role {
        Role::Assistant => Some(ConversationRole::Assistant),
        Role::User => Some(ConversationRole::User),
        Role::System => None,
    }
}

pub async fn call(
    model: &str,
    profile: Option<String>,
    messages: &Vec<AgentMessage>,
) -> Result<String> {
    let config = match profile {
        Some(profile) => {
            aws_config::defaults(aws_config::BehaviorVersion::latest())
                .profile_name(profile)
                .load()
                .await
        }
        None => aws_config::load_defaults(aws_config::BehaviorVersion::latest()).await,
    };

    let client = Client::new(&config);

    let system_ms = messages.iter().find(|m| m.role == Role::System).unwrap();

    let conversation: Vec<Message> = messages
        .iter()
        .filter_map(|m| {
            role_to_aws_role(m.role.clone()).map(|role| {
                Message::builder()
                    .role(role)
                    .content(ContentBlock::Text(m.content.clone()))
                    .build()
                    .expect("failed to build message")
            })
        })
        .collect();

    let response = client
        .converse()
        .model_id(model)
        .system(SystemContentBlock::Text(system_ms.content.clone()))
        .set_messages(Some(conversation))
        .send()
        .await?;

    // extract first text block
    let text = response
        .output()
        .ok_or_else(|| anyhow::format_err!("error getting output from bedrock"))?
        .as_message()
        .map_err(|e| anyhow::format_err!("error getting message from bedrock '{:?}'", e))?
        .content()
        .last()
        .ok_or_else(|| anyhow::format_err!("error getting last content from bedrock"))?
        .as_text()
        .map_err(|e| anyhow::format_err!("error getting message from bedrock '{:?}'", e))?;

    Ok(text.to_string())
}

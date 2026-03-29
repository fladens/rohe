use crate::ipc;
use anyhow::Result;

pub mod agent;
pub mod project;
pub mod server;
pub mod test;

pub async fn execute_command(command: ipc::Command) -> Result<()> {
    let response = ipc::send_command(command).await?;
    println!("{}", serde_json::to_string(&response)?);

    Ok(())
}

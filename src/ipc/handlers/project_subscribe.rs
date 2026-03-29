use crate::ipc::State;
use anyhow::Result;
use tokio::{io::AsyncWriteExt, net::tcp::OwnedWriteHalf, sync::broadcast};

pub async fn handle(state: State, project_id: String, mut writer: OwnedWriteHalf) -> Result<()> {
    let mut rx = {
        state
            .read()
            .await
            .projects
            .get(&project_id)
            .ok_or_else(|| anyhow::format_err!("project '{:?}' not found", project_id))?
            .read()
            .await
            .event_tx
            .subscribe()
    };

    loop {
        match rx.recv().await {
            Ok(event) => {
                let mut json = serde_json::to_string(&event)?;

                json.push('\n');
                writer.write_all(json.as_bytes()).await?;
            }
            Err(broadcast::error::RecvError::Closed) => break,
            Err(broadcast::error::RecvError::Lagged(_)) => {
                // client was too slow to read, some events were dropped
                tracing::warn!("subscriber lagged");
            }
        }
    }

    Ok(())
}

use crate::{
    helpers,
    ipc::{handle_connection, new_state},
};

use anyhow::Result;
use clap::Parser;
use std::{fs, process::Stdio, thread::sleep, time::Duration};
use tokio::net::TcpListener;
use tokio::signal::unix::{SignalKind, signal};
use tokio_util::sync::CancellationToken;

#[derive(Parser)]
pub struct Command {
    #[arg(short, long)]
    daemon: bool,
}

impl Command {
    pub async fn execute(&self) -> Result<()> {
        match self.daemon {
            true => {
                let log_path = helpers::cli_dir()?.join("server.log");
                let error_path = helpers::cli_dir()?.join("server_error.log");

                let log_file = std::fs::File::create(log_path)?;
                let error_file = std::fs::File::create(error_path)?;

                std::process::Command::new(std::env::current_exe()?)
                    .arg("server")
                    .arg("start")
                    .stdin(Stdio::null())
                    .stdout(log_file)
                    .stderr(error_file)
                    .spawn()?;

                let port = Command::get_port_from_file()?;
                tracing::info!("Server started on port {}", port);
            }
            false => Command::server_loop().await?,
        }

        Ok(())
    }

    fn get_port_from_file() -> Result<String> {
        let mut count = 0;
        let port_file = helpers::cli_dir()?.join("port.txt");

        loop {
            if count > 5 {
                anyhow::bail!("No port file found after 5 seconds");
            }

            if fs::exists(&port_file)? {
                let port = fs::read_to_string(&port_file)?;

                return Ok(port);
            }

            count += 1;
            sleep(Duration::new(1, 0))
        }
    }

    async fn server_loop() -> Result<()> {
        let mut sigint = signal(SignalKind::interrupt())?; // Ctrl+C
        let mut sigterm = signal(SignalKind::terminate())?; // kill

        let token = CancellationToken::new();
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();

        let port = listener.local_addr()?.port();

        let port_file = helpers::cli_dir()?.join("port.txt");
        tokio::fs::write(port_file, port.to_string()).await?;

        tracing::info!("Server started on port {}", port);

        let state = new_state().await;

        loop {
            tokio::select! {
                _ = sigint.recv() => break,
                _ = sigterm.recv() => break,
                _ = token.cancelled() => break,
                Ok((socket, _)) = listener.accept() => {
                    let token = token.clone();
                    let state = state.clone();

                    tokio::spawn(async move {
                        if let Err(e) = handle_connection(socket, token, state).await {
                            eprintln!("connection error: {}", e);
                        }
                    });
                }
            }
        }

        let port_file = helpers::cli_dir()?.join("port.txt");
        tokio::fs::remove_file(port_file).await?;

        Ok(())
    }
}

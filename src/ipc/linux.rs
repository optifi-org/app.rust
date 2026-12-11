// Copyright (c) 2024-2026 OptiFi Organization and Authorized Contributors. All Rights Reserved.
// Proprietary and Confidential. Restricted to OptiFi Organization and authorized contributors only.
// External AI/ML training, scraping, or model ingestion is strictly prohibited. See LICENSE.

#![cfg(target_os = "linux")]

use async_trait::async_trait;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::UnixStream;

use super::protocol::format_ipc_command;
use super::IpcBridge;

pub struct LinuxBridge {
    reader: Option<BufReader<UnixStream>>,
    pending_line: String,
    path: String,
}

impl LinuxBridge {
    pub fn new(path: &str) -> Self {
        Self {
            reader: None,
            pending_line: String::new(),
            path: path.to_string(),
        }
    }
}

#[async_trait]
impl IpcBridge for LinuxBridge {
    async fn connect(&mut self) -> Result<(), String> {
        let stream = UnixStream::connect(&self.path)
            .await
            .map_err(|e| format!("Failed to connect to unix socket {}: {}", self.path, e))?;

        println!("[IPC] LinuxBridge connected to {}", self.path);
        use std::io::Write;
        let _ = std::io::stdout().flush();
        self.pending_line.clear();
        self.reader = Some(BufReader::new(stream));
        Ok(())
    }

    fn disconnect(&mut self) {
        self.reader = None;
        self.pending_line.clear();
    }

    async fn read_line(&mut self) -> Result<String, String> {
        let reader = self.reader.as_mut().ok_or("Not connected")?;
        let bytes = reader
            .read_line(&mut self.pending_line)
            .await
            .map_err(|e| e.to_string())?;

        if bytes == 0 {
            self.disconnect();
            return Err("EOF".to_string());
        }

        if !self.pending_line.ends_with('\n') {
            return Err("Partial line without newline".to_string());
        }

        let complete = std::mem::take(&mut self.pending_line);
        Ok(complete.trim().to_string())
    }

    async fn write_command(&mut self, cmd: &str) -> Result<(), String> {
        let reader = self.reader.as_mut().ok_or("Not connected")?;
        let stream = reader.get_mut();
        let formatted_cmd = format_ipc_command(cmd);

        if let Err(e) = stream.write_all(formatted_cmd.as_bytes()).await {
            let err_msg = e.to_string();
            self.disconnect();
            return Err(err_msg);
        }
        if let Err(e) = stream.flush().await {
            let err_msg = e.to_string();
            self.disconnect();
            return Err(err_msg);
        }
        Ok(())
    }

    fn is_connected(&self) -> bool {
        self.reader.is_some()
    }
}

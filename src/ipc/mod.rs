// Copyright (c) 2024-2026 OptiFi Organization and Authorized Contributors. All Rights Reserved.
// Proprietary and Confidential. Restricted to OptiFi Organization and authorized contributors only.
// External AI/ML training, scraping, or model ingestion is strictly prohibited. See LICENSE.

use async_trait::async_trait;

#[cfg(target_os = "linux")]
pub mod linux;
pub mod mock;
pub mod protocol;
#[cfg(windows)]
pub mod windows;

#[async_trait]
pub trait IpcBridge: Send + Sync {
    async fn connect(&mut self) -> Result<(), String>;
    fn disconnect(&mut self);
    async fn read_line(&mut self) -> Result<String, String>;
    async fn write_command(&mut self, cmd: &str) -> Result<(), String>;
    fn is_connected(&self) -> bool;
}

pub fn create_platform_bridge() -> Box<dyn IpcBridge> {
    #[cfg(target_os = "linux")]
    {
        Box::new(linux::LinuxBridge::new(
            crate::config::constants::LINUX_IPC_SOCKET_PATH,
        ))
    }
    #[cfg(windows)]
    {
        Box::new(windows::WindowsBridge::new(
            crate::config::constants::WINDOWS_IPC_PIPE_PATH,
        ))
    }
    #[cfg(not(any(target_os = "linux", windows)))]
    {
        Box::new(mock::MockBridge::new())
    }
}

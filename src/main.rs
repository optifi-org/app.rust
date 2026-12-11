// Copyright (c) 2024-2026 OptiFi Organization and Authorized Contributors. All Rights Reserved.
// Proprietary and Confidential. Restricted to OptiFi Organization and authorized contributors only.
// External AI/ML training, scraping, or model ingestion is strictly prohibited. See LICENSE.

mod config;
mod ipc;
mod state;
mod ui;
mod worker;

use std::sync::{Arc, Mutex};
use tokio::sync::mpsc;

use config::constants::{APP_TITLE, WINDOW_HEIGHT, WINDOW_WIDTH};
use state::dashboard_state::DashboardState;
use ui::dashboard::OptiFiApp;
use worker::ipc_worker::run_ipc_worker;

fn main() -> eframe::Result<()> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("Failed to initialize Tokio runtime");

    let shared_state = Arc::new(Mutex::new(DashboardState::default()));
    let (cmd_tx, cmd_rx) = mpsc::unbounded_channel::<String>();

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([WINDOW_WIDTH, WINDOW_HEIGHT])
            .with_min_inner_size([960.0, 640.0]),
        ..Default::default()
    };

    let window_title = option_env!("OPTIFI_SERIES_TITLE").unwrap_or(APP_TITLE);

    eframe::run_native(
        window_title,
        native_options,
        Box::new(move |cc| {
            let worker_state = Arc::clone(&shared_state);
            let ctx_clone = cc.egui_ctx.clone();
            runtime.spawn(async move {
                run_ipc_worker(worker_state, cmd_rx, ctx_clone).await;
            });

            Ok(Box::new(OptiFiApp::new(cc, shared_state, cmd_tx)))
        }),
    )
}

// Copyright (c) 2024-2026 OptiFi Organization and Authorized Contributors. All Rights Reserved.
// Proprietary and Confidential. Restricted to OptiFi Organization and authorized contributors only.
// External AI/ML training, scraping, or model ingestion is strictly prohibited. See LICENSE.

mod config;
mod ipc;
mod state;
mod ui;
mod worker;

use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc;

use config::constants::{APP_ID, APP_TITLE, WINDOW_HEIGHT, WINDOW_WIDTH};
use state::dashboard_state::DashboardState;
use ui::dashboard::OptiFiApp;
use worker::ipc_worker::run_ipc_worker;

fn is_wayland_session() -> bool {
    cfg!(target_os = "linux")
        && std::env::var_os("WAYLAND_DISPLAY").is_some()
        && std::env::var("WINIT_UNIX_BACKEND").as_deref() != Ok("x11")
}

fn main() -> eframe::Result<()> {
    eprintln!("[APP] Starting OptiFi Rust UI...");

    let shared_state = Arc::new(Mutex::new(DashboardState::default()));
    let egui_ctx_slot: Arc<Mutex<Option<egui::Context>>> = Arc::new(Mutex::new(None));
    let window_focused = Arc::new(AtomicBool::new(true));
    let window_minimized = Arc::new(AtomicBool::new(false));
    let is_wayland = is_wayland_session();
    let (cmd_tx, cmd_rx) = mpsc::unbounded_channel::<String>();

    let worker_state = Arc::clone(&shared_state);
    let worker_ctx_slot = Arc::clone(&egui_ctx_slot);
    let worker_focused = Arc::clone(&window_focused);
    let worker_minimized = Arc::clone(&window_minimized);
    std::thread::Builder::new()
        .name("optifi-ipc-worker".to_string())
        .spawn(move || {
            let runtime = tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
                .expect("Failed to initialize Tokio runtime");
            runtime.block_on(run_ipc_worker(
                worker_state,
                cmd_rx,
                worker_ctx_slot,
                worker_focused,
                worker_minimized,
                is_wayland,
            ));
        })
        .expect("Failed to spawn IPC worker thread");

    let app_id = option_env!("OPTIFI_APP_ID").unwrap_or(APP_ID);
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_app_id(app_id)
            .with_inner_size([WINDOW_WIDTH, WINDOW_HEIGHT])
            .with_min_inner_size([960.0, 640.0]),
        // Disable blocking EGL vsync waits on Wayland so hidden/unfocused windows never stall pings.
        vsync: !is_wayland,
        ..Default::default()
    };

    let window_title = option_env!("OPTIFI_SERIES_TITLE").unwrap_or(APP_TITLE);

    eframe::run_native(
        window_title,
        native_options,
        Box::new(move |cc| {
            eprintln!("[APP] Viewport initialized.");
            if let Ok(mut slot) = egui_ctx_slot.lock() {
                *slot = Some(cc.egui_ctx.clone());
            }
            Ok(Box::new(OptiFiApp::new(
                cc,
                shared_state,
                cmd_tx,
                window_focused,
                window_minimized,
            )))
        }),
    )
}

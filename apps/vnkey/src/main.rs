#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
#![forbid(unsafe_code)]

mod config;
mod gui;
mod icon;
mod state;
mod tray;

use std::{
    sync::{mpsc, Arc},
    thread,
    time::Duration,
};

use anyhow::{anyhow, Result};
use vnkey_platform::{default_backend, foreground_app, send_output, KeyAction, KeyboardBackend};

use crate::{
    config::ConfigFiles,
    gui::SettingsWindow,
    state::{decide, AppState, Composer},
    tray::Event,
};

fn main() {
    if let Err(error) = run() {
        eprintln!("{error:#}");
        rfd::MessageDialog::new()
            .set_title("VnKeyHT")
            .set_level(rfd::MessageLevel::Error)
            .set_description(format!("{error:#}"))
            .show();
    }
}

fn run() -> Result<()> {
    let files = ConfigFiles::discover()?;
    #[cfg(windows)]
    let guard = vnkey_platform::InstanceGuard::acquire()?;
    #[cfg(not(windows))]
    let guard = files.instance_lock()?;
    let Some(_instance) = guard else {
        vnkey_platform::activate_existing_instance();
        return Ok(());
    };

    let state = Arc::new(AppState::new(files.load_config()?, files.load_macros()?));
    let start_hidden = std::env::args_os().any(|arg| arg == "--tray");
    const ICON_SIZE: u32 = 64;
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([760.0, 520.0])
            .with_min_inner_size([640.0, 420.0])
            .with_icon(egui::IconData {
                rgba: icon::mode_icon_rgba(true, ICON_SIZE),
                width: ICON_SIZE,
                height: ICON_SIZE,
            }),
        ..Default::default()
    };
    eframe::run_native(
        "VnKeyHT",
        options,
        Box::new(move |cc| {
            let (sender, receiver) = mpsc::channel();
            let window = SettingsWindow::new(
                cc,
                Arc::clone(&state),
                files,
                &sender,
                receiver,
                start_hidden,
            )?;
            start_hook(Arc::clone(&state), sender, cc.egui_ctx.clone())?;
            start_foreground_monitor(state)?;
            Ok(Box::new(window))
        }),
    )
    .map_err(|error| anyhow!("Không mở được VnKeyHT: {error}"))
}

fn start_hook(state: Arc<AppState>, sender: mpsc::Sender<Event>, ctx: egui::Context) -> Result<()> {
    let mut composer = Composer::new(&state);
    thread::Builder::new().name("vnkey-hook".into()).spawn(move || {
        let backend = default_backend();
        #[cfg(windows)]
        let backend = backend.with_ctrl_shift_hotkey();
        let changes = sender.clone();
        let repaint = ctx.clone();
        let result = backend.run(Box::new(move |key| {
            let decision = decide(&state, &mut composer, key);
            if decision.mode_changed || decision.mode_toggled {
                Event::ModeChanged {
                    toggled: decision.mode_toggled,
                }
                .send(&changes, &repaint);
            }
            if let Some(output) = decision.output {
                match send_output(output.backspaces, &output.insert) {
                    Ok(()) => {
                        state.count(decision.word);
                        return KeyAction::Swallow;
                    }
                    Err(error) => {
                        composer.reset();
                        // A partial batch may already have modified the target. Do not
                        // compound the edit by inserting the original key on top of it.
                        if matches!(error, vnkey_platform::PlatformError::PartialOutput { sent, .. } if sent > 0) {
                            return KeyAction::Swallow;
                        }
                        return KeyAction::Pass;
                    }
                }
            }
            state.count(decision.word);
            KeyAction::Pass
        }));
        if let Err(error) = result {
            Event::HookError(format!("Không bật được bộ gõ hệ thống: {error}")).send(&sender, &ctx);
        }
    })?;
    Ok(())
}

fn start_foreground_monitor(state: Arc<AppState>) -> Result<()> {
    thread::Builder::new()
        .name("vnkey-foreground".into())
        .spawn(move || {
            let mut last = None;
            loop {
                let current = foreground_app();
                if current != last {
                    if let Some(app) = &current {
                        state.record_foreground(app);
                    }
                    last = current;
                }
                thread::sleep(Duration::from_millis(150));
            }
        })?;
    Ok(())
}

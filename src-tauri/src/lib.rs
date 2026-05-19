//! Velterm — Lightweight native-rendered SSH terminal
//!
//! Architecture:
//! - terminal/: alacritty_terminal wrapper with damage tracking, selection, scrollback
//! - ssh/: russh SSH client (session, auth, channel, known_hosts)
//! - renderer/: Native RGBA framebuffer rendering with font atlas
//! - input/: Key/mouse translation to terminal escape sequences
//! - commands/: Tauri IPC command handlers
//! - platform/: Clipboard and mobile-specific code
//!
//! NO xterm.js. NO JS terminal emulation. Frontend only paints RGBA frames.

pub mod terminal;
pub mod ssh;
pub mod renderer;
pub mod input;
pub mod commands;
pub mod platform;

use std::sync::Arc;
use parking_lot::Mutex;
use tauri::Manager;

/// Global application state
pub struct VeltermState {
    pub terminal: Arc<Mutex<Option<terminal::Terminal>>>,
    pub ssh_session: Arc<Mutex<Option<ssh::Session>>>,
    pub session_counter: Arc<Mutex<u64>>,
}

impl Default for VeltermState {
    fn default() -> Self {
        Self {
            terminal: Arc::new(Mutex::new(None)),
            ssh_session: Arc::new(Mutex::new(None)),
            session_counter: Arc::new(Mutex::new(0)),
        }
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    env_logger::Builder::from_env(
        env_logger::Env::default().default_filter_or("info")
    ).init();
    
    log::info!("Starting velterm v{}", env!("CARGO_PKG_VERSION"));
    
    tauri::Builder::default()
        .manage(VeltermState::default())
        .setup(|app| {
            log::info!("Velterm setup complete");
            
            // Create scratch buffer for cell metrics query
            let dims = terminal::Dimensions {
                cell_width: 8.0,
                cell_height: 17.0,
            };
            app.manage(dims);
            
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::ssh::ssh_connect,
            commands::ssh::ssh_disconnect,
            commands::input::input_key,
            commands::input::input_text,
            commands::input::input_mouse,
            commands::input::input_scroll,
            commands::input::input_paste,
            commands::selection::copy_selection,
            commands::resize::resize_terminal,
            commands::host::host_info,
            commands::host::get_cell_metrics,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
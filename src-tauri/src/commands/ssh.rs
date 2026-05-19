//! SSH commands for Tauri

use tauri::State;
use crate::VeltermState;
use crate::ssh::{Session, SshConfig, AuthMethod};

/// Connect to SSH server
#[tauri::command]
pub async fn ssh_connect(
    state: State<'_, VeltermState>,
    host: String,
    port: u16,
    user: String,
    auth_method: String,
    password: Option<String>,
) -> Result<String, String> {
    log::info!("SSH connect: {}@{}:{}", user, host, port);

    let auth = if let Some(pw) = password {
        AuthMethod::Password(pw)
    } else {
        AuthMethod::None
    };

    let config = SshConfig {
        host,
        port,
        user,
        auth,
        ..Default::default()
    };

    let mut session = Session::new(config);
    session.connect().await.map_err(|e| e.to_string())?;

    let session_id = format!("ssh-{}", rand_id());
    *state.ssh_session.lock() = Some(session);

    Ok(session_id)
}

/// Disconnect from SSH server
#[tauri::command]
pub async fn ssh_disconnect(state: State<'_, VeltermState>) -> Result<(), String> {
    log::info!("SSH disconnect");

    if let Some(mut session) = state.ssh_session.lock().take() {
        session.disconnect().await.map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Execute command on SSH session
#[tauri::command]
pub async fn ssh_execute(
    state: State<'_, VeltermState>,
    command: String,
) -> Result<String, String> {
    log::info!("SSH execute: {}", command);

    let mut session_guard = state.ssh_session.lock();
    let session = session_guard.as_mut().ok_or("Not connected")?;

    let mut channel = session.execute(&command).await.map_err(|e| e.to_string())?;

    // Read output (simple implementation)
    let mut output = Vec::new();
    loop {
        match channel.read().await {
            Ok(data) => {
                output.extend(data);
                if data.is_empty() {
                    break;
                }
            }
            Err(_) => break,
        }
    }

    Ok(String::from_utf8_lossy(&output).to_string())
}

/// Simple random ID generator
fn rand_id() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    format!("{:x}", now)
}
//! SSH module using russh
//!
//! Provides SSH client functionality:
//! - Session management and connection handling
//! - Authentication (password, public key)
//! - Channel management for shell/pty
//! - Known hosts tracking

pub mod session;
pub mod auth;
pub mod channel;
pub mod known_hosts;

use std::sync::Arc;
use parking_lot::Mutex;
use thiserror::Error;

pub use session::Session;
pub use auth::{AuthMethod, AuthError};
pub use channel::{Channel, ChannelId};
pub use known_hosts::{KnownHosts, HostKey};

/// SSH-related errors
#[derive(Debug, Error)]
pub enum SshError {
    #[error("Connection failed: {0}")]
    ConnectionFailed(String),

    #[error("Authentication failed: {0}")]
    AuthenticationFailed(String),

    #[error("Channel error: {0}")]
    ChannelError(String),

    #[error("Host key verification failed: {0}")]
    HostKeyVerificationFailed(String),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("Session not connected")]
    NotConnected,
}

/// SSH configuration
#[derive(Debug, Clone)]
pub struct SshConfig {
    pub host: String,
    pub port: u16,
    pub user: String,
    pub auth: AuthMethod,
    pub keepalive_interval_secs: u64,
    pub connection_timeout_secs: u64,
}

impl Default for SshConfig {
    fn default() -> Self {
        Self {
            host: "localhost".to_string(),
            port: 22,
            user: String::new(),
            auth: AuthMethod::None,
            keepalive_interval_secs: 60,
            connection_timeout_secs: 30,
        }
    }
}
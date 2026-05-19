//! SSH session management

use std::sync::Arc;
use parking_lot::Mutex;
use russh::*;
use russh_keys::*;
use tokio::sync::mpsc;

use super::{SshConfig, SshError, Channel, ChannelId, AuthMethod};
use super::auth::Authenticator;
use super::channel::ChannelManager;

/// SSH session state
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionState {
    Disconnected,
    Connecting,
    Authenticating,
    Connected,
    Disconnecting,
}

/// Main SSH session wrapper
pub struct Session {
    config: SshConfig,
    state: SessionState,
    session: Option<client::Handle>,
    auth: Arc<Mutex<Option<Authenticator>>>,
    channels: Arc<Mutex<ChannelManager>>,
    known_hosts: Arc<Mutex<super::known_hosts::KnownHosts>>,
}

impl Session {
    /// Create new SSH session
    pub fn new(config: SshConfig) -> Self {
        Self {
            config,
            state: SessionState::Disconnected,
            session: None,
            auth: Arc::new(Mutex::new(None)),
            channels: Arc::new(Mutex::new(ChannelManager::new())),
            known_hosts: Arc::new(Mutex::new(super::known_hosts::KnownHosts::new())),
        }
    }

    /// Connect to SSH server
    pub async fn connect(&mut self) -> Result<(), SshError> {
        self.state = SessionState::Connecting;

        let config = client::Config {
            connection_timeout: Some(std::time::Duration::from_secs(
                self.config.connection_timeout_secs,
            )),
            keepalive_interval: Some(std::time::Duration::from_secs(
                self.config.keepalive_interval_secs,
            )),
            keepalive_max: 3,
            ..Default::default()
        };

        let authenticator = Authenticator::new(self.config.auth.clone());
        *self.auth.lock() = Some(authenticator.clone());

        let handle = tokio::task::spawn_blocking(move || {
            // This is a placeholder - russh client connection requires async runtime
            // In real implementation, this would use tokio::net::TcpStream::connect
            // with russh client handshake
            Err(SshError::ConnectionFailed("Async connection not yet implemented".to_string()))
        }).await.map_err(|e| SshError::ConnectionFailed(e.to_string()))??;

        self.state = SessionState::Connected;
        Ok(())
    }

    /// Disconnect from SSH server
    pub async fn disconnect(&mut self) -> Result<(), SshError> {
        self.state = SessionState::Disconnecting;

        if let Some(session) = self.session.take() {
            session
                .disconnect(Disconnect::ByApplication, "User disconnect", "en")
                .await
                .map_err(|e| SshError::ConnectionFailed(e.to_string()))?;
        }

        self.channels.lock().clear();
        self.state = SessionState::Disconnected;
        Ok(())
    }

    /// Open a new channel (shell or exec)
    pub async fn open_channel(&mut self) -> Result<Channel, SshError> {
        let session = self.session.as_ref().ok_or(SshError::NotConnected)?;

        let (channel_id, mut channel) = session
            .channel_open_session()
            .await
            .map_err(|e| SshError::ChannelError(e.to_string()))?;

        // Request PTY for interactive shell
        channel
            .request_pty(
                false,
                "xterm-256color",
                80,
                24,
                0,
                0,
                &[],
            )
            .await
            .map_err(|e| SshError::ChannelError(e.to_string()))?;

        // Request shell
        channel.request_shell(false).await.map_err(|e| SshError::ChannelError(e.to_string()))?;

        let ch = Channel {
            id: ChannelId(channel_id),
            read_rx: None, // Would be set up with async channel
            write_tx: None,
        };

        self.channels.lock().add(ChannelId(channel_id), ch.clone());
        Ok(ch)
    }

    /// Execute a command on the remote host
    pub async fn execute(&mut self, command: &str) -> Result<Channel, SshError> {
        let session = self.session.as_ref().ok_or(SshError::NotConnected)?;

        let (channel_id, mut channel) = session
            .channel_open_session()
            .await
            .map_err(|e| SshError::ChannelError(e.to_string()))?;

        channel
            .request_exec(false, command)
            .await
            .map_err(|e| SshError::ChannelError(e.to_string()))?;

        let ch = Channel {
            id: ChannelId(channel_id),
            read_rx: None,
            write_tx: None,
        };

        self.channels.lock().add(ChannelId(channel_id), ch.clone());
        Ok(ch)
    }

    /// Check if session is connected
    pub fn is_connected(&self) -> bool {
        self.state == SessionState::Connected
    }

    /// Get session state
    pub fn state(&self) -> SessionState {
        self.state
    }

    /// Get configuration
    pub fn config(&self) -> &SshConfig {
        &self.config
    }

    /// Get number of open channels
    pub fn channel_count(&self) -> usize {
        self.channels.lock().len()
    }
}

impl Default for Session {
    fn default() -> Self {
        Self::new(SshConfig::default())
    }
}

/// Disconnect reason
#[derive(Debug, Clone, Copy)]
pub enum Disconnect {
    HostNotAllowed = 1,
    ServiceNotAllowed = 2,
    KeyExchangeFailed = 3,
    MACError = 4,
    CompressionError = 5,
    ServiceNotAvailable = 6,
    KeyExchangeFailed2 = 7,
    KeyExchangeFailed3 = 9,
    IdentifierMismatch = 10,
    Deferred = 11,
    ByApplication = 12,
}
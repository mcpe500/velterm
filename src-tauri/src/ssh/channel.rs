//! SSH channel management

use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::Mutex;
use tokio::sync::mpsc;

/// Channel identifier (wraps russh ChannelId)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ChannelId(pub u32);

impl Default for ChannelId {
    fn default() -> Self {
        Self(0)
    }
}

/// SSH channel wrapper
#[derive(Debug, Clone)]
pub struct Channel {
    pub id: ChannelId,
    /// Receiver for channel data (optional in simple implementation)
    pub read_rx: Option<mpsc::Receiver<Result<Vec<u8>, super::SshError>>>,
    /// Sender for writing to channel
    pub write_tx: Option<Arc<Mutex<Option<mpsc::Sender<Vec<u8>>>>>>,
}

impl Channel {
    /// Check if channel is still open
    pub fn is_open(&self) -> bool {
        self.write_tx.as_ref().map_or(false, |tx| tx.lock().is_some())
    }

    /// Write data to channel
    pub async fn write(&mut self, data: Vec<u8>) -> Result<(), super::SshError> {
        if let Some(ref tx) = self.write_tx {
            if let Some(sender) = tx.lock().as_ref() {
                sender.send(data).await.map_err(|e| super::SshError::ChannelError(e.to_string()))?;
            }
        }
        Ok(())
    }

    /// Read data from channel
    pub async fn read(&mut self) -> Result<Vec<u8>, super::SshError> {
        if let Some(ref mut rx) = self.read_rx {
            rx.recv()
                .await
                .ok_or(super::SshError::ChannelError("Channel closed".to_string()))?
        } else {
            Err(super::SshError::ChannelError("No read channel configured".to_string()))
        }
    }

    /// Request PTY on channel
    pub async fn request_pty(
        &mut self,
        want_reply: bool,
        term: &str,
        width: u32,
        height: u32,
        pixel_width: u32,
        pixel_height: u32,
        modes: &[(u8, u32)],
    ) -> Result<(), super::SshError> {
        // In real implementation, would send PTY request through russh channel
        log::info!("PTY request: {} {}x{} {}x{}", term, width, height, pixel_width, pixel_height);
        Ok(())
    }

    /// Request shell on channel
    pub async fn request_shell(&mut self, want_reply: bool) -> Result<(), super::SshError> {
        log::info!("Shell request");
        Ok(())
    }

    /// Resize PTY
    pub async fn resize_pty(
        &mut self,
        width: u32,
        height: u32,
        pixel_width: u32,
        pixel_height: u32,
    ) -> Result<(), super::SshError> {
        log::info!("PTY resize: {}x{}", width, height);
        Ok(())
    }

    /// Close the channel
    pub async fn close(&mut self) -> Result<(), super::SshError> {
        // Signal EOF then close
        if let Some(ref tx) = self.write_tx {
            if let Some(sender) = tx.lock().take() {
                // Drop sender to signal EOF
                drop(sender);
            }
        }
        self.read_rx = None;
        Ok(())
    }
}

/// Channel manager for tracking open channels
pub struct ChannelManager {
    channels: HashMap<ChannelId, Channel>,
    next_id: u32,
}

impl ChannelManager {
    /// Create new channel manager
    pub fn new() -> Self {
        Self {
            channels: HashMap::new(),
            next_id: 1,
        }
    }

    /// Add a new channel
    pub fn add(&mut self, id: ChannelId, channel: Channel) {
        self.channels.insert(id, channel);
    }

    /// Get channel by ID
    pub fn get(&self, id: ChannelId) -> Option<&Channel> {
        self.channels.get(&id)
    }

    /// Get mutable channel by ID
    pub fn get_mut(&mut self, id: ChannelId) -> Option<&mut Channel> {
        self.channels.get_mut(&id)
    }

    /// Remove channel by ID
    pub fn remove(&mut self, id: ChannelId) -> Option<Channel> {
        self.channels.remove(&id)
    }

    /// Clear all channels
    pub fn clear(&mut self) {
        self.channels.clear();
    }

    /// Get number of channels
    pub fn len(&self) -> usize {
        self.channels.len()
    }

    /// Check if empty
    pub fn is_empty(&self) -> bool {
        self.channels.is_empty()
    }

    /// Allocate new channel ID
    pub fn allocate_id(&mut self) -> ChannelId {
        let id = ChannelId(self.next_id);
        self.next_id += 1;
        id
    }

    /// Get all channel IDs
    pub fn ids(&self) -> Vec<ChannelId> {
        self.channels.keys().copied().collect()
    }
}

impl Default for ChannelManager {
    fn default() -> Self {
        Self::new()
    }
}
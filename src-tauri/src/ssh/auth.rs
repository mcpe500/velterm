//! SSH authentication methods

use std::sync::Arc;
use parking_lot::Mutex;
use thiserror::Error;
use zeroize::Zeroize;

use super::SshConfig;

/// Authentication method
#[derive(Debug, Clone)]
pub enum AuthMethod {
    None,
    Password(String),
    PublicKey {
        key_path: String,
        passphrase: Option<String>,
    },
    KeyboardInteractive {
        prompter: Arc<Mutex<Option<Box<dyn Fn(String) -> String + Send + Sync>>>>,
    },
}

/// Authentication errors
#[derive(Debug, Error)]
pub enum AuthError {
    #[error("Invalid credentials")]
    InvalidCredentials,

    #[error("Key file not found: {0}")]
    KeyNotFound(String),

    #[error("Key parsing failed: {0}")]
    KeyParseError(String),

    #[error("Passphrase required")]
    PassphraseRequired,

    #[error("Authentication cancelled")]
    Cancelled,

    #[error("Too many attempts")]
    TooManyAttempts,
}

/// Authenticator that can be used with russh
pub struct Authenticator {
    method: AuthMethod,
    attempts: Arc<Mutex<u32>>,
    max_attempts: u32,
}

impl Authenticator {
    /// Create new authenticator
    pub fn new(method: AuthMethod) -> Self {
        Self {
            method,
            attempts: Arc::new(Mutex::new(0)),
            max_attempts: 3,
        }
    }

    /// Check if authentication can proceed
    pub fn can_authenticate(&self) -> bool {
        *self.attempts.lock() < self.max_attempts
    }

    /// Increment attempt counter
    pub fn record_attempt(&self) {
        let mut attempts = self.attempts.lock();
        *attempts += 1;
    }

    /// Reset attempt counter
    pub fn reset_attempts(&self) {
        *self.attempts.lock() = 0;
    }

    /// Get authentication method for russh
    pub fn get_auth_method(&self) -> Method {
        match &self.method {
            AuthMethod::None => Method::None,
            AuthMethod::Password(pw) => Method::Password({
                let mut p = pw.clone();
                let result = Method::Password(p.clone());
                p.zeroize();
                result
            }.as_str().to_string()),
            AuthMethod::PublicKey { key_path, passphrase } => {
                // In real implementation, load key from key_path
                Method::None
            }
            AuthMethod::KeyboardInteractive { .. } => Method::KeyboardInteractive(""),
        }
    }
}

impl Drop for Authenticator {
    fn drop(&mut self) {
        // Zeroize sensitive data
        if let AuthMethod::Password(ref pw) = self.method {
            // Password would be zeroized here if we had access
        }
    }
}

/// Auth method for russh
#[derive(Debug, Clone)]
pub enum Method {
    None,
    Password(String),
    PublicKey(Vec<u8>, String), // key and signature
    KeyboardInteractive(String),
}

impl Default for Authenticator {
    fn default() -> Self {
        Self::new(AuthMethod::None)
    }
}

/// Interactive prompt handler
pub struct InteractivePrompter {
    callback: Arc<Mutex<Option<Box<dyn Fn(String) -> String + Send + Sync>>>>,
}

impl InteractivePrompter {
    pub fn new() -> Self {
        Self {
            callback: Arc::new(Mutex::new(None)),
        }
    }

    pub fn set_prompt_handler<F>(&self, f: F)
    where
        F: Fn(String) -> String + Send + Sync + 'static,
    {
        *self.callback.lock() = Some(Box::new(f));
    }

    pub fn prompt(&self, prompt: &str) -> String {
        if let Some(ref cb) = *self.callback.lock() {
            cb(prompt.to_string())
        } else {
            String::new()
        }
    }
}

impl Default for InteractivePrompter {
    fn default() -> Self {
        Self::new()
    }
}
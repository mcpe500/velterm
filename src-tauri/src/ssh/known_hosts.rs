//! Known hosts management
//!
//! Handles SSH known_hosts file parsing and verification

use std::collections::HashMap;
use std::path::Path;
use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
use thiserror::Error;

/// Host key algorithm
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum HostKeyAlgorithm {
    EcdsaSha256Nistp256,
    EcdsaSha256Nistp384,
    EcdsaSha256Nistp521,
    Ed25519,
    Ed25519Sk,
    EcdsaSk,
    EcdsaSkNistp256,
    EcdsaSkNistp384,
    EcdsaSkNistp521,
    RsaSha256,
    RsaSha512,
    DsaSha1,
    RsaSha1,
}

/// Known host entry
#[derive(Debug, Clone)]
pub struct HostKey {
    pub algorithm: HostKeyAlgorithm,
    /// The raw key data (algorithm-specific)
    pub key_data: Vec<u8>,
    /// Optional comment (usually hostname)
    pub comment: Option<String>,
}

/// Known hosts error
#[derive(Debug, Error)]
pub enum KnownHostsError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Invalid line at {line}: {reason}")]
    InvalidLine { line: usize, reason: String },

    #[error("Key not found")]
    KeyNotFound,

    #[error("Host key mismatch")]
    KeyMismatch,
}

/// Known hosts database
#[derive(Debug, Clone, Default)]
pub struct KnownHosts {
    entries: HashMap<HostKeyLookup, HostKey>,
    /// Default known_hosts path
    default_path: Option<String>,
}

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
struct HostKeyLookup {
    host: String,
    port: Option<u16>,
    algorithm: HostKeyAlgorithm,
}

impl KnownHosts {
    /// Create new empty known hosts
    pub fn new() -> Self {
        Self {
            entries: HashMap::new(),
            default_path: None,
        }
    }

    /// Load known hosts from file
    pub fn load<P: AsRef<Path>>(path: P) -> Result<Self, KnownHostsError> {
        let path = path.as_ref();
        let content = std::fs::read_to_string(path)?;
        let mut hosts = Self::new();
        hosts.default_path = Some(path.to_string_lossy().to_string());
        hosts.parse(&content)?;
        Ok(hosts)
    }

    /// Parse known hosts content
    fn parse(&mut self, content: &str) -> Result<(), KnownHostsError> {
        for (line_num, line) in content.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }

            if let Some((lookup, key)) = Self::parse_line(line)? {
                self.entries.insert(lookup, key);
            }
        }
        Ok(())
    }

    /// Parse single known hosts line
    fn parse_line(line: &str) -> Result<Option<(HostKeyLookup, HostKey)>, KnownHostsError> {
        // Format: [_marker][host][,port] keytype base64_key [comment]
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 2 {
            return Err(KnownHostsError::InvalidLine {
                line: 0,
                reason: "Not enough parts".to_string(),
            });
        }

        let host_part = parts[0];
        let key_type_str = parts[1];
        let key_data = parts.get(2).map(|s| *s).unwrap_or("");
        let comment = parts.get(3).map(|s| (*s).to_string());

        // Parse host part (can contain markers like @cert-authority, @revoked)
        let (host, port) = Self::parse_host_part(host_part);

        // Parse key type to algorithm
        let algorithm = match key_type_str {
            "ecdsa-sha2-nistp256" => HostKeyAlgorithm::EcdsaSha256Nistp256,
            "ecdsa-sha2-nistp384" => HostKeyAlgorithm::EcdsaSha256Nistp384,
            "ecdsa-sha2-nistp521" => HostKeyAlgorithm::EcdsaSha256Nistp521,
            "ssh-ed25519" => HostKeyAlgorithm::Ed25519,
            "ssh-ed25519-sk" => HostKeyAlgorithm::Ed25519Sk,
            "ecdsa-sk" => HostKeyAlgorithm::EcdsaSk,
            "ecdsa-sk-nistp256" => HostKeyAlgorithm::EcdsaSkNistp256,
            "ecdsa-sk-nistp384" => HostKeyAlgorithm::EcdsaSkNistp384,
            "ecdsa-sk-nistp521" => HostKeyAlgorithm::EcdsaSkNistp521,
            "ssh-rsa" => HostKeyAlgorithm::RsaSha256, // Could be SHA256 or SHA512 depending on size
            "ssh-dss" => HostKeyAlgorithm::DsaSha1,
            "ssh-rsa-sha256" | "rsa-sha2-256" => HostKeyAlgorithm::RsaSha256,
            "ssh-rsa-sha512" | "rsa-sha2-512" => HostKeyAlgorithm::RsaSha512,
            _ => {
                return Err(KnownHostsError::InvalidLine {
                    line: 0,
                    reason: format!("Unknown key type: {}", key_type_str),
                })
            }
        };

        // Decode key data
        let key_data = BASE64
            .decode(key_data)
            .map_err(|e| KnownHostsError::InvalidLine {
                line: 0,
                reason: format!("Invalid base64: {}", e),
            })?;

        let key = HostKey {
            algorithm,
            key_data,
            comment,
        };

        let lookup = HostKeyLookup {
            host: host.to_string(),
            port,
            algorithm,
        };

        Ok(Some((lookup, key)))
    }

    /// Parse host part into host and optional port
    fn parse_host_part(part: &str) -> (String, Option<u16>) {
        // Handle [host]:port format
        if part.starts_with('[') {
            if let Some(close) = part.find(']') {
                let host = part[1..close].to_string();
                let rest = &part[close + 1..];
                if rest.starts_with(':') {
                    let port_str = &rest[1..];
                    if let Ok(port) = port_str.parse() {
                        return (host, Some(port));
                    }
                }
                return (host, None);
            }
        }

        // Handle host:port format
        if let Some(colon_pos) = part.rfind(':') {
            // Check if it looks like a port (numeric after last colon)
            let port_str = &part[colon_pos + 1..];
            if port_str.parse::<u16>().is_ok() {
                return (part[..colon_pos].to_string(), Some(port_str.parse().unwrap()));
            }
        }

        (part.to_string(), None)
    }

    /// Verify host key
    pub fn verify(&self, host: &str, port: Option<u16>, key: &HostKey) -> Result<(), KnownHostsError> {
        let lookup = HostKeyLookup {
            host: host.to_string(),
            port,
            algorithm: key.algorithm.clone(),
        };

        match self.entries.get(&lookup) {
            Some(stored_key) => {
                if stored_key.key_data == key.key_data {
                    Ok(())
                } else {
                    Err(KnownHostsError::KeyMismatch)
                }
            }
            None => Err(KnownHostsError::KeyNotFound),
        }
    }

    /// Add host key to known hosts
    pub fn add(&mut self, host: &str, port: Option<u16>, key: HostKey) {
        let lookup = HostKeyLookup {
            host: host.to_string(),
            port,
            algorithm: key.algorithm.clone(),
        };
        self.entries.insert(lookup, key);
    }

    /// Remove host key from known hosts
    pub fn remove(&mut self, host: &str, port: Option<u16>, algorithm: &HostKeyAlgorithm) {
        let lookup = HostKeyLookup {
            host: host.to_string(),
            port,
            algorithm: algorithm.clone(),
        };
        self.entries.remove(&lookup);
    }

    /// Save known hosts back to file
    pub fn save(&self) -> Result<(), KnownHostsError> {
        if let Some(ref path) = self.default_path {
            self.save_to_path(path)
        } else {
            Err(KnownHostsError::Io(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "No default path set",
            )))
        }
    }

    /// Save known hosts to specific path
    pub fn save_to_path<P: AsRef<Path>>(&self, path: P) -> Result<(), KnownHostsError> {
        use std::io::Write;
        let mut content = String::new();
        content.push_str("# velterm known hosts\n");
        content.push_str("# DO NOT EDIT - may be automatically updated\n\n");

        for (lookup, key) in &self.entries {
            let host_part = match lookup.port {
                Some(port) => format!("[{}]:{}", lookup.host, port),
                None => lookup.host.clone(),
            };

            let algo_str = match lookup.algorithm {
                HostKeyAlgorithm::EcdsaSha256Nistp256 => "ecdsa-sha2-nistp256",
                HostKeyAlgorithm::EcdsaSha256Nistp384 => "ecdsa-sha2-nistp384",
                HostKeyAlgorithm::EcdsaSha256Nistp521 => "ecdsa-sha2-nistp521",
                HostKeyAlgorithm::Ed25519 => "ssh-ed25519",
                HostKeyAlgorithm::Ed25519Sk => "ssh-ed25519-sk",
                HostKeyAlgorithm::EcdsaSk => "ecdsa-sk",
                HostKeyAlgorithm::EcdsaSkNistp256 => "ecdsa-sk-nistp256",
                HostKeyAlgorithm::EcdsaSkNistp384 => "ecdsa-sk-nistp384",
                HostKeyAlgorithm::EcdsaSkNistp521 => "ecdsa-sk-nistp521",
                HostKeyAlgorithm::RsaSha256 => "ssh-rsa",
                HostKeyAlgorithm::RsaSha512 => "ssh-rsa",
                HostKeyAlgorithm::DsaSha1 => "ssh-dss",
                HostKeyAlgorithm::RsaSha1 => "ssh-rsa",
            };

            let key_b64 = BASE64.encode(&key.key_data);
            content.push_str(&host_part);
            content.push(' ');
            content.push_str(algo_str);
            content.push(' ');
            content.push_str(&key_b64);
            if let Some(ref comment) = key.comment {
                content.push(' ');
                content.push_str(comment);
            }
            content.push('\n');
        }

        let mut file = std::fs::File::create(path)?;
        file.write_all(content.as_bytes())?;
        Ok(())
    }

    /// Get number of entries
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Check if empty
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Check if host is known
    pub fn is_known(&self, host: &str, port: Option<u16>, algorithm: &HostKeyAlgorithm) -> bool {
        let lookup = HostKeyLookup {
            host: host.to_string(),
            port,
            algorithm: algorithm.clone(),
        };
        self.entries.contains_key(&lookup)
    }
}
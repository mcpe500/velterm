//! Host information commands for Tauri

use serde::{Deserialize, Serialize};

/// Host information response
#[derive(Debug, Serialize)]
pub struct HostInfo {
    pub hostname: String,
    pub platform: String,
    pub arch: String,
    pub username: String,
    pub home_dir: String,
}

/// Get host information
#[tauri::command]
pub fn host_info() -> Result<HostInfo, String> {
    Ok(HostInfo {
        hostname: hostname().unwrap_or_else(|_| "unknown".to_string()),
        platform: std::env::consts::OS.to_string(),
        arch: std::env::consts::ARCH.to_string(),
        username: username().unwrap_or_else(|_| "unknown".to_string()),
        home_dir: dirs::home_dir()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|| "/".to_string()),
    })
}

/// Get hostname
fn hostname() -> Result<String, std::io::Error> {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    let mut buf = vec![0u8; 256];
    let result = unsafe {
        libc::gethostname(buf.as_mut_ptr() as *mut libc::c_char, buf.len() as libc::size_t)
    };
    if result == 0 {
        let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        Ok(String::from_utf8_lossy(&buf[..end]).to_string())
    } else {
        Err(std::io::Error::last_os_error())
    }
}

/// Get username
fn username() -> Result<String, std::io::Error> {
    let uid = unsafe { libc::getuid() };
    // For simplicity, just return "user" on Unix
    // A proper implementation would use getpwuid
    Ok(format!("user_{}", uid))
}
//! Platform-specific application data locations.
//!
//! Windows keeps the historical layout `%LOCALAPPDATA%\mihon-rs`.
//! Linux and other Unix systems use the XDG base directory
//! (`$XDG_DATA_HOME/mihon-rs`, defaulting to `~/.local/share/mihon-rs`).

use std::path::PathBuf;

/// Returns the per-user application data directory for mihon-rs.
pub fn data_dir() -> Option<PathBuf> {
    if cfg!(windows) {
        return std::env::var_os("LOCALAPPDATA")
            .filter(|value| !value.is_empty())
            .map(|base| PathBuf::from(base).join("mihon-rs"));
    }
    if let Some(xdg) = std::env::var_os("XDG_DATA_HOME").filter(|value| !value.is_empty()) {
        return Some(PathBuf::from(xdg).join("mihon-rs"));
    }
    std::env::var_os("HOME")
        .filter(|value| !value.is_empty())
        .map(|home| {
            PathBuf::from(home)
                .join(".local")
                .join("share")
                .join("mihon-rs")
        })
}

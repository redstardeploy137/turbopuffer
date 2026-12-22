//! Static build info for Turbopuffer.

pub const BUILD_VERSION: &str  = "v3.0.1";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "3a4679dbb92b";
pub const BUILD_TIMESTAMP: u64 = 1705763923;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Turbopuffer", BUILD_VERSION, BUILD_CHANNEL)
}

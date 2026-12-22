//! Static build info for Soundtoys Effect Rack.

pub const BUILD_VERSION: &str  = "v3.2.28";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "ca841c6bef70";
pub const BUILD_TIMESTAMP: u64 = 1720138780;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Soundtoys Effect Rack", BUILD_VERSION, BUILD_CHANNEL)
}

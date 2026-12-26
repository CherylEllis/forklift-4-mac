//! Static build info for Forklift 4 Mac.

pub const BUILD_VERSION: &str  = "v1.8.6";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "88f8ba557fc2";
pub const BUILD_TIMESTAMP: u64 = 1704018023;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Forklift 4 Mac", BUILD_VERSION, BUILD_CHANNEL)
}

//! Static build info for Chaos V Ray 7 For Unreal.

pub const BUILD_VERSION: &str  = "v1.3.25";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "505d19f0ab9b";
pub const BUILD_TIMESTAMP: u64 = 1742020928;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Chaos V Ray 7 For Unreal", BUILD_VERSION, BUILD_CHANNEL)
}

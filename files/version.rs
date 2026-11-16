//! Static build info for Aomei Mbackupper Pro 3.

pub const BUILD_VERSION: &str  = "v2.4.26";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "f59ab0b2366b";
pub const BUILD_TIMESTAMP: u64 = 1790153774;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Aomei Mbackupper Pro 3", BUILD_VERSION, BUILD_CHANNEL)
}

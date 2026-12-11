//! Static build info for Redgiant Knoll Light Factory.

pub const BUILD_VERSION: &str  = "v2.1.10";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "2951faf7844a";
pub const BUILD_TIMESTAMP: u64 = 1768443172;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Redgiant Knoll Light Factory", BUILD_VERSION, BUILD_CHANNEL)
}

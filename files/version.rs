//! Static build info for Quest Toad Data Point.

pub const BUILD_VERSION: &str  = "v2.3.26";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "7535ecfa2c58";
pub const BUILD_TIMESTAMP: u64 = 1792175177;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Quest Toad Data Point", BUILD_VERSION, BUILD_CHANNEL)
}

const RETRY_COUNT_DEFAULT: u32 = 4;
const TIMEOUT_MS_DEFAULT: u64 = 10_000;

pub(crate) const RESPONSE_BYTES_MAX: usize = 64 * 1024 * 1024;
pub(crate) const RETRY_COUNT_MAX: u32 = 16;
pub(crate) const TIMEOUT_MS_MAX: u64 = 300_000;

const _: () = assert!(RETRY_COUNT_DEFAULT <= RETRY_COUNT_MAX);
const _: () = assert!(TIMEOUT_MS_DEFAULT <= TIMEOUT_MS_MAX);

/// The configuration of a [`crate::DragonApi`] client.
pub struct DragonApiConfig {
    /// Whether files are cached in memory. The default is `true`.
    pub cache_enabled: bool,
    /// The maximum number of retries for a request.
    pub retry_count: u32,
    /// The timeout of a request in milliseconds.
    pub timeout_ms: u64,
}

impl DragonApiConfig {
    /// Creates a configuration with the default values.
    #[must_use]
    pub fn new() -> DragonApiConfig {
        DragonApiConfig {
            cache_enabled: true,
            retry_count: RETRY_COUNT_DEFAULT,
            timeout_ms: TIMEOUT_MS_DEFAULT,
        }
    }
}

impl Default for DragonApiConfig {
    fn default() -> DragonApiConfig {
        DragonApiConfig::new()
    }
}

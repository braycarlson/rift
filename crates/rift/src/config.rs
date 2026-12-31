use std::sync::Arc;

#[cfg(feature = "cache")]
use crate::cache::CacheConfig;
use crate::hooks::Hooks;
use crate::rate_limit::{LimiterSettings, RateLimiter};

const API_KEY_LENGTH_MAX: usize = 256;
const CONCURRENT_REQUESTS_MAX_DEFAULT: u32 = 256;
const RETRY_COUNT_DEFAULT: u32 = 4;
const TIMEOUT_MS_DEFAULT: u64 = 10_000;

pub(crate) const BASE_URL_DEFAULT: &str = "https://{route}.api.riotgames.com";
pub(crate) const CONCURRENT_REQUESTS_MAX: u32 = 4_096;
pub(crate) const RESPONSE_BYTES_MAX: usize = 64 * 1024 * 1024;
pub(crate) const RETRY_AFTER_S_MAX: u64 = 120;
pub(crate) const RETRY_COUNT_MAX: u32 = 16;
pub(crate) const ROUTE_PLACEHOLDER: &str = "{route}";
pub(crate) const TIMEOUT_MS_MAX: u64 = 300_000;

/// The configuration of a [`crate::RiotApi`] client.
///
/// Create a configuration with [`RiotApiConfig::new`] or
/// [`RiotApiConfig::from_env`], then change its fields:
///
/// ```no_run
/// use rift::RiotApiConfig;
///
/// let mut config = RiotApiConfig::new("RGAPI-...".to_string());
/// config.retry_count = 2;
/// config.concurrent_requests_max = 64;
/// ```
///
/// The values are verified when the client is created.
pub struct RiotApiConfig {
    /// The Riot API key. It is sent in the `X-Riot-Token` header.
    pub api_key: String,
    /// The base URL. It must contain exactly one `{route}` placeholder.
    ///
    /// The default is `https://{route}.api.riotgames.com`. Change it to send
    /// the requests through a proxy.
    pub base_url: String,
    /// The configuration of the response cache (feature `cache`).
    #[cfg(feature = "cache")]
    pub cache: Option<CacheConfig>,
    /// The maximum number of concurrent requests.
    pub concurrent_requests_max: u32,
    /// The callbacks for requests, responses and retries.
    pub hooks: Option<Arc<dyn Hooks>>,
    /// The settings of the rate limiter if [`Self::rate_limiter`] is `None`.
    pub limiter_settings: LimiterSettings,
    /// A shared rate limiter. If it is `None`, the client creates a rate
    /// limiter.
    pub rate_limiter: Option<Arc<RateLimiter>>,
    /// The maximum number of retries for a request.
    pub retry_count: u32,
    /// The timeout of a request in milliseconds.
    pub timeout_ms: u64,
}

impl RiotApiConfig {
    /// Creates a configuration with the default values.
    #[must_use]
    pub fn new(api_key: String) -> RiotApiConfig {
        assert!(!api_key.is_empty(), "api_key must not be empty");
        assert!(api_key.len() <= API_KEY_LENGTH_MAX, "api_key exceeds {API_KEY_LENGTH_MAX} bytes");
        assert!(
            api_key.chars().all(|character| character.is_ascii_graphic()),
            "api_key must be printable ascii",
        );
        assert!(
            BASE_URL_DEFAULT.matches(ROUTE_PLACEHOLDER).count() == 1,
            "base url must contain exactly one {ROUTE_PLACEHOLDER}"
        );

        RiotApiConfig {
            api_key,
            base_url: BASE_URL_DEFAULT.to_string(),
            #[cfg(feature = "cache")]
            cache: None,
            concurrent_requests_max: CONCURRENT_REQUESTS_MAX_DEFAULT,
            hooks: None,
            limiter_settings: LimiterSettings::default(),
            rate_limiter: None,
            retry_count: RETRY_COUNT_DEFAULT,
            timeout_ms: TIMEOUT_MS_DEFAULT,
        }
    }

    /// Creates a configuration with the API key from the environment.
    ///
    /// The key is read from `RGAPI_KEY`, or from `RIOT_API_KEY` if the first
    /// variable is not set.
    ///
    /// # Errors
    ///
    /// Returns [`std::env::VarError`] if neither variable is set.
    pub fn from_env() -> Result<RiotApiConfig, std::env::VarError> {
        let api_key = match std::env::var("RGAPI_KEY") {
            Ok(key) => key,
            Err(_) => std::env::var("RIOT_API_KEY")?,
        };

        Ok(RiotApiConfig::new(api_key))
    }
}

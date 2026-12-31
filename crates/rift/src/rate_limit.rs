use std::sync::Arc;

use rustc_hash::FxHashMap;
use tokio::sync::Mutex;
use tokio::time::Instant;

#[doc(hidden)]
pub const APP_SCOPE_ID: &str = "app";
const BUCKET_COUNT_MAX: usize = 4_096;
const DURATION_OVERHEAD_MS_MAX: u64 = 10_000;
const DURATION_S_MAX: u64 = 86_400;
const HEADER_PAIR_COUNT_MAX: u32 = 8;
const PERMILLE_MAX: u16 = 1_000;
const PERMILLE_MIN: u16 = 1;
const WINDOW_COUNT_MAX: usize = 16;

type BucketKey = (&'static str, &'static str);

/// The settings of a [`RateLimiter`].
///
/// A permille value is between 1 and 1000.
#[derive(Clone, Copy, Debug)]
pub struct LimiterSettings {
    /// The part of a limit that can be used in a burst. If the value is less
    /// than 1000, the requests are distributed over the window.
    pub burst_permille: u16,
    /// The time in milliseconds that is added to each window to allow for
    /// latency.
    pub duration_overhead_ms: u64,
    /// The part of a limit that the client can use.
    pub usage_permille: u16,
}

impl LimiterSettings {
    /// Creates the settings.
    ///
    /// # Panics
    ///
    /// Panics if a value is out of range.
    #[must_use]
    pub fn new(
        burst_permille: u16,
        duration_overhead_ms: u64,
        usage_permille: u16,
    ) -> LimiterSettings {
        assert!(
            (PERMILLE_MIN..=PERMILLE_MAX).contains(&burst_permille),
            "burst_permille must be 1..=1000"
        );
        assert!(
            (PERMILLE_MIN..=PERMILLE_MAX).contains(&usage_permille),
            "usage_permille must be 1..=1000"
        );
        assert!(
            duration_overhead_ms <= DURATION_OVERHEAD_MS_MAX,
            "duration_overhead_ms exceeds {DURATION_OVERHEAD_MS_MAX}"
        );

        LimiterSettings { burst_permille, duration_overhead_ms, usage_permille }
    }

    fn is_valid(&self) -> bool {
        let permille_range = PERMILLE_MIN..=PERMILLE_MAX;

        permille_range.contains(&self.burst_permille)
            && permille_range.contains(&self.usage_permille)
            && self.duration_overhead_ms <= DURATION_OVERHEAD_MS_MAX
    }
}

impl Default for LimiterSettings {
    fn default() -> LimiterSettings {
        LimiterSettings::new(PERMILLE_MAX, 250, PERMILLE_MAX)
    }
}

#[doc(hidden)]
pub struct Window {
    pub count: u32,
    pub duration_ms: u64,
    pub limit: u32,
    pub started_at: Instant,
}

#[doc(hidden)]
#[derive(Default)]
pub struct Bucket {
    pub windows: Vec<Window>,
}

#[doc(hidden)]
pub struct RateHeaders<'a> {
    pub app_count: Option<&'a str>,
    pub app_limit: Option<&'a str>,
    pub method_count: Option<&'a str>,
    pub method_limit: Option<&'a str>,
}

/// A rate limiter for the application limits and the method limits of the API.
///
/// The limits are read from the headers of a response. If a request would
/// exceed a limit, the client waits before the request is sent. Use
/// [`RateLimiter::shared`] and [`crate::RiotApiConfig::rate_limiter`] to share
/// a rate limiter between clients.
pub struct RateLimiter {
    #[doc(hidden)]
    pub buckets: Mutex<FxHashMap<BucketKey, Bucket>>,
    settings: LimiterSettings,
}

impl RateLimiter {
    /// Creates a rate limiter.
    #[must_use]
    pub fn new(settings: LimiterSettings) -> RateLimiter {
        assert!(settings.is_valid(), "settings must be in range: {settings:?}");

        RateLimiter { buckets: Mutex::new(FxHashMap::default()), settings }
    }

    /// Creates a rate limiter in an [`Arc`].
    #[must_use]
    pub fn shared(settings: LimiterSettings) -> Arc<RateLimiter> {
        assert!(settings.is_valid(), "settings must be in range: {settings:?}");

        Arc::new(RateLimiter::new(settings))
    }

    #[doc(hidden)]
    pub async fn probe(
        &self,
        route: &'static str,
        endpoint_id: &'static str,
    ) -> (u64, &'static str) {
        assert!(!route.is_empty(), "route must not be empty");
        assert!(!endpoint_id.is_empty(), "endpoint id must not be empty");

        let keys: [BucketKey; 2] = [(route, APP_SCOPE_ID), (route, endpoint_id)];

        self.acquire_try(&keys).await
    }

    async fn acquire_try(&self, keys: &[BucketKey; 2]) -> (u64, &'static str) {
        debug_assert!(
            keys.iter().all(|(route, scope)| !route.is_empty() && !scope.is_empty()),
            "bucket keys must be populated"
        );

        let mut buckets = self.buckets.lock().await;
        let now = Instant::now();
        let mut wait_ms: u64 = 0;
        let mut scope: &'static str = "";

        for key in keys {
            let Some(bucket) = buckets.get_mut(key) else {
                continue;
            };

            debug_assert!(
                bucket.windows.len() <= WINDOW_COUNT_MAX,
                "window count exceeds {WINDOW_COUNT_MAX}"
            );

            for window in &mut bucket.windows {
                let elapsed_ms = u64::try_from(now.duration_since(window.started_at).as_millis())
                    .unwrap_or(u64::MAX);

                if elapsed_ms >= window.duration_ms {
                    window.count = 0;
                    window.started_at = now;
                }

                if window.count >= window.limit {
                    let elapsed_ms_current =
                        u64::try_from(now.duration_since(window.started_at).as_millis())
                            .unwrap_or(u64::MAX);

                    let remaining_ms = window.duration_ms.saturating_sub(elapsed_ms_current).max(1);

                    if remaining_ms > wait_ms {
                        wait_ms = remaining_ms;
                        scope = key.1;
                    }
                }
            }
        }

        if wait_ms == 0 {
            for key in keys {
                let Some(bucket) = buckets.get_mut(key) else {
                    continue;
                };

                for window in &mut bucket.windows {
                    window.count += 1;
                }
            }
        }

        debug_assert!((wait_ms == 0) == scope.is_empty(), "wait_ms and scope must agree");

        (wait_ms, scope)
    }

    #[doc(hidden)]
    pub async fn update(
        &self,
        route: &'static str,
        endpoint_id: &'static str,
        headers: &RateHeaders<'_>,
    ) {
        assert!(!route.is_empty(), "route must not be empty");
        assert!(!endpoint_id.is_empty(), "endpoint id must not be empty");

        let mut buckets = self.buckets.lock().await;

        assert!(buckets.len() <= BUCKET_COUNT_MAX, "bucket count exceeds {BUCKET_COUNT_MAX}");

        if let Some(limits) = headers.app_limit {
            let counts = headers.app_count.unwrap_or("");

            bucket_update(
                buckets.entry((route, APP_SCOPE_ID)).or_default(),
                limits,
                counts,
                &self.settings,
            );
        }

        if let Some(limits) = headers.method_limit {
            let counts = headers.method_count.unwrap_or("");

            bucket_update(
                buckets.entry((route, endpoint_id)).or_default(),
                limits,
                counts,
                &self.settings,
            );
        }
    }
}

#[doc(hidden)]
pub fn bucket_update(
    bucket: &mut Bucket,
    limits_header: &str,
    counts_header: &str,
    settings: &LimiterSettings,
) {
    let limits = header_pairs_parse(limits_header);
    let counts = header_pairs_parse(counts_header);

    if limits.is_empty() {
        return;
    }

    let now = Instant::now();
    let mut windows = Vec::with_capacity(limits.len() * 2);

    for (limit, duration_ms) in &limits {
        if *limit == 0 {
            continue;
        }

        let server_count = counts
            .iter()
            .find(|(_, server_duration_ms)| server_duration_ms == duration_ms)
            .map_or(0, |(count, _)| *count);

        let limit_effective = permille_scale(*limit, settings.usage_permille);
        let duration_effective = duration_ms.saturating_add(settings.duration_overhead_ms);

        window_carry(
            &mut windows,
            &bucket.windows,
            Window {
                count: server_count,
                duration_ms: duration_effective,
                limit: limit_effective,
                started_at: now,
            },
        );

        if settings.burst_permille < PERMILLE_MAX {
            let limit_burst = permille_scale(limit_effective, settings.burst_permille);
            let duration_burst = duration_scale(duration_effective, settings.burst_permille);

            window_carry(
                &mut windows,
                &bucket.windows,
                Window {
                    count: 0,
                    duration_ms: duration_burst,
                    limit: limit_burst,
                    started_at: now,
                },
            );
        }
    }

    assert!(windows.len() <= WINDOW_COUNT_MAX, "window count exceeds {WINDOW_COUNT_MAX}");

    bucket.windows = windows;
}

fn window_carry(windows: &mut Vec<Window>, previous: &[Window], window: Window) {
    assert!(window.limit >= 1, "effective limit must be positive");
    assert!(window.duration_ms >= 1, "effective duration must be positive");

    let carried = match previous.iter().find(|held| held.duration_ms == window.duration_ms) {
        Some(held) => {
            Window { count: held.count.max(window.count), started_at: held.started_at, ..window }
        }
        None => window,
    };

    windows.push(carried);
}

fn permille_scale(value: u32, permille: u16) -> u32 {
    assert!(value >= 1, "value must be positive");
    assert!(permille >= PERMILLE_MIN, "permille must be positive");
    assert!(permille <= PERMILLE_MAX, "permille must not exceed {PERMILLE_MAX}");

    let scaled = u64::from(value) * u64::from(permille) / u64::from(PERMILLE_MAX);
    let clamped = scaled.min(u64::from(u32::MAX));
    let result = u32::try_from(clamped).unwrap_or(u32::MAX).max(1);

    assert!(result <= value.max(1), "scaled value must not exceed the input");

    result
}

fn duration_scale(duration_ms: u64, permille: u16) -> u64 {
    assert!(duration_ms >= 1, "duration_ms must be positive");
    assert!(permille >= PERMILLE_MIN, "permille must be positive");
    assert!(permille <= PERMILLE_MAX, "permille must not exceed {PERMILLE_MAX}");

    let scaled = duration_ms.saturating_mul(u64::from(permille)) / u64::from(PERMILLE_MAX);
    let result = scaled.max(1);

    assert!(result <= duration_ms.max(1), "scaled duration must not exceed the input");

    result
}

#[doc(hidden)]
#[must_use]
pub fn header_pairs_parse(header: &str) -> Vec<(u32, u64)> {
    let mut pairs = Vec::with_capacity(4);
    let mut iterations: u32 = 0;

    for section in header.split(',') {
        iterations += 1;

        if iterations > HEADER_PAIR_COUNT_MAX {
            break;
        }

        let Some((value_raw, duration_raw)) = section.split_once(':') else {
            continue;
        };

        let Ok(value) = value_raw.trim().parse::<u32>() else {
            continue;
        };

        let Ok(duration_s) = duration_raw.trim().parse::<u64>() else {
            continue;
        };

        if duration_s == 0 {
            continue;
        }

        if duration_s > DURATION_S_MAX {
            continue;
        }

        pairs.push((value, duration_s * 1_000));
    }

    assert!(
        pairs.len() <= HEADER_PAIR_COUNT_MAX as usize,
        "pair count exceeds {HEADER_PAIR_COUNT_MAX}"
    );

    pairs
}

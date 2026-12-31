use std::time::Duration;

/// A description of a request for the [`Hooks`] callbacks.
///
/// The path is not included, because it can contain the PUUID or the name of a
/// player.
#[derive(Clone, Copy, Debug)]
pub struct RequestInfo<'a> {
    /// The ID of the operation, e.g. `"summoner-v4.getByPUUID"`.
    pub endpoint_id: &'a str,
    /// The HTTP method, e.g. `"GET"`.
    pub method: &'a str,
    /// The routing value, e.g. `"na1"`.
    pub route: &'a str,
}

/// The callbacks of a [`crate::RiotApi`] client.
///
/// The default implementation of each method is empty. A callback cannot change
/// the request, the response or the retries.
///
/// The callbacks run during the request and must not block. Use a channel or a
/// background task for slow operations.
pub trait Hooks: Send + Sync {
    /// Called before an attempt is sent.
    fn on_request(&self, _info: &RequestInfo<'_>) {}

    /// Called when a response is received.
    ///
    /// `elapsed` is the time since the attempt was sent.
    fn on_response(&self, _info: &RequestInfo<'_>, _status: u16, _elapsed: Duration) {}

    /// Called before the delay of a retry.
    fn on_retry(&self, _info: &RequestInfo<'_>, _attempt: u32, _wait: Duration) {}

    /// Called before the delay of a rate limit.
    ///
    /// `scope` is `"app"` for an application limit, or the ID of the operation
    /// for a method limit.
    fn on_rate_limit_sleep(&self, _route: &str, _scope: &str, _wait: Duration) {}
}

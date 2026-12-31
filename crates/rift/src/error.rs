use std::time::Duration;

use crate::config::{RESPONSE_BYTES_MAX, RETRY_AFTER_S_MAX};

#[doc(hidden)]
pub const STATUS_BODY_BYTES_MAX: usize = 512;

/// An error from a request to the Riot API.
///
/// The enum is `#[non_exhaustive]`, and a `match` requires a `_` arm. The
/// [`Error::is_retriable`], [`Error::is_not_found`] and [`Error::status_code`]
/// methods cover the most common cases.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// The request body could not be serialized to JSON.
    #[error("body serialization failed: {0}")]
    BodySerialize(#[source] serde_json::Error),
    /// The response body could not be deserialized.
    #[error("deserialization failed for {endpoint_id}: {source}")]
    Deserialize {
        /// The ID of the operation.
        endpoint_id: &'static str,
        /// The error from serde.
        #[source]
        source: serde_json::Error,
    },
    /// The resource was not found (HTTP 404).
    #[error("resource not found for {endpoint_id}")]
    NotFound {
        /// The ID of the operation.
        endpoint_id: &'static str,
    },
    /// The response body exceeded the size limit.
    #[error("response for {endpoint_id} exceeds size limit: {len} bytes")]
    ResponseTooLarge {
        /// The ID of the operation.
        endpoint_id: &'static str,
        /// The size of the response body in bytes.
        len: usize,
    },
    /// The request failed, and the maximum number of retries was reached.
    #[error("retries exhausted for {endpoint_id} (last status {status_last})")]
    RetriesExhausted {
        /// The ID of the operation.
        endpoint_id: &'static str,
        /// The HTTP status of the last attempt, or `0` if the attempt did not
        /// receive a response.
        status_last: u16,
    },
    /// The server returned an unexpected HTTP status.
    #[error("status {status} for {endpoint_id}: {body}")]
    Status {
        /// The first 512 bytes of the response body.
        body: String,
        /// The ID of the operation.
        endpoint_id: &'static str,
        /// The delay from the `Retry-After` header.
        retry_after: Option<Duration>,
        /// The HTTP status.
        status: u16,
    },
    /// The HTTP client returned an error, such as a timeout.
    #[error("transport failed: {0}")]
    Transport(#[from] reqwest::Error),
}

impl Error {
    /// Returns `true` if the resource was not found (HTTP 404).
    #[must_use]
    pub fn is_not_found(&self) -> bool {
        matches!(self, Error::NotFound { .. })
    }

    /// Returns `true` if the request can succeed later.
    ///
    /// This includes rate limits (429), server errors (500, 502, 503 and 504),
    /// timeouts and failed connections.
    #[must_use]
    pub fn is_retriable(&self) -> bool {
        match self {
            Error::Status { status, .. } => status_retriable(*status),
            Error::Transport(source) => source.is_timeout() || source.is_connect(),
            Error::RetriesExhausted { status_last, .. } => {
                status_retriable(*status_last) || *status_last == 0
            }
            _ => false,
        }
    }

    /// Returns the HTTP status of [`Error::Status`] or
    /// [`Error::RetriesExhausted`].
    ///
    /// The status is `0` if the last attempt did not receive a response.
    #[must_use]
    pub fn status_code(&self) -> Option<u16> {
        match self {
            Error::Status { status, .. } => Some(*status),
            Error::RetriesExhausted { status_last, .. } => Some(*status_last),
            _ => None,
        }
    }

    /// Returns the error message from Riot, if the response contains one.
    ///
    /// Riot returns an error as
    /// `{"status":{"message":"...","status_code":...}}`.
    #[must_use]
    pub fn status_message(&self) -> Option<String> {
        let Error::Status { body, .. } = self else {
            return None;
        };

        riot_status_message(body)
    }

    #[cold]
    #[inline(never)]
    pub(crate) fn body_serialize(source: serde_json::Error) -> Error {
        assert!(!source.is_io(), "source must not be an io error: {source}");

        Error::BodySerialize(source)
    }

    #[cold]
    #[inline(never)]
    pub(crate) fn deserialize(endpoint_id: &'static str, source: serde_json::Error) -> Error {
        assert!(!source.is_io(), "source must not be an io error: {source}");

        Error::Deserialize { endpoint_id, source }
    }

    #[doc(hidden)]
    #[must_use]
    #[cold]
    #[inline(never)]
    pub fn not_found(endpoint_id: &'static str) -> Error {
        Error::NotFound { endpoint_id }
    }

    #[cold]
    #[inline(never)]
    pub(crate) fn response_too_large(endpoint_id: &'static str, len: usize) -> Error {
        assert!(len > RESPONSE_BYTES_MAX, "len must exceed {RESPONSE_BYTES_MAX}: {len}");

        Error::ResponseTooLarge { endpoint_id, len }
    }

    #[doc(hidden)]
    #[must_use]
    #[cold]
    #[inline(never)]
    pub fn retries_exhausted(endpoint_id: &'static str, status_last: u16) -> Error {
        assert!(
            status_last == 0 || status_retriable(status_last),
            "status_last must be retriable: {status_last}"
        );

        Error::RetriesExhausted { endpoint_id, status_last }
    }

    #[doc(hidden)]
    #[must_use]
    #[cold]
    #[inline(never)]
    pub fn status(
        endpoint_id: &'static str,
        status: u16,
        body_raw: &[u8],
        retry_after: Option<Duration>,
    ) -> Error {
        assert!(!endpoint_id.is_empty(), "endpoint id must not be empty");
        assert!((100..600).contains(&status), "status must be a valid HTTP status: {status}");
        assert!(
            retry_after.is_none_or(|delay| delay <= Duration::from_secs(RETRY_AFTER_S_MAX)),
            "retry_after exceeds {RETRY_AFTER_S_MAX} seconds: {retry_after:?}"
        );

        let body = body_snippet(body_raw);

        Error::Status { body, endpoint_id, retry_after, status }
    }
}

fn body_snippet(body_raw: &[u8]) -> String {
    let end = body_raw.len().min(STATUS_BODY_BYTES_MAX);
    let mut snippet = String::from_utf8_lossy(&body_raw[..end]).trim().to_string();
    let mut cut = STATUS_BODY_BYTES_MAX.min(snippet.len());
    let mut iterations: usize = 0;

    while !snippet.is_char_boundary(cut) {
        iterations += 1;

        assert!(iterations <= 4, "char boundary search must be bounded");

        cut -= 1;
    }

    snippet.truncate(cut);

    assert!(
        snippet.len() <= STATUS_BODY_BYTES_MAX,
        "status body snippet must not exceed {STATUS_BODY_BYTES_MAX} bytes"
    );

    snippet
}

fn riot_status_message(body: &str) -> Option<String> {
    #[derive(serde::Deserialize)]
    struct Envelope {
        status: Inner,
    }

    #[derive(serde::Deserialize)]
    struct Inner {
        message: String,
    }

    let envelope = serde_json::from_str::<Envelope>(body).ok()?;

    Some(envelope.status.message)
}

/// Returns `true` if a request with this HTTP status can be retried.
#[doc(hidden)]
#[must_use]
pub fn status_retriable(status: u16) -> bool {
    assert!(status < 1_000, "status must have at most three digits: {status}");

    matches!(status, 429 | 500 | 502 | 503 | 504)
}

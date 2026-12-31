//! An asynchronous client for the Riot Games API.
//!
//! [`RiotApi`] has a method for each endpoint of the API. The client respects
//! the rate limits of the API and retries failed requests. You can also limit
//! the number of concurrent requests, observe the requests with [`Hooks`] and
//! cache the responses.
//!
//! # Example
//!
//! ```no_run
//! use rift::routes::RegionalRoute;
//! use rift::{RiotApi, RiotApiConfig};
//!
//! # async fn run() -> Result<(), rift::Error> {
//! let api = RiotApi::new(RiotApiConfig::from_env().expect("RGAPI_KEY set"))?;
//!
//! let account = api
//!     .account_v1_get_by_riot_id(RegionalRoute::Americas, "Doublelift", "NA1")
//!     .await?;
//!
//! println!("{account:#?}");
//! # Ok(())
//! # }
//! ```
//!
//! # Features
//!
//! - `rustls-tls` (default): The rustls TLS backend.
//! - `native-tls`: The TLS backend of the operating system.
//! - `tracing`: Events for the requests, responses and retries.
//! - `cache`: An in-memory cache for `GET` responses.
//! - `rso`: The authorization URL and the tokens of Riot Sign-On.
//! - `live-client`: The Live Client Data API of a running game.
#![warn(missing_docs)]

pub mod generated;

#[cfg(feature = "cache")]
#[doc(hidden)]
pub mod cache;
#[doc(hidden)]
pub mod client;
mod config;
#[doc(hidden)]
pub mod error;
mod hooks;
/// The Live Client Data API of a running game.
#[cfg(feature = "live-client")]
pub mod live_client;
#[doc(hidden)]
pub mod pagination;
#[doc(hidden)]
pub mod rate_limit;
#[doc(hidden)]
pub mod raw;
/// The authorization URL and the tokens of Riot Sign-On (RSO).
#[cfg(feature = "rso")]
pub mod rso;

pub use bytes::Bytes;
#[cfg(feature = "cache")]
pub use cache::CacheConfig;
pub use client::RiotApi;
pub use config::RiotApiConfig;
pub use error::Error;
pub use generated::consts;
pub use generated::endpoints;
pub use generated::meta;
pub use generated::models;
pub use generated::routes;
pub use hooks::{Hooks, RequestInfo};
pub use rate_limit::{LimiterSettings, RateLimiter};

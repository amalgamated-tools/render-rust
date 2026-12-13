//! Unofficial Rust client for the [Render public API](https://api-docs.render.com).
//!
//! Every operation in the spec is a method on [`Client`] that returns a request builder:
//!
//! ```no_run
//! # async fn run() -> Result<(), Box<dyn std::error::Error>> {
//! let client = render_api::Client::with_api_key("rnd_…")?;
//! let services = client.list_services().limit(20).send().await?;
//! for entry in services.iter() {
//!     println!("{}", entry.service.name);
//! }
//! # Ok(())
//! # }
//! ```
//!
//! The client and the [`types`] are generated from render-openapi's `openapi-rust.json`; see the
//! README for what that spec leaves out.

#[allow(clippy::all, unused_imports, unused_mut, unused_variables, dead_code)]
#[rustfmt::skip]
mod generated;

pub use generated::*;

use reqwest::header::{AUTHORIZATION, HeaderMap, HeaderValue, InvalidHeaderValue};

/// The base URL of the Render public API.
pub const BASE_URL: &str = "https://api.render.com/v1";

/// An error building a [`Client`] from an API key.
#[derive(Debug)]
pub enum ClientBuildError {
    /// The key contains characters that can't be sent in an HTTP header.
    InvalidApiKey(InvalidHeaderValue),
    /// reqwest couldn't build its HTTP client.
    Http(reqwest::Error),
}

impl std::fmt::Display for ClientBuildError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidApiKey(_) => f.write_str("the API key isn't a valid HTTP header value"),
            Self::Http(e) => write!(f, "couldn't build the HTTP client: {e}"),
        }
    }
}

impl std::error::Error for ClientBuildError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::InvalidApiKey(e) => Some(e),
            Self::Http(e) => Some(e),
        }
    }
}

impl Client {
    /// A client for the Render API that sends `api_key` as a bearer token.
    pub fn with_api_key(api_key: &str) -> Result<Self, ClientBuildError> {
        Self::with_api_key_and_base_url(api_key, BASE_URL)
    }

    /// Like [`Client::with_api_key`], against another base URL, such as a test server.
    pub fn with_api_key_and_base_url(api_key: &str, base_url: &str) -> Result<Self, ClientBuildError> {
        let mut value =
            HeaderValue::from_str(&format!("Bearer {api_key}")).map_err(ClientBuildError::InvalidApiKey)?;
        value.set_sensitive(true);
        let mut headers = HeaderMap::new();
        headers.insert(AUTHORIZATION, value);
        let http = reqwest::Client::builder()
            .default_headers(headers)
            .user_agent(concat!("render-rust/", env!("CARGO_PKG_VERSION")))
            .build()
            .map_err(ClientBuildError::Http)?;
        Ok(Self::new_with_client(base_url, http))
    }
}

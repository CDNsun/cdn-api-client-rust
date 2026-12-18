use serde_json::Value;
use std::fmt;

/// API details are available to callers but are not included in error formatting.
#[non_exhaustive]
pub enum Error {
    InvalidCredentials,
    InvalidQuery,
    InvalidResource,
    Transport(reqwest::Error),
    /// A non-2xx response or an explicit failure in a JSON envelope.
    Api {
        message: String,
        status: u16,
        body: Option<Value>,
    },
    InvalidJson(serde_json::Error),
}

impl Error {
    pub(crate) fn api(status: reqwest::StatusCode, body: Option<Value>) -> Self {
        let message = body
            .as_ref()
            .and_then(|v| v["message"].as_str())
            .unwrap_or("CDNsun API error")
            .to_owned();
        Self::Api {
            message,
            status: status.as_u16(),
            body,
        }
    }
}

impl From<reqwest::Error> for Error {
    fn from(error: reqwest::Error) -> Self {
        Self::Transport(error.without_url())
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidCredentials => f.write_str("invalid CDNsun API credentials"),
            Self::InvalidQuery => f.write_str("invalid CDNsun query parameters"),
            Self::InvalidResource => f.write_str("invalid CDNsun API resource"),
            Self::Transport(error) => write!(f, "CDNsun transport error: {error}"),
            Self::Api { status, .. } => write!(f, "CDNsun API error (HTTP {status})"),
            Self::InvalidJson(_) => f.write_str("invalid JSON in CDNsun response"),
        }
    }
}

impl fmt::Debug for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Transport(error) => Some(error),
            Self::InvalidJson(error) => Some(error),
            _ => None,
        }
    }
}

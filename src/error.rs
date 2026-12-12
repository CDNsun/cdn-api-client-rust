use serde_json::Value;
use std::fmt;

/// Errors never print credentials, request URLs or response bodies.
#[non_exhaustive]
pub enum Error {
    InvalidCredentials,
    InvalidEndpoint,
    InvalidResource,
    Transport(reqwest::Error),
    /// A non-2xx response or an explicit failure in a JSON envelope.
    Api {
        status: u16,
        body: Option<Value>,
    },
    InvalidJson(serde_json::Error),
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
            Self::InvalidEndpoint => f.write_str("invalid CDNsun API endpoint"),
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

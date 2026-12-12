//! Blocking client for the CDNsun REST API.
//!
//! ```no_run
//! use cdnsun::Client;
//! use std::env;
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let client = Client::new(&env::var("CDNSUN_USERNAME")?, &env::var("CDNSUN_PASSWORD")?)?;
//! let report = client.get("cdns/123/reports", &[("type", "GB"), ("period", "24h")])?;
//! println!("{report:#}");
//! # Ok(())
//! # }
//! ```

mod error;

pub use error::Error;
use reqwest::blocking::Client as HttpClient;
use reqwest::header::{ACCEPT, CONTENT_TYPE};
use reqwest::{redirect, Method, StatusCode, Url};
use serde_json::Value;
use std::time::Duration;

pub const ENDPOINT: &str = "https://cdnsun.com/api/";

/// Reuse one client across requests to share its connection pool.
pub struct Client {
    http: HttpClient,
    endpoint: Url,
    username: String,
    password: String,
}

impl Client {
    /// Use the CDNsun API username and password, not the dashboard login.
    pub fn new(username: &str, password: &str) -> Result<Self, Error> {
        Self::with_endpoint(ENDPOINT, username, password)
    }

    /// Use a trusted HTTPS endpoint. HTTP is allowed only on local loopback for tests.
    pub fn with_endpoint(endpoint: &str, username: &str, password: &str) -> Result<Self, Error> {
        if username.is_empty() || username.contains(':') || password.is_empty() {
            return Err(Error::InvalidCredentials);
        }
        let mut endpoint = Url::parse(endpoint).map_err(|_| Error::InvalidEndpoint)?;
        let local = matches!(endpoint.host_str(), Some("127.0.0.1" | "[::1]"));
        if !(endpoint.scheme() == "https" || local && endpoint.scheme() == "http")
            || !endpoint.username().is_empty()
            || endpoint.password().is_some()
            || endpoint.query().is_some()
            || endpoint.fragment().is_some()
        {
            return Err(Error::InvalidEndpoint);
        }
        if !endpoint.path().ends_with('/') {
            endpoint.set_path(&format!("{}/", endpoint.path()));
        }
        let mut builder = HttpClient::builder()
            .redirect(redirect::Policy::none())
            .timeout(Duration::from_secs(60));
        if local {
            builder = builder.no_proxy();
        }
        Ok(Self {
            http: builder.build()?,
            endpoint,
            username: username.to_owned(),
            password: password.to_owned(),
        })
    }

    /// GET a resource, encoding each query key and value separately. Use `&[]` for none.
    pub fn get(&self, resource: &str, params: &[(&str, &str)]) -> Result<Value, Error> {
        self.request(Method::GET, resource, params, None)
    }

    /// POST a JSON value, or pass `None` for an empty request body.
    pub fn post(&self, resource: &str, body: impl Into<Option<Value>>) -> Result<Value, Error> {
        self.request(Method::POST, resource, &[], body.into())
    }

    /// PUT a JSON value, or pass `None` for an empty request body.
    pub fn put(&self, resource: &str, body: impl Into<Option<Value>>) -> Result<Value, Error> {
        self.request(Method::PUT, resource, &[], body.into())
    }

    /// DELETE with an optional JSON body. Pass `None` to omit the body.
    pub fn delete(&self, resource: &str, body: impl Into<Option<Value>>) -> Result<Value, Error> {
        self.request(Method::DELETE, resource, &[], body.into())
    }

    fn resource_url(&self, resource: &str) -> Result<Url, Error> {
        let path = resource
            .strip_prefix(self.endpoint.as_str())
            .unwrap_or(resource);
        let path = path.strip_prefix('/').unwrap_or(path);
        if path.split('/').any(|part| matches!(part, "" | "." | ".."))
            || path.contains([':', '\\', '#', '?', '%'])
            || path.chars().any(|c| c.is_whitespace() || c.is_control())
        {
            return Err(Error::InvalidResource);
        }
        let mut url = self.endpoint.clone();
        url.path_segments_mut()
            .map_err(|_| Error::InvalidEndpoint)?
            .pop_if_empty()
            .extend(path.split('/'));
        Ok(url)
    }

    fn request(
        &self,
        method: Method,
        resource: &str,
        params: &[(&str, &str)],
        body: Option<Value>,
    ) -> Result<Value, Error> {
        let mut url = self.resource_url(resource)?;
        if !params.is_empty() {
            url.query_pairs_mut().extend_pairs(params.iter().copied());
        }
        let mut request = self
            .http
            .request(method, url)
            .basic_auth(&self.username, Some(&self.password))
            .header(ACCEPT, "application/json")
            .header(CONTENT_TYPE, "application/json");
        if let Some(data) = body {
            request = request.json(&data);
        }
        let response = request.send()?;
        let status = response.status();
        if status == StatusCode::NO_CONTENT {
            return Ok(Value::Null);
        }
        let bytes = response.bytes()?;
        let decoded = serde_json::from_slice::<Value>(&bytes);
        if !status.is_success() {
            return Err(Error::Api {
                status: status.as_u16(),
                body: decoded.ok(),
            });
        }
        let value = decoded.map_err(Error::InvalidJson)?;
        let failed = matches!(
            value["status"].as_str(),
            Some("error" | "failed" | "failure")
        );
        let code = value["response_code"].as_u64().unwrap_or_default();
        if failed || code >= 400 {
            return Err(Error::Api {
                status: status.as_u16(),
                body: Some(value),
            });
        }
        Ok(value)
    }
}

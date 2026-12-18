//! Blocking client for the CDNsun CDN API.

mod error;

pub use error::Error;
use reqwest::blocking::Client as HttpClient;
use reqwest::header::{ACCEPT, CONTENT_TYPE};
use reqwest::{redirect, Method, StatusCode, Url};
use serde_json::Value;
use std::time::Duration;

const ENDPOINT: &str = "https://cdnsun.com/api/";

/// Reuse one client across requests to share its connection pool.
pub struct CdnApiClient {
    http: HttpClient,
    username: String,
    password: String,
}

impl CdnApiClient {
    /// Use the CDNsun API username and password, not the dashboard login.
    pub fn new(username: &str, password: &str) -> Result<Self, Error> {
        if username.is_empty() || username.contains(':') || password.is_empty() {
            return Err(Error::InvalidCredentials);
        }
        Ok(Self {
            http: HttpClient::builder()
                .redirect(redirect::Policy::none())
                .retry(reqwest::retry::never())
                .timeout(Duration::from_secs(30))
                .build()?,
            username: username.to_owned(),
            password: password.to_owned(),
        })
    }

    /// Pass a JSON object for query parameters, or `None`. Arrays use repeated `key[]` pairs.
    pub fn get(&self, resource: &str, data: impl Into<Option<Value>>) -> Result<Value, Error> {
        self.request(Method::GET, resource, data.into())
    }

    /// POST a JSON value, or pass `None` for an empty request body.
    pub fn post(&self, resource: &str, body: impl Into<Option<Value>>) -> Result<Value, Error> {
        self.request(Method::POST, resource, body.into())
    }

    /// PUT a JSON value, or pass `None` for an empty request body.
    pub fn put(&self, resource: &str, body: impl Into<Option<Value>>) -> Result<Value, Error> {
        self.request(Method::PUT, resource, body.into())
    }

    /// DELETE with an optional JSON body. Pass `None` to omit the body.
    pub fn delete(&self, resource: &str, body: impl Into<Option<Value>>) -> Result<Value, Error> {
        self.request(Method::DELETE, resource, body.into())
    }

    fn query(url: &mut Url, data: &Value) -> Result<(), Error> {
        let params = data.as_object().ok_or(Error::InvalidQuery)?;
        for (key, value) in params {
            let mut append = |name: &str, item: &Value| {
                let text = match item {
                    Value::String(s) => s.clone(),
                    Value::Number(_) | Value::Bool(_) => item.to_string(),
                    _ => return Err(Error::InvalidQuery),
                };
                url.query_pairs_mut().append_pair(name, &text);
                Ok(())
            };
            if let Value::Array(items) = value {
                let name = format!("{key}[]");
                for item in items {
                    append(&name, item)?;
                }
            } else {
                append(key, value)?;
            }
        }
        Ok(())
    }

    fn request(&self, method: Method, path: &str, data: Option<Value>) -> Result<Value, Error> {
        if path.split('/').any(|part| matches!(part, "" | "." | ".."))
            || path.contains([':', '\\', '#', '?', '%'])
            || path.chars().any(|c| c.is_whitespace() || c.is_control())
        {
            return Err(Error::InvalidResource);
        }
        let mut url =
            Url::parse(&format!("{ENDPOINT}{path}")).map_err(|_| Error::InvalidResource)?;
        let body = if method == Method::GET {
            if let Some(params) = &data {
                Self::query(&mut url, params)?;
            }
            None
        } else {
            data
        };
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
            return Err(Error::api(status, decoded.ok()));
        }
        let value = decoded.map_err(Error::InvalidJson)?;
        if value["status"] == "error" || value["response_code"].as_f64().is_some_and(|n| n >= 400.0)
        {
            return Err(Error::api(status, Some(value)));
        }
        Ok(value)
    }
}

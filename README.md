# CDNsun CDN API client for Rust

A blocking Rust library for the [CDNsun REST API](https://cdnsun.com/knowledgebase/api/documentation/). Reuse one client for multiple requests. It uses HTTPS, HTTP Basic authentication, JSON and a 60-second timeout. Redirects are not followed.

## Use in a Rust project

Place this repository next to your application and add these entries to its `Cargo.toml`:

```toml
[dependencies]
cdnsun = { path = "../cdn-api-client-rust" }
serde_json = "1"
```

Set `CDNSUN_USERNAME` and `CDNSUN_PASSWORD` in the environment. Use the **API** credentials from [Services / APIs](https://cdnsun.com/knowledgebase/api/creating-and-accessing-a-cdn-api), not the dashboard password.

### Read a report

```rust
use cdnsun::Client;
use std::env;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new(&env::var("CDNSUN_USERNAME")?, &env::var("CDNSUN_PASSWORD")?)?;
    let report = client.get("cdns/123/reports", &[("type", "GB"), ("period", "24h")])?;
    println!("{report:#}");
    Ok(())
}
```

Replace `123` with your CDN service ID. To run the included read-only example from this repository: `cargo run --example reports -- 123`.

### Purge files

This changes cache state. With the same client, submit a list of paths:

```rust
let response = client.post("cdns/123/purge", serde_json::json!({
    "purge_paths": ["/images/image1.jpg", "/images/image2.jpg"]
}))?;
```

The executable example requires explicit confirmation: `cargo run --example purge -- --confirm 123 /images/image1.jpg /images/image2.jpg`.

## Interface

- `Client::new(username, password)` uses `https://cdnsun.com/api/`. `Client::with_endpoint(endpoint, username, password)` accepts a trusted HTTPS base URL or local loopback HTTP for tests.
- `get(resource, params)` takes key/value pairs. Use `&[]` for no query, e.g. `client.get("locations", &[])?`. Pass unencoded values; repeated keys are preserved.
- `post(resource, body)`, `put(resource, body)` and `delete(resource, body)` accept a `serde_json::Value` or `None` for no body. `Value::Null` sends JSON `null`.
- Use a resource path like `cdns/123/reports` or a full URL under the configured API base. Supply query parameters separately.
- Success returns the complete JSON response as `serde_json::Value`. HTTP 204 returns `Value::Null`.
- `Error::Api { status, body }` provides the HTTP status and optional decoded JSON for non-2xx responses and explicit API failures. For HTTP 200 with a JSON error, `status` remains 200. Body contents are excluded from error formatting. Transport failures and invalid JSON have separate error variants.

## Development

Run `cargo test --locked` for loopback HTTP tests and the documentation example. No CDNsun credentials are needed. Check formatting with `cargo fmt --check` and lint with `cargo clippy --locked --all-targets -- -D warnings`.

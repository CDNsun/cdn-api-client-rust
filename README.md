# CDNsun CDN API client for Rust

A Rust client for the CDNsun CDN API.

## Requirements

Rust 1.100.1 or later with Cargo.

## Installation

Clone this repository next to your application and add these dependencies to your application's `Cargo.toml`:

```toml
[dependencies]
cdnsun = { path = "../cdn-api-client-rust" }
serde_json = "1"
```

## Authentication

Set `CDNSUN_USERNAME` and `CDNSUN_PASSWORD` to your [CDN API credentials](https://cdnsun.com/knowledgebase/api/creating-and-accessing-a-cdn-api), not your dashboard login.

## Usage

Call `get`, `post`, `put` or `delete` with a relative path and a JSON value. Pass `None` for no data. Each call returns the complete JSON response as `serde_json::Value`.

### Get CDN service reports

```rust
use cdnsun::CdnApiClient;
use serde_json::json;
use std::env;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = CdnApiClient::new(&env::var("CDNSUN_USERNAME")?, &env::var("CDNSUN_PASSWORD")?)?;
    let report = client.get("cdns/123/reports", json!({"type": "GB", "period": "24h"}))?;
    println!("{report:#}");
    Ok(())
}
```

Replace `123` with your CDN service ID. To run the example from this repository:

```sh
cargo run --example reports -- 123
```

### Purge CDN service content

Use the same client to remove files from the CDN cache:

```rust
let response = client.post("cdns/123/purge", json!({
    "purge_paths": ["/images/image1.jpg", "/images/image2.jpg"]
}))?;
```

To run the example from this repository:

```sh
cargo run --example purge -- 123 /images/image1.jpg /images/image2.jpg
```

## Error handling

The client returns an error if the request fails. API errors include the error message, HTTP status code and JSON response body, if available.

```rust
match client.get("cdns/123", None) {
    Ok(response) => println!("{response:#}"),
    Err(cdnsun::Error::Api { message, status, .. }) => eprintln!("HTTP {status}: {message}"),
    Err(error) => eprintln!("{error}"),
}
```

## API documentation

[CDNsun CDN API documentation](https://cdnsun.com/knowledgebase/api/documentation)

use cdnsun::{Client, Error, ENDPOINT};
use serde_json::{json, Value};
use std::thread;
use std::time::Duration;
use tiny_http::{Header, Request, Response, Server};

fn header<'a>(request: &'a Request, name: &'static str) -> &'a str {
    request
        .headers()
        .iter()
        .find(|h| h.field.equiv(name))
        .unwrap()
        .value
        .as_str()
}

fn exchange(
    status: u16,
    reply: &str,
    call: impl FnOnce(&Client) -> Result<Value, Error>,
) -> (String, String, String, Result<Value, Error>) {
    let server = Server::http("127.0.0.1:0").unwrap();
    let base = format!("http://{}/api", server.server_addr());
    let client = Client::with_endpoint(&base, "test-user", "test-pass").unwrap();
    let response = Response::from_string(reply).with_status_code(status);
    let worker = thread::spawn(move || {
        let mut request = server
            .recv_timeout(Duration::from_secs(5))
            .unwrap()
            .unwrap();
        assert_eq!(header(&request, "Accept"), "application/json");
        assert_eq!(header(&request, "Content-Type"), "application/json");
        assert_eq!(
            header(&request, "Authorization"),
            "Basic dGVzdC11c2VyOnRlc3QtcGFzcw=="
        );
        let method = request.method().to_string();
        let url = request.url().to_owned();
        let mut body = String::new();
        request.as_reader().read_to_string(&mut body).unwrap();
        let response = if status == 302 {
            response.with_header(Header::from_bytes("Location", "/api/second").unwrap())
        } else {
            response
        };
        request.respond(response).unwrap();
        (method, url, body)
    });
    let result = call(&client);
    let (method, url, body) = worker.join().unwrap();
    (method, url, body, result)
}

#[test]
fn reports_use_query_parameters_and_preserve_the_envelope() {
    let envelope = json!({"status":"success", "response_code":200, "data":[{"gb":1.25}]});
    let (method, url, body, result) = exchange(200, &envelope.to_string(), |client| {
        client.get("cdns/123/reports", &[("type", "GB"), ("period", "24h")])
    });
    assert_eq!(method, "GET");
    assert_eq!(url, "/api/cdns/123/reports?type=GB&period=24h");
    assert!(body.is_empty());
    assert_eq!(result.unwrap(), envelope);
}

#[test]
fn query_values_are_encoded_and_repeated_keys_survive() {
    let (_, url, _, result) = exchange(200, "[]", |client| {
        client.get("/cdns", &[("a", "+01:00"), ("a", "x & y")])
    });
    assert_eq!(url, "/api/cdns?a=%2B01%3A00&a=x+%26+y");
    assert_eq!(result.unwrap(), json!([]));
}

#[test]
fn purge_posts_a_json_array() {
    let data = json!({"purge_paths":["/images/image1.jpg", "/images/image2.jpg"]});
    let (method, url, body, result) =
        exchange(201, "{}", |c| c.post("cdns/123/purge", data.clone()));
    assert_eq!(method, "POST");
    assert_eq!(url, "/api/cdns/123/purge");
    assert_eq!(serde_json::from_str::<Value>(&body).unwrap(), data);
    assert_eq!(result.unwrap(), json!({}));
}

#[test]
fn put_sends_json() {
    let (method, url, body, result) = exchange(200, "{}", |c| c.put("cdns/123", json!({"x":1})));
    assert_eq!(method, "PUT");
    assert_eq!(url, "/api/cdns/123");
    assert_eq!(body, r#"{"x":1}"#);
    result.unwrap();
}

#[test]
fn delete_supports_an_absent_body_and_no_content_response() {
    let (method, url, body, result) = exchange(204, "", |c| c.delete("cdns/123", None));
    assert_eq!(method, "DELETE");
    assert_eq!(url, "/api/cdns/123");
    assert!(body.is_empty());
    assert_eq!(result.unwrap(), Value::Null);
}

#[test]
fn delete_preserves_an_explicit_body() {
    let (method, _, body, result) = exchange(200, "{}", |c| c.delete("cdns/123", json!({})));
    assert_eq!(method, "DELETE");
    assert_eq!(body, "{}");
    result.unwrap();
}

#[test]
fn unauthorized_preserves_json_without_logging_it() {
    let reply = r#"{"status":"error","message":"private detail"}"#;
    let (_, _, _, result) = exchange(401, reply, |c| c.get("locations", &[]));
    let error = result.unwrap_err();
    assert!(!format!("{error} {error:?}").contains("private detail"));
    match error {
        Error::Api { status, body } => {
            assert_eq!(status, 401);
            assert_eq!(body.unwrap()["message"], "private detail");
        }
        _ => panic!("expected API error"),
    }
}

#[test]
fn non_json_http_failures_keep_the_status() {
    let (_, _, _, result) = exchange(502, "bad gateway", |c| c.get("locations", &[]));
    assert!(matches!(
        result,
        Err(Error::Api {
            status: 502,
            body: None
        })
    ));
}

#[test]
fn api_failures_with_http_success_are_errors() {
    for reply in [r#"{"status":"error"}"#, r#"{"response_code":403}"#] {
        let (_, _, _, result) = exchange(200, reply, |c| c.get("locations", &[]));
        assert!(matches!(result, Err(Error::Api { status: 200, .. })));
    }
}

#[test]
fn malformed_success_is_not_an_empty_result() {
    let (_, _, _, result) = exchange(200, "not JSON", |c| c.get("locations", &[]));
    assert!(matches!(result, Err(Error::InvalidJson(_))));
}

#[test]
fn redirects_are_not_followed() {
    let (_, _, _, result) = exchange(302, "", |c| c.get("locations", &[]));
    assert!(matches!(result, Err(Error::Api { status: 302, .. })));
}

#[test]
fn credentials_and_endpoint_are_checked_before_sending() {
    assert_eq!(ENDPOINT, "https://cdnsun.com/api/");
    for (user, pass) in [("", "p"), ("u", ""), ("u:x", "p")] {
        assert!(matches!(
            Client::new(user, pass),
            Err(Error::InvalidCredentials)
        ));
    }
    for base in [
        "http://example.org/",
        "https://u:p@example.org/",
        "file:///api",
    ] {
        assert!(matches!(
            Client::with_endpoint(base, "u", "p"),
            Err(Error::InvalidEndpoint)
        ));
    }
}

#[test]
fn resources_cannot_change_the_destination() {
    let client = Client::with_endpoint("http://127.0.0.1:1/api/", "u", "p").unwrap();
    for path in [
        "",
        "/",
        "..",
        "../x",
        "%2e%2e/x",
        "//example.org",
        "https://example.org/x",
        "a/../b",
        "a?x",
        "a#x",
        "a\\b",
        "\0//example.org",
    ] {
        assert!(matches!(client.get(path, &[]), Err(Error::InvalidResource)));
    }
}

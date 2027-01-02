use std::time::Duration;

use dodopayments::{Client, ClientConfig, Error, WORKLOAD_IDENTITY_REVOKE_PATH};
use serde_json::json;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

use super::{
    api_call, client, exchange, list_payments, token_response, workload_identity, SUBJECT_TOKEN,
};

#[test]
fn api_key_with_workload_identity_is_a_config_error() {
    let result = Client::new(
        ClientConfig::new("https://test.dodopayments.com")
            .with_api_key("My API Key")
            .with_workload_identity(workload_identity()),
    );

    assert!(matches!(result, Err(Error::Config(_))));
}

#[tokio::test]
async fn exchange_invalid_grant_is_a_permission_error() {
    let server = MockServer::start().await;
    exchange()
        .respond_with(ResponseTemplate::new(403).set_body_json(json!({
            "error": "invalid_grant",
            "error_description": "no mapping matches the token claims",
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/payments"))
        .respond_with(ResponseTemplate::new(200))
        .expect(0)
        .mount(&server)
        .await;
    let client = client(&server);

    let error = client
        .send(client.request(reqwest::Method::GET, "/payments"))
        .await
        .expect_err("the exchange is refused");

    match error {
        Error::Api {
            status,
            code,
            message,
            ..
        } => {
            assert_eq!(status, 403);
            assert_eq!(code, None);
            assert_eq!(
                message,
                "invalid_grant: no mapping matches the token claims"
            );
        }
        other => panic!("unexpected error: {other}"),
    }
}

#[tokio::test]
async fn token_endpoint_errors_do_not_show_the_token() {
    let server = MockServer::start().await;
    exchange()
        .respond_with(|request: &Request| {
            ResponseTemplate::new(400).set_body_bytes(request.body.clone())
        })
        .up_to_n_times(1)
        .mount(&server)
        .await;
    exchange()
        .respond_with(token_response("access-1", 3600))
        .mount(&server)
        .await;
    api_call("access-1")
        .respond_with(ResponseTemplate::new(200))
        .mount(&server)
        .await;
    Mock::given(path(WORKLOAD_IDENTITY_REVOKE_PATH))
        .respond_with(ResponseTemplate::new(400).set_body_json(json!({
            "error": "invalid_request",
            "error_description": "cannot revoke access-1",
        })))
        .mount(&server)
        .await;
    let client = client(&server);

    let exchange_error = client
        .send(client.request(reqwest::Method::GET, "/payments"))
        .await
        .expect_err("the exchange is refused");
    list_payments(&client).await;
    let revoke_error = client
        .revoke_workload_identity()
        .await
        .expect_err("the revoke is refused");

    for (error, token) in [(exchange_error, SUBJECT_TOKEN), (revoke_error, "access-1")] {
        assert!(matches!(error, Error::Api { status: 400, .. }));
        let output = format!("{error} {error:?}");
        assert!(!output.contains(token), "{output}");
    }
}

#[tokio::test]
async fn timeout_of_the_config_applies_to_the_exchange_with_an_own_http_client() {
    let server = MockServer::start().await;
    exchange()
        .respond_with(token_response("access-1", 3600).set_delay(Duration::from_secs(60)))
        .mount(&server)
        .await;
    let config = ClientConfig::new(server.uri())
        .with_workload_identity(workload_identity())
        .with_http_client(reqwest::Client::new())
        .with_timeout(Duration::from_millis(200))
        .with_max_retries(0);
    let client = Client::new(config).expect("client builds");

    let call = client.send(client.request(reqwest::Method::GET, "/payments"));
    let error = tokio::time::timeout(Duration::from_secs(20), call)
        .await
        .expect("the call ends")
        .expect_err("no token arrives in time");

    assert!(
        matches!(&error, Error::Http(error) if error.is_timeout()),
        "{error:?}"
    );
}

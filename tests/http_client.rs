use std::time::Duration;

use dodopayments::reqwest::{self, header, Method};
use dodopayments::{Client, ClientConfig};
use wiremock::matchers::any;
use wiremock::{Mock, MockServer, ResponseTemplate};

const HEADER: &str = "value-of-a-default-header";

fn config(server: &MockServer) -> ClientConfig {
    let value = header::HeaderValue::from_static(HEADER);
    let http_client = reqwest::Client::builder()
        .default_headers([(header::USER_AGENT, value)].into_iter().collect())
        .build()
        .expect("HTTP client builds");
    ClientConfig::new(server.uri())
        .with_api_key("My API Key")
        .with_http_client(http_client)
}

async fn respond_with(response: ResponseTemplate) -> MockServer {
    let server = MockServer::start().await;
    Mock::given(any())
        .respond_with(response)
        .mount(&server)
        .await;
    server
}

#[tokio::test]
async fn own_http_client_sends_the_requests() {
    let server = respond_with(ResponseTemplate::new(200)).await;
    let client = Client::new(config(&server)).expect("client builds");

    let request = client.request(Method::GET, "/path");
    request.send().await.expect("request is sent");

    let requests = server.received_requests().await.expect("requests recorded");
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].headers["user-agent"], HEADER);
    assert_eq!(requests[0].headers["authorization"], "Bearer My API Key");
    let output = format!("{client:?}");
    assert!(!output.contains(HEADER), "{output}");
}

#[test]
fn default_timeout_is_the_one_of_the_other_libraries() {
    let config = ClientConfig::new("https://localhost");
    assert_eq!(config.timeout, Duration::from_secs(60));
}

#[tokio::test]
async fn timeout_of_the_config_applies_to_an_own_http_client() {
    let server = respond_with(ResponseTemplate::new(200).set_delay(Duration::from_secs(60))).await;
    let config = config(&server).with_timeout(Duration::from_millis(200));
    let client = Client::new(config).expect("client builds");

    let request = client.request(Method::GET, "/path");
    let error = tokio::time::timeout(Duration::from_secs(20), request.send())
        .await
        .expect("the call ends")
        .expect_err("no response arrives in time");
    assert!(error.is_timeout(), "{error:?}");
}

use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use dodopayments::{workload_identity, Client, ClientConfig, WorkloadIdentity};
use wiremock::matchers::{any, method, path};
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

fn client(server: &MockServer) -> Client {
    Client::new(ClientConfig::new(server.uri()).with_api_key("key")).expect("client builds")
}

fn unavailable() -> ResponseTemplate {
    ResponseTemplate::new(503).insert_header("retry-after-ms", "1")
}

async fn keys(server: &MockServer, request_path: &str) -> Vec<Option<String>> {
    let requests = server.received_requests().await.expect("requests recorded");
    requests
        .iter()
        .filter(|request| request.url.path() == request_path)
        .map(|request| {
            let values: Vec<_> = request
                .headers
                .get_all("x-idempotency-key")
                .iter()
                .collect();
            assert!(values.len() <= 1, "more than one key: {values:?}");
            values.first().map(|v| v.to_str().unwrap().to_string())
        })
        .collect()
}

#[tokio::test]
async fn retries_reuse_one_key_and_new_calls_get_a_new_key() {
    let server = MockServer::start().await;
    Mock::given(any())
        .respond_with(unavailable())
        .mount(&server)
        .await;
    let client = client(&server);
    let _ = client.refunds().create().body(Default::default()).await;
    let _ = client.refunds().create().body(Default::default()).await;

    let keys = keys(&server, "/refunds").await;
    assert_eq!(keys.len(), 6);
    assert!(keys.iter().all(Option::is_some), "missing key: {keys:?}");
    assert!(keys[..3].iter().all(|key| *key == keys[0]));
    assert!(keys[3..].iter().all(|key| *key == keys[3]));
    assert_ne!(keys[0], keys[3]);
}

#[tokio::test]
async fn lost_response_does_not_create_a_second_refund() {
    let server = MockServer::start().await;
    let refunds = Arc::new(Mutex::new((0u32, HashSet::new())));
    let state = refunds.clone();
    Mock::given(method("POST"))
        .and(path("/refunds"))
        .respond_with(move |request: &Request| {
            let mut state = state.lock().unwrap();
            state.0 += 1;
            let request_number = state.0;
            // Without a key, each request is a new refund.
            let key = match request.headers.get("x-idempotency-key") {
                Some(key) => key.to_str().unwrap().to_string(),
                None => format!("no key {request_number}"),
            };
            state.1.insert(key);
            let response = ResponseTemplate::new(200).set_body_json(serde_json::json!({}));
            if request_number == 1 {
                return response.set_delay(Duration::from_secs(5));
            }
            response
        })
        .mount(&server)
        .await;
    let config = ClientConfig::new(server.uri())
        .with_api_key("key")
        .with_timeout(Duration::from_millis(500));
    let client = Client::new(config).expect("client builds");
    let _ = client.refunds().create().body(Default::default()).await;

    let refunds = refunds.lock().unwrap();
    assert!(refunds.0 > 1, "the request was retried");
    assert_eq!(refunds.1.len(), 1, "refunds created");
}

#[tokio::test]
async fn get_requests_have_no_key() {
    let server = MockServer::start().await;
    Mock::given(any())
        .respond_with(ResponseTemplate::new(404))
        .mount(&server)
        .await;
    let _ = client(&server).refunds().retrieve().refund_id("id").await;
    assert_eq!(keys(&server, "/refunds/id").await, [None]);
}

#[tokio::test]
async fn caller_key_is_kept() {
    let server = MockServer::start().await;
    Mock::given(any())
        .respond_with(ResponseTemplate::new(200))
        .mount(&server)
        .await;
    let client = client(&server);
    for header in ["X-Idempotency-Key", "Idempotency-Key"] {
        let request = client
            .request(reqwest::Method::POST, "/refunds")
            .header(header, "mine");
        client.send(request).await.expect("request is sent");
    }
    assert_eq!(
        keys(&server, "/refunds").await,
        [Some("mine".to_string()), None]
    );
}

#[tokio::test]
async fn replay_after_401_reuses_the_key() {
    let server = MockServer::start().await;
    Mock::given(path("/workload-identity/token"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "access_token": "token", "expires_in": 3600
        })))
        .mount(&server)
        .await;
    Mock::given(path("/refunds"))
        .respond_with(ResponseTemplate::new(401))
        .mount(&server)
        .await;
    let identity = WorkloadIdentity::new(workload_identity::static_token("jwt"))
        .with_identity_provider_id("wip_test");
    let client = Client::new(ClientConfig::new(server.uri()).with_workload_identity(identity))
        .expect("client builds");
    let _ = client.refunds().create().body(Default::default()).await;

    let keys = keys(&server, "/refunds").await;
    assert_eq!(keys.len(), 2);
    assert!(keys[0].is_some());
    assert_eq!(keys[0], keys[1]);
}

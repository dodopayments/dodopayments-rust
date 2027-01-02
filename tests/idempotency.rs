use std::time::Duration;

use dodopayments::workload_identity::{self, WorkloadIdentity};
use dodopayments::{Client, ClientConfig, WORKLOAD_IDENTITY_TOKEN_PATH};
use reqwest::Method;
use serde_json::json;
use wiremock::matchers::{any, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const IDEMPOTENCY_HEADER: &str = "Idempotency-Key";

fn client(server: &MockServer) -> Client {
    Client::new(ClientConfig::new(server.uri()).with_api_key("My API Key")).expect("client builds")
}

fn unavailable() -> ResponseTemplate {
    ResponseTemplate::new(503).insert_header("retry-after-ms", "1")
}

async fn respond_with(server: &MockServer, response: ResponseTemplate) {
    Mock::given(any())
        .respond_with(response)
        .mount(server)
        .await;
}

/// The value of `header` in each request to `/payments`, in the order of arrival.
async fn sent(server: &MockServer, header: &str) -> Vec<Option<String>> {
    let requests = server.received_requests().await.expect("requests recorded");
    requests
        .iter()
        .filter(|request| request.url.path() == "/payments")
        .map(|request| {
            let values: Vec<_> = request.headers.get_all(header).iter().collect();
            assert!(values.len() <= 1, "more than one {header}: {values:?}");
            values
                .first()
                .map(|value| value.to_str().expect("header is text").to_string())
        })
        .collect()
}

#[tokio::test]
async fn retries_reuse_one_key_and_each_call_gets_a_new_key() {
    for method in [Method::POST, Method::PUT, Method::PATCH, Method::DELETE] {
        let server = MockServer::start().await;
        respond_with(&server, unavailable()).await;
        let client = client(&server);

        for _ in 0..2 {
            let request = client.request(method.clone(), "/payments");
            client.send(request).await.expect("request is sent");
        }

        let keys = sent(&server, IDEMPOTENCY_HEADER).await;
        assert_eq!(keys.len(), 6, "{method}: two calls with two retries each");
        assert!(keys.iter().all(Option::is_some), "{method}: {keys:?}");
        assert!(
            keys[..3].iter().all(|key| *key == keys[0]),
            "{method}: {keys:?}"
        );
        assert!(
            keys[3..].iter().all(|key| *key == keys[3]),
            "{method}: {keys:?}"
        );
        assert_ne!(keys[0], keys[3], "{method}");
    }
}

#[tokio::test]
async fn retry_after_a_lost_response_reuses_the_key() {
    let server = MockServer::start().await;
    // The server gets the request, but its first response arrives after the timeout.
    Mock::given(any())
        .respond_with(ResponseTemplate::new(200).set_delay(Duration::from_secs(5)))
        .up_to_n_times(1)
        .mount(&server)
        .await;
    respond_with(&server, ResponseTemplate::new(200)).await;
    let config = ClientConfig::new(server.uri())
        .with_api_key("My API Key")
        .with_timeout(Duration::from_millis(500));
    let client = Client::new(config).expect("client builds");

    let _ = client.send(client.request(Method::POST, "/payments")).await;

    let keys = sent(&server, IDEMPOTENCY_HEADER).await;
    assert!(keys.len() > 1, "the request was retried");
    assert!(keys[0].is_some());
    assert!(keys.iter().all(|key| *key == keys[0]), "{keys:?}");
}

#[tokio::test]
async fn replay_after_401_reuses_the_key() {
    let server = MockServer::start().await;
    Mock::given(path(WORKLOAD_IDENTITY_TOKEN_PATH))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "access_token": "access-1", "expires_in": 3600 })),
        )
        .mount(&server)
        .await;
    Mock::given(path("/payments"))
        .respond_with(ResponseTemplate::new(401))
        .mount(&server)
        .await;
    let identity = WorkloadIdentity::new(workload_identity::static_token("subject-token"))
        .with_identity_provider_id("wip_test");
    let client = Client::new(ClientConfig::new(server.uri()).with_workload_identity(identity))
        .expect("client builds");

    client
        .send(client.request(Method::POST, "/payments"))
        .await
        .expect("request is sent");

    let keys = sent(&server, IDEMPOTENCY_HEADER).await;
    assert_eq!(keys.len(), 2);
    assert!(keys[0].is_some());
    assert_eq!(keys[0], keys[1]);
}

#[tokio::test]
async fn request_with_a_streaming_body_has_a_key() {
    let server = MockServer::start().await;
    respond_with(&server, ResponseTemplate::new(200).set_body_string("body")).await;
    let client = client(&server);
    let source = client
        .send(client.request(Method::GET, "/source"))
        .await
        .expect("request is sent");

    let request = client.request(Method::POST, "/payments").body(source);
    client.send(request).await.expect("request is sent");

    let keys = sent(&server, IDEMPOTENCY_HEADER).await;
    assert_eq!(keys.len(), 1);
    assert!(keys[0].is_some());
}

#[tokio::test]
async fn get_requests_have_no_key() {
    let server = MockServer::start().await;
    respond_with(&server, unavailable()).await;
    let client = client(&server);

    client
        .send(client.request(Method::GET, "/payments"))
        .await
        .expect("request is sent");

    assert_eq!(sent(&server, IDEMPOTENCY_HEADER).await, [None, None, None]);
}

#[tokio::test]
async fn key_from_the_caller_is_kept_on_each_attempt() {
    for header in [IDEMPOTENCY_HEADER, "X-Idempotency-Key"] {
        let server = MockServer::start().await;
        respond_with(&server, unavailable()).await;
        let client = client(&server);

        let request = client
            .request(Method::POST, "/payments")
            .header(header, "mine");
        client.send(request).await.expect("request is sent");

        let mine = Some("mine".to_string());
        assert_eq!(
            sent(&server, header).await,
            [mine.clone(), mine.clone(), mine]
        );
        if header != IDEMPOTENCY_HEADER {
            assert_eq!(sent(&server, IDEMPOTENCY_HEADER).await, [None, None, None]);
        }
    }
}

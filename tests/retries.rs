mod common;

use std::future::IntoFuture;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use common::setup;
use dodopayments::{Client, ClientConfig, Error};
use wiremock::matchers::any;
use wiremock::{Mock, ResponseTemplate};

const BODY: &str = r#"{"items":[{"billing_country":"AF","brand_id":"brand_id","created_at":"2019-12-27T18:11:19.117Z","currency":"AED","customer":{"customer_id":"customer_id","email":"email","name":"name","metadata":{"foo":"string"},"phone_number":"phone_number"},"digital_products_delivered":true,"has_license_key":true,"includes_usage":true,"is_multi_subscription":true,"metadata":{"foo":"string"},"payment_id":"payment_id","payment_provider":"stripe","retry_attempt":0,"service_periods":[{"ends_at":"2019-12-27T18:11:19.117Z","proration_factor":"1","starts_at":"2019-12-27T18:11:19.117Z","subscription_id":"subscription_id"}],"subscription_ids":["string"],"total_amount":0,"card_exp_month":"card_exp_month","card_exp_year":"card_exp_year","card_last_four":"card_last_four","card_network":"card_network","card_type":"card_type","charge_type":"new","checkout_session_id":"checkout_session_id","dispute_status":"dispute_opened","invoice_id":"invoice_id","invoice_url":"invoice_url","payment_method":"payment_method","payment_method_type":"payment_method_type","refund_status":"partial","status":"succeeded","subscription_id":"subscription_id","three_ds_flow":"challenge","three_ds_status":"authenticated","three_ds_version":"three_ds_version"}]}"#;

/// How the first response of the server gets lost.
#[derive(Clone, Copy, Debug)]
enum Lost {
    BeforeTheHead,
    InTheBody,
    StalledInTheBody,
}

/// A client of a server that loses its first response and answers each later request with `BODY`,
/// and the number of requests that the server got.
fn client_of_server_that_loses(lost: Lost, max_retries: u32) -> (Client, Arc<AtomicUsize>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a port is free");
    let address = listener.local_addr().expect("the listener has an address");
    let requests = Arc::new(AtomicUsize::new(0));
    let count = Arc::clone(&requests);
    std::thread::spawn(move || {
        let length = BODY.len();
        let head = format!(
            "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {length}\r\nconnection: close\r\n\r\n"
        );
        let mut stalled = Vec::new();
        for stream in listener.incoming() {
            let mut stream = stream.expect("the client connects");
            let mut request = Vec::new();
            while !request.ends_with(b"\r\n\r\n") {
                let mut byte = [0];
                stream.read_exact(&mut byte).expect("the request arrives");
                request.push(byte[0]);
            }
            let body = match (count.fetch_add(1, Ordering::SeqCst), lost) {
                (0, Lost::BeforeTheHead) => continue,
                (0, _) => &BODY[..length / 2],
                _ => BODY,
            };
            write!(stream, "{head}{body}").expect("the response leaves");
            if matches!(lost, Lost::StalledInTheBody) {
                stalled.push(stream);
            }
        }
    });
    let config = ClientConfig::new(format!("http://{address}"))
        .with_api_key("My API Key")
        .with_timeout(Duration::from_secs(1))
        .with_max_retries(max_retries);
    (Client::new(config).expect("client builds"), requests)
}

#[tokio::test]
async fn lost_response_is_requested_again() {
    for lost in [Lost::BeforeTheHead, Lost::InTheBody, Lost::StalledInTheBody] {
        let (client, requests) = client_of_server_that_loses(lost, 1);
        let result = client.payments().list().query(serde_json::json!({})).await;
        assert!(result.is_ok(), "{lost:?}: {:?}", result.err());
        assert_eq!(requests.load(Ordering::SeqCst), 2, "{lost:?}");
    }
}

#[tokio::test]
async fn timeout_covers_the_response_body() {
    let (client, requests) = client_of_server_that_loses(Lost::StalledInTheBody, 0);
    let call = client
        .payments()
        .list()
        .query(serde_json::json!({}))
        .into_future();
    let error = tokio::time::timeout(Duration::from_secs(20), call)
        .await
        .expect("the call ends")
        .expect_err("the body does not arrive");
    assert!(
        matches!(&error, Error::Http(error) if error.is_timeout()),
        "{error:?}"
    );
    assert_eq!(requests.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn response_that_does_not_fit_the_model_is_not_requested_again() {
    let (server, client) = setup(ResponseTemplate::new(200).set_body_string("[")).await;
    let error = client
        .payments()
        .list()
        .query(serde_json::json!({}))
        .await
        .expect_err("the body is not JSON");
    assert!(
        matches!(&error, Error::Http(error) if error.is_decode()),
        "{error:?}"
    );
    let requests = server.received_requests().await.expect("requests recorded");
    assert_eq!(requests.len(), 1);
}

#[tokio::test]
async fn retry_after_that_is_not_allowed_gives_the_normal_back_off() {
    let past = "Wed, 21 Oct 2015 07:28:00 GMT";
    let calls = ["7200", "1e300", "-1", "soon", past].map(|retry_after| async move {
        let response = ResponseTemplate::new(200).set_body_raw(BODY, "application/json");
        let (server, client) = setup(response).await;
        Mock::given(any())
            .respond_with(ResponseTemplate::new(503).insert_header("retry-after", retry_after))
            .up_to_n_times(1)
            .with_priority(1)
            .mount(&server)
            .await;

        let start = Instant::now();
        let call = client
            .payments()
            .list()
            .query(serde_json::json!({}))
            .into_future();
        tokio::time::timeout(Duration::from_secs(30), call)
            .await
            .unwrap_or_else(|_| panic!("{retry_after}: the wait is too long"))
            .expect("the second attempt succeeds");
        assert!(
            start.elapsed() >= Duration::from_millis(375),
            "{retry_after}: no wait"
        );
    });
    futures::future::join_all(calls).await;
}

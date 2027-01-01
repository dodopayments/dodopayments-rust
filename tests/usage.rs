use dodopayments::Client;
use wiremock::matchers::any;
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn usage() {
    let server = MockServer::start().await;
    Mock::given(any())
        .respond_with(ResponseTemplate::new(200))
        .mount(&server)
        .await;
    std::env::set_var("DODO_PAYMENTS_API_KEY", "My API Key");
    std::env::set_var("DODO_PAYMENTS_BASE_URL", server.uri());

    let client = Client::from_env().expect("client builds");
    let request = client.request(reqwest::Method::GET, "/path");
    request.send().await.expect("request is sent");

    let requests = server.received_requests().await.expect("requests recorded");
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].url.path(), "/path");
    assert_eq!(requests[0].headers["authorization"], "Bearer My API Key");
}

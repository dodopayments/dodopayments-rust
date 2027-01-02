use dodopayments::{Client, ClientConfig};
use wiremock::matchers::any;
use wiremock::{Mock, MockServer, ResponseTemplate};

/// A server that gives `response` to each request, and its client.
pub async fn setup(response: ResponseTemplate) -> (MockServer, Client) {
    let server = MockServer::start().await;
    Mock::given(any())
        .respond_with(response)
        .mount(&server)
        .await;
    let client = Client::new(ClientConfig::new(server.uri()).with_api_key("My API Key"))
        .expect("client builds");
    (server, client)
}

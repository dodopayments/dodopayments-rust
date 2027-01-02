# Dodo Payments Rust API library

The Dodo Payments Rust library provides convenient access to the Dodo Payments REST API from applications written in Rust.

The REST API documentation can be found on [docs.dodopayments.com](https://docs.dodopayments.com/api-reference/introduction). The full API of this library can be found in [api.md](api.md).

## Installation

```sh
cargo add dodopayments serde_json futures
cargo add tokio --features full
```

Or add it to your `Cargo.toml` manually:

<!-- x-release-please-start-version -->

```toml
[dependencies]
dodopayments = "2.0.0"
tokio = { version = "1", features = ["full"] }
serde_json = "1"
futures = "0.3"
```

<!-- x-release-please-end -->

## Requirements

Rust 1.85 or later.

Rust 1.88 or later needs no setup. On Rust 1.85 to 1.87, some of the newest dependencies do not build. Set `edition = "2024"` or `resolver = "3"` in your `Cargo.toml`, so that Cargo selects older ones.

## Usage

The client reads your API key from the `DODO_PAYMENTS_API_KEY` environment variable by default:

```rust
use dodopayments::Client;

#[tokio::main]
async fn main() -> dodopayments::Result<()> {
    let client = Client::from_env()?;
    let result = client
        .checkout_sessions()
        .create()
        .body(dodopayments::models::CheckoutSessionsCreateParams {
                product_cart: Some(vec![dodopayments::models::ProductItemReq {
                    product_id: "product_id".to_string(),
                    quantity: 0,
                    ..Default::default()
                }]),
                ..Default::default()
            })
        .await?;
    println!("{result:?}");
    Ok(())
}
```

You can also configure the client explicitly. `Client::new` returns a `Result`:

```rust
use dodopayments::{Client, ClientConfig};

fn client() -> dodopayments::Result<Client> {
    Client::new(ClientConfig::new("https://live.dodopayments.com").with_api_key("My API Key"))
}
```

### Pagination

List endpoints return a typed page whose `items` field holds the current page of results. Fetch the next page with `get_next_page`, or stream every item across all pages with `into_stream`:

```rust
use futures::StreamExt;

let mut items = Box::pin(client
    .payments()
    .list()
    .query(serde_json::json!({}))
    .await?.into_stream());
while let Some(item) = items.next().await {
    let item = item?;
    println!("{item:?}");
}
```

Or advance one page at a time:

```rust
let mut page = client
    .payments()
    .list()
    .query(serde_json::json!({}))
    .await?;
loop {
    for item in &page.items {
        println!("{item:?}");
    }
    match page.get_next_page().await? {
        Some(next) => page = next,
        None => break,
    }
}
```

### Updates

An update keeps each field that you do not set. In a field with two options, `Some(None)` sends `null`, which clears a field that can be empty. `Some(Some(value))` sends a new value:

```rust
let subscription_id = "subscription_id";
let result = client
    .subscriptions()
    .update()
    .subscription_id(subscription_id)
    .body(dodopayments::models::SubscriptionsUpdateParams {
        customer_business_name: Some(None),
        ..Default::default()
    })
    .await?;
```

### Webhooks

`unwrap` checks the signature and the age of a webhook, and returns its event. Give it the body exactly as it arrived, not JSON that you parsed and wrote again. The key is the last argument. With `None`, the client reads it from the `DODO_PAYMENTS_WEBHOOK_KEY` environment variable:

```rust
use dodopayments::models::WebhookEvent;

// In axum, for example, `headers` is a `HeaderMap` and `body` is a `Bytes`.
match client.webhooks().unwrap(&body, &headers, None)? {
    WebhookEvent::AbandonedCheckoutDetected(event) => println!("{event:?}"),
    WebhookEvent::Unknown(event) => println!("unknown event type: {}", event["type"]),
    _ => {}
}
```

If `unwrap` returns an error, do not process the webhook. `Error::Webhook` means that the webhook is not valid: answer with a `400`. `Error::Config` means that your key is not valid.

### Handling errors

Every method returns a `dodopayments::Result<T>`. Failures are represented by the `dodopayments::Error` enum. An error of the API has the `code` of the response, or `None` if the response has no code:

```rust
let result = client
    .checkout_sessions()
    .create()
    .body(dodopayments::models::CheckoutSessionsCreateParams {
            product_cart: Some(vec![dodopayments::models::ProductItemReq {
                product_id: "product_id".to_string(),
                quantity: 0,
                ..Default::default()
            }]),
            ..Default::default()
        })
    .await;

match result {
    Ok(value) => println!("{value:?}"),
    Err(dodopayments::Error::Api { code, .. }) if code.as_deref() == Some("NOT_FOUND") => {
        eprintln!("no such object");
    }
    Err(dodopayments::Error::Api { status, message, .. }) => {
        eprintln!("API returned {status}: {message}");
    }
    Err(err) => eprintln!("request failed: {err}"),
}
```

`Error::Api` also has the `headers` and the `body` of the response. `Error::Decode` means that a success response does not fit its model, and `Error::Http` that no complete response arrived.

### Idempotency

Each call that is not a `GET` sends an idempotency key, and the retries of the call send the same key. If your own code can repeat a call, set the key yourself, so that the operation runs only once:

```rust
let result = client
    .checkout_sessions()
    .create()
    .body(Default::default())
    .idempotency_key("order-1234")
    .await?;
```

### Timeouts

The default request timeout is 60 seconds. Override it per client:

```rust
use std::time::Duration;
use dodopayments::{Client, ClientConfig};

let client = Client::new(
    ClientConfig::new("https://live.dodopayments.com")
        .with_api_key("My API Key")
        .with_timeout(Duration::from_secs(30)),
)?;
```

### HTTP client and TLS

The client uses `rustls` and trusts the certificates of your system. A minimal container image has none, so install its `ca-certificates` package. To use the TLS library of the system in place of `rustls`, select the `native-tls` feature:

```sh
cargo add dodopayments --no-default-features --features native-tls
```

To trust one more certificate, or to set a proxy or a connect timeout, give the client your own `reqwest` client. The timeout of the config still applies to each request:

```rust
use dodopayments::{reqwest, Client, ClientConfig};

let pem = std::fs::read("company-ca.pem").expect("the certificate file exists");
let http_client = reqwest::Client::builder()
    .tls_certs_merge([reqwest::Certificate::from_pem(&pem)?])
    .build()?;
let client = Client::new(ClientConfig::from_env()?.with_http_client(http_client))?;
```

### Environments

| Name        | Base URL                      |
| ----------- | ----------------------------- |
| `live_mode` | https://live.dodopayments.com |
| `test_mode` | https://test.dodopayments.com |

The default base URL is `https://live.dodopayments.com`. Select another environment with the `Environment` enum instead of hard-coding URLs:

```rust
use dodopayments::{Client, ClientConfig, Environment};

let client = Client::new(
    ClientConfig::from_environment(Environment::TestMode).with_api_key("My API Key"),
)?;
```

To keep reading the API key from `DODO_PAYMENTS_API_KEY` via `from_env()` while targeting a non-default environment, override it on the config:

```rust
use dodopayments::{Client, ClientConfig, Environment};

let client = Client::new(ClientConfig::from_env()?.with_environment(Environment::TestMode))?;
```

Alternatively, `Client::from_env()` uses the default base URL unless you set the `DODO_PAYMENTS_BASE_URL` environment variable, e.g. `DODO_PAYMENTS_BASE_URL=https://test.dodopayments.com` to target `test_mode`.

### Workload identity

The client can exchange an OIDC token from the platform that runs your code for a short-lived access token, in place of an API key:

```rust
use dodopayments::workload_identity;
use dodopayments::{Client, ClientConfig, WorkloadIdentity};

let client = Client::new(
    ClientConfig::new("https://live.dodopayments.com").with_workload_identity(
        WorkloadIdentity::new(workload_identity::github_actions(None))
            .with_identity_provider_id("wip_..."),
    ),
)?;
```

- Subject token sources in `workload_identity`: `github_actions`, `gitlab`, `terraform_cloud`, `gcp`, `vercel`, `vercel_with_audience`, `kubernetes`, `file`, `aws` (your function), `static_token`, and `auto`. `SubjectTokenSource::from_fn` accepts any async function.
- `vercel` reads `VERCEL_OIDC_TOKEN_FILE` or `VERCEL_OIDC_TOKEN`. It exchanges that token at Vercel for a token with the Dodo Payments audience. The Dodo Payments API accepts only that audience.
- Without `with_identity_provider_id`, the client reads `DODO_PAYMENTS_IDENTITY_PROVIDER_ID`. If `DODO_PAYMENTS_API_KEY` is not set or is empty, and `DODO_PAYMENTS_IDENTITY_PROVIDER_ID` is set, `Client::from_env()` uses workload identity with `auto()`.
- The client gets a new access token when 5 minutes or less remain. Concurrent requests share one exchange. After a `401`, the client gets a new token and retries the request once.
- `client.revoke_workload_identity().await?` revokes the cached access token and clears the cache.
- Do not set `with_api_key` and `with_workload_identity` together. `Client::new` returns `Error::Config`.
- `client.request(...)` does not add the access token. Send the request with `client.send(request).await?`.

### Undocumented endpoints

To call an endpoint not yet exposed as a typed method, use the low-level `request` builder, which applies authentication and the base URL. Send the request with `client.send`, which adds the retries, the idempotency key and the workload identity access token:

```rust
use dodopayments::reqwest::Method;

let request = client.request(Method::GET, "/some/path");
let response = client.send(request).await?;
println!("{}", response.status());
```

`client.send` returns each response as it is, so check its status. An error status is not an `Err`.

## Upgrade to 2.0

Version 2.0 needs Rust 1.85 or later. These changes can break code that you wrote for 1.x.

### Structs of a request

End each struct with `..Default::default()`. Your code then still compiles when a later version adds a field. An optional field that you do not set is not sent. In some structs, 1.x sent it as `null`.

```rust,ignore
// 1.x
let item = dodopayments::models::ProductItemReq {
    product_id: "pdt_1".to_string(),
    quantity: 1,
    addons: None,
    amount: None,
    credit_entitlements: None,
};
```

```rust
// 2.0
let item = dodopayments::models::ProductItemReq {
    product_id: "pdt_1".to_string(),
    quantity: 1,
    ..Default::default()
};
```

### Updates

A field of an update that can be `null` has two options. `Some(None)` clears it, which 1.x could not do.

```rust,ignore
// 1.x
let body = dodopayments::models::SubscriptionsUpdateParams {
    customer_name: Some("Jane".to_string()),
    ..Default::default()
};
```

```rust
// 2.0
let body = dodopayments::models::SubscriptionsUpdateParams {
    customer_name: Some(Some("Jane".to_string())),
    ..Default::default()
};
```

### Structs of a response, and enums

Structs that the API returns and all enums can get more fields and values. Give each `match` a `_` arm. If your tests build a response, build it from JSON.

```rust,ignore
// 1.x
use dodopayments::models::{CollectionMethod, CustomerLimitedDetails};

fn is_automatic(method: CollectionMethod) -> bool {
    match method {
        CollectionMethod::AutoCharge => true,
        CollectionMethod::Manual | CollectionMethod::Unknown => false,
    }
}

let customer = CustomerLimitedDetails {
    customer_id: "cus_1".to_string(),
    email: "jane@example.com".to_string(),
    name: "Jane".to_string(),
    metadata: None,
    phone_number: None,
};
```

```rust
// 2.0
use dodopayments::models::{CollectionMethod, CustomerLimitedDetails};

fn is_automatic(method: CollectionMethod) -> bool {
    match method {
        CollectionMethod::AutoCharge => true,
        _ => false,
    }
}

let customer: CustomerLimitedDetails = serde_json::from_value(serde_json::json!({
    "customer_id": "cus_1",
    "email": "jane@example.com",
    "name": "Jane",
}))?;
```

### Errors

`Error::Api` has more fields, and a later version can add more. Its `message` is now the message of the response, and `body` has the full text. A response that does not fit its model is `Error::Decode`, not `Error::Http`. A webhook that is not valid is `Error::Webhook`, not `Error::Config`.

```rust,ignore
// 1.x
use dodopayments::Error;

fn describe(error: Error) -> String {
    match error {
        Error::Api { status, message } => format!("{status}: {message}"),
        Error::Http(error) if error.is_decode() => format!("unexpected response: {error}"),
        Error::Config(reason) => format!("webhook or configuration not valid: {reason}"),
        error => error.to_string(),
    }
}
```

```rust
// 2.0
use dodopayments::Error;

fn describe(error: Error) -> String {
    match error {
        Error::Api { status, body, .. } => format!("{status}: {body}"),
        Error::Decode(error) => format!("unexpected response: {error}"),
        Error::Webhook(reason) => format!("webhook not valid: {reason}"),
        Error::Config(reason) => format!("configuration not valid: {reason}"),
        error => error.to_string(),
    }
}
```

### Client settings

Build a `ClientConfig` with its methods. The default timeout is 60 seconds. In 1.x it was 30 seconds.

```rust,ignore
// 1.x
let config = dodopayments::ClientConfig {
    base_url: "https://test.dodopayments.com".to_string(),
    api_key: Some("My API Key".to_string()),
    workload_identity: None,
    timeout: std::time::Duration::from_secs(30),
    max_retries: 2,
};
```

```rust
// 2.0
let config = dodopayments::ClientConfig::new("https://test.dodopayments.com")
    .with_api_key("My API Key")
    .with_timeout(std::time::Duration::from_secs(30));
```

### reqwest and TLS

The library uses `reqwest` 0.13. Its types are not those of 0.12, so take them from this library. The client trusts the certificates of your system. In 1.x, the library contained its own list. In a container image without certificates, `Client::new` now returns an error, so install `ca-certificates` there. See [HTTP client and TLS](#http-client-and-tls).

```rust,ignore
// 1.x
let response: reqwest::Response = client
    .request(reqwest::Method::GET, "/some/path")
    .send()
    .await?;
```

```rust
// 2.0
use dodopayments::reqwest;

let response: reqwest::Response = client
    .request(reqwest::Method::GET, "/some/path")
    .send()
    .await?;
```

### Webhook events

`WebhookEvent` replaces `UnwrapWebhookEvent` and `UnsafeUnwrapWebhookEvent`, which could give an event the model of another event.

```rust,ignore
// 1.x
let event: dodopayments::models::UnwrapWebhookEvent = serde_json::from_slice(&body)?;
```

```rust
// 2.0
let event: dodopayments::models::WebhookEvent = client.webhooks().unwrap(&body, &headers, None)?;
```

## Semantic versioning

This package follows [SemVer](https://semver.org/spec/v2.0.0.html) conventions. Breaking changes are released in major versions; minor and patch versions remain backwards compatible.

A minor version can add fields to structs and variants to enums. End each struct expression with `..Default::default()`, and give each `match` a `_` arm, so that your code still compiles.

We take backwards compatibility seriously and work hard to ensure that breaking changes are clearly communicated in the [changelog](CHANGELOG.md).

## Contributing

See [the contributing documentation](./CONTRIBUTING.md).

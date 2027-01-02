mod common;

use common::setup;
use dodopayments::Error;
use wiremock::ResponseTemplate;

/// The parameters of a query string, in an order that does not depend on the request.
fn sorted(query: &str) -> Vec<&str> {
    let mut params: Vec<_> = query.split('&').collect();
    params.sort_unstable();
    params
}

#[tokio::test]
async fn path_parameter_stays_in_one_segment() {
    let (server, client) = setup(ResponseTemplate::new(400)).await;
    let values = [
        ("../x", "..%2Fx"),
        ("a/b", "a%2Fb"),
        ("a?b#c", "a%3Fb%23c"),
        ("%2e%2e", "%252e%252e"),
        ("é 1", "%C3%A9%201"),
        ("id_1-a.b~", "id_1-a.b~"),
    ];
    for (id, _) in values {
        let result = client.checkout_sessions().retrieve().id(id).await;
        assert!(matches!(result, Err(Error::Api { status: 400, .. })));
    }

    let requests = server.received_requests().await.expect("requests recorded");
    let paths: Vec<_> = requests.iter().map(|request| request.url.path()).collect();
    let expected = values.map(|(_, segment)| "/checkouts/{id}".replace("{id}", segment));
    assert_eq!(paths, expected);
}

#[tokio::test]
async fn empty_path_parameter_and_dot_segments_send_no_request() {
    let (server, client) = setup(ResponseTemplate::new(400)).await;
    for id in ["", ".", ".."] {
        let result = client.checkout_sessions().retrieve().id(id).await;
        match id {
            "" => assert!(matches!(result, Err(Error::MissingPathParam { .. }))),
            _ => assert!(matches!(result, Err(Error::Config(_)))),
        }
    }

    let requests = server.received_requests().await.expect("requests recorded");
    assert!(requests.is_empty());
}

#[tokio::test]
async fn idempotency_key_of_the_caller_is_sent_on_each_attempt() {
    let unavailable = ResponseTemplate::new(503).insert_header("retry-after-ms", "1");
    let (server, client) = setup(unavailable).await;
    for idempotency_key in ["mine", ""] {
        let result = client
            .checkout_sessions()
            .create()
            .body(Default::default())
            .idempotency_key(idempotency_key)
            .await;
        assert!(matches!(result, Err(Error::Api { status: 503, .. })));
    }

    let requests = server.received_requests().await.expect("requests recorded");
    let keys: Vec<_> = requests
        .iter()
        .map(|request| {
            request.headers["X-Idempotency-Key"]
                .to_str()
                .expect("key is text")
        })
        .collect();
    assert_eq!(keys.len(), 6, "two calls with two retries each");
    assert_eq!(keys[..3], ["mine"; 3]);
    // An empty key counts as not set, so the client adds its own.
    assert!(!keys[3].is_empty() && keys[3] != "mine");
    assert_eq!(keys[3..], [keys[3]; 3]);
}

#[tokio::test]
async fn required_header_is_sent_and_a_call_without_it_sends_no_request() {
    let (server, client) = setup(ResponseTemplate::new(400)).await;
    let invoice_id = "invoice_id";

    let missing = client
        .invoices()
        .update()
        .invoice_id(invoice_id)
        .body(Default::default())
        .await;
    assert!(matches!(missing, Err(Error::Config(_))));
    let if_match = "";
    let empty = client
        .invoices()
        .update()
        .invoice_id(invoice_id)
        .if_match(if_match)
        .body(Default::default())
        .await;
    assert!(matches!(empty, Err(Error::Config(_))));
    let if_match = 7;
    let sent = client
        .invoices()
        .update()
        .invoice_id(invoice_id)
        .if_match(if_match)
        .body(Default::default())
        .await;
    assert!(matches!(sent, Err(Error::Api { status: 400, .. })));

    let requests = server.received_requests().await.expect("requests recorded");
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].headers["If-Match"], "7");
}

#[tokio::test]
async fn update_sends_null_to_clear_a_field_and_leaves_out_a_field_that_is_not_set() {
    use dodopayments::models::SubscriptionsUpdateParams;

    let (server, client) = setup(ResponseTemplate::new(400)).await;
    let subscription_id = "subscription_id";
    let expected = [
        serde_json::json!({"customer_business_name":null}),
        serde_json::json!({"customer_business_name":"a"}),
        serde_json::json!({}),
    ];
    let typed = [Some(None), Some(Some("a".to_string())), None].map(|customer_business_name| {
        SubscriptionsUpdateParams {
            customer_business_name,
            ..Default::default()
        }
    });
    let parsed = expected
        .clone()
        .map(|json| serde_json::from_value(json).expect("body parses"));
    for body in typed.into_iter().chain(parsed) {
        let result = client
            .subscriptions()
            .update()
            .subscription_id(subscription_id)
            .body(body)
            .await;
        assert!(matches!(result, Err(Error::Api { status: 400, .. })));
    }

    let requests = server.received_requests().await.expect("requests recorded");
    let sent: Vec<serde_json::Value> = requests
        .iter()
        .map(|request| request.body_json().expect("body is JSON"))
        .collect();
    assert_eq!(sent, [expected.clone(), expected].concat());
}

/// The JSON `sent`, and the JSON that the model `T` of it gives.
fn written<T: serde::de::DeserializeOwned + serde::Serialize>(
    sent: serde_json::Value,
) -> (serde_json::Value, serde_json::Value) {
    let model: T = serde_json::from_value(sent.clone()).expect("model parses");
    (sent, serde_json::to_value(model).expect("model serializes"))
}

#[test]
fn optional_field_of_a_model_in_a_request_is_left_out_if_it_is_not_set() {
    use dodopayments::models::*;

    for (expected, written) in [
        written::<CheckoutAddon>(serde_json::json!({"addon_id":"addon_id","quantity":0})),
        written::<CheckoutSessionBillingAddress>(serde_json::json!({"country":"AF"})),
        written::<CheckoutSessionCustomization>(serde_json::json!({})),
        written::<CheckoutSessionFlags>(serde_json::json!({})),
        written::<CheckoutSessionRequest>(
            serde_json::json!({"product_cart":[{"product_id":"product_id","quantity":0}]}),
        ),
        written::<CustomField>(
            serde_json::json!({"field_type":"text","key":"key","label":"label"}),
        ),
        written::<ProductItemReq>(serde_json::json!({"product_id":"product_id","quantity":0})),
        written::<SubscriptionData>(serde_json::json!({})),
        written::<ThemeConfig>(serde_json::json!({})),
        written::<ThemeModeConfig>(serde_json::json!({})),
        written::<BillingAddress>(serde_json::json!({"country":"AF"})),
        written::<NewCustomer>(serde_json::json!({"email":"email"})),
        written::<OneTimeProductCartItem>(
            serde_json::json!({"product_id":"product_id","quantity":0}),
        ),
        written::<OnDemandSubscription>(serde_json::json!({"mandate_only":true})),
        written::<UpdateSubscriptionPlanReq>(
            serde_json::json!({"product_id":"product_id","proration_billing_mode":"prorated_immediately","quantity":0}),
        ),
        written::<EvidenceFileInput>(
            serde_json::json!({"file_id":"182bd5e5-6e1a-4fe4-a799-aa6d9a6ab26e","file_name":"file_name"}),
        ),
        written::<AddMeterToPrice>(serde_json::json!({"meter_id":"meter_id"})),
        written::<AttachCreditEntitlement>(
            serde_json::json!({"credit_entitlement_id":"credit_entitlement_id","credits_amount":"credits_amount"}),
        ),
        written::<AddonPriceTier>(serde_json::json!({"min":0,"unit_price":0})),
        written::<EventInput>(
            serde_json::json!({"customer_id":"customer_id","event_id":"event_id","event_name":"event_name"}),
        ),
        written::<MeterAggregation>(serde_json::json!({"type":"count"})),
        written::<AutoTopUpRequest>(serde_json::json!({"enabled":true})),
        written::<GroupProduct>(serde_json::json!({"product_id":"product_id"})),
        written::<ProductCollectionGroupDetails>(
            serde_json::json!({"products":[{"product_id":"product_id"}]}),
        ),
    ] {
        assert_eq!(written, expected);
    }
}

#[tokio::test]
async fn query_list_is_sent_as_one_parameter_for_each_value() {
    let (server, client) = setup(ResponseTemplate::new(400)).await;
    let queries = [
        (
            serde_json::json!({"billing_country":["a","b&c"],"limit":10}),
            "billing_country=a&billing_country=b%26c&limit=10",
        ),
        (
            serde_json::json!({"billing_country":["a",null],"other":null}),
            "billing_country=a",
        ),
        (serde_json::json!({"billing_country":[]}), ""),
        (
            serde_json::json!([["billing_country", "a"], ["billing_country", "b"]]),
            "billing_country=a&billing_country=b",
        ),
        (serde_json::json!(null), ""),
    ];
    for (query, _) in queries.clone() {
        let result = client.payments().list().query(query).await;
        assert!(matches!(result, Err(Error::Api { status: 400, .. })));
    }

    let requests = server.received_requests().await.expect("requests recorded");
    let sent: Vec<_> = requests
        .iter()
        .map(|request| sorted(request.url.query().unwrap_or("")))
        .collect();
    assert_eq!(sent, queries.map(|(_, expected)| sorted(expected)));
}

#[tokio::test]
async fn next_page_has_the_query_of_the_first_page() {
    let page = serde_json::json!({"items":[{"billing_country":"AF","brand_id":"brand_id","created_at":"2019-12-27T18:11:19.117Z","currency":"AED","customer":{"customer_id":"customer_id","email":"email","name":"name","metadata":{"foo":"string"},"phone_number":"phone_number"},"digital_products_delivered":true,"has_license_key":true,"includes_usage":true,"is_multi_subscription":true,"metadata":{"foo":"string"},"payment_id":"payment_id","payment_provider":"stripe","retry_attempt":0,"service_periods":[{"ends_at":"2019-12-27T18:11:19.117Z","proration_factor":"1","starts_at":"2019-12-27T18:11:19.117Z","subscription_id":"subscription_id"}],"subscription_ids":["string"],"total_amount":0,"card_exp_month":"card_exp_month","card_exp_year":"card_exp_year","card_last_four":"card_last_four","card_network":"card_network","card_type":"card_type","charge_type":"new","checkout_session_id":"checkout_session_id","dispute_status":"dispute_opened","invoice_id":"invoice_id","invoice_url":"invoice_url","payment_method":"payment_method","payment_method_type":"payment_method_type","refund_status":"partial","status":"succeeded","subscription_id":"subscription_id","three_ds_flow":"challenge","three_ds_status":"authenticated","three_ds_version":"three_ds_version"}]});
    let (server, client) = setup(ResponseTemplate::new(200).set_body_json(page)).await;
    for query in [
        serde_json::json!({"billing_country":["a","b"],"page_number":4}),
        serde_json::json!([
            ["billing_country", "a"],
            ["billing_country", "b"],
            ["page_number", 4]
        ]),
    ] {
        let first = client
            .payments()
            .list()
            .query(query)
            .await
            .expect("first page");
        first.get_next_page().await.expect("next page");
    }

    let requests = server.received_requests().await.expect("requests recorded");
    let sent: Vec<_> = requests
        .iter()
        .map(|request| sorted(request.url.query().unwrap_or("")))
        .collect();
    let pages = [
        "billing_country=a&billing_country=b&page_number=4",
        "billing_country=a&billing_country=b&page_number=5",
    ]
    .map(sorted);
    assert_eq!(sent, [pages.clone(), pages].concat());
}

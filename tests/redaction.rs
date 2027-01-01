use dodopayments::{Client, ClientConfig};
use wiremock::matchers::any;
use wiremock::{Mock, MockServer, ResponseTemplate};

const HIDDEN: &str = "hidden-value";

#[tokio::test]
async fn debug_output_has_no_api_key_and_no_password() {
    let server = MockServer::start().await;
    Mock::given(any())
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"items":[{"billing_country":"AF","brand_id":"brand_id","created_at":"2019-12-27T18:11:19.117Z","currency":"AED","customer":{"customer_id":"customer_id","email":"email","name":"name","metadata":{"foo":"string"},"phone_number":"phone_number"},"digital_products_delivered":true,"has_license_key":true,"includes_usage":true,"is_multi_subscription":true,"metadata":{"foo":"string"},"payment_id":"payment_id","payment_provider":"stripe","retry_attempt":0,"service_periods":[{"ends_at":"2019-12-27T18:11:19.117Z","proration_factor":"1","starts_at":"2019-12-27T18:11:19.117Z","subscription_id":"subscription_id"}],"subscription_ids":["string"],"total_amount":0,"card_exp_month":"card_exp_month","card_exp_year":"card_exp_year","card_last_four":"card_last_four","card_network":"card_network","card_type":"card_type","charge_type":"new","checkout_session_id":"checkout_session_id","dispute_status":"dispute_opened","invoice_id":"invoice_id","invoice_url":"invoice_url","payment_method":"payment_method","payment_method_type":"payment_method_type","refund_status":"partial","status":"succeeded","subscription_id":"subscription_id","three_ds_flow":"challenge","three_ds_status":"authenticated","three_ds_version":"three_ds_version"}]})))
        .mount(&server)
        .await;
    let base_url = server.uri().replace("://", &format!("://user:{HIDDEN}@"));
    let config = ClientConfig::new(base_url).with_api_key(HIDDEN);
    let client = Client::new(config.clone()).expect("client builds");
    let page = client
        .payments()
        .list()
        .query(serde_json::json!({}))
        .await
        .expect("first page");

    for (number, output) in [
        format!("{config:?}"),
        format!("{client:#?}"),
        format!("{:?}", client.payments()),
        format!("{:?}", client.payments().list()),
        format!("{:?}", client.request(reqwest::Method::GET, "/")),
        format!("{page:?}"),
    ]
    .iter()
    .enumerate()
    {
        assert!(
            !output.contains(HIDDEN),
            "output {number} shows a credential"
        );
    }
}

#[test]
fn debug_output_shows_the_base_url_without_its_password() {
    for (base_url, shown) in [
        (
            "https://user:hidden@localhost/v1",
            "https://user:[REDACTED]@localhost/v1",
        ),
        (
            "https://user:hid:d/e@n@localhost",
            "https://user:[REDACTED]@localhost",
        ),
        ("user:hidden@localhost", "user:[REDACTED]@localhost"),
        ("https://user@localhost:8080", "https://user@localhost:8080"),
        ("https://localhost:8080/v1", "https://localhost:8080/v1"),
    ] {
        let output = format!("{:?}", ClientConfig::new(base_url));
        assert!(
            output.contains(&format!("base_url: {shown:?},")),
            "{output}"
        );
    }
}

/// The debug output of the model `T` with the fields in `json`.
fn debug<T: serde::de::DeserializeOwned + std::fmt::Debug>(json: serde_json::Value) -> String {
    format!(
        "{:?}",
        serde_json::from_value::<T>(json).expect("model parses")
    )
}

#[test]
fn debug_output_of_a_model_has_no_sensitive_value() {
    use dodopayments::models::*;

    for output in [
        debug::<CheckoutSessionResponse>(
            serde_json::json!({"session_id":"session_id","client_secret":"hidden-value"}),
        ),
        debug::<CreateNewCustomer>(
            serde_json::json!({"email":"email","name":"name","phone_number":"hidden-value"}),
        ),
        debug::<CustomerLimitedDetails>(
            serde_json::json!({"customer_id":"customer_id","email":"email","name":"name","phone_number":"hidden-value"}),
        ),
        debug::<NewCustomer>(serde_json::json!({"email":"email","phone_number":"hidden-value"})),
        debug::<PaymentCreateResponse>(
            serde_json::json!({"client_secret":"hidden-value","customer":{"customer_id":"customer_id","email":"email","name":"name"},"metadata":{"foo":"string"},"payment_id":"payment_id","total_amount":0}),
        ),
        debug::<SubscriptionCreateResponse>(
            serde_json::json!({"addons":[{"addon_id":"addon_id","quantity":0}],"customer":{"customer_id":"customer_id","email":"email","name":"name"},"metadata":{"foo":"string"},"payment_id":"payment_id","payment_method_required":true,"recurring_pre_tax_amount":0,"subscription_id":"subscription_id","client_secret":"hidden-value"}),
        ),
        debug::<SubscriptionChangePlanResponse>(
            serde_json::json!({"client_secret":"hidden-value"}),
        ),
        debug::<SubscriptionUpdatePaymentMethodResponse>(
            serde_json::json!({"client_secret":"hidden-value"}),
        ),
        debug::<LicenseKey>(
            serde_json::json!({"id":"lic_123","brand_id":"brand_id","business_id":"business_id","created_at":"2024-01-01T00:00:00Z","customer_id":"cus_123","instances_count":0,"key":"hidden-value","product_id":"product_id","source":"auto","status":"active"}),
        ),
        debug::<Customer>(
            serde_json::json!({"business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","customer_id":"customer_id","email":"email","name":"name","phone_number":"hidden-value"}),
        ),
        debug::<WebhookRetrieveSecretResponse>(serde_json::json!({"secret":"hidden-value"})),
        debug::<LicenseKeyGrant>(
            serde_json::json!({"id":"id","activations_used":0,"key":"hidden-value","status":"active"}),
        ),
        debug::<AppInstallationRetrieveSettingsResponse>(
            serde_json::json!({"action_needed":true,"app_id":"app_id","installation_id":"installation_id","invalid_keys":["string"],"secrets":{"key":"hidden-value"},"values":{}}),
        ),
        debug::<LicensesActivateParams>(serde_json::json!({"license_key":"hidden-value"})),
        debug::<LicensesDeactivateParams>(serde_json::json!({"license_key":"hidden-value"})),
        debug::<LicensesValidateParams>(serde_json::json!({"license_key":"hidden-value"})),
        debug::<LicenseKeysCreateParams>(serde_json::json!({"key":"hidden-value"})),
        debug::<CustomersCreateParams>(serde_json::json!({"phone_number":"hidden-value"})),
        debug::<CustomersUpdateParams>(serde_json::json!({"phone_number":"hidden-value"})),
        debug::<WebhooksCreateParams>(serde_json::json!({"headers":{"key":"hidden-value"}})),
        debug::<WebhooksHeadersUpdateParams>(serde_json::json!({"headers":{"key":"hidden-value"}})),
        debug::<EntitlementsGrantsFulfillLicenseKeyParams>(
            serde_json::json!({"key":"hidden-value"}),
        ),
    ] {
        assert!(!output.contains(HIDDEN), "{output}");
        assert!(output.contains("[REDACTED]"), "{output}");
    }
}

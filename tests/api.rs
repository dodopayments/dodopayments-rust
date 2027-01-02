mod common;

use common::setup;
use serde_json::Value;
use wiremock::{MockServer, ResponseTemplate};

/// What the only request of a call must contain.
struct Expected<'a> {
    method: &'a str,
    path: &'a str,
    query: &'a [(&'a str, &'a str)],
    headers: &'a [(&'a str, &'a str)],
    body: Option<&'a str>,
}

async fn assert_request(server: &MockServer, expected: Expected<'_>) {
    let requests = server.received_requests().await.expect("requests recorded");
    let [request] = requests.as_slice() else {
        panic!("expected one request, got {}", requests.len());
    };
    assert_eq!(request.method.as_str(), expected.method);
    assert_eq!(request.url.path(), expected.path);
    let mut query: Vec<_> = request.url.query_pairs().collect();
    query.sort();
    let mut expected_query = expected.query.to_vec();
    expected_query.sort_unstable();
    let query: Vec<_> = query
        .iter()
        .map(|(name, value)| (&**name, &**value))
        .collect();
    assert_eq!(query, expected_query);
    assert_eq!(request.headers["authorization"], "Bearer My API Key");
    assert_eq!(
        request.headers.contains_key("X-Idempotency-Key"),
        expected.method != "GET"
    );
    for (name, value) in expected.headers {
        assert_eq!(request.headers[*name], *value, "{name}");
    }
    match expected.body {
        Some(body) => assert_eq!(
            normalized(parse::<Value>(
                std::str::from_utf8(&request.body).expect("body is text")
            )),
            normalized(parse::<Value>(body))
        ),
        None => assert!(request.body.is_empty()),
    }
}

fn json_response(body: &str) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_raw(body, "application/json")
}

fn parse<T: serde::de::DeserializeOwned>(json: &str) -> T {
    serde_json::from_str(json).expect("example parses")
}

/// The JSON of `value` in one form for both sides of a comparison: a field that is `null` counts as
/// absent, and `1` counts as `1.0`.
fn normalized(value: impl serde::Serialize) -> Value {
    fn walk(value: Value) -> Value {
        match value {
            Value::Object(fields) => fields
                .into_iter()
                .filter(|(_, value)| !value.is_null())
                .map(|(name, value)| (name, walk(value)))
                .collect(),
            Value::Array(items) => items.into_iter().map(walk).collect(),
            Value::Number(number) => number.as_f64().into(),
            other => other,
        }
    }
    walk(serde_json::to_value(value).expect("value serializes"))
}

#[tokio::test]
async fn checkout_sessions_create() {
    let body = r#"{"product_cart":[{"product_id":"product_id","quantity":0,"addons":[{"addon_id":"addon_id","quantity":0,"max_quantity":1,"min_quantity":0}],"amount":0,"credit_entitlements":[{"credit_entitlement_id":"credit_entitlement_id","credits_amount":"credits_amount"}]}],"allowed_payment_method_types":["ach"],"billing_address":{"country":"AF","city":"city","state":"state","street":"street","zipcode":"zipcode"},"billing_currency":"AED","cancel_url":"cancel_url","confirm":true,"custom_fields":[{"field_type":"text","key":"key","label":"label","options":["string"],"placeholder":"placeholder","required":true}],"customer":{"customer_id":"customer_id"},"customer_business_name":"customer_business_name","customization":{"checkout_variant":"standard","force_language":"force_language","google_pay_button_style":"standard","payment_method_layout":"accordion","show_inline_discount_input":true,"show_non_express_payment_methods":true,"show_on_demand_tag":true,"show_order_details":true,"theme":"dark","theme_config":{"dark":{"bg_primary":"bg_primary","bg_secondary":"bg_secondary","border_primary":"border_primary","border_secondary":"border_secondary","button_primary":"button_primary","button_primary_hover":"button_primary_hover","button_secondary":"button_secondary","button_secondary_hover":"button_secondary_hover","button_text_primary":"button_text_primary","button_text_secondary":"button_text_secondary","input_focus_border":"input_focus_border","text_error":"text_error","text_placeholder":"text_placeholder","text_primary":"text_primary","text_secondary":"text_secondary","text_success":"text_success"},"font_primary_url":"font_primary_url","font_secondary_url":"font_secondary_url","font_size":"xs","font_weight":"normal","light":{"bg_primary":"bg_primary","bg_secondary":"bg_secondary","border_primary":"border_primary","border_secondary":"border_secondary","button_primary":"button_primary","button_primary_hover":"button_primary_hover","button_secondary":"button_secondary","button_secondary_hover":"button_secondary_hover","button_text_primary":"button_text_primary","button_text_secondary":"button_text_secondary","input_focus_border":"input_focus_border","text_error":"text_error","text_placeholder":"text_placeholder","text_primary":"text_primary","text_secondary":"text_secondary","text_success":"text_success"},"pay_button_text":"pay_button_text","radius":"radius"}},"discount_code":"discount_code","discount_codes":["string"],"feature_flags":{"allow_currency_selection":true,"allow_customer_editing_business_name":true,"allow_customer_editing_city":true,"allow_customer_editing_country":true,"allow_customer_editing_email":true,"allow_customer_editing_name":true,"allow_customer_editing_state":true,"allow_customer_editing_street":true,"allow_customer_editing_tax_id":true,"allow_customer_editing_zipcode":true,"allow_discount_code":true,"allow_editing_addons":true,"allow_phone_number_collection":true,"allow_tax_id":true,"always_create_new_customer":true,"redirect_immediately":true,"require_cardholder_name":true,"require_phone_number":true,"require_tax_id":true,"require_terms_acceptance":true,"single_page":true},"force_3ds":true,"mandate_min_amount_inr_paise":0,"metadata":{"foo":"string"},"minimal_address":true,"payment_method_id":"payment_method_id","product_collection_id":"product_collection_id","return_url":"return_url","session_expires_in_minutes":15,"short_link":true,"show_saved_payment_methods":true,"subscription_data":{"on_demand":{"mandate_only":true,"adaptive_currency_fees_inclusive":true,"product_currency":"AED","product_description":"product_description","product_price":0},"trial_period_days":0},"tax_id":"tax_id"}"#;
    let response = r#"{"session_id":"session_id","checkout_url":"checkout_url","client_secret":"client_secret","payment_id":"payment_id","publishable_key":"publishable_key"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .checkout_sessions()
        .create()
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/checkouts",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn checkout_sessions_retrieve() {
    let id = "id";
    let response = r#"{"id":"id","created_at":"2019-12-27T18:11:19.117Z","expires_at":"2019-12-27T18:11:19.117Z","customer_email":"customer_email","customer_name":"customer_name","payment_id":"payment_id","payment_status":"succeeded"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .checkout_sessions()
        .retrieve()
        .id(id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/checkouts/id",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn checkout_sessions_expire() {
    let id = "id";
    let response = r#"{"id":"id","created_at":"2019-12-27T18:11:19.117Z","expires_at":"2019-12-27T18:11:19.117Z","customer_email":"customer_email","customer_name":"customer_name","payment_id":"payment_id","payment_status":"succeeded"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .checkout_sessions()
        .expire()
        .id(id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/checkouts/id/expire",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn checkout_sessions_preview() {
    let body = r#"{"product_cart":[{"product_id":"product_id","quantity":0,"addons":[{"addon_id":"addon_id","quantity":0,"max_quantity":1,"min_quantity":0}],"amount":0,"credit_entitlements":[{"credit_entitlement_id":"credit_entitlement_id","credits_amount":"credits_amount"}]}],"allowed_payment_method_types":["ach"],"billing_address":{"country":"AF","city":"city","state":"state","street":"street","zipcode":"zipcode"},"billing_currency":"AED","cancel_url":"cancel_url","confirm":true,"custom_fields":[{"field_type":"text","key":"key","label":"label","options":["string"],"placeholder":"placeholder","required":true}],"customer":{"customer_id":"customer_id"},"customer_business_name":"customer_business_name","customization":{"checkout_variant":"standard","force_language":"force_language","google_pay_button_style":"standard","payment_method_layout":"accordion","show_inline_discount_input":true,"show_non_express_payment_methods":true,"show_on_demand_tag":true,"show_order_details":true,"theme":"dark","theme_config":{"dark":{"bg_primary":"bg_primary","bg_secondary":"bg_secondary","border_primary":"border_primary","border_secondary":"border_secondary","button_primary":"button_primary","button_primary_hover":"button_primary_hover","button_secondary":"button_secondary","button_secondary_hover":"button_secondary_hover","button_text_primary":"button_text_primary","button_text_secondary":"button_text_secondary","input_focus_border":"input_focus_border","text_error":"text_error","text_placeholder":"text_placeholder","text_primary":"text_primary","text_secondary":"text_secondary","text_success":"text_success"},"font_primary_url":"font_primary_url","font_secondary_url":"font_secondary_url","font_size":"xs","font_weight":"normal","light":{"bg_primary":"bg_primary","bg_secondary":"bg_secondary","border_primary":"border_primary","border_secondary":"border_secondary","button_primary":"button_primary","button_primary_hover":"button_primary_hover","button_secondary":"button_secondary","button_secondary_hover":"button_secondary_hover","button_text_primary":"button_text_primary","button_text_secondary":"button_text_secondary","input_focus_border":"input_focus_border","text_error":"text_error","text_placeholder":"text_placeholder","text_primary":"text_primary","text_secondary":"text_secondary","text_success":"text_success"},"pay_button_text":"pay_button_text","radius":"radius"}},"discount_code":"discount_code","discount_codes":["string"],"feature_flags":{"allow_currency_selection":true,"allow_customer_editing_business_name":true,"allow_customer_editing_city":true,"allow_customer_editing_country":true,"allow_customer_editing_email":true,"allow_customer_editing_name":true,"allow_customer_editing_state":true,"allow_customer_editing_street":true,"allow_customer_editing_tax_id":true,"allow_customer_editing_zipcode":true,"allow_discount_code":true,"allow_editing_addons":true,"allow_phone_number_collection":true,"allow_tax_id":true,"always_create_new_customer":true,"redirect_immediately":true,"require_cardholder_name":true,"require_phone_number":true,"require_tax_id":true,"require_terms_acceptance":true,"single_page":true},"force_3ds":true,"mandate_min_amount_inr_paise":0,"metadata":{"foo":"string"},"minimal_address":true,"payment_method_id":"payment_method_id","product_collection_id":"product_collection_id","return_url":"return_url","session_expires_in_minutes":15,"short_link":true,"show_saved_payment_methods":true,"subscription_data":{"on_demand":{"mandate_only":true,"adaptive_currency_fees_inclusive":true,"product_currency":"AED","product_description":"product_description","product_price":0},"trial_period_days":0},"tax_id":"tax_id"}"#;
    let query = r#"{"locale":"locale"}"#;
    let response = r#"{"billing_country":"AF","currency":"AED","current_breakup":{"discount":0,"subtotal":0,"total_amount":0,"tax":0},"is_byop":true,"payment_method_required":true,"product_cart":[{"credit_entitlements":[{"credit_entitlement_id":"credit_entitlement_id","credit_entitlement_name":"credit_entitlement_name","credit_entitlement_unit":"credit_entitlement_unit","credits_amount":"credits_amount","overage":{"currency":"AED","price_per_unit":"2"}}],"currency":"AED","discounted_price":0,"is_subscription":true,"is_usage_based":true,"meters":[{"measurement_unit":"measurement_unit","name":"name","price_per_unit":"10.50","credit_entitlement_id":"credit_entitlement_id","description":"description","free_threshold":0,"meter_units_per_credit":"1"}],"og_currency":"AED","og_price":0,"product_id":"product_id","quantity":0,"tax_category":"digital_products","tax_inclusive":true,"tax_rate":0,"addons":[{"addon_id":"addon_id","currency":"AED","discounted_price":0,"max_quantity_reached":true,"name":"name","og_currency":"AED","og_price":0,"pricing_model":"flat","quantity":0,"single_quantity_price":0,"tax_category":"digital_products","tax_inclusive":true,"tax_rate":0,"applied_discounts":[{"amount":0,"amount_saved":0,"code":"code","discount_id":"discount_id","type":"flat","cycles":0}],"billing_starts_at":"2019-12-27T18:11:19.117Z","description":"description","discount_amount":0,"price_breakdown":{"currency":"AED","model":"flat","tiers":[{"amount":0,"min":0,"quantity":0,"unit_price":0,"max":0}]},"tax":0}],"applied_discounts":[{"amount":0,"amount_saved":0,"code":"code","discount_id":"discount_id","type":"flat","cycles":0}],"description":"description","discount_amount":0,"discount_cycle":0,"monthly_equivalent":0,"name":"name","stacked_discount_bps":0,"tax":0}],"total_price":0,"discount_coverage":[{"code":"code","covers":"all"}],"discount_holds":[{"code":"code","discount_id":"discount_id","times_reserved":0,"times_used":0,"usage_limit":0}],"future_payments":[{"amount":0,"starts_at":"2026-11-22","tax":0,"cycles":0}],"next_billing_date":"2019-12-27T18:11:19.117Z","recurring_breakup":{"discount":0,"subtotal":0,"total_amount":0,"tax":0},"subscriptions":[{"amount_due_now":0,"product_id":"product_id","recurring_amount":0,"discount_coverage":[{"code":"code","covers":"all"}],"future_payments":[{"amount":0,"starts_at":"2026-11-22","tax":0,"cycles":0}],"next_billing_date":"2019-12-27T18:11:19.117Z","recurring_tax":0,"tax_due_now":0,"trial_period_days":0}],"tax_id_business_name":"tax_id_business_name","tax_id_err_msg":"tax_id_err_msg","tax_id_format_name":"tax_id_format_name","total_tax":0,"trial_amount":0,"trial_period_days":0}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .checkout_sessions()
        .preview()
        .body(parse(body))
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/checkouts/preview",
            query: &[("locale", "locale")],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn payments_create() {
    let body = r#"{"billing":{"country":"AF","city":"city","state":"state","street":"street","zipcode":"zipcode"},"customer":{"customer_id":"customer_id"},"product_cart":[{"product_id":"product_id","quantity":0,"addons":[{"addon_id":"addon_id","quantity":0}],"amount":0}],"adaptive_currency_fees_inclusive":true,"allowed_payment_method_types":["ach"],"billing_currency":"AED","customer_business_name":"customer_business_name","discount_code":"discount_code","discount_codes":["string"],"force_3ds":true,"metadata":{"foo":"string"},"payment_link":true,"payment_method_id":"payment_method_id","redirect_immediately":true,"require_phone_number":true,"return_url":"return_url","short_link":true,"show_saved_payment_methods":true,"tax_id":"tax_id"}"#;
    let response = r#"{"client_secret":"client_secret","customer":{"customer_id":"customer_id","email":"email","name":"name","metadata":{"foo":"string"},"phone_number":"phone_number"},"metadata":{"foo":"string"},"payment_id":"payment_id","total_amount":0,"discount_id":"discount_id","discount_ids":["string"],"expires_on":"2019-12-27T18:11:19.117Z","payment_link":"payment_link","product_cart":[{"product_id":"product_id","quantity":0,"addons":[{"addon_id":"addon_id","quantity":0}],"amount":0}]}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .payments()
        .create()
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/payments",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn payments_retrieve() {
    let payment_id = "payment_id";
    let response = r#"{"accepted_policies":[{"brand_id":"brand_id","terms_of_service":"terms_of_service","privacy_policy":"privacy_policy","refund_policy":"refund_policy"}],"billing":{"country":"AF","city":"city","state":"state","street":"street","zipcode":"zipcode"},"brand_id":"brand_id","business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","currency":"AED","customer":{"customer_id":"customer_id","email":"email","name":"name","metadata":{"foo":"string"},"phone_number":"phone_number"},"digital_products_delivered":true,"disputes":[{"amount":"amount","business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","currency":"currency","dispute_id":"dispute_id","dispute_stage":"pre_dispute","dispute_status":"dispute_opened","payment_id":"payment_id","respond_by":"2019-12-27T18:11:19.117Z","fee":{"amount":0,"currency":"AED"},"is_resolved_by_rdr":true,"remarks":"remarks"}],"includes_usage":true,"is_multi_subscription":true,"is_update_payment_method":true,"metadata":{"foo":"string"},"payment_id":"payment_id","payment_provider":"stripe","refunds":[{"business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","is_partial":true,"is_refunded_by_ethoca":true,"payment_id":"payment_id","refund_id":"refund_id","status":"succeeded","amount":0,"currency":"AED","network_reference":"network_reference","network_reference_type":"acquirer_reference_number","network_reference_updated_at":"2019-12-27T18:11:19.117Z","reason":"reason"}],"retry_attempt":0,"service_periods":[{"ends_at":"2019-12-27T18:11:19.117Z","proration_factor":"1","starts_at":"2019-12-27T18:11:19.117Z","subscription_id":"subscription_id"}],"settlement_amount":0,"settlement_currency":"AED","subscription_ids":["string"],"terms_accepted":true,"total_amount":0,"card_exp_month":"card_exp_month","card_exp_year":"card_exp_year","card_holder_name":"card_holder_name","card_issuing_country":"AF","card_last_four":"card_last_four","card_network":"card_network","card_type":"card_type","charge_type":"new","checkout_session_id":"checkout_session_id","custom_field_responses":[{"key":"key","value":"value"}],"discount_id":"discount_id","discounts":[{"amount":0,"business_id":"business_id","code":"code","created_at":"2019-12-27T18:11:19.117Z","discount_id":"discount_id","metadata":{"foo":"string"},"position":0,"preserve_on_plan_change":true,"restricted_to":["string"],"times_used":0,"type":"flat","cycles_remaining":0,"expires_at":"2019-12-27T18:11:19.117Z","name":"name","subscription_cycles":0,"usage_limit":0}],"error_code":"error_code","error_message":"error_message","invoice_id":"invoice_id","invoice_url":"invoice_url","payment_link":"payment_link","payment_method":"payment_method","payment_method_id":"payment_method_id","payment_method_type":"payment_method_type","product_cart":[{"product_id":"product_id","quantity":0,"addons":[{"addon_id":"addon_id","quantity":0}]}],"refund_status":"partial","settlement_fee":0,"settlement_tax":0,"status":"succeeded","subscription_id":"subscription_id","tax":0,"terms_accepted_at":"2019-12-27T18:11:19.117Z","three_ds_flow":"challenge","three_ds_status":"authenticated","three_ds_version":"three_ds_version","updated_at":"2019-12-27T18:11:19.117Z"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .payments()
        .retrieve()
        .payment_id(payment_id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/payments/payment_id",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn payments_list() {
    let query = r#"{"billing_country":["AF"],"brand_id":"brand_id","card_network":["string"],"created_at_gte":"2019-12-27T18:11:19.117Z","created_at_lte":"2019-12-27T18:11:19.117Z","currency":"AED","customer_id":"customer_id","has_dispute":true,"has_refund":true,"page_number":0,"page_size":0,"payment_method_type":["string"],"product_id":"product_id","q":"q","sort_by":"created_at","sort_order":"asc","status":"succeeded","statuses":["succeeded"],"subscription_id":"subscription_id","total_amount_gte":0,"total_amount_lte":0}"#;
    let response = r#"{"items":[{"billing_country":"AF","brand_id":"brand_id","created_at":"2019-12-27T18:11:19.117Z","currency":"AED","customer":{"customer_id":"customer_id","email":"email","name":"name","metadata":{"foo":"string"},"phone_number":"phone_number"},"digital_products_delivered":true,"has_license_key":true,"includes_usage":true,"is_multi_subscription":true,"metadata":{"foo":"string"},"payment_id":"payment_id","payment_provider":"stripe","retry_attempt":0,"service_periods":[{"ends_at":"2019-12-27T18:11:19.117Z","proration_factor":"1","starts_at":"2019-12-27T18:11:19.117Z","subscription_id":"subscription_id"}],"subscription_ids":["string"],"total_amount":0,"card_exp_month":"card_exp_month","card_exp_year":"card_exp_year","card_last_four":"card_last_four","card_network":"card_network","card_type":"card_type","charge_type":"new","checkout_session_id":"checkout_session_id","dispute_status":"dispute_opened","invoice_id":"invoice_id","invoice_url":"invoice_url","payment_method":"payment_method","payment_method_type":"payment_method_type","refund_status":"partial","status":"succeeded","subscription_id":"subscription_id","three_ds_flow":"challenge","three_ds_status":"authenticated","three_ds_version":"three_ds_version"}]}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .payments()
        .list()
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/payments",
            query: &[
                ("billing_country", "AF"),
                ("brand_id", "brand_id"),
                ("card_network", "string"),
                ("created_at_gte", "2019-12-27T18:11:19.117Z"),
                ("created_at_lte", "2019-12-27T18:11:19.117Z"),
                ("currency", "AED"),
                ("customer_id", "customer_id"),
                ("has_dispute", "true"),
                ("has_refund", "true"),
                ("page_number", "0"),
                ("page_size", "0"),
                ("payment_method_type", "string"),
                ("product_id", "product_id"),
                ("q", "q"),
                ("sort_by", "created_at"),
                ("sort_order", "asc"),
                ("status", "succeeded"),
                ("statuses", "succeeded"),
                ("subscription_id", "subscription_id"),
                ("total_amount_gte", "0"),
                ("total_amount_lte", "0"),
            ],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn payments_cancel() {
    let payment_id = "payment_id";
    let response = r#"{"accepted_policies":[{"brand_id":"brand_id","terms_of_service":"terms_of_service","privacy_policy":"privacy_policy","refund_policy":"refund_policy"}],"billing":{"country":"AF","city":"city","state":"state","street":"street","zipcode":"zipcode"},"brand_id":"brand_id","business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","currency":"AED","customer":{"customer_id":"customer_id","email":"email","name":"name","metadata":{"foo":"string"},"phone_number":"phone_number"},"digital_products_delivered":true,"disputes":[{"amount":"amount","business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","currency":"currency","dispute_id":"dispute_id","dispute_stage":"pre_dispute","dispute_status":"dispute_opened","payment_id":"payment_id","respond_by":"2019-12-27T18:11:19.117Z","fee":{"amount":0,"currency":"AED"},"is_resolved_by_rdr":true,"remarks":"remarks"}],"includes_usage":true,"is_multi_subscription":true,"is_update_payment_method":true,"metadata":{"foo":"string"},"payment_id":"payment_id","payment_provider":"stripe","refunds":[{"business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","is_partial":true,"is_refunded_by_ethoca":true,"payment_id":"payment_id","refund_id":"refund_id","status":"succeeded","amount":0,"currency":"AED","network_reference":"network_reference","network_reference_type":"acquirer_reference_number","network_reference_updated_at":"2019-12-27T18:11:19.117Z","reason":"reason"}],"retry_attempt":0,"service_periods":[{"ends_at":"2019-12-27T18:11:19.117Z","proration_factor":"1","starts_at":"2019-12-27T18:11:19.117Z","subscription_id":"subscription_id"}],"settlement_amount":0,"settlement_currency":"AED","subscription_ids":["string"],"terms_accepted":true,"total_amount":0,"card_exp_month":"card_exp_month","card_exp_year":"card_exp_year","card_holder_name":"card_holder_name","card_issuing_country":"AF","card_last_four":"card_last_four","card_network":"card_network","card_type":"card_type","charge_type":"new","checkout_session_id":"checkout_session_id","custom_field_responses":[{"key":"key","value":"value"}],"discount_id":"discount_id","discounts":[{"amount":0,"business_id":"business_id","code":"code","created_at":"2019-12-27T18:11:19.117Z","discount_id":"discount_id","metadata":{"foo":"string"},"position":0,"preserve_on_plan_change":true,"restricted_to":["string"],"times_used":0,"type":"flat","cycles_remaining":0,"expires_at":"2019-12-27T18:11:19.117Z","name":"name","subscription_cycles":0,"usage_limit":0}],"error_code":"error_code","error_message":"error_message","invoice_id":"invoice_id","invoice_url":"invoice_url","payment_link":"payment_link","payment_method":"payment_method","payment_method_id":"payment_method_id","payment_method_type":"payment_method_type","product_cart":[{"product_id":"product_id","quantity":0,"addons":[{"addon_id":"addon_id","quantity":0}]}],"refund_status":"partial","settlement_fee":0,"settlement_tax":0,"status":"succeeded","subscription_id":"subscription_id","tax":0,"terms_accepted_at":"2019-12-27T18:11:19.117Z","three_ds_flow":"challenge","three_ds_status":"authenticated","three_ds_version":"three_ds_version","updated_at":"2019-12-27T18:11:19.117Z"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .payments()
        .cancel()
        .payment_id(payment_id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/payments/payment_id/cancel",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn payments_retrieve_line_items() {
    let payment_id = "payment_id";
    let query = r#"{"currency":"AED"}"#;
    let response = r#"{"currency":"AED","items":[{"amount":0,"items_id":"items_id","refundable_amount":0,"tax":0,"description":"description","name":"name"}],"partial_refund_allowed":true}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .payments()
        .retrieve_line_items()
        .payment_id(payment_id)
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/payments/payment_id/line-items",
            query: &[("currency", "AED")],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn payments_retrieve_retry_state() {
    let payment_id = "payment_id";
    let response = r#"{"can_retry":true,"sends_allowed":0,"sends_used":0,"automatic_retry_number":0,"automatic_retry_total":0,"next_automatic_retry_at":"2019-12-27T18:11:19.117Z","reason":"reason","retry_available_at":"2019-12-27T18:11:19.117Z"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .payments()
        .retrieve_retry_state()
        .payment_id(payment_id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/payments/payment_id/retry",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn payments_retry() {
    let payment_id = "payment_id";
    let response = r#"{"invoice_id":"invoice_id","is_manual_retry":true,"payment_id":"payment_id","retry_attempt":0,"sends_allowed":0,"sends_used":0,"retry_available_at":"2019-12-27T18:11:19.117Z","status":"succeeded"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .payments()
        .retry()
        .payment_id(payment_id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/payments/payment_id/retry",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn subscriptions_create() {
    let body = r#"{"billing":{"country":"AF","city":"city","state":"state","street":"street","zipcode":"zipcode"},"customer":{"customer_id":"customer_id"},"product_id":"product_id","quantity":0,"addons":[{"addon_id":"addon_id","quantity":0}],"allowed_payment_method_types":["ach"],"billing_currency":"AED","customer_business_name":"customer_business_name","discount_code":"discount_code","discount_codes":["string"],"force_3ds":true,"mandate_min_amount_inr_paise":0,"metadata":{"foo":"string"},"on_demand":{"mandate_only":true,"adaptive_currency_fees_inclusive":true,"product_currency":"AED","product_description":"product_description","product_price":0},"one_time_product_cart":[{"product_id":"product_id","quantity":0,"addons":[{"addon_id":"addon_id","quantity":0}],"amount":0}],"payment_link":true,"payment_method_id":"payment_method_id","redirect_immediately":true,"require_phone_number":true,"return_url":"return_url","short_link":true,"show_saved_payment_methods":true,"tax_id":"tax_id","trial_period_days":0}"#;
    let response = r#"{"addons":[{"addon_id":"addon_id","quantity":0}],"customer":{"customer_id":"customer_id","email":"email","name":"name","metadata":{"foo":"string"},"phone_number":"phone_number"},"metadata":{"foo":"string"},"payment_id":"payment_id","payment_method_required":true,"recurring_pre_tax_amount":0,"subscription_id":"subscription_id","client_secret":"client_secret","discount_id":"discount_id","discount_ids":["string"],"expires_on":"2019-12-27T18:11:19.117Z","one_time_product_cart":[{"product_id":"product_id","quantity":0,"addons":[{"addon_id":"addon_id","quantity":0}]}],"payment_link":"payment_link","trial_amount":0}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .subscriptions()
        .create()
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/subscriptions",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn subscriptions_retrieve() {
    let subscription_id = "subscription_id";
    let query = r#"{"locale":"locale"}"#;
    let response = r#"{"addons":[{"addon_id":"addon_id","quantity":0}],"billing":{"country":"AF","city":"city","state":"state","street":"street","zipcode":"zipcode"},"billing_mode":"normal","brand_id":"brand_id","cancel_at_next_billing_date":true,"created_at":"2019-12-27T18:11:19.117Z","credit_entitlement_cart":[{"auto_top_up":{"enabled":true,"credits":"credits","max_refills_per_period":0,"threshold":"threshold"},"credit_entitlement_id":"credit_entitlement_id","credit_entitlement_name":"credit_entitlement_name","credits_amount":"credits_amount","expires_at_renewal":true,"overage_balance":"overage_balance","overage_behavior":"forgive_at_reset","overage_enabled":true,"product_id":"product_id","remaining_balance":"remaining_balance","rollover_enabled":true,"unit":"unit","auto_top_up_paused":true,"auto_top_up_refills_this_period":0,"expires_after_days":0,"low_balance_threshold_percent":0,"max_rollover_count":0,"overage_limit":"overage_limit","rollover_percentage":0,"rollover_timeframe_count":0,"rollover_timeframe_interval":"Day"}],"currency":"AED","customer":{"customer_id":"customer_id","email":"email","name":"name","metadata":{"foo":"string"},"phone_number":"phone_number"},"has_payment_method":true,"metadata":{"foo":"string"},"meter_credit_entitlement_cart":[{"credit_entitlement_id":"credit_entitlement_id","meter_id":"meter_id","meter_name":"meter_name","meter_units_per_credit":"meter_units_per_credit","product_id":"product_id"}],"meters":[{"currency":"AED","free_threshold":0,"measurement_unit":"measurement_unit","meter_id":"meter_id","name":"name","description":"description","price_per_unit":"10.50"}],"next_billing_date":"2019-12-27T18:11:19.117Z","on_demand":true,"pause_at_next_billing_date":true,"payment_frequency_count":0,"payment_frequency_interval":"Day","previous_billing_date":"2019-12-27T18:11:19.117Z","product_id":"product_id","quantity":0,"recurring_pre_tax_amount":0,"status":"pending","subscription_id":"subscription_id","subscription_period_count":0,"subscription_period_interval":"Day","tax_inclusive":true,"trial_period_days":0,"trial_type":"none","cancellation_comment":"cancellation_comment","cancellation_feedback":"too_expensive","cancelled_at":"2019-12-27T18:11:19.117Z","cancelled_by":{"actor_type":"customer","email":"email","name":"name"},"collection_method":"auto_charge","custom_field_responses":[{"key":"key","value":"value"}],"customer_business_name":"customer_business_name","discount_cycles_remaining":0,"discount_id":"discount_id","discounts":[{"amount":0,"business_id":"business_id","code":"code","created_at":"2019-12-27T18:11:19.117Z","discount_id":"discount_id","metadata":{"foo":"string"},"position":0,"preserve_on_plan_change":true,"restricted_to":["string"],"times_used":0,"type":"flat","cycles_remaining":0,"expires_at":"2019-12-27T18:11:19.117Z","name":"name","subscription_cycles":0,"usage_limit":0}],"expires_at":"2019-12-27T18:11:19.117Z","paused_at":"2019-12-27T18:11:19.117Z","payment_method_id":"payment_method_id","payment_terms_days":0,"resumes_at":"2019-12-27T18:11:19.117Z","scheduled_change":{"id":"id","addons":[{"addon_id":"addon_id","name":"name","quantity":0}],"created_at":"2019-12-27T18:11:19.117Z","effective_at":"2019-12-27T18:11:19.117Z","payment_frequency_count":1,"payment_frequency_interval":"Day","product_id":"product_id","quantity":0,"recurring_pre_tax_amount":70797,"tax_inclusive":false,"product_description":"product_description","product_name":"product_name"},"tax_id":"tax_id","trial_amount":0,"trial_end":"2019-12-27T18:11:19.117Z","trial_start":"2019-12-27T18:11:19.117Z","usage_threshold_amount":0,"usage_threshold_failure_action":"hold"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .subscriptions()
        .retrieve()
        .subscription_id(subscription_id)
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/subscriptions/subscription_id",
            query: &[("locale", "locale")],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn subscriptions_update() {
    let subscription_id = "subscription_id";
    let body = r#"{"billing":{"country":"AF","city":"city","state":"state","street":"street","zipcode":"zipcode"},"cancel_at_next_billing_date":true,"cancel_reason":"cancelled_by_customer","cancellation_comment":"cancellation_comment","cancellation_feedback":"too_expensive","credit_entitlement_cart":[{"credit_entitlement_id":"credit_entitlement_id","auto_top_up":{"enabled":true,"credits":"credits","max_refills_per_period":0,"threshold":"threshold"},"credits_amount":"credits_amount","expires_after_days":0,"low_balance_threshold_percent":0,"max_rollover_count":0,"overage_enabled":true,"overage_limit":"overage_limit","rollover_enabled":true,"rollover_percentage":0,"rollover_timeframe_count":0,"rollover_timeframe_interval":"Day"}],"customer_business_name":"customer_business_name","customer_name":"customer_name","disable_on_demand":{"next_billing_date":"2019-12-27T18:11:19.117Z"},"metadata":{"foo":"string"},"next_billing_date":"2019-12-27T18:11:19.117Z","pause":true,"pause_at_next_billing_date":true,"resumes_at":"2019-12-27T18:11:19.117Z","status":"pending","subscription_period_count":0,"subscription_period_interval":"Day","tax_id":"tax_id","usage_threshold_amount":0,"usage_threshold_failure_action":"hold"}"#;
    let response = r#"{"addons":[{"addon_id":"addon_id","quantity":0}],"billing":{"country":"AF","city":"city","state":"state","street":"street","zipcode":"zipcode"},"billing_mode":"normal","brand_id":"brand_id","cancel_at_next_billing_date":true,"created_at":"2019-12-27T18:11:19.117Z","credit_entitlement_cart":[{"auto_top_up":{"enabled":true,"credits":"credits","max_refills_per_period":0,"threshold":"threshold"},"credit_entitlement_id":"credit_entitlement_id","credit_entitlement_name":"credit_entitlement_name","credits_amount":"credits_amount","expires_at_renewal":true,"overage_balance":"overage_balance","overage_behavior":"forgive_at_reset","overage_enabled":true,"product_id":"product_id","remaining_balance":"remaining_balance","rollover_enabled":true,"unit":"unit","auto_top_up_paused":true,"auto_top_up_refills_this_period":0,"expires_after_days":0,"low_balance_threshold_percent":0,"max_rollover_count":0,"overage_limit":"overage_limit","rollover_percentage":0,"rollover_timeframe_count":0,"rollover_timeframe_interval":"Day"}],"currency":"AED","customer":{"customer_id":"customer_id","email":"email","name":"name","metadata":{"foo":"string"},"phone_number":"phone_number"},"has_payment_method":true,"metadata":{"foo":"string"},"meter_credit_entitlement_cart":[{"credit_entitlement_id":"credit_entitlement_id","meter_id":"meter_id","meter_name":"meter_name","meter_units_per_credit":"meter_units_per_credit","product_id":"product_id"}],"meters":[{"currency":"AED","free_threshold":0,"measurement_unit":"measurement_unit","meter_id":"meter_id","name":"name","description":"description","price_per_unit":"10.50"}],"next_billing_date":"2019-12-27T18:11:19.117Z","on_demand":true,"pause_at_next_billing_date":true,"payment_frequency_count":0,"payment_frequency_interval":"Day","previous_billing_date":"2019-12-27T18:11:19.117Z","product_id":"product_id","quantity":0,"recurring_pre_tax_amount":0,"status":"pending","subscription_id":"subscription_id","subscription_period_count":0,"subscription_period_interval":"Day","tax_inclusive":true,"trial_period_days":0,"trial_type":"none","cancellation_comment":"cancellation_comment","cancellation_feedback":"too_expensive","cancelled_at":"2019-12-27T18:11:19.117Z","cancelled_by":{"actor_type":"customer","email":"email","name":"name"},"collection_method":"auto_charge","custom_field_responses":[{"key":"key","value":"value"}],"customer_business_name":"customer_business_name","discount_cycles_remaining":0,"discount_id":"discount_id","discounts":[{"amount":0,"business_id":"business_id","code":"code","created_at":"2019-12-27T18:11:19.117Z","discount_id":"discount_id","metadata":{"foo":"string"},"position":0,"preserve_on_plan_change":true,"restricted_to":["string"],"times_used":0,"type":"flat","cycles_remaining":0,"expires_at":"2019-12-27T18:11:19.117Z","name":"name","subscription_cycles":0,"usage_limit":0}],"expires_at":"2019-12-27T18:11:19.117Z","paused_at":"2019-12-27T18:11:19.117Z","payment_method_id":"payment_method_id","payment_terms_days":0,"resumes_at":"2019-12-27T18:11:19.117Z","scheduled_change":{"id":"id","addons":[{"addon_id":"addon_id","name":"name","quantity":0}],"created_at":"2019-12-27T18:11:19.117Z","effective_at":"2019-12-27T18:11:19.117Z","payment_frequency_count":1,"payment_frequency_interval":"Day","product_id":"product_id","quantity":0,"recurring_pre_tax_amount":70797,"tax_inclusive":false,"product_description":"product_description","product_name":"product_name"},"tax_id":"tax_id","trial_amount":0,"trial_end":"2019-12-27T18:11:19.117Z","trial_start":"2019-12-27T18:11:19.117Z","usage_threshold_amount":0,"usage_threshold_failure_action":"hold"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .subscriptions()
        .update()
        .subscription_id(subscription_id)
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "PATCH",
            path: "/subscriptions/subscription_id",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn subscriptions_list() {
    let query = r#"{"billing_country":["AF"],"brand_id":"brand_id","cancel_at_next_billing_date":true,"created_at_gte":"2019-12-27T18:11:19.117Z","created_at_lte":"2019-12-27T18:11:19.117Z","currency":"AED","customer_id":"customer_id","in_trial":true,"locale":"locale","next_billing_date_gte":"2019-12-27T18:11:19.117Z","next_billing_date_lte":"2019-12-27T18:11:19.117Z","page_number":0,"page_size":0,"payment_frequency_interval":["Day"],"product_id":"product_id","q":"q","recurring_pre_tax_amount_gte":0,"recurring_pre_tax_amount_lte":0,"sort_by":"created_at","sort_order":"asc","status":"pending","statuses":["pending"]}"#;
    let response = r#"{"items":[{"billing":{"country":"AF","city":"city","state":"state","street":"street","zipcode":"zipcode"},"billing_mode":"normal","cancel_at_next_billing_date":true,"created_at":"2019-12-27T18:11:19.117Z","currency":"AED","customer":{"customer_id":"customer_id","email":"email","name":"name","metadata":{"foo":"string"},"phone_number":"phone_number"},"discounts":[{"discount_id":"discount_id","discount_cycles_remaining":0}],"has_payment_method":true,"metadata":{"foo":"string"},"next_billing_date":"2019-12-27T18:11:19.117Z","on_demand":true,"pause_at_next_billing_date":true,"payment_frequency_count":0,"payment_frequency_interval":"Day","previous_billing_date":"2019-12-27T18:11:19.117Z","product_id":"product_id","quantity":0,"recurring_pre_tax_amount":0,"status":"pending","subscription_id":"subscription_id","subscription_period_count":0,"subscription_period_interval":"Day","tax_inclusive":true,"trial_period_days":0,"trial_type":"none","cancelled_at":"2019-12-27T18:11:19.117Z","cancelled_by":{"actor_type":"customer","email":"email","name":"name"},"collection_method":"auto_charge","customer_business_name":"customer_business_name","discount_cycles_remaining":0,"discount_id":"discount_id","paused_at":"2019-12-27T18:11:19.117Z","payment_method_id":"payment_method_id","payment_terms_days":0,"product_name":"product_name","resumes_at":"2019-12-27T18:11:19.117Z","scheduled_change":{"id":"id","addons":[{"addon_id":"addon_id","name":"name","quantity":0}],"created_at":"2019-12-27T18:11:19.117Z","effective_at":"2019-12-27T18:11:19.117Z","payment_frequency_count":1,"payment_frequency_interval":"Day","product_id":"product_id","quantity":0,"recurring_pre_tax_amount":70797,"tax_inclusive":false,"product_description":"product_description","product_name":"product_name"},"tax_id":"tax_id","trial_amount":0,"trial_end":"2019-12-27T18:11:19.117Z","trial_start":"2019-12-27T18:11:19.117Z","usage_threshold_amount":0,"usage_threshold_failure_action":"hold"}]}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .subscriptions()
        .list()
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/subscriptions",
            query: &[
                ("billing_country", "AF"),
                ("brand_id", "brand_id"),
                ("cancel_at_next_billing_date", "true"),
                ("created_at_gte", "2019-12-27T18:11:19.117Z"),
                ("created_at_lte", "2019-12-27T18:11:19.117Z"),
                ("currency", "AED"),
                ("customer_id", "customer_id"),
                ("in_trial", "true"),
                ("locale", "locale"),
                ("next_billing_date_gte", "2019-12-27T18:11:19.117Z"),
                ("next_billing_date_lte", "2019-12-27T18:11:19.117Z"),
                ("page_number", "0"),
                ("page_size", "0"),
                ("payment_frequency_interval", "Day"),
                ("product_id", "product_id"),
                ("q", "q"),
                ("recurring_pre_tax_amount_gte", "0"),
                ("recurring_pre_tax_amount_lte", "0"),
                ("sort_by", "created_at"),
                ("sort_order", "asc"),
                ("status", "pending"),
                ("statuses", "pending"),
            ],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn subscriptions_cancel_change_plan() {
    let subscription_id = "subscription_id";
    let (server, client) = setup(ResponseTemplate::new(200)).await;
    client
        .subscriptions()
        .cancel_change_plan()
        .subscription_id(subscription_id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "DELETE",
            path: "/subscriptions/subscription_id/change-plan/scheduled",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
}

#[tokio::test]
async fn subscriptions_change_plan() {
    let subscription_id = "subscription_id";
    let body = r#"{"product_id":"product_id","proration_billing_mode":"prorated_immediately","quantity":0,"adaptive_currency_fees_inclusive":true,"addons":[{"addon_id":"addon_id","quantity":0}],"cancel_older_payment_link":true,"cancel_scheduled_change_plan":true,"collect_via_payment_link":true,"credit":"customer_balance","discount_code":"discount_code","discount_codes":["string"],"effective_at":"immediately","invoice":{"collection_method":"auto_charge","finalize":true,"payment_terms":{"type":"due_on_receipt"}},"metadata":{"foo":"string"},"on_payment_failure":"prevent_change","return_url":"return_url"}"#;
    let response = r#"{"client_secret":"client_secret","expires_on":"2019-12-27T18:11:19.117Z","invoice_id":"invoice_id","payment_id":"payment_id","payment_link":"payment_link","refund_id":"refund_id"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .subscriptions()
        .change_plan()
        .subscription_id(subscription_id)
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/subscriptions/subscription_id/change-plan",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn subscriptions_charge() {
    let subscription_id = "subscription_id";
    let body = r#"{"product_price":0,"adaptive_currency_fees_inclusive":true,"customer_balance_config":{"allow_customer_credits_purchase":true,"allow_customer_credits_usage":true},"metadata":{"foo":"string"},"product_currency":"AED","product_description":"product_description"}"#;
    let response = r#"{"payment_id":"payment_id"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .subscriptions()
        .charge()
        .subscription_id(subscription_id)
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/subscriptions/subscription_id/charge",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn subscriptions_preview_change_plan() {
    let subscription_id = "subscription_id";
    let body = r#"{"product_id":"product_id","proration_billing_mode":"prorated_immediately","quantity":0,"adaptive_currency_fees_inclusive":true,"addons":[{"addon_id":"addon_id","quantity":0}],"cancel_older_payment_link":true,"cancel_scheduled_change_plan":true,"collect_via_payment_link":true,"credit":"customer_balance","discount_code":"discount_code","discount_codes":["string"],"effective_at":"immediately","invoice":{"collection_method":"auto_charge","finalize":true,"payment_terms":{"type":"due_on_receipt"}},"metadata":{"foo":"string"},"on_payment_failure":"prevent_change","return_url":"return_url"}"#;
    let response = r#"{"immediate_charge":{"effective_at":"2019-12-27T18:11:19.117Z","line_items":[{"id":"id","currency":"AED","product_id":"product_id","proration_factor":0,"quantity":0,"tax_inclusive":true,"type":"subscription","unit_price":0,"description":"description","name":"name","tax":0,"tax_rate":0}],"summary":{"currency":"AED","customer_credits":0,"customer_credits_currency":"AED","settlement_amount":0,"settlement_currency":"AED","total_amount":0,"settlement_tax":0,"tax":0}},"new_plan":{"addons":[{"addon_id":"addon_id","quantity":0}],"billing":{"country":"AF","city":"city","state":"state","street":"street","zipcode":"zipcode"},"billing_mode":"normal","brand_id":"brand_id","cancel_at_next_billing_date":true,"created_at":"2019-12-27T18:11:19.117Z","credit_entitlement_cart":[{"auto_top_up":{"enabled":true,"credits":"credits","max_refills_per_period":0,"threshold":"threshold"},"credit_entitlement_id":"credit_entitlement_id","credit_entitlement_name":"credit_entitlement_name","credits_amount":"credits_amount","expires_at_renewal":true,"overage_balance":"overage_balance","overage_behavior":"forgive_at_reset","overage_enabled":true,"product_id":"product_id","remaining_balance":"remaining_balance","rollover_enabled":true,"unit":"unit","auto_top_up_paused":true,"auto_top_up_refills_this_period":0,"expires_after_days":0,"low_balance_threshold_percent":0,"max_rollover_count":0,"overage_limit":"overage_limit","rollover_percentage":0,"rollover_timeframe_count":0,"rollover_timeframe_interval":"Day"}],"currency":"AED","customer":{"customer_id":"customer_id","email":"email","name":"name","metadata":{"foo":"string"},"phone_number":"phone_number"},"has_payment_method":true,"metadata":{"foo":"string"},"meter_credit_entitlement_cart":[{"credit_entitlement_id":"credit_entitlement_id","meter_id":"meter_id","meter_name":"meter_name","meter_units_per_credit":"meter_units_per_credit","product_id":"product_id"}],"meters":[{"currency":"AED","free_threshold":0,"measurement_unit":"measurement_unit","meter_id":"meter_id","name":"name","description":"description","price_per_unit":"10.50"}],"next_billing_date":"2019-12-27T18:11:19.117Z","on_demand":true,"pause_at_next_billing_date":true,"payment_frequency_count":0,"payment_frequency_interval":"Day","previous_billing_date":"2019-12-27T18:11:19.117Z","product_id":"product_id","quantity":0,"recurring_pre_tax_amount":0,"status":"pending","subscription_id":"subscription_id","subscription_period_count":0,"subscription_period_interval":"Day","tax_inclusive":true,"trial_period_days":0,"trial_type":"none","cancellation_comment":"cancellation_comment","cancellation_feedback":"too_expensive","cancelled_at":"2019-12-27T18:11:19.117Z","cancelled_by":{"actor_type":"customer","email":"email","name":"name"},"collection_method":"auto_charge","custom_field_responses":[{"key":"key","value":"value"}],"customer_business_name":"customer_business_name","discount_cycles_remaining":0,"discount_id":"discount_id","discounts":[{"amount":0,"business_id":"business_id","code":"code","created_at":"2019-12-27T18:11:19.117Z","discount_id":"discount_id","metadata":{"foo":"string"},"position":0,"preserve_on_plan_change":true,"restricted_to":["string"],"times_used":0,"type":"flat","cycles_remaining":0,"expires_at":"2019-12-27T18:11:19.117Z","name":"name","subscription_cycles":0,"usage_limit":0}],"expires_at":"2019-12-27T18:11:19.117Z","paused_at":"2019-12-27T18:11:19.117Z","payment_method_id":"payment_method_id","payment_terms_days":0,"resumes_at":"2019-12-27T18:11:19.117Z","scheduled_change":{"id":"id","addons":[{"addon_id":"addon_id","name":"name","quantity":0}],"created_at":"2019-12-27T18:11:19.117Z","effective_at":"2019-12-27T18:11:19.117Z","payment_frequency_count":1,"payment_frequency_interval":"Day","product_id":"product_id","quantity":0,"recurring_pre_tax_amount":70797,"tax_inclusive":false,"product_description":"product_description","product_name":"product_name"},"tax_id":"tax_id","trial_amount":0,"trial_end":"2019-12-27T18:11:19.117Z","trial_start":"2019-12-27T18:11:19.117Z","usage_threshold_amount":0,"usage_threshold_failure_action":"hold"},"future_payments":[{"amount":0,"starts_at":"2026-11-22","tax":0,"cycles":0}]}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .subscriptions()
        .preview_change_plan()
        .subscription_id(subscription_id)
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/subscriptions/subscription_id/change-plan/preview",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn subscriptions_retrieve_credit_usage() {
    let subscription_id = "subscription_id";
    let response = r#"{"items":[{"balance":"250.00","credit_entitlement_id":"credit_entitlement_id","credit_entitlement_name":"credit_entitlement_name","limit_reached":true,"overage":"15.50","overage_enabled":true,"unit":"unit","overage_limit":"100.00","remaining_headroom":"84.50"}],"subscription_id":"subscription_id"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .subscriptions()
        .retrieve_credit_usage()
        .subscription_id(subscription_id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/subscriptions/subscription_id/credit-usage",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn subscriptions_retrieve_upcoming_invoice() {
    let subscription_id = "subscription_id";
    let response = r#"{"allowed_actions":["edit"],"amount_due":0,"amount_paid":0,"amount_refunded":0,"billing_mode":"normal","business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","credits":0,"currency":"AED","customer":{"billing_address":{"city":"city","country":"AF","state":"state","street":"street","zipcode":"zipcode"},"cc_emails":["string"],"customer_id":"customer_id","email":"email","tax_id":"tax_id"},"discount_ids":["string"],"editable_fields":["customer"],"frequency":{"type":"one_time"},"invoice_id":"invoice_id","metadata":{},"refund_ids":["string"],"retry_count":0,"review_required":true,"row_version":0,"status":"open","subscription_ids":["string"],"tags":["refunded"],"tax":0,"total_amount":0,"collection_method":"auto_charge","due_at":"2019-12-27T18:11:19.117Z","dunning_state":"not_started","finalized_at":"2019-12-27T18:11:19.117Z","hosted_url":"hosted_url","lines":[{"amount":0,"kind":"subscription","quantity":0,"tax":0,"tax_inclusive":true,"unit_amount":0,"addon_id":"addon_id","description":"description","name":"name","period_end":"2019-12-27T18:11:19.117Z","period_start":"2019-12-27T18:11:19.117Z","pricing_caption":"pricing_caption","pricing_model":"flat","product_id":"product_id","subscription_id":"subscription_id","tax_rate":0}],"memo":"memo","next_reminder_at":"2019-12-27T18:11:19.117Z","next_retry_at":"2019-12-27T18:11:19.117Z","payment_method_id":"payment_method_id","payment_terms_days":0,"payments":[{"amount":0,"created_at":"2019-12-27T18:11:19.117Z","payment_id":"payment_id","retry_attempt":0,"status":"succeeded"}],"pdf_url":"pdf_url","reminder_settings":{"kind":"snapshot","offsets_minutes":[0],"paused":true,"reminders_enabled":true},"review_deadline":"2019-12-27T18:11:19.117Z","sent_at":"2019-12-27T18:11:19.117Z"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .subscriptions()
        .retrieve_upcoming_invoice()
        .subscription_id(subscription_id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/subscriptions/subscription_id/upcoming-invoice",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn subscriptions_retrieve_usage_history() {
    let subscription_id = "subscription_id";
    let query = r#"{"end_date":"2019-12-27T18:11:19.117Z","meter_id":"meter_id","page_number":0,"page_size":0,"start_date":"2019-12-27T18:11:19.117Z"}"#;
    let response = r#"{"items":[{"end_date":"2019-12-27T18:11:19.117Z","meters":[{"id":"id","chargeable_units":"chargeable_units","consumed_units":"consumed_units","currency":"AED","free_threshold":0,"name":"name","price_per_unit":"price_per_unit","total_price":0}],"start_date":"2019-12-27T18:11:19.117Z"}]}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .subscriptions()
        .retrieve_usage_history()
        .subscription_id(subscription_id)
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/subscriptions/subscription_id/usage-history",
            query: &[
                ("end_date", "2019-12-27T18:11:19.117Z"),
                ("meter_id", "meter_id"),
                ("page_number", "0"),
                ("page_size", "0"),
                ("start_date", "2019-12-27T18:11:19.117Z"),
            ],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn subscriptions_start_trial() {
    let body = r#"{"collection_method":"auto_charge","currency":"AED","customer_id":"customer_id","product_id":"product_id","billing_address":{"country":"AF","city":"city","state":"state","street":"street","zipcode":"zipcode"},"payment_method_id":"payment_method_id","payment_terms":{"type":"due_on_receipt"},"quantity":0,"review_required":true,"tax_id":"tax_id","trial_period_days":0}"#;
    let response = r#"{"invoice_id":"invoice_id","subscription_id":"subscription_id","trial_ends_at":"2019-12-27T18:11:19.117Z"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .subscriptions()
        .start_trial()
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/billing/subscriptions",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn subscriptions_update_payment_method() {
    let subscription_id = "subscription_id";
    let body = r#"{"type":"new","allowed_payment_method_types":["ach"],"return_url":"return_url"}"#;
    let response = r#"{"client_secret":"client_secret","expires_on":"2019-12-27T18:11:19.117Z","payment_id":"payment_id","payment_link":"payment_link"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .subscriptions()
        .update_payment_method()
        .subscription_id(subscription_id)
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/subscriptions/subscription_id/update-payment-method",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn invoices_create() {
    let body = r#"{"collection_method":"auto_charge","currency":"AED","customer_id":"customer_id","items":[{"description":"description","kind":"custom","tax_category":"digital_products","unit_amount":0,"quantity":0}],"billing_address":{"country":"AF","city":"city","state":"state","street":"street","zipcode":"zipcode"},"cc_emails":["string"],"customer_email":"customer_email","discount_ids":["string"],"due_at":"2019-12-27T18:11:19.117Z","dunning":{"reminders_enabled":true,"offsets_days":[0]},"memo":"memo","metadata":{"foo":"string"},"payment_method_id":"payment_method_id","payment_terms":{"type":"due_on_receipt"},"review_required":true,"tax_id":"tax_id"}"#;
    let response = r#"{"allowed_actions":["edit"],"amount_due":0,"amount_paid":0,"amount_refunded":0,"billing_mode":"normal","business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","credits":0,"currency":"AED","customer":{"billing_address":{"city":"city","country":"AF","state":"state","street":"street","zipcode":"zipcode"},"cc_emails":["string"],"customer_id":"customer_id","email":"email","tax_id":"tax_id"},"discount_ids":["string"],"editable_fields":["customer"],"frequency":{"type":"one_time"},"invoice_id":"invoice_id","metadata":{},"refund_ids":["string"],"retry_count":0,"review_required":true,"row_version":0,"status":"open","subscription_ids":["string"],"tags":["refunded"],"tax":0,"total_amount":0,"collection_method":"auto_charge","due_at":"2019-12-27T18:11:19.117Z","dunning_state":"not_started","finalized_at":"2019-12-27T18:11:19.117Z","hosted_url":"hosted_url","lines":[{"amount":0,"kind":"subscription","quantity":0,"tax":0,"tax_inclusive":true,"unit_amount":0,"addon_id":"addon_id","description":"description","name":"name","period_end":"2019-12-27T18:11:19.117Z","period_start":"2019-12-27T18:11:19.117Z","pricing_caption":"pricing_caption","pricing_model":"flat","product_id":"product_id","subscription_id":"subscription_id","tax_rate":0}],"memo":"memo","next_reminder_at":"2019-12-27T18:11:19.117Z","next_retry_at":"2019-12-27T18:11:19.117Z","payment_method_id":"payment_method_id","payment_terms_days":0,"payments":[{"amount":0,"created_at":"2019-12-27T18:11:19.117Z","payment_id":"payment_id","retry_attempt":0,"status":"succeeded"}],"pdf_url":"pdf_url","reminder_settings":{"kind":"snapshot","offsets_minutes":[0],"paused":true,"reminders_enabled":true},"review_deadline":"2019-12-27T18:11:19.117Z","sent_at":"2019-12-27T18:11:19.117Z"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .invoices()
        .create()
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/billing/invoices",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn invoices_retrieve() {
    let invoice_id = "invoice_id";
    let response = r#"{"allowed_actions":["edit"],"amount_due":0,"amount_paid":0,"amount_refunded":0,"billing_mode":"normal","business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","credits":0,"currency":"AED","customer":{"billing_address":{"city":"city","country":"AF","state":"state","street":"street","zipcode":"zipcode"},"cc_emails":["string"],"customer_id":"customer_id","email":"email","tax_id":"tax_id"},"discount_ids":["string"],"editable_fields":["customer"],"frequency":{"type":"one_time"},"invoice_id":"invoice_id","metadata":{},"refund_ids":["string"],"retry_count":0,"review_required":true,"row_version":0,"status":"open","subscription_ids":["string"],"tags":["refunded"],"tax":0,"total_amount":0,"collection_method":"auto_charge","due_at":"2019-12-27T18:11:19.117Z","dunning_state":"not_started","finalized_at":"2019-12-27T18:11:19.117Z","hosted_url":"hosted_url","lines":[{"amount":0,"kind":"subscription","quantity":0,"tax":0,"tax_inclusive":true,"unit_amount":0,"addon_id":"addon_id","description":"description","name":"name","period_end":"2019-12-27T18:11:19.117Z","period_start":"2019-12-27T18:11:19.117Z","pricing_caption":"pricing_caption","pricing_model":"flat","product_id":"product_id","subscription_id":"subscription_id","tax_rate":0}],"memo":"memo","next_reminder_at":"2019-12-27T18:11:19.117Z","next_retry_at":"2019-12-27T18:11:19.117Z","payment_method_id":"payment_method_id","payment_terms_days":0,"payments":[{"amount":0,"created_at":"2019-12-27T18:11:19.117Z","payment_id":"payment_id","retry_attempt":0,"status":"succeeded"}],"pdf_url":"pdf_url","reminder_settings":{"kind":"snapshot","offsets_minutes":[0],"paused":true,"reminders_enabled":true},"review_deadline":"2019-12-27T18:11:19.117Z","sent_at":"2019-12-27T18:11:19.117Z"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .invoices()
        .retrieve()
        .invoice_id(invoice_id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/billing/invoices/invoice_id",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn invoices_update() {
    let invoice_id = "invoice_id";
    let if_match = "If-Match";
    let body = r#"{"billing_address":{"country":"AF","city":"city","state":"state","street":"street","zipcode":"zipcode"},"cc_emails":["string"],"collection_method":"auto_charge","currency":"AED","customer_email":"customer_email","customer_id":"customer_id","discount_ids":["string"],"due_at":"2019-12-27T18:11:19.117Z","dunning":{"reminders_enabled":true,"offsets_days":[0]},"items":[{"description":"description","kind":"custom","tax_category":"digital_products","unit_amount":0,"quantity":0}],"memo":"memo","metadata":{"foo":"string"},"payment_method_id":"payment_method_id","payment_terms":{"type":"due_on_receipt"},"review_required":true,"tax_id":"tax_id"}"#;
    let response = r#"{"allowed_actions":["edit"],"amount_due":0,"amount_paid":0,"amount_refunded":0,"billing_mode":"normal","business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","credits":0,"currency":"AED","customer":{"billing_address":{"city":"city","country":"AF","state":"state","street":"street","zipcode":"zipcode"},"cc_emails":["string"],"customer_id":"customer_id","email":"email","tax_id":"tax_id"},"discount_ids":["string"],"editable_fields":["customer"],"frequency":{"type":"one_time"},"invoice_id":"invoice_id","metadata":{},"refund_ids":["string"],"retry_count":0,"review_required":true,"row_version":0,"status":"open","subscription_ids":["string"],"tags":["refunded"],"tax":0,"total_amount":0,"collection_method":"auto_charge","due_at":"2019-12-27T18:11:19.117Z","dunning_state":"not_started","finalized_at":"2019-12-27T18:11:19.117Z","hosted_url":"hosted_url","lines":[{"amount":0,"kind":"subscription","quantity":0,"tax":0,"tax_inclusive":true,"unit_amount":0,"addon_id":"addon_id","description":"description","name":"name","period_end":"2019-12-27T18:11:19.117Z","period_start":"2019-12-27T18:11:19.117Z","pricing_caption":"pricing_caption","pricing_model":"flat","product_id":"product_id","subscription_id":"subscription_id","tax_rate":0}],"memo":"memo","next_reminder_at":"2019-12-27T18:11:19.117Z","next_retry_at":"2019-12-27T18:11:19.117Z","payment_method_id":"payment_method_id","payment_terms_days":0,"payments":[{"amount":0,"created_at":"2019-12-27T18:11:19.117Z","payment_id":"payment_id","retry_attempt":0,"status":"succeeded"}],"pdf_url":"pdf_url","reminder_settings":{"kind":"snapshot","offsets_minutes":[0],"paused":true,"reminders_enabled":true},"review_deadline":"2019-12-27T18:11:19.117Z","sent_at":"2019-12-27T18:11:19.117Z"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .invoices()
        .update()
        .invoice_id(invoice_id)
        .if_match(if_match)
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "PATCH",
            path: "/billing/invoices/invoice_id",
            query: &[],
            headers: &[("If-Match", "If-Match")],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn invoices_list() {
    let query = r#"{"collection_method":"auto_charge","created_at_gte":"2019-12-27T18:11:19.117Z","created_at_lte":"2019-12-27T18:11:19.117Z","customer_id":"customer_id","due_at_gte":"2019-12-27T18:11:19.117Z","due_at_lte":"2019-12-27T18:11:19.117Z","page_number":0,"page_size":0,"status":["open"],"subscription_id":"subscription_id","tags":["refunded"],"total_amount_gte":0,"total_amount_lte":0}"#;
    let response = r#"{"items":[{"allowed_actions":["edit"],"amount_due":0,"amount_paid":0,"amount_refunded":0,"billing_mode":"normal","business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","credits":0,"currency":"AED","customer":{"billing_address":{"city":"city","country":"AF","state":"state","street":"street","zipcode":"zipcode"},"cc_emails":["string"],"customer_id":"customer_id","email":"email","tax_id":"tax_id"},"discount_ids":["string"],"editable_fields":["customer"],"frequency":{"type":"one_time"},"invoice_id":"invoice_id","metadata":{},"refund_ids":["string"],"retry_count":0,"review_required":true,"row_version":0,"status":"open","subscription_ids":["string"],"tags":["refunded"],"tax":0,"total_amount":0,"collection_method":"auto_charge","due_at":"2019-12-27T18:11:19.117Z","dunning_state":"not_started","finalized_at":"2019-12-27T18:11:19.117Z","hosted_url":"hosted_url","lines":[{"amount":0,"kind":"subscription","quantity":0,"tax":0,"tax_inclusive":true,"unit_amount":0,"addon_id":"addon_id","description":"description","name":"name","period_end":"2019-12-27T18:11:19.117Z","period_start":"2019-12-27T18:11:19.117Z","pricing_caption":"pricing_caption","pricing_model":"flat","product_id":"product_id","subscription_id":"subscription_id","tax_rate":0}],"memo":"memo","next_reminder_at":"2019-12-27T18:11:19.117Z","next_retry_at":"2019-12-27T18:11:19.117Z","payment_method_id":"payment_method_id","payment_terms_days":0,"payments":[{"amount":0,"created_at":"2019-12-27T18:11:19.117Z","payment_id":"payment_id","retry_attempt":0,"status":"succeeded"}],"pdf_url":"pdf_url","reminder_settings":{"kind":"snapshot","offsets_minutes":[0],"paused":true,"reminders_enabled":true},"review_deadline":"2019-12-27T18:11:19.117Z","sent_at":"2019-12-27T18:11:19.117Z"}]}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .invoices()
        .list()
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/billing/invoices",
            query: &[
                ("collection_method", "auto_charge"),
                ("created_at_gte", "2019-12-27T18:11:19.117Z"),
                ("created_at_lte", "2019-12-27T18:11:19.117Z"),
                ("customer_id", "customer_id"),
                ("due_at_gte", "2019-12-27T18:11:19.117Z"),
                ("due_at_lte", "2019-12-27T18:11:19.117Z"),
                ("page_number", "0"),
                ("page_size", "0"),
                ("status", "open"),
                ("subscription_id", "subscription_id"),
                ("tags", "refunded"),
                ("total_amount_gte", "0"),
                ("total_amount_lte", "0"),
            ],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn invoices_delete() {
    let invoice_id = "invoice_id";
    let if_match = "If-Match";
    let (server, client) = setup(ResponseTemplate::new(200)).await;
    client
        .invoices()
        .delete()
        .invoice_id(invoice_id)
        .if_match(if_match)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "DELETE",
            path: "/billing/invoices/invoice_id",
            query: &[],
            headers: &[("If-Match", "If-Match")],
            body: None,
        },
    )
    .await;
}

#[tokio::test]
async fn invoices_add_note() {
    let invoice_id = "invoice_id";
    let body = r#"{"text":"text"}"#;
    let response = r#"{"allowed_actions":["edit"],"amount_due":0,"amount_paid":0,"amount_refunded":0,"billing_mode":"normal","business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","credits":0,"currency":"AED","customer":{"billing_address":{"city":"city","country":"AF","state":"state","street":"street","zipcode":"zipcode"},"cc_emails":["string"],"customer_id":"customer_id","email":"email","tax_id":"tax_id"},"discount_ids":["string"],"editable_fields":["customer"],"frequency":{"type":"one_time"},"invoice_id":"invoice_id","metadata":{},"refund_ids":["string"],"retry_count":0,"review_required":true,"row_version":0,"status":"open","subscription_ids":["string"],"tags":["refunded"],"tax":0,"total_amount":0,"collection_method":"auto_charge","due_at":"2019-12-27T18:11:19.117Z","dunning_state":"not_started","finalized_at":"2019-12-27T18:11:19.117Z","hosted_url":"hosted_url","lines":[{"amount":0,"kind":"subscription","quantity":0,"tax":0,"tax_inclusive":true,"unit_amount":0,"addon_id":"addon_id","description":"description","name":"name","period_end":"2019-12-27T18:11:19.117Z","period_start":"2019-12-27T18:11:19.117Z","pricing_caption":"pricing_caption","pricing_model":"flat","product_id":"product_id","subscription_id":"subscription_id","tax_rate":0}],"memo":"memo","next_reminder_at":"2019-12-27T18:11:19.117Z","next_retry_at":"2019-12-27T18:11:19.117Z","payment_method_id":"payment_method_id","payment_terms_days":0,"payments":[{"amount":0,"created_at":"2019-12-27T18:11:19.117Z","payment_id":"payment_id","retry_attempt":0,"status":"succeeded"}],"pdf_url":"pdf_url","reminder_settings":{"kind":"snapshot","offsets_minutes":[0],"paused":true,"reminders_enabled":true},"review_deadline":"2019-12-27T18:11:19.117Z","sent_at":"2019-12-27T18:11:19.117Z"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .invoices()
        .add_note()
        .invoice_id(invoice_id)
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/billing/invoices/invoice_id/notes",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn invoices_create_hosted_link() {
    let invoice_id = "invoice_id";
    let response = r#"{"expires_at":"2019-12-27T18:11:19.117Z","hosted_url":"hosted_url"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .invoices()
        .create_hosted_link()
        .invoice_id(invoice_id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/billing/invoices/invoice_id/hosted-link",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn invoices_duplicate() {
    let invoice_id = "invoice_id";
    let response = r#"{"allowed_actions":["edit"],"amount_due":0,"amount_paid":0,"amount_refunded":0,"billing_mode":"normal","business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","credits":0,"currency":"AED","customer":{"billing_address":{"city":"city","country":"AF","state":"state","street":"street","zipcode":"zipcode"},"cc_emails":["string"],"customer_id":"customer_id","email":"email","tax_id":"tax_id"},"discount_ids":["string"],"editable_fields":["customer"],"frequency":{"type":"one_time"},"invoice_id":"invoice_id","metadata":{},"refund_ids":["string"],"retry_count":0,"review_required":true,"row_version":0,"status":"open","subscription_ids":["string"],"tags":["refunded"],"tax":0,"total_amount":0,"collection_method":"auto_charge","due_at":"2019-12-27T18:11:19.117Z","dunning_state":"not_started","finalized_at":"2019-12-27T18:11:19.117Z","hosted_url":"hosted_url","lines":[{"amount":0,"kind":"subscription","quantity":0,"tax":0,"tax_inclusive":true,"unit_amount":0,"addon_id":"addon_id","description":"description","name":"name","period_end":"2019-12-27T18:11:19.117Z","period_start":"2019-12-27T18:11:19.117Z","pricing_caption":"pricing_caption","pricing_model":"flat","product_id":"product_id","subscription_id":"subscription_id","tax_rate":0}],"memo":"memo","next_reminder_at":"2019-12-27T18:11:19.117Z","next_retry_at":"2019-12-27T18:11:19.117Z","payment_method_id":"payment_method_id","payment_terms_days":0,"payments":[{"amount":0,"created_at":"2019-12-27T18:11:19.117Z","payment_id":"payment_id","retry_attempt":0,"status":"succeeded"}],"pdf_url":"pdf_url","reminder_settings":{"kind":"snapshot","offsets_minutes":[0],"paused":true,"reminders_enabled":true},"review_deadline":"2019-12-27T18:11:19.117Z","sent_at":"2019-12-27T18:11:19.117Z"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .invoices()
        .duplicate()
        .invoice_id(invoice_id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/billing/invoices/invoice_id/duplicate",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn invoices_finalize() {
    let invoice_id = "invoice_id";
    let if_match = "If-Match";
    let body = r#"{"cc_emails":["string"],"customer_email":"customer_email","send":true}"#;
    let response = r#"{"allowed_actions":["edit"],"amount_due":0,"amount_paid":0,"amount_refunded":0,"billing_mode":"normal","business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","credits":0,"currency":"AED","customer":{"billing_address":{"city":"city","country":"AF","state":"state","street":"street","zipcode":"zipcode"},"cc_emails":["string"],"customer_id":"customer_id","email":"email","tax_id":"tax_id"},"discount_ids":["string"],"editable_fields":["customer"],"frequency":{"type":"one_time"},"invoice_id":"invoice_id","metadata":{},"refund_ids":["string"],"retry_count":0,"review_required":true,"row_version":0,"status":"open","subscription_ids":["string"],"tags":["refunded"],"tax":0,"total_amount":0,"collection_method":"auto_charge","due_at":"2019-12-27T18:11:19.117Z","dunning_state":"not_started","finalized_at":"2019-12-27T18:11:19.117Z","hosted_url":"hosted_url","lines":[{"amount":0,"kind":"subscription","quantity":0,"tax":0,"tax_inclusive":true,"unit_amount":0,"addon_id":"addon_id","description":"description","name":"name","period_end":"2019-12-27T18:11:19.117Z","period_start":"2019-12-27T18:11:19.117Z","pricing_caption":"pricing_caption","pricing_model":"flat","product_id":"product_id","subscription_id":"subscription_id","tax_rate":0}],"memo":"memo","next_reminder_at":"2019-12-27T18:11:19.117Z","next_retry_at":"2019-12-27T18:11:19.117Z","payment_method_id":"payment_method_id","payment_terms_days":0,"payments":[{"amount":0,"created_at":"2019-12-27T18:11:19.117Z","payment_id":"payment_id","retry_attempt":0,"status":"succeeded"}],"pdf_url":"pdf_url","reminder_settings":{"kind":"snapshot","offsets_minutes":[0],"paused":true,"reminders_enabled":true},"review_deadline":"2019-12-27T18:11:19.117Z","sent_at":"2019-12-27T18:11:19.117Z"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .invoices()
        .finalize()
        .invoice_id(invoice_id)
        .if_match(if_match)
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/billing/invoices/invoice_id/finalize",
            query: &[],
            headers: &[("If-Match", "If-Match")],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn invoices_list_events() {
    let invoice_id = "invoice_id";
    let response = r#"{"items":[{"actor":"actor","created_at":"2019-12-27T18:11:19.117Z","event_id":"event_id","event_type":"event_type","payload":{},"row_version":0,"actor_email":"actor_email"}]}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .invoices()
        .list_events()
        .invoice_id(invoice_id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/billing/invoices/invoice_id/events",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn invoices_mark_uncollectable() {
    let invoice_id = "invoice_id";
    let if_match = "If-Match";
    let response = r#"{"allowed_actions":["edit"],"amount_due":0,"amount_paid":0,"amount_refunded":0,"billing_mode":"normal","business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","credits":0,"currency":"AED","customer":{"billing_address":{"city":"city","country":"AF","state":"state","street":"street","zipcode":"zipcode"},"cc_emails":["string"],"customer_id":"customer_id","email":"email","tax_id":"tax_id"},"discount_ids":["string"],"editable_fields":["customer"],"frequency":{"type":"one_time"},"invoice_id":"invoice_id","metadata":{},"refund_ids":["string"],"retry_count":0,"review_required":true,"row_version":0,"status":"open","subscription_ids":["string"],"tags":["refunded"],"tax":0,"total_amount":0,"collection_method":"auto_charge","due_at":"2019-12-27T18:11:19.117Z","dunning_state":"not_started","finalized_at":"2019-12-27T18:11:19.117Z","hosted_url":"hosted_url","lines":[{"amount":0,"kind":"subscription","quantity":0,"tax":0,"tax_inclusive":true,"unit_amount":0,"addon_id":"addon_id","description":"description","name":"name","period_end":"2019-12-27T18:11:19.117Z","period_start":"2019-12-27T18:11:19.117Z","pricing_caption":"pricing_caption","pricing_model":"flat","product_id":"product_id","subscription_id":"subscription_id","tax_rate":0}],"memo":"memo","next_reminder_at":"2019-12-27T18:11:19.117Z","next_retry_at":"2019-12-27T18:11:19.117Z","payment_method_id":"payment_method_id","payment_terms_days":0,"payments":[{"amount":0,"created_at":"2019-12-27T18:11:19.117Z","payment_id":"payment_id","retry_attempt":0,"status":"succeeded"}],"pdf_url":"pdf_url","reminder_settings":{"kind":"snapshot","offsets_minutes":[0],"paused":true,"reminders_enabled":true},"review_deadline":"2019-12-27T18:11:19.117Z","sent_at":"2019-12-27T18:11:19.117Z"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .invoices()
        .mark_uncollectable()
        .invoice_id(invoice_id)
        .if_match(if_match)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/billing/invoices/invoice_id/mark-uncollectable",
            query: &[],
            headers: &[("If-Match", "If-Match")],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn invoices_preview() {
    let body = r#"{"collection_method":"auto_charge","currency":"AED","customer_id":"customer_id","items":[{"description":"description","kind":"custom","tax_category":"digital_products","unit_amount":0,"quantity":0}],"billing_address":{"country":"AF","city":"city","state":"state","street":"street","zipcode":"zipcode"},"cc_emails":["string"],"customer_email":"customer_email","discount_ids":["string"],"due_at":"2019-12-27T18:11:19.117Z","dunning":{"reminders_enabled":true,"offsets_days":[0]},"memo":"memo","metadata":{"foo":"string"},"payment_method_id":"payment_method_id","payment_terms":{"type":"due_on_receipt"},"review_required":true,"tax_id":"tax_id"}"#;
    let query = r#"{"format":"json"}"#;
    let (server, client) = setup(ResponseTemplate::new(200).set_body_string("Example data")).await;
    let result = client
        .invoices()
        .preview()
        .body(parse(body))
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/billing/invoices/preview",
            query: &[("format", "json")],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(result, b"Example data");
}

#[tokio::test]
async fn invoices_preview_existing() {
    let invoice_id = "invoice_id";
    let query = r#"{"format":"json"}"#;
    let (server, client) = setup(ResponseTemplate::new(200).set_body_string("Example data")).await;
    let result = client
        .invoices()
        .preview_existing()
        .invoice_id(invoice_id)
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/billing/invoices/invoice_id/preview",
            query: &[("format", "json")],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(result, b"Example data");
}

#[tokio::test]
async fn invoices_retry() {
    let invoice_id = "invoice_id";
    let if_match = "If-Match";
    let response = r#"{"allowed_actions":["edit"],"amount_due":0,"amount_paid":0,"amount_refunded":0,"billing_mode":"normal","business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","credits":0,"currency":"AED","customer":{"billing_address":{"city":"city","country":"AF","state":"state","street":"street","zipcode":"zipcode"},"cc_emails":["string"],"customer_id":"customer_id","email":"email","tax_id":"tax_id"},"discount_ids":["string"],"editable_fields":["customer"],"frequency":{"type":"one_time"},"invoice_id":"invoice_id","metadata":{},"refund_ids":["string"],"retry_count":0,"review_required":true,"row_version":0,"status":"open","subscription_ids":["string"],"tags":["refunded"],"tax":0,"total_amount":0,"collection_method":"auto_charge","due_at":"2019-12-27T18:11:19.117Z","dunning_state":"not_started","finalized_at":"2019-12-27T18:11:19.117Z","hosted_url":"hosted_url","lines":[{"amount":0,"kind":"subscription","quantity":0,"tax":0,"tax_inclusive":true,"unit_amount":0,"addon_id":"addon_id","description":"description","name":"name","period_end":"2019-12-27T18:11:19.117Z","period_start":"2019-12-27T18:11:19.117Z","pricing_caption":"pricing_caption","pricing_model":"flat","product_id":"product_id","subscription_id":"subscription_id","tax_rate":0}],"memo":"memo","next_reminder_at":"2019-12-27T18:11:19.117Z","next_retry_at":"2019-12-27T18:11:19.117Z","payment_method_id":"payment_method_id","payment_terms_days":0,"payments":[{"amount":0,"created_at":"2019-12-27T18:11:19.117Z","payment_id":"payment_id","retry_attempt":0,"status":"succeeded"}],"pdf_url":"pdf_url","reminder_settings":{"kind":"snapshot","offsets_minutes":[0],"paused":true,"reminders_enabled":true},"review_deadline":"2019-12-27T18:11:19.117Z","sent_at":"2019-12-27T18:11:19.117Z"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .invoices()
        .retry()
        .invoice_id(invoice_id)
        .if_match(if_match)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/billing/invoices/invoice_id/retry",
            query: &[],
            headers: &[("If-Match", "If-Match")],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn invoices_send() {
    let invoice_id = "invoice_id";
    let if_match = "If-Match";
    let response = r#"{"allowed_actions":["edit"],"amount_due":0,"amount_paid":0,"amount_refunded":0,"billing_mode":"normal","business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","credits":0,"currency":"AED","customer":{"billing_address":{"city":"city","country":"AF","state":"state","street":"street","zipcode":"zipcode"},"cc_emails":["string"],"customer_id":"customer_id","email":"email","tax_id":"tax_id"},"discount_ids":["string"],"editable_fields":["customer"],"frequency":{"type":"one_time"},"invoice_id":"invoice_id","metadata":{},"refund_ids":["string"],"retry_count":0,"review_required":true,"row_version":0,"status":"open","subscription_ids":["string"],"tags":["refunded"],"tax":0,"total_amount":0,"collection_method":"auto_charge","due_at":"2019-12-27T18:11:19.117Z","dunning_state":"not_started","finalized_at":"2019-12-27T18:11:19.117Z","hosted_url":"hosted_url","lines":[{"amount":0,"kind":"subscription","quantity":0,"tax":0,"tax_inclusive":true,"unit_amount":0,"addon_id":"addon_id","description":"description","name":"name","period_end":"2019-12-27T18:11:19.117Z","period_start":"2019-12-27T18:11:19.117Z","pricing_caption":"pricing_caption","pricing_model":"flat","product_id":"product_id","subscription_id":"subscription_id","tax_rate":0}],"memo":"memo","next_reminder_at":"2019-12-27T18:11:19.117Z","next_retry_at":"2019-12-27T18:11:19.117Z","payment_method_id":"payment_method_id","payment_terms_days":0,"payments":[{"amount":0,"created_at":"2019-12-27T18:11:19.117Z","payment_id":"payment_id","retry_attempt":0,"status":"succeeded"}],"pdf_url":"pdf_url","reminder_settings":{"kind":"snapshot","offsets_minutes":[0],"paused":true,"reminders_enabled":true},"review_deadline":"2019-12-27T18:11:19.117Z","sent_at":"2019-12-27T18:11:19.117Z"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .invoices()
        .send()
        .invoice_id(invoice_id)
        .if_match(if_match)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/billing/invoices/invoice_id/send",
            query: &[],
            headers: &[("If-Match", "If-Match")],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn invoices_update_dunning() {
    let invoice_id = "invoice_id";
    let if_match = "If-Match";
    let body = r#"{"action":"pause","offsets_days":[0]}"#;
    let response = r#"{"allowed_actions":["edit"],"amount_due":0,"amount_paid":0,"amount_refunded":0,"billing_mode":"normal","business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","credits":0,"currency":"AED","customer":{"billing_address":{"city":"city","country":"AF","state":"state","street":"street","zipcode":"zipcode"},"cc_emails":["string"],"customer_id":"customer_id","email":"email","tax_id":"tax_id"},"discount_ids":["string"],"editable_fields":["customer"],"frequency":{"type":"one_time"},"invoice_id":"invoice_id","metadata":{},"refund_ids":["string"],"retry_count":0,"review_required":true,"row_version":0,"status":"open","subscription_ids":["string"],"tags":["refunded"],"tax":0,"total_amount":0,"collection_method":"auto_charge","due_at":"2019-12-27T18:11:19.117Z","dunning_state":"not_started","finalized_at":"2019-12-27T18:11:19.117Z","hosted_url":"hosted_url","lines":[{"amount":0,"kind":"subscription","quantity":0,"tax":0,"tax_inclusive":true,"unit_amount":0,"addon_id":"addon_id","description":"description","name":"name","period_end":"2019-12-27T18:11:19.117Z","period_start":"2019-12-27T18:11:19.117Z","pricing_caption":"pricing_caption","pricing_model":"flat","product_id":"product_id","subscription_id":"subscription_id","tax_rate":0}],"memo":"memo","next_reminder_at":"2019-12-27T18:11:19.117Z","next_retry_at":"2019-12-27T18:11:19.117Z","payment_method_id":"payment_method_id","payment_terms_days":0,"payments":[{"amount":0,"created_at":"2019-12-27T18:11:19.117Z","payment_id":"payment_id","retry_attempt":0,"status":"succeeded"}],"pdf_url":"pdf_url","reminder_settings":{"kind":"snapshot","offsets_minutes":[0],"paused":true,"reminders_enabled":true},"review_deadline":"2019-12-27T18:11:19.117Z","sent_at":"2019-12-27T18:11:19.117Z"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .invoices()
        .update_dunning()
        .invoice_id(invoice_id)
        .if_match(if_match)
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/billing/invoices/invoice_id/dunning",
            query: &[],
            headers: &[("If-Match", "If-Match")],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn invoices_void() {
    let invoice_id = "invoice_id";
    let if_match = "If-Match";
    let response = r#"{"allowed_actions":["edit"],"amount_due":0,"amount_paid":0,"amount_refunded":0,"billing_mode":"normal","business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","credits":0,"currency":"AED","customer":{"billing_address":{"city":"city","country":"AF","state":"state","street":"street","zipcode":"zipcode"},"cc_emails":["string"],"customer_id":"customer_id","email":"email","tax_id":"tax_id"},"discount_ids":["string"],"editable_fields":["customer"],"frequency":{"type":"one_time"},"invoice_id":"invoice_id","metadata":{},"refund_ids":["string"],"retry_count":0,"review_required":true,"row_version":0,"status":"open","subscription_ids":["string"],"tags":["refunded"],"tax":0,"total_amount":0,"collection_method":"auto_charge","due_at":"2019-12-27T18:11:19.117Z","dunning_state":"not_started","finalized_at":"2019-12-27T18:11:19.117Z","hosted_url":"hosted_url","lines":[{"amount":0,"kind":"subscription","quantity":0,"tax":0,"tax_inclusive":true,"unit_amount":0,"addon_id":"addon_id","description":"description","name":"name","period_end":"2019-12-27T18:11:19.117Z","period_start":"2019-12-27T18:11:19.117Z","pricing_caption":"pricing_caption","pricing_model":"flat","product_id":"product_id","subscription_id":"subscription_id","tax_rate":0}],"memo":"memo","next_reminder_at":"2019-12-27T18:11:19.117Z","next_retry_at":"2019-12-27T18:11:19.117Z","payment_method_id":"payment_method_id","payment_terms_days":0,"payments":[{"amount":0,"created_at":"2019-12-27T18:11:19.117Z","payment_id":"payment_id","retry_attempt":0,"status":"succeeded"}],"pdf_url":"pdf_url","reminder_settings":{"kind":"snapshot","offsets_minutes":[0],"paused":true,"reminders_enabled":true},"review_deadline":"2019-12-27T18:11:19.117Z","sent_at":"2019-12-27T18:11:19.117Z"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .invoices()
        .void()
        .invoice_id(invoice_id)
        .if_match(if_match)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/billing/invoices/invoice_id/void",
            query: &[],
            headers: &[("If-Match", "If-Match")],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn invoices_payments_retrieve() {
    let payment_id = "payment_id";
    let query = r#"{"token":"token"}"#;
    let (server, client) = setup(ResponseTemplate::new(200).set_body_string("Example data")).await;
    let result = client
        .invoices()
        .payments()
        .retrieve()
        .payment_id(payment_id)
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/invoices/payments/payment_id",
            query: &[("token", "token")],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(result, b"Example data");
}

#[tokio::test]
async fn invoices_payments_retrieve_payout() {
    let payout_id = "payout_id";
    let query = r#"{"token":"token"}"#;
    let (server, client) = setup(ResponseTemplate::new(200).set_body_string("Example data")).await;
    let result = client
        .invoices()
        .payments()
        .retrieve_payout()
        .payout_id(payout_id)
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/invoices/payouts/payout_id",
            query: &[("token", "token")],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(result, b"Example data");
}

#[tokio::test]
async fn invoices_payments_retrieve_refund() {
    let refund_id = "refund_id";
    let query = r#"{"token":"token"}"#;
    let (server, client) = setup(ResponseTemplate::new(200).set_body_string("Example data")).await;
    let result = client
        .invoices()
        .payments()
        .retrieve_refund()
        .refund_id(refund_id)
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/invoices/refunds/refund_id",
            query: &[("token", "token")],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(result, b"Example data");
}

#[tokio::test]
async fn licenses_activate() {
    let body = r#"{"license_key":"license_key","name":"name"}"#;
    let response = r#"{"id":"lki_123","business_id":"business_id","created_at":"2024-01-01T00:00:00Z","customer":{"customer_id":"customer_id","email":"email","name":"name","metadata":{"foo":"string"},"phone_number":"phone_number"},"license_key_id":"lic_123","name":"Production Server 1","product":{"product_id":"product_id","name":"name"}}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .licenses()
        .activate()
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/licenses/activate",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn licenses_deactivate() {
    let body =
        r#"{"license_key":"license_key","license_key_instance_id":"license_key_instance_id"}"#;
    let (server, client) = setup(ResponseTemplate::new(200)).await;
    client
        .licenses()
        .deactivate()
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/licenses/deactivate",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
}

#[tokio::test]
async fn licenses_validate() {
    let body = r#"{"license_key":"2b1f8e2d-c41e-4e8f-b2d3-d9fd61c38f43","license_key_instance_id":"lki_123"}"#;
    let response = r#"{"valid":true}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .licenses()
        .validate()
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/licenses/validate",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn license_keys_create() {
    let body = r#"{"customer_id":"customer_id","key":"key","product_id":"product_id","activations_limit":0,"expires_at":"2019-12-27T18:11:19.117Z","external_license_id":"external_license_id","subscription_id":"subscription_id"}"#;
    let response = r#"{"id":"lic_123","brand_id":"brand_id","business_id":"business_id","created_at":"2024-01-01T00:00:00Z","customer_id":"cus_123","instances_count":0,"key":"key","product_id":"product_id","source":"auto","status":"active","activations_limit":5,"expires_at":"2024-12-31T23:59:59Z","external_license_id":"external_license_id","payment_id":"payment_id","subscription_id":"subscription_id"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .license_keys()
        .create()
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/license_keys",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn license_keys_retrieve() {
    let id = "id";
    let response = r#"{"id":"lic_123","brand_id":"brand_id","business_id":"business_id","created_at":"2024-01-01T00:00:00Z","customer_id":"cus_123","instances_count":0,"key":"key","product_id":"product_id","source":"auto","status":"active","activations_limit":5,"expires_at":"2024-12-31T23:59:59Z","external_license_id":"external_license_id","payment_id":"payment_id","subscription_id":"subscription_id"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .license_keys()
        .retrieve()
        .id(id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/license_keys/id",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn license_keys_update() {
    let id = "id";
    let body = r#"{"activations_limit":0,"disabled":true,"expires_at":"2019-12-27T18:11:19.117Z"}"#;
    let response = r#"{"id":"lic_123","brand_id":"brand_id","business_id":"business_id","created_at":"2024-01-01T00:00:00Z","customer_id":"cus_123","instances_count":0,"key":"key","product_id":"product_id","source":"auto","status":"active","activations_limit":5,"expires_at":"2024-12-31T23:59:59Z","external_license_id":"external_license_id","payment_id":"payment_id","subscription_id":"subscription_id"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .license_keys()
        .update()
        .id(id)
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "PATCH",
            path: "/license_keys/id",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn license_keys_list() {
    let query = r#"{"created_at_gte":"2019-12-27T18:11:19.117Z","created_at_lte":"2019-12-27T18:11:19.117Z","customer_id":"customer_id","page_number":0,"page_size":0,"product_id":"product_id","source":"auto","status":"active"}"#;
    let response = r#"{"items":[{"id":"lic_123","brand_id":"brand_id","business_id":"business_id","created_at":"2024-01-01T00:00:00Z","customer_id":"cus_123","instances_count":0,"key":"key","product_id":"product_id","source":"auto","status":"active","activations_limit":5,"expires_at":"2024-12-31T23:59:59Z","external_license_id":"external_license_id","payment_id":"payment_id","subscription_id":"subscription_id"}]}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .license_keys()
        .list()
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/license_keys",
            query: &[
                ("created_at_gte", "2019-12-27T18:11:19.117Z"),
                ("created_at_lte", "2019-12-27T18:11:19.117Z"),
                ("customer_id", "customer_id"),
                ("page_number", "0"),
                ("page_size", "0"),
                ("product_id", "product_id"),
                ("source", "auto"),
                ("status", "active"),
            ],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn license_key_instances_retrieve() {
    let id = "id";
    let response = r#"{"id":"lki_123","business_id":"business_id","created_at":"2024-01-01T00:00:00Z","license_key_id":"lic_123","name":"Production Server 1"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .license_key_instances()
        .retrieve()
        .id(id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/license_key_instances/id",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn license_key_instances_update() {
    let id = "id";
    let body = r#"{"name":"name"}"#;
    let response = r#"{"id":"lki_123","business_id":"business_id","created_at":"2024-01-01T00:00:00Z","license_key_id":"lic_123","name":"Production Server 1"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .license_key_instances()
        .update()
        .id(id)
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "PATCH",
            path: "/license_key_instances/id",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn license_key_instances_list() {
    let query = r#"{"grant_id":"grant_id","license_key_id":"license_key_id","page_number":0,"page_size":0}"#;
    let response = r#"{"items":[{"id":"lki_123","business_id":"business_id","created_at":"2024-01-01T00:00:00Z","license_key_id":"lic_123","name":"Production Server 1"}]}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .license_key_instances()
        .list()
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/license_key_instances",
            query: &[
                ("grant_id", "grant_id"),
                ("license_key_id", "license_key_id"),
                ("page_number", "0"),
                ("page_size", "0"),
            ],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn customers_create() {
    let body = r#"{"email":"email","name":"name","metadata":{"foo":"string"},"phone_number":"phone_number","preferred_locale":"ar"}"#;
    let response = r#"{"business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","customer_id":"customer_id","email":"email","name":"name","blocked_at":"2019-12-27T18:11:19.117Z","blocklist_entry_id":"blocklist_entry_id","metadata":{"foo":"string"},"phone_number":"phone_number","preferred_locale":"ar"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .customers()
        .create()
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/customers",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn customers_retrieve() {
    let customer_id = "customer_id";
    let response = r#"{"business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","customer_id":"customer_id","email":"email","name":"name","blocked_at":"2019-12-27T18:11:19.117Z","blocklist_entry_id":"blocklist_entry_id","metadata":{"foo":"string"},"phone_number":"phone_number","preferred_locale":"ar"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .customers()
        .retrieve()
        .customer_id(customer_id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/customers/customer_id",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn customers_update() {
    let customer_id = "customer_id";
    let body = r#"{"email":"email","metadata":{"foo":"string"},"name":"name","phone_number":"phone_number","preferred_locale":"ar"}"#;
    let response = r#"{"business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","customer_id":"customer_id","email":"email","name":"name","blocked_at":"2019-12-27T18:11:19.117Z","blocklist_entry_id":"blocklist_entry_id","metadata":{"foo":"string"},"phone_number":"phone_number","preferred_locale":"ar"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .customers()
        .update()
        .customer_id(customer_id)
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "PATCH",
            path: "/customers/customer_id",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn customers_list() {
    let query = r#"{"billing_country":["AF"],"created_at_gte":"2019-12-27T18:11:19.117Z","created_at_lte":"2019-12-27T18:11:19.117Z","email":"email","has_active_subscription":true,"has_succeeded_payment":true,"name":"name","page_number":0,"page_size":0,"q":"q","sort_by":"created_at","sort_order":"asc"}"#;
    let response = r#"{"items":[{"business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","customer_id":"customer_id","email":"email","name":"name","blocked_at":"2019-12-27T18:11:19.117Z","blocklist_entry_id":"blocklist_entry_id","metadata":{"foo":"string"},"phone_number":"phone_number","preferred_locale":"ar"}]}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .customers()
        .list()
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/customers",
            query: &[
                ("billing_country", "AF"),
                ("created_at_gte", "2019-12-27T18:11:19.117Z"),
                ("created_at_lte", "2019-12-27T18:11:19.117Z"),
                ("email", "email"),
                ("has_active_subscription", "true"),
                ("has_succeeded_payment", "true"),
                ("name", "name"),
                ("page_number", "0"),
                ("page_size", "0"),
                ("q", "q"),
                ("sort_by", "created_at"),
                ("sort_order", "asc"),
            ],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn customers_delete_payment_method() {
    let customer_id = "customer_id";
    let payment_method_id = "payment_method_id";
    let (server, client) = setup(ResponseTemplate::new(200)).await;
    client
        .customers()
        .delete_payment_method()
        .customer_id(customer_id)
        .payment_method_id(payment_method_id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "DELETE",
            path: "/customers/customer_id/payment-methods/payment_method_id",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
}

#[tokio::test]
async fn customers_list_credit_entitlements() {
    let customer_id = "customer_id";
    let response = r#"{"items":[{"balance":"balance","credit_entitlement_id":"credit_entitlement_id","name":"name","overage":"overage","unit":"unit","description":"description"}]}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .customers()
        .list_credit_entitlements()
        .customer_id(customer_id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/customers/customer_id/credit-entitlements",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn customers_list_entitlement_grants() {
    let customer_id = "customer_id";
    let query =
        r#"{"integration_type":"discord","page_number":0,"page_size":0,"status":"Pending"}"#;
    let response = r#"{"items":[{"id":"id","brand_id":"brand_id","business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","customer_id":"customer_id","entitlement_id":"entitlement_id","integration_type":"discord","metadata":{"foo":"string"},"status":"Pending","updated_at":"2019-12-27T18:11:19.117Z","delivered_at":"2019-12-27T18:11:19.117Z","digital_product_delivery":{"files":[{"download_url":"download_url","expires_in":0,"file_id":"file_id","filename":"filename","content_type":"content_type","file_size":0}],"external_url":"external_url","instructions":"instructions"},"error_code":"error_code","error_message":"error_message","feature":{"feature_id":"feature_id","feature_type":"boolean"},"license_key":{"id":"id","activations_used":0,"key":"key","status":"active","activations_limit":0,"expires_at":"2019-12-27T18:11:19.117Z","external_license_id":"external_license_id"},"oauth_expires_at":"2019-12-27T18:11:19.117Z","oauth_url":"oauth_url","payment_id":"payment_id","revocation_reason":"revocation_reason","revoked_at":"2019-12-27T18:11:19.117Z","subscription_id":"subscription_id"}]}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .customers()
        .list_entitlement_grants()
        .customer_id(customer_id)
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/customers/customer_id/entitlement-grants",
            query: &[
                ("integration_type", "discord"),
                ("page_number", "0"),
                ("page_size", "0"),
                ("status", "Pending"),
            ],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn customers_list_entitlements() {
    let customer_id = "customer_id";
    let response = r#"{"items":[{"created_at":"2019-12-27T18:11:19.117Z","entitlement_id":"entitlement_id","entitlement_name":"entitlement_name","grant_id":"grant_id","integration_type":"discord","status":"pending","updated_at":"2019-12-27T18:11:19.117Z","delivered_at":"2019-12-27T18:11:19.117Z","entitlement_description":"entitlement_description","revoked_at":"2019-12-27T18:11:19.117Z"}]}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .customers()
        .list_entitlements()
        .customer_id(customer_id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/customers/customer_id/entitlements",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn customers_retrieve_payment_methods() {
    let customer_id = "customer_id";
    let query = r#"{"billing_country":"AF","currency":"AED"}"#;
    let response = r#"{"items":[{"payment_method":"card","payment_method_id":"payment_method_id","vault_stored":true,"card":{"card_holder_name":"card_holder_name","card_issuing_country":"AF","card_network":"card_network","card_type":"card_type","expiry_month":"expiry_month","expiry_year":"expiry_year","last4_digits":"last4_digits"},"last_used_at":"2019-12-27T18:11:19.117Z","payment_method_type":"ach","recurring_enabled":true}]}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .customers()
        .retrieve_payment_methods()
        .customer_id(customer_id)
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/customers/customer_id/payment-methods",
            query: &[("billing_country", "AF"), ("currency", "AED")],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn customers_customer_portal_create() {
    let customer_id = "customer_id";
    let query = r#"{"return_url":"return_url","send_email":true}"#;
    let response = r#"{"link":"link"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .customers()
        .customer_portal()
        .create()
        .customer_id(customer_id)
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/customers/customer_id/customer-portal/session",
            query: &[("return_url", "return_url"), ("send_email", "true")],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn customers_wallets_list() {
    let customer_id = "customer_id";
    let response = r#"{"items":[{"balance":0,"created_at":"2019-12-27T18:11:19.117Z","currency":"AED","customer_id":"customer_id","updated_at":"2019-12-27T18:11:19.117Z"}],"total_balance_usd":0}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .customers()
        .wallets()
        .list()
        .customer_id(customer_id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/customers/customer_id/wallets",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn customers_wallets_ledger_entries_create() {
    let customer_id = "customer_id";
    let body = r#"{"amount":0,"currency":"AED","entry_type":"credit","idempotency_key":"idempotency_key","reason":"reason"}"#;
    let response = r#"{"balance":0,"created_at":"2019-12-27T18:11:19.117Z","currency":"AED","customer_id":"customer_id","updated_at":"2019-12-27T18:11:19.117Z"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .customers()
        .wallets()
        .ledger_entries()
        .create()
        .customer_id(customer_id)
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/customers/customer_id/wallets/ledger-entries",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn customers_wallets_ledger_entries_list() {
    let customer_id = "customer_id";
    let query = r#"{"currency":"AED","page_number":0,"page_size":0}"#;
    let response = r#"{"items":[{"id":"id","after_balance":0,"amount":0,"before_balance":0,"business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","currency":"AED","customer_id":"customer_id","event_type":"payment","is_credit":true,"reason":"reason","reference_object_id":"reference_object_id"}]}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .customers()
        .wallets()
        .ledger_entries()
        .list()
        .customer_id(customer_id)
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/customers/customer_id/wallets/ledger-entries",
            query: &[
                ("currency", "AED"),
                ("page_number", "0"),
                ("page_size", "0"),
            ],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn customers_emails_list() {
    let customer_id = "customer_id";
    let query = r#"{"page_number":0,"page_size":0}"#;
    let response = r#"{"items":[{"category":"category","created_at":"2019-12-27T18:11:19.117Z","email_log_id":"email_log_id","email_type":"email_type","has_preview":true,"policies":{"requires_different_address":true,"resend_allowed":true,"resends_remaining":0,"retry_allowed":true,"superseded":true},"status":"sent","failure_code":"mailbox_not_found","failure_reason":"failure_reason","from":"from","recipient":"recipient","subject":"subject"}],"total_count":0}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .customers()
        .emails()
        .list()
        .customer_id(customer_id)
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/customers/customer_id/emails",
            query: &[("page_number", "0"), ("page_size", "0")],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn customers_emails_retrieve_body() {
    let customer_id = "customer_id";
    let email_log_id = "email_log_id";
    let response = r#"{"merchant_authored":true,"failure_code":"mailbox_not_found","failure_reason":"failure_reason","html":"html","text":"text"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .customers()
        .emails()
        .retrieve_body()
        .customer_id(customer_id)
        .email_log_id(email_log_id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/customers/customer_id/emails/email_log_id/body",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn blocklist_customers_create() {
    let body = r#"{"customer_id":"customer_id","reason":"reason","source":"blocklist_page"}"#;
    let response = r#"{"id":"id","created_at":"2019-12-27T18:11:19.117Z","customer_email":"customer_email","customer_id":"customer_id","customer_name":"customer_name","identifier":"identifier","source":"blocklist_page","blocked_by_email":"blocked_by_email","cancelled_subscription_ids":["string"],"notes":[{"id":"id","created_at":"2019-12-27T18:11:19.117Z","note":"note","author_email":"author_email","updated_at":"2019-12-27T18:11:19.117Z"}],"reason":"reason","remaining_subscription_ids":["string"],"subscriptions_swept":true,"unblocked_at":"2019-12-27T18:11:19.117Z"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .blocklist()
        .customers()
        .create()
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/blocklist/customers",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn blocklist_customers_retrieve() {
    let entry_id = "entry_id";
    let response = r#"{"id":"id","created_at":"2019-12-27T18:11:19.117Z","customer_email":"customer_email","customer_id":"customer_id","customer_name":"customer_name","identifier":"identifier","source":"blocklist_page","blocked_by_email":"blocked_by_email","cancelled_subscription_ids":["string"],"notes":[{"id":"id","created_at":"2019-12-27T18:11:19.117Z","note":"note","author_email":"author_email","updated_at":"2019-12-27T18:11:19.117Z"}],"reason":"reason","remaining_subscription_ids":["string"],"subscriptions_swept":true,"unblocked_at":"2019-12-27T18:11:19.117Z"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .blocklist()
        .customers()
        .retrieve()
        .entry_id(entry_id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/blocklist/customers/entry_id",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn blocklist_customers_list() {
    let query = r#"{"blocked_by_email":"blocked_by_email","created_at_gte":"2019-12-27T18:11:19.117Z","created_at_lte":"2019-12-27T18:11:19.117Z","identifier":"identifier","page_number":0,"page_size":0}"#;
    let response = r#"{"items":[{"id":"id","created_at":"2019-12-27T18:11:19.117Z","customer_email":"customer_email","customer_id":"customer_id","customer_name":"customer_name","identifier":"identifier","source":"blocklist_page","blocked_by_email":"blocked_by_email","cancelled_subscription_ids":["string"],"notes":[{"id":"id","created_at":"2019-12-27T18:11:19.117Z","note":"note","author_email":"author_email","updated_at":"2019-12-27T18:11:19.117Z"}],"reason":"reason","remaining_subscription_ids":["string"],"subscriptions_swept":true,"unblocked_at":"2019-12-27T18:11:19.117Z"}],"total":0}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .blocklist()
        .customers()
        .list()
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/blocklist/customers",
            query: &[
                ("blocked_by_email", "blocked_by_email"),
                ("created_at_gte", "2019-12-27T18:11:19.117Z"),
                ("created_at_lte", "2019-12-27T18:11:19.117Z"),
                ("identifier", "identifier"),
                ("page_number", "0"),
                ("page_size", "0"),
            ],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn blocklist_customers_delete() {
    let entry_id = "entry_id";
    let (server, client) = setup(ResponseTemplate::new(200)).await;
    client
        .blocklist()
        .customers()
        .delete()
        .entry_id(entry_id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "DELETE",
            path: "/blocklist/customers/entry_id",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
}

#[tokio::test]
async fn blocklist_customers_notes_create() {
    let entry_id = "entry_id";
    let body = r#"{"text":"text"}"#;
    let response = r#"{"id":"id","created_at":"2019-12-27T18:11:19.117Z","note":"note","author_email":"author_email","updated_at":"2019-12-27T18:11:19.117Z"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .blocklist()
        .customers()
        .notes()
        .create()
        .entry_id(entry_id)
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/blocklist/customers/entry_id/notes",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn blocklist_customers_notes_update() {
    let entry_id = "entry_id";
    let note_id = "note_id";
    let body = r#"{"text":"text"}"#;
    let response = r#"{"id":"id","created_at":"2019-12-27T18:11:19.117Z","note":"note","author_email":"author_email","updated_at":"2019-12-27T18:11:19.117Z"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .blocklist()
        .customers()
        .notes()
        .update()
        .entry_id(entry_id)
        .note_id(note_id)
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "PATCH",
            path: "/blocklist/customers/entry_id/notes/note_id",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn refunds_create() {
    let body = r#"{"payment_id":"payment_id","currency":"AED","items":[{"item_id":"item_id","amount":0,"tax_inclusive":true}],"metadata":{"foo":"string"},"reason":"reason"}"#;
    let response = r#"{"brand_id":"brand_id","business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","customer":{"customer_id":"customer_id","email":"email","name":"name","metadata":{"foo":"string"},"phone_number":"phone_number"},"is_partial":true,"is_refunded_by_ethoca":true,"metadata":{"foo":"string"},"payment_id":"payment_id","refund_id":"refund_id","status":"succeeded","amount":0,"currency":"AED","fee":{"amount":0,"currency":"AED"},"network_reference":"network_reference","network_reference_type":"acquirer_reference_number","network_reference_updated_at":"2019-12-27T18:11:19.117Z","reason":"reason"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .refunds()
        .create()
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/refunds",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn refunds_retrieve() {
    let refund_id = "refund_id";
    let response = r#"{"brand_id":"brand_id","business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","customer":{"customer_id":"customer_id","email":"email","name":"name","metadata":{"foo":"string"},"phone_number":"phone_number"},"is_partial":true,"is_refunded_by_ethoca":true,"metadata":{"foo":"string"},"payment_id":"payment_id","refund_id":"refund_id","status":"succeeded","amount":0,"currency":"AED","fee":{"amount":0,"currency":"AED"},"network_reference":"network_reference","network_reference_type":"acquirer_reference_number","network_reference_updated_at":"2019-12-27T18:11:19.117Z","reason":"reason"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .refunds()
        .retrieve()
        .refund_id(refund_id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/refunds/refund_id",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn refunds_list() {
    let query = r#"{"amount_gte":0,"amount_lte":0,"billing_country":["AF"],"created_at_gte":"2019-12-27T18:11:19.117Z","created_at_lte":"2019-12-27T18:11:19.117Z","currency":"AED","customer_id":"customer_id","page_number":0,"page_size":0,"q":"q","sort_by":"created_at","sort_order":"asc","status":"succeeded","statuses":["succeeded"],"subscription_id":"subscription_id"}"#;
    let response = r#"{"items":[{"business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","is_partial":true,"is_refunded_by_ethoca":true,"payment_id":"payment_id","refund_id":"refund_id","status":"succeeded","amount":0,"currency":"AED","network_reference":"network_reference","network_reference_type":"acquirer_reference_number","network_reference_updated_at":"2019-12-27T18:11:19.117Z","reason":"reason"}]}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .refunds()
        .list()
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/refunds",
            query: &[
                ("amount_gte", "0"),
                ("amount_lte", "0"),
                ("billing_country", "AF"),
                ("created_at_gte", "2019-12-27T18:11:19.117Z"),
                ("created_at_lte", "2019-12-27T18:11:19.117Z"),
                ("currency", "AED"),
                ("customer_id", "customer_id"),
                ("page_number", "0"),
                ("page_size", "0"),
                ("q", "q"),
                ("sort_by", "created_at"),
                ("sort_order", "asc"),
                ("status", "succeeded"),
                ("statuses", "succeeded"),
                ("subscription_id", "subscription_id"),
            ],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn disputes_retrieve() {
    let dispute_id = "dispute_id";
    let response = r#"{"accepted_policies":[{"brand_id":"brand_id","terms_of_service":"terms_of_service","privacy_policy":"privacy_policy","refund_policy":"refund_policy"}],"amount":"amount","brand_id":"brand_id","business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","currency":"currency","customer":{"customer_id":"customer_id","email":"email","name":"name","metadata":{"foo":"string"},"phone_number":"phone_number"},"dispute_id":"dispute_id","dispute_stage":"pre_dispute","dispute_status":"dispute_opened","payment_id":"payment_id","payment_provider":"stripe","respond_by":"2019-12-27T18:11:19.117Z","draft_updated_at":"2019-12-27T18:11:19.117Z","fee":{"amount":0,"currency":"AED"},"is_resolved_by_rdr":true,"network":"network","network_reason_code":"network_reason_code","reason":"reason","reason_title":"reason_title","remarks":"remarks","terms_accepted_at":"2019-12-27T18:11:19.117Z"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .disputes()
        .retrieve()
        .dispute_id(dispute_id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/disputes/dispute_id",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn disputes_list() {
    let query = r#"{"amount_gte":0,"amount_lte":0,"billing_country":["AF"],"created_at_gte":"2019-12-27T18:11:19.117Z","created_at_lte":"2019-12-27T18:11:19.117Z","currency":"AED","customer_id":"customer_id","dispute_stage":"pre_dispute","dispute_stages":["pre_dispute"],"dispute_status":"dispute_opened","dispute_statuses":["dispute_opened"],"page_number":0,"page_size":0,"sort_by":"created_at","sort_order":"asc"}"#;
    let response = r#"{"items":[{"amount":"amount","business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","currency":"currency","dispute_id":"dispute_id","dispute_stage":"pre_dispute","dispute_status":"dispute_opened","payment_id":"payment_id","payment_provider":"stripe","respond_by":"2019-12-27T18:11:19.117Z","customer_email":"customer_email","draft_updated_at":"2019-12-27T18:11:19.117Z","is_resolved_by_rdr":true,"network":"network","network_reason_code":"network_reason_code","reason_title":"reason_title"}]}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .disputes()
        .list()
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/disputes",
            query: &[
                ("amount_gte", "0"),
                ("amount_lte", "0"),
                ("billing_country", "AF"),
                ("created_at_gte", "2019-12-27T18:11:19.117Z"),
                ("created_at_lte", "2019-12-27T18:11:19.117Z"),
                ("currency", "AED"),
                ("customer_id", "customer_id"),
                ("dispute_stage", "pre_dispute"),
                ("dispute_stages", "pre_dispute"),
                ("dispute_status", "dispute_opened"),
                ("dispute_statuses", "dispute_opened"),
                ("page_number", "0"),
                ("page_size", "0"),
                ("sort_by", "created_at"),
                ("sort_order", "asc"),
            ],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn disputes_accept() {
    let dispute_id = "dispute_id";
    let response = r#"{"accepted_policies":[{"brand_id":"brand_id","terms_of_service":"terms_of_service","privacy_policy":"privacy_policy","refund_policy":"refund_policy"}],"amount":"amount","brand_id":"brand_id","business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","currency":"currency","customer":{"customer_id":"customer_id","email":"email","name":"name","metadata":{"foo":"string"},"phone_number":"phone_number"},"dispute_id":"dispute_id","dispute_stage":"pre_dispute","dispute_status":"dispute_opened","payment_id":"payment_id","payment_provider":"stripe","respond_by":"2019-12-27T18:11:19.117Z","draft_updated_at":"2019-12-27T18:11:19.117Z","fee":{"amount":0,"currency":"AED"},"is_resolved_by_rdr":true,"network":"network","network_reason_code":"network_reason_code","reason":"reason","reason_title":"reason_title","remarks":"remarks","terms_accepted_at":"2019-12-27T18:11:19.117Z"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .disputes()
        .accept()
        .dispute_id(dispute_id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/disputes/dispute_id/accept",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn disputes_challenge() {
    let dispute_id = "dispute_id";
    let body = r#"{"files":[{"file_id":"182bd5e5-6e1a-4fe4-a799-aa6d9a6ab26e","file_name":"file_name","evidence_type":"receipt"}],"product_service_details":"product_service_details","product_type":"product_type","reason_to_win":"reason_to_win","remarks":"remarks"}"#;
    let response = r#"{"accepted_policies":[{"brand_id":"brand_id","terms_of_service":"terms_of_service","privacy_policy":"privacy_policy","refund_policy":"refund_policy"}],"amount":"amount","brand_id":"brand_id","business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","currency":"currency","customer":{"customer_id":"customer_id","email":"email","name":"name","metadata":{"foo":"string"},"phone_number":"phone_number"},"dispute_id":"dispute_id","dispute_stage":"pre_dispute","dispute_status":"dispute_opened","payment_id":"payment_id","payment_provider":"stripe","respond_by":"2019-12-27T18:11:19.117Z","draft_updated_at":"2019-12-27T18:11:19.117Z","fee":{"amount":0,"currency":"AED"},"is_resolved_by_rdr":true,"network":"network","network_reason_code":"network_reason_code","reason":"reason","reason_title":"reason_title","remarks":"remarks","terms_accepted_at":"2019-12-27T18:11:19.117Z"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .disputes()
        .challenge()
        .dispute_id(dispute_id)
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/disputes/dispute_id/challenge",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn disputes_evidences_retrieve() {
    let dispute_id = "dispute_id";
    let evidence_id = "evidence_id";
    let response = r#"{"id":"182bd5e5-6e1a-4fe4-a799-aa6d9a6ab26e","created_at":"2019-12-27T18:11:19.117Z","files":[{"file_id":"182bd5e5-6e1a-4fe4-a799-aa6d9a6ab26e","content_type":"content_type","evidence_type":"receipt","file_name":"file_name","size_bytes":0}],"access_log_id":"182bd5e5-6e1a-4fe4-a799-aa6d9a6ab26e","dispute_id":"dispute_id","evidence_doc_id":"182bd5e5-6e1a-4fe4-a799-aa6d9a6ab26e","product_service_details":"product_service_details","product_type":"product_type","reason_to_win":"reason_to_win","remarks":"remarks"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .disputes()
        .evidences()
        .retrieve()
        .dispute_id(dispute_id)
        .evidence_id(evidence_id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/disputes/dispute_id/evidences/evidence_id",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn disputes_evidences_list() {
    let dispute_id = "dispute_id";
    let query = r#"{"page_number":0,"page_size":0}"#;
    let response = r#"{"items":[{"id":"182bd5e5-6e1a-4fe4-a799-aa6d9a6ab26e","created_at":"2019-12-27T18:11:19.117Z","files":[{"file_id":"182bd5e5-6e1a-4fe4-a799-aa6d9a6ab26e","content_type":"content_type","evidence_type":"receipt","file_name":"file_name","size_bytes":0}],"access_log_id":"182bd5e5-6e1a-4fe4-a799-aa6d9a6ab26e","dispute_id":"dispute_id","evidence_doc_id":"182bd5e5-6e1a-4fe4-a799-aa6d9a6ab26e","product_service_details":"product_service_details","product_type":"product_type","reason_to_win":"reason_to_win","remarks":"remarks"}]}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .disputes()
        .evidences()
        .list()
        .dispute_id(dispute_id)
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/disputes/dispute_id/evidences",
            query: &[("page_number", "0"), ("page_size", "0")],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn disputes_evidence_files_create() {
    let dispute_id = "dispute_id";
    let response = r#"{"expires_at":"2019-12-27T18:11:19.117Z","file_id":"182bd5e5-6e1a-4fe4-a799-aa6d9a6ab26e","upload_url":"upload_url"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .disputes()
        .evidence_files()
        .create()
        .dispute_id(dispute_id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/disputes/dispute_id/evidence-files",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn payouts_list() {
    let query = r#"{"created_at_gte":"2019-12-27T18:11:19.117Z","created_at_lte":"2019-12-27T18:11:19.117Z","page_number":0,"page_size":0}"#;
    let response = r#"{"items":[{"amount":0,"business_id":"business_id","chargebacks":0,"created_at":"2019-12-27T18:11:19.117Z","currency":"AED","fee":0,"payment_method":"payment_method","payout_id":"payout_id","refunds":0,"status":"not_initiated","tax":0,"updated_at":"2019-12-27T18:11:19.117Z","name":"name","payout_document_url":"payout_document_url","remarks":"remarks"}]}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .payouts()
        .list()
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/payouts",
            query: &[
                ("created_at_gte", "2019-12-27T18:11:19.117Z"),
                ("created_at_lte", "2019-12-27T18:11:19.117Z"),
                ("page_number", "0"),
                ("page_size", "0"),
            ],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn payouts_breakup_retrieve() {
    let payout_id = "payout_id";
    let response = r#"[{"event_type":"event_type","total":0}]"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .payouts()
        .breakup()
        .retrieve()
        .payout_id(payout_id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/payouts/payout_id/breakup",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn payouts_breakup_details_list() {
    let payout_id = "payout_id";
    let query = r#"{"page_number":0,"page_size":0}"#;
    let response = r#"{"items":[{"id":"id","created_at":"2019-12-27T18:11:19.117Z","event_type":"event_type","original_amount":0,"original_currency":"original_currency","payout_currency_amount":0,"usd_equivalent_amount":0,"description":"description","reference_object_id":"reference_object_id"}],"unattributed":0}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .payouts()
        .breakup()
        .details()
        .list()
        .payout_id(payout_id)
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/payouts/payout_id/breakup/details",
            query: &[("page_number", "0"), ("page_size", "0")],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn payouts_breakup_details_download_csv() {
    let payout_id = "payout_id";
    let (server, client) = setup(ResponseTemplate::new(200).set_body_string("Example data")).await;
    let result = client
        .payouts()
        .breakup()
        .details()
        .download_csv()
        .payout_id(payout_id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/payouts/payout_id/breakup/details/csv",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(result, b"Example data");
}

#[tokio::test]
async fn payouts_breakup_details_download_xlsx() {
    let payout_id = "payout_id";
    let (server, client) = setup(ResponseTemplate::new(200).set_body_string("Example data")).await;
    let result = client
        .payouts()
        .breakup()
        .details()
        .download_xlsx()
        .payout_id(payout_id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/payouts/payout_id/breakup/details/xlsx",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(result, b"Example data");
}

#[tokio::test]
async fn products_create() {
    let body = r#"{"name":"name","price":{"currency":"AED","price":0,"type":"one_time_price","discount":0,"discount_bps":0,"pay_what_you_want":true,"purchasing_power_parity":true,"suggested_price":0,"tax_inclusive":true},"tax_category":"digital_products","addons":["string"],"brand_id":"brand_id","credit_entitlements":[{"credit_entitlement_id":"credit_entitlement_id","credits_amount":"credits_amount","auto_top_up":{"enabled":true,"credits":"credits","max_refills_per_period":0,"threshold":"threshold"},"currency":"AED","expires_after_days":0,"expires_at_renewal":true,"low_balance_threshold_percent":0,"max_rollover_count":0,"overage_behavior":"forgive_at_reset","overage_enabled":true,"overage_limit":"overage_limit","price_per_unit":"price_per_unit","proration_behavior":"prorate","rollover_enabled":true,"rollover_percentage":0,"rollover_timeframe_count":0,"rollover_timeframe_interval":"Day","trial_credits":"trial_credits","trial_credits_expire_after_trial":true}],"description":"description","digital_product_delivery":{"external_url":"external_url","instructions":"instructions"},"entitlements":[{"entitlement_id":"entitlement_id"}],"license_key_activation_message":"license_key_activation_message","license_key_activations_limit":0,"license_key_duration":{"count":0,"interval":"Day"},"license_key_enabled":true,"metadata":{"foo":"string"},"pricing_mode":"by_currency","receipt_note":"receipt_note"}"#;
    let response = r#"{"brand_id":"brand_id","business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","credit_entitlements":[{"id":"182bd5e5-6e1a-4fe4-a799-aa6d9a6ab26e","auto_top_up":{"enabled":true,"credits":"credits","max_refills_per_period":0,"threshold":"threshold"},"credit_entitlement_id":"credit_entitlement_id","credit_entitlement_name":"credit_entitlement_name","credit_entitlement_unit":"credit_entitlement_unit","credits_amount":"credits_amount","expires_at_renewal":true,"overage_behavior":"forgive_at_reset","overage_enabled":true,"proration_behavior":"prorate","rollover_enabled":true,"trial_credits_expire_after_trial":true,"currency":"AED","expires_after_days":0,"low_balance_threshold_percent":0,"max_rollover_count":0,"overage_limit":"overage_limit","price_per_unit":"price_per_unit","rollover_percentage":0,"rollover_timeframe_count":0,"rollover_timeframe_interval":"Day","trial_credits":"trial_credits"}],"entitlements":[{"id":"id","integration_config":{"feature_id":"feature_id","feature_type":"boolean"},"integration_type":"discord","name":"name","description":"description"}],"is_recurring":true,"license_key_enabled":true,"metadata":{"foo":"string"},"price":{"currency":"AED","price":0,"type":"one_time_price","discount":0,"discount_bps":0,"pay_what_you_want":true,"purchasing_power_parity":true,"suggested_price":0,"tax_inclusive":true},"product_id":"product_id","tax_category":"digital_products","updated_at":"2019-12-27T18:11:19.117Z","addons":["string"],"description":"description","digital_product_delivery":{"files":[{"download_url":"download_url","expires_in":0,"file_id":"file_id","filename":"filename","content_type":"content_type","file_size":0}],"external_url":"external_url","instructions":"instructions"},"image":"image","license_key_activation_message":"license_key_activation_message","license_key_activations_limit":0,"license_key_duration":{"count":0,"interval":"Day"},"name":"name","pricing_mode":"by_currency","product_collection_id":"product_collection_id","receipt_note":"receipt_note"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .products()
        .create()
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/products",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn products_retrieve() {
    let id = "id";
    let query = r#"{"locale":"locale"}"#;
    let response = r#"{"brand_id":"brand_id","business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","credit_entitlements":[{"id":"182bd5e5-6e1a-4fe4-a799-aa6d9a6ab26e","auto_top_up":{"enabled":true,"credits":"credits","max_refills_per_period":0,"threshold":"threshold"},"credit_entitlement_id":"credit_entitlement_id","credit_entitlement_name":"credit_entitlement_name","credit_entitlement_unit":"credit_entitlement_unit","credits_amount":"credits_amount","expires_at_renewal":true,"overage_behavior":"forgive_at_reset","overage_enabled":true,"proration_behavior":"prorate","rollover_enabled":true,"trial_credits_expire_after_trial":true,"currency":"AED","expires_after_days":0,"low_balance_threshold_percent":0,"max_rollover_count":0,"overage_limit":"overage_limit","price_per_unit":"price_per_unit","rollover_percentage":0,"rollover_timeframe_count":0,"rollover_timeframe_interval":"Day","trial_credits":"trial_credits"}],"entitlements":[{"id":"id","integration_config":{"feature_id":"feature_id","feature_type":"boolean"},"integration_type":"discord","name":"name","description":"description"}],"is_recurring":true,"license_key_enabled":true,"metadata":{"foo":"string"},"price":{"currency":"AED","price":0,"type":"one_time_price","discount":0,"discount_bps":0,"pay_what_you_want":true,"purchasing_power_parity":true,"suggested_price":0,"tax_inclusive":true},"product_id":"product_id","tax_category":"digital_products","updated_at":"2019-12-27T18:11:19.117Z","addons":["string"],"description":"description","digital_product_delivery":{"files":[{"download_url":"download_url","expires_in":0,"file_id":"file_id","filename":"filename","content_type":"content_type","file_size":0}],"external_url":"external_url","instructions":"instructions"},"image":"image","license_key_activation_message":"license_key_activation_message","license_key_activations_limit":0,"license_key_duration":{"count":0,"interval":"Day"},"name":"name","pricing_mode":"by_currency","product_collection_id":"product_collection_id","receipt_note":"receipt_note"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .products()
        .retrieve()
        .id(id)
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/products/id",
            query: &[("locale", "locale")],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn products_update() {
    let id = "id";
    let body = r#"{"addons":["string"],"brand_id":"brand_id","credit_entitlements":[{"credit_entitlement_id":"credit_entitlement_id","credits_amount":"credits_amount","auto_top_up":{"enabled":true,"credits":"credits","max_refills_per_period":0,"threshold":"threshold"},"currency":"AED","expires_after_days":0,"expires_at_renewal":true,"low_balance_threshold_percent":0,"max_rollover_count":0,"overage_behavior":"forgive_at_reset","overage_enabled":true,"overage_limit":"overage_limit","price_per_unit":"price_per_unit","proration_behavior":"prorate","rollover_enabled":true,"rollover_percentage":0,"rollover_timeframe_count":0,"rollover_timeframe_interval":"Day","trial_credits":"trial_credits","trial_credits_expire_after_trial":true}],"description":"description","digital_product_delivery":{"external_url":"external_url","files":["182bd5e5-6e1a-4fe4-a799-aa6d9a6ab26e"],"instructions":"instructions"},"entitlements":[{"entitlement_id":"entitlement_id"}],"image_id":"182bd5e5-6e1a-4fe4-a799-aa6d9a6ab26e","license_key_activation_message":"license_key_activation_message","license_key_activations_limit":0,"license_key_duration":{"count":0,"interval":"Day"},"license_key_enabled":true,"metadata":{"foo":"string"},"name":"name","price":{"currency":"AED","price":0,"type":"one_time_price","discount":0,"discount_bps":0,"pay_what_you_want":true,"purchasing_power_parity":true,"suggested_price":0,"tax_inclusive":true},"pricing_mode":"by_currency","receipt_note":"receipt_note","tax_category":"digital_products"}"#;
    let (server, client) = setup(ResponseTemplate::new(200)).await;
    client
        .products()
        .update()
        .id(id)
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "PATCH",
            path: "/products/id",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
}

#[tokio::test]
async fn products_list() {
    let query = r#"{"archived":true,"brand_id":"brand_id","locale":"locale","page_number":0,"page_size":0,"recurring":true}"#;
    let response = r#"{"items":[{"brand_id":"brand_id","business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","entitlements":[{"id":"id","integration_config":{"feature_id":"feature_id","feature_type":"boolean"},"integration_type":"discord","name":"name","description":"description"}],"is_recurring":true,"metadata":{"foo":"string"},"product_id":"product_id","tax_category":"digital_products","updated_at":"2019-12-27T18:11:19.117Z","currency":"AED","description":"description","image":"image","name":"name","price":0,"price_detail":{"currency":"AED","price":0,"type":"one_time_price","discount":0,"discount_bps":0,"pay_what_you_want":true,"purchasing_power_parity":true,"suggested_price":0,"tax_inclusive":true},"pricing_mode":"by_currency","tax_inclusive":true}]}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .products()
        .list()
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/products",
            query: &[
                ("archived", "true"),
                ("brand_id", "brand_id"),
                ("locale", "locale"),
                ("page_number", "0"),
                ("page_size", "0"),
                ("recurring", "true"),
            ],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn products_archive() {
    let id = "id";
    let (server, client) = setup(ResponseTemplate::new(200)).await;
    client
        .products()
        .archive()
        .id(id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "DELETE",
            path: "/products/id",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
}

#[tokio::test]
async fn products_unarchive() {
    let id = "id";
    let (server, client) = setup(ResponseTemplate::new(200)).await;
    client
        .products()
        .unarchive()
        .id(id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/products/id/unarchive",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
}

#[tokio::test]
async fn products_update_files() {
    let id = "id";
    let body = r#"{"file_name":"file_name"}"#;
    let response = r#"{"file_id":"182bd5e5-6e1a-4fe4-a799-aa6d9a6ab26e","url":"url"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .products()
        .update_files()
        .id(id)
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "PUT",
            path: "/products/id/files",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn products_translations_update() {
    let id = "id";
    let locale = "locale";
    let body = r#"{"description":"description","name":"name","receipt_note":"receipt_note"}"#;
    let response = r#"{"locale":"ar","updated_at":"2019-12-27T18:11:19.117Z","description":"description","name":"name","receipt_note":"receipt_note"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .products()
        .translations()
        .update()
        .id(id)
        .locale(locale)
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "PUT",
            path: "/products/id/translations/locale",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn products_translations_list() {
    let id = "id";
    let query = r#"{"locale":["string"]}"#;
    let response = r#"{"items":[{"locale":"ar","updated_at":"2019-12-27T18:11:19.117Z","description":"description","name":"name","receipt_note":"receipt_note"}]}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .products()
        .translations()
        .list()
        .id(id)
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/products/id/translations",
            query: &[("locale", "string")],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn products_translations_delete() {
    let id = "id";
    let locale = "locale";
    let (server, client) = setup(ResponseTemplate::new(200)).await;
    client
        .products()
        .translations()
        .delete()
        .id(id)
        .locale(locale)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "DELETE",
            path: "/products/id/translations/locale",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
}

#[tokio::test]
async fn products_images_update() {
    let id = "id";
    let query = r#"{"force_update":true}"#;
    let response = r#"{"url":"url","image_id":"182bd5e5-6e1a-4fe4-a799-aa6d9a6ab26e"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .products()
        .images()
        .update()
        .id(id)
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "PUT",
            path: "/products/id/images",
            query: &[("force_update", "true")],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn products_short_links_create() {
    let id = "id";
    let body = r#"{"slug":"slug","static_checkout_params":{"foo":"string"}}"#;
    let response = r#"{"full_url":"full_url","short_url":"short_url"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .products()
        .short_links()
        .create()
        .id(id)
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/products/id/short_links",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn products_short_links_list() {
    let query = r#"{"page_number":0,"page_size":0,"product_id":"product_id"}"#;
    let response = r#"{"items":[{"created_at":"2019-12-27T18:11:19.117Z","full_url":"full_url","product_id":"product_id","short_url":"short_url"}]}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .products()
        .short_links()
        .list()
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/products/short_links",
            query: &[
                ("page_number", "0"),
                ("page_size", "0"),
                ("product_id", "product_id"),
            ],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn products_localized_prices_create() {
    let product_id = "product_id";
    let body = r#"{"amount":0,"currency":"AED","country_code":"AF"}"#;
    let response = r#"{"id":"id","amount":0,"created_at":"2019-12-27T18:11:19.117Z","currency":"AED","mode":"by_currency","product_id":"product_id","updated_at":"2019-12-27T18:11:19.117Z","country_code":"AF"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .products()
        .localized_prices()
        .create()
        .product_id(product_id)
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/products/product_id/localized-prices",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn products_localized_prices_retrieve() {
    let product_id = "product_id";
    let id = "id";
    let response = r#"{"id":"id","amount":0,"created_at":"2019-12-27T18:11:19.117Z","currency":"AED","mode":"by_currency","product_id":"product_id","updated_at":"2019-12-27T18:11:19.117Z","country_code":"AF"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .products()
        .localized_prices()
        .retrieve()
        .product_id(product_id)
        .id(id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/products/product_id/localized-prices/id",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn products_localized_prices_update() {
    let product_id = "product_id";
    let id = "id";
    let body = r#"{"amount":0}"#;
    let response = r#"{"id":"id","amount":0,"created_at":"2019-12-27T18:11:19.117Z","currency":"AED","mode":"by_currency","product_id":"product_id","updated_at":"2019-12-27T18:11:19.117Z","country_code":"AF"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .products()
        .localized_prices()
        .update()
        .product_id(product_id)
        .id(id)
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "PATCH",
            path: "/products/product_id/localized-prices/id",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn products_localized_prices_list() {
    let product_id = "product_id";
    let response = r#"{"items":[{"id":"id","amount":0,"created_at":"2019-12-27T18:11:19.117Z","currency":"AED","mode":"by_currency","product_id":"product_id","updated_at":"2019-12-27T18:11:19.117Z","country_code":"AF"}]}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .products()
        .localized_prices()
        .list()
        .product_id(product_id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/products/product_id/localized-prices",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn products_localized_prices_archive() {
    let product_id = "product_id";
    let id = "id";
    let (server, client) = setup(ResponseTemplate::new(200)).await;
    client
        .products()
        .localized_prices()
        .archive()
        .product_id(product_id)
        .id(id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "DELETE",
            path: "/products/product_id/localized-prices/id",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
}

#[tokio::test]
async fn misc_list_locales() {
    let response = r#"[{"code":"ar","name":"name","native_name":"native_name"}]"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client.misc().list_locales().await.expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/locales",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn misc_list_supported_countries() {
    let response = r#"["AF"]"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .misc()
        .list_supported_countries()
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/checkout/supported_countries",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn discounts_create() {
    let body = r#"{"amount":0,"type":"flat","code":"code","currency_options":[{"currency":"AED","is_default":true,"max_amount_possible":0,"minimum_subtotal":0}],"customer_eligibility":"any","expires_at":"2019-12-27T18:11:19.117Z","metadata":{"foo":"string"},"name":"name","per_customer_usage_limit":0,"preserve_on_plan_change":true,"restricted_to":["string"],"starts_at":"2019-12-27T18:11:19.117Z","subscription_cycles":0,"usage_limit":0}"#;
    let response = r#"{"amount":0,"business_id":"business_id","code":"code","created_at":"2019-12-27T18:11:19.117Z","customer_eligibility":"any","discount_id":"discount_id","metadata":{"foo":"string"},"preserve_on_plan_change":true,"restricted_to":["string"],"times_used":0,"type":"flat","currency_options":[{"currency":"AED","is_default":true,"minimum_subtotal":0,"max_amount_possible":0}],"expires_at":"2019-12-27T18:11:19.117Z","name":"name","per_customer_usage_limit":0,"starts_at":"2019-12-27T18:11:19.117Z","subscription_cycles":0,"times_reserved":0,"usage_limit":0}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .discounts()
        .create()
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/discounts",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn discounts_retrieve() {
    let discount_id = "discount_id";
    let response = r#"{"amount":0,"business_id":"business_id","code":"code","created_at":"2019-12-27T18:11:19.117Z","customer_eligibility":"any","discount_id":"discount_id","metadata":{"foo":"string"},"preserve_on_plan_change":true,"restricted_to":["string"],"times_used":0,"type":"flat","currency_options":[{"currency":"AED","is_default":true,"minimum_subtotal":0,"max_amount_possible":0}],"expires_at":"2019-12-27T18:11:19.117Z","name":"name","per_customer_usage_limit":0,"starts_at":"2019-12-27T18:11:19.117Z","subscription_cycles":0,"times_reserved":0,"usage_limit":0}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .discounts()
        .retrieve()
        .discount_id(discount_id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/discounts/discount_id",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn discounts_update() {
    let discount_id = "discount_id";
    let body = r#"{"amount":0,"code":"code","currency_options":[{"currency":"AED","is_default":true,"max_amount_possible":0,"minimum_subtotal":0}],"customer_eligibility":"any","expires_at":"2019-12-27T18:11:19.117Z","metadata":{"foo":"string"},"name":"name","per_customer_usage_limit":0,"preserve_on_plan_change":true,"restricted_to":["string"],"starts_at":"2019-12-27T18:11:19.117Z","subscription_cycles":0,"type":"flat","usage_limit":0}"#;
    let response = r#"{"amount":0,"business_id":"business_id","code":"code","created_at":"2019-12-27T18:11:19.117Z","customer_eligibility":"any","discount_id":"discount_id","metadata":{"foo":"string"},"preserve_on_plan_change":true,"restricted_to":["string"],"times_used":0,"type":"flat","currency_options":[{"currency":"AED","is_default":true,"minimum_subtotal":0,"max_amount_possible":0}],"expires_at":"2019-12-27T18:11:19.117Z","name":"name","per_customer_usage_limit":0,"starts_at":"2019-12-27T18:11:19.117Z","subscription_cycles":0,"times_reserved":0,"usage_limit":0}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .discounts()
        .update()
        .discount_id(discount_id)
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "PATCH",
            path: "/discounts/discount_id",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn discounts_list() {
    let query = r#"{"active":true,"code":"code","discount_type":"flat","page_number":0,"page_size":0,"product_id":"product_id"}"#;
    let response = r#"{"items":[{"amount":0,"business_id":"business_id","code":"code","created_at":"2019-12-27T18:11:19.117Z","customer_eligibility":"any","discount_id":"discount_id","metadata":{"foo":"string"},"preserve_on_plan_change":true,"restricted_to":["string"],"times_used":0,"type":"flat","currency_options":[{"currency":"AED","is_default":true,"minimum_subtotal":0,"max_amount_possible":0}],"expires_at":"2019-12-27T18:11:19.117Z","name":"name","per_customer_usage_limit":0,"starts_at":"2019-12-27T18:11:19.117Z","subscription_cycles":0,"times_reserved":0,"usage_limit":0}]}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .discounts()
        .list()
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/discounts",
            query: &[
                ("active", "true"),
                ("code", "code"),
                ("discount_type", "flat"),
                ("page_number", "0"),
                ("page_size", "0"),
                ("product_id", "product_id"),
            ],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn discounts_delete() {
    let discount_id = "discount_id";
    let (server, client) = setup(ResponseTemplate::new(200)).await;
    client
        .discounts()
        .delete()
        .discount_id(discount_id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "DELETE",
            path: "/discounts/discount_id",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
}

#[tokio::test]
async fn discounts_retrieve_by_code() {
    let code = "code";
    let response = r#"{"amount":0,"business_id":"business_id","code":"code","created_at":"2019-12-27T18:11:19.117Z","customer_eligibility":"any","discount_id":"discount_id","metadata":{"foo":"string"},"preserve_on_plan_change":true,"restricted_to":["string"],"times_used":0,"type":"flat","currency_options":[{"currency":"AED","is_default":true,"minimum_subtotal":0,"max_amount_possible":0}],"expires_at":"2019-12-27T18:11:19.117Z","name":"name","per_customer_usage_limit":0,"starts_at":"2019-12-27T18:11:19.117Z","subscription_cycles":0,"times_reserved":0,"usage_limit":0}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .discounts()
        .retrieve_by_code()
        .code(code)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/discounts/code/code",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn discounts_retrieve_reservations() {
    let discount_id = "discount_id";
    let response = r#"{"items":[{"created_at":"2019-12-27T18:11:19.117Z","customer_id":"customer_id","expires_at":"2019-12-27T18:11:19.117Z","payment_id":"payment_id","payment_status":"succeeded","subscription_id":"subscription_id"}]}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .discounts()
        .retrieve_reservations()
        .discount_id(discount_id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/discounts/discount_id/reservations",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn discounts_customers_list() {
    let discount_id = "discount_id";
    let query = r#"{"page_number":0,"page_size":0}"#;
    let response = r#"{"items":[{"customer_id":"customer_id"}]}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .discounts()
        .customers()
        .list()
        .discount_id(discount_id)
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/discounts/discount_id/customers",
            query: &[("page_number", "0"), ("page_size", "0")],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn discounts_customers_attach() {
    let discount_id = "discount_id";
    let body = r#"{"customer_ids":["string"]}"#;
    let response = r#"{"items":[{"customer_id":"customer_id"}]}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .discounts()
        .customers()
        .attach()
        .discount_id(discount_id)
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/discounts/discount_id/customers",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn discounts_customers_detach() {
    let discount_id = "discount_id";
    let customer_id = "customer_id";
    let (server, client) = setup(ResponseTemplate::new(200)).await;
    client
        .discounts()
        .customers()
        .detach()
        .discount_id(discount_id)
        .customer_id(customer_id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "DELETE",
            path: "/discounts/discount_id/customers/customer_id",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
}

#[tokio::test]
async fn addons_create() {
    let body = r#"{"currency":"AED","name":"name","tax_category":"digital_products","description":"description","max_quantity":0,"min_quantity":0,"price":0,"price_tiers":[{"min":0,"unit_price":0,"max":0}],"pricing_model":"flat","trial_billing":"at_trial_end"}"#;
    let response = r#"{"id":"id","business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","currency":"AED","min_quantity":0,"name":"name","price":0,"pricing_model":"flat","tax_category":"digital_products","trial_billing":"at_trial_end","updated_at":"2019-12-27T18:11:19.117Z","description":"description","image":"image","max_quantity":0,"price_tiers":[{"min":0,"unit_price":0,"max":0}]}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .addons()
        .create()
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/addons",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn addons_retrieve() {
    let id = "id";
    let query = r#"{"locale":"locale"}"#;
    let response = r#"{"id":"id","business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","currency":"AED","min_quantity":0,"name":"name","price":0,"pricing_model":"flat","tax_category":"digital_products","trial_billing":"at_trial_end","updated_at":"2019-12-27T18:11:19.117Z","description":"description","image":"image","max_quantity":0,"price_tiers":[{"min":0,"unit_price":0,"max":0}]}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .addons()
        .retrieve()
        .id(id)
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/addons/id",
            query: &[("locale", "locale")],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn addons_update() {
    let id = "id";
    let body = r#"{"currency":"AED","description":"description","image_id":"182bd5e5-6e1a-4fe4-a799-aa6d9a6ab26e","max_quantity":0,"min_quantity":0,"name":"name","price":0,"price_tiers":[{"min":0,"unit_price":0,"max":0}],"pricing_model":"flat","tax_category":"digital_products","trial_billing":"at_trial_end"}"#;
    let response = r#"{"id":"id","business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","currency":"AED","min_quantity":0,"name":"name","price":0,"pricing_model":"flat","tax_category":"digital_products","trial_billing":"at_trial_end","updated_at":"2019-12-27T18:11:19.117Z","description":"description","image":"image","max_quantity":0,"price_tiers":[{"min":0,"unit_price":0,"max":0}]}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .addons()
        .update()
        .id(id)
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "PATCH",
            path: "/addons/id",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn addons_list() {
    let query = r#"{"archived":true,"locale":"locale","page_number":0,"page_size":0}"#;
    let response = r#"{"items":[{"id":"id","business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","currency":"AED","min_quantity":0,"name":"name","price":0,"pricing_model":"flat","tax_category":"digital_products","trial_billing":"at_trial_end","updated_at":"2019-12-27T18:11:19.117Z","description":"description","image":"image","max_quantity":0,"price_tiers":[{"min":0,"unit_price":0,"max":0}]}]}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .addons()
        .list()
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/addons",
            query: &[
                ("archived", "true"),
                ("locale", "locale"),
                ("page_number", "0"),
                ("page_size", "0"),
            ],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn addons_delete() {
    let id = "id";
    let (server, client) = setup(ResponseTemplate::new(200)).await;
    client
        .addons()
        .delete()
        .id(id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "DELETE",
            path: "/addons/id",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
}

#[tokio::test]
async fn addons_unarchive() {
    let id = "id";
    let (server, client) = setup(ResponseTemplate::new(200)).await;
    client
        .addons()
        .unarchive()
        .id(id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/addons/id/unarchive",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
}

#[tokio::test]
async fn addons_update_images() {
    let id = "id";
    let response = r#"{"image_id":"182bd5e5-6e1a-4fe4-a799-aa6d9a6ab26e","url":"url"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .addons()
        .update_images()
        .id(id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "PUT",
            path: "/addons/id/images",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn addons_translations_update() {
    let id = "id";
    let locale = "locale";
    let body = r#"{"description":"description","name":"name"}"#;
    let response = r#"{"locale":"ar","updated_at":"2019-12-27T18:11:19.117Z","description":"description","name":"name"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .addons()
        .translations()
        .update()
        .id(id)
        .locale(locale)
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "PUT",
            path: "/addons/id/translations/locale",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn addons_translations_list() {
    let id = "id";
    let query = r#"{"locale":["string"]}"#;
    let response = r#"{"items":[{"locale":"ar","updated_at":"2019-12-27T18:11:19.117Z","description":"description","name":"name"}]}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .addons()
        .translations()
        .list()
        .id(id)
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/addons/id/translations",
            query: &[("locale", "string")],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn addons_translations_delete() {
    let id = "id";
    let locale = "locale";
    let (server, client) = setup(ResponseTemplate::new(200)).await;
    client
        .addons()
        .translations()
        .delete()
        .id(id)
        .locale(locale)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "DELETE",
            path: "/addons/id/translations/locale",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
}

#[tokio::test]
async fn brands_create() {
    let body = r#"{"description":"description","name":"name","statement_descriptor":"statement_descriptor","support_email":"support_email","url":"url"}"#;
    let response = r#"{"brand_id":"brand_id","business_id":"business_id","enabled":true,"statement_descriptor":"statement_descriptor","verification_enabled":true,"verification_status":"Success","archived_at":"2019-12-27T18:11:19.117Z","description":"description","image":"image","name":"name","reason_for_hold":"reason_for_hold","support_email":"support_email","url":"url"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .brands()
        .create()
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/brands",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn brands_retrieve() {
    let id = "id";
    let response = r#"{"brand_id":"brand_id","business_id":"business_id","enabled":true,"statement_descriptor":"statement_descriptor","verification_enabled":true,"verification_status":"Success","archived_at":"2019-12-27T18:11:19.117Z","description":"description","image":"image","name":"name","reason_for_hold":"reason_for_hold","support_email":"support_email","url":"url"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .brands()
        .retrieve()
        .id(id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/brands/id",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn brands_update() {
    let id = "id";
    let body = r#"{"description":"description","image_id":"182bd5e5-6e1a-4fe4-a799-aa6d9a6ab26e","name":"name","statement_descriptor":"statement_descriptor","support_email":"support_email","url":"url"}"#;
    let response = r#"{"brand_id":"brand_id","business_id":"business_id","enabled":true,"statement_descriptor":"statement_descriptor","verification_enabled":true,"verification_status":"Success","archived_at":"2019-12-27T18:11:19.117Z","description":"description","image":"image","name":"name","reason_for_hold":"reason_for_hold","support_email":"support_email","url":"url"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .brands()
        .update()
        .id(id)
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "PATCH",
            path: "/brands/id",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn brands_list() {
    let query = r#"{"include_archived":true}"#;
    let response = r#"{"items":[{"brand_id":"brand_id","business_id":"business_id","enabled":true,"statement_descriptor":"statement_descriptor","verification_enabled":true,"verification_status":"Success","archived_at":"2019-12-27T18:11:19.117Z","description":"description","image":"image","name":"name","reason_for_hold":"reason_for_hold","support_email":"support_email","url":"url"}],"website_domains":[{"appeal_allowed":true,"brand_id":"brand_id","can_appeal":true,"can_resubmit":true,"created_at":"2019-12-27T18:11:19.117Z","domain_name":"domain_name","shared_host":true,"status":"draft","submitted_urls":["string"],"website_domain_id":"website_domain_id","appeal":{"note":"note","sent_at":"2019-12-27T18:11:19.117Z","status":"pending","decided_at":"2019-12-27T18:11:19.117Z","url":"url"},"failure_reason":"failure_reason","hold_reason":"hold_reason"}]}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .brands()
        .list()
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/brands",
            query: &[("include_archived", "true")],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn brands_archive() {
    let id = "id";
    let body = r#"{"move_products_to":"move_products_to"}"#;
    let response = r#"{"archived_at":"2019-12-27T18:11:19.117Z","brand_id":"brand_id","collections_moved":0,"products_moved":0,"subscriptions_moved":0,"website_domains_moved":0,"moved_to_brand_id":"moved_to_brand_id"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .brands()
        .archive()
        .id(id)
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/brands/id/archive",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn brands_update_images() {
    let id = "id";
    let response = r#"{"image_id":"182bd5e5-6e1a-4fe4-a799-aa6d9a6ab26e","url":"url"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .brands()
        .update_images()
        .id(id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "PUT",
            path: "/brands/id/images",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn brands_policies_retrieve() {
    let id = "id";
    let response = r#"{"brand_id":"brand_id","policies":{"terms_of_service":"terms_of_service","privacy_policy":"privacy_policy","refund_policy":"refund_policy"},"updated_at":"2019-12-27T18:11:19.117Z"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .brands()
        .policies()
        .retrieve()
        .id(id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/brands/id/policies",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn brands_policies_update() {
    let id = "id";
    let body = r#"{"terms_of_service":"terms_of_service","privacy_policy":"privacy_policy","refund_policy":"refund_policy"}"#;
    let response = r#"{"brand_id":"brand_id","policies":{"terms_of_service":"terms_of_service","privacy_policy":"privacy_policy","refund_policy":"refund_policy"},"updated_at":"2019-12-27T18:11:19.117Z"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .brands()
        .policies()
        .update()
        .id(id)
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "PUT",
            path: "/brands/id/policies",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn webhooks_create() {
    let body = r#"{"url":"url","description":"description","disabled":true,"filter_types":["payment.succeeded"],"headers":{"foo":"string"},"idempotency_key":"idempotency_key","metadata":{"foo":"string"},"rate_limit":0}"#;
    let response = r#"{"id":"id","created_at":"created_at","description":"description","metadata":{"foo":"string"},"updated_at":"updated_at","url":"url","disabled":true,"filter_types":["string"],"rate_limit":0}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .webhooks()
        .create()
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/webhooks",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn webhooks_retrieve() {
    let webhook_id = "webhook_id";
    let response = r#"{"id":"id","created_at":"created_at","description":"description","metadata":{"foo":"string"},"updated_at":"updated_at","url":"url","disabled":true,"filter_types":["string"],"rate_limit":0}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .webhooks()
        .retrieve()
        .webhook_id(webhook_id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/webhooks/webhook_id",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn webhooks_update() {
    let webhook_id = "webhook_id";
    let body = r#"{"description":"description","disabled":true,"filter_types":["payment.succeeded"],"metadata":{"foo":"string"},"rate_limit":0,"url":"url"}"#;
    let response = r#"{"id":"id","created_at":"created_at","description":"description","metadata":{"foo":"string"},"updated_at":"updated_at","url":"url","disabled":true,"filter_types":["string"],"rate_limit":0}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .webhooks()
        .update()
        .webhook_id(webhook_id)
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "PATCH",
            path: "/webhooks/webhook_id",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn webhooks_list() {
    let query = r#"{"iterator":"iterator","limit":0}"#;
    let response = r#"{"data":[{"id":"id","created_at":"created_at","description":"description","metadata":{"foo":"string"},"updated_at":"updated_at","url":"url","disabled":true,"filter_types":["string"],"rate_limit":0}],"done":true,"iterator":"iterator","prev_iterator":"prev_iterator"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .webhooks()
        .list()
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/webhooks",
            query: &[("iterator", "iterator"), ("limit", "0")],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn webhooks_delete() {
    let webhook_id = "webhook_id";
    let (server, client) = setup(ResponseTemplate::new(200)).await;
    client
        .webhooks()
        .delete()
        .webhook_id(webhook_id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "DELETE",
            path: "/webhooks/webhook_id",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
}

#[tokio::test]
async fn webhooks_retrieve_secret() {
    let webhook_id = "webhook_id";
    let response = r#"{"secret":"secret"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .webhooks()
        .retrieve_secret()
        .webhook_id(webhook_id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/webhooks/webhook_id/secret",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn webhooks_headers_retrieve() {
    let webhook_id = "webhook_id";
    let response = r#"{"headers":{"foo":"string"},"sensitive":["string"]}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .webhooks()
        .headers()
        .retrieve()
        .webhook_id(webhook_id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/webhooks/webhook_id/headers",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn webhooks_headers_update() {
    let webhook_id = "webhook_id";
    let body = r#"{"headers":{"foo":"string"}}"#;
    let (server, client) = setup(ResponseTemplate::new(200)).await;
    client
        .webhooks()
        .headers()
        .update()
        .webhook_id(webhook_id)
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "PATCH",
            path: "/webhooks/webhook_id/headers",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
}

#[tokio::test]
async fn usage_events_retrieve() {
    let event_id = "event_id";
    let response = r#"{"business_id":"business_id","customer_id":"customer_id","event_id":"event_id","event_name":"event_name","timestamp":"2019-12-27T18:11:19.117Z","metadata":{"foo":"string"}}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .usage_events()
        .retrieve()
        .event_id(event_id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/events/event_id",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn usage_events_list() {
    let query = r#"{"customer_id":"customer_id","end":"2019-12-27T18:11:19.117Z","event_name":"event_name","meter_id":"meter_id","page_number":0,"page_size":0,"start":"2019-12-27T18:11:19.117Z"}"#;
    let response = r#"{"items":[{"business_id":"business_id","customer_id":"customer_id","event_id":"event_id","event_name":"event_name","timestamp":"2019-12-27T18:11:19.117Z","metadata":{"foo":"string"}}]}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .usage_events()
        .list()
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/events",
            query: &[
                ("customer_id", "customer_id"),
                ("end", "2019-12-27T18:11:19.117Z"),
                ("event_name", "event_name"),
                ("meter_id", "meter_id"),
                ("page_number", "0"),
                ("page_size", "0"),
                ("start", "2019-12-27T18:11:19.117Z"),
            ],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn usage_events_ingest() {
    let body = r#"{"events":[{"customer_id":"customer_id","event_id":"event_id","event_name":"event_name","metadata":{"foo":"string"},"timestamp":"2019-12-27T18:11:19.117Z"}]}"#;
    let response = r#"{"ingested_count":0}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .usage_events()
        .ingest()
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/events/ingest",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn meters_create() {
    let body = r#"{"aggregation":{"type":"count","key":"key"},"event_name":"event_name","measurement_unit":"measurement_unit","name":"name","description":"description","filter":{"clauses":[{"key":"user_id","operator":"equals","value":"user123"},{"key":"amount","operator":"greater_than","value":100}],"conjunction":"and"}}"#;
    let response = r#"{"id":"id","aggregation":{"type":"count","key":"key"},"business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","event_name":"event_name","measurement_unit":"measurement_unit","name":"name","updated_at":"2019-12-27T18:11:19.117Z","description":"description","filter":{"clauses":[{"key":"user_id","operator":"equals","value":"user123"},{"key":"amount","operator":"greater_than","value":100}],"conjunction":"and"}}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .meters()
        .create()
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/meters",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn meters_retrieve() {
    let id = "id";
    let query = r#"{"locale":"locale"}"#;
    let response = r#"{"id":"id","aggregation":{"type":"count","key":"key"},"business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","event_name":"event_name","measurement_unit":"measurement_unit","name":"name","updated_at":"2019-12-27T18:11:19.117Z","description":"description","filter":{"clauses":[{"key":"user_id","operator":"equals","value":"user123"},{"key":"amount","operator":"greater_than","value":100}],"conjunction":"and"}}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .meters()
        .retrieve()
        .id(id)
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/meters/id",
            query: &[("locale", "locale")],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn meters_update() {
    let id = "id";
    let body =
        r#"{"description":"description","measurement_unit":"measurement_unit","name":"name"}"#;
    let response = r#"{"id":"id","aggregation":{"type":"count","key":"key"},"business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","event_name":"event_name","measurement_unit":"measurement_unit","name":"name","updated_at":"2019-12-27T18:11:19.117Z","description":"description","filter":{"clauses":[{"key":"user_id","operator":"equals","value":"user123"},{"key":"amount","operator":"greater_than","value":100}],"conjunction":"and"}}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .meters()
        .update()
        .id(id)
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "PATCH",
            path: "/meters/id",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn meters_list() {
    let query = r#"{"archived":true,"locale":"locale","page_number":0,"page_size":0}"#;
    let response = r#"{"items":[{"id":"id","aggregation":{"type":"count","key":"key"},"business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","event_name":"event_name","measurement_unit":"measurement_unit","name":"name","updated_at":"2019-12-27T18:11:19.117Z","description":"description","filter":{"clauses":[{"key":"user_id","operator":"equals","value":"user123"},{"key":"amount","operator":"greater_than","value":100}],"conjunction":"and"}}]}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .meters()
        .list()
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/meters",
            query: &[
                ("archived", "true"),
                ("locale", "locale"),
                ("page_number", "0"),
                ("page_size", "0"),
            ],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn meters_archive() {
    let id = "id";
    let (server, client) = setup(ResponseTemplate::new(200)).await;
    client
        .meters()
        .archive()
        .id(id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "DELETE",
            path: "/meters/id",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
}

#[tokio::test]
async fn meters_unarchive() {
    let id = "id";
    let (server, client) = setup(ResponseTemplate::new(200)).await;
    client
        .meters()
        .unarchive()
        .id(id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/meters/id/unarchive",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
}

#[tokio::test]
async fn meters_translations_update() {
    let id = "id";
    let locale = "locale";
    let body = r#"{"description":"description","name":"name"}"#;
    let response = r#"{"locale":"ar","updated_at":"2019-12-27T18:11:19.117Z","description":"description","name":"name"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .meters()
        .translations()
        .update()
        .id(id)
        .locale(locale)
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "PUT",
            path: "/meters/id/translations/locale",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn meters_translations_list() {
    let id = "id";
    let query = r#"{"locale":["string"]}"#;
    let response = r#"{"items":[{"locale":"ar","updated_at":"2019-12-27T18:11:19.117Z","description":"description","name":"name"}]}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .meters()
        .translations()
        .list()
        .id(id)
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/meters/id/translations",
            query: &[("locale", "string")],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn meters_translations_delete() {
    let id = "id";
    let locale = "locale";
    let (server, client) = setup(ResponseTemplate::new(200)).await;
    client
        .meters()
        .translations()
        .delete()
        .id(id)
        .locale(locale)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "DELETE",
            path: "/meters/id/translations/locale",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
}

#[tokio::test]
async fn balances_retrieve_ledger() {
    let query = r#"{"created_at_gte":"2019-12-27T18:11:19.117Z","created_at_lte":"2019-12-27T18:11:19.117Z","currency":"AED","event_type":"payment","limit":0,"page_number":0,"page_size":0,"reference_object_id":"reference_object_id"}"#;
    let response = r#"{"items":[{"id":"id","amount":0,"business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","currency":"AED","event_type":"payment","is_credit":true,"usd_equivalent_amount":0,"after_balance":0,"before_balance":0,"description":"description","payout_id":"payout_id","reference_object_id":"reference_object_id"}]}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .balances()
        .retrieve_ledger()
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/balances/ledger",
            query: &[
                ("created_at_gte", "2019-12-27T18:11:19.117Z"),
                ("created_at_lte", "2019-12-27T18:11:19.117Z"),
                ("currency", "AED"),
                ("event_type", "payment"),
                ("limit", "0"),
                ("page_number", "0"),
                ("page_size", "0"),
                ("reference_object_id", "reference_object_id"),
            ],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn credit_entitlements_create() {
    let body = r#"{"name":"name","overage_enabled":true,"precision":0,"rollover_enabled":true,"unit":"unit","currency":"AED","description":"description","expires_after_days":0,"max_rollover_count":0,"overage_behavior":"forgive_at_reset","overage_limit":0,"price_per_unit":"price_per_unit","rollover_percentage":0,"rollover_timeframe_count":0,"rollover_timeframe_interval":"Day"}"#;
    let response = r#"{"id":"id","business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","name":"name","overage_behavior":"forgive_at_reset","overage_enabled":true,"precision":0,"rollover_enabled":true,"unit":"unit","updated_at":"2019-12-27T18:11:19.117Z","currency":"AED","description":"description","expires_after_days":0,"max_rollover_count":0,"overage_limit":0,"price_per_unit":"price_per_unit","rollover_percentage":0,"rollover_timeframe_count":0,"rollover_timeframe_interval":"Day"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .credit_entitlements()
        .create()
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/credit-entitlements",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn credit_entitlements_retrieve() {
    let id = "id";
    let query = r#"{"locale":"locale"}"#;
    let response = r#"{"id":"id","business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","name":"name","overage_behavior":"forgive_at_reset","overage_enabled":true,"precision":0,"rollover_enabled":true,"unit":"unit","updated_at":"2019-12-27T18:11:19.117Z","currency":"AED","description":"description","expires_after_days":0,"max_rollover_count":0,"overage_limit":0,"price_per_unit":"price_per_unit","rollover_percentage":0,"rollover_timeframe_count":0,"rollover_timeframe_interval":"Day"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .credit_entitlements()
        .retrieve()
        .id(id)
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/credit-entitlements/id",
            query: &[("locale", "locale")],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn credit_entitlements_update() {
    let id = "id";
    let body = r#"{"currency":"AED","description":"description","expires_after_days":0,"max_rollover_count":0,"name":"name","overage_behavior":"forgive_at_reset","overage_enabled":true,"overage_limit":0,"price_per_unit":"price_per_unit","rollover_enabled":true,"rollover_percentage":0,"rollover_timeframe_count":0,"rollover_timeframe_interval":"Day","unit":"unit"}"#;
    let (server, client) = setup(ResponseTemplate::new(200)).await;
    client
        .credit_entitlements()
        .update()
        .id(id)
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "PATCH",
            path: "/credit-entitlements/id",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
}

#[tokio::test]
async fn credit_entitlements_list() {
    let query = r#"{"deleted":true,"locale":"locale","page_number":0,"page_size":0}"#;
    let response = r#"{"items":[{"id":"id","business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","name":"name","overage_behavior":"forgive_at_reset","overage_enabled":true,"precision":0,"rollover_enabled":true,"unit":"unit","updated_at":"2019-12-27T18:11:19.117Z","currency":"AED","description":"description","expires_after_days":0,"max_rollover_count":0,"overage_limit":0,"price_per_unit":"price_per_unit","rollover_percentage":0,"rollover_timeframe_count":0,"rollover_timeframe_interval":"Day"}]}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .credit_entitlements()
        .list()
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/credit-entitlements",
            query: &[
                ("deleted", "true"),
                ("locale", "locale"),
                ("page_number", "0"),
                ("page_size", "0"),
            ],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn credit_entitlements_delete() {
    let id = "id";
    let (server, client) = setup(ResponseTemplate::new(200)).await;
    client
        .credit_entitlements()
        .delete()
        .id(id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "DELETE",
            path: "/credit-entitlements/id",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
}

#[tokio::test]
async fn credit_entitlements_undelete() {
    let id = "id";
    let (server, client) = setup(ResponseTemplate::new(200)).await;
    client
        .credit_entitlements()
        .undelete()
        .id(id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/credit-entitlements/id/undelete",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
}

#[tokio::test]
async fn credit_entitlements_translations_update() {
    let id = "id";
    let locale = "locale";
    let body = r#"{"name":"name","unit":"unit"}"#;
    let response =
        r#"{"locale":"ar","updated_at":"2019-12-27T18:11:19.117Z","name":"name","unit":"unit"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .credit_entitlements()
        .translations()
        .update()
        .id(id)
        .locale(locale)
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "PUT",
            path: "/credit-entitlements/id/translations/locale",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn credit_entitlements_translations_list() {
    let id = "id";
    let query = r#"{"locale":["string"]}"#;
    let response = r#"{"items":[{"locale":"ar","updated_at":"2019-12-27T18:11:19.117Z","name":"name","unit":"unit"}]}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .credit_entitlements()
        .translations()
        .list()
        .id(id)
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/credit-entitlements/id/translations",
            query: &[("locale", "string")],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn credit_entitlements_translations_delete() {
    let id = "id";
    let locale = "locale";
    let (server, client) = setup(ResponseTemplate::new(200)).await;
    client
        .credit_entitlements()
        .translations()
        .delete()
        .id(id)
        .locale(locale)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "DELETE",
            path: "/credit-entitlements/id/translations/locale",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
}

#[tokio::test]
async fn credit_entitlements_balances_retrieve() {
    let credit_entitlement_id = "credit_entitlement_id";
    let customer_id = "customer_id";
    let response = r#"{"id":"id","balance":"balance","created_at":"2019-12-27T18:11:19.117Z","credit_entitlement_id":"credit_entitlement_id","customer_id":"customer_id","overage":"overage","updated_at":"2019-12-27T18:11:19.117Z","last_transaction_at":"2019-12-27T18:11:19.117Z"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .credit_entitlements()
        .balances()
        .retrieve()
        .credit_entitlement_id(credit_entitlement_id)
        .customer_id(customer_id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/credit-entitlements/credit_entitlement_id/balances/customer_id",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn credit_entitlements_balances_list() {
    let credit_entitlement_id = "credit_entitlement_id";
    let query = r#"{"customer_id":"customer_id","page_number":0,"page_size":0}"#;
    let response = r#"{"items":[{"id":"id","balance":"balance","created_at":"2019-12-27T18:11:19.117Z","credit_entitlement_id":"credit_entitlement_id","customer_id":"customer_id","overage":"overage","updated_at":"2019-12-27T18:11:19.117Z","last_transaction_at":"2019-12-27T18:11:19.117Z"}]}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .credit_entitlements()
        .balances()
        .list()
        .credit_entitlement_id(credit_entitlement_id)
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/credit-entitlements/credit_entitlement_id/balances",
            query: &[
                ("customer_id", "customer_id"),
                ("page_number", "0"),
                ("page_size", "0"),
            ],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn credit_entitlements_balances_create_ledger_entry() {
    let credit_entitlement_id = "credit_entitlement_id";
    let customer_id = "customer_id";
    let body = r#"{"amount":"amount","entry_type":"credit","expires_at":"2019-12-27T18:11:19.117Z","idempotency_key":"idempotency_key","metadata":{"foo":"string"},"reason":"reason"}"#;
    let response = r#"{"id":"id","amount":"amount","balance_after":"balance_after","balance_before":"balance_before","created_at":"2019-12-27T18:11:19.117Z","credit_entitlement_id":"credit_entitlement_id","customer_id":"customer_id","entry_type":"credit","is_credit":true,"metadata":{"foo":"string"},"overage_after":"overage_after","overage_before":"overage_before","grant_id":"grant_id","reason":"reason"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .credit_entitlements()
        .balances()
        .create_ledger_entry()
        .credit_entitlement_id(credit_entitlement_id)
        .customer_id(customer_id)
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/credit-entitlements/credit_entitlement_id/balances/customer_id/ledger-entries",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn credit_entitlements_balances_list_grants() {
    let credit_entitlement_id = "credit_entitlement_id";
    let customer_id = "customer_id";
    let query = r#"{"page_number":0,"page_size":0,"status":"active"}"#;
    let response = r#"{"items":[{"id":"id","created_at":"2019-12-27T18:11:19.117Z","credit_entitlement_id":"credit_entitlement_id","customer_id":"customer_id","initial_amount":"initial_amount","is_expired":true,"is_rolled_over":true,"remaining_amount":"remaining_amount","rollover_count":0,"source_type":"subscription","updated_at":"2019-12-27T18:11:19.117Z","expires_at":"2019-12-27T18:11:19.117Z","metadata":{"foo":"string"},"parent_grant_id":"parent_grant_id","source_id":"source_id"}]}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .credit_entitlements()
        .balances()
        .list_grants()
        .credit_entitlement_id(credit_entitlement_id)
        .customer_id(customer_id)
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/credit-entitlements/credit_entitlement_id/balances/customer_id/grants",
            query: &[
                ("page_number", "0"),
                ("page_size", "0"),
                ("status", "active"),
            ],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn credit_entitlements_balances_list_ledger() {
    let credit_entitlement_id = "credit_entitlement_id";
    let customer_id = "customer_id";
    let query = r#"{"end_date":"2019-12-27T18:11:19.117Z","page_number":0,"page_size":0,"start_date":"2019-12-27T18:11:19.117Z","transaction_type":"transaction_type"}"#;
    let response = r#"{"items":[{"id":"id","amount":"amount","balance_after":"balance_after","balance_before":"balance_before","brand_id":"brand_id","business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","credit_entitlement_id":"credit_entitlement_id","customer_id":"customer_id","is_credit":true,"metadata":{"foo":"string"},"overage_after":"overage_after","overage_before":"overage_before","transaction_type":"credit_added","description":"description","grant_id":"grant_id","reference_id":"reference_id","reference_type":"reference_type"}]}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .credit_entitlements()
        .balances()
        .list_ledger()
        .credit_entitlement_id(credit_entitlement_id)
        .customer_id(customer_id)
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/credit-entitlements/credit_entitlement_id/balances/customer_id/ledger",
            query: &[
                ("end_date", "2019-12-27T18:11:19.117Z"),
                ("page_number", "0"),
                ("page_size", "0"),
                ("start_date", "2019-12-27T18:11:19.117Z"),
                ("transaction_type", "transaction_type"),
            ],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn entitlements_create() {
    let body = r#"{"integration_config":{"feature_id":"feature_id","feature_type":"boolean"},"integration_type":"discord","name":"name","description":"description","metadata":{"foo":"string"}}"#;
    let response = r#"{"id":"id","business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","integration_config":{"feature_id":"feature_id","feature_type":"boolean"},"integration_type":"discord","is_active":true,"metadata":{"foo":"string"},"name":"name","updated_at":"2019-12-27T18:11:19.117Z","description":"description"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .entitlements()
        .create()
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/entitlements",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn entitlements_retrieve() {
    let id = "id";
    let query = r#"{"locale":"locale"}"#;
    let response = r#"{"id":"id","business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","integration_config":{"feature_id":"feature_id","feature_type":"boolean"},"integration_type":"discord","is_active":true,"metadata":{"foo":"string"},"name":"name","updated_at":"2019-12-27T18:11:19.117Z","description":"description"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .entitlements()
        .retrieve()
        .id(id)
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/entitlements/id",
            query: &[("locale", "locale")],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn entitlements_update() {
    let id = "id";
    let body = r#"{"description":"description","integration_config":{"feature_id":"feature_id","feature_type":"boolean"},"metadata":{"foo":"string"},"name":"name"}"#;
    let response = r#"{"id":"id","business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","integration_config":{"feature_id":"feature_id","feature_type":"boolean"},"integration_type":"discord","is_active":true,"metadata":{"foo":"string"},"name":"name","updated_at":"2019-12-27T18:11:19.117Z","description":"description"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .entitlements()
        .update()
        .id(id)
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "PATCH",
            path: "/entitlements/id",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn entitlements_list() {
    let query = r#"{"integration_type":"discord","locale":"locale","page_number":0,"page_size":0}"#;
    let response = r#"{"items":[{"id":"id","business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","integration_config":{"feature_id":"feature_id","feature_type":"boolean"},"integration_type":"discord","is_active":true,"metadata":{"foo":"string"},"name":"name","updated_at":"2019-12-27T18:11:19.117Z","description":"description"}]}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .entitlements()
        .list()
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/entitlements",
            query: &[
                ("integration_type", "discord"),
                ("locale", "locale"),
                ("page_number", "0"),
                ("page_size", "0"),
            ],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn entitlements_delete() {
    let id = "id";
    let (server, client) = setup(ResponseTemplate::new(200)).await;
    client
        .entitlements()
        .delete()
        .id(id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "DELETE",
            path: "/entitlements/id",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
}

#[tokio::test]
async fn entitlements_translations_update() {
    let id = "id";
    let locale = "locale";
    let body = r#"{"activation_message":"activation_message","description":"description","instructions":"instructions","name":"name"}"#;
    let response = r#"{"locale":"ar","updated_at":"2019-12-27T18:11:19.117Z","activation_message":"activation_message","description":"description","instructions":"instructions","name":"name"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .entitlements()
        .translations()
        .update()
        .id(id)
        .locale(locale)
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "PUT",
            path: "/entitlements/id/translations/locale",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn entitlements_translations_list() {
    let id = "id";
    let query = r#"{"locale":["string"]}"#;
    let response = r#"{"items":[{"locale":"ar","updated_at":"2019-12-27T18:11:19.117Z","activation_message":"activation_message","description":"description","instructions":"instructions","name":"name"}]}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .entitlements()
        .translations()
        .list()
        .id(id)
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/entitlements/id/translations",
            query: &[("locale", "string")],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn entitlements_translations_delete() {
    let id = "id";
    let locale = "locale";
    let (server, client) = setup(ResponseTemplate::new(200)).await;
    client
        .entitlements()
        .translations()
        .delete()
        .id(id)
        .locale(locale)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "DELETE",
            path: "/entitlements/id/translations/locale",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
}

#[tokio::test]
async fn entitlements_files_delete() {
    let id = "id";
    let file_id = "file_id";
    let (server, client) = setup(ResponseTemplate::new(200)).await;
    client
        .entitlements()
        .files()
        .delete()
        .id(id)
        .file_id(file_id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "DELETE",
            path: "/entitlements/id/files/file_id",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
}

#[tokio::test]
async fn entitlements_files_upload() {
    let id = "id";
    let response = r#"{"file_id":"file_id"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .entitlements()
        .files()
        .upload()
        .id(id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/entitlements/id/files",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn entitlements_grants_create() {
    let id = "id";
    let body = r#"{"customer_id":"customer_id","subscription_id":"subscription_id"}"#;
    let response = r#"{"id":"id","brand_id":"brand_id","business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","customer_id":"customer_id","entitlement_id":"entitlement_id","integration_type":"discord","metadata":{"foo":"string"},"status":"Pending","updated_at":"2019-12-27T18:11:19.117Z","delivered_at":"2019-12-27T18:11:19.117Z","digital_product_delivery":{"files":[{"download_url":"download_url","expires_in":0,"file_id":"file_id","filename":"filename","content_type":"content_type","file_size":0}],"external_url":"external_url","instructions":"instructions"},"error_code":"error_code","error_message":"error_message","feature":{"feature_id":"feature_id","feature_type":"boolean"},"license_key":{"id":"id","activations_used":0,"key":"key","status":"active","activations_limit":0,"expires_at":"2019-12-27T18:11:19.117Z","external_license_id":"external_license_id"},"oauth_expires_at":"2019-12-27T18:11:19.117Z","oauth_url":"oauth_url","payment_id":"payment_id","revocation_reason":"revocation_reason","revoked_at":"2019-12-27T18:11:19.117Z","subscription_id":"subscription_id"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .entitlements()
        .grants()
        .create()
        .id(id)
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/entitlements/id/grants",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn entitlements_grants_update() {
    let id = "id";
    let grant_id = "grant_id";
    let body = r#"{"license_key":{"external_license_id":"external_license_id"},"subscription_id":"subscription_id"}"#;
    let response = r#"{"id":"id","brand_id":"brand_id","business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","customer_id":"customer_id","entitlement_id":"entitlement_id","integration_type":"discord","metadata":{"foo":"string"},"status":"Pending","updated_at":"2019-12-27T18:11:19.117Z","delivered_at":"2019-12-27T18:11:19.117Z","digital_product_delivery":{"files":[{"download_url":"download_url","expires_in":0,"file_id":"file_id","filename":"filename","content_type":"content_type","file_size":0}],"external_url":"external_url","instructions":"instructions"},"error_code":"error_code","error_message":"error_message","feature":{"feature_id":"feature_id","feature_type":"boolean"},"license_key":{"id":"id","activations_used":0,"key":"key","status":"active","activations_limit":0,"expires_at":"2019-12-27T18:11:19.117Z","external_license_id":"external_license_id"},"oauth_expires_at":"2019-12-27T18:11:19.117Z","oauth_url":"oauth_url","payment_id":"payment_id","revocation_reason":"revocation_reason","revoked_at":"2019-12-27T18:11:19.117Z","subscription_id":"subscription_id"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .entitlements()
        .grants()
        .update()
        .id(id)
        .grant_id(grant_id)
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "PATCH",
            path: "/entitlements/id/grants/grant_id",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn entitlements_grants_list() {
    let id = "id";
    let query = r#"{"customer_id":"customer_id","external_license_id":"external_license_id","page_number":0,"page_size":0,"status":"Pending"}"#;
    let response = r#"{"items":[{"id":"id","brand_id":"brand_id","business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","customer_id":"customer_id","entitlement_id":"entitlement_id","integration_type":"discord","metadata":{"foo":"string"},"status":"Pending","updated_at":"2019-12-27T18:11:19.117Z","delivered_at":"2019-12-27T18:11:19.117Z","digital_product_delivery":{"files":[{"download_url":"download_url","expires_in":0,"file_id":"file_id","filename":"filename","content_type":"content_type","file_size":0}],"external_url":"external_url","instructions":"instructions"},"error_code":"error_code","error_message":"error_message","feature":{"feature_id":"feature_id","feature_type":"boolean"},"license_key":{"id":"id","activations_used":0,"key":"key","status":"active","activations_limit":0,"expires_at":"2019-12-27T18:11:19.117Z","external_license_id":"external_license_id"},"oauth_expires_at":"2019-12-27T18:11:19.117Z","oauth_url":"oauth_url","payment_id":"payment_id","revocation_reason":"revocation_reason","revoked_at":"2019-12-27T18:11:19.117Z","subscription_id":"subscription_id"}]}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .entitlements()
        .grants()
        .list()
        .id(id)
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/entitlements/id/grants",
            query: &[
                ("customer_id", "customer_id"),
                ("external_license_id", "external_license_id"),
                ("page_number", "0"),
                ("page_size", "0"),
                ("status", "Pending"),
            ],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn entitlements_grants_fulfill_license_key() {
    let grant_id = "grant_id";
    let body = r#"{"key":"key","activations_limit":0,"expires_at":"2019-12-27T18:11:19.117Z"}"#;
    let response = r#"{"id":"id","brand_id":"brand_id","business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","customer_id":"customer_id","entitlement_id":"entitlement_id","integration_type":"discord","metadata":{"foo":"string"},"status":"Pending","updated_at":"2019-12-27T18:11:19.117Z","delivered_at":"2019-12-27T18:11:19.117Z","digital_product_delivery":{"files":[{"download_url":"download_url","expires_in":0,"file_id":"file_id","filename":"filename","content_type":"content_type","file_size":0}],"external_url":"external_url","instructions":"instructions"},"error_code":"error_code","error_message":"error_message","feature":{"feature_id":"feature_id","feature_type":"boolean"},"license_key":{"id":"id","activations_used":0,"key":"key","status":"active","activations_limit":0,"expires_at":"2019-12-27T18:11:19.117Z","external_license_id":"external_license_id"},"oauth_expires_at":"2019-12-27T18:11:19.117Z","oauth_url":"oauth_url","payment_id":"payment_id","revocation_reason":"revocation_reason","revoked_at":"2019-12-27T18:11:19.117Z","subscription_id":"subscription_id"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .entitlements()
        .grants()
        .fulfill_license_key()
        .grant_id(grant_id)
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/grants/grant_id/license-key",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn entitlements_grants_list_all() {
    let query = r#"{"external_license_id":"external_license_id","page_number":0,"page_size":0}"#;
    let response = r#"{"items":[{"id":"id","brand_id":"brand_id","business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","customer_id":"customer_id","entitlement_id":"entitlement_id","integration_type":"discord","metadata":{"foo":"string"},"status":"Pending","updated_at":"2019-12-27T18:11:19.117Z","delivered_at":"2019-12-27T18:11:19.117Z","digital_product_delivery":{"files":[{"download_url":"download_url","expires_in":0,"file_id":"file_id","filename":"filename","content_type":"content_type","file_size":0}],"external_url":"external_url","instructions":"instructions"},"error_code":"error_code","error_message":"error_message","feature":{"feature_id":"feature_id","feature_type":"boolean"},"license_key":{"id":"id","activations_used":0,"key":"key","status":"active","activations_limit":0,"expires_at":"2019-12-27T18:11:19.117Z","external_license_id":"external_license_id"},"oauth_expires_at":"2019-12-27T18:11:19.117Z","oauth_url":"oauth_url","payment_id":"payment_id","revocation_reason":"revocation_reason","revoked_at":"2019-12-27T18:11:19.117Z","subscription_id":"subscription_id"}]}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .entitlements()
        .grants()
        .list_all()
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/entitlements/grants",
            query: &[
                ("external_license_id", "external_license_id"),
                ("page_number", "0"),
                ("page_size", "0"),
            ],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn entitlements_grants_revoke() {
    let id = "id";
    let grant_id = "grant_id";
    let response = r#"{"id":"id","brand_id":"brand_id","business_id":"business_id","created_at":"2019-12-27T18:11:19.117Z","customer_id":"customer_id","entitlement_id":"entitlement_id","integration_type":"discord","metadata":{"foo":"string"},"status":"Pending","updated_at":"2019-12-27T18:11:19.117Z","delivered_at":"2019-12-27T18:11:19.117Z","digital_product_delivery":{"files":[{"download_url":"download_url","expires_in":0,"file_id":"file_id","filename":"filename","content_type":"content_type","file_size":0}],"external_url":"external_url","instructions":"instructions"},"error_code":"error_code","error_message":"error_message","feature":{"feature_id":"feature_id","feature_type":"boolean"},"license_key":{"id":"id","activations_used":0,"key":"key","status":"active","activations_limit":0,"expires_at":"2019-12-27T18:11:19.117Z","external_license_id":"external_license_id"},"oauth_expires_at":"2019-12-27T18:11:19.117Z","oauth_url":"oauth_url","payment_id":"payment_id","revocation_reason":"revocation_reason","revoked_at":"2019-12-27T18:11:19.117Z","subscription_id":"subscription_id"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .entitlements()
        .grants()
        .revoke()
        .id(id)
        .grant_id(grant_id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "DELETE",
            path: "/entitlements/id/grants/grant_id",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn product_collections_create() {
    let body = r#"{"groups":[{"products":[{"product_id":"product_id","status":true}],"group_name":"group_name","status":true}],"name":"name","brand_id":"brand_id","description":"description","effective_at_on_downgrade":"immediately","effective_at_on_upgrade":"immediately","on_payment_failure":"prevent_change","proration_billing_mode_on_downgrade":"prorated_immediately","proration_billing_mode_on_upgrade":"prorated_immediately"}"#;
    let response = r#"{"id":"id","brand_id":"brand_id","created_at":"2019-12-27T18:11:19.117Z","groups":[{"group_id":"group_id","products":[{"id":"id","addons_count":0,"files_count":0,"has_credit_entitlements":true,"is_recurring":true,"license_key_enabled":true,"meters_count":0,"product_id":"product_id","status":true,"currency":"AED","description":"description","name":"name","price":0,"price_detail":{"currency":"AED","price":0,"type":"one_time_price","discount":0,"discount_bps":0,"pay_what_you_want":true,"purchasing_power_parity":true,"suggested_price":0,"tax_inclusive":true},"tax_category":"digital_products","tax_inclusive":true}],"status":true,"group_name":"group_name"}],"name":"name","updated_at":"2019-12-27T18:11:19.117Z","description":"description","effective_at_on_downgrade":"immediately","effective_at_on_upgrade":"immediately","image":"image","on_payment_failure":"prevent_change","proration_billing_mode_on_downgrade":"prorated_immediately","proration_billing_mode_on_upgrade":"prorated_immediately"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .product_collections()
        .create()
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/product-collections",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn product_collections_retrieve() {
    let id = "id";
    let query = r#"{"locale":"locale"}"#;
    let response = r#"{"id":"id","brand_id":"brand_id","created_at":"2019-12-27T18:11:19.117Z","groups":[{"group_id":"group_id","products":[{"id":"id","addons_count":0,"files_count":0,"has_credit_entitlements":true,"is_recurring":true,"license_key_enabled":true,"meters_count":0,"product_id":"product_id","status":true,"currency":"AED","description":"description","name":"name","price":0,"price_detail":{"currency":"AED","price":0,"type":"one_time_price","discount":0,"discount_bps":0,"pay_what_you_want":true,"purchasing_power_parity":true,"suggested_price":0,"tax_inclusive":true},"tax_category":"digital_products","tax_inclusive":true}],"status":true,"group_name":"group_name"}],"name":"name","updated_at":"2019-12-27T18:11:19.117Z","description":"description","effective_at_on_downgrade":"immediately","effective_at_on_upgrade":"immediately","image":"image","on_payment_failure":"prevent_change","proration_billing_mode_on_downgrade":"prorated_immediately","proration_billing_mode_on_upgrade":"prorated_immediately"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .product_collections()
        .retrieve()
        .id(id)
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/product-collections/id",
            query: &[("locale", "locale")],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn product_collections_update() {
    let id = "id";
    let body = r#"{"brand_id":"brand_id","description":"description","effective_at_on_downgrade":"immediately","effective_at_on_upgrade":"immediately","group_order":["182bd5e5-6e1a-4fe4-a799-aa6d9a6ab26e"],"image_id":"182bd5e5-6e1a-4fe4-a799-aa6d9a6ab26e","name":"name","on_payment_failure":"prevent_change","proration_billing_mode_on_downgrade":"prorated_immediately","proration_billing_mode_on_upgrade":"prorated_immediately"}"#;
    let (server, client) = setup(ResponseTemplate::new(200)).await;
    client
        .product_collections()
        .update()
        .id(id)
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "PATCH",
            path: "/product-collections/id",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
}

#[tokio::test]
async fn product_collections_list() {
    let query = r#"{"archived":true,"brand_id":"brand_id","locale":"locale","page_number":0,"page_size":0}"#;
    let response = r#"{"items":[{"id":"id","brand_id":"brand_id","created_at":"2019-12-27T18:11:19.117Z","name":"name","products_count":0,"updated_at":"2019-12-27T18:11:19.117Z","description":"description","image":"image"}]}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .product_collections()
        .list()
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/product-collections",
            query: &[
                ("archived", "true"),
                ("brand_id", "brand_id"),
                ("locale", "locale"),
                ("page_number", "0"),
                ("page_size", "0"),
            ],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn product_collections_delete() {
    let id = "id";
    let (server, client) = setup(ResponseTemplate::new(200)).await;
    client
        .product_collections()
        .delete()
        .id(id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "DELETE",
            path: "/product-collections/id",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
}

#[tokio::test]
async fn product_collections_unarchive() {
    let id = "id";
    let response = r#"{"collection_id":"collection_id","excluded_product_ids":["string"],"message":"message"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .product_collections()
        .unarchive()
        .id(id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/product-collections/id/unarchive",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn product_collections_update_images() {
    let id = "id";
    let query = r#"{"force_update":true}"#;
    let response = r#"{"url":"url","image_id":"182bd5e5-6e1a-4fe4-a799-aa6d9a6ab26e"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .product_collections()
        .update_images()
        .id(id)
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "PUT",
            path: "/product-collections/id/images",
            query: &[("force_update", "true")],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn product_collections_translations_update() {
    let id = "id";
    let locale = "locale";
    let body = r#"{"description":"description","name":"name"}"#;
    let response = r#"{"locale":"ar","updated_at":"2019-12-27T18:11:19.117Z","description":"description","name":"name"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .product_collections()
        .translations()
        .update()
        .id(id)
        .locale(locale)
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "PUT",
            path: "/product-collections/id/translations/locale",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn product_collections_translations_list() {
    let id = "id";
    let query = r#"{"locale":["string"]}"#;
    let response = r#"{"items":[{"locale":"ar","updated_at":"2019-12-27T18:11:19.117Z","description":"description","name":"name"}]}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .product_collections()
        .translations()
        .list()
        .id(id)
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/product-collections/id/translations",
            query: &[("locale", "string")],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn product_collections_translations_delete() {
    let id = "id";
    let locale = "locale";
    let (server, client) = setup(ResponseTemplate::new(200)).await;
    client
        .product_collections()
        .translations()
        .delete()
        .id(id)
        .locale(locale)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "DELETE",
            path: "/product-collections/id/translations/locale",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
}

#[tokio::test]
async fn product_collections_groups_create() {
    let id = "id";
    let body = r#"{"products":[{"product_id":"product_id","status":true}],"group_name":"group_name","status":true}"#;
    let response = r#"{"group_id":"group_id","products":[{"id":"id","addons_count":0,"files_count":0,"has_credit_entitlements":true,"is_recurring":true,"license_key_enabled":true,"meters_count":0,"product_id":"product_id","status":true,"currency":"AED","description":"description","name":"name","price":0,"price_detail":{"currency":"AED","price":0,"type":"one_time_price","discount":0,"discount_bps":0,"pay_what_you_want":true,"purchasing_power_parity":true,"suggested_price":0,"tax_inclusive":true},"tax_category":"digital_products","tax_inclusive":true}],"status":true,"group_name":"group_name"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .product_collections()
        .groups()
        .create()
        .id(id)
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/product-collections/id/groups",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn product_collections_groups_update() {
    let id = "id";
    let group_id = "group_id";
    let body = r#"{"group_name":"group_name","product_order":["182bd5e5-6e1a-4fe4-a799-aa6d9a6ab26e"],"status":true}"#;
    let (server, client) = setup(ResponseTemplate::new(200)).await;
    client
        .product_collections()
        .groups()
        .update()
        .id(id)
        .group_id(group_id)
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "PATCH",
            path: "/product-collections/id/groups/group_id",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
}

#[tokio::test]
async fn product_collections_groups_delete() {
    let id = "id";
    let group_id = "group_id";
    let (server, client) = setup(ResponseTemplate::new(200)).await;
    client
        .product_collections()
        .groups()
        .delete()
        .id(id)
        .group_id(group_id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "DELETE",
            path: "/product-collections/id/groups/group_id",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
}

#[tokio::test]
async fn product_collections_groups_items_create() {
    let id = "id";
    let group_id = "group_id";
    let body = r#"{"products":[{"product_id":"product_id","status":true}]}"#;
    let response = r#"[{"id":"id","addons_count":0,"files_count":0,"has_credit_entitlements":true,"is_recurring":true,"license_key_enabled":true,"meters_count":0,"product_id":"product_id","status":true,"currency":"AED","description":"description","name":"name","price":0,"price_detail":{"currency":"AED","price":0,"type":"one_time_price","discount":0,"discount_bps":0,"pay_what_you_want":true,"purchasing_power_parity":true,"suggested_price":0,"tax_inclusive":true},"tax_category":"digital_products","tax_inclusive":true}]"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .product_collections()
        .groups()
        .items()
        .create()
        .id(id)
        .group_id(group_id)
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/product-collections/id/groups/group_id/items",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn product_collections_groups_items_update() {
    let id = "id";
    let group_id = "group_id";
    let item_id = "item_id";
    let body = r#"{"status":true}"#;
    let (server, client) = setup(ResponseTemplate::new(200)).await;
    client
        .product_collections()
        .groups()
        .items()
        .update()
        .id(id)
        .group_id(group_id)
        .item_id(item_id)
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "PATCH",
            path: "/product-collections/id/groups/group_id/items/item_id",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
}

#[tokio::test]
async fn product_collections_groups_items_delete() {
    let id = "id";
    let group_id = "group_id";
    let item_id = "item_id";
    let (server, client) = setup(ResponseTemplate::new(200)).await;
    client
        .product_collections()
        .groups()
        .items()
        .delete()
        .id(id)
        .group_id(group_id)
        .item_id(item_id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "DELETE",
            path: "/product-collections/id/groups/group_id/items/item_id",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
}

#[tokio::test]
async fn moderation_retrieve_usage() {
    let response = r#"{"daily":[{"date":"2019-12-27","screens":0}],"screens_to_next_block":0,"test_screens":{"remaining":0,"resets_at":"2019-12-27T18:11:19.117Z","used":0,"weekly_limit":0},"unbilled_screens":0}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .moderation()
        .retrieve_usage()
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/moderation/usage",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn moderation_screen() {
    let body = r#"{"image":"image","request_id":"request_id","text":"text"}"#;
    let response = r#"{"categories":{"child_sexual_exploitation":0,"defamation":0,"hate":0,"indiscriminate_weapons":0,"intellectual_property":0,"living_artist_style":0,"minor_coded_language":0,"non_consensual_intimate_imagery":0,"non_violent_crimes":0,"privacy":0,"prompt_injection":0,"real_person_likeness":0,"sex_related_crimes":0,"sexual_content":0,"specialized_advice":0,"suicide_and_self_harm":0,"violent_crimes":0},"compound_triggered":true,"decision":"allow","latency_ms":0,"mock":true,"normalized_applied":true,"notes":["string"],"passes":0,"provenance":{"child_sexual_exploitation":"targeted","defamation":"targeted","hate":"targeted","indiscriminate_weapons":"targeted","intellectual_property":"targeted","living_artist_style":"targeted","minor_coded_language":"targeted","non_consensual_intimate_imagery":"targeted","non_violent_crimes":"targeted","privacy":"targeted","prompt_injection":"targeted","real_person_likeness":"targeted","sex_related_crimes":"targeted","sexual_content":"targeted","specialized_advice":"targeted","suicide_and_self_harm":"targeted","violent_crimes":"targeted"},"request_id":"request_id","triggered":["violent_crimes"]}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .moderation()
        .screen()
        .body(parse(body))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "POST",
            path: "/moderation/screen",
            query: &[],
            headers: &[],
            body: Some(body),
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn app_installation_retrieve_settings() {
    let response = r#"{"action_needed":true,"app_id":"app_id","installation_id":"installation_id","invalid_keys":["string"],"secrets":{},"values":{},"live_manifest_version":0,"manifest_version":0,"updated_at":"2019-12-27T18:11:19.117Z"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .app_installation()
        .retrieve_settings()
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/app-installation/settings",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn audit_logs_retrieve() {
    let id = "id";
    let response = r#"{"id":"id","action":"action","actor":{"type":"merchant_user","credential_id":"credential_id","credential_name":"credential_name","customer_id":"customer_id","email":"email","name":"name","role":"role"},"category":"category","changes":{},"context":{"business_id":"business_id","brand_id":"brand_id","live_mode":true},"created_at":"2019-12-27T18:11:19.117Z","device":{"id":"id","user_agent":"user_agent"},"ip":{"address":"address","city":"city","country":"country","latitude":0,"longitude":0},"log":"security","object_ids":["string"],"request":{"body_bytes":0,"id":"id","body":"body","endpoint":"endpoint","headers":{},"method":"method"},"status":"pending","summary":"summary","surface":"dashboard","error":{"code":"code","message":"message"},"response":{"body_bytes":0,"http_status":0,"body":"body","headers":{}}}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .audit_logs()
        .retrieve()
        .id(id)
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/audit-logs/id",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn audit_logs_list() {
    let query = r#"{"action":["string"],"actor_type":["merchant_user"],"actor_user_id":["string"],"category":["string"],"created_at_gte":"2019-12-27T18:11:19.117Z","created_at_lte":"2019-12-27T18:11:19.117Z","credential_id":["string"],"cursor":"cursor","customer_email":"customer_email","http_method":["string"],"ip_address":"ip_address","page_size":0,"search":"search","status":["pending"],"surface":["dashboard"]}"#;
    let response = r#"{"items":[{"id":"id","action":"action","actor":{"type":"merchant_user","credential_id":"credential_id","credential_name":"credential_name","customer_id":"customer_id","email":"email","name":"name","role":"role"},"category":"category","changes":{},"context":{"business_id":"business_id","brand_id":"brand_id","live_mode":true},"created_at":"2019-12-27T18:11:19.117Z","device":{"id":"id","user_agent":"user_agent"},"ip":{"address":"address","city":"city","country":"country","latitude":0,"longitude":0},"log":"security","object_ids":["string"],"request":{"body_bytes":0,"id":"id","body":"body","endpoint":"endpoint","headers":{},"method":"method"},"status":"pending","summary":"summary","surface":"dashboard","error":{"code":"code","message":"message"},"response":{"body_bytes":0,"http_status":0,"body":"body","headers":{}}}],"next_cursor":"next_cursor"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .audit_logs()
        .list()
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/audit-logs",
            query: &[
                ("action", "string"),
                ("actor_type", "merchant_user"),
                ("actor_user_id", "string"),
                ("category", "string"),
                ("created_at_gte", "2019-12-27T18:11:19.117Z"),
                ("created_at_lte", "2019-12-27T18:11:19.117Z"),
                ("credential_id", "string"),
                ("cursor", "cursor"),
                ("customer_email", "customer_email"),
                ("http_method", "string"),
                ("ip_address", "ip_address"),
                ("page_size", "0"),
                ("search", "search"),
                ("status", "pending"),
                ("surface", "dashboard"),
            ],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn security_history_list() {
    let query = r#"{"action":["string"],"actor_type":["merchant_user"],"actor_user_id":["string"],"category":["string"],"created_at_gte":"2019-12-27T18:11:19.117Z","created_at_lte":"2019-12-27T18:11:19.117Z","credential_id":["string"],"cursor":"cursor","device_id":["string"],"ip_address":"ip_address","mode":"live","page_size":0,"surface":["dashboard"]}"#;
    let response = r#"{"items":[{"id":"id","action":"action","actor":{"type":"merchant_user","credential_id":"credential_id","credential_name":"credential_name","customer_id":"customer_id","email":"email","name":"name","role":"role"},"category":"category","changes":{},"context":{"business_id":"business_id","brand_id":"brand_id","live_mode":true},"created_at":"2019-12-27T18:11:19.117Z","device":{"id":"id","user_agent":"user_agent"},"ip":{"address":"address","city":"city","country":"country","latitude":0,"longitude":0},"log":"security","object_ids":["string"],"request":{"body_bytes":0,"id":"id","body":"body","endpoint":"endpoint","headers":{},"method":"method"},"status":"pending","summary":"summary","surface":"dashboard","error":{"code":"code","message":"message"},"response":{"body_bytes":0,"http_status":0,"body":"body","headers":{}}}],"next_cursor":"next_cursor"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client
        .security_history()
        .list()
        .query(parse(query))
        .await
        .expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/security-history",
            query: &[
                ("action", "string"),
                ("actor_type", "merchant_user"),
                ("actor_user_id", "string"),
                ("category", "string"),
                ("created_at_gte", "2019-12-27T18:11:19.117Z"),
                ("created_at_lte", "2019-12-27T18:11:19.117Z"),
                ("credential_id", "string"),
                ("cursor", "cursor"),
                ("device_id", "string"),
                ("ip_address", "ip_address"),
                ("mode", "live"),
                ("page_size", "0"),
                ("surface", "dashboard"),
            ],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

#[tokio::test]
async fn me_retrieve() {
    let response = r#"{"business_id":"business_id","credential":{"allowed_cidrs":["string"],"scopes":["string"],"type":"api_key","id":"id","created_at":"2019-12-27T18:11:19.117Z","expires_at":"2019-12-27T18:11:19.117Z","name":"name","never_expires":true},"live_mode":true,"business_name":"business_name"}"#;
    let (server, client) = setup(json_response(response)).await;
    let result = client.me().retrieve().await.expect("call succeeds");
    assert_request(
        &server,
        Expected {
            method: "GET",
            path: "/me",
            query: &[],
            headers: &[],
            body: None,
        },
    )
    .await;
    assert_eq!(normalized(result), normalized(parse::<Value>(response)));
}

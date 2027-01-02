mod common;

use common::setup;
use dodopayments::Error;
use wiremock::ResponseTemplate;

#[tokio::test]
async fn api_error_has_the_code_and_the_message_of_the_response() {
    let not_found = r#"{"code":"NOT_FOUND","message":"No such object"}"#;
    for (body, expected_code, expected_message) in [
        (not_found, Some("NOT_FOUND"), "No such object"),
        (
            r#"{"code":"NOT_FOUND"}"#,
            Some("NOT_FOUND"),
            r#"{"code":"NOT_FOUND"}"#,
        ),
        (
            r#"{"error":"Unauthorized"}"#,
            None,
            r#"{"error":"Unauthorized"}"#,
        ),
        (
            r#"{"code":404,"message":null}"#,
            None,
            r#"{"code":404,"message":null}"#,
        ),
        (r#"["NOT_FOUND"]"#, None, r#"["NOT_FOUND"]"#),
        ("not JSON", None, "not JSON"),
        ("", None, ""),
    ] {
        let response = ResponseTemplate::new(404)
            .insert_header("x-request-id", "req_1")
            .set_body_string(body);
        let (_server, client) = setup(response).await;
        let error = client
            .payments()
            .list()
            .query(serde_json::json!({}))
            .await
            .expect_err("the status is not a success");

        let output = error.to_string();
        assert_eq!(
            output.contains("404 (NOT_FOUND): "),
            expected_code.is_some(),
            "{output}"
        );
        let Error::Api {
            status,
            code,
            message,
            headers,
            body: sent,
            ..
        } = error
        else {
            panic!("{body}: {error:?}");
        };
        assert_eq!(status, 404);
        assert_eq!(code.as_deref(), expected_code, "{body}");
        assert_eq!(message, expected_message);
        assert_eq!(headers["x-request-id"], "req_1");
        assert_eq!(sent, body);
    }
}

#[tokio::test]
async fn response_that_does_not_fit_the_model_is_in_the_error_but_not_in_its_output() {
    let body = r#"{"key":"hidden-value""#;
    let (_server, client) = setup(ResponseTemplate::new(200).set_body_string(body)).await;
    let error = client
        .payments()
        .list()
        .query(serde_json::json!({}))
        .await
        .expect_err("the body does not fit");

    let output = format!("{error} {error:?}");
    assert!(!output.contains("hidden-value"), "{output}");
    let Error::Decode(error) = error else {
        panic!("{error:?}");
    };
    assert_eq!(error.body(), body);
}

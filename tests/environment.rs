use dodopayments::{ClientConfig, Error};

#[test]
fn empty_api_key_in_the_environment_counts_as_not_set() {
    std::env::set_var("DODO_PAYMENTS_API_KEY", "");
    let error = ClientConfig::from_env().expect_err("no key is set");
    assert!(matches!(error, Error::Config(_)), "{error}");

    std::env::set_var("DODO_PAYMENTS_IDENTITY_PROVIDER_ID", "provider");
    // A job of GitHub Actions or Terraform Cloud sets these, and they give a token source.
    for name in [
        "ACTIONS_ID_TOKEN_REQUEST_URL",
        "TFC_WORKLOAD_IDENTITY_TOKEN",
        "TFC_WORKLOAD_IDENTITY_TOKEN_DODO",
    ] {
        std::env::remove_var(name);
    }
    let error = ClientConfig::from_env().expect_err("no token source is found");
    assert!(matches!(error, Error::Config(_)), "{error}");
    let message = error.to_string();
    assert!(
        message.contains("DODO_PAYMENTS_IDENTITY_TOKEN_FILE"),
        "{message}"
    );
    assert!(!message.contains("DODO_PAYMENTS_API_KEY"), "{message}");

    std::env::set_var("DODO_PAYMENTS_IDENTITY_TOKEN_FILE", "token-file");
    let config = ClientConfig::from_env().expect("workload identity is set");
    assert_eq!(config.api_key, None);
    assert!(config.workload_identity.is_some());
}

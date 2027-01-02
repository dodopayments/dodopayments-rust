use dodopayments::{ClientConfig, Error};

#[test]
fn empty_api_key_in_the_environment_counts_as_not_set() {
    std::env::set_var("DODO_PAYMENTS_API_KEY", "");
    let error = ClientConfig::from_env().expect_err("no key is set");
    assert!(matches!(error, Error::Config(_)), "{error}");

    std::env::set_var("DODO_PAYMENTS_IDENTITY_PROVIDER_ID", "provider");
    std::env::set_var("DODO_PAYMENTS_IDENTITY_TOKEN_FILE", "token-file");
    let config = ClientConfig::from_env().expect("workload identity is set");
    assert_eq!(config.api_key, None);
    assert!(config.workload_identity.is_some());
}

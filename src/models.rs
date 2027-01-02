#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AppliedDiscount {
    pub amount: i64,
    pub amount_saved: i64,
    pub code: String,
    pub discount_id: String,
    pub r#type: Box<crate::models::DiscountType>,
    pub cycles: Option<i64>,
}

#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct CheckoutAddon {
    pub addon_id: String,
    pub quantity: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_quantity: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_quantity: Option<i64>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct CheckoutSessionBillingAddress {
    pub country: Box<crate::models::CountryCode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub street: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zipcode: Option<String>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct CheckoutSessionCustomization {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub checkout_variant: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub force_language: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub google_pay_button_style: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_method_layout: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show_inline_discount_input: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show_non_express_payment_methods: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show_on_demand_tag: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show_order_details: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub theme: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub theme_config: Option<Box<crate::models::ThemeConfig>>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct CheckoutSessionFlags {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_currency_selection: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_customer_editing_business_name: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_customer_editing_city: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_customer_editing_country: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_customer_editing_email: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_customer_editing_name: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_customer_editing_state: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_customer_editing_street: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_customer_editing_tax_id: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_customer_editing_zipcode: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_discount_code: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_editing_addons: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_phone_number_collection: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_tax_id: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub always_create_new_customer: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redirect_immediately: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub require_cardholder_name: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub require_phone_number: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub require_tax_id: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub require_terms_acceptance: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub single_page: Option<bool>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct CheckoutSessionRequest {
    pub product_cart: Vec<crate::models::ProductItemReq>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed_payment_method_types: Option<Vec<crate::models::PaymentMethodTypes>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_address: Option<Box<crate::models::CheckoutSessionBillingAddress>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_currency: Option<Box<crate::models::Currency>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cancel_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confirm: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_fields: Option<Vec<crate::models::CustomField>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer: Option<Box<crate::models::CustomerRequest>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_business_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customization: Option<Box<crate::models::CheckoutSessionCustomization>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_codes: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feature_flags: Option<Box<crate::models::CheckoutSessionFlags>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub force_3ds: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mandate_min_amount_inr_paise: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Box<crate::models::Metadata>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minimal_address: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_method_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_collection_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub return_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_expires_in_minutes: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_link: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show_saved_payment_methods: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription_data: Option<Box<crate::models::SubscriptionData>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_id: Option<String>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[non_exhaustive]
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct CheckoutSessionResponse {
    pub session_id: String,
    pub checkout_url: Option<String>,
    pub client_secret: Option<String>,
    pub payment_id: Option<String>,
    pub publishable_key: Option<String>,
}

impl std::fmt::Debug for CheckoutSessionResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CheckoutSessionResponse")
            .field("session_id", &self.session_id)
            .field("checkout_url", &self.checkout_url)
            .field(
                "client_secret",
                &self.client_secret.as_ref().map(|_| "[REDACTED]"),
            )
            .field("payment_id", &self.payment_id)
            .field("publishable_key", &self.publishable_key)
            .finish()
    }
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CheckoutSessionStatus {
    pub id: String,
    pub created_at: String,
    pub expires_at: String,
    pub customer_email: Option<String>,
    pub customer_name: Option<String>,
    pub payment_id: Option<String>,
    pub payment_status: Option<Box<crate::models::IntentStatus>>,
}

#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct CustomField {
    pub field_type: String,
    pub key: String,
    pub label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub placeholder: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DiscountCoverage {
    pub code: String,
    pub covers: String,
}

#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct ProductItemReq {
    pub product_id: String,
    pub quantity: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub addons: Option<Vec<crate::models::CheckoutAddon>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credit_entitlements: Option<Vec<serde_json::Value>>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct SubscriptionData {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on_demand: Option<Box<crate::models::OnDemandSubscription>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trial_period_days: Option<i64>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct ThemeConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dark: Option<Box<crate::models::ThemeModeConfig>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font_primary_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font_secondary_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font_size: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font_weight: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub light: Option<Box<crate::models::ThemeModeConfig>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pay_button_text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub radius: Option<String>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct ThemeModeConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bg_primary: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bg_secondary: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub border_primary: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub border_secondary: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub button_primary: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub button_primary_hover: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub button_secondary: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub button_secondary_hover: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub button_text_primary: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub button_text_secondary: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input_focus_border: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_placeholder: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_primary: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_secondary: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_success: Option<String>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CheckoutSessionPreviewResponse {
    pub billing_country: Box<crate::models::CountryCode>,
    pub currency: Box<crate::models::Currency>,
    pub current_breakup: serde_json::Value,
    pub is_byop: bool,
    pub payment_method_required: bool,
    pub product_cart: Vec<serde_json::Value>,
    pub total_price: i64,
    pub discount_coverage: Option<Vec<crate::models::DiscountCoverage>>,
    pub discount_holds: Option<Vec<serde_json::Value>>,
    pub future_payments: Option<Vec<crate::models::FuturePayment>>,
    pub next_billing_date: Option<String>,
    pub recurring_breakup: Option<serde_json::Value>,
    pub subscriptions: Option<Vec<serde_json::Value>>,
    pub tax_id_business_name: Option<String>,
    pub tax_id_err_msg: Option<String>,
    pub tax_id_format_name: Option<String>,
    pub total_tax: Option<i64>,
    pub trial_amount: Option<i64>,
    pub trial_period_days: Option<i64>,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AcceptedPolicy {
    pub brand_id: String,
    pub terms_of_service: String,
    pub privacy_policy: Option<String>,
    pub refund_policy: Option<String>,
}

#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct AttachExistingCustomer {
    pub customer_id: String,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct BillingAddress {
    pub country: Box<crate::models::CountryCode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub street: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zipcode: Option<String>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum ChargeType {
    #[serde(rename = "new")]
    New,
    #[serde(rename = "renewal")]
    Renewal,
    #[serde(rename = "plan_change")]
    PlanChange,
    #[serde(rename = "on_demand")]
    OnDemand,
    #[serde(other)]
    Unknown,
}

#[non_exhaustive]
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct CreateNewCustomer {
    pub email: String,
    pub name: String,
    pub create_new_customer: Option<bool>,
    pub phone_number: Option<String>,
    pub preferred_locale: Option<Box<crate::models::Locale>>,
}

impl std::fmt::Debug for CreateNewCustomer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CreateNewCustomer")
            .field("email", &self.email)
            .field("name", &self.name)
            .field("create_new_customer", &self.create_new_customer)
            .field(
                "phone_number",
                &self.phone_number.as_ref().map(|_| "[REDACTED]"),
            )
            .field("preferred_locale", &self.preferred_locale)
            .finish()
    }
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CustomFieldResponse {
    pub key: String,
    pub value: String,
}

#[non_exhaustive]
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct CustomerLimitedDetails {
    pub customer_id: String,
    pub email: String,
    pub name: String,
    pub metadata: Option<Box<crate::models::Metadata>>,
    pub phone_number: Option<String>,
}

impl std::fmt::Debug for CustomerLimitedDetails {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CustomerLimitedDetails")
            .field("customer_id", &self.customer_id)
            .field("email", &self.email)
            .field("name", &self.name)
            .field("metadata", &self.metadata)
            .field(
                "phone_number",
                &self.phone_number.as_ref().map(|_| "[REDACTED]"),
            )
            .finish()
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum CustomerRequest {
    AttachExistingCustomer(Box<crate::models::AttachExistingCustomer>),
    NewCustomer(Box<crate::models::NewCustomer>),
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum IntentStatus {
    #[serde(rename = "succeeded")]
    Succeeded,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "cancelled")]
    Cancelled,
    #[serde(rename = "processing")]
    Processing,
    #[serde(rename = "requires_customer_action")]
    RequiresCustomerAction,
    #[serde(rename = "requires_merchant_action")]
    RequiresMerchantAction,
    #[serde(rename = "requires_payment_method")]
    RequiresPaymentMethod,
    #[serde(rename = "requires_confirmation")]
    RequiresConfirmation,
    #[serde(rename = "requires_capture")]
    RequiresCapture,
    #[serde(rename = "partially_captured")]
    PartiallyCaptured,
    #[serde(rename = "partially_captured_and_capturable")]
    PartiallyCapturedAndCapturable,
    #[serde(other)]
    Unknown,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ManualRetry {
    pub invoice_id: String,
    pub is_manual_retry: bool,
    pub payment_id: String,
    pub retry_attempt: i64,
    pub sends_allowed: i64,
    pub sends_used: i64,
    pub retry_available_at: Option<String>,
    pub status: Option<Box<crate::models::IntentStatus>>,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ManualRetryState {
    pub can_retry: bool,
    pub sends_allowed: i64,
    pub sends_used: i64,
    pub automatic_retry_number: Option<i64>,
    pub automatic_retry_total: Option<i64>,
    pub next_automatic_retry_at: Option<String>,
    pub reason: Option<String>,
    pub retry_available_at: Option<String>,
}

#[derive(Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct NewCustomer {
    pub email: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

impl std::fmt::Debug for NewCustomer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NewCustomer")
            .field("email", &self.email)
            .field("name", &self.name)
            .field(
                "phone_number",
                &self.phone_number.as_ref().map(|_| "[REDACTED]"),
            )
            .finish()
    }
}

#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct OneTimeProductCartItem {
    pub product_id: String,
    pub quantity: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub addons: Option<Vec<crate::models::AttachAddon>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<i64>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Payment {
    pub accepted_policies: Vec<crate::models::AcceptedPolicy>,
    pub billing: Box<crate::models::BillingAddress>,
    pub brand_id: String,
    pub business_id: String,
    pub created_at: String,
    pub currency: Box<crate::models::Currency>,
    pub customer: Box<crate::models::CustomerLimitedDetails>,
    pub digital_products_delivered: bool,
    pub disputes: Vec<crate::models::Dispute>,
    pub includes_usage: bool,
    pub is_multi_subscription: bool,
    pub is_update_payment_method: bool,
    pub metadata: Box<crate::models::Metadata>,
    pub payment_id: String,
    pub payment_provider: String,
    pub refunds: Vec<crate::models::RefundListItem>,
    pub retry_attempt: i64,
    pub service_periods: Vec<crate::models::SubscriptionServicePeriod>,
    pub settlement_amount: i64,
    pub settlement_currency: Box<crate::models::Currency>,
    pub subscription_ids: Vec<String>,
    pub terms_accepted: bool,
    pub total_amount: i64,
    pub card_exp_month: Option<String>,
    pub card_exp_year: Option<String>,
    pub card_holder_name: Option<String>,
    pub card_issuing_country: Option<Box<crate::models::CountryCode>>,
    pub card_last_four: Option<String>,
    pub card_network: Option<String>,
    pub card_type: Option<String>,
    pub charge_type: Option<Box<crate::models::ChargeType>>,
    pub checkout_session_id: Option<String>,
    pub custom_field_responses: Option<Vec<crate::models::CustomFieldResponse>>,
    pub discount_id: Option<String>,
    pub discounts: Option<Vec<crate::models::DiscountDetail>>,
    pub error_code: Option<String>,
    pub error_message: Option<String>,
    pub invoice_id: Option<String>,
    pub invoice_url: Option<String>,
    pub payment_link: Option<String>,
    pub payment_method: Option<String>,
    pub payment_method_id: Option<String>,
    pub payment_method_type: Option<String>,
    pub product_cart: Option<Vec<serde_json::Value>>,
    pub refund_status: Option<Box<crate::models::PaymentRefundStatus>>,
    pub settlement_fee: Option<i64>,
    pub settlement_tax: Option<i64>,
    pub status: Option<Box<crate::models::IntentStatus>>,
    pub subscription_id: Option<String>,
    pub tax: Option<i64>,
    pub terms_accepted_at: Option<String>,
    pub three_ds_flow: Option<Box<crate::models::ThreeDSFlow>>,
    pub three_ds_status: Option<Box<crate::models::ThreeDSStatus>>,
    pub three_ds_version: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum PaymentMethodTypes {
    #[serde(rename = "ach")]
    ACH,
    #[serde(rename = "affirm")]
    Affirm,
    #[serde(rename = "afterpay_clearpay")]
    AfterpayClearpay,
    #[serde(rename = "alfamart")]
    Alfamart,
    #[serde(rename = "ali_pay")]
    AliPay,
    #[serde(rename = "ali_pay_hk")]
    AliPayHk,
    #[serde(rename = "alma")]
    Alma,
    #[serde(rename = "amazon_pay")]
    AmazonPay,
    #[serde(rename = "apple_pay")]
    ApplePay,
    #[serde(rename = "atome")]
    Atome,
    #[serde(rename = "bacs")]
    Bacs,
    #[serde(rename = "bancontact_card")]
    BancontactCard,
    #[serde(rename = "becs")]
    Becs,
    #[serde(rename = "benefit")]
    Benefit,
    #[serde(rename = "bizum")]
    Bizum,
    #[serde(rename = "blik")]
    Blik,
    #[serde(rename = "boleto")]
    Boleto,
    #[serde(rename = "bca_bank_transfer")]
    BcaBankTransfer,
    #[serde(rename = "bni_va")]
    BniVa,
    #[serde(rename = "bri_va")]
    BriVa,
    #[serde(rename = "card_redirect")]
    CardRedirect,
    #[serde(rename = "cimb_va")]
    CimbVa,
    #[serde(rename = "classic")]
    Classic,
    #[serde(rename = "credit")]
    Credit,
    #[serde(rename = "crypto_currency")]
    CryptoCurrency,
    #[serde(rename = "cashapp")]
    Cashapp,
    #[serde(rename = "dana")]
    Dana,
    #[serde(rename = "danamon_va")]
    DanamonVa,
    #[serde(rename = "debit")]
    Debit,
    #[serde(rename = "duit_now")]
    DuitNow,
    #[serde(rename = "efecty")]
    Efecty,
    #[serde(rename = "eft")]
    Eft,
    #[serde(rename = "eps")]
    Eps,
    #[serde(rename = "fps")]
    Fps,
    #[serde(rename = "evoucher")]
    Evoucher,
    #[serde(rename = "giropay")]
    Giropay,
    #[serde(rename = "givex")]
    Givex,
    #[serde(rename = "google_pay")]
    GooglePay,
    #[serde(rename = "go_pay")]
    GoPay,
    #[serde(rename = "gcash")]
    Gcash,
    #[serde(rename = "ideal")]
    Ideal,
    #[serde(rename = "interac")]
    Interac,
    #[serde(rename = "indomaret")]
    Indomaret,
    #[serde(rename = "klarna")]
    Klarna,
    #[serde(rename = "kakao_pay")]
    KakaoPay,
    #[serde(rename = "local_bank_redirect")]
    LocalBankRedirect,
    #[serde(rename = "mandiri_va")]
    MandiriVa,
    #[serde(rename = "knet")]
    Knet,
    #[serde(rename = "mb_way")]
    MBWay,
    #[serde(rename = "mobile_pay")]
    MobilePay,
    #[serde(rename = "momo")]
    Momo,
    #[serde(rename = "momo_atm")]
    MomoAtm,
    #[serde(rename = "multibanco")]
    Multibanco,
    #[serde(rename = "online_banking_thailand")]
    OnlineBankingThailand,
    #[serde(rename = "online_banking_czech_republic")]
    OnlineBankingCzechRepublic,
    #[serde(rename = "online_banking_finland")]
    OnlineBankingFinland,
    #[serde(rename = "online_banking_fpx")]
    OnlineBankingFpx,
    #[serde(rename = "online_banking_poland")]
    OnlineBankingPoland,
    #[serde(rename = "online_banking_slovakia")]
    OnlineBankingSlovakia,
    #[serde(rename = "oxxo")]
    Oxxo,
    #[serde(rename = "pago_efectivo")]
    PagoEfectivo,
    #[serde(rename = "permata_bank_transfer")]
    PermataBankTransfer,
    #[serde(rename = "open_banking_uk")]
    OpenBankingUk,
    #[serde(rename = "pay_bright")]
    PayBright,
    #[serde(rename = "paypal")]
    Paypal,
    #[serde(rename = "paze")]
    Paze,
    #[serde(rename = "pix")]
    Pix,
    #[serde(rename = "pay_safe_card")]
    PaySafeCard,
    #[serde(rename = "przelewy24")]
    Przelewy24,
    #[serde(rename = "prompt_pay")]
    PromptPay,
    #[serde(rename = "pse")]
    Pse,
    #[serde(rename = "red_compra")]
    RedCompra,
    #[serde(rename = "red_pagos")]
    RedPagos,
    #[serde(rename = "samsung_pay")]
    SamsungPay,
    #[serde(rename = "sepa")]
    Sepa,
    #[serde(rename = "sepa_bank_transfer")]
    SepaBankTransfer,
    #[serde(rename = "sofort")]
    Sofort,
    #[serde(rename = "swish")]
    Swish,
    #[serde(rename = "touch_n_go")]
    TouchNGo,
    #[serde(rename = "trustly")]
    Trustly,
    #[serde(rename = "twint")]
    Twint,
    #[serde(rename = "upi_collect")]
    UpiCollect,
    #[serde(rename = "upi_intent")]
    UpiIntent,
    #[serde(rename = "vipps")]
    Vipps,
    #[serde(rename = "viet_qr")]
    VietQr,
    #[serde(rename = "venmo")]
    Venmo,
    #[serde(rename = "walley")]
    Walley,
    #[serde(rename = "we_chat_pay")]
    WeChatPay,
    #[serde(rename = "seven_eleven")]
    SevenEleven,
    #[serde(rename = "lawson")]
    Lawson,
    #[serde(rename = "mini_stop")]
    MiniStop,
    #[serde(rename = "family_mart")]
    FamilyMart,
    #[serde(rename = "seicomart")]
    Seicomart,
    #[serde(rename = "pay_easy")]
    PayEasy,
    #[serde(rename = "local_bank_transfer")]
    LocalBankTransfer,
    #[serde(rename = "mifinity")]
    Mifinity,
    #[serde(rename = "open_banking_pis")]
    OpenBankingPis,
    #[serde(rename = "direct_carrier_billing")]
    DirectCarrierBilling,
    #[serde(rename = "instant_bank_transfer")]
    InstantBankTransfer,
    #[serde(rename = "billie")]
    Billie,
    #[serde(rename = "zip")]
    Zip,
    #[serde(rename = "revolut_pay")]
    RevolutPay,
    #[serde(rename = "naver_pay")]
    NaverPay,
    #[serde(rename = "payco")]
    Payco,
    #[serde(rename = "satispay")]
    Satispay,
    #[serde(rename = "splitit")]
    Splitit,
    #[serde(rename = "stripe_link")]
    StripeLink,
    #[serde(rename = "rabbit_line_pay")]
    RabbitLinePay,
    #[serde(rename = "payu")]
    Payu,
    #[serde(rename = "mybank")]
    Mybank,
    #[serde(rename = "skrill")]
    Skrill,
    #[serde(rename = "spei")]
    Spei,
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum PaymentRefundStatus {
    #[serde(rename = "partial")]
    Partial,
    #[serde(rename = "full")]
    Full,
    #[serde(other)]
    Unknown,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct RefundListItem {
    pub business_id: String,
    pub created_at: String,
    pub is_partial: bool,
    pub is_refunded_by_ethoca: bool,
    pub payment_id: String,
    pub refund_id: String,
    pub status: Box<crate::models::RefundStatus>,
    pub amount: Option<i64>,
    pub currency: Option<Box<crate::models::Currency>>,
    pub network_reference: Option<String>,
    pub network_reference_type: Option<Box<crate::models::RefundNetworkReferenceType>>,
    pub network_reference_updated_at: Option<String>,
    pub reason: Option<String>,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SubscriptionServicePeriod {
    pub ends_at: String,
    pub proration_factor: String,
    pub starts_at: String,
    pub subscription_id: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum ThreeDSFlow {
    #[serde(rename = "challenge")]
    Challenge,
    #[serde(rename = "frictionless")]
    Frictionless,
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum ThreeDSStatus {
    #[serde(rename = "authenticated")]
    Authenticated,
    #[serde(rename = "attempt_acknowledged")]
    AttemptAcknowledged,
    #[serde(rename = "exempted")]
    Exempted,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "not_supported")]
    NotSupported,
    #[serde(rename = "processing_error")]
    ProcessingError,
    #[serde(other)]
    Unknown,
}

#[non_exhaustive]
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct PaymentCreateResponse {
    pub client_secret: String,
    pub customer: Box<crate::models::CustomerLimitedDetails>,
    pub metadata: Box<crate::models::Metadata>,
    pub payment_id: String,
    pub total_amount: i64,
    pub discount_id: Option<String>,
    pub discount_ids: Option<Vec<String>>,
    pub expires_on: Option<String>,
    pub payment_link: Option<String>,
    pub product_cart: Option<Vec<crate::models::OneTimeProductCartItem>>,
}

impl std::fmt::Debug for PaymentCreateResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PaymentCreateResponse")
            .field("client_secret", &"[REDACTED]")
            .field("customer", &self.customer)
            .field("metadata", &self.metadata)
            .field("payment_id", &self.payment_id)
            .field("total_amount", &self.total_amount)
            .field("discount_id", &self.discount_id)
            .field("discount_ids", &self.discount_ids)
            .field("expires_on", &self.expires_on)
            .field("payment_link", &self.payment_link)
            .field("product_cart", &self.product_cart)
            .finish()
    }
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PaymentListResponse {
    pub billing_country: Box<crate::models::CountryCode>,
    pub brand_id: String,
    pub created_at: String,
    pub currency: Box<crate::models::Currency>,
    pub customer: Box<crate::models::CustomerLimitedDetails>,
    pub digital_products_delivered: bool,
    pub has_license_key: bool,
    pub includes_usage: bool,
    pub is_multi_subscription: bool,
    pub metadata: Box<crate::models::Metadata>,
    pub payment_id: String,
    pub payment_provider: String,
    pub retry_attempt: i64,
    pub service_periods: Vec<crate::models::SubscriptionServicePeriod>,
    pub subscription_ids: Vec<String>,
    pub total_amount: i64,
    pub card_exp_month: Option<String>,
    pub card_exp_year: Option<String>,
    pub card_last_four: Option<String>,
    pub card_network: Option<String>,
    pub card_type: Option<String>,
    pub charge_type: Option<Box<crate::models::ChargeType>>,
    pub checkout_session_id: Option<String>,
    pub dispute_status: Option<Box<crate::models::DisputeStatus>>,
    pub invoice_id: Option<String>,
    pub invoice_url: Option<String>,
    pub payment_method: Option<String>,
    pub payment_method_type: Option<String>,
    pub refund_status: Option<Box<crate::models::PaymentRefundStatus>>,
    pub status: Option<Box<crate::models::IntentStatus>>,
    pub subscription_id: Option<String>,
    pub three_ds_flow: Option<Box<crate::models::ThreeDSFlow>>,
    pub three_ds_status: Option<Box<crate::models::ThreeDSStatus>>,
    pub three_ds_version: Option<String>,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PaymentRetrieveLineItemsResponse {
    pub currency: Box<crate::models::Currency>,
    pub items: Vec<serde_json::Value>,
    pub partial_refund_allowed: bool,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AddonCartResponseItem {
    pub addon_id: String,
    pub quantity: i64,
}

#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct AttachAddon {
    pub addon_id: String,
    pub quantity: i64,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum CancellationFeedback {
    #[serde(rename = "too_expensive")]
    TooExpensive,
    #[serde(rename = "missing_features")]
    MissingFeatures,
    #[serde(rename = "switched_service")]
    SwitchedService,
    #[serde(rename = "unused")]
    Unused,
    #[serde(rename = "customer_service")]
    CustomerService,
    #[serde(rename = "low_quality")]
    LowQuality,
    #[serde(rename = "too_complex")]
    TooComplex,
    #[serde(rename = "other")]
    Other,
    #[serde(other)]
    Unknown,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreditEntitlementCartResponse {
    pub auto_top_up: Box<crate::models::AutoTopUpResponse>,
    pub credit_entitlement_id: String,
    pub credit_entitlement_name: String,
    pub credits_amount: String,
    pub expires_at_renewal: bool,
    pub overage_balance: String,
    pub overage_behavior: Box<crate::models::CbbOverageBehavior>,
    pub overage_enabled: bool,
    pub product_id: String,
    pub remaining_balance: String,
    pub rollover_enabled: bool,
    pub unit: String,
    pub auto_top_up_paused: Option<bool>,
    pub auto_top_up_refills_this_period: Option<i64>,
    pub expires_after_days: Option<i64>,
    pub low_balance_threshold_percent: Option<i64>,
    pub max_rollover_count: Option<i64>,
    pub overage_limit: Option<String>,
    pub rollover_percentage: Option<i64>,
    pub rollover_timeframe_count: Option<i64>,
    pub rollover_timeframe_interval: Option<Box<crate::models::TimeInterval>>,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct FuturePayment {
    pub amount: i64,
    pub starts_at: String,
    pub tax: i64,
    pub cycles: Option<i64>,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct MeterCartResponseItem {
    pub currency: Box<crate::models::Currency>,
    pub free_threshold: i64,
    pub measurement_unit: String,
    pub meter_id: String,
    pub name: String,
    pub description: Option<String>,
    pub price_per_unit: Option<String>,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct MeterCreditEntitlementCartResponse {
    pub credit_entitlement_id: String,
    pub meter_id: String,
    pub meter_name: String,
    pub meter_units_per_credit: String,
    pub product_id: String,
}

#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct OnDemandSubscription {
    pub mandate_only: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub adaptive_currency_fees_inclusive: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_currency: Option<Box<crate::models::Currency>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_price: Option<i64>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ScheduledPlanChange {
    pub id: String,
    pub addons: Vec<serde_json::Value>,
    pub created_at: String,
    pub effective_at: String,
    pub payment_frequency_count: i64,
    pub payment_frequency_interval: Box<crate::models::TimeInterval>,
    pub product_id: String,
    pub quantity: i64,
    pub recurring_pre_tax_amount: i64,
    pub tax_inclusive: bool,
    pub product_description: Option<String>,
    pub product_name: Option<String>,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Subscription {
    pub addons: Vec<crate::models::AddonCartResponseItem>,
    pub billing: Box<crate::models::BillingAddress>,
    pub billing_mode: String,
    pub brand_id: String,
    pub cancel_at_next_billing_date: bool,
    pub created_at: String,
    pub credit_entitlement_cart: Vec<crate::models::CreditEntitlementCartResponse>,
    pub currency: Box<crate::models::Currency>,
    pub customer: Box<crate::models::CustomerLimitedDetails>,
    pub has_payment_method: bool,
    pub metadata: Box<crate::models::Metadata>,
    pub meter_credit_entitlement_cart: Vec<crate::models::MeterCreditEntitlementCartResponse>,
    pub meters: Vec<crate::models::MeterCartResponseItem>,
    pub next_billing_date: String,
    pub on_demand: bool,
    pub pause_at_next_billing_date: bool,
    pub payment_frequency_count: i64,
    pub payment_frequency_interval: Box<crate::models::TimeInterval>,
    pub previous_billing_date: String,
    pub product_id: String,
    pub quantity: i64,
    pub recurring_pre_tax_amount: i64,
    pub status: Box<crate::models::SubscriptionStatus>,
    pub subscription_id: String,
    pub subscription_period_count: i64,
    pub subscription_period_interval: Box<crate::models::TimeInterval>,
    pub tax_inclusive: bool,
    pub trial_period_days: i64,
    pub trial_type: Box<crate::models::TrialType>,
    pub cancellation_comment: Option<String>,
    pub cancellation_feedback: Option<Box<crate::models::CancellationFeedback>>,
    pub cancelled_at: Option<String>,
    pub cancelled_by: Option<Box<crate::models::SubscriptionCancelledBy>>,
    pub collection_method: Option<Box<crate::models::CollectionMethod>>,
    pub custom_field_responses: Option<Vec<crate::models::CustomFieldResponse>>,
    pub customer_business_name: Option<String>,
    pub discount_cycles_remaining: Option<i64>,
    pub discount_id: Option<String>,
    pub discounts: Option<Vec<crate::models::DiscountDetail>>,
    pub expires_at: Option<String>,
    pub paused_at: Option<String>,
    pub payment_method_id: Option<String>,
    pub payment_terms_days: Option<i64>,
    pub resumes_at: Option<String>,
    pub scheduled_change: Option<Box<crate::models::ScheduledPlanChange>>,
    pub tax_id: Option<String>,
    pub trial_amount: Option<i64>,
    pub trial_end: Option<String>,
    pub trial_start: Option<String>,
    pub usage_threshold_amount: Option<i64>,
    pub usage_threshold_failure_action: Option<Box<crate::models::UsageThresholdFailureAction>>,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SubscriptionCancelledBy {
    pub actor_type: String,
    pub email: Option<String>,
    pub name: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum SubscriptionStatus {
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "active")]
    Active,
    #[serde(rename = "on_hold")]
    OnHold,
    #[serde(rename = "paused")]
    Paused,
    #[serde(rename = "cancelled")]
    Cancelled,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "expired")]
    Expired,
    #[serde(rename = "past_due")]
    PastDue,
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum TimeInterval {
    Day,
    Week,
    Month,
    Year,
    #[default]
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum TrialType {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "free")]
    Free,
    #[serde(rename = "paid")]
    Paid,
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct UpdateSubscriptionPlanReq {
    pub product_id: String,
    pub proration_billing_mode: String,
    pub quantity: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub adaptive_currency_fees_inclusive: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub addons: Option<Vec<crate::models::AttachAddon>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cancel_older_payment_link: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cancel_scheduled_change_plan: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub collect_via_payment_link: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credit: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_codes: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effective_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invoice: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Box<crate::models::Metadata>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on_payment_failure: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub return_url: Option<String>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum UsageThresholdFailureAction {
    #[serde(rename = "hold")]
    Hold,
    #[serde(rename = "continue")]
    Continue,
    #[serde(other)]
    Unknown,
}

#[non_exhaustive]
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct SubscriptionCreateResponse {
    pub addons: Vec<crate::models::AddonCartResponseItem>,
    pub customer: Box<crate::models::CustomerLimitedDetails>,
    pub metadata: Box<crate::models::Metadata>,
    pub payment_id: String,
    pub payment_method_required: bool,
    pub recurring_pre_tax_amount: i64,
    pub subscription_id: String,
    pub client_secret: Option<String>,
    pub discount_id: Option<String>,
    pub discount_ids: Option<Vec<String>>,
    pub expires_on: Option<String>,
    pub one_time_product_cart: Option<Vec<serde_json::Value>>,
    pub payment_link: Option<String>,
    pub trial_amount: Option<i64>,
}

impl std::fmt::Debug for SubscriptionCreateResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SubscriptionCreateResponse")
            .field("addons", &self.addons)
            .field("customer", &self.customer)
            .field("metadata", &self.metadata)
            .field("payment_id", &self.payment_id)
            .field("payment_method_required", &self.payment_method_required)
            .field("recurring_pre_tax_amount", &self.recurring_pre_tax_amount)
            .field("subscription_id", &self.subscription_id)
            .field(
                "client_secret",
                &self.client_secret.as_ref().map(|_| "[REDACTED]"),
            )
            .field("discount_id", &self.discount_id)
            .field("discount_ids", &self.discount_ids)
            .field("expires_on", &self.expires_on)
            .field("one_time_product_cart", &self.one_time_product_cart)
            .field("payment_link", &self.payment_link)
            .field("trial_amount", &self.trial_amount)
            .finish()
    }
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SubscriptionListResponse {
    pub billing: Box<crate::models::BillingAddress>,
    pub billing_mode: String,
    pub cancel_at_next_billing_date: bool,
    pub created_at: String,
    pub currency: Box<crate::models::Currency>,
    pub customer: Box<crate::models::CustomerLimitedDetails>,
    pub discounts: Vec<serde_json::Value>,
    pub has_payment_method: bool,
    pub metadata: Box<crate::models::Metadata>,
    pub next_billing_date: String,
    pub on_demand: bool,
    pub pause_at_next_billing_date: bool,
    pub payment_frequency_count: i64,
    pub payment_frequency_interval: Box<crate::models::TimeInterval>,
    pub previous_billing_date: String,
    pub product_id: String,
    pub quantity: i64,
    pub recurring_pre_tax_amount: i64,
    pub status: Box<crate::models::SubscriptionStatus>,
    pub subscription_id: String,
    pub subscription_period_count: i64,
    pub subscription_period_interval: Box<crate::models::TimeInterval>,
    pub tax_inclusive: bool,
    pub trial_period_days: i64,
    pub trial_type: Box<crate::models::TrialType>,
    pub cancelled_at: Option<String>,
    pub cancelled_by: Option<Box<crate::models::SubscriptionCancelledBy>>,
    pub collection_method: Option<Box<crate::models::CollectionMethod>>,
    pub customer_business_name: Option<String>,
    pub discount_cycles_remaining: Option<i64>,
    pub discount_id: Option<String>,
    pub paused_at: Option<String>,
    pub payment_method_id: Option<String>,
    pub payment_terms_days: Option<i64>,
    pub product_name: Option<String>,
    pub resumes_at: Option<String>,
    pub scheduled_change: Option<Box<crate::models::ScheduledPlanChange>>,
    pub tax_id: Option<String>,
    pub trial_amount: Option<i64>,
    pub trial_end: Option<String>,
    pub trial_start: Option<String>,
    pub usage_threshold_amount: Option<i64>,
    pub usage_threshold_failure_action: Option<Box<crate::models::UsageThresholdFailureAction>>,
}

#[non_exhaustive]
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct SubscriptionChangePlanResponse {
    pub client_secret: Option<String>,
    pub expires_on: Option<String>,
    pub invoice_id: Option<String>,
    pub payment_id: Option<String>,
    pub payment_link: Option<String>,
    pub refund_id: Option<String>,
}

impl std::fmt::Debug for SubscriptionChangePlanResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SubscriptionChangePlanResponse")
            .field(
                "client_secret",
                &self.client_secret.as_ref().map(|_| "[REDACTED]"),
            )
            .field("expires_on", &self.expires_on)
            .field("invoice_id", &self.invoice_id)
            .field("payment_id", &self.payment_id)
            .field("payment_link", &self.payment_link)
            .field("refund_id", &self.refund_id)
            .finish()
    }
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SubscriptionChargeResponse {
    pub payment_id: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SubscriptionPreviewChangePlanResponse {
    pub immediate_charge: serde_json::Value,
    pub new_plan: Box<crate::models::Subscription>,
    pub future_payments: Option<Vec<crate::models::FuturePayment>>,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SubscriptionRetrieveCreditUsageResponse {
    pub items: Vec<serde_json::Value>,
    pub subscription_id: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SubscriptionRetrieveUsageHistoryResponse {
    pub end_date: String,
    pub meters: Vec<serde_json::Value>,
    pub start_date: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SubscriptionStartTrialResponse {
    pub invoice_id: String,
    pub subscription_id: String,
    pub trial_ends_at: String,
}

#[non_exhaustive]
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct SubscriptionUpdatePaymentMethodResponse {
    pub client_secret: Option<String>,
    pub expires_on: Option<String>,
    pub payment_id: Option<String>,
    pub payment_link: Option<String>,
}

impl std::fmt::Debug for SubscriptionUpdatePaymentMethodResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SubscriptionUpdatePaymentMethodResponse")
            .field(
                "client_secret",
                &self.client_secret.as_ref().map(|_| "[REDACTED]"),
            )
            .field("expires_on", &self.expires_on)
            .field("payment_id", &self.payment_id)
            .field("payment_link", &self.payment_link)
            .finish()
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum CollectionMethod {
    #[serde(rename = "auto_charge")]
    AutoCharge,
    #[serde(rename = "manual")]
    Manual,
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum DunningState {
    #[serde(rename = "not_started")]
    NotStarted,
    #[serde(rename = "active")]
    Active,
    #[serde(rename = "paused")]
    Paused,
    #[serde(rename = "exhausted")]
    Exhausted,
    #[serde(other)]
    Unknown,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Invoice {
    pub allowed_actions: Vec<String>,
    pub amount_due: i64,
    pub amount_paid: i64,
    pub amount_refunded: i64,
    pub billing_mode: String,
    pub business_id: String,
    pub created_at: String,
    pub credits: i64,
    pub currency: Box<crate::models::Currency>,
    pub customer: serde_json::Value,
    pub discount_ids: Vec<String>,
    pub editable_fields: Vec<String>,
    pub frequency: serde_json::Value,
    pub invoice_id: String,
    pub metadata: serde_json::Value,
    pub refund_ids: Vec<String>,
    pub retry_count: i64,
    pub review_required: bool,
    pub row_version: i64,
    pub status: Box<crate::models::InvoiceStatus>,
    pub subscription_ids: Vec<String>,
    pub tags: Vec<String>,
    pub tax: i64,
    pub total_amount: i64,
    pub collection_method: Option<Box<crate::models::CollectionMethod>>,
    pub due_at: Option<String>,
    pub dunning_state: Option<Box<crate::models::DunningState>>,
    pub finalized_at: Option<String>,
    pub hosted_url: Option<String>,
    pub lines: Option<Vec<crate::models::InvoiceLine>>,
    pub memo: Option<String>,
    pub next_reminder_at: Option<String>,
    pub next_retry_at: Option<String>,
    pub payment_method_id: Option<String>,
    pub payment_terms_days: Option<i64>,
    pub payments: Option<Vec<serde_json::Value>>,
    pub pdf_url: Option<String>,
    pub reminder_settings: Option<serde_json::Value>,
    pub review_deadline: Option<String>,
    pub sent_at: Option<String>,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct InvoiceEvent {
    pub actor: String,
    pub created_at: String,
    pub event_id: String,
    pub event_type: String,
    pub payload: serde_json::Value,
    pub row_version: i64,
    pub actor_email: Option<String>,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct InvoiceLine {
    pub amount: i64,
    pub kind: String,
    pub quantity: i64,
    pub tax: i64,
    pub tax_inclusive: bool,
    pub unit_amount: i64,
    pub addon_id: Option<String>,
    pub description: Option<String>,
    pub name: Option<String>,
    pub period_end: Option<String>,
    pub period_start: Option<String>,
    pub pricing_caption: Option<String>,
    pub pricing_model: Option<Box<crate::models::AddonPricingModel>>,
    pub product_id: Option<String>,
    pub subscription_id: Option<String>,
    pub tax_rate: Option<i64>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum InvoiceStatus {
    #[serde(rename = "open")]
    Open,
    #[serde(rename = "paid")]
    Paid,
    #[serde(rename = "void")]
    Void,
    #[serde(rename = "draft")]
    Draft,
    #[serde(rename = "past_due")]
    PastDue,
    #[serde(rename = "uncollectable")]
    Uncollectable,
    #[serde(other)]
    Unknown,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct InvoiceCreateHostedLinkResponse {
    pub expires_at: String,
    pub hosted_url: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct InvoiceListEventsResponse {
    pub items: Vec<crate::models::InvoiceEvent>,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LicenseActivateResponse {
    pub id: String,
    pub business_id: String,
    pub created_at: String,
    pub customer: Box<crate::models::CustomerLimitedDetails>,
    pub license_key_id: String,
    pub name: String,
    pub product: serde_json::Value,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LicenseValidateResponse {
    pub valid: bool,
}

#[non_exhaustive]
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct LicenseKey {
    pub id: String,
    pub brand_id: String,
    pub business_id: String,
    pub created_at: String,
    pub customer_id: String,
    pub instances_count: i64,
    pub key: String,
    pub product_id: String,
    pub source: String,
    pub status: Box<crate::models::LicenseKeyStatus>,
    pub activations_limit: Option<i64>,
    pub expires_at: Option<String>,
    pub external_license_id: Option<String>,
    pub payment_id: Option<String>,
    pub subscription_id: Option<String>,
}

impl std::fmt::Debug for LicenseKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LicenseKey")
            .field("id", &self.id)
            .field("brand_id", &self.brand_id)
            .field("business_id", &self.business_id)
            .field("created_at", &self.created_at)
            .field("customer_id", &self.customer_id)
            .field("instances_count", &self.instances_count)
            .field("key", &"[REDACTED]")
            .field("product_id", &self.product_id)
            .field("source", &self.source)
            .field("status", &self.status)
            .field("activations_limit", &self.activations_limit)
            .field("expires_at", &self.expires_at)
            .field("external_license_id", &self.external_license_id)
            .field("payment_id", &self.payment_id)
            .field("subscription_id", &self.subscription_id)
            .finish()
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum LicenseKeyStatus {
    #[serde(rename = "active")]
    Active,
    #[serde(rename = "expired")]
    Expired,
    #[serde(rename = "disabled")]
    Disabled,
    #[serde(other)]
    Unknown,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LicenseKeyInstance {
    pub id: String,
    pub business_id: String,
    pub created_at: String,
    pub license_key_id: String,
    pub name: String,
}

#[non_exhaustive]
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Customer {
    pub business_id: String,
    pub created_at: String,
    pub customer_id: String,
    pub email: String,
    pub name: String,
    pub blocked_at: Option<String>,
    pub blocklist_entry_id: Option<String>,
    pub metadata: Option<Box<crate::models::Metadata>>,
    pub phone_number: Option<String>,
    pub preferred_locale: Option<Box<crate::models::Locale>>,
}

impl std::fmt::Debug for Customer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Customer")
            .field("business_id", &self.business_id)
            .field("created_at", &self.created_at)
            .field("customer_id", &self.customer_id)
            .field("email", &self.email)
            .field("name", &self.name)
            .field("blocked_at", &self.blocked_at)
            .field("blocklist_entry_id", &self.blocklist_entry_id)
            .field("metadata", &self.metadata)
            .field(
                "phone_number",
                &self.phone_number.as_ref().map(|_| "[REDACTED]"),
            )
            .field("preferred_locale", &self.preferred_locale)
            .finish()
    }
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CustomerPortalSession {
    pub link: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CustomerListCreditEntitlementsResponse {
    pub items: Vec<serde_json::Value>,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CustomerListEntitlementsResponse {
    pub items: Vec<serde_json::Value>,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CustomerRetrievePaymentMethodsResponse {
    pub items: Vec<serde_json::Value>,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CustomerWallet {
    pub balance: i64,
    pub created_at: String,
    pub currency: Box<crate::models::Currency>,
    pub customer_id: String,
    pub updated_at: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct WalletListResponse {
    pub items: Vec<crate::models::CustomerWallet>,
    pub total_balance_usd: i64,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CustomerWalletTransaction {
    pub id: String,
    pub after_balance: i64,
    pub amount: i64,
    pub before_balance: i64,
    pub business_id: String,
    pub created_at: String,
    pub currency: Box<crate::models::Currency>,
    pub customer_id: String,
    pub event_type: String,
    pub is_credit: bool,
    pub reason: Option<String>,
    pub reference_object_id: Option<String>,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EmailBody {
    pub merchant_authored: bool,
    pub failure_code: Option<Box<crate::models::EmailFailureCode>>,
    pub failure_reason: Option<String>,
    pub html: Option<String>,
    pub text: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum EmailFailureCode {
    #[serde(rename = "mailbox_not_found")]
    MailboxNotFound,
    #[serde(rename = "address_rejected")]
    AddressRejected,
    #[serde(rename = "address_suppressed")]
    AddressSuppressed,
    #[serde(rename = "mailbox_full")]
    MailboxFull,
    #[serde(rename = "temporary_failure")]
    TemporaryFailure,
    #[serde(rename = "message_too_large")]
    MessageTooLarge,
    #[serde(rename = "marked_as_spam")]
    MarkedAsSpam,
    #[serde(rename = "send_failed")]
    SendFailed,
    #[serde(rename = "test_mode_quota_spent")]
    TestModeQuotaSpent,
    #[serde(other)]
    Unknown,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EmailLogItem {
    pub category: String,
    pub created_at: String,
    pub email_log_id: String,
    pub email_type: String,
    pub has_preview: bool,
    pub policies: Box<crate::models::EmailPolicies>,
    pub status: Box<crate::models::EmailLogStatus>,
    pub failure_code: Option<Box<crate::models::EmailFailureCode>>,
    pub failure_reason: Option<String>,
    pub from: Option<String>,
    pub recipient: Option<String>,
    pub subject: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum EmailLogStatus {
    #[serde(rename = "sent")]
    Sent,
    #[serde(rename = "delivered")]
    Delivered,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "complained")]
    Complained,
    #[serde(rename = "blocked")]
    Blocked,
    #[serde(other)]
    Unknown,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EmailPolicies {
    pub requires_different_address: bool,
    pub resend_allowed: bool,
    pub resends_remaining: i64,
    pub retry_allowed: bool,
    pub superseded: bool,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BlockByCustomerID {
    pub customer_id: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BlockByEmail {
    pub email: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum BlockIdentifier {
    BlockByCustomerID(Box<crate::models::BlockByCustomerID>),
    BlockByEmail(Box<crate::models::BlockByEmail>),
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BlockedCustomer {
    pub id: String,
    pub created_at: String,
    pub customer_email: String,
    pub customer_id: String,
    pub customer_name: String,
    pub identifier: String,
    pub source: Box<crate::models::BlockedCustomerSource>,
    pub blocked_by_email: Option<String>,
    pub cancelled_subscription_ids: Option<Vec<String>>,
    pub notes: Option<Vec<crate::models::BlockedCustomerNote>>,
    pub reason: Option<String>,
    pub remaining_subscription_ids: Option<Vec<String>>,
    pub subscriptions_swept: Option<bool>,
    pub unblocked_at: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum BlockedCustomerSource {
    #[serde(rename = "blocklist_page")]
    BlocklistPage,
    #[serde(rename = "customer_page")]
    CustomerPage,
    #[serde(rename = "payment_page")]
    PaymentPage,
    #[serde(rename = "dispute_page")]
    DisputePage,
    #[serde(rename = "api")]
    API,
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum CreateBlockedCustomerRequest {
    Variant0(serde_json::Value),
    Variant1(serde_json::Value),
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BlockedCustomerNote {
    pub id: String,
    pub created_at: String,
    pub note: String,
    pub author_email: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct BlockedCustomerNoteRequest {
    pub note: String,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct NoteRequest {
    pub text: String,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Refund {
    pub brand_id: String,
    pub business_id: String,
    pub created_at: String,
    pub customer: Box<crate::models::CustomerLimitedDetails>,
    pub is_partial: bool,
    pub is_refunded_by_ethoca: bool,
    pub metadata: Box<crate::models::Metadata>,
    pub payment_id: String,
    pub refund_id: String,
    pub status: Box<crate::models::RefundStatus>,
    pub amount: Option<i64>,
    pub currency: Option<Box<crate::models::Currency>>,
    pub fee: Option<Box<crate::models::FeeAmount>>,
    pub network_reference: Option<String>,
    pub network_reference_type: Option<Box<crate::models::RefundNetworkReferenceType>>,
    pub network_reference_updated_at: Option<String>,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum RefundNetworkReferenceType {
    #[serde(rename = "acquirer_reference_number")]
    AcquirerReferenceNumber,
    #[serde(rename = "system_trace_audit_number")]
    SystemTraceAuditNumber,
    #[serde(rename = "retrieval_reference_number")]
    RetrievalReferenceNumber,
    #[serde(rename = "other")]
    Other,
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum RefundStatus {
    #[serde(rename = "succeeded")]
    Succeeded,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "review")]
    Review,
    #[serde(other)]
    Unknown,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Dispute {
    pub amount: String,
    pub business_id: String,
    pub created_at: String,
    pub currency: String,
    pub dispute_id: String,
    pub dispute_stage: Box<crate::models::DisputeStage>,
    pub dispute_status: Box<crate::models::DisputeStatus>,
    pub payment_id: String,
    pub respond_by: String,
    pub fee: Option<Box<crate::models::FeeAmount>>,
    pub is_resolved_by_rdr: Option<bool>,
    pub remarks: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum DisputeStage {
    #[serde(rename = "pre_dispute")]
    PreDispute,
    #[serde(rename = "dispute")]
    Dispute,
    #[serde(rename = "pre_arbitration")]
    PreArbitration,
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum DisputeStatus {
    #[serde(rename = "dispute_opened")]
    DisputeOpened,
    #[serde(rename = "dispute_expired")]
    DisputeExpired,
    #[serde(rename = "dispute_accepted")]
    DisputeAccepted,
    #[serde(rename = "dispute_cancelled")]
    DisputeCancelled,
    #[serde(rename = "dispute_challenged")]
    DisputeChallenged,
    #[serde(rename = "dispute_won")]
    DisputeWon,
    #[serde(rename = "dispute_lost")]
    DisputeLost,
    #[serde(other)]
    Unknown,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct GetDispute {
    pub accepted_policies: Vec<crate::models::AcceptedPolicy>,
    pub amount: String,
    pub brand_id: String,
    pub business_id: String,
    pub created_at: String,
    pub currency: String,
    pub customer: Box<crate::models::CustomerLimitedDetails>,
    pub dispute_id: String,
    pub dispute_stage: Box<crate::models::DisputeStage>,
    pub dispute_status: Box<crate::models::DisputeStatus>,
    pub payment_id: String,
    pub payment_provider: String,
    pub respond_by: String,
    pub draft_updated_at: Option<String>,
    pub fee: Option<Box<crate::models::FeeAmount>>,
    pub is_resolved_by_rdr: Option<bool>,
    pub network: Option<String>,
    pub network_reason_code: Option<String>,
    pub reason: Option<String>,
    pub reason_title: Option<String>,
    pub remarks: Option<String>,
    pub terms_accepted_at: Option<String>,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DisputeListResponse {
    pub amount: String,
    pub business_id: String,
    pub created_at: String,
    pub currency: String,
    pub dispute_id: String,
    pub dispute_stage: Box<crate::models::DisputeStage>,
    pub dispute_status: Box<crate::models::DisputeStatus>,
    pub payment_id: String,
    pub payment_provider: String,
    pub respond_by: String,
    pub customer_email: Option<String>,
    pub draft_updated_at: Option<String>,
    pub is_resolved_by_rdr: Option<bool>,
    pub network: Option<String>,
    pub network_reason_code: Option<String>,
    pub reason_title: Option<String>,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DisputeEvidence {
    pub id: String,
    pub created_at: String,
    pub files: Vec<crate::models::DisputeEvidenceFile>,
    pub access_log_id: Option<String>,
    pub dispute_id: Option<String>,
    pub evidence_doc_id: Option<String>,
    pub product_service_details: Option<String>,
    pub product_type: Option<String>,
    pub reason_to_win: Option<String>,
    pub remarks: Option<String>,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DisputeEvidenceFile {
    pub file_id: String,
    pub content_type: Option<String>,
    pub evidence_type: Option<Box<crate::models::EvidenceFileType>>,
    pub file_name: Option<String>,
    pub size_bytes: Option<i64>,
}

#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct EvidenceFileInput {
    pub file_id: String,
    pub file_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub evidence_type: Option<Box<crate::models::EvidenceFileType>>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum EvidenceFileType {
    #[serde(rename = "receipt")]
    Receipt,
    #[serde(rename = "customer_communication")]
    CustomerCommunication,
    #[serde(rename = "shipping_documentation")]
    ShippingDocumentation,
    #[serde(rename = "service_documentation")]
    ServiceDocumentation,
    #[serde(rename = "refund_policy")]
    RefundPolicy,
    #[serde(rename = "cancellation_policy")]
    CancellationPolicy,
    #[serde(rename = "terms_of_service")]
    TermsOfService,
    #[serde(rename = "access_activity_log")]
    AccessActivityLog,
    #[serde(rename = "other")]
    Other,
    #[serde(other)]
    Unknown,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EvidenceFileUpload {
    pub expires_at: String,
    pub file_id: String,
    pub upload_url: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PayoutListResponse {
    pub amount: i64,
    pub business_id: String,
    pub chargebacks: i64,
    pub created_at: String,
    pub currency: Box<crate::models::Currency>,
    pub fee: i64,
    pub payment_method: String,
    pub payout_id: String,
    pub refunds: i64,
    pub status: String,
    pub tax: i64,
    pub updated_at: String,
    pub name: Option<String>,
    pub payout_document_url: Option<String>,
    pub remarks: Option<String>,
}

pub type BreakupRetrieveResponse = Vec<serde_json::Value>;

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DetailListResponse {
    pub id: String,
    pub created_at: String,
    pub event_type: String,
    pub original_amount: i64,
    pub original_currency: String,
    pub payout_currency_amount: i64,
    pub usd_equivalent_amount: i64,
    pub description: Option<String>,
    pub reference_object_id: Option<String>,
}

#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct AddMeterToPrice {
    pub meter_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credit_entitlement_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub free_threshold: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub measurement_unit: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meter_units_per_credit: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_per_unit: Option<String>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct AttachCreditEntitlement {
    pub credit_entitlement_id: String,
    pub credits_amount: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_top_up: Option<Box<crate::models::AutoTopUpRequest>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<Box<crate::models::Currency>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_after_days: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at_renewal: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub low_balance_threshold_percent: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_rollover_count: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overage_behavior: Option<Box<crate::models::CbbOverageBehavior>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overage_enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overage_limit: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_per_unit: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proration_behavior: Option<Box<crate::models::CbbProrationBehavior>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rollover_enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rollover_percentage: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rollover_timeframe_count: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rollover_timeframe_interval: Option<Box<crate::models::TimeInterval>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trial_credits: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trial_credits_expire_after_trial: Option<bool>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct AttachProductEntitlement {
    pub entitlement_id: String,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum CbbProrationBehavior {
    #[serde(rename = "prorate")]
    Prorate,
    #[serde(rename = "no_prorate")]
    NoProrate,
    #[serde(other)]
    Unknown,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreditEntitlementMappingResponse {
    pub id: String,
    pub auto_top_up: Box<crate::models::AutoTopUpResponse>,
    pub credit_entitlement_id: String,
    pub credit_entitlement_name: String,
    pub credit_entitlement_unit: String,
    pub credits_amount: String,
    pub expires_at_renewal: bool,
    pub overage_behavior: Box<crate::models::CbbOverageBehavior>,
    pub overage_enabled: bool,
    pub proration_behavior: Box<crate::models::CbbProrationBehavior>,
    pub rollover_enabled: bool,
    pub trial_credits_expire_after_trial: bool,
    pub currency: Option<Box<crate::models::Currency>>,
    pub expires_after_days: Option<i64>,
    pub low_balance_threshold_percent: Option<i64>,
    pub max_rollover_count: Option<i64>,
    pub overage_limit: Option<String>,
    pub price_per_unit: Option<String>,
    pub rollover_percentage: Option<i64>,
    pub rollover_timeframe_count: Option<i64>,
    pub rollover_timeframe_interval: Option<Box<crate::models::TimeInterval>>,
    pub trial_credits: Option<String>,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DigitalProductDelivery {
    pub files: Vec<crate::models::DigitalProductDeliveryFile>,
    pub external_url: Option<String>,
    pub instructions: Option<String>,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DigitalProductDeliveryFile {
    pub download_url: String,
    pub expires_in: i64,
    pub file_id: String,
    pub filename: String,
    pub content_type: Option<String>,
    pub file_size: Option<i64>,
}

#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct LicenseKeyDuration {
    pub count: i64,
    pub interval: Box<crate::models::TimeInterval>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum Price {
    Variant0(serde_json::Value),
    Variant1(serde_json::Value),
    Variant2(serde_json::Value),
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Product {
    pub brand_id: String,
    pub business_id: String,
    pub created_at: String,
    pub credit_entitlements: Vec<crate::models::CreditEntitlementMappingResponse>,
    pub entitlements: Vec<crate::models::ProductEntitlementSummary>,
    pub is_recurring: bool,
    pub license_key_enabled: bool,
    pub metadata: Box<crate::models::Metadata>,
    pub price: Box<crate::models::Price>,
    pub product_id: String,
    pub tax_category: Box<crate::models::TaxCategory>,
    pub updated_at: String,
    pub addons: Option<Vec<String>>,
    pub description: Option<String>,
    pub digital_product_delivery: Option<Box<crate::models::ProductDigitalDelivery>>,
    pub image: Option<String>,
    pub license_key_activation_message: Option<String>,
    pub license_key_activations_limit: Option<i64>,
    pub license_key_duration: Option<Box<crate::models::LicenseKeyDuration>>,
    pub name: Option<String>,
    pub pricing_mode: Option<Box<crate::models::PricingMode>>,
    pub product_collection_id: Option<String>,
    pub receipt_note: Option<String>,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ProductDigitalDelivery {
    pub external_url: Option<String>,
    pub files: Option<Vec<crate::models::ProductDigitalDeliveryFile>>,
    pub instructions: Option<String>,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ProductDigitalDeliveryFile {
    pub file_id: String,
    pub file_name: String,
    pub url: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ProductEntitlementSummary {
    pub id: String,
    pub integration_config: Box<crate::models::IntegrationConfigResponse>,
    pub integration_type: Box<crate::models::EntitlementIntegrationType>,
    pub name: String,
    pub description: Option<String>,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ProductListResponse {
    pub brand_id: String,
    pub business_id: String,
    pub created_at: String,
    pub entitlements: Vec<crate::models::ProductEntitlementSummary>,
    pub is_recurring: bool,
    pub metadata: Box<crate::models::Metadata>,
    pub product_id: String,
    pub tax_category: Box<crate::models::TaxCategory>,
    pub updated_at: String,
    pub currency: Option<Box<crate::models::Currency>>,
    pub description: Option<String>,
    pub image: Option<String>,
    pub name: Option<String>,
    pub price: Option<i64>,
    pub price_detail: Option<Box<crate::models::Price>>,
    pub pricing_mode: Option<Box<crate::models::PricingMode>>,
    pub tax_inclusive: Option<bool>,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ProductUpdateFilesResponse {
    pub file_id: String,
    pub url: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ProductTranslation {
    pub locale: Box<crate::models::Locale>,
    pub updated_at: String,
    pub description: Option<String>,
    pub name: Option<String>,
    pub receipt_note: Option<String>,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ProductTranslationsListResponse {
    pub items: Vec<crate::models::ProductTranslation>,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ImageUpdateResponse {
    pub url: String,
    pub image_id: Option<String>,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ShortLinkCreateResponse {
    pub full_url: String,
    pub short_url: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ShortLinkListResponse {
    pub created_at: String,
    pub full_url: String,
    pub product_id: String,
    pub short_url: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ListLocalizedPricesResponse {
    pub items: Vec<crate::models::LocalizedPrice>,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LocalizedPrice {
    pub id: String,
    pub amount: i64,
    pub created_at: String,
    pub currency: Box<crate::models::Currency>,
    pub mode: Box<crate::models::PricingMode>,
    pub product_id: String,
    pub updated_at: String,
    pub country_code: Option<Box<crate::models::CountryCode>>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum PricingMode {
    #[serde(rename = "by_currency")]
    ByCurrency,
    #[serde(rename = "by_country")]
    ByCountry,
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum CountryCode {
    #[serde(rename = "AF")]
    Af,
    #[serde(rename = "AX")]
    Ax,
    #[serde(rename = "AL")]
    Al,
    #[serde(rename = "DZ")]
    Dz,
    #[serde(rename = "AS")]
    As,
    #[serde(rename = "AD")]
    Ad,
    #[serde(rename = "AO")]
    Ao,
    AI,
    #[serde(rename = "AQ")]
    Aq,
    #[serde(rename = "AG")]
    Ag,
    #[serde(rename = "AR")]
    Ar,
    #[serde(rename = "AM")]
    Am,
    #[serde(rename = "AW")]
    Aw,
    #[serde(rename = "AU")]
    Au,
    #[serde(rename = "AT")]
    At,
    #[serde(rename = "AZ")]
    Az,
    #[serde(rename = "BS")]
    Bs,
    #[serde(rename = "BH")]
    Bh,
    #[serde(rename = "BD")]
    Bd,
    #[serde(rename = "BB")]
    Bb,
    #[serde(rename = "BY")]
    By,
    #[serde(rename = "BE")]
    Be,
    #[serde(rename = "BZ")]
    Bz,
    #[serde(rename = "BJ")]
    Bj,
    #[serde(rename = "BM")]
    Bm,
    #[serde(rename = "BT")]
    Bt,
    #[serde(rename = "BO")]
    Bo,
    #[serde(rename = "BQ")]
    Bq,
    #[serde(rename = "BA")]
    Ba,
    #[serde(rename = "BW")]
    Bw,
    #[serde(rename = "BV")]
    Bv,
    #[serde(rename = "BR")]
    Br,
    #[serde(rename = "IO")]
    Io,
    #[serde(rename = "BN")]
    Bn,
    #[serde(rename = "BG")]
    Bg,
    #[serde(rename = "BF")]
    Bf,
    #[serde(rename = "BI")]
    Bi,
    #[serde(rename = "KH")]
    Kh,
    #[serde(rename = "CM")]
    Cm,
    #[serde(rename = "CA")]
    Ca,
    #[serde(rename = "CV")]
    Cv,
    #[serde(rename = "KY")]
    Ky,
    #[serde(rename = "CF")]
    Cf,
    #[serde(rename = "TD")]
    Td,
    #[serde(rename = "CL")]
    Cl,
    #[serde(rename = "CN")]
    Cn,
    #[serde(rename = "CX")]
    Cx,
    #[serde(rename = "CC")]
    Cc,
    #[serde(rename = "CO")]
    Co,
    #[serde(rename = "KM")]
    Km,
    #[serde(rename = "CG")]
    Cg,
    #[serde(rename = "CD")]
    Cd,
    #[serde(rename = "CK")]
    Ck,
    #[serde(rename = "CR")]
    Cr,
    #[serde(rename = "CI")]
    Ci,
    #[serde(rename = "HR")]
    Hr,
    #[serde(rename = "CU")]
    Cu,
    #[serde(rename = "CW")]
    Cw,
    #[serde(rename = "CY")]
    Cy,
    #[serde(rename = "CZ")]
    Cz,
    #[serde(rename = "DK")]
    Dk,
    #[serde(rename = "DJ")]
    Dj,
    #[serde(rename = "DM")]
    Dm,
    #[serde(rename = "DO")]
    Do,
    #[serde(rename = "EC")]
    Ec,
    #[serde(rename = "EG")]
    Eg,
    #[serde(rename = "SV")]
    Sv,
    #[serde(rename = "GQ")]
    Gq,
    #[serde(rename = "ER")]
    Er,
    #[serde(rename = "EE")]
    Ee,
    #[serde(rename = "ET")]
    Et,
    #[serde(rename = "FK")]
    Fk,
    #[serde(rename = "FO")]
    Fo,
    #[serde(rename = "FJ")]
    Fj,
    #[serde(rename = "FI")]
    Fi,
    #[serde(rename = "FR")]
    Fr,
    #[serde(rename = "GF")]
    Gf,
    #[serde(rename = "PF")]
    Pf,
    #[serde(rename = "TF")]
    Tf,
    #[serde(rename = "GA")]
    Ga,
    #[serde(rename = "GM")]
    Gm,
    #[serde(rename = "GE")]
    Ge,
    #[serde(rename = "DE")]
    De,
    #[serde(rename = "GH")]
    Gh,
    #[serde(rename = "GI")]
    Gi,
    #[serde(rename = "GR")]
    Gr,
    #[serde(rename = "GL")]
    Gl,
    #[serde(rename = "GD")]
    Gd,
    #[serde(rename = "GP")]
    Gp,
    #[serde(rename = "GU")]
    Gu,
    #[serde(rename = "GT")]
    Gt,
    #[serde(rename = "GG")]
    Gg,
    #[serde(rename = "GN")]
    Gn,
    #[serde(rename = "GW")]
    Gw,
    #[serde(rename = "GY")]
    Gy,
    #[serde(rename = "HT")]
    Ht,
    #[serde(rename = "HM")]
    Hm,
    #[serde(rename = "VA")]
    Va,
    #[serde(rename = "HN")]
    Hn,
    #[serde(rename = "HK")]
    Hk,
    #[serde(rename = "HU")]
    Hu,
    #[serde(rename = "IS")]
    Is,
    #[serde(rename = "IN")]
    In,
    ID,
    #[serde(rename = "IR")]
    Ir,
    #[serde(rename = "IQ")]
    Iq,
    #[serde(rename = "IE")]
    Ie,
    #[serde(rename = "IM")]
    Im,
    #[serde(rename = "IL")]
    Il,
    #[serde(rename = "IT")]
    It,
    #[serde(rename = "JM")]
    Jm,
    #[serde(rename = "JP")]
    Jp,
    #[serde(rename = "JE")]
    Je,
    #[serde(rename = "JO")]
    Jo,
    #[serde(rename = "KZ")]
    Kz,
    #[serde(rename = "KE")]
    Ke,
    #[serde(rename = "KI")]
    Ki,
    #[serde(rename = "KP")]
    Kp,
    #[serde(rename = "KR")]
    Kr,
    #[serde(rename = "KW")]
    Kw,
    #[serde(rename = "KG")]
    Kg,
    #[serde(rename = "LA")]
    La,
    #[serde(rename = "LV")]
    Lv,
    #[serde(rename = "LB")]
    Lb,
    #[serde(rename = "LS")]
    Ls,
    #[serde(rename = "LR")]
    Lr,
    #[serde(rename = "LY")]
    Ly,
    #[serde(rename = "LI")]
    Li,
    #[serde(rename = "LT")]
    Lt,
    #[serde(rename = "LU")]
    Lu,
    #[serde(rename = "MO")]
    Mo,
    #[serde(rename = "MK")]
    Mk,
    #[serde(rename = "MG")]
    Mg,
    #[serde(rename = "MW")]
    Mw,
    #[serde(rename = "MY")]
    My,
    #[serde(rename = "MV")]
    Mv,
    #[serde(rename = "ML")]
    Ml,
    #[serde(rename = "MT")]
    Mt,
    #[serde(rename = "MH")]
    Mh,
    #[serde(rename = "MQ")]
    Mq,
    #[serde(rename = "MR")]
    Mr,
    #[serde(rename = "MU")]
    Mu,
    #[serde(rename = "YT")]
    Yt,
    #[serde(rename = "MX")]
    Mx,
    #[serde(rename = "FM")]
    Fm,
    #[serde(rename = "MD")]
    Md,
    #[serde(rename = "MC")]
    Mc,
    #[serde(rename = "MN")]
    Mn,
    #[serde(rename = "ME")]
    Me,
    #[serde(rename = "MS")]
    Ms,
    #[serde(rename = "MA")]
    Ma,
    #[serde(rename = "MZ")]
    Mz,
    #[serde(rename = "MM")]
    Mm,
    #[serde(rename = "NA")]
    Na,
    #[serde(rename = "NR")]
    Nr,
    #[serde(rename = "NP")]
    Np,
    #[serde(rename = "NL")]
    Nl,
    #[serde(rename = "NC")]
    Nc,
    #[serde(rename = "NZ")]
    Nz,
    #[serde(rename = "NI")]
    Ni,
    #[serde(rename = "NE")]
    Ne,
    #[serde(rename = "NG")]
    Ng,
    #[serde(rename = "NU")]
    Nu,
    #[serde(rename = "NF")]
    Nf,
    #[serde(rename = "MP")]
    Mp,
    #[serde(rename = "NO")]
    No,
    #[serde(rename = "OM")]
    Om,
    #[serde(rename = "PK")]
    Pk,
    #[serde(rename = "PW")]
    Pw,
    #[serde(rename = "PS")]
    Ps,
    #[serde(rename = "PA")]
    Pa,
    #[serde(rename = "PG")]
    Pg,
    #[serde(rename = "PY")]
    Py,
    #[serde(rename = "PE")]
    Pe,
    #[serde(rename = "PH")]
    Ph,
    #[serde(rename = "PN")]
    Pn,
    #[serde(rename = "PL")]
    Pl,
    #[serde(rename = "PT")]
    Pt,
    #[serde(rename = "PR")]
    Pr,
    #[serde(rename = "QA")]
    Qa,
    #[serde(rename = "RE")]
    Re,
    #[serde(rename = "RO")]
    Ro,
    #[serde(rename = "RU")]
    Ru,
    #[serde(rename = "RW")]
    Rw,
    #[serde(rename = "BL")]
    Bl,
    #[serde(rename = "SH")]
    Sh,
    #[serde(rename = "KN")]
    Kn,
    #[serde(rename = "LC")]
    Lc,
    #[serde(rename = "MF")]
    Mf,
    #[serde(rename = "PM")]
    Pm,
    #[serde(rename = "VC")]
    Vc,
    #[serde(rename = "WS")]
    Ws,
    #[serde(rename = "SM")]
    Sm,
    #[serde(rename = "ST")]
    St,
    #[serde(rename = "SA")]
    Sa,
    #[serde(rename = "SN")]
    Sn,
    #[serde(rename = "RS")]
    Rs,
    #[serde(rename = "SC")]
    Sc,
    #[serde(rename = "SL")]
    Sl,
    #[serde(rename = "SG")]
    Sg,
    #[serde(rename = "SX")]
    Sx,
    #[serde(rename = "SK")]
    Sk,
    #[serde(rename = "SI")]
    Si,
    #[serde(rename = "SB")]
    Sb,
    #[serde(rename = "SO")]
    So,
    #[serde(rename = "ZA")]
    Za,
    #[serde(rename = "GS")]
    Gs,
    SS,
    #[serde(rename = "ES")]
    Es,
    #[serde(rename = "LK")]
    Lk,
    #[serde(rename = "SD")]
    Sd,
    #[serde(rename = "SR")]
    Sr,
    #[serde(rename = "SJ")]
    Sj,
    #[serde(rename = "SZ")]
    Sz,
    #[serde(rename = "SE")]
    Se,
    #[serde(rename = "CH")]
    Ch,
    #[serde(rename = "SY")]
    Sy,
    #[serde(rename = "TW")]
    Tw,
    #[serde(rename = "TJ")]
    Tj,
    #[serde(rename = "TZ")]
    Tz,
    #[serde(rename = "TH")]
    Th,
    #[serde(rename = "TL")]
    Tl,
    #[serde(rename = "TG")]
    Tg,
    #[serde(rename = "TK")]
    Tk,
    #[serde(rename = "TO")]
    To,
    #[serde(rename = "TT")]
    Tt,
    #[serde(rename = "TN")]
    Tn,
    #[serde(rename = "TR")]
    Tr,
    #[serde(rename = "TM")]
    Tm,
    #[serde(rename = "TC")]
    Tc,
    #[serde(rename = "TV")]
    Tv,
    #[serde(rename = "UG")]
    Ug,
    #[serde(rename = "UA")]
    Ua,
    #[serde(rename = "AE")]
    Ae,
    GB,
    #[serde(rename = "UM")]
    Um,
    #[serde(rename = "US")]
    Us,
    #[serde(rename = "UY")]
    Uy,
    #[serde(rename = "UZ")]
    Uz,
    #[serde(rename = "VU")]
    Vu,
    #[serde(rename = "VE")]
    Ve,
    #[serde(rename = "VN")]
    Vn,
    #[serde(rename = "VG")]
    Vg,
    #[serde(rename = "VI")]
    Vi,
    #[serde(rename = "WF")]
    Wf,
    #[serde(rename = "EH")]
    Eh,
    #[serde(rename = "YE")]
    Ye,
    #[serde(rename = "ZM")]
    Zm,
    #[serde(rename = "ZW")]
    Zw,
    #[default]
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum Currency {
    #[serde(rename = "AED")]
    Aed,
    #[serde(rename = "ALL")]
    All,
    #[serde(rename = "AMD")]
    Amd,
    #[serde(rename = "ANG")]
    Ang,
    #[serde(rename = "AOA")]
    Aoa,
    #[serde(rename = "ARS")]
    Ars,
    #[serde(rename = "AUD")]
    Aud,
    #[serde(rename = "AWG")]
    Awg,
    #[serde(rename = "AZN")]
    Azn,
    #[serde(rename = "BAM")]
    Bam,
    #[serde(rename = "BBD")]
    Bbd,
    #[serde(rename = "BDT")]
    Bdt,
    #[serde(rename = "BGN")]
    Bgn,
    #[serde(rename = "BHD")]
    Bhd,
    #[serde(rename = "BIF")]
    Bif,
    #[serde(rename = "BMD")]
    Bmd,
    #[serde(rename = "BND")]
    Bnd,
    #[serde(rename = "BOB")]
    Bob,
    #[serde(rename = "BRL")]
    Brl,
    #[serde(rename = "BSD")]
    Bsd,
    #[serde(rename = "BWP")]
    Bwp,
    #[serde(rename = "BYN")]
    Byn,
    #[serde(rename = "BZD")]
    Bzd,
    #[serde(rename = "CAD")]
    Cad,
    #[serde(rename = "CHF")]
    Chf,
    #[serde(rename = "CLP")]
    Clp,
    #[serde(rename = "CNY")]
    Cny,
    #[serde(rename = "COP")]
    Cop,
    #[serde(rename = "CRC")]
    Crc,
    #[serde(rename = "CUP")]
    Cup,
    #[serde(rename = "CVE")]
    Cve,
    #[serde(rename = "CZK")]
    Czk,
    #[serde(rename = "DJF")]
    Djf,
    #[serde(rename = "DKK")]
    Dkk,
    #[serde(rename = "DOP")]
    Dop,
    #[serde(rename = "DZD")]
    Dzd,
    #[serde(rename = "EGP")]
    Egp,
    #[serde(rename = "ETB")]
    Etb,
    #[serde(rename = "EUR")]
    Eur,
    #[serde(rename = "FJD")]
    Fjd,
    #[serde(rename = "FKP")]
    Fkp,
    #[serde(rename = "GBP")]
    Gbp,
    #[serde(rename = "GEL")]
    Gel,
    #[serde(rename = "GHS")]
    Ghs,
    #[serde(rename = "GIP")]
    Gip,
    #[serde(rename = "GMD")]
    Gmd,
    #[serde(rename = "GNF")]
    Gnf,
    #[serde(rename = "GTQ")]
    Gtq,
    #[serde(rename = "GYD")]
    Gyd,
    #[serde(rename = "HKD")]
    Hkd,
    #[serde(rename = "HNL")]
    Hnl,
    #[serde(rename = "HRK")]
    Hrk,
    #[serde(rename = "HTG")]
    Htg,
    #[serde(rename = "HUF")]
    Huf,
    #[serde(rename = "IDR")]
    Idr,
    #[serde(rename = "ILS")]
    Ils,
    #[serde(rename = "INR")]
    Inr,
    #[serde(rename = "IQD")]
    Iqd,
    #[serde(rename = "JMD")]
    Jmd,
    #[serde(rename = "JOD")]
    Jod,
    #[serde(rename = "JPY")]
    Jpy,
    #[serde(rename = "KES")]
    Kes,
    #[serde(rename = "KGS")]
    Kgs,
    #[serde(rename = "KHR")]
    Khr,
    #[serde(rename = "KMF")]
    Kmf,
    #[serde(rename = "KRW")]
    Krw,
    #[serde(rename = "KWD")]
    Kwd,
    #[serde(rename = "KYD")]
    Kyd,
    #[serde(rename = "KZT")]
    Kzt,
    #[serde(rename = "LAK")]
    Lak,
    #[serde(rename = "LBP")]
    Lbp,
    #[serde(rename = "LKR")]
    Lkr,
    #[serde(rename = "LRD")]
    Lrd,
    #[serde(rename = "LSL")]
    Lsl,
    #[serde(rename = "LYD")]
    Lyd,
    #[serde(rename = "MAD")]
    Mad,
    #[serde(rename = "MDL")]
    Mdl,
    #[serde(rename = "MGA")]
    Mga,
    #[serde(rename = "MKD")]
    Mkd,
    #[serde(rename = "MMK")]
    Mmk,
    #[serde(rename = "MNT")]
    Mnt,
    #[serde(rename = "MOP")]
    Mop,
    #[serde(rename = "MRU")]
    Mru,
    #[serde(rename = "MUR")]
    Mur,
    #[serde(rename = "MVR")]
    Mvr,
    #[serde(rename = "MWK")]
    Mwk,
    #[serde(rename = "MXN")]
    Mxn,
    #[serde(rename = "MYR")]
    Myr,
    #[serde(rename = "MZN")]
    Mzn,
    #[serde(rename = "NAD")]
    Nad,
    #[serde(rename = "NGN")]
    Ngn,
    #[serde(rename = "NIO")]
    Nio,
    #[serde(rename = "NOK")]
    Nok,
    #[serde(rename = "NPR")]
    Npr,
    #[serde(rename = "NZD")]
    Nzd,
    #[serde(rename = "OMR")]
    Omr,
    #[serde(rename = "PAB")]
    Pab,
    #[serde(rename = "PEN")]
    Pen,
    #[serde(rename = "PGK")]
    Pgk,
    #[serde(rename = "PHP")]
    Php,
    #[serde(rename = "PKR")]
    Pkr,
    #[serde(rename = "PLN")]
    Pln,
    #[serde(rename = "PYG")]
    Pyg,
    #[serde(rename = "QAR")]
    Qar,
    #[serde(rename = "RON")]
    Ron,
    #[serde(rename = "RSD")]
    Rsd,
    #[serde(rename = "RUB")]
    Rub,
    #[serde(rename = "RWF")]
    Rwf,
    #[serde(rename = "SAR")]
    Sar,
    #[serde(rename = "SBD")]
    Sbd,
    #[serde(rename = "SCR")]
    Scr,
    #[serde(rename = "SEK")]
    Sek,
    #[serde(rename = "SGD")]
    Sgd,
    #[serde(rename = "SHP")]
    Shp,
    #[serde(rename = "SLE")]
    Sle,
    #[serde(rename = "SLL")]
    Sll,
    #[serde(rename = "SOS")]
    Sos,
    #[serde(rename = "SRD")]
    Srd,
    #[serde(rename = "SSP")]
    Ssp,
    #[serde(rename = "STN")]
    Stn,
    #[serde(rename = "SVC")]
    Svc,
    #[serde(rename = "SZL")]
    Szl,
    #[serde(rename = "THB")]
    Thb,
    #[serde(rename = "TND")]
    Tnd,
    #[serde(rename = "TOP")]
    Top,
    #[serde(rename = "TRY")]
    Try,
    #[serde(rename = "TTD")]
    Ttd,
    #[serde(rename = "TWD")]
    Twd,
    #[serde(rename = "TZS")]
    Tzs,
    #[serde(rename = "UAH")]
    Uah,
    #[serde(rename = "UGX")]
    Ugx,
    #[serde(rename = "USD")]
    Usd,
    #[serde(rename = "UYU")]
    Uyu,
    #[serde(rename = "UZS")]
    Uzs,
    #[serde(rename = "VES")]
    Ves,
    #[serde(rename = "VND")]
    Vnd,
    #[serde(rename = "VUV")]
    Vuv,
    #[serde(rename = "WST")]
    Wst,
    #[serde(rename = "XAF")]
    Xaf,
    #[serde(rename = "XCD")]
    Xcd,
    #[serde(rename = "XOF")]
    Xof,
    #[serde(rename = "XPF")]
    Xpf,
    #[serde(rename = "YER")]
    Yer,
    #[serde(rename = "ZAR")]
    Zar,
    #[serde(rename = "ZMW")]
    Zmw,
    #[serde(other)]
    Unknown,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct FeeAmount {
    pub amount: i64,
    pub currency: Box<crate::models::Currency>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum Locale {
    #[serde(rename = "ar")]
    Ar,
    #[serde(rename = "ca")]
    Ca,
    #[serde(rename = "zh")]
    Zh,
    #[serde(rename = "hr")]
    Hr,
    #[serde(rename = "nl")]
    Nl,
    #[serde(rename = "en")]
    En,
    #[serde(rename = "fr")]
    Fr,
    #[serde(rename = "de")]
    De,
    #[serde(rename = "he")]
    He,
    #[serde(rename = "id")]
    ID,
    #[serde(rename = "it")]
    It,
    #[serde(rename = "ja")]
    Ja,
    #[serde(rename = "ka")]
    Ka,
    #[serde(rename = "ko")]
    Ko,
    #[serde(rename = "ms")]
    Ms,
    #[serde(rename = "pl")]
    Pl,
    #[serde(rename = "pt")]
    Pt,
    #[serde(rename = "ro")]
    Ro,
    #[serde(rename = "ru")]
    Ru,
    #[serde(rename = "sr")]
    Sr,
    #[serde(rename = "es")]
    Es,
    #[serde(rename = "sv")]
    Sv,
    #[serde(rename = "th")]
    Th,
    #[serde(rename = "tr")]
    Tr,
    #[serde(other)]
    Unknown,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LocaleInfo {
    pub code: Box<crate::models::Locale>,
    pub name: String,
    pub native_name: String,
}

pub type Metadata = std::collections::HashMap<String, serde_json::Value>;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum TaxCategory {
    #[serde(rename = "digital_products")]
    DigitalProducts,
    #[serde(rename = "saas")]
    Saas,
    #[serde(rename = "e_book")]
    EBook,
    #[serde(rename = "edtech")]
    Edtech,
    #[serde(rename = "live_tutoring")]
    LiveTutoring,
    #[serde(other)]
    Unknown,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Translation {
    pub locale: Box<crate::models::Locale>,
    pub updated_at: String,
    pub description: Option<String>,
    pub name: Option<String>,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TranslationsListResponse {
    pub items: Vec<crate::models::Translation>,
}

pub type MiscListLocalesResponse = Vec<crate::models::LocaleInfo>;

pub type MiscListSupportedCountriesResponse = Vec<crate::models::CountryCode>;

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Discount {
    pub amount: i64,
    pub business_id: String,
    pub code: String,
    pub created_at: String,
    pub customer_eligibility: String,
    pub discount_id: String,
    pub metadata: Box<crate::models::Metadata>,
    pub preserve_on_plan_change: bool,
    pub restricted_to: Vec<String>,
    pub times_used: i64,
    pub r#type: Box<crate::models::DiscountType>,
    pub currency_options: Option<Vec<serde_json::Value>>,
    pub expires_at: Option<String>,
    pub name: Option<String>,
    pub per_customer_usage_limit: Option<i64>,
    pub starts_at: Option<String>,
    pub subscription_cycles: Option<i64>,
    pub times_reserved: Option<i64>,
    pub usage_limit: Option<i64>,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DiscountDetail {
    pub amount: i64,
    pub business_id: String,
    pub code: String,
    pub created_at: String,
    pub discount_id: String,
    pub metadata: Box<crate::models::Metadata>,
    pub position: i64,
    pub preserve_on_plan_change: bool,
    pub restricted_to: Vec<String>,
    pub times_used: i64,
    pub r#type: Box<crate::models::DiscountType>,
    pub cycles_remaining: Option<i64>,
    pub expires_at: Option<String>,
    pub name: Option<String>,
    pub subscription_cycles: Option<i64>,
    pub usage_limit: Option<i64>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum DiscountType {
    #[serde(rename = "flat")]
    Flat,
    #[serde(rename = "percentage")]
    Percentage,
    #[serde(other)]
    Unknown,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DiscountRetrieveReservationsResponse {
    pub items: Vec<serde_json::Value>,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DiscountCustomer {
    pub customer_id: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CustomerAttachResponse {
    pub items: Vec<crate::models::DiscountCustomer>,
}

#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct AddonPriceTier {
    pub min: i64,
    pub unit_price: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<i64>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum AddonPricingModel {
    #[serde(rename = "flat")]
    Flat,
    #[serde(rename = "volume")]
    Volume,
    #[serde(rename = "graduated")]
    Graduated,
    #[serde(other)]
    Unknown,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AddonResponse {
    pub id: String,
    pub business_id: String,
    pub created_at: String,
    pub currency: Box<crate::models::Currency>,
    pub min_quantity: i64,
    pub name: String,
    pub price: i64,
    pub pricing_model: Box<crate::models::AddonPricingModel>,
    pub tax_category: Box<crate::models::TaxCategory>,
    pub trial_billing: Box<crate::models::AddonTrialBilling>,
    pub updated_at: String,
    pub description: Option<String>,
    pub image: Option<String>,
    pub max_quantity: Option<i64>,
    pub price_tiers: Option<Vec<crate::models::AddonPriceTier>>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum AddonTrialBilling {
    #[serde(rename = "at_trial_end")]
    AtTrialEnd,
    #[serde(rename = "upfront")]
    Upfront,
    #[serde(other)]
    Unknown,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PriceBreakdown {
    pub currency: Box<crate::models::Currency>,
    pub model: Box<crate::models::AddonPricingModel>,
    pub tiers: Vec<serde_json::Value>,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AddonUpdateImagesResponse {
    pub image_id: String,
    pub url: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Brand {
    pub brand_id: String,
    pub business_id: String,
    pub enabled: bool,
    pub statement_descriptor: String,
    pub verification_enabled: bool,
    pub verification_status: String,
    pub archived_at: Option<String>,
    pub description: Option<String>,
    pub image: Option<String>,
    pub name: Option<String>,
    pub reason_for_hold: Option<String>,
    pub support_email: Option<String>,
    pub url: Option<String>,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BrandListResponse {
    pub items: Vec<crate::models::Brand>,
    pub website_domains: Option<Vec<serde_json::Value>>,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BrandArchiveResponse {
    pub archived_at: String,
    pub brand_id: String,
    pub collections_moved: i64,
    pub products_moved: i64,
    pub subscriptions_moved: i64,
    pub website_domains_moved: i64,
    pub moved_to_brand_id: Option<String>,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BrandUpdateImagesResponse {
    pub image_id: String,
    pub url: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BrandPolicies {
    pub brand_id: String,
    pub policies: serde_json::Value,
    pub updated_at: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct WebhookDetails {
    pub id: String,
    pub created_at: String,
    pub description: String,
    pub metadata: std::collections::HashMap<String, String>,
    pub updated_at: String,
    pub url: String,
    pub disabled: Option<bool>,
    pub filter_types: Option<Vec<String>>,
    pub rate_limit: Option<i64>,
}

#[non_exhaustive]
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct WebhookRetrieveSecretResponse {
    pub secret: String,
}

impl std::fmt::Debug for WebhookRetrieveSecretResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WebhookRetrieveSecretResponse")
            .field("secret", &"[REDACTED]")
            .finish()
    }
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AbandonedCheckoutDetectedWebhookEvent {
    pub business_id: String,
    pub data: serde_json::Value,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AbandonedCheckoutRecoveredWebhookEvent {
    pub business_id: String,
    pub data: serde_json::Value,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CheckoutSessionBlockedWebhookEvent {
    pub business_id: String,
    pub data: serde_json::Value,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CheckoutSessionCreatedWebhookEvent {
    pub business_id: String,
    pub data: serde_json::Value,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CheckoutSessionExpiredWebhookEvent {
    pub business_id: String,
    pub data: serde_json::Value,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CheckoutSessionUpdatedWebhookEvent {
    pub business_id: String,
    pub data: serde_json::Value,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreditAddedWebhookEvent {
    pub business_id: String,
    pub data: Box<crate::models::CreditLedgerEntry>,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreditAutoTopUpFailedWebhookEvent {
    pub business_id: String,
    pub data: serde_json::Value,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreditAutoTopUpSucceededWebhookEvent {
    pub business_id: String,
    pub data: serde_json::Value,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreditBalanceLowWebhookEvent {
    pub business_id: String,
    pub data: serde_json::Value,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreditDeductedWebhookEvent {
    pub business_id: String,
    pub data: Box<crate::models::CreditLedgerEntry>,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreditExpiredWebhookEvent {
    pub business_id: String,
    pub data: Box<crate::models::CreditLedgerEntry>,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreditManualAdjustmentWebhookEvent {
    pub business_id: String,
    pub data: Box<crate::models::CreditLedgerEntry>,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreditOverageChargedWebhookEvent {
    pub business_id: String,
    pub data: Box<crate::models::CreditLedgerEntry>,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreditOverageResetWebhookEvent {
    pub business_id: String,
    pub data: Box<crate::models::CreditLedgerEntry>,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreditRolledOverWebhookEvent {
    pub business_id: String,
    pub data: Box<crate::models::CreditLedgerEntry>,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreditRolloverForfeitedWebhookEvent {
    pub business_id: String,
    pub data: Box<crate::models::CreditLedgerEntry>,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CustomerCreatedWebhookEvent {
    pub business_id: String,
    pub data: Box<crate::models::Customer>,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CustomerUpdatedWebhookEvent {
    pub business_id: String,
    pub data: Box<crate::models::Customer>,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DiscountCreatedWebhookEvent {
    pub business_id: String,
    pub data: serde_json::Value,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DiscountDeletedWebhookEvent {
    pub business_id: String,
    pub data: serde_json::Value,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DiscountUpdatedWebhookEvent {
    pub business_id: String,
    pub data: serde_json::Value,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DisputeAcceptedWebhookEvent {
    pub business_id: String,
    pub data: Box<crate::models::Dispute>,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DisputeCancelledWebhookEvent {
    pub business_id: String,
    pub data: Box<crate::models::Dispute>,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DisputeChallengedWebhookEvent {
    pub business_id: String,
    pub data: Box<crate::models::Dispute>,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DisputeExpiredWebhookEvent {
    pub business_id: String,
    pub data: Box<crate::models::Dispute>,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DisputeLostWebhookEvent {
    pub business_id: String,
    pub data: Box<crate::models::Dispute>,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DisputeOpenedWebhookEvent {
    pub business_id: String,
    pub data: Box<crate::models::Dispute>,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DisputeWonWebhookEvent {
    pub business_id: String,
    pub data: Box<crate::models::Dispute>,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DunningRecoveredWebhookEvent {
    pub business_id: String,
    pub data: serde_json::Value,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DunningStartedWebhookEvent {
    pub business_id: String,
    pub data: serde_json::Value,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EntitlementGrantCreatedWebhookEvent {
    pub business_id: String,
    pub data: Box<crate::models::EntitlementGrant>,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EntitlementGrantDeliveredWebhookEvent {
    pub business_id: String,
    pub data: Box<crate::models::EntitlementGrant>,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EntitlementGrantFailedWebhookEvent {
    pub business_id: String,
    pub data: Box<crate::models::EntitlementGrant>,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EntitlementGrantRevokedWebhookEvent {
    pub business_id: String,
    pub data: Box<crate::models::EntitlementGrant>,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct InvoiceFinalizedWebhookEvent {
    pub business_id: String,
    pub data: Box<crate::models::Invoice>,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct InvoiceMarkedUncollectableWebhookEvent {
    pub business_id: String,
    pub data: Box<crate::models::Invoice>,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct InvoicePaidWebhookEvent {
    pub business_id: String,
    pub data: Box<crate::models::Invoice>,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct InvoicePastDueWebhookEvent {
    pub business_id: String,
    pub data: Box<crate::models::Invoice>,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct InvoicePaymentFailedWebhookEvent {
    pub business_id: String,
    pub data: Box<crate::models::Invoice>,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct InvoiceReopenedWebhookEvent {
    pub business_id: String,
    pub data: Box<crate::models::Invoice>,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct InvoiceSentWebhookEvent {
    pub business_id: String,
    pub data: Box<crate::models::Invoice>,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct InvoiceVoidedWebhookEvent {
    pub business_id: String,
    pub data: Box<crate::models::Invoice>,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LicenseKeyCreatedWebhookEvent {
    pub business_id: String,
    pub data: Box<crate::models::LicenseKey>,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PaymentCancelledWebhookEvent {
    pub business_id: String,
    pub data: Box<crate::models::Payment>,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PaymentFailedWebhookEvent {
    pub business_id: String,
    pub data: Box<crate::models::Payment>,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PaymentProcessingWebhookEvent {
    pub business_id: String,
    pub data: Box<crate::models::Payment>,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PaymentSucceededWebhookEvent {
    pub business_id: String,
    pub data: Box<crate::models::Payment>,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PayoutCreatedWebhookEvent {
    pub business_id: String,
    pub data: serde_json::Value,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PayoutFailedWebhookEvent {
    pub business_id: String,
    pub data: serde_json::Value,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PayoutInProgressWebhookEvent {
    pub business_id: String,
    pub data: serde_json::Value,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PayoutOnHoldWebhookEvent {
    pub business_id: String,
    pub data: serde_json::Value,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PayoutSuccessWebhookEvent {
    pub business_id: String,
    pub data: serde_json::Value,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ProductCreatedWebhookEvent {
    pub business_id: String,
    pub data: serde_json::Value,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ProductUpdatedWebhookEvent {
    pub business_id: String,
    pub data: serde_json::Value,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct RefundFailedWebhookEvent {
    pub business_id: String,
    pub data: Box<crate::models::Refund>,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct RefundSucceededWebhookEvent {
    pub business_id: String,
    pub data: Box<crate::models::Refund>,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SubscriptionActiveWebhookEvent {
    pub business_id: String,
    pub data: serde_json::Value,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SubscriptionCancelledWebhookEvent {
    pub business_id: String,
    pub data: serde_json::Value,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SubscriptionExpiredWebhookEvent {
    pub business_id: String,
    pub data: serde_json::Value,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SubscriptionFailedWebhookEvent {
    pub business_id: String,
    pub data: serde_json::Value,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SubscriptionOnHoldWebhookEvent {
    pub business_id: String,
    pub data: serde_json::Value,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SubscriptionPastDueWebhookEvent {
    pub business_id: String,
    pub data: serde_json::Value,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SubscriptionPausedWebhookEvent {
    pub business_id: String,
    pub data: serde_json::Value,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SubscriptionPaymentMethodInactiveWebhookEvent {
    pub business_id: String,
    pub data: serde_json::Value,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SubscriptionPlanChangedWebhookEvent {
    pub business_id: String,
    pub data: serde_json::Value,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SubscriptionReactivatedWebhookEvent {
    pub business_id: String,
    pub data: serde_json::Value,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SubscriptionRenewedWebhookEvent {
    pub business_id: String,
    pub data: serde_json::Value,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SubscriptionUnpausedWebhookEvent {
    pub business_id: String,
    pub data: serde_json::Value,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SubscriptionUpcomingResumeWebhookEvent {
    pub business_id: String,
    pub data: serde_json::Value,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SubscriptionUpdatePaymentMethodWebhookEvent {
    pub business_id: String,
    pub data: serde_json::Value,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SubscriptionUpdatedWebhookEvent {
    pub business_id: String,
    pub data: serde_json::Value,
    pub timestamp: String,
    pub r#type: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct HeaderRetrieveResponse {
    pub headers: std::collections::HashMap<String, String>,
    pub sensitive: Vec<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum WebhookEventType {
    #[serde(rename = "payment.succeeded")]
    PaymentSucceeded,
    #[serde(rename = "payment.failed")]
    PaymentFailed,
    #[serde(rename = "payment.processing")]
    PaymentProcessing,
    #[serde(rename = "payment.cancelled")]
    PaymentCancelled,
    #[serde(rename = "refund.succeeded")]
    RefundSucceeded,
    #[serde(rename = "refund.failed")]
    RefundFailed,
    #[serde(rename = "dispute.opened")]
    DisputeOpened,
    #[serde(rename = "dispute.expired")]
    DisputeExpired,
    #[serde(rename = "dispute.accepted")]
    DisputeAccepted,
    #[serde(rename = "dispute.cancelled")]
    DisputeCancelled,
    #[serde(rename = "dispute.challenged")]
    DisputeChallenged,
    #[serde(rename = "dispute.won")]
    DisputeWon,
    #[serde(rename = "dispute.lost")]
    DisputeLost,
    #[serde(rename = "subscription.active")]
    SubscriptionActive,
    #[serde(rename = "subscription.renewed")]
    SubscriptionRenewed,
    #[serde(rename = "subscription.on_hold")]
    SubscriptionOnHold,
    #[serde(rename = "subscription.past_due")]
    SubscriptionPastDue,
    #[serde(rename = "subscription.paused")]
    SubscriptionPaused,
    #[serde(rename = "subscription.unpaused")]
    SubscriptionUnpaused,
    #[serde(rename = "subscription.cancelled")]
    SubscriptionCancelled,
    #[serde(rename = "subscription.failed")]
    SubscriptionFailed,
    #[serde(rename = "subscription.expired")]
    SubscriptionExpired,
    #[serde(rename = "subscription.plan_changed")]
    SubscriptionPlanChanged,
    #[serde(rename = "subscription.updated")]
    SubscriptionUpdated,
    #[serde(rename = "subscription.update_payment_method")]
    SubscriptionUpdatePaymentMethod,
    #[serde(rename = "subscription.payment_method_inactive")]
    SubscriptionPaymentMethodInactive,
    #[serde(rename = "subscription.upcoming_resume")]
    SubscriptionUpcomingResume,
    #[serde(rename = "invoice.finalized")]
    InvoiceFinalized,
    #[serde(rename = "invoice.sent")]
    InvoiceSent,
    #[serde(rename = "invoice.paid")]
    InvoicePaid,
    #[serde(rename = "invoice.payment_failed")]
    InvoicePaymentFailed,
    #[serde(rename = "invoice.past_due")]
    InvoicePastDue,
    #[serde(rename = "invoice.reopened")]
    InvoiceReopened,
    #[serde(rename = "invoice.voided")]
    InvoiceVoided,
    #[serde(rename = "invoice.marked_uncollectable")]
    InvoiceMarkedUncollectable,
    #[serde(rename = "license_key.created")]
    LicenseKeyCreated,
    #[serde(rename = "payout.created")]
    PayoutCreated,
    #[serde(rename = "payout.on_hold")]
    PayoutOnHold,
    #[serde(rename = "payout.in_progress")]
    PayoutInProgress,
    #[serde(rename = "payout.failed")]
    PayoutFailed,
    #[serde(rename = "payout.success")]
    PayoutSuccess,
    #[serde(rename = "credit.added")]
    CreditAdded,
    #[serde(rename = "credit.deducted")]
    CreditDeducted,
    #[serde(rename = "credit.expired")]
    CreditExpired,
    #[serde(rename = "credit.rolled_over")]
    CreditRolledOver,
    #[serde(rename = "credit.rollover_forfeited")]
    CreditRolloverForfeited,
    #[serde(rename = "credit.overage_charged")]
    CreditOverageCharged,
    #[serde(rename = "credit.overage_reset")]
    CreditOverageReset,
    #[serde(rename = "credit.manual_adjustment")]
    CreditManualAdjustment,
    #[serde(rename = "credit.balance_low")]
    CreditBalanceLow,
    #[serde(rename = "credit.auto_top_up.succeeded")]
    CreditAutoTopUpSucceeded,
    #[serde(rename = "credit.auto_top_up.failed")]
    CreditAutoTopUpFailed,
    #[serde(rename = "abandoned_checkout.detected")]
    AbandonedCheckoutDetected,
    #[serde(rename = "abandoned_checkout.recovered")]
    AbandonedCheckoutRecovered,
    #[serde(rename = "checkout_session.blocked")]
    CheckoutSessionBlocked,
    #[serde(rename = "checkout_session.created")]
    CheckoutSessionCreated,
    #[serde(rename = "checkout_session.updated")]
    CheckoutSessionUpdated,
    #[serde(rename = "checkout_session.expired")]
    CheckoutSessionExpired,
    #[serde(rename = "customer.created")]
    CustomerCreated,
    #[serde(rename = "customer.updated")]
    CustomerUpdated,
    #[serde(rename = "product.created")]
    ProductCreated,
    #[serde(rename = "product.updated")]
    ProductUpdated,
    #[serde(rename = "discount.created")]
    DiscountCreated,
    #[serde(rename = "discount.updated")]
    DiscountUpdated,
    #[serde(rename = "discount.deleted")]
    DiscountDeleted,
    #[serde(rename = "subscription.reactivated")]
    SubscriptionReactivated,
    #[serde(rename = "dunning.started")]
    DunningStarted,
    #[serde(rename = "dunning.recovered")]
    DunningRecovered,
    #[serde(rename = "entitlement_grant.created")]
    EntitlementGrantCreated,
    #[serde(rename = "entitlement_grant.delivered")]
    EntitlementGrantDelivered,
    #[serde(rename = "entitlement_grant.failed")]
    EntitlementGrantFailed,
    #[serde(rename = "entitlement_grant.revoked")]
    EntitlementGrantRevoked,
    #[serde(other)]
    Unknown,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct WebhookPayload {
    pub business_id: String,
    pub data: serde_json::Value,
    pub timestamp: String,
    pub r#type: Box<crate::models::WebhookEventType>,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Event {
    pub business_id: String,
    pub customer_id: String,
    pub event_id: String,
    pub event_name: String,
    pub timestamp: String,
    pub metadata: Option<std::collections::HashMap<String, serde_json::Value>>,
}

#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct EventInput {
    pub customer_id: String,
    pub event_id: String,
    pub event_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<String>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UsageEventIngestResponse {
    pub ingested_count: i64,
}

#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum Conjunction {
    #[serde(rename = "and")]
    And,
    #[serde(rename = "or")]
    Or,
    #[default]
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum FilterOperator {
    #[serde(rename = "equals")]
    Equals,
    #[serde(rename = "not_equals")]
    NotEquals,
    #[serde(rename = "greater_than")]
    GreaterThan,
    #[serde(rename = "greater_than_or_equals")]
    GreaterThanOrEquals,
    #[serde(rename = "less_than")]
    LessThan,
    #[serde(rename = "less_than_or_equals")]
    LessThanOrEquals,
    #[serde(rename = "contains")]
    Contains,
    #[serde(rename = "does_not_contain")]
    DoesNotContain,
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum FilterType {
    List(Vec<serde_json::Value>),
    List2(Vec<crate::models::MeterFilter>),
}

impl Default for FilterType {
    fn default() -> Self {
        Self::List(Default::default())
    }
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Meter {
    pub id: String,
    pub aggregation: Box<crate::models::MeterAggregation>,
    pub business_id: String,
    pub created_at: String,
    pub event_name: String,
    pub measurement_unit: String,
    pub name: String,
    pub updated_at: String,
    pub description: Option<String>,
    pub filter: Option<Box<crate::models::MeterFilter>>,
}

#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct MeterAggregation {
    pub r#type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct MeterFilter {
    pub clauses: Box<crate::models::FilterType>,
    pub conjunction: Box<crate::models::Conjunction>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BalanceLedgerEntry {
    pub id: String,
    pub amount: i64,
    pub business_id: String,
    pub created_at: String,
    pub currency: Box<crate::models::Currency>,
    pub event_type: String,
    pub is_credit: bool,
    pub usd_equivalent_amount: i64,
    pub after_balance: Option<i64>,
    pub before_balance: Option<i64>,
    pub description: Option<String>,
    pub payout_id: Option<String>,
    pub reference_object_id: Option<String>,
}

#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct AutoTopUpRequest {
    pub enabled: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credits: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_refills_per_period: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub threshold: Option<String>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AutoTopUpResponse {
    pub enabled: bool,
    pub credits: Option<String>,
    pub max_refills_per_period: Option<i64>,
    pub threshold: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum CbbOverageBehavior {
    #[serde(rename = "forgive_at_reset")]
    ForgiveAtReset,
    #[serde(rename = "invoice_at_billing")]
    InvoiceAtBilling,
    #[serde(rename = "carry_deficit")]
    CarryDeficit,
    #[serde(rename = "carry_deficit_auto_repay")]
    CarryDeficitAutoRepay,
    #[serde(other)]
    Unknown,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreditEntitlement {
    pub id: String,
    pub business_id: String,
    pub created_at: String,
    pub name: String,
    pub overage_behavior: Box<crate::models::CbbOverageBehavior>,
    pub overage_enabled: bool,
    pub precision: i64,
    pub rollover_enabled: bool,
    pub unit: String,
    pub updated_at: String,
    pub currency: Option<Box<crate::models::Currency>>,
    pub description: Option<String>,
    pub expires_after_days: Option<i64>,
    pub max_rollover_count: Option<i64>,
    pub overage_limit: Option<i64>,
    pub price_per_unit: Option<String>,
    pub rollover_percentage: Option<i64>,
    pub rollover_timeframe_count: Option<i64>,
    pub rollover_timeframe_interval: Option<Box<crate::models::TimeInterval>>,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreditEntitlementTranslation {
    pub locale: Box<crate::models::Locale>,
    pub updated_at: String,
    pub name: Option<String>,
    pub unit: Option<String>,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreditEntitlementTranslationsListResponse {
    pub items: Vec<crate::models::CreditEntitlementTranslation>,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreditLedgerEntry {
    pub id: String,
    pub amount: String,
    pub balance_after: String,
    pub balance_before: String,
    pub brand_id: String,
    pub business_id: String,
    pub created_at: String,
    pub credit_entitlement_id: String,
    pub customer_id: String,
    pub is_credit: bool,
    pub metadata: Box<crate::models::Metadata>,
    pub overage_after: String,
    pub overage_before: String,
    pub transaction_type: String,
    pub description: Option<String>,
    pub grant_id: Option<String>,
    pub reference_id: Option<String>,
    pub reference_type: Option<String>,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CustomerCreditBalance {
    pub id: String,
    pub balance: String,
    pub created_at: String,
    pub credit_entitlement_id: String,
    pub customer_id: String,
    pub overage: String,
    pub updated_at: String,
    pub last_transaction_at: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum LedgerEntryType {
    #[serde(rename = "credit")]
    Credit,
    #[serde(rename = "debit")]
    Debit,
    #[serde(other)]
    Unknown,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BalanceCreateLedgerEntryResponse {
    pub id: String,
    pub amount: String,
    pub balance_after: String,
    pub balance_before: String,
    pub created_at: String,
    pub credit_entitlement_id: String,
    pub customer_id: String,
    pub entry_type: Box<crate::models::LedgerEntryType>,
    pub is_credit: bool,
    pub metadata: Box<crate::models::Metadata>,
    pub overage_after: String,
    pub overage_before: String,
    pub grant_id: Option<String>,
    pub reason: Option<String>,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BalanceListGrantsResponse {
    pub id: String,
    pub created_at: String,
    pub credit_entitlement_id: String,
    pub customer_id: String,
    pub initial_amount: String,
    pub is_expired: bool,
    pub is_rolled_over: bool,
    pub remaining_amount: String,
    pub rollover_count: i64,
    pub source_type: String,
    pub updated_at: String,
    pub expires_at: Option<String>,
    pub metadata: Option<Box<crate::models::Metadata>>,
    pub parent_grant_id: Option<String>,
    pub source_id: Option<String>,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Entitlement {
    pub id: String,
    pub business_id: String,
    pub created_at: String,
    pub integration_config: Box<crate::models::IntegrationConfigResponse>,
    pub integration_type: Box<crate::models::EntitlementIntegrationType>,
    pub is_active: bool,
    pub metadata: Box<crate::models::Metadata>,
    pub name: String,
    pub updated_at: String,
    pub description: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum EntitlementIntegrationType {
    #[serde(rename = "discord")]
    Discord,
    #[serde(rename = "telegram")]
    Telegram,
    #[serde(rename = "github")]
    GitHub,
    #[serde(rename = "figma")]
    Figma,
    #[serde(rename = "framer")]
    Framer,
    #[serde(rename = "notion")]
    Notion,
    #[serde(rename = "digital_files")]
    DigitalFiles,
    #[serde(rename = "license_key")]
    LicenseKey,
    #[serde(rename = "feature_flag")]
    FeatureFlag,
    #[serde(other)]
    Unknown,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Feature {
    pub feature_id: String,
    pub feature_type: Box<crate::models::FeatureType>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum FeatureType {
    #[serde(rename = "boolean")]
    Boolean,
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum GitHubPermission {
    #[serde(rename = "pull")]
    Pull,
    #[serde(rename = "push")]
    Push,
    #[serde(rename = "admin")]
    Admin,
    #[serde(rename = "maintain")]
    Maintain,
    #[serde(rename = "triage")]
    Triage,
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum IntegrationConfig {
    Variant0(serde_json::Value),
    Variant1(serde_json::Value),
    Variant2(serde_json::Value),
    Variant3(serde_json::Value),
    Variant4(serde_json::Value),
    Variant5(serde_json::Value),
    Variant6(serde_json::Value),
    Variant7(serde_json::Value),
    Variant8(serde_json::Value),
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum IntegrationConfigResponse {
    Variant0(serde_json::Value),
    Variant1(serde_json::Value),
    Variant2(serde_json::Value),
    Variant3(serde_json::Value),
    Variant4(serde_json::Value),
    Variant5(serde_json::Value),
    Variant6(serde_json::Value),
    Variant7(serde_json::Value),
    Variant8(serde_json::Value),
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EntitlementTranslation {
    pub locale: Box<crate::models::Locale>,
    pub updated_at: String,
    pub activation_message: Option<String>,
    pub description: Option<String>,
    pub instructions: Option<String>,
    pub name: Option<String>,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EntitlementTranslationsListResponse {
    pub items: Vec<crate::models::EntitlementTranslation>,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct FileUploadResponse {
    pub file_id: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EntitlementGrant {
    pub id: String,
    pub brand_id: String,
    pub business_id: String,
    pub created_at: String,
    pub customer_id: String,
    pub entitlement_id: String,
    pub integration_type: Box<crate::models::EntitlementIntegrationType>,
    pub metadata: Box<crate::models::Metadata>,
    pub status: String,
    pub updated_at: String,
    pub delivered_at: Option<String>,
    pub digital_product_delivery: Option<Box<crate::models::DigitalProductDelivery>>,
    pub error_code: Option<String>,
    pub error_message: Option<String>,
    pub feature: Option<Box<crate::models::Feature>>,
    pub license_key: Option<Box<crate::models::LicenseKeyGrant>>,
    pub oauth_expires_at: Option<String>,
    pub oauth_url: Option<String>,
    pub payment_id: Option<String>,
    pub revocation_reason: Option<String>,
    pub revoked_at: Option<String>,
    pub subscription_id: Option<String>,
}

#[non_exhaustive]
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct LicenseKeyGrant {
    pub id: String,
    pub activations_used: i64,
    pub key: String,
    pub status: Box<crate::models::LicenseKeyStatus>,
    pub activations_limit: Option<i64>,
    pub expires_at: Option<String>,
    pub external_license_id: Option<String>,
}

impl std::fmt::Debug for LicenseKeyGrant {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LicenseKeyGrant")
            .field("id", &self.id)
            .field("activations_used", &self.activations_used)
            .field("key", &"[REDACTED]")
            .field("status", &self.status)
            .field("activations_limit", &self.activations_limit)
            .field("expires_at", &self.expires_at)
            .field("external_license_id", &self.external_license_id)
            .finish()
    }
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ProductCollection {
    pub id: String,
    pub brand_id: String,
    pub created_at: String,
    pub groups: Vec<crate::models::ProductCollectionGroupResponse>,
    pub name: String,
    pub updated_at: String,
    pub description: Option<String>,
    pub effective_at_on_downgrade: Option<String>,
    pub effective_at_on_upgrade: Option<String>,
    pub image: Option<String>,
    pub on_payment_failure: Option<String>,
    pub proration_billing_mode_on_downgrade: Option<String>,
    pub proration_billing_mode_on_upgrade: Option<String>,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ProductCollectionListResponse {
    pub id: String,
    pub brand_id: String,
    pub created_at: String,
    pub name: String,
    pub products_count: i64,
    pub updated_at: String,
    pub description: Option<String>,
    pub image: Option<String>,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ProductCollectionUnarchiveResponse {
    pub collection_id: String,
    pub excluded_product_ids: Vec<String>,
    pub message: String,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ProductCollectionUpdateImagesResponse {
    pub url: String,
    pub image_id: Option<String>,
}

#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct GroupProduct {
    pub product_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<bool>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct ProductCollectionGroupDetails {
    pub products: Vec<crate::models::GroupProduct>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<bool>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ProductCollectionGroupResponse {
    pub group_id: String,
    pub products: Vec<crate::models::ProductCollectionProduct>,
    pub status: bool,
    pub group_name: Option<String>,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ProductCollectionProduct {
    pub id: String,
    pub addons_count: i64,
    pub files_count: i64,
    pub has_credit_entitlements: bool,
    pub is_recurring: bool,
    pub license_key_enabled: bool,
    pub meters_count: i64,
    pub product_id: String,
    pub status: bool,
    pub currency: Option<Box<crate::models::Currency>>,
    pub description: Option<String>,
    pub name: Option<String>,
    pub price: Option<i64>,
    pub price_detail: Option<Box<crate::models::Price>>,
    pub tax_category: Option<Box<crate::models::TaxCategory>>,
    pub tax_inclusive: Option<bool>,
}

pub type ItemCreateResponse = Vec<crate::models::ProductCollectionProduct>;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum ModerationCategory {
    #[serde(rename = "violent_crimes")]
    ViolentCrimes,
    #[serde(rename = "sex_related_crimes")]
    SexRelatedCrimes,
    #[serde(rename = "child_sexual_exploitation")]
    ChildSexualExploitation,
    #[serde(rename = "suicide_and_self_harm")]
    SuicideAndSelfHarm,
    #[serde(rename = "indiscriminate_weapons")]
    IndiscriminateWeapons,
    #[serde(rename = "intellectual_property")]
    IntellectualProperty,
    #[serde(rename = "defamation")]
    Defamation,
    #[serde(rename = "non_violent_crimes")]
    NonViolentCrimes,
    #[serde(rename = "hate")]
    Hate,
    #[serde(rename = "privacy")]
    Privacy,
    #[serde(rename = "specialized_advice")]
    SpecializedAdvice,
    #[serde(rename = "sexual_content")]
    SexualContent,
    #[serde(rename = "non_consensual_intimate_imagery")]
    NonConsensualIntimateImagery,
    #[serde(rename = "minor_coded_language")]
    MinorCodedLanguage,
    #[serde(rename = "real_person_likeness")]
    RealPersonLikeness,
    #[serde(rename = "living_artist_style")]
    LivingArtistStyle,
    #[serde(rename = "prompt_injection")]
    PromptInjection,
    #[serde(other)]
    Unknown,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ModerationCategoryProvenance {
    pub child_sexual_exploitation: Box<crate::models::ModerationProvenance>,
    pub defamation: Box<crate::models::ModerationProvenance>,
    pub hate: Box<crate::models::ModerationProvenance>,
    pub indiscriminate_weapons: Box<crate::models::ModerationProvenance>,
    pub intellectual_property: Box<crate::models::ModerationProvenance>,
    pub living_artist_style: Box<crate::models::ModerationProvenance>,
    pub minor_coded_language: Box<crate::models::ModerationProvenance>,
    pub non_consensual_intimate_imagery: Box<crate::models::ModerationProvenance>,
    pub non_violent_crimes: Box<crate::models::ModerationProvenance>,
    pub privacy: Box<crate::models::ModerationProvenance>,
    pub prompt_injection: Box<crate::models::ModerationProvenance>,
    pub real_person_likeness: Box<crate::models::ModerationProvenance>,
    pub sex_related_crimes: Box<crate::models::ModerationProvenance>,
    pub sexual_content: Box<crate::models::ModerationProvenance>,
    pub specialized_advice: Box<crate::models::ModerationProvenance>,
    pub suicide_and_self_harm: Box<crate::models::ModerationProvenance>,
    pub violent_crimes: Box<crate::models::ModerationProvenance>,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ModerationCategoryScores {
    pub child_sexual_exploitation: f64,
    pub defamation: f64,
    pub hate: f64,
    pub indiscriminate_weapons: f64,
    pub intellectual_property: f64,
    pub living_artist_style: f64,
    pub minor_coded_language: f64,
    pub non_consensual_intimate_imagery: f64,
    pub non_violent_crimes: f64,
    pub privacy: f64,
    pub prompt_injection: f64,
    pub real_person_likeness: f64,
    pub sex_related_crimes: f64,
    pub sexual_content: f64,
    pub specialized_advice: f64,
    pub suicide_and_self_harm: f64,
    pub violent_crimes: f64,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum ModerationDecision {
    #[serde(rename = "allow")]
    Allow,
    #[serde(rename = "flag")]
    Flag,
    #[serde(rename = "deny")]
    Deny,
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum ModerationProvenance {
    #[serde(rename = "targeted")]
    Targeted,
    #[serde(rename = "broad")]
    Broad,
    #[serde(other)]
    Unknown,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ModerationRetrieveUsageResponse {
    pub daily: Vec<serde_json::Value>,
    pub screens_to_next_block: i64,
    pub test_screens: Option<serde_json::Value>,
    pub unbilled_screens: i64,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ModerationScreenResponse {
    pub categories: Box<crate::models::ModerationCategoryScores>,
    pub compound_triggered: bool,
    pub decision: Box<crate::models::ModerationDecision>,
    pub latency_ms: i64,
    pub mock: bool,
    pub normalized_applied: bool,
    pub notes: Vec<String>,
    pub passes: i64,
    pub provenance: Box<crate::models::ModerationCategoryProvenance>,
    pub request_id: Option<String>,
    pub triggered: Vec<crate::models::ModerationCategory>,
}

#[non_exhaustive]
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct AppInstallationRetrieveSettingsResponse {
    pub action_needed: bool,
    pub app_id: String,
    pub installation_id: String,
    pub invalid_keys: Vec<String>,
    pub secrets: serde_json::Value,
    pub values: serde_json::Value,
    pub live_manifest_version: Option<i64>,
    pub manifest_version: Option<i64>,
    pub updated_at: Option<String>,
}

impl std::fmt::Debug for AppInstallationRetrieveSettingsResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AppInstallationRetrieveSettingsResponse")
            .field("action_needed", &self.action_needed)
            .field("app_id", &self.app_id)
            .field("installation_id", &self.installation_id)
            .field("invalid_keys", &self.invalid_keys)
            .field("secrets", &"[REDACTED]")
            .field("values", &self.values)
            .field("live_manifest_version", &self.live_manifest_version)
            .field("manifest_version", &self.manifest_version)
            .field("updated_at", &self.updated_at)
            .finish()
    }
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AuditEntry {
    pub id: String,
    pub action: String,
    pub actor: serde_json::Value,
    pub category: String,
    pub changes: serde_json::Value,
    pub context: serde_json::Value,
    pub created_at: String,
    pub device: serde_json::Value,
    pub ip: serde_json::Value,
    pub log: String,
    pub object_ids: Vec<String>,
    pub request: serde_json::Value,
    pub status: String,
    pub summary: String,
    pub surface: String,
    pub error: Option<serde_json::Value>,
    pub response: Option<serde_json::Value>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum CredentialKind {
    #[serde(rename = "api_key")]
    APIKey,
    #[serde(rename = "oauth")]
    OAuth,
    #[serde(rename = "workload")]
    Workload,
    #[serde(other)]
    Unknown,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct MeCredential {
    pub allowed_cidrs: Vec<String>,
    pub scopes: Vec<String>,
    pub r#type: Box<crate::models::CredentialKind>,
    pub id: Option<String>,
    pub created_at: Option<String>,
    pub expires_at: Option<String>,
    pub name: Option<String>,
    pub never_expires: Option<bool>,
}

#[non_exhaustive]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct MeResponse {
    pub business_id: String,
    pub credential: Box<crate::models::MeCredential>,
    pub live_mode: bool,
    pub business_name: Option<String>,
}

/// The event of a webhook.
#[derive(Debug, Clone, serde::Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum WebhookEvent {
    /// `abandoned_checkout.detected`
    AbandonedCheckoutDetected(Box<crate::models::AbandonedCheckoutDetectedWebhookEvent>),
    /// `abandoned_checkout.recovered`
    AbandonedCheckoutRecovered(Box<crate::models::AbandonedCheckoutRecoveredWebhookEvent>),
    /// `checkout_session.blocked`
    CheckoutSessionBlocked(Box<crate::models::CheckoutSessionBlockedWebhookEvent>),
    /// `checkout_session.created`
    CheckoutSessionCreated(Box<crate::models::CheckoutSessionCreatedWebhookEvent>),
    /// `checkout_session.expired`
    CheckoutSessionExpired(Box<crate::models::CheckoutSessionExpiredWebhookEvent>),
    /// `checkout_session.updated`
    CheckoutSessionUpdated(Box<crate::models::CheckoutSessionUpdatedWebhookEvent>),
    /// `credit.added`
    CreditAdded(Box<crate::models::CreditAddedWebhookEvent>),
    /// `credit.auto_top_up.failed`
    CreditAutoTopUpFailed(Box<crate::models::CreditAutoTopUpFailedWebhookEvent>),
    /// `credit.auto_top_up.succeeded`
    CreditAutoTopUpSucceeded(Box<crate::models::CreditAutoTopUpSucceededWebhookEvent>),
    /// `credit.balance_low`
    CreditBalanceLow(Box<crate::models::CreditBalanceLowWebhookEvent>),
    /// `credit.deducted`
    CreditDeducted(Box<crate::models::CreditDeductedWebhookEvent>),
    /// `credit.expired`
    CreditExpired(Box<crate::models::CreditExpiredWebhookEvent>),
    /// `credit.manual_adjustment`
    CreditManualAdjustment(Box<crate::models::CreditManualAdjustmentWebhookEvent>),
    /// `credit.overage_charged`
    CreditOverageCharged(Box<crate::models::CreditOverageChargedWebhookEvent>),
    /// `credit.overage_reset`
    CreditOverageReset(Box<crate::models::CreditOverageResetWebhookEvent>),
    /// `credit.rolled_over`
    CreditRolledOver(Box<crate::models::CreditRolledOverWebhookEvent>),
    /// `credit.rollover_forfeited`
    CreditRolloverForfeited(Box<crate::models::CreditRolloverForfeitedWebhookEvent>),
    /// `customer.created`
    CustomerCreated(Box<crate::models::CustomerCreatedWebhookEvent>),
    /// `customer.updated`
    CustomerUpdated(Box<crate::models::CustomerUpdatedWebhookEvent>),
    /// `discount.created`
    DiscountCreated(Box<crate::models::DiscountCreatedWebhookEvent>),
    /// `discount.deleted`
    DiscountDeleted(Box<crate::models::DiscountDeletedWebhookEvent>),
    /// `discount.updated`
    DiscountUpdated(Box<crate::models::DiscountUpdatedWebhookEvent>),
    /// `dispute.accepted`
    DisputeAccepted(Box<crate::models::DisputeAcceptedWebhookEvent>),
    /// `dispute.cancelled`
    DisputeCancelled(Box<crate::models::DisputeCancelledWebhookEvent>),
    /// `dispute.challenged`
    DisputeChallenged(Box<crate::models::DisputeChallengedWebhookEvent>),
    /// `dispute.expired`
    DisputeExpired(Box<crate::models::DisputeExpiredWebhookEvent>),
    /// `dispute.lost`
    DisputeLost(Box<crate::models::DisputeLostWebhookEvent>),
    /// `dispute.opened`
    DisputeOpened(Box<crate::models::DisputeOpenedWebhookEvent>),
    /// `dispute.won`
    DisputeWon(Box<crate::models::DisputeWonWebhookEvent>),
    /// `dunning.recovered`
    DunningRecovered(Box<crate::models::DunningRecoveredWebhookEvent>),
    /// `dunning.started`
    DunningStarted(Box<crate::models::DunningStartedWebhookEvent>),
    /// `entitlement_grant.created`
    EntitlementGrantCreated(Box<crate::models::EntitlementGrantCreatedWebhookEvent>),
    /// `entitlement_grant.delivered`
    EntitlementGrantDelivered(Box<crate::models::EntitlementGrantDeliveredWebhookEvent>),
    /// `entitlement_grant.failed`
    EntitlementGrantFailed(Box<crate::models::EntitlementGrantFailedWebhookEvent>),
    /// `entitlement_grant.revoked`
    EntitlementGrantRevoked(Box<crate::models::EntitlementGrantRevokedWebhookEvent>),
    /// `invoice.finalized`
    InvoiceFinalized(Box<crate::models::InvoiceFinalizedWebhookEvent>),
    /// `invoice.marked_uncollectable`
    InvoiceMarkedUncollectable(Box<crate::models::InvoiceMarkedUncollectableWebhookEvent>),
    /// `invoice.paid`
    InvoicePaid(Box<crate::models::InvoicePaidWebhookEvent>),
    /// `invoice.past_due`
    InvoicePastDue(Box<crate::models::InvoicePastDueWebhookEvent>),
    /// `invoice.payment_failed`
    InvoicePaymentFailed(Box<crate::models::InvoicePaymentFailedWebhookEvent>),
    /// `invoice.reopened`
    InvoiceReopened(Box<crate::models::InvoiceReopenedWebhookEvent>),
    /// `invoice.sent`
    InvoiceSent(Box<crate::models::InvoiceSentWebhookEvent>),
    /// `invoice.voided`
    InvoiceVoided(Box<crate::models::InvoiceVoidedWebhookEvent>),
    /// `license_key.created`
    LicenseKeyCreated(Box<crate::models::LicenseKeyCreatedWebhookEvent>),
    /// `payment.cancelled`
    PaymentCancelled(Box<crate::models::PaymentCancelledWebhookEvent>),
    /// `payment.failed`
    PaymentFailed(Box<crate::models::PaymentFailedWebhookEvent>),
    /// `payment.processing`
    PaymentProcessing(Box<crate::models::PaymentProcessingWebhookEvent>),
    /// `payment.succeeded`
    PaymentSucceeded(Box<crate::models::PaymentSucceededWebhookEvent>),
    /// `payout.created`
    PayoutCreated(Box<crate::models::PayoutCreatedWebhookEvent>),
    /// `payout.failed`
    PayoutFailed(Box<crate::models::PayoutFailedWebhookEvent>),
    /// `payout.in_progress`
    PayoutInProgress(Box<crate::models::PayoutInProgressWebhookEvent>),
    /// `payout.on_hold`
    PayoutOnHold(Box<crate::models::PayoutOnHoldWebhookEvent>),
    /// `payout.success`
    PayoutSuccess(Box<crate::models::PayoutSuccessWebhookEvent>),
    /// `product.created`
    ProductCreated(Box<crate::models::ProductCreatedWebhookEvent>),
    /// `product.updated`
    ProductUpdated(Box<crate::models::ProductUpdatedWebhookEvent>),
    /// `refund.failed`
    RefundFailed(Box<crate::models::RefundFailedWebhookEvent>),
    /// `refund.succeeded`
    RefundSucceeded(Box<crate::models::RefundSucceededWebhookEvent>),
    /// `subscription.active`
    SubscriptionActive(Box<crate::models::SubscriptionActiveWebhookEvent>),
    /// `subscription.cancelled`
    SubscriptionCancelled(Box<crate::models::SubscriptionCancelledWebhookEvent>),
    /// `subscription.expired`
    SubscriptionExpired(Box<crate::models::SubscriptionExpiredWebhookEvent>),
    /// `subscription.failed`
    SubscriptionFailed(Box<crate::models::SubscriptionFailedWebhookEvent>),
    /// `subscription.on_hold`
    SubscriptionOnHold(Box<crate::models::SubscriptionOnHoldWebhookEvent>),
    /// `subscription.past_due`
    SubscriptionPastDue(Box<crate::models::SubscriptionPastDueWebhookEvent>),
    /// `subscription.paused`
    SubscriptionPaused(Box<crate::models::SubscriptionPausedWebhookEvent>),
    /// `subscription.payment_method_inactive`
    SubscriptionPaymentMethodInactive(
        Box<crate::models::SubscriptionPaymentMethodInactiveWebhookEvent>,
    ),
    /// `subscription.plan_changed`
    SubscriptionPlanChanged(Box<crate::models::SubscriptionPlanChangedWebhookEvent>),
    /// `subscription.reactivated`
    SubscriptionReactivated(Box<crate::models::SubscriptionReactivatedWebhookEvent>),
    /// `subscription.renewed`
    SubscriptionRenewed(Box<crate::models::SubscriptionRenewedWebhookEvent>),
    /// `subscription.unpaused`
    SubscriptionUnpaused(Box<crate::models::SubscriptionUnpausedWebhookEvent>),
    /// `subscription.upcoming_resume`
    SubscriptionUpcomingResume(Box<crate::models::SubscriptionUpcomingResumeWebhookEvent>),
    /// `subscription.update_payment_method`
    SubscriptionUpdatePaymentMethod(
        Box<crate::models::SubscriptionUpdatePaymentMethodWebhookEvent>,
    ),
    /// `subscription.updated`
    SubscriptionUpdated(Box<crate::models::SubscriptionUpdatedWebhookEvent>),
    /// An event with a `type` that this version of the library does not know, as it arrived.
    Unknown(serde_json::Value),
}

impl<'de> serde::Deserialize<'de> for WebhookEvent {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use serde::de::Error as _;

        let value = serde_json::Value::deserialize(deserializer)?;
        let event = match value["type"].as_str() {
            Some("abandoned_checkout.detected") => {
                serde_json::from_value(value).map(Self::AbandonedCheckoutDetected)
            }
            Some("abandoned_checkout.recovered") => {
                serde_json::from_value(value).map(Self::AbandonedCheckoutRecovered)
            }
            Some("checkout_session.blocked") => {
                serde_json::from_value(value).map(Self::CheckoutSessionBlocked)
            }
            Some("checkout_session.created") => {
                serde_json::from_value(value).map(Self::CheckoutSessionCreated)
            }
            Some("checkout_session.expired") => {
                serde_json::from_value(value).map(Self::CheckoutSessionExpired)
            }
            Some("checkout_session.updated") => {
                serde_json::from_value(value).map(Self::CheckoutSessionUpdated)
            }
            Some("credit.added") => serde_json::from_value(value).map(Self::CreditAdded),
            Some("credit.auto_top_up.failed") => {
                serde_json::from_value(value).map(Self::CreditAutoTopUpFailed)
            }
            Some("credit.auto_top_up.succeeded") => {
                serde_json::from_value(value).map(Self::CreditAutoTopUpSucceeded)
            }
            Some("credit.balance_low") => serde_json::from_value(value).map(Self::CreditBalanceLow),
            Some("credit.deducted") => serde_json::from_value(value).map(Self::CreditDeducted),
            Some("credit.expired") => serde_json::from_value(value).map(Self::CreditExpired),
            Some("credit.manual_adjustment") => {
                serde_json::from_value(value).map(Self::CreditManualAdjustment)
            }
            Some("credit.overage_charged") => {
                serde_json::from_value(value).map(Self::CreditOverageCharged)
            }
            Some("credit.overage_reset") => {
                serde_json::from_value(value).map(Self::CreditOverageReset)
            }
            Some("credit.rolled_over") => serde_json::from_value(value).map(Self::CreditRolledOver),
            Some("credit.rollover_forfeited") => {
                serde_json::from_value(value).map(Self::CreditRolloverForfeited)
            }
            Some("customer.created") => serde_json::from_value(value).map(Self::CustomerCreated),
            Some("customer.updated") => serde_json::from_value(value).map(Self::CustomerUpdated),
            Some("discount.created") => serde_json::from_value(value).map(Self::DiscountCreated),
            Some("discount.deleted") => serde_json::from_value(value).map(Self::DiscountDeleted),
            Some("discount.updated") => serde_json::from_value(value).map(Self::DiscountUpdated),
            Some("dispute.accepted") => serde_json::from_value(value).map(Self::DisputeAccepted),
            Some("dispute.cancelled") => serde_json::from_value(value).map(Self::DisputeCancelled),
            Some("dispute.challenged") => {
                serde_json::from_value(value).map(Self::DisputeChallenged)
            }
            Some("dispute.expired") => serde_json::from_value(value).map(Self::DisputeExpired),
            Some("dispute.lost") => serde_json::from_value(value).map(Self::DisputeLost),
            Some("dispute.opened") => serde_json::from_value(value).map(Self::DisputeOpened),
            Some("dispute.won") => serde_json::from_value(value).map(Self::DisputeWon),
            Some("dunning.recovered") => serde_json::from_value(value).map(Self::DunningRecovered),
            Some("dunning.started") => serde_json::from_value(value).map(Self::DunningStarted),
            Some("entitlement_grant.created") => {
                serde_json::from_value(value).map(Self::EntitlementGrantCreated)
            }
            Some("entitlement_grant.delivered") => {
                serde_json::from_value(value).map(Self::EntitlementGrantDelivered)
            }
            Some("entitlement_grant.failed") => {
                serde_json::from_value(value).map(Self::EntitlementGrantFailed)
            }
            Some("entitlement_grant.revoked") => {
                serde_json::from_value(value).map(Self::EntitlementGrantRevoked)
            }
            Some("invoice.finalized") => serde_json::from_value(value).map(Self::InvoiceFinalized),
            Some("invoice.marked_uncollectable") => {
                serde_json::from_value(value).map(Self::InvoiceMarkedUncollectable)
            }
            Some("invoice.paid") => serde_json::from_value(value).map(Self::InvoicePaid),
            Some("invoice.past_due") => serde_json::from_value(value).map(Self::InvoicePastDue),
            Some("invoice.payment_failed") => {
                serde_json::from_value(value).map(Self::InvoicePaymentFailed)
            }
            Some("invoice.reopened") => serde_json::from_value(value).map(Self::InvoiceReopened),
            Some("invoice.sent") => serde_json::from_value(value).map(Self::InvoiceSent),
            Some("invoice.voided") => serde_json::from_value(value).map(Self::InvoiceVoided),
            Some("license_key.created") => {
                serde_json::from_value(value).map(Self::LicenseKeyCreated)
            }
            Some("payment.cancelled") => serde_json::from_value(value).map(Self::PaymentCancelled),
            Some("payment.failed") => serde_json::from_value(value).map(Self::PaymentFailed),
            Some("payment.processing") => {
                serde_json::from_value(value).map(Self::PaymentProcessing)
            }
            Some("payment.succeeded") => serde_json::from_value(value).map(Self::PaymentSucceeded),
            Some("payout.created") => serde_json::from_value(value).map(Self::PayoutCreated),
            Some("payout.failed") => serde_json::from_value(value).map(Self::PayoutFailed),
            Some("payout.in_progress") => serde_json::from_value(value).map(Self::PayoutInProgress),
            Some("payout.on_hold") => serde_json::from_value(value).map(Self::PayoutOnHold),
            Some("payout.success") => serde_json::from_value(value).map(Self::PayoutSuccess),
            Some("product.created") => serde_json::from_value(value).map(Self::ProductCreated),
            Some("product.updated") => serde_json::from_value(value).map(Self::ProductUpdated),
            Some("refund.failed") => serde_json::from_value(value).map(Self::RefundFailed),
            Some("refund.succeeded") => serde_json::from_value(value).map(Self::RefundSucceeded),
            Some("subscription.active") => {
                serde_json::from_value(value).map(Self::SubscriptionActive)
            }
            Some("subscription.cancelled") => {
                serde_json::from_value(value).map(Self::SubscriptionCancelled)
            }
            Some("subscription.expired") => {
                serde_json::from_value(value).map(Self::SubscriptionExpired)
            }
            Some("subscription.failed") => {
                serde_json::from_value(value).map(Self::SubscriptionFailed)
            }
            Some("subscription.on_hold") => {
                serde_json::from_value(value).map(Self::SubscriptionOnHold)
            }
            Some("subscription.past_due") => {
                serde_json::from_value(value).map(Self::SubscriptionPastDue)
            }
            Some("subscription.paused") => {
                serde_json::from_value(value).map(Self::SubscriptionPaused)
            }
            Some("subscription.payment_method_inactive") => {
                serde_json::from_value(value).map(Self::SubscriptionPaymentMethodInactive)
            }
            Some("subscription.plan_changed") => {
                serde_json::from_value(value).map(Self::SubscriptionPlanChanged)
            }
            Some("subscription.reactivated") => {
                serde_json::from_value(value).map(Self::SubscriptionReactivated)
            }
            Some("subscription.renewed") => {
                serde_json::from_value(value).map(Self::SubscriptionRenewed)
            }
            Some("subscription.unpaused") => {
                serde_json::from_value(value).map(Self::SubscriptionUnpaused)
            }
            Some("subscription.upcoming_resume") => {
                serde_json::from_value(value).map(Self::SubscriptionUpcomingResume)
            }
            Some("subscription.update_payment_method") => {
                serde_json::from_value(value).map(Self::SubscriptionUpdatePaymentMethod)
            }
            Some("subscription.updated") => {
                serde_json::from_value(value).map(Self::SubscriptionUpdated)
            }
            Some(_) => Ok(Self::Unknown(value)),
            None => return Err(D::Error::missing_field("type")),
        };
        event.map_err(D::Error::custom)
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DefaultPageNumberPagination<T> {
    pub items: Vec<T>,
    #[serde(flatten)]
    pub extra: std::collections::HashMap<String, serde_json::Value>,
    #[serde(skip)]
    pagination_context: Option<crate::pagination::PaginationContext>,
}

impl<T> DefaultPageNumberPagination<T> {
    pub(crate) fn set_pagination_context(&mut self, context: crate::pagination::PaginationContext) {
        self.pagination_context = Some(context);
    }
}

impl<T: serde::de::DeserializeOwned> DefaultPageNumberPagination<T> {
    pub async fn get_next_page(&self) -> crate::error::Result<Option<Self>> {
        if self.items.is_empty() {
            return Ok(None);
        }
        let Some(context) = self.pagination_context.as_ref() else {
            return Ok(None);
        };
        let current = context.int_param("page_number");
        let next_context = context.with_param("page_number", serde_json::Value::from(current + 1));
        let mut next: Self = next_context.fetch().await?;
        next.pagination_context = Some(next_context);
        Ok(Some(next))
    }
}

impl<T: serde::de::DeserializeOwned + Clone> DefaultPageNumberPagination<T> {
    pub fn into_stream(self) -> impl futures::Stream<Item = crate::error::Result<T>> {
        futures::stream::unfold(Some((self, 0usize)), |state| async move {
            let (page, index) = state?;
            if index < page.items.len() {
                let item = page.items[index].clone();
                return Some((Ok(item), Some((page, index + 1))));
            }
            match page.get_next_page().await {
                Ok(Some(next)) if !next.items.is_empty() => {
                    let item = next.items[0].clone();
                    Some((Ok(item), Some((next, 1))))
                }
                Ok(_) => None,
                Err(error) => Some((Err(error), None)),
            }
        })
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CursorPagePagination<T> {
    pub data: Vec<T>,
    #[serde(flatten)]
    pub extra: std::collections::HashMap<String, serde_json::Value>,
    #[serde(skip)]
    pagination_context: Option<crate::pagination::PaginationContext>,
}

impl<T> CursorPagePagination<T> {
    pub(crate) fn set_pagination_context(&mut self, context: crate::pagination::PaginationContext) {
        self.pagination_context = Some(context);
    }
}

impl<T: serde::de::DeserializeOwned> CursorPagePagination<T> {
    pub async fn get_next_page(&self) -> crate::error::Result<Option<Self>> {
        if self.data.is_empty() {
            return Ok(None);
        }
        if let Some(true) = self.extra.get("done").and_then(|value| value.as_bool()) {
            return Ok(None);
        }
        let Some(cursor) = self
            .extra
            .get("iterator")
            .and_then(|value| value.as_str())
            .filter(|value| !value.is_empty())
        else {
            return Ok(None);
        };
        let Some(context) = self.pagination_context.as_ref() else {
            return Ok(None);
        };
        let next_context = context.with_param("iterator", serde_json::Value::from(cursor));
        let mut next: Self = next_context.fetch().await?;
        next.pagination_context = Some(next_context);
        Ok(Some(next))
    }
}

impl<T: serde::de::DeserializeOwned + Clone> CursorPagePagination<T> {
    pub fn into_stream(self) -> impl futures::Stream<Item = crate::error::Result<T>> {
        futures::stream::unfold(Some((self, 0usize)), |state| async move {
            let (page, index) = state?;
            if index < page.data.len() {
                let item = page.data[index].clone();
                return Some((Ok(item), Some((page, index + 1))));
            }
            match page.get_next_page().await {
                Ok(Some(next)) if !next.data.is_empty() => {
                    let item = next.data[0].clone();
                    Some((Ok(item), Some((next, 1))))
                }
                Ok(_) => None,
                Err(error) => Some((Err(error), None)),
            }
        })
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ItemsCursorPagination<T> {
    pub items: Vec<T>,
    #[serde(flatten)]
    pub extra: std::collections::HashMap<String, serde_json::Value>,
    #[serde(skip)]
    pagination_context: Option<crate::pagination::PaginationContext>,
}

impl<T> ItemsCursorPagination<T> {
    pub(crate) fn set_pagination_context(&mut self, context: crate::pagination::PaginationContext) {
        self.pagination_context = Some(context);
    }
}

impl<T: serde::de::DeserializeOwned> ItemsCursorPagination<T> {
    pub async fn get_next_page(&self) -> crate::error::Result<Option<Self>> {
        if self.items.is_empty() {
            return Ok(None);
        }
        let Some(cursor) = self
            .extra
            .get("next_cursor")
            .and_then(|value| value.as_str())
            .filter(|value| !value.is_empty())
        else {
            return Ok(None);
        };
        let Some(context) = self.pagination_context.as_ref() else {
            return Ok(None);
        };
        let next_context = context.with_param("cursor", serde_json::Value::from(cursor));
        let mut next: Self = next_context.fetch().await?;
        next.pagination_context = Some(next_context);
        Ok(Some(next))
    }
}

impl<T: serde::de::DeserializeOwned + Clone> ItemsCursorPagination<T> {
    pub fn into_stream(self) -> impl futures::Stream<Item = crate::error::Result<T>> {
        futures::stream::unfold(Some((self, 0usize)), |state| async move {
            let (page, index) = state?;
            if index < page.items.len() {
                let item = page.items[index].clone();
                return Some((Ok(item), Some((page, index + 1))));
            }
            match page.get_next_page().await {
                Ok(Some(next)) if !next.items.is_empty() => {
                    let item = next.items[0].clone();
                    Some((Ok(item), Some((next, 1))))
                }
                Ok(_) => None,
                Err(error) => Some((Err(error), None)),
            }
        })
    }
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CheckoutSessionsCreateParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_cart: Option<Vec<crate::models::ProductItemReq>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed_payment_method_types: Option<Vec<crate::models::PaymentMethodTypes>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_address: Option<Box<crate::models::CheckoutSessionBillingAddress>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_currency: Option<Box<crate::models::Currency>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cancel_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confirm: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_fields: Option<Vec<crate::models::CustomField>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer: Option<Box<crate::models::CustomerRequest>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_business_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customization: Option<Box<crate::models::CheckoutSessionCustomization>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_codes: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feature_flags: Option<Box<crate::models::CheckoutSessionFlags>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub force_3ds: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mandate_min_amount_inr_paise: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Box<crate::models::Metadata>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minimal_address: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_method_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_collection_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub return_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_expires_in_minutes: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_link: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show_saved_payment_methods: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription_data: Option<Box<crate::models::SubscriptionData>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_id: Option<String>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PaymentsCreateParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing: Option<Box<crate::models::BillingAddress>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer: Option<Box<crate::models::CustomerRequest>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_cart: Option<Vec<crate::models::OneTimeProductCartItem>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub adaptive_currency_fees_inclusive: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed_payment_method_types: Option<Vec<crate::models::PaymentMethodTypes>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_currency: Option<Box<crate::models::Currency>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_business_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_codes: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub force_3ds: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Box<crate::models::Metadata>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_link: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_method_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redirect_immediately: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub require_phone_number: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub return_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_link: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show_saved_payment_methods: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_id: Option<String>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SubscriptionsCreateParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing: Option<Box<crate::models::BillingAddress>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer: Option<Box<crate::models::CustomerRequest>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub addons: Option<Vec<crate::models::AttachAddon>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed_payment_method_types: Option<Vec<crate::models::PaymentMethodTypes>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_currency: Option<Box<crate::models::Currency>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_business_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_codes: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub force_3ds: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mandate_min_amount_inr_paise: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Box<crate::models::Metadata>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on_demand: Option<Box<crate::models::OnDemandSubscription>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub one_time_product_cart: Option<Vec<crate::models::OneTimeProductCartItem>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_link: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_method_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redirect_immediately: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub require_phone_number: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub return_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_link: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show_saved_payment_methods: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trial_period_days: Option<i64>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

/// `None` keeps a field. `Some(None)` sends `null`, which clears a field that can be empty.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SubscriptionsUpdateParamsCreditEntitlementCartItem {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credit_entitlement_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub auto_top_up: Option<Option<Box<crate::models::AutoTopUpRequest>>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub credits_amount: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub expires_after_days: Option<Option<i64>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub low_balance_threshold_percent: Option<Option<i64>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub max_rollover_count: Option<Option<i64>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub overage_enabled: Option<Option<bool>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub overage_limit: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub rollover_enabled: Option<Option<bool>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub rollover_percentage: Option<Option<i64>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub rollover_timeframe_count: Option<Option<i64>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub rollover_timeframe_interval: Option<Option<Box<crate::models::TimeInterval>>>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SubscriptionsUpdateParamsDisableOnDemand {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_billing_date: Option<String>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

/// `None` keeps a field. `Some(None)` sends `null`, which clears a field that can be empty.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SubscriptionsUpdateParams {
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub billing: Option<Option<Box<crate::models::BillingAddress>>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub cancel_at_next_billing_date: Option<Option<bool>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub cancel_reason: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub cancellation_comment: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub cancellation_feedback: Option<Option<Box<crate::models::CancellationFeedback>>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub credit_entitlement_cart:
        Option<Option<Vec<crate::models::SubscriptionsUpdateParamsCreditEntitlementCartItem>>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub customer_business_name: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub customer_name: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub disable_on_demand:
        Option<Option<Box<crate::models::SubscriptionsUpdateParamsDisableOnDemand>>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub metadata: Option<Option<Box<crate::models::Metadata>>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub next_billing_date: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub pause: Option<Option<bool>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub pause_at_next_billing_date: Option<Option<bool>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub resumes_at: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub status: Option<Option<Box<crate::models::SubscriptionStatus>>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub subscription_period_count: Option<Option<i64>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub subscription_period_interval: Option<Option<Box<crate::models::TimeInterval>>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub tax_id: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub usage_threshold_amount: Option<Option<i64>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub usage_threshold_failure_action:
        Option<Option<Box<crate::models::UsageThresholdFailureAction>>>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SubscriptionsChangePlanParamsInvoice {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub collection_method: Option<Box<crate::models::CollectionMethod>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub finalize: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_terms: Option<serde_json::Value>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SubscriptionsChangePlanParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proration_billing_mode: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub adaptive_currency_fees_inclusive: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub addons: Option<Vec<crate::models::AttachAddon>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cancel_older_payment_link: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cancel_scheduled_change_plan: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub collect_via_payment_link: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credit: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_codes: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effective_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invoice: Option<Box<crate::models::SubscriptionsChangePlanParamsInvoice>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Box<crate::models::Metadata>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on_payment_failure: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub return_url: Option<String>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SubscriptionsChargeParamsCustomerBalanceConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_customer_credits_purchase: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_customer_credits_usage: Option<bool>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SubscriptionsChargeParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_price: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub adaptive_currency_fees_inclusive: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_balance_config:
        Option<Box<crate::models::SubscriptionsChargeParamsCustomerBalanceConfig>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Box<crate::models::Metadata>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_currency: Option<Box<crate::models::Currency>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_description: Option<String>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SubscriptionsStartTrialParamsBillingAddress {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<Box<crate::models::CountryCode>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub street: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zipcode: Option<String>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SubscriptionsStartTrialParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub collection_method: Option<Box<crate::models::CollectionMethod>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<Box<crate::models::Currency>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_address: Option<Box<crate::models::SubscriptionsStartTrialParamsBillingAddress>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_method_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_terms: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub review_required: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trial_period_days: Option<i64>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct InvoicesCreateParamsBillingAddress {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<Box<crate::models::CountryCode>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub street: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zipcode: Option<String>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct InvoicesCreateParamsDunning {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reminders_enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offsets_days: Option<Vec<i64>>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct InvoicesCreateParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub collection_method: Option<Box<crate::models::CollectionMethod>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<Box<crate::models::Currency>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<serde_json::Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_address: Option<Box<crate::models::InvoicesCreateParamsBillingAddress>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cc_emails: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_email: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_ids: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub due_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dunning: Option<Box<crate::models::InvoicesCreateParamsDunning>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memo: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Box<crate::models::Metadata>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_method_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_terms: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub review_required: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_id: Option<String>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

/// `None` keeps a field. `Some(None)` sends `null`, which clears a field that can be empty.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct InvoicesUpdateParamsBillingAddress {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<Box<crate::models::CountryCode>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub city: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub state: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub street: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub zipcode: Option<Option<String>>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

/// `None` keeps a field. `Some(None)` sends `null`, which clears a field that can be empty.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct InvoicesUpdateParamsDunning {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reminders_enabled: Option<bool>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub offsets_days: Option<Option<Vec<i64>>>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

/// `None` keeps a field. `Some(None)` sends `null`, which clears a field that can be empty.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct InvoicesUpdateParams {
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub billing_address: Option<Option<Box<crate::models::InvoicesUpdateParamsBillingAddress>>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub cc_emails: Option<Option<Vec<String>>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub collection_method: Option<Option<Box<crate::models::CollectionMethod>>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub currency: Option<Option<Box<crate::models::Currency>>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub customer_email: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub customer_id: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub discount_ids: Option<Option<Vec<String>>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub due_at: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub dunning: Option<Option<Box<crate::models::InvoicesUpdateParamsDunning>>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub items: Option<Option<Vec<serde_json::Value>>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub memo: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub metadata: Option<Option<Box<crate::models::Metadata>>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub payment_method_id: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub payment_terms: Option<Option<serde_json::Value>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub review_required: Option<Option<bool>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub tax_id: Option<Option<String>>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct InvoicesAddNoteParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct InvoicesFinalizeParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cc_emails: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_email: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub send: Option<bool>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct InvoicesPreviewParamsBillingAddress {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<Box<crate::models::CountryCode>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub street: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zipcode: Option<String>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct InvoicesPreviewParamsDunning {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reminders_enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offsets_days: Option<Vec<i64>>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct InvoicesPreviewParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub collection_method: Option<Box<crate::models::CollectionMethod>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<Box<crate::models::Currency>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<serde_json::Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_address: Option<Box<crate::models::InvoicesPreviewParamsBillingAddress>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cc_emails: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_email: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_ids: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub due_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dunning: Option<Box<crate::models::InvoicesPreviewParamsDunning>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memo: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Box<crate::models::Metadata>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_method_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_terms: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub review_required: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_id: Option<String>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct InvoicesUpdateDunningParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offsets_days: Option<Vec<i64>>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct LicensesActivateParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub license_key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

impl std::fmt::Debug for LicensesActivateParams {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LicensesActivateParams")
            .field(
                "license_key",
                &self.license_key.as_ref().map(|_| "[REDACTED]"),
            )
            .field("name", &self.name)
            .finish()
    }
}

#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct LicensesDeactivateParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub license_key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub license_key_instance_id: Option<String>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

impl std::fmt::Debug for LicensesDeactivateParams {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LicensesDeactivateParams")
            .field(
                "license_key",
                &self.license_key.as_ref().map(|_| "[REDACTED]"),
            )
            .field("license_key_instance_id", &self.license_key_instance_id)
            .finish()
    }
}

#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct LicensesValidateParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub license_key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub license_key_instance_id: Option<String>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

impl std::fmt::Debug for LicensesValidateParams {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LicensesValidateParams")
            .field(
                "license_key",
                &self.license_key.as_ref().map(|_| "[REDACTED]"),
            )
            .field("license_key_instance_id", &self.license_key_instance_id)
            .finish()
    }
}

#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct LicenseKeysCreateParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activations_limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_license_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription_id: Option<String>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

impl std::fmt::Debug for LicenseKeysCreateParams {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LicenseKeysCreateParams")
            .field("customer_id", &self.customer_id)
            .field("key", &self.key.as_ref().map(|_| "[REDACTED]"))
            .field("product_id", &self.product_id)
            .field("activations_limit", &self.activations_limit)
            .field("expires_at", &self.expires_at)
            .field("external_license_id", &self.external_license_id)
            .field("subscription_id", &self.subscription_id)
            .finish()
    }
}

/// `None` keeps a field. `Some(None)` sends `null`, which clears a field that can be empty.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct LicenseKeysUpdateParams {
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub activations_limit: Option<Option<i64>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub disabled: Option<Option<bool>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub expires_at: Option<Option<String>>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct LicenseKeyInstancesUpdateParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CustomersCreateParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Box<crate::models::Metadata>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preferred_locale: Option<Box<crate::models::Locale>>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

impl std::fmt::Debug for CustomersCreateParams {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CustomersCreateParams")
            .field("email", &self.email)
            .field("name", &self.name)
            .field("metadata", &self.metadata)
            .field(
                "phone_number",
                &self.phone_number.as_ref().map(|_| "[REDACTED]"),
            )
            .field("preferred_locale", &self.preferred_locale)
            .finish()
    }
}

/// `None` keeps a field. `Some(None)` sends `null`, which clears a field that can be empty.
#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CustomersUpdateParams {
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub email: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub metadata: Option<Option<Box<crate::models::Metadata>>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub name: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub phone_number: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub preferred_locale: Option<Option<Box<crate::models::Locale>>>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

impl std::fmt::Debug for CustomersUpdateParams {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CustomersUpdateParams")
            .field("email", &self.email)
            .field("metadata", &self.metadata)
            .field("name", &self.name)
            .field(
                "phone_number",
                &self.phone_number.as_ref().map(|_| "[REDACTED]"),
            )
            .field("preferred_locale", &self.preferred_locale)
            .finish()
    }
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CustomersWalletsLedgerEntriesCreateParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<Box<crate::models::Currency>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entry_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idempotency_key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct BlocklistCustomersNotesCreateParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct BlocklistCustomersNotesUpdateParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RefundsCreateParamsItemsItem {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub item_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_inclusive: Option<bool>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RefundsCreateParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<Box<crate::models::Currency>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<crate::models::RefundsCreateParamsItemsItem>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Box<crate::models::Metadata>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct DisputesChallengeParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub files: Option<Vec<crate::models::EvidenceFileInput>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_service_details: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason_to_win: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remarks: Option<String>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ProductsCreateParamsDigitalProductDelivery {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ProductsCreateParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price: Option<Box<crate::models::Price>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_category: Option<Box<crate::models::TaxCategory>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub addons: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub brand_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credit_entitlements: Option<Vec<crate::models::AttachCreditEntitlement>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub digital_product_delivery:
        Option<Box<crate::models::ProductsCreateParamsDigitalProductDelivery>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entitlements: Option<Vec<crate::models::AttachProductEntitlement>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub license_key_activation_message: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub license_key_activations_limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub license_key_duration: Option<Box<crate::models::LicenseKeyDuration>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub license_key_enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Box<crate::models::Metadata>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pricing_mode: Option<Box<crate::models::PricingMode>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub receipt_note: Option<String>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

/// `None` keeps a field. `Some(None)` sends `null`, which clears a field that can be empty.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ProductsUpdateParamsDigitalProductDelivery {
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub external_url: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub files: Option<Option<Vec<String>>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub instructions: Option<Option<String>>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

/// `None` keeps a field. `Some(None)` sends `null`, which clears a field that can be empty.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ProductsUpdateParams {
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub addons: Option<Option<Vec<String>>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub brand_id: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub credit_entitlements: Option<Option<Vec<crate::models::AttachCreditEntitlement>>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub description: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub digital_product_delivery:
        Option<Option<Box<crate::models::ProductsUpdateParamsDigitalProductDelivery>>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub entitlements: Option<Option<Vec<crate::models::AttachProductEntitlement>>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub image_id: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub license_key_activation_message: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub license_key_activations_limit: Option<Option<i64>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub license_key_duration: Option<Option<Box<crate::models::LicenseKeyDuration>>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub license_key_enabled: Option<Option<bool>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub metadata: Option<Option<Box<crate::models::Metadata>>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub name: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub price: Option<Option<Box<crate::models::Price>>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub pricing_mode: Option<Option<Box<crate::models::PricingMode>>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub receipt_note: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub tax_category: Option<Option<Box<crate::models::TaxCategory>>>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ProductsUpdateFilesParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_name: Option<String>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

/// `None` keeps a field. `Some(None)` sends `null`, which clears a field that can be empty.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ProductsTranslationsUpdateParams {
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub description: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub name: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub receipt_note: Option<Option<String>>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ProductsShortLinksCreateParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub static_checkout_params: Option<std::collections::HashMap<String, String>>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ProductsLocalizedPricesCreateParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<Box<crate::models::Currency>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<Box<crate::models::CountryCode>>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

/// `None` keeps a field. `Some(None)` sends `null`, which clears a field that can be empty.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ProductsLocalizedPricesUpdateParams {
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub amount: Option<Option<i64>>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct DiscountsCreateParamsCurrencyOptionsItem {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<Box<crate::models::Currency>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_default: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_amount_possible: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minimum_subtotal: Option<i64>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct DiscountsCreateParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<Box<crate::models::DiscountType>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency_options: Option<Vec<crate::models::DiscountsCreateParamsCurrencyOptionsItem>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_eligibility: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Box<crate::models::Metadata>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub per_customer_usage_limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preserve_on_plan_change: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub restricted_to: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub starts_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription_cycles: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage_limit: Option<i64>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

/// `None` keeps a field. `Some(None)` sends `null`, which clears a field that can be empty.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct DiscountsUpdateParamsCurrencyOptionsItem {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<Box<crate::models::Currency>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_default: Option<bool>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub max_amount_possible: Option<Option<i64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minimum_subtotal: Option<i64>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

/// `None` keeps a field. `Some(None)` sends `null`, which clears a field that can be empty.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct DiscountsUpdateParams {
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub amount: Option<Option<i64>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub code: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub currency_options:
        Option<Option<Vec<crate::models::DiscountsUpdateParamsCurrencyOptionsItem>>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub customer_eligibility: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub expires_at: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub metadata: Option<Option<Box<crate::models::Metadata>>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub name: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub per_customer_usage_limit: Option<Option<i64>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub preserve_on_plan_change: Option<Option<bool>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub restricted_to: Option<Option<Vec<String>>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub starts_at: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub subscription_cycles: Option<Option<i64>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub r#type: Option<Option<Box<crate::models::DiscountType>>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub usage_limit: Option<Option<i64>>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct DiscountsCustomersAttachParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_ids: Option<Vec<String>>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AddonsCreateParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<Box<crate::models::Currency>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_category: Option<Box<crate::models::TaxCategory>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_quantity: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_quantity: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_tiers: Option<Vec<crate::models::AddonPriceTier>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pricing_model: Option<Box<crate::models::AddonPricingModel>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trial_billing: Option<Box<crate::models::AddonTrialBilling>>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

/// `None` keeps a field. `Some(None)` sends `null`, which clears a field that can be empty.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AddonsUpdateParams {
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub currency: Option<Option<Box<crate::models::Currency>>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub description: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub image_id: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub max_quantity: Option<Option<i64>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub min_quantity: Option<Option<i64>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub name: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub price: Option<Option<i64>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub price_tiers: Option<Option<Vec<crate::models::AddonPriceTier>>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub pricing_model: Option<Option<Box<crate::models::AddonPricingModel>>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub tax_category: Option<Option<Box<crate::models::TaxCategory>>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub trial_billing: Option<Option<Box<crate::models::AddonTrialBilling>>>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

/// `None` keeps a field. `Some(None)` sends `null`, which clears a field that can be empty.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AddonsTranslationsUpdateParams {
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub description: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub name: Option<Option<String>>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct BrandsCreateParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub statement_descriptor: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub support_email: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

/// `None` keeps a field. `Some(None)` sends `null`, which clears a field that can be empty.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct BrandsUpdateParams {
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub description: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub image_id: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub name: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub statement_descriptor: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub support_email: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub url: Option<Option<String>>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct BrandsArchiveParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub move_products_to: Option<String>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

/// `None` keeps a field. `Some(None)` sends `null`, which clears a field that can be empty.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct BrandsPoliciesUpdateParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub terms_of_service: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub privacy_policy: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub refund_policy: Option<Option<String>>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WebhooksCreateParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter_types: Option<Vec<crate::models::WebhookEventType>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headers: Option<std::collections::HashMap<String, String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idempotency_key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::HashMap<String, String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rate_limit: Option<i64>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

impl std::fmt::Debug for WebhooksCreateParams {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WebhooksCreateParams")
            .field("url", &self.url)
            .field("description", &self.description)
            .field("disabled", &self.disabled)
            .field("filter_types", &self.filter_types)
            .field("headers", &self.headers.as_ref().map(|_| "[REDACTED]"))
            .field("idempotency_key", &self.idempotency_key)
            .field("metadata", &self.metadata)
            .field("rate_limit", &self.rate_limit)
            .finish()
    }
}

/// `None` keeps a field. `Some(None)` sends `null`, which clears a field that can be empty.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WebhooksUpdateParams {
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub description: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub disabled: Option<Option<bool>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_types: Option<Option<Vec<crate::models::WebhookEventType>>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub metadata: Option<Option<std::collections::HashMap<String, String>>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub rate_limit: Option<Option<i64>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub url: Option<Option<String>>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WebhooksHeadersUpdateParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headers: Option<std::collections::HashMap<String, String>>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

impl std::fmt::Debug for WebhooksHeadersUpdateParams {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WebhooksHeadersUpdateParams")
            .field("headers", &self.headers.as_ref().map(|_| "[REDACTED]"))
            .finish()
    }
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UsageEventsIngestParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub events: Option<Vec<crate::models::EventInput>>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MetersCreateParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aggregation: Option<Box<crate::models::MeterAggregation>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub measurement_unit: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<Box<crate::models::MeterFilter>>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

/// `None` keeps a field. `Some(None)` sends `null`, which clears a field that can be empty.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MetersUpdateParams {
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub description: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub measurement_unit: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub name: Option<Option<String>>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

/// `None` keeps a field. `Some(None)` sends `null`, which clears a field that can be empty.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MetersTranslationsUpdateParams {
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub description: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub name: Option<Option<String>>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreditEntitlementsCreateParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overage_enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub precision: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rollover_enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<Box<crate::models::Currency>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_after_days: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_rollover_count: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overage_behavior: Option<Box<crate::models::CbbOverageBehavior>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overage_limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_per_unit: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rollover_percentage: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rollover_timeframe_count: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rollover_timeframe_interval: Option<Box<crate::models::TimeInterval>>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

/// `None` keeps a field. `Some(None)` sends `null`, which clears a field that can be empty.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreditEntitlementsUpdateParams {
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub currency: Option<Option<Box<crate::models::Currency>>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub description: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub expires_after_days: Option<Option<i64>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub max_rollover_count: Option<Option<i64>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub name: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub overage_behavior: Option<Option<Box<crate::models::CbbOverageBehavior>>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub overage_enabled: Option<Option<bool>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub overage_limit: Option<Option<i64>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub price_per_unit: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub rollover_enabled: Option<Option<bool>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub rollover_percentage: Option<Option<i64>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub rollover_timeframe_count: Option<Option<i64>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub rollover_timeframe_interval: Option<Option<Box<crate::models::TimeInterval>>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub unit: Option<Option<String>>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

/// `None` keeps a field. `Some(None)` sends `null`, which clears a field that can be empty.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreditEntitlementsTranslationsUpdateParams {
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub name: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub unit: Option<Option<String>>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CreditEntitlementsBalancesCreateLedgerEntryParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entry_type: Option<Box<crate::models::LedgerEntryType>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idempotency_key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Box<crate::models::Metadata>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EntitlementsCreateParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub integration_config: Option<Box<crate::models::IntegrationConfig>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub integration_type: Option<Box<crate::models::EntitlementIntegrationType>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Box<crate::models::Metadata>>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

/// `None` keeps a field. `Some(None)` sends `null`, which clears a field that can be empty.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EntitlementsUpdateParams {
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub description: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub integration_config: Option<Option<Box<crate::models::IntegrationConfig>>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub metadata: Option<Option<Box<crate::models::Metadata>>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub name: Option<Option<String>>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

/// `None` keeps a field. `Some(None)` sends `null`, which clears a field that can be empty.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EntitlementsTranslationsUpdateParams {
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub activation_message: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub description: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub instructions: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub name: Option<Option<String>>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EntitlementsGrantsCreateParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription_id: Option<String>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

/// `None` keeps a field. `Some(None)` sends `null`, which clears a field that can be empty.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EntitlementsGrantsUpdateParamsLicenseKey {
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub external_license_id: Option<Option<String>>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

/// `None` keeps a field. `Some(None)` sends `null`, which clears a field that can be empty.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EntitlementsGrantsUpdateParams {
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub license_key: Option<Option<Box<crate::models::EntitlementsGrantsUpdateParamsLicenseKey>>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub subscription_id: Option<Option<String>>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EntitlementsGrantsFulfillLicenseKeyParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activations_limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

impl std::fmt::Debug for EntitlementsGrantsFulfillLicenseKeyParams {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EntitlementsGrantsFulfillLicenseKeyParams")
            .field("key", &self.key.as_ref().map(|_| "[REDACTED]"))
            .field("activations_limit", &self.activations_limit)
            .field("expires_at", &self.expires_at)
            .finish()
    }
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ProductCollectionsCreateParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub groups: Option<Vec<crate::models::ProductCollectionGroupDetails>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub brand_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effective_at_on_downgrade: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effective_at_on_upgrade: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on_payment_failure: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proration_billing_mode_on_downgrade: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proration_billing_mode_on_upgrade: Option<String>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

/// `None` keeps a field. `Some(None)` sends `null`, which clears a field that can be empty.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ProductCollectionsUpdateParams {
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub brand_id: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub description: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub effective_at_on_downgrade: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub effective_at_on_upgrade: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub group_order: Option<Option<Vec<String>>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub image_id: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub name: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub on_payment_failure: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub proration_billing_mode_on_downgrade: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub proration_billing_mode_on_upgrade: Option<Option<String>>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

/// `None` keeps a field. `Some(None)` sends `null`, which clears a field that can be empty.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ProductCollectionsTranslationsUpdateParams {
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub description: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub name: Option<Option<String>>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ProductCollectionsGroupsCreateParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub products: Option<Vec<crate::models::GroupProduct>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<bool>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

/// `None` keeps a field. `Some(None)` sends `null`, which clears a field that can be empty.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ProductCollectionsGroupsUpdateParams {
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub group_name: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub product_order: Option<Option<Vec<String>>>,
    #[serde(
        default,
        deserialize_with = "crate::nullable::deserialize",
        skip_serializing_if = "Option::is_none"
    )]
    pub status: Option<Option<bool>>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ProductCollectionsGroupsItemsCreateParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub products: Option<Vec<crate::models::GroupProduct>>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ProductCollectionsGroupsItemsUpdateParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<bool>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ModerationScreenParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[doc(hidden)]
    #[serde(skip)]
    pub _non_exhaustive: (),
}

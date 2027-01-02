/// Puts each parameter into `template` as one path segment.
fn build_path(template: &str, params: &[(&str, &str)]) -> crate::error::Result<String> {
    let mut path = template.to_string();
    for &(name, value) in params {
        // `.` and `..` are not valid values.
        if matches!(value, "." | "..") {
            return Err(crate::error::Error::Config(format!(
                "path parameter `{name}` cannot be `{value}`"
            )));
        }
        let placeholder = format!("{{{}}}", name);
        path = path.replace(&placeholder, &encode_path_segment(value));
    }
    Ok(path)
}

fn encode_path_segment(segment: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut encoded = String::new();
    for byte in segment.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            encoded.push(byte as char);
        } else {
            encoded.push('%');
            encoded.push(HEX[(byte >> 4) as usize] as char);
            encoded.push(HEX[(byte & 0x0F) as usize] as char);
        }
    }
    encoded
}

/// Sends the key of the caller. Without one, the client adds a new key before the first attempt.
fn set_idempotency_key(
    request: reqwest::RequestBuilder,
    key: Option<String>,
) -> reqwest::RequestBuilder {
    match key.filter(|key| !key.is_empty()) {
        Some(key) => request.header("X-Idempotency-Key", key),
        None => request,
    }
}

impl crate::Client {
    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn checkout_sessions(&self) -> CheckoutSessionsResource {
        CheckoutSessionsResource {
            client: self.clone(),
        }
    }

    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn payments(&self) -> PaymentsResource {
        PaymentsResource {
            client: self.clone(),
        }
    }

    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn subscriptions(&self) -> SubscriptionsResource {
        SubscriptionsResource {
            client: self.clone(),
        }
    }

    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn invoices(&self) -> InvoicesResource {
        InvoicesResource {
            client: self.clone(),
        }
    }

    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn licenses(&self) -> LicensesResource {
        LicensesResource {
            client: self.clone(),
        }
    }

    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn license_keys(&self) -> LicenseKeysResource {
        LicenseKeysResource {
            client: self.clone(),
        }
    }

    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn license_key_instances(&self) -> LicenseKeyInstancesResource {
        LicenseKeyInstancesResource {
            client: self.clone(),
        }
    }

    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn customers(&self) -> CustomersResource {
        CustomersResource {
            client: self.clone(),
        }
    }

    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn blocklist(&self) -> BlocklistResource {
        BlocklistResource {
            client: self.clone(),
        }
    }

    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn refunds(&self) -> RefundsResource {
        RefundsResource {
            client: self.clone(),
        }
    }

    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn disputes(&self) -> DisputesResource {
        DisputesResource {
            client: self.clone(),
        }
    }

    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn payouts(&self) -> PayoutsResource {
        PayoutsResource {
            client: self.clone(),
        }
    }

    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn products(&self) -> ProductsResource {
        ProductsResource {
            client: self.clone(),
        }
    }

    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn misc(&self) -> MiscResource {
        MiscResource {
            client: self.clone(),
        }
    }

    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn discounts(&self) -> DiscountsResource {
        DiscountsResource {
            client: self.clone(),
        }
    }

    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn addons(&self) -> AddonsResource {
        AddonsResource {
            client: self.clone(),
        }
    }

    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn brands(&self) -> BrandsResource {
        BrandsResource {
            client: self.clone(),
        }
    }

    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn webhooks(&self) -> WebhooksResource {
        WebhooksResource {
            client: self.clone(),
        }
    }

    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn webhook_events(&self) -> WebhookEventsResource {
        WebhookEventsResource {
            client: self.clone(),
        }
    }

    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn usage_events(&self) -> UsageEventsResource {
        UsageEventsResource {
            client: self.clone(),
        }
    }

    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn meters(&self) -> MetersResource {
        MetersResource {
            client: self.clone(),
        }
    }

    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn balances(&self) -> BalancesResource {
        BalancesResource {
            client: self.clone(),
        }
    }

    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn credit_entitlements(&self) -> CreditEntitlementsResource {
        CreditEntitlementsResource {
            client: self.clone(),
        }
    }

    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn entitlements(&self) -> EntitlementsResource {
        EntitlementsResource {
            client: self.clone(),
        }
    }

    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn product_collections(&self) -> ProductCollectionsResource {
        ProductCollectionsResource {
            client: self.clone(),
        }
    }

    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn moderation(&self) -> ModerationResource {
        ModerationResource {
            client: self.clone(),
        }
    }

    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn app_installation(&self) -> AppInstallationResource {
        AppInstallationResource {
            client: self.clone(),
        }
    }

    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn audit_logs(&self) -> AuditLogsResource {
        AuditLogsResource {
            client: self.clone(),
        }
    }

    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn security_history(&self) -> SecurityHistoryResource {
        SecurityHistoryResource {
            client: self.clone(),
        }
    }

    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn me(&self) -> MeResource {
        MeResource {
            client: self.clone(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct CheckoutSessionsResource {
    client: crate::Client,
}

impl CheckoutSessionsResource {
    #[must_use = "request builders do nothing until you send or await them"]
    pub fn create(&self) -> CheckoutSessionsCreateBuilder {
        CheckoutSessionsCreateBuilder {
            client: self.client.clone(),
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn retrieve(&self) -> CheckoutSessionsRetrieveBuilder {
        CheckoutSessionsRetrieveBuilder {
            client: self.client.clone(),
            id: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn expire(&self) -> CheckoutSessionsExpireBuilder {
        CheckoutSessionsExpireBuilder {
            client: self.client.clone(),
            id: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn preview(&self) -> CheckoutSessionsPreviewBuilder {
        CheckoutSessionsPreviewBuilder {
            client: self.client.clone(),
            body: None,
            query: None,
            idempotency_key: None,
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct CheckoutSessionsCreateBuilder {
    client: crate::Client,
    body: Option<crate::models::CheckoutSessionsCreateParams>,
    idempotency_key: Option<String>,
}

impl CheckoutSessionsCreateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::CheckoutSessionsCreateParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::CheckoutSessionResponse> {
        let client = self.client;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "checkout_sessions.create",
        })?;
        let path = "/checkouts".to_string();
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for CheckoutSessionsCreateBuilder {
    type Output = crate::error::Result<crate::models::CheckoutSessionResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<crate::models::CheckoutSessionResponse>,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct CheckoutSessionsRetrieveBuilder {
    client: crate::Client,
    id: Option<String>,
}

impl CheckoutSessionsRetrieveBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::CheckoutSessionStatus> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "checkout_sessions.retrieve",
                param: "id",
            },
        )?;
        let path = build_path("/checkouts/{id}", &[("id", id.as_str())])?;
        let request = client.request(reqwest::Method::GET, &path);
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for CheckoutSessionsRetrieveBuilder {
    type Output = crate::error::Result<crate::models::CheckoutSessionStatus>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<crate::models::CheckoutSessionStatus>,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct CheckoutSessionsExpireBuilder {
    client: crate::Client,
    id: Option<String>,
    idempotency_key: Option<String>,
}

impl CheckoutSessionsExpireBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::CheckoutSessionStatus> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "checkout_sessions.expire",
                param: "id",
            },
        )?;
        let path = build_path("/checkouts/{id}/expire", &[("id", id.as_str())])?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for CheckoutSessionsExpireBuilder {
    type Output = crate::error::Result<crate::models::CheckoutSessionStatus>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<crate::models::CheckoutSessionStatus>,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct CheckoutSessionsPreviewBuilder {
    client: crate::Client,
    body: Option<crate::models::CheckoutSessionsCreateParams>,
    query: Option<serde_json::Value>,
    idempotency_key: Option<String>,
}

impl CheckoutSessionsPreviewBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::CheckoutSessionsCreateParams) -> Self {
        self.body = Some(body);
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::CheckoutSessionPreviewResponse> {
        let client = self.client;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "checkout_sessions.preview",
        })?;
        let query = crate::query::params(self.query)?;
        let path = "/checkouts/preview".to_string();
        let request = set_idempotency_key(
            client
                .request(reqwest::Method::POST, &path)
                .query(&query)
                .json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for CheckoutSessionsPreviewBuilder {
    type Output = crate::error::Result<crate::models::CheckoutSessionPreviewResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<crate::models::CheckoutSessionPreviewResponse>,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct PaymentsResource {
    client: crate::Client,
}

impl PaymentsResource {
    #[must_use = "request builders do nothing until you send or await them"]
    pub fn create(&self) -> PaymentsCreateBuilder {
        PaymentsCreateBuilder {
            client: self.client.clone(),
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn retrieve(&self) -> PaymentsRetrieveBuilder {
        PaymentsRetrieveBuilder {
            client: self.client.clone(),
            payment_id: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn list(&self) -> PaymentsListBuilder {
        PaymentsListBuilder {
            client: self.client.clone(),
            query: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn cancel(&self) -> PaymentsCancelBuilder {
        PaymentsCancelBuilder {
            client: self.client.clone(),
            payment_id: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn retrieve_line_items(&self) -> PaymentsRetrieveLineItemsBuilder {
        PaymentsRetrieveLineItemsBuilder {
            client: self.client.clone(),
            payment_id: None,
            query: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn retrieve_retry_state(&self) -> PaymentsRetrieveRetryStateBuilder {
        PaymentsRetrieveRetryStateBuilder {
            client: self.client.clone(),
            payment_id: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn retry(&self) -> PaymentsRetryBuilder {
        PaymentsRetryBuilder {
            client: self.client.clone(),
            payment_id: None,
            idempotency_key: None,
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct PaymentsCreateBuilder {
    client: crate::Client,
    body: Option<crate::models::PaymentsCreateParams>,
    idempotency_key: Option<String>,
}

impl PaymentsCreateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::PaymentsCreateParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::PaymentCreateResponse> {
        let client = self.client;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "payments.create",
        })?;
        let path = "/payments".to_string();
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for PaymentsCreateBuilder {
    type Output = crate::error::Result<crate::models::PaymentCreateResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<crate::models::PaymentCreateResponse>,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct PaymentsRetrieveBuilder {
    client: crate::Client,
    payment_id: Option<String>,
}

impl PaymentsRetrieveBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn payment_id(mut self, payment_id: impl Into<String>) -> Self {
        self.payment_id = Some(payment_id.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::Payment> {
        let client = self.client;
        let payment_id = self.payment_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "payments.retrieve",
                param: "payment_id",
            },
        )?;
        let path = build_path(
            "/payments/{payment_id}",
            &[("payment_id", payment_id.as_str())],
        )?;
        let request = client.request(reqwest::Method::GET, &path);
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for PaymentsRetrieveBuilder {
    type Output = crate::error::Result<crate::models::Payment>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::Payment>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct PaymentsListBuilder {
    client: crate::Client,
    query: Option<serde_json::Value>,
}

impl PaymentsListBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(
        self,
    ) -> crate::error::Result<
        crate::models::DefaultPageNumberPagination<crate::models::PaymentListResponse>,
    > {
        let client = self.client;
        let query = crate::query::params(self.query)?;
        let path = "/payments".to_string();
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        let mut page = client.handle_response::<crate::models::DefaultPageNumberPagination<crate::models::PaymentListResponse>>(request).await?;
        page.set_pagination_context(crate::pagination::PaginationContext::new(
            client.clone(),
            reqwest::Method::GET,
            path,
            query,
        ));
        Ok(page)
    }
}

impl std::future::IntoFuture for PaymentsListBuilder {
    type Output = crate::error::Result<
        crate::models::DefaultPageNumberPagination<crate::models::PaymentListResponse>,
    >;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<
                        crate::models::DefaultPageNumberPagination<
                            crate::models::PaymentListResponse,
                        >,
                    >,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct PaymentsCancelBuilder {
    client: crate::Client,
    payment_id: Option<String>,
    idempotency_key: Option<String>,
}

impl PaymentsCancelBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn payment_id(mut self, payment_id: impl Into<String>) -> Self {
        self.payment_id = Some(payment_id.into());
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::Payment> {
        let client = self.client;
        let payment_id = self.payment_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "payments.cancel",
                param: "payment_id",
            },
        )?;
        let path = build_path(
            "/payments/{payment_id}/cancel",
            &[("payment_id", payment_id.as_str())],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for PaymentsCancelBuilder {
    type Output = crate::error::Result<crate::models::Payment>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::Payment>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct PaymentsRetrieveLineItemsBuilder {
    client: crate::Client,
    payment_id: Option<String>,
    query: Option<serde_json::Value>,
}

impl PaymentsRetrieveLineItemsBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn payment_id(mut self, payment_id: impl Into<String>) -> Self {
        self.payment_id = Some(payment_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(
        self,
    ) -> crate::error::Result<crate::models::PaymentRetrieveLineItemsResponse> {
        let client = self.client;
        let payment_id = self.payment_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "payments.retrieve_line_items",
                param: "payment_id",
            },
        )?;
        let query = crate::query::params(self.query)?;
        let path = build_path(
            "/payments/{payment_id}/line-items",
            &[("payment_id", payment_id.as_str())],
        )?;
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for PaymentsRetrieveLineItemsBuilder {
    type Output = crate::error::Result<crate::models::PaymentRetrieveLineItemsResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<crate::models::PaymentRetrieveLineItemsResponse>,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct PaymentsRetrieveRetryStateBuilder {
    client: crate::Client,
    payment_id: Option<String>,
}

impl PaymentsRetrieveRetryStateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn payment_id(mut self, payment_id: impl Into<String>) -> Self {
        self.payment_id = Some(payment_id.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::ManualRetryState> {
        let client = self.client;
        let payment_id = self.payment_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "payments.retrieve_retry_state",
                param: "payment_id",
            },
        )?;
        let path = build_path(
            "/payments/{payment_id}/retry",
            &[("payment_id", payment_id.as_str())],
        )?;
        let request = client.request(reqwest::Method::GET, &path);
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for PaymentsRetrieveRetryStateBuilder {
    type Output = crate::error::Result<crate::models::ManualRetryState>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::ManualRetryState>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct PaymentsRetryBuilder {
    client: crate::Client,
    payment_id: Option<String>,
    idempotency_key: Option<String>,
}

impl PaymentsRetryBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn payment_id(mut self, payment_id: impl Into<String>) -> Self {
        self.payment_id = Some(payment_id.into());
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::ManualRetry> {
        let client = self.client;
        let payment_id = self.payment_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "payments.retry",
                param: "payment_id",
            },
        )?;
        let path = build_path(
            "/payments/{payment_id}/retry",
            &[("payment_id", payment_id.as_str())],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for PaymentsRetryBuilder {
    type Output = crate::error::Result<crate::models::ManualRetry>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::ManualRetry>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct SubscriptionsResource {
    client: crate::Client,
}

impl SubscriptionsResource {
    #[must_use = "request builders do nothing until you send or await them"]
    pub fn create(&self) -> SubscriptionsCreateBuilder {
        SubscriptionsCreateBuilder {
            client: self.client.clone(),
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn retrieve(&self) -> SubscriptionsRetrieveBuilder {
        SubscriptionsRetrieveBuilder {
            client: self.client.clone(),
            subscription_id: None,
            query: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn update(&self) -> SubscriptionsUpdateBuilder {
        SubscriptionsUpdateBuilder {
            client: self.client.clone(),
            subscription_id: None,
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn list(&self) -> SubscriptionsListBuilder {
        SubscriptionsListBuilder {
            client: self.client.clone(),
            query: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn cancel_change_plan(&self) -> SubscriptionsCancelChangePlanBuilder {
        SubscriptionsCancelChangePlanBuilder {
            client: self.client.clone(),
            subscription_id: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn change_plan(&self) -> SubscriptionsChangePlanBuilder {
        SubscriptionsChangePlanBuilder {
            client: self.client.clone(),
            subscription_id: None,
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn charge(&self) -> SubscriptionsChargeBuilder {
        SubscriptionsChargeBuilder {
            client: self.client.clone(),
            subscription_id: None,
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn preview_change_plan(&self) -> SubscriptionsPreviewChangePlanBuilder {
        SubscriptionsPreviewChangePlanBuilder {
            client: self.client.clone(),
            subscription_id: None,
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn retrieve_credit_usage(&self) -> SubscriptionsRetrieveCreditUsageBuilder {
        SubscriptionsRetrieveCreditUsageBuilder {
            client: self.client.clone(),
            subscription_id: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn retrieve_upcoming_invoice(&self) -> SubscriptionsRetrieveUpcomingInvoiceBuilder {
        SubscriptionsRetrieveUpcomingInvoiceBuilder {
            client: self.client.clone(),
            subscription_id: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn retrieve_usage_history(&self) -> SubscriptionsRetrieveUsageHistoryBuilder {
        SubscriptionsRetrieveUsageHistoryBuilder {
            client: self.client.clone(),
            subscription_id: None,
            query: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn start_trial(&self) -> SubscriptionsStartTrialBuilder {
        SubscriptionsStartTrialBuilder {
            client: self.client.clone(),
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn update_payment_method(&self) -> SubscriptionsUpdatePaymentMethodBuilder {
        SubscriptionsUpdatePaymentMethodBuilder {
            client: self.client.clone(),
            subscription_id: None,
            body: None,
            idempotency_key: None,
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct SubscriptionsCreateBuilder {
    client: crate::Client,
    body: Option<crate::models::SubscriptionsCreateParams>,
    idempotency_key: Option<String>,
}

impl SubscriptionsCreateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::SubscriptionsCreateParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::SubscriptionCreateResponse> {
        let client = self.client;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "subscriptions.create",
        })?;
        let path = "/subscriptions".to_string();
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for SubscriptionsCreateBuilder {
    type Output = crate::error::Result<crate::models::SubscriptionCreateResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<crate::models::SubscriptionCreateResponse>,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct SubscriptionsRetrieveBuilder {
    client: crate::Client,
    subscription_id: Option<String>,
    query: Option<serde_json::Value>,
}

impl SubscriptionsRetrieveBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn subscription_id(mut self, subscription_id: impl Into<String>) -> Self {
        self.subscription_id = Some(subscription_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::Subscription> {
        let client = self.client;
        let subscription_id = self
            .subscription_id
            .filter(|value| !value.is_empty())
            .ok_or(crate::error::Error::MissingPathParam {
                operation: "subscriptions.retrieve",
                param: "subscription_id",
            })?;
        let query = crate::query::params(self.query)?;
        let path = build_path(
            "/subscriptions/{subscription_id}",
            &[("subscription_id", subscription_id.as_str())],
        )?;
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for SubscriptionsRetrieveBuilder {
    type Output = crate::error::Result<crate::models::Subscription>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::Subscription>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct SubscriptionsUpdateBuilder {
    client: crate::Client,
    subscription_id: Option<String>,
    body: Option<crate::models::SubscriptionsUpdateParams>,
    idempotency_key: Option<String>,
}

impl SubscriptionsUpdateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn subscription_id(mut self, subscription_id: impl Into<String>) -> Self {
        self.subscription_id = Some(subscription_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::SubscriptionsUpdateParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::Subscription> {
        let client = self.client;
        let subscription_id = self
            .subscription_id
            .filter(|value| !value.is_empty())
            .ok_or(crate::error::Error::MissingPathParam {
                operation: "subscriptions.update",
                param: "subscription_id",
            })?;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "subscriptions.update",
        })?;
        let path = build_path(
            "/subscriptions/{subscription_id}",
            &[("subscription_id", subscription_id.as_str())],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::PATCH, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for SubscriptionsUpdateBuilder {
    type Output = crate::error::Result<crate::models::Subscription>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::Subscription>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct SubscriptionsListBuilder {
    client: crate::Client,
    query: Option<serde_json::Value>,
}

impl SubscriptionsListBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(
        self,
    ) -> crate::error::Result<
        crate::models::DefaultPageNumberPagination<crate::models::SubscriptionListResponse>,
    > {
        let client = self.client;
        let query = crate::query::params(self.query)?;
        let path = "/subscriptions".to_string();
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        let mut page = client.handle_response::<crate::models::DefaultPageNumberPagination<crate::models::SubscriptionListResponse>>(request).await?;
        page.set_pagination_context(crate::pagination::PaginationContext::new(
            client.clone(),
            reqwest::Method::GET,
            path,
            query,
        ));
        Ok(page)
    }
}

impl std::future::IntoFuture for SubscriptionsListBuilder {
    type Output = crate::error::Result<
        crate::models::DefaultPageNumberPagination<crate::models::SubscriptionListResponse>,
    >;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<
                        crate::models::DefaultPageNumberPagination<
                            crate::models::SubscriptionListResponse,
                        >,
                    >,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct SubscriptionsCancelChangePlanBuilder {
    client: crate::Client,
    subscription_id: Option<String>,
    idempotency_key: Option<String>,
}

impl SubscriptionsCancelChangePlanBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn subscription_id(mut self, subscription_id: impl Into<String>) -> Self {
        self.subscription_id = Some(subscription_id.into());
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<()> {
        let client = self.client;
        let subscription_id = self
            .subscription_id
            .filter(|value| !value.is_empty())
            .ok_or(crate::error::Error::MissingPathParam {
                operation: "subscriptions.cancel_change_plan",
                param: "subscription_id",
            })?;
        let path = build_path(
            "/subscriptions/{subscription_id}/change-plan/scheduled",
            &[("subscription_id", subscription_id.as_str())],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::DELETE, &path),
            self.idempotency_key,
        );
        client.handle_empty(request).await
    }
}

impl std::future::IntoFuture for SubscriptionsCancelChangePlanBuilder {
    type Output = crate::error::Result<()>;
    type IntoFuture = std::pin::Pin<
        Box<dyn std::future::Future<Output = crate::error::Result<()>> + Send + 'static>,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct SubscriptionsChangePlanBuilder {
    client: crate::Client,
    subscription_id: Option<String>,
    body: Option<crate::models::SubscriptionsChangePlanParams>,
    idempotency_key: Option<String>,
}

impl SubscriptionsChangePlanBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn subscription_id(mut self, subscription_id: impl Into<String>) -> Self {
        self.subscription_id = Some(subscription_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::SubscriptionsChangePlanParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::SubscriptionChangePlanResponse> {
        let client = self.client;
        let subscription_id = self
            .subscription_id
            .filter(|value| !value.is_empty())
            .ok_or(crate::error::Error::MissingPathParam {
                operation: "subscriptions.change_plan",
                param: "subscription_id",
            })?;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "subscriptions.change_plan",
        })?;
        let path = build_path(
            "/subscriptions/{subscription_id}/change-plan",
            &[("subscription_id", subscription_id.as_str())],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for SubscriptionsChangePlanBuilder {
    type Output = crate::error::Result<crate::models::SubscriptionChangePlanResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<crate::models::SubscriptionChangePlanResponse>,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct SubscriptionsChargeBuilder {
    client: crate::Client,
    subscription_id: Option<String>,
    body: Option<crate::models::SubscriptionsChargeParams>,
    idempotency_key: Option<String>,
}

impl SubscriptionsChargeBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn subscription_id(mut self, subscription_id: impl Into<String>) -> Self {
        self.subscription_id = Some(subscription_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::SubscriptionsChargeParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::SubscriptionChargeResponse> {
        let client = self.client;
        let subscription_id = self
            .subscription_id
            .filter(|value| !value.is_empty())
            .ok_or(crate::error::Error::MissingPathParam {
                operation: "subscriptions.charge",
                param: "subscription_id",
            })?;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "subscriptions.charge",
        })?;
        let path = build_path(
            "/subscriptions/{subscription_id}/charge",
            &[("subscription_id", subscription_id.as_str())],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for SubscriptionsChargeBuilder {
    type Output = crate::error::Result<crate::models::SubscriptionChargeResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<crate::models::SubscriptionChargeResponse>,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct SubscriptionsPreviewChangePlanBuilder {
    client: crate::Client,
    subscription_id: Option<String>,
    body: Option<crate::models::SubscriptionsChangePlanParams>,
    idempotency_key: Option<String>,
}

impl SubscriptionsPreviewChangePlanBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn subscription_id(mut self, subscription_id: impl Into<String>) -> Self {
        self.subscription_id = Some(subscription_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::SubscriptionsChangePlanParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(
        self,
    ) -> crate::error::Result<crate::models::SubscriptionPreviewChangePlanResponse> {
        let client = self.client;
        let subscription_id = self
            .subscription_id
            .filter(|value| !value.is_empty())
            .ok_or(crate::error::Error::MissingPathParam {
                operation: "subscriptions.preview_change_plan",
                param: "subscription_id",
            })?;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "subscriptions.preview_change_plan",
        })?;
        let path = build_path(
            "/subscriptions/{subscription_id}/change-plan/preview",
            &[("subscription_id", subscription_id.as_str())],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for SubscriptionsPreviewChangePlanBuilder {
    type Output = crate::error::Result<crate::models::SubscriptionPreviewChangePlanResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<
                        crate::models::SubscriptionPreviewChangePlanResponse,
                    >,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct SubscriptionsRetrieveCreditUsageBuilder {
    client: crate::Client,
    subscription_id: Option<String>,
}

impl SubscriptionsRetrieveCreditUsageBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn subscription_id(mut self, subscription_id: impl Into<String>) -> Self {
        self.subscription_id = Some(subscription_id.into());
        self
    }

    pub async fn send(
        self,
    ) -> crate::error::Result<crate::models::SubscriptionRetrieveCreditUsageResponse> {
        let client = self.client;
        let subscription_id = self
            .subscription_id
            .filter(|value| !value.is_empty())
            .ok_or(crate::error::Error::MissingPathParam {
                operation: "subscriptions.retrieve_credit_usage",
                param: "subscription_id",
            })?;
        let path = build_path(
            "/subscriptions/{subscription_id}/credit-usage",
            &[("subscription_id", subscription_id.as_str())],
        )?;
        let request = client.request(reqwest::Method::GET, &path);
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for SubscriptionsRetrieveCreditUsageBuilder {
    type Output = crate::error::Result<crate::models::SubscriptionRetrieveCreditUsageResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<
                        crate::models::SubscriptionRetrieveCreditUsageResponse,
                    >,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct SubscriptionsRetrieveUpcomingInvoiceBuilder {
    client: crate::Client,
    subscription_id: Option<String>,
}

impl SubscriptionsRetrieveUpcomingInvoiceBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn subscription_id(mut self, subscription_id: impl Into<String>) -> Self {
        self.subscription_id = Some(subscription_id.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::Invoice> {
        let client = self.client;
        let subscription_id = self
            .subscription_id
            .filter(|value| !value.is_empty())
            .ok_or(crate::error::Error::MissingPathParam {
                operation: "subscriptions.retrieve_upcoming_invoice",
                param: "subscription_id",
            })?;
        let path = build_path(
            "/subscriptions/{subscription_id}/upcoming-invoice",
            &[("subscription_id", subscription_id.as_str())],
        )?;
        let request = client.request(reqwest::Method::GET, &path);
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for SubscriptionsRetrieveUpcomingInvoiceBuilder {
    type Output = crate::error::Result<crate::models::Invoice>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::Invoice>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct SubscriptionsRetrieveUsageHistoryBuilder {
    client: crate::Client,
    subscription_id: Option<String>,
    query: Option<serde_json::Value>,
}

impl SubscriptionsRetrieveUsageHistoryBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn subscription_id(mut self, subscription_id: impl Into<String>) -> Self {
        self.subscription_id = Some(subscription_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(
        self,
    ) -> crate::error::Result<
        crate::models::DefaultPageNumberPagination<
            crate::models::SubscriptionRetrieveUsageHistoryResponse,
        >,
    > {
        let client = self.client;
        let subscription_id = self
            .subscription_id
            .filter(|value| !value.is_empty())
            .ok_or(crate::error::Error::MissingPathParam {
                operation: "subscriptions.retrieve_usage_history",
                param: "subscription_id",
            })?;
        let query = crate::query::params(self.query)?;
        let path = build_path(
            "/subscriptions/{subscription_id}/usage-history",
            &[("subscription_id", subscription_id.as_str())],
        )?;
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        let mut page = client
            .handle_response::<crate::models::DefaultPageNumberPagination<
                crate::models::SubscriptionRetrieveUsageHistoryResponse,
            >>(request)
            .await?;
        page.set_pagination_context(crate::pagination::PaginationContext::new(
            client.clone(),
            reqwest::Method::GET,
            path,
            query,
        ));
        Ok(page)
    }
}

impl std::future::IntoFuture for SubscriptionsRetrieveUsageHistoryBuilder {
    type Output = crate::error::Result<
        crate::models::DefaultPageNumberPagination<
            crate::models::SubscriptionRetrieveUsageHistoryResponse,
        >,
    >;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<
                        crate::models::DefaultPageNumberPagination<
                            crate::models::SubscriptionRetrieveUsageHistoryResponse,
                        >,
                    >,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct SubscriptionsStartTrialBuilder {
    client: crate::Client,
    body: Option<crate::models::SubscriptionsStartTrialParams>,
    idempotency_key: Option<String>,
}

impl SubscriptionsStartTrialBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::SubscriptionsStartTrialParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::SubscriptionStartTrialResponse> {
        let client = self.client;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "subscriptions.start_trial",
        })?;
        let path = "/billing/subscriptions".to_string();
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for SubscriptionsStartTrialBuilder {
    type Output = crate::error::Result<crate::models::SubscriptionStartTrialResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<crate::models::SubscriptionStartTrialResponse>,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct SubscriptionsUpdatePaymentMethodBuilder {
    client: crate::Client,
    subscription_id: Option<String>,
    body: Option<serde_json::Value>,
    idempotency_key: Option<String>,
}

impl SubscriptionsUpdatePaymentMethodBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn subscription_id(mut self, subscription_id: impl Into<String>) -> Self {
        self.subscription_id = Some(subscription_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: serde_json::Value) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(
        self,
    ) -> crate::error::Result<crate::models::SubscriptionUpdatePaymentMethodResponse> {
        let client = self.client;
        let subscription_id = self
            .subscription_id
            .filter(|value| !value.is_empty())
            .ok_or(crate::error::Error::MissingPathParam {
                operation: "subscriptions.update_payment_method",
                param: "subscription_id",
            })?;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "subscriptions.update_payment_method",
        })?;
        let path = build_path(
            "/subscriptions/{subscription_id}/update-payment-method",
            &[("subscription_id", subscription_id.as_str())],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for SubscriptionsUpdatePaymentMethodBuilder {
    type Output = crate::error::Result<crate::models::SubscriptionUpdatePaymentMethodResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<
                        crate::models::SubscriptionUpdatePaymentMethodResponse,
                    >,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct InvoicesResource {
    client: crate::Client,
}

impl InvoicesResource {
    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn payments(&self) -> InvoicesPaymentsResource {
        InvoicesPaymentsResource {
            client: self.client.clone(),
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn create(&self) -> InvoicesCreateBuilder {
        InvoicesCreateBuilder {
            client: self.client.clone(),
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn retrieve(&self) -> InvoicesRetrieveBuilder {
        InvoicesRetrieveBuilder {
            client: self.client.clone(),
            invoice_id: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn update(&self) -> InvoicesUpdateBuilder {
        InvoicesUpdateBuilder {
            client: self.client.clone(),
            invoice_id: None,
            if_match: None,
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn list(&self) -> InvoicesListBuilder {
        InvoicesListBuilder {
            client: self.client.clone(),
            query: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn delete(&self) -> InvoicesDeleteBuilder {
        InvoicesDeleteBuilder {
            client: self.client.clone(),
            invoice_id: None,
            if_match: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn add_note(&self) -> InvoicesAddNoteBuilder {
        InvoicesAddNoteBuilder {
            client: self.client.clone(),
            invoice_id: None,
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn create_hosted_link(&self) -> InvoicesCreateHostedLinkBuilder {
        InvoicesCreateHostedLinkBuilder {
            client: self.client.clone(),
            invoice_id: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn duplicate(&self) -> InvoicesDuplicateBuilder {
        InvoicesDuplicateBuilder {
            client: self.client.clone(),
            invoice_id: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn finalize(&self) -> InvoicesFinalizeBuilder {
        InvoicesFinalizeBuilder {
            client: self.client.clone(),
            invoice_id: None,
            if_match: None,
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn list_events(&self) -> InvoicesListEventsBuilder {
        InvoicesListEventsBuilder {
            client: self.client.clone(),
            invoice_id: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn mark_uncollectable(&self) -> InvoicesMarkUncollectableBuilder {
        InvoicesMarkUncollectableBuilder {
            client: self.client.clone(),
            invoice_id: None,
            if_match: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn preview(&self) -> InvoicesPreviewBuilder {
        InvoicesPreviewBuilder {
            client: self.client.clone(),
            body: None,
            query: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn preview_existing(&self) -> InvoicesPreviewExistingBuilder {
        InvoicesPreviewExistingBuilder {
            client: self.client.clone(),
            invoice_id: None,
            query: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn retry(&self) -> InvoicesRetryBuilder {
        InvoicesRetryBuilder {
            client: self.client.clone(),
            invoice_id: None,
            if_match: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn send(&self) -> InvoicesSendBuilder {
        InvoicesSendBuilder {
            client: self.client.clone(),
            invoice_id: None,
            if_match: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn update_dunning(&self) -> InvoicesUpdateDunningBuilder {
        InvoicesUpdateDunningBuilder {
            client: self.client.clone(),
            invoice_id: None,
            if_match: None,
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn void(&self) -> InvoicesVoidBuilder {
        InvoicesVoidBuilder {
            client: self.client.clone(),
            invoice_id: None,
            if_match: None,
            idempotency_key: None,
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct InvoicesCreateBuilder {
    client: crate::Client,
    body: Option<crate::models::InvoicesCreateParams>,
    idempotency_key: Option<String>,
}

impl InvoicesCreateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::InvoicesCreateParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::Invoice> {
        let client = self.client;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "invoices.create",
        })?;
        let path = "/billing/invoices".to_string();
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for InvoicesCreateBuilder {
    type Output = crate::error::Result<crate::models::Invoice>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::Invoice>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct InvoicesRetrieveBuilder {
    client: crate::Client,
    invoice_id: Option<String>,
}

impl InvoicesRetrieveBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn invoice_id(mut self, invoice_id: impl Into<String>) -> Self {
        self.invoice_id = Some(invoice_id.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::Invoice> {
        let client = self.client;
        let invoice_id = self.invoice_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "invoices.retrieve",
                param: "invoice_id",
            },
        )?;
        let path = build_path(
            "/billing/invoices/{invoice_id}",
            &[("invoice_id", invoice_id.as_str())],
        )?;
        let request = client.request(reqwest::Method::GET, &path);
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for InvoicesRetrieveBuilder {
    type Output = crate::error::Result<crate::models::Invoice>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::Invoice>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct InvoicesUpdateBuilder {
    client: crate::Client,
    invoice_id: Option<String>,
    if_match: Option<String>,
    body: Option<crate::models::InvoicesUpdateParams>,
    idempotency_key: Option<String>,
}

impl InvoicesUpdateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn invoice_id(mut self, invoice_id: impl Into<String>) -> Self {
        self.invoice_id = Some(invoice_id.into());
        self
    }

    /// The row_version of the invoice that the request changes.
    #[must_use = "setters return an updated request builder"]
    pub fn if_match(mut self, if_match: impl ToString) -> Self {
        self.if_match = Some(if_match.to_string());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::InvoicesUpdateParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::Invoice> {
        let client = self.client;
        let invoice_id = self.invoice_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "invoices.update",
                param: "invoice_id",
            },
        )?;
        let if_match = self
            .if_match
            .filter(|value| !value.is_empty())
            .ok_or_else(|| {
                crate::error::Error::Config(
                    "missing required header `If-Match` for operation `invoices.update`"
                        .to_string(),
                )
            })?;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "invoices.update",
        })?;
        let path = build_path(
            "/billing/invoices/{invoice_id}",
            &[("invoice_id", invoice_id.as_str())],
        )?;
        let request = set_idempotency_key(
            client
                .request(reqwest::Method::PATCH, &path)
                .header("If-Match", if_match)
                .json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for InvoicesUpdateBuilder {
    type Output = crate::error::Result<crate::models::Invoice>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::Invoice>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct InvoicesListBuilder {
    client: crate::Client,
    query: Option<serde_json::Value>,
}

impl InvoicesListBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(
        self,
    ) -> crate::error::Result<crate::models::DefaultPageNumberPagination<crate::models::Invoice>>
    {
        let client = self.client;
        let query = crate::query::params(self.query)?;
        let path = "/billing/invoices".to_string();
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        let mut page = client
            .handle_response::<crate::models::DefaultPageNumberPagination<crate::models::Invoice>>(
                request,
            )
            .await?;
        page.set_pagination_context(crate::pagination::PaginationContext::new(
            client.clone(),
            reqwest::Method::GET,
            path,
            query,
        ));
        Ok(page)
    }
}

impl std::future::IntoFuture for InvoicesListBuilder {
    type Output =
        crate::error::Result<crate::models::DefaultPageNumberPagination<crate::models::Invoice>>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<
                        crate::models::DefaultPageNumberPagination<crate::models::Invoice>,
                    >,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct InvoicesDeleteBuilder {
    client: crate::Client,
    invoice_id: Option<String>,
    if_match: Option<String>,
    idempotency_key: Option<String>,
}

impl InvoicesDeleteBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn invoice_id(mut self, invoice_id: impl Into<String>) -> Self {
        self.invoice_id = Some(invoice_id.into());
        self
    }

    /// The row_version of the invoice that the request changes.
    #[must_use = "setters return an updated request builder"]
    pub fn if_match(mut self, if_match: impl ToString) -> Self {
        self.if_match = Some(if_match.to_string());
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<()> {
        let client = self.client;
        let invoice_id = self.invoice_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "invoices.delete",
                param: "invoice_id",
            },
        )?;
        let if_match = self
            .if_match
            .filter(|value| !value.is_empty())
            .ok_or_else(|| {
                crate::error::Error::Config(
                    "missing required header `If-Match` for operation `invoices.delete`"
                        .to_string(),
                )
            })?;
        let path = build_path(
            "/billing/invoices/{invoice_id}",
            &[("invoice_id", invoice_id.as_str())],
        )?;
        let request = set_idempotency_key(
            client
                .request(reqwest::Method::DELETE, &path)
                .header("If-Match", if_match),
            self.idempotency_key,
        );
        client.handle_empty(request).await
    }
}

impl std::future::IntoFuture for InvoicesDeleteBuilder {
    type Output = crate::error::Result<()>;
    type IntoFuture = std::pin::Pin<
        Box<dyn std::future::Future<Output = crate::error::Result<()>> + Send + 'static>,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct InvoicesAddNoteBuilder {
    client: crate::Client,
    invoice_id: Option<String>,
    body: Option<crate::models::InvoicesAddNoteParams>,
    idempotency_key: Option<String>,
}

impl InvoicesAddNoteBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn invoice_id(mut self, invoice_id: impl Into<String>) -> Self {
        self.invoice_id = Some(invoice_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::InvoicesAddNoteParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::Invoice> {
        let client = self.client;
        let invoice_id = self.invoice_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "invoices.add_note",
                param: "invoice_id",
            },
        )?;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "invoices.add_note",
        })?;
        let path = build_path(
            "/billing/invoices/{invoice_id}/notes",
            &[("invoice_id", invoice_id.as_str())],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for InvoicesAddNoteBuilder {
    type Output = crate::error::Result<crate::models::Invoice>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::Invoice>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct InvoicesCreateHostedLinkBuilder {
    client: crate::Client,
    invoice_id: Option<String>,
    idempotency_key: Option<String>,
}

impl InvoicesCreateHostedLinkBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn invoice_id(mut self, invoice_id: impl Into<String>) -> Self {
        self.invoice_id = Some(invoice_id.into());
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(
        self,
    ) -> crate::error::Result<crate::models::InvoiceCreateHostedLinkResponse> {
        let client = self.client;
        let invoice_id = self.invoice_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "invoices.create_hosted_link",
                param: "invoice_id",
            },
        )?;
        let path = build_path(
            "/billing/invoices/{invoice_id}/hosted-link",
            &[("invoice_id", invoice_id.as_str())],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for InvoicesCreateHostedLinkBuilder {
    type Output = crate::error::Result<crate::models::InvoiceCreateHostedLinkResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<crate::models::InvoiceCreateHostedLinkResponse>,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct InvoicesDuplicateBuilder {
    client: crate::Client,
    invoice_id: Option<String>,
    idempotency_key: Option<String>,
}

impl InvoicesDuplicateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn invoice_id(mut self, invoice_id: impl Into<String>) -> Self {
        self.invoice_id = Some(invoice_id.into());
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::Invoice> {
        let client = self.client;
        let invoice_id = self.invoice_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "invoices.duplicate",
                param: "invoice_id",
            },
        )?;
        let path = build_path(
            "/billing/invoices/{invoice_id}/duplicate",
            &[("invoice_id", invoice_id.as_str())],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for InvoicesDuplicateBuilder {
    type Output = crate::error::Result<crate::models::Invoice>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::Invoice>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct InvoicesFinalizeBuilder {
    client: crate::Client,
    invoice_id: Option<String>,
    if_match: Option<String>,
    body: Option<crate::models::InvoicesFinalizeParams>,
    idempotency_key: Option<String>,
}

impl InvoicesFinalizeBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn invoice_id(mut self, invoice_id: impl Into<String>) -> Self {
        self.invoice_id = Some(invoice_id.into());
        self
    }

    /// The row_version of the invoice that the request changes.
    #[must_use = "setters return an updated request builder"]
    pub fn if_match(mut self, if_match: impl ToString) -> Self {
        self.if_match = Some(if_match.to_string());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::InvoicesFinalizeParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::Invoice> {
        let client = self.client;
        let invoice_id = self.invoice_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "invoices.finalize",
                param: "invoice_id",
            },
        )?;
        let if_match = self
            .if_match
            .filter(|value| !value.is_empty())
            .ok_or_else(|| {
                crate::error::Error::Config(
                    "missing required header `If-Match` for operation `invoices.finalize`"
                        .to_string(),
                )
            })?;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "invoices.finalize",
        })?;
        let path = build_path(
            "/billing/invoices/{invoice_id}/finalize",
            &[("invoice_id", invoice_id.as_str())],
        )?;
        let request = set_idempotency_key(
            client
                .request(reqwest::Method::POST, &path)
                .header("If-Match", if_match)
                .json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for InvoicesFinalizeBuilder {
    type Output = crate::error::Result<crate::models::Invoice>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::Invoice>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct InvoicesListEventsBuilder {
    client: crate::Client,
    invoice_id: Option<String>,
}

impl InvoicesListEventsBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn invoice_id(mut self, invoice_id: impl Into<String>) -> Self {
        self.invoice_id = Some(invoice_id.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::InvoiceListEventsResponse> {
        let client = self.client;
        let invoice_id = self.invoice_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "invoices.list_events",
                param: "invoice_id",
            },
        )?;
        let path = build_path(
            "/billing/invoices/{invoice_id}/events",
            &[("invoice_id", invoice_id.as_str())],
        )?;
        let request = client.request(reqwest::Method::GET, &path);
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for InvoicesListEventsBuilder {
    type Output = crate::error::Result<crate::models::InvoiceListEventsResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<crate::models::InvoiceListEventsResponse>,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct InvoicesMarkUncollectableBuilder {
    client: crate::Client,
    invoice_id: Option<String>,
    if_match: Option<String>,
    idempotency_key: Option<String>,
}

impl InvoicesMarkUncollectableBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn invoice_id(mut self, invoice_id: impl Into<String>) -> Self {
        self.invoice_id = Some(invoice_id.into());
        self
    }

    /// The row_version of the invoice that the request changes.
    #[must_use = "setters return an updated request builder"]
    pub fn if_match(mut self, if_match: impl ToString) -> Self {
        self.if_match = Some(if_match.to_string());
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::Invoice> {
        let client = self.client;
        let invoice_id = self.invoice_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "invoices.mark_uncollectable",
                param: "invoice_id",
            },
        )?;
        let if_match = self.if_match.filter(|value| !value.is_empty()).ok_or_else(|| crate::error::Error::Config("missing required header `If-Match` for operation `invoices.mark_uncollectable`".to_string()))?;
        let path = build_path(
            "/billing/invoices/{invoice_id}/mark-uncollectable",
            &[("invoice_id", invoice_id.as_str())],
        )?;
        let request = set_idempotency_key(
            client
                .request(reqwest::Method::POST, &path)
                .header("If-Match", if_match),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for InvoicesMarkUncollectableBuilder {
    type Output = crate::error::Result<crate::models::Invoice>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::Invoice>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct InvoicesPreviewBuilder {
    client: crate::Client,
    body: Option<crate::models::InvoicesPreviewParams>,
    query: Option<serde_json::Value>,
    idempotency_key: Option<String>,
}

impl InvoicesPreviewBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::InvoicesPreviewParams) -> Self {
        self.body = Some(body);
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<Vec<u8>> {
        let client = self.client;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "invoices.preview",
        })?;
        let query = crate::query::params(self.query)?;
        let path = "/billing/invoices/preview".to_string();
        let request = set_idempotency_key(
            client
                .request(reqwest::Method::POST, &path)
                .query(&query)
                .json(&body),
            self.idempotency_key,
        );
        client.handle_bytes(request).await
    }
}

impl std::future::IntoFuture for InvoicesPreviewBuilder {
    type Output = crate::error::Result<Vec<u8>>;
    type IntoFuture = std::pin::Pin<
        Box<dyn std::future::Future<Output = crate::error::Result<Vec<u8>>> + Send + 'static>,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct InvoicesPreviewExistingBuilder {
    client: crate::Client,
    invoice_id: Option<String>,
    query: Option<serde_json::Value>,
}

impl InvoicesPreviewExistingBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn invoice_id(mut self, invoice_id: impl Into<String>) -> Self {
        self.invoice_id = Some(invoice_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(self) -> crate::error::Result<Vec<u8>> {
        let client = self.client;
        let invoice_id = self.invoice_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "invoices.preview_existing",
                param: "invoice_id",
            },
        )?;
        let query = crate::query::params(self.query)?;
        let path = build_path(
            "/billing/invoices/{invoice_id}/preview",
            &[("invoice_id", invoice_id.as_str())],
        )?;
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        client.handle_bytes(request).await
    }
}

impl std::future::IntoFuture for InvoicesPreviewExistingBuilder {
    type Output = crate::error::Result<Vec<u8>>;
    type IntoFuture = std::pin::Pin<
        Box<dyn std::future::Future<Output = crate::error::Result<Vec<u8>>> + Send + 'static>,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct InvoicesRetryBuilder {
    client: crate::Client,
    invoice_id: Option<String>,
    if_match: Option<String>,
    idempotency_key: Option<String>,
}

impl InvoicesRetryBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn invoice_id(mut self, invoice_id: impl Into<String>) -> Self {
        self.invoice_id = Some(invoice_id.into());
        self
    }

    /// The row_version of the invoice that the request changes.
    #[must_use = "setters return an updated request builder"]
    pub fn if_match(mut self, if_match: impl ToString) -> Self {
        self.if_match = Some(if_match.to_string());
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::Invoice> {
        let client = self.client;
        let invoice_id = self.invoice_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "invoices.retry",
                param: "invoice_id",
            },
        )?;
        let if_match = self
            .if_match
            .filter(|value| !value.is_empty())
            .ok_or_else(|| {
                crate::error::Error::Config(
                    "missing required header `If-Match` for operation `invoices.retry`".to_string(),
                )
            })?;
        let path = build_path(
            "/billing/invoices/{invoice_id}/retry",
            &[("invoice_id", invoice_id.as_str())],
        )?;
        let request = set_idempotency_key(
            client
                .request(reqwest::Method::POST, &path)
                .header("If-Match", if_match),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for InvoicesRetryBuilder {
    type Output = crate::error::Result<crate::models::Invoice>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::Invoice>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct InvoicesSendBuilder {
    client: crate::Client,
    invoice_id: Option<String>,
    if_match: Option<String>,
    idempotency_key: Option<String>,
}

impl InvoicesSendBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn invoice_id(mut self, invoice_id: impl Into<String>) -> Self {
        self.invoice_id = Some(invoice_id.into());
        self
    }

    /// The row_version of the invoice that the request changes.
    #[must_use = "setters return an updated request builder"]
    pub fn if_match(mut self, if_match: impl ToString) -> Self {
        self.if_match = Some(if_match.to_string());
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::Invoice> {
        let client = self.client;
        let invoice_id = self.invoice_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "invoices.send",
                param: "invoice_id",
            },
        )?;
        let if_match = self
            .if_match
            .filter(|value| !value.is_empty())
            .ok_or_else(|| {
                crate::error::Error::Config(
                    "missing required header `If-Match` for operation `invoices.send`".to_string(),
                )
            })?;
        let path = build_path(
            "/billing/invoices/{invoice_id}/send",
            &[("invoice_id", invoice_id.as_str())],
        )?;
        let request = set_idempotency_key(
            client
                .request(reqwest::Method::POST, &path)
                .header("If-Match", if_match),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for InvoicesSendBuilder {
    type Output = crate::error::Result<crate::models::Invoice>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::Invoice>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct InvoicesUpdateDunningBuilder {
    client: crate::Client,
    invoice_id: Option<String>,
    if_match: Option<String>,
    body: Option<crate::models::InvoicesUpdateDunningParams>,
    idempotency_key: Option<String>,
}

impl InvoicesUpdateDunningBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn invoice_id(mut self, invoice_id: impl Into<String>) -> Self {
        self.invoice_id = Some(invoice_id.into());
        self
    }

    /// The row_version of the invoice that the request changes.
    #[must_use = "setters return an updated request builder"]
    pub fn if_match(mut self, if_match: impl ToString) -> Self {
        self.if_match = Some(if_match.to_string());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::InvoicesUpdateDunningParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::Invoice> {
        let client = self.client;
        let invoice_id = self.invoice_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "invoices.update_dunning",
                param: "invoice_id",
            },
        )?;
        let if_match = self
            .if_match
            .filter(|value| !value.is_empty())
            .ok_or_else(|| {
                crate::error::Error::Config(
                    "missing required header `If-Match` for operation `invoices.update_dunning`"
                        .to_string(),
                )
            })?;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "invoices.update_dunning",
        })?;
        let path = build_path(
            "/billing/invoices/{invoice_id}/dunning",
            &[("invoice_id", invoice_id.as_str())],
        )?;
        let request = set_idempotency_key(
            client
                .request(reqwest::Method::POST, &path)
                .header("If-Match", if_match)
                .json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for InvoicesUpdateDunningBuilder {
    type Output = crate::error::Result<crate::models::Invoice>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::Invoice>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct InvoicesVoidBuilder {
    client: crate::Client,
    invoice_id: Option<String>,
    if_match: Option<String>,
    idempotency_key: Option<String>,
}

impl InvoicesVoidBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn invoice_id(mut self, invoice_id: impl Into<String>) -> Self {
        self.invoice_id = Some(invoice_id.into());
        self
    }

    /// The row_version of the invoice that the request changes.
    #[must_use = "setters return an updated request builder"]
    pub fn if_match(mut self, if_match: impl ToString) -> Self {
        self.if_match = Some(if_match.to_string());
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::Invoice> {
        let client = self.client;
        let invoice_id = self.invoice_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "invoices.void",
                param: "invoice_id",
            },
        )?;
        let if_match = self
            .if_match
            .filter(|value| !value.is_empty())
            .ok_or_else(|| {
                crate::error::Error::Config(
                    "missing required header `If-Match` for operation `invoices.void`".to_string(),
                )
            })?;
        let path = build_path(
            "/billing/invoices/{invoice_id}/void",
            &[("invoice_id", invoice_id.as_str())],
        )?;
        let request = set_idempotency_key(
            client
                .request(reqwest::Method::POST, &path)
                .header("If-Match", if_match),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for InvoicesVoidBuilder {
    type Output = crate::error::Result<crate::models::Invoice>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::Invoice>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct InvoicesPaymentsResource {
    client: crate::Client,
}

impl InvoicesPaymentsResource {
    #[must_use = "request builders do nothing until you send or await them"]
    pub fn retrieve(&self) -> InvoicesPaymentsRetrieveBuilder {
        InvoicesPaymentsRetrieveBuilder {
            client: self.client.clone(),
            payment_id: None,
            query: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn retrieve_payout(&self) -> InvoicesPaymentsRetrievePayoutBuilder {
        InvoicesPaymentsRetrievePayoutBuilder {
            client: self.client.clone(),
            payout_id: None,
            query: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn retrieve_refund(&self) -> InvoicesPaymentsRetrieveRefundBuilder {
        InvoicesPaymentsRetrieveRefundBuilder {
            client: self.client.clone(),
            refund_id: None,
            query: None,
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct InvoicesPaymentsRetrieveBuilder {
    client: crate::Client,
    payment_id: Option<String>,
    query: Option<serde_json::Value>,
}

impl InvoicesPaymentsRetrieveBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn payment_id(mut self, payment_id: impl Into<String>) -> Self {
        self.payment_id = Some(payment_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(self) -> crate::error::Result<Vec<u8>> {
        let client = self.client;
        let payment_id = self.payment_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "invoices.payments.retrieve",
                param: "payment_id",
            },
        )?;
        let query = crate::query::params(self.query)?;
        let path = build_path(
            "/invoices/payments/{payment_id}",
            &[("payment_id", payment_id.as_str())],
        )?;
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        client.handle_bytes(request).await
    }
}

impl std::future::IntoFuture for InvoicesPaymentsRetrieveBuilder {
    type Output = crate::error::Result<Vec<u8>>;
    type IntoFuture = std::pin::Pin<
        Box<dyn std::future::Future<Output = crate::error::Result<Vec<u8>>> + Send + 'static>,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct InvoicesPaymentsRetrievePayoutBuilder {
    client: crate::Client,
    payout_id: Option<String>,
    query: Option<serde_json::Value>,
}

impl InvoicesPaymentsRetrievePayoutBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn payout_id(mut self, payout_id: impl Into<String>) -> Self {
        self.payout_id = Some(payout_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(self) -> crate::error::Result<Vec<u8>> {
        let client = self.client;
        let payout_id = self.payout_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "invoices.payments.retrieve_payout",
                param: "payout_id",
            },
        )?;
        let query = crate::query::params(self.query)?;
        let path = build_path(
            "/invoices/payouts/{payout_id}",
            &[("payout_id", payout_id.as_str())],
        )?;
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        client.handle_bytes(request).await
    }
}

impl std::future::IntoFuture for InvoicesPaymentsRetrievePayoutBuilder {
    type Output = crate::error::Result<Vec<u8>>;
    type IntoFuture = std::pin::Pin<
        Box<dyn std::future::Future<Output = crate::error::Result<Vec<u8>>> + Send + 'static>,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct InvoicesPaymentsRetrieveRefundBuilder {
    client: crate::Client,
    refund_id: Option<String>,
    query: Option<serde_json::Value>,
}

impl InvoicesPaymentsRetrieveRefundBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn refund_id(mut self, refund_id: impl Into<String>) -> Self {
        self.refund_id = Some(refund_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(self) -> crate::error::Result<Vec<u8>> {
        let client = self.client;
        let refund_id = self.refund_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "invoices.payments.retrieve_refund",
                param: "refund_id",
            },
        )?;
        let query = crate::query::params(self.query)?;
        let path = build_path(
            "/invoices/refunds/{refund_id}",
            &[("refund_id", refund_id.as_str())],
        )?;
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        client.handle_bytes(request).await
    }
}

impl std::future::IntoFuture for InvoicesPaymentsRetrieveRefundBuilder {
    type Output = crate::error::Result<Vec<u8>>;
    type IntoFuture = std::pin::Pin<
        Box<dyn std::future::Future<Output = crate::error::Result<Vec<u8>>> + Send + 'static>,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct LicensesResource {
    client: crate::Client,
}

impl LicensesResource {
    #[must_use = "request builders do nothing until you send or await them"]
    pub fn activate(&self) -> LicensesActivateBuilder {
        LicensesActivateBuilder {
            client: self.client.clone(),
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn deactivate(&self) -> LicensesDeactivateBuilder {
        LicensesDeactivateBuilder {
            client: self.client.clone(),
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn validate(&self) -> LicensesValidateBuilder {
        LicensesValidateBuilder {
            client: self.client.clone(),
            body: None,
            idempotency_key: None,
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct LicensesActivateBuilder {
    client: crate::Client,
    body: Option<crate::models::LicensesActivateParams>,
    idempotency_key: Option<String>,
}

impl LicensesActivateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::LicensesActivateParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::LicenseActivateResponse> {
        let client = self.client;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "licenses.activate",
        })?;
        let path = "/licenses/activate".to_string();
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for LicensesActivateBuilder {
    type Output = crate::error::Result<crate::models::LicenseActivateResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<crate::models::LicenseActivateResponse>,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct LicensesDeactivateBuilder {
    client: crate::Client,
    body: Option<crate::models::LicensesDeactivateParams>,
    idempotency_key: Option<String>,
}

impl LicensesDeactivateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::LicensesDeactivateParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<()> {
        let client = self.client;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "licenses.deactivate",
        })?;
        let path = "/licenses/deactivate".to_string();
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_empty(request).await
    }
}

impl std::future::IntoFuture for LicensesDeactivateBuilder {
    type Output = crate::error::Result<()>;
    type IntoFuture = std::pin::Pin<
        Box<dyn std::future::Future<Output = crate::error::Result<()>> + Send + 'static>,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct LicensesValidateBuilder {
    client: crate::Client,
    body: Option<crate::models::LicensesValidateParams>,
    idempotency_key: Option<String>,
}

impl LicensesValidateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::LicensesValidateParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::LicenseValidateResponse> {
        let client = self.client;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "licenses.validate",
        })?;
        let path = "/licenses/validate".to_string();
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for LicensesValidateBuilder {
    type Output = crate::error::Result<crate::models::LicenseValidateResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<crate::models::LicenseValidateResponse>,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct LicenseKeysResource {
    client: crate::Client,
}

impl LicenseKeysResource {
    #[must_use = "request builders do nothing until you send or await them"]
    pub fn create(&self) -> LicenseKeysCreateBuilder {
        LicenseKeysCreateBuilder {
            client: self.client.clone(),
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn retrieve(&self) -> LicenseKeysRetrieveBuilder {
        LicenseKeysRetrieveBuilder {
            client: self.client.clone(),
            id: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn update(&self) -> LicenseKeysUpdateBuilder {
        LicenseKeysUpdateBuilder {
            client: self.client.clone(),
            id: None,
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn list(&self) -> LicenseKeysListBuilder {
        LicenseKeysListBuilder {
            client: self.client.clone(),
            query: None,
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct LicenseKeysCreateBuilder {
    client: crate::Client,
    body: Option<crate::models::LicenseKeysCreateParams>,
    idempotency_key: Option<String>,
}

impl LicenseKeysCreateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::LicenseKeysCreateParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::LicenseKey> {
        let client = self.client;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "license_keys.create",
        })?;
        let path = "/license_keys".to_string();
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for LicenseKeysCreateBuilder {
    type Output = crate::error::Result<crate::models::LicenseKey>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::LicenseKey>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct LicenseKeysRetrieveBuilder {
    client: crate::Client,
    id: Option<String>,
}

impl LicenseKeysRetrieveBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::LicenseKey> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "license_keys.retrieve",
                param: "id",
            },
        )?;
        let path = build_path("/license_keys/{id}", &[("id", id.as_str())])?;
        let request = client.request(reqwest::Method::GET, &path);
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for LicenseKeysRetrieveBuilder {
    type Output = crate::error::Result<crate::models::LicenseKey>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::LicenseKey>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct LicenseKeysUpdateBuilder {
    client: crate::Client,
    id: Option<String>,
    body: Option<crate::models::LicenseKeysUpdateParams>,
    idempotency_key: Option<String>,
}

impl LicenseKeysUpdateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::LicenseKeysUpdateParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::LicenseKey> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "license_keys.update",
                param: "id",
            },
        )?;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "license_keys.update",
        })?;
        let path = build_path("/license_keys/{id}", &[("id", id.as_str())])?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::PATCH, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for LicenseKeysUpdateBuilder {
    type Output = crate::error::Result<crate::models::LicenseKey>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::LicenseKey>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct LicenseKeysListBuilder {
    client: crate::Client,
    query: Option<serde_json::Value>,
}

impl LicenseKeysListBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(
        self,
    ) -> crate::error::Result<crate::models::DefaultPageNumberPagination<crate::models::LicenseKey>>
    {
        let client = self.client;
        let query = crate::query::params(self.query)?;
        let path = "/license_keys".to_string();
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        let mut page = client.handle_response::<crate::models::DefaultPageNumberPagination<crate::models::LicenseKey>>(request).await?;
        page.set_pagination_context(crate::pagination::PaginationContext::new(
            client.clone(),
            reqwest::Method::GET,
            path,
            query,
        ));
        Ok(page)
    }
}

impl std::future::IntoFuture for LicenseKeysListBuilder {
    type Output =
        crate::error::Result<crate::models::DefaultPageNumberPagination<crate::models::LicenseKey>>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<
                        crate::models::DefaultPageNumberPagination<crate::models::LicenseKey>,
                    >,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct LicenseKeyInstancesResource {
    client: crate::Client,
}

impl LicenseKeyInstancesResource {
    #[must_use = "request builders do nothing until you send or await them"]
    pub fn retrieve(&self) -> LicenseKeyInstancesRetrieveBuilder {
        LicenseKeyInstancesRetrieveBuilder {
            client: self.client.clone(),
            id: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn update(&self) -> LicenseKeyInstancesUpdateBuilder {
        LicenseKeyInstancesUpdateBuilder {
            client: self.client.clone(),
            id: None,
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn list(&self) -> LicenseKeyInstancesListBuilder {
        LicenseKeyInstancesListBuilder {
            client: self.client.clone(),
            query: None,
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct LicenseKeyInstancesRetrieveBuilder {
    client: crate::Client,
    id: Option<String>,
}

impl LicenseKeyInstancesRetrieveBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::LicenseKeyInstance> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "license_key_instances.retrieve",
                param: "id",
            },
        )?;
        let path = build_path("/license_key_instances/{id}", &[("id", id.as_str())])?;
        let request = client.request(reqwest::Method::GET, &path);
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for LicenseKeyInstancesRetrieveBuilder {
    type Output = crate::error::Result<crate::models::LicenseKeyInstance>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<crate::models::LicenseKeyInstance>,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct LicenseKeyInstancesUpdateBuilder {
    client: crate::Client,
    id: Option<String>,
    body: Option<crate::models::LicenseKeyInstancesUpdateParams>,
    idempotency_key: Option<String>,
}

impl LicenseKeyInstancesUpdateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::LicenseKeyInstancesUpdateParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::LicenseKeyInstance> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "license_key_instances.update",
                param: "id",
            },
        )?;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "license_key_instances.update",
        })?;
        let path = build_path("/license_key_instances/{id}", &[("id", id.as_str())])?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::PATCH, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for LicenseKeyInstancesUpdateBuilder {
    type Output = crate::error::Result<crate::models::LicenseKeyInstance>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<crate::models::LicenseKeyInstance>,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct LicenseKeyInstancesListBuilder {
    client: crate::Client,
    query: Option<serde_json::Value>,
}

impl LicenseKeyInstancesListBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(
        self,
    ) -> crate::error::Result<
        crate::models::DefaultPageNumberPagination<crate::models::LicenseKeyInstance>,
    > {
        let client = self.client;
        let query = crate::query::params(self.query)?;
        let path = "/license_key_instances".to_string();
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        let mut page = client.handle_response::<crate::models::DefaultPageNumberPagination<crate::models::LicenseKeyInstance>>(request).await?;
        page.set_pagination_context(crate::pagination::PaginationContext::new(
            client.clone(),
            reqwest::Method::GET,
            path,
            query,
        ));
        Ok(page)
    }
}

impl std::future::IntoFuture for LicenseKeyInstancesListBuilder {
    type Output = crate::error::Result<
        crate::models::DefaultPageNumberPagination<crate::models::LicenseKeyInstance>,
    >;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<
                        crate::models::DefaultPageNumberPagination<
                            crate::models::LicenseKeyInstance,
                        >,
                    >,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct CustomersResource {
    client: crate::Client,
}

impl CustomersResource {
    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn customer_portal(&self) -> CustomersCustomerPortalResource {
        CustomersCustomerPortalResource {
            client: self.client.clone(),
        }
    }

    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn wallets(&self) -> CustomersWalletsResource {
        CustomersWalletsResource {
            client: self.client.clone(),
        }
    }

    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn emails(&self) -> CustomersEmailsResource {
        CustomersEmailsResource {
            client: self.client.clone(),
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn create(&self) -> CustomersCreateBuilder {
        CustomersCreateBuilder {
            client: self.client.clone(),
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn retrieve(&self) -> CustomersRetrieveBuilder {
        CustomersRetrieveBuilder {
            client: self.client.clone(),
            customer_id: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn update(&self) -> CustomersUpdateBuilder {
        CustomersUpdateBuilder {
            client: self.client.clone(),
            customer_id: None,
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn list(&self) -> CustomersListBuilder {
        CustomersListBuilder {
            client: self.client.clone(),
            query: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn delete_payment_method(&self) -> CustomersDeletePaymentMethodBuilder {
        CustomersDeletePaymentMethodBuilder {
            client: self.client.clone(),
            customer_id: None,
            payment_method_id: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn list_credit_entitlements(&self) -> CustomersListCreditEntitlementsBuilder {
        CustomersListCreditEntitlementsBuilder {
            client: self.client.clone(),
            customer_id: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn list_entitlement_grants(&self) -> CustomersListEntitlementGrantsBuilder {
        CustomersListEntitlementGrantsBuilder {
            client: self.client.clone(),
            customer_id: None,
            query: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn list_entitlements(&self) -> CustomersListEntitlementsBuilder {
        CustomersListEntitlementsBuilder {
            client: self.client.clone(),
            customer_id: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn retrieve_payment_methods(&self) -> CustomersRetrievePaymentMethodsBuilder {
        CustomersRetrievePaymentMethodsBuilder {
            client: self.client.clone(),
            customer_id: None,
            query: None,
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct CustomersCreateBuilder {
    client: crate::Client,
    body: Option<crate::models::CustomersCreateParams>,
    idempotency_key: Option<String>,
}

impl CustomersCreateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::CustomersCreateParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::Customer> {
        let client = self.client;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "customers.create",
        })?;
        let path = "/customers".to_string();
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for CustomersCreateBuilder {
    type Output = crate::error::Result<crate::models::Customer>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::Customer>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct CustomersRetrieveBuilder {
    client: crate::Client,
    customer_id: Option<String>,
}

impl CustomersRetrieveBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn customer_id(mut self, customer_id: impl Into<String>) -> Self {
        self.customer_id = Some(customer_id.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::Customer> {
        let client = self.client;
        let customer_id = self.customer_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "customers.retrieve",
                param: "customer_id",
            },
        )?;
        let path = build_path(
            "/customers/{customer_id}",
            &[("customer_id", customer_id.as_str())],
        )?;
        let request = client.request(reqwest::Method::GET, &path);
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for CustomersRetrieveBuilder {
    type Output = crate::error::Result<crate::models::Customer>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::Customer>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct CustomersUpdateBuilder {
    client: crate::Client,
    customer_id: Option<String>,
    body: Option<crate::models::CustomersUpdateParams>,
    idempotency_key: Option<String>,
}

impl CustomersUpdateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn customer_id(mut self, customer_id: impl Into<String>) -> Self {
        self.customer_id = Some(customer_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::CustomersUpdateParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::Customer> {
        let client = self.client;
        let customer_id = self.customer_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "customers.update",
                param: "customer_id",
            },
        )?;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "customers.update",
        })?;
        let path = build_path(
            "/customers/{customer_id}",
            &[("customer_id", customer_id.as_str())],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::PATCH, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for CustomersUpdateBuilder {
    type Output = crate::error::Result<crate::models::Customer>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::Customer>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct CustomersListBuilder {
    client: crate::Client,
    query: Option<serde_json::Value>,
}

impl CustomersListBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(
        self,
    ) -> crate::error::Result<crate::models::DefaultPageNumberPagination<crate::models::Customer>>
    {
        let client = self.client;
        let query = crate::query::params(self.query)?;
        let path = "/customers".to_string();
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        let mut page = client
            .handle_response::<crate::models::DefaultPageNumberPagination<crate::models::Customer>>(
                request,
            )
            .await?;
        page.set_pagination_context(crate::pagination::PaginationContext::new(
            client.clone(),
            reqwest::Method::GET,
            path,
            query,
        ));
        Ok(page)
    }
}

impl std::future::IntoFuture for CustomersListBuilder {
    type Output =
        crate::error::Result<crate::models::DefaultPageNumberPagination<crate::models::Customer>>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<
                        crate::models::DefaultPageNumberPagination<crate::models::Customer>,
                    >,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct CustomersDeletePaymentMethodBuilder {
    client: crate::Client,
    customer_id: Option<String>,
    payment_method_id: Option<String>,
    idempotency_key: Option<String>,
}

impl CustomersDeletePaymentMethodBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn customer_id(mut self, customer_id: impl Into<String>) -> Self {
        self.customer_id = Some(customer_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn payment_method_id(mut self, payment_method_id: impl Into<String>) -> Self {
        self.payment_method_id = Some(payment_method_id.into());
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<()> {
        let client = self.client;
        let customer_id = self.customer_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "customers.delete_payment_method",
                param: "customer_id",
            },
        )?;
        let payment_method_id = self
            .payment_method_id
            .filter(|value| !value.is_empty())
            .ok_or(crate::error::Error::MissingPathParam {
                operation: "customers.delete_payment_method",
                param: "payment_method_id",
            })?;
        let path = build_path(
            "/customers/{customer_id}/payment-methods/{payment_method_id}",
            &[
                ("customer_id", customer_id.as_str()),
                ("payment_method_id", payment_method_id.as_str()),
            ],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::DELETE, &path),
            self.idempotency_key,
        );
        client.handle_empty(request).await
    }
}

impl std::future::IntoFuture for CustomersDeletePaymentMethodBuilder {
    type Output = crate::error::Result<()>;
    type IntoFuture = std::pin::Pin<
        Box<dyn std::future::Future<Output = crate::error::Result<()>> + Send + 'static>,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct CustomersListCreditEntitlementsBuilder {
    client: crate::Client,
    customer_id: Option<String>,
}

impl CustomersListCreditEntitlementsBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn customer_id(mut self, customer_id: impl Into<String>) -> Self {
        self.customer_id = Some(customer_id.into());
        self
    }

    pub async fn send(
        self,
    ) -> crate::error::Result<crate::models::CustomerListCreditEntitlementsResponse> {
        let client = self.client;
        let customer_id = self.customer_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "customers.list_credit_entitlements",
                param: "customer_id",
            },
        )?;
        let path = build_path(
            "/customers/{customer_id}/credit-entitlements",
            &[("customer_id", customer_id.as_str())],
        )?;
        let request = client.request(reqwest::Method::GET, &path);
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for CustomersListCreditEntitlementsBuilder {
    type Output = crate::error::Result<crate::models::CustomerListCreditEntitlementsResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<
                        crate::models::CustomerListCreditEntitlementsResponse,
                    >,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct CustomersListEntitlementGrantsBuilder {
    client: crate::Client,
    customer_id: Option<String>,
    query: Option<serde_json::Value>,
}

impl CustomersListEntitlementGrantsBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn customer_id(mut self, customer_id: impl Into<String>) -> Self {
        self.customer_id = Some(customer_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(
        self,
    ) -> crate::error::Result<
        crate::models::DefaultPageNumberPagination<crate::models::EntitlementGrant>,
    > {
        let client = self.client;
        let customer_id = self.customer_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "customers.list_entitlement_grants",
                param: "customer_id",
            },
        )?;
        let query = crate::query::params(self.query)?;
        let path = build_path(
            "/customers/{customer_id}/entitlement-grants",
            &[("customer_id", customer_id.as_str())],
        )?;
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        let mut page = client.handle_response::<crate::models::DefaultPageNumberPagination<crate::models::EntitlementGrant>>(request).await?;
        page.set_pagination_context(crate::pagination::PaginationContext::new(
            client.clone(),
            reqwest::Method::GET,
            path,
            query,
        ));
        Ok(page)
    }
}

impl std::future::IntoFuture for CustomersListEntitlementGrantsBuilder {
    type Output = crate::error::Result<
        crate::models::DefaultPageNumberPagination<crate::models::EntitlementGrant>,
    >;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<
                        crate::models::DefaultPageNumberPagination<crate::models::EntitlementGrant>,
                    >,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct CustomersListEntitlementsBuilder {
    client: crate::Client,
    customer_id: Option<String>,
}

impl CustomersListEntitlementsBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn customer_id(mut self, customer_id: impl Into<String>) -> Self {
        self.customer_id = Some(customer_id.into());
        self
    }

    pub async fn send(
        self,
    ) -> crate::error::Result<crate::models::CustomerListEntitlementsResponse> {
        let client = self.client;
        let customer_id = self.customer_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "customers.list_entitlements",
                param: "customer_id",
            },
        )?;
        let path = build_path(
            "/customers/{customer_id}/entitlements",
            &[("customer_id", customer_id.as_str())],
        )?;
        let request = client.request(reqwest::Method::GET, &path);
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for CustomersListEntitlementsBuilder {
    type Output = crate::error::Result<crate::models::CustomerListEntitlementsResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<crate::models::CustomerListEntitlementsResponse>,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct CustomersRetrievePaymentMethodsBuilder {
    client: crate::Client,
    customer_id: Option<String>,
    query: Option<serde_json::Value>,
}

impl CustomersRetrievePaymentMethodsBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn customer_id(mut self, customer_id: impl Into<String>) -> Self {
        self.customer_id = Some(customer_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(
        self,
    ) -> crate::error::Result<crate::models::CustomerRetrievePaymentMethodsResponse> {
        let client = self.client;
        let customer_id = self.customer_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "customers.retrieve_payment_methods",
                param: "customer_id",
            },
        )?;
        let query = crate::query::params(self.query)?;
        let path = build_path(
            "/customers/{customer_id}/payment-methods",
            &[("customer_id", customer_id.as_str())],
        )?;
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for CustomersRetrievePaymentMethodsBuilder {
    type Output = crate::error::Result<crate::models::CustomerRetrievePaymentMethodsResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<
                        crate::models::CustomerRetrievePaymentMethodsResponse,
                    >,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct CustomersCustomerPortalResource {
    client: crate::Client,
}

impl CustomersCustomerPortalResource {
    #[must_use = "request builders do nothing until you send or await them"]
    pub fn create(&self) -> CustomersCustomerPortalCreateBuilder {
        CustomersCustomerPortalCreateBuilder {
            client: self.client.clone(),
            customer_id: None,
            query: None,
            idempotency_key: None,
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct CustomersCustomerPortalCreateBuilder {
    client: crate::Client,
    customer_id: Option<String>,
    query: Option<serde_json::Value>,
    idempotency_key: Option<String>,
}

impl CustomersCustomerPortalCreateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn customer_id(mut self, customer_id: impl Into<String>) -> Self {
        self.customer_id = Some(customer_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::CustomerPortalSession> {
        let client = self.client;
        let customer_id = self.customer_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "customers.customer_portal.create",
                param: "customer_id",
            },
        )?;
        let query = crate::query::params(self.query)?;
        let path = build_path(
            "/customers/{customer_id}/customer-portal/session",
            &[("customer_id", customer_id.as_str())],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path).query(&query),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for CustomersCustomerPortalCreateBuilder {
    type Output = crate::error::Result<crate::models::CustomerPortalSession>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<crate::models::CustomerPortalSession>,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct CustomersWalletsResource {
    client: crate::Client,
}

impl CustomersWalletsResource {
    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn ledger_entries(&self) -> CustomersWalletsLedgerEntriesResource {
        CustomersWalletsLedgerEntriesResource {
            client: self.client.clone(),
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn list(&self) -> CustomersWalletsListBuilder {
        CustomersWalletsListBuilder {
            client: self.client.clone(),
            customer_id: None,
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct CustomersWalletsListBuilder {
    client: crate::Client,
    customer_id: Option<String>,
}

impl CustomersWalletsListBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn customer_id(mut self, customer_id: impl Into<String>) -> Self {
        self.customer_id = Some(customer_id.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::WalletListResponse> {
        let client = self.client;
        let customer_id = self.customer_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "customers.wallets.list",
                param: "customer_id",
            },
        )?;
        let path = build_path(
            "/customers/{customer_id}/wallets",
            &[("customer_id", customer_id.as_str())],
        )?;
        let request = client.request(reqwest::Method::GET, &path);
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for CustomersWalletsListBuilder {
    type Output = crate::error::Result<crate::models::WalletListResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<crate::models::WalletListResponse>,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct CustomersWalletsLedgerEntriesResource {
    client: crate::Client,
}

impl CustomersWalletsLedgerEntriesResource {
    #[must_use = "request builders do nothing until you send or await them"]
    pub fn create(&self) -> CustomersWalletsLedgerEntriesCreateBuilder {
        CustomersWalletsLedgerEntriesCreateBuilder {
            client: self.client.clone(),
            customer_id: None,
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn list(&self) -> CustomersWalletsLedgerEntriesListBuilder {
        CustomersWalletsLedgerEntriesListBuilder {
            client: self.client.clone(),
            customer_id: None,
            query: None,
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct CustomersWalletsLedgerEntriesCreateBuilder {
    client: crate::Client,
    customer_id: Option<String>,
    body: Option<crate::models::CustomersWalletsLedgerEntriesCreateParams>,
    idempotency_key: Option<String>,
}

impl CustomersWalletsLedgerEntriesCreateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn customer_id(mut self, customer_id: impl Into<String>) -> Self {
        self.customer_id = Some(customer_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::CustomersWalletsLedgerEntriesCreateParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::CustomerWallet> {
        let client = self.client;
        let customer_id = self.customer_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "customers.wallets.ledger_entries.create",
                param: "customer_id",
            },
        )?;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "customers.wallets.ledger_entries.create",
        })?;
        let path = build_path(
            "/customers/{customer_id}/wallets/ledger-entries",
            &[("customer_id", customer_id.as_str())],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for CustomersWalletsLedgerEntriesCreateBuilder {
    type Output = crate::error::Result<crate::models::CustomerWallet>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::CustomerWallet>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct CustomersWalletsLedgerEntriesListBuilder {
    client: crate::Client,
    customer_id: Option<String>,
    query: Option<serde_json::Value>,
}

impl CustomersWalletsLedgerEntriesListBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn customer_id(mut self, customer_id: impl Into<String>) -> Self {
        self.customer_id = Some(customer_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(
        self,
    ) -> crate::error::Result<
        crate::models::DefaultPageNumberPagination<crate::models::CustomerWalletTransaction>,
    > {
        let client = self.client;
        let customer_id = self.customer_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "customers.wallets.ledger_entries.list",
                param: "customer_id",
            },
        )?;
        let query = crate::query::params(self.query)?;
        let path = build_path(
            "/customers/{customer_id}/wallets/ledger-entries",
            &[("customer_id", customer_id.as_str())],
        )?;
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        let mut page = client.handle_response::<crate::models::DefaultPageNumberPagination<crate::models::CustomerWalletTransaction>>(request).await?;
        page.set_pagination_context(crate::pagination::PaginationContext::new(
            client.clone(),
            reqwest::Method::GET,
            path,
            query,
        ));
        Ok(page)
    }
}

impl std::future::IntoFuture for CustomersWalletsLedgerEntriesListBuilder {
    type Output = crate::error::Result<
        crate::models::DefaultPageNumberPagination<crate::models::CustomerWalletTransaction>,
    >;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<
                        crate::models::DefaultPageNumberPagination<
                            crate::models::CustomerWalletTransaction,
                        >,
                    >,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct CustomersEmailsResource {
    client: crate::Client,
}

impl CustomersEmailsResource {
    #[must_use = "request builders do nothing until you send or await them"]
    pub fn list(&self) -> CustomersEmailsListBuilder {
        CustomersEmailsListBuilder {
            client: self.client.clone(),
            customer_id: None,
            query: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn retrieve_body(&self) -> CustomersEmailsRetrieveBodyBuilder {
        CustomersEmailsRetrieveBodyBuilder {
            client: self.client.clone(),
            customer_id: None,
            email_log_id: None,
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct CustomersEmailsListBuilder {
    client: crate::Client,
    customer_id: Option<String>,
    query: Option<serde_json::Value>,
}

impl CustomersEmailsListBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn customer_id(mut self, customer_id: impl Into<String>) -> Self {
        self.customer_id = Some(customer_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(
        self,
    ) -> crate::error::Result<crate::models::DefaultPageNumberPagination<crate::models::EmailLogItem>>
    {
        let client = self.client;
        let customer_id = self.customer_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "customers.emails.list",
                param: "customer_id",
            },
        )?;
        let query = crate::query::params(self.query)?;
        let path = build_path(
            "/customers/{customer_id}/emails",
            &[("customer_id", customer_id.as_str())],
        )?;
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        let mut page = client.handle_response::<crate::models::DefaultPageNumberPagination<crate::models::EmailLogItem>>(request).await?;
        page.set_pagination_context(crate::pagination::PaginationContext::new(
            client.clone(),
            reqwest::Method::GET,
            path,
            query,
        ));
        Ok(page)
    }
}

impl std::future::IntoFuture for CustomersEmailsListBuilder {
    type Output = crate::error::Result<
        crate::models::DefaultPageNumberPagination<crate::models::EmailLogItem>,
    >;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<
                        crate::models::DefaultPageNumberPagination<crate::models::EmailLogItem>,
                    >,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct CustomersEmailsRetrieveBodyBuilder {
    client: crate::Client,
    customer_id: Option<String>,
    email_log_id: Option<String>,
}

impl CustomersEmailsRetrieveBodyBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn customer_id(mut self, customer_id: impl Into<String>) -> Self {
        self.customer_id = Some(customer_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn email_log_id(mut self, email_log_id: impl Into<String>) -> Self {
        self.email_log_id = Some(email_log_id.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::EmailBody> {
        let client = self.client;
        let customer_id = self.customer_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "customers.emails.retrieve_body",
                param: "customer_id",
            },
        )?;
        let email_log_id = self.email_log_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "customers.emails.retrieve_body",
                param: "email_log_id",
            },
        )?;
        let path = build_path(
            "/customers/{customer_id}/emails/{email_log_id}/body",
            &[
                ("customer_id", customer_id.as_str()),
                ("email_log_id", email_log_id.as_str()),
            ],
        )?;
        let request = client.request(reqwest::Method::GET, &path);
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for CustomersEmailsRetrieveBodyBuilder {
    type Output = crate::error::Result<crate::models::EmailBody>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::EmailBody>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct BlocklistResource {
    client: crate::Client,
}

impl BlocklistResource {
    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn customers(&self) -> BlocklistCustomersResource {
        BlocklistCustomersResource {
            client: self.client.clone(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct BlocklistCustomersResource {
    client: crate::Client,
}

impl BlocklistCustomersResource {
    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn notes(&self) -> BlocklistCustomersNotesResource {
        BlocklistCustomersNotesResource {
            client: self.client.clone(),
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn create(&self) -> BlocklistCustomersCreateBuilder {
        BlocklistCustomersCreateBuilder {
            client: self.client.clone(),
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn retrieve(&self) -> BlocklistCustomersRetrieveBuilder {
        BlocklistCustomersRetrieveBuilder {
            client: self.client.clone(),
            entry_id: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn list(&self) -> BlocklistCustomersListBuilder {
        BlocklistCustomersListBuilder {
            client: self.client.clone(),
            query: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn delete(&self) -> BlocklistCustomersDeleteBuilder {
        BlocklistCustomersDeleteBuilder {
            client: self.client.clone(),
            entry_id: None,
            idempotency_key: None,
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct BlocklistCustomersCreateBuilder {
    client: crate::Client,
    body: Option<serde_json::Value>,
    idempotency_key: Option<String>,
}

impl BlocklistCustomersCreateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: serde_json::Value) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::BlockedCustomer> {
        let client = self.client;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "blocklist.customers.create",
        })?;
        let path = "/blocklist/customers".to_string();
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for BlocklistCustomersCreateBuilder {
    type Output = crate::error::Result<crate::models::BlockedCustomer>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::BlockedCustomer>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct BlocklistCustomersRetrieveBuilder {
    client: crate::Client,
    entry_id: Option<String>,
}

impl BlocklistCustomersRetrieveBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn entry_id(mut self, entry_id: impl Into<String>) -> Self {
        self.entry_id = Some(entry_id.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::BlockedCustomer> {
        let client = self.client;
        let entry_id = self.entry_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "blocklist.customers.retrieve",
                param: "entry_id",
            },
        )?;
        let path = build_path(
            "/blocklist/customers/{entry_id}",
            &[("entry_id", entry_id.as_str())],
        )?;
        let request = client.request(reqwest::Method::GET, &path);
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for BlocklistCustomersRetrieveBuilder {
    type Output = crate::error::Result<crate::models::BlockedCustomer>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::BlockedCustomer>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct BlocklistCustomersListBuilder {
    client: crate::Client,
    query: Option<serde_json::Value>,
}

impl BlocklistCustomersListBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(
        self,
    ) -> crate::error::Result<
        crate::models::DefaultPageNumberPagination<crate::models::BlockedCustomer>,
    > {
        let client = self.client;
        let query = crate::query::params(self.query)?;
        let path = "/blocklist/customers".to_string();
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        let mut page = client.handle_response::<crate::models::DefaultPageNumberPagination<crate::models::BlockedCustomer>>(request).await?;
        page.set_pagination_context(crate::pagination::PaginationContext::new(
            client.clone(),
            reqwest::Method::GET,
            path,
            query,
        ));
        Ok(page)
    }
}

impl std::future::IntoFuture for BlocklistCustomersListBuilder {
    type Output = crate::error::Result<
        crate::models::DefaultPageNumberPagination<crate::models::BlockedCustomer>,
    >;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<
                        crate::models::DefaultPageNumberPagination<crate::models::BlockedCustomer>,
                    >,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct BlocklistCustomersDeleteBuilder {
    client: crate::Client,
    entry_id: Option<String>,
    idempotency_key: Option<String>,
}

impl BlocklistCustomersDeleteBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn entry_id(mut self, entry_id: impl Into<String>) -> Self {
        self.entry_id = Some(entry_id.into());
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<()> {
        let client = self.client;
        let entry_id = self.entry_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "blocklist.customers.delete",
                param: "entry_id",
            },
        )?;
        let path = build_path(
            "/blocklist/customers/{entry_id}",
            &[("entry_id", entry_id.as_str())],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::DELETE, &path),
            self.idempotency_key,
        );
        client.handle_empty(request).await
    }
}

impl std::future::IntoFuture for BlocklistCustomersDeleteBuilder {
    type Output = crate::error::Result<()>;
    type IntoFuture = std::pin::Pin<
        Box<dyn std::future::Future<Output = crate::error::Result<()>> + Send + 'static>,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct BlocklistCustomersNotesResource {
    client: crate::Client,
}

impl BlocklistCustomersNotesResource {
    #[must_use = "request builders do nothing until you send or await them"]
    pub fn create(&self) -> BlocklistCustomersNotesCreateBuilder {
        BlocklistCustomersNotesCreateBuilder {
            client: self.client.clone(),
            entry_id: None,
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn update(&self) -> BlocklistCustomersNotesUpdateBuilder {
        BlocklistCustomersNotesUpdateBuilder {
            client: self.client.clone(),
            entry_id: None,
            note_id: None,
            body: None,
            idempotency_key: None,
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct BlocklistCustomersNotesCreateBuilder {
    client: crate::Client,
    entry_id: Option<String>,
    body: Option<crate::models::InvoicesAddNoteParams>,
    idempotency_key: Option<String>,
}

impl BlocklistCustomersNotesCreateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn entry_id(mut self, entry_id: impl Into<String>) -> Self {
        self.entry_id = Some(entry_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::InvoicesAddNoteParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::BlockedCustomerNote> {
        let client = self.client;
        let entry_id = self.entry_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "blocklist.customers.notes.create",
                param: "entry_id",
            },
        )?;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "blocklist.customers.notes.create",
        })?;
        let path = build_path(
            "/blocklist/customers/{entry_id}/notes",
            &[("entry_id", entry_id.as_str())],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for BlocklistCustomersNotesCreateBuilder {
    type Output = crate::error::Result<crate::models::BlockedCustomerNote>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<crate::models::BlockedCustomerNote>,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct BlocklistCustomersNotesUpdateBuilder {
    client: crate::Client,
    entry_id: Option<String>,
    note_id: Option<String>,
    body: Option<crate::models::BlocklistCustomersNotesUpdateParams>,
    idempotency_key: Option<String>,
}

impl BlocklistCustomersNotesUpdateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn entry_id(mut self, entry_id: impl Into<String>) -> Self {
        self.entry_id = Some(entry_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn note_id(mut self, note_id: impl Into<String>) -> Self {
        self.note_id = Some(note_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::BlocklistCustomersNotesUpdateParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::BlockedCustomerNote> {
        let client = self.client;
        let entry_id = self.entry_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "blocklist.customers.notes.update",
                param: "entry_id",
            },
        )?;
        let note_id = self.note_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "blocklist.customers.notes.update",
                param: "note_id",
            },
        )?;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "blocklist.customers.notes.update",
        })?;
        let path = build_path(
            "/blocklist/customers/{entry_id}/notes/{note_id}",
            &[
                ("entry_id", entry_id.as_str()),
                ("note_id", note_id.as_str()),
            ],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::PATCH, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for BlocklistCustomersNotesUpdateBuilder {
    type Output = crate::error::Result<crate::models::BlockedCustomerNote>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<crate::models::BlockedCustomerNote>,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct RefundsResource {
    client: crate::Client,
}

impl RefundsResource {
    #[must_use = "request builders do nothing until you send or await them"]
    pub fn create(&self) -> RefundsCreateBuilder {
        RefundsCreateBuilder {
            client: self.client.clone(),
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn retrieve(&self) -> RefundsRetrieveBuilder {
        RefundsRetrieveBuilder {
            client: self.client.clone(),
            refund_id: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn list(&self) -> RefundsListBuilder {
        RefundsListBuilder {
            client: self.client.clone(),
            query: None,
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct RefundsCreateBuilder {
    client: crate::Client,
    body: Option<crate::models::RefundsCreateParams>,
    idempotency_key: Option<String>,
}

impl RefundsCreateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::RefundsCreateParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::Refund> {
        let client = self.client;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "refunds.create",
        })?;
        let path = "/refunds".to_string();
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for RefundsCreateBuilder {
    type Output = crate::error::Result<crate::models::Refund>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::Refund>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct RefundsRetrieveBuilder {
    client: crate::Client,
    refund_id: Option<String>,
}

impl RefundsRetrieveBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn refund_id(mut self, refund_id: impl Into<String>) -> Self {
        self.refund_id = Some(refund_id.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::Refund> {
        let client = self.client;
        let refund_id = self.refund_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "refunds.retrieve",
                param: "refund_id",
            },
        )?;
        let path = build_path("/refunds/{refund_id}", &[("refund_id", refund_id.as_str())])?;
        let request = client.request(reqwest::Method::GET, &path);
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for RefundsRetrieveBuilder {
    type Output = crate::error::Result<crate::models::Refund>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::Refund>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct RefundsListBuilder {
    client: crate::Client,
    query: Option<serde_json::Value>,
}

impl RefundsListBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(
        self,
    ) -> crate::error::Result<
        crate::models::DefaultPageNumberPagination<crate::models::RefundListItem>,
    > {
        let client = self.client;
        let query = crate::query::params(self.query)?;
        let path = "/refunds".to_string();
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        let mut page = client.handle_response::<crate::models::DefaultPageNumberPagination<crate::models::RefundListItem>>(request).await?;
        page.set_pagination_context(crate::pagination::PaginationContext::new(
            client.clone(),
            reqwest::Method::GET,
            path,
            query,
        ));
        Ok(page)
    }
}

impl std::future::IntoFuture for RefundsListBuilder {
    type Output = crate::error::Result<
        crate::models::DefaultPageNumberPagination<crate::models::RefundListItem>,
    >;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<
                        crate::models::DefaultPageNumberPagination<crate::models::RefundListItem>,
                    >,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct DisputesResource {
    client: crate::Client,
}

impl DisputesResource {
    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn evidences(&self) -> DisputesEvidencesResource {
        DisputesEvidencesResource {
            client: self.client.clone(),
        }
    }

    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn evidence_files(&self) -> DisputesEvidenceFilesResource {
        DisputesEvidenceFilesResource {
            client: self.client.clone(),
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn retrieve(&self) -> DisputesRetrieveBuilder {
        DisputesRetrieveBuilder {
            client: self.client.clone(),
            dispute_id: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn list(&self) -> DisputesListBuilder {
        DisputesListBuilder {
            client: self.client.clone(),
            query: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn accept(&self) -> DisputesAcceptBuilder {
        DisputesAcceptBuilder {
            client: self.client.clone(),
            dispute_id: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn challenge(&self) -> DisputesChallengeBuilder {
        DisputesChallengeBuilder {
            client: self.client.clone(),
            dispute_id: None,
            body: None,
            idempotency_key: None,
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct DisputesRetrieveBuilder {
    client: crate::Client,
    dispute_id: Option<String>,
}

impl DisputesRetrieveBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn dispute_id(mut self, dispute_id: impl Into<String>) -> Self {
        self.dispute_id = Some(dispute_id.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::GetDispute> {
        let client = self.client;
        let dispute_id = self.dispute_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "disputes.retrieve",
                param: "dispute_id",
            },
        )?;
        let path = build_path(
            "/disputes/{dispute_id}",
            &[("dispute_id", dispute_id.as_str())],
        )?;
        let request = client.request(reqwest::Method::GET, &path);
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for DisputesRetrieveBuilder {
    type Output = crate::error::Result<crate::models::GetDispute>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::GetDispute>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct DisputesListBuilder {
    client: crate::Client,
    query: Option<serde_json::Value>,
}

impl DisputesListBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(
        self,
    ) -> crate::error::Result<
        crate::models::DefaultPageNumberPagination<crate::models::DisputeListResponse>,
    > {
        let client = self.client;
        let query = crate::query::params(self.query)?;
        let path = "/disputes".to_string();
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        let mut page = client.handle_response::<crate::models::DefaultPageNumberPagination<crate::models::DisputeListResponse>>(request).await?;
        page.set_pagination_context(crate::pagination::PaginationContext::new(
            client.clone(),
            reqwest::Method::GET,
            path,
            query,
        ));
        Ok(page)
    }
}

impl std::future::IntoFuture for DisputesListBuilder {
    type Output = crate::error::Result<
        crate::models::DefaultPageNumberPagination<crate::models::DisputeListResponse>,
    >;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<
                        crate::models::DefaultPageNumberPagination<
                            crate::models::DisputeListResponse,
                        >,
                    >,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct DisputesAcceptBuilder {
    client: crate::Client,
    dispute_id: Option<String>,
    idempotency_key: Option<String>,
}

impl DisputesAcceptBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn dispute_id(mut self, dispute_id: impl Into<String>) -> Self {
        self.dispute_id = Some(dispute_id.into());
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::GetDispute> {
        let client = self.client;
        let dispute_id = self.dispute_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "disputes.accept",
                param: "dispute_id",
            },
        )?;
        let path = build_path(
            "/disputes/{dispute_id}/accept",
            &[("dispute_id", dispute_id.as_str())],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for DisputesAcceptBuilder {
    type Output = crate::error::Result<crate::models::GetDispute>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::GetDispute>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct DisputesChallengeBuilder {
    client: crate::Client,
    dispute_id: Option<String>,
    body: Option<crate::models::DisputesChallengeParams>,
    idempotency_key: Option<String>,
}

impl DisputesChallengeBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn dispute_id(mut self, dispute_id: impl Into<String>) -> Self {
        self.dispute_id = Some(dispute_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::DisputesChallengeParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::GetDispute> {
        let client = self.client;
        let dispute_id = self.dispute_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "disputes.challenge",
                param: "dispute_id",
            },
        )?;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "disputes.challenge",
        })?;
        let path = build_path(
            "/disputes/{dispute_id}/challenge",
            &[("dispute_id", dispute_id.as_str())],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for DisputesChallengeBuilder {
    type Output = crate::error::Result<crate::models::GetDispute>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::GetDispute>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct DisputesEvidencesResource {
    client: crate::Client,
}

impl DisputesEvidencesResource {
    #[must_use = "request builders do nothing until you send or await them"]
    pub fn retrieve(&self) -> DisputesEvidencesRetrieveBuilder {
        DisputesEvidencesRetrieveBuilder {
            client: self.client.clone(),
            dispute_id: None,
            evidence_id: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn list(&self) -> DisputesEvidencesListBuilder {
        DisputesEvidencesListBuilder {
            client: self.client.clone(),
            dispute_id: None,
            query: None,
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct DisputesEvidencesRetrieveBuilder {
    client: crate::Client,
    dispute_id: Option<String>,
    evidence_id: Option<String>,
}

impl DisputesEvidencesRetrieveBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn dispute_id(mut self, dispute_id: impl Into<String>) -> Self {
        self.dispute_id = Some(dispute_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn evidence_id(mut self, evidence_id: impl Into<String>) -> Self {
        self.evidence_id = Some(evidence_id.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::DisputeEvidence> {
        let client = self.client;
        let dispute_id = self.dispute_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "disputes.evidences.retrieve",
                param: "dispute_id",
            },
        )?;
        let evidence_id = self.evidence_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "disputes.evidences.retrieve",
                param: "evidence_id",
            },
        )?;
        let path = build_path(
            "/disputes/{dispute_id}/evidences/{evidence_id}",
            &[
                ("dispute_id", dispute_id.as_str()),
                ("evidence_id", evidence_id.as_str()),
            ],
        )?;
        let request = client.request(reqwest::Method::GET, &path);
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for DisputesEvidencesRetrieveBuilder {
    type Output = crate::error::Result<crate::models::DisputeEvidence>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::DisputeEvidence>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct DisputesEvidencesListBuilder {
    client: crate::Client,
    dispute_id: Option<String>,
    query: Option<serde_json::Value>,
}

impl DisputesEvidencesListBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn dispute_id(mut self, dispute_id: impl Into<String>) -> Self {
        self.dispute_id = Some(dispute_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(
        self,
    ) -> crate::error::Result<
        crate::models::DefaultPageNumberPagination<crate::models::DisputeEvidence>,
    > {
        let client = self.client;
        let dispute_id = self.dispute_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "disputes.evidences.list",
                param: "dispute_id",
            },
        )?;
        let query = crate::query::params(self.query)?;
        let path = build_path(
            "/disputes/{dispute_id}/evidences",
            &[("dispute_id", dispute_id.as_str())],
        )?;
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        let mut page = client.handle_response::<crate::models::DefaultPageNumberPagination<crate::models::DisputeEvidence>>(request).await?;
        page.set_pagination_context(crate::pagination::PaginationContext::new(
            client.clone(),
            reqwest::Method::GET,
            path,
            query,
        ));
        Ok(page)
    }
}

impl std::future::IntoFuture for DisputesEvidencesListBuilder {
    type Output = crate::error::Result<
        crate::models::DefaultPageNumberPagination<crate::models::DisputeEvidence>,
    >;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<
                        crate::models::DefaultPageNumberPagination<crate::models::DisputeEvidence>,
                    >,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct DisputesEvidenceFilesResource {
    client: crate::Client,
}

impl DisputesEvidenceFilesResource {
    #[must_use = "request builders do nothing until you send or await them"]
    pub fn create(&self) -> DisputesEvidenceFilesCreateBuilder {
        DisputesEvidenceFilesCreateBuilder {
            client: self.client.clone(),
            dispute_id: None,
            idempotency_key: None,
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct DisputesEvidenceFilesCreateBuilder {
    client: crate::Client,
    dispute_id: Option<String>,
    idempotency_key: Option<String>,
}

impl DisputesEvidenceFilesCreateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn dispute_id(mut self, dispute_id: impl Into<String>) -> Self {
        self.dispute_id = Some(dispute_id.into());
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::EvidenceFileUpload> {
        let client = self.client;
        let dispute_id = self.dispute_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "disputes.evidence_files.create",
                param: "dispute_id",
            },
        )?;
        let path = build_path(
            "/disputes/{dispute_id}/evidence-files",
            &[("dispute_id", dispute_id.as_str())],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for DisputesEvidenceFilesCreateBuilder {
    type Output = crate::error::Result<crate::models::EvidenceFileUpload>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<crate::models::EvidenceFileUpload>,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct PayoutsResource {
    client: crate::Client,
}

impl PayoutsResource {
    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn breakup(&self) -> PayoutsBreakupResource {
        PayoutsBreakupResource {
            client: self.client.clone(),
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn list(&self) -> PayoutsListBuilder {
        PayoutsListBuilder {
            client: self.client.clone(),
            query: None,
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct PayoutsListBuilder {
    client: crate::Client,
    query: Option<serde_json::Value>,
}

impl PayoutsListBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(
        self,
    ) -> crate::error::Result<
        crate::models::DefaultPageNumberPagination<crate::models::PayoutListResponse>,
    > {
        let client = self.client;
        let query = crate::query::params(self.query)?;
        let path = "/payouts".to_string();
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        let mut page = client.handle_response::<crate::models::DefaultPageNumberPagination<crate::models::PayoutListResponse>>(request).await?;
        page.set_pagination_context(crate::pagination::PaginationContext::new(
            client.clone(),
            reqwest::Method::GET,
            path,
            query,
        ));
        Ok(page)
    }
}

impl std::future::IntoFuture for PayoutsListBuilder {
    type Output = crate::error::Result<
        crate::models::DefaultPageNumberPagination<crate::models::PayoutListResponse>,
    >;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<
                        crate::models::DefaultPageNumberPagination<
                            crate::models::PayoutListResponse,
                        >,
                    >,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct PayoutsBreakupResource {
    client: crate::Client,
}

impl PayoutsBreakupResource {
    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn details(&self) -> PayoutsBreakupDetailsResource {
        PayoutsBreakupDetailsResource {
            client: self.client.clone(),
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn retrieve(&self) -> PayoutsBreakupRetrieveBuilder {
        PayoutsBreakupRetrieveBuilder {
            client: self.client.clone(),
            payout_id: None,
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct PayoutsBreakupRetrieveBuilder {
    client: crate::Client,
    payout_id: Option<String>,
}

impl PayoutsBreakupRetrieveBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn payout_id(mut self, payout_id: impl Into<String>) -> Self {
        self.payout_id = Some(payout_id.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::BreakupRetrieveResponse> {
        let client = self.client;
        let payout_id = self.payout_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "payouts.breakup.retrieve",
                param: "payout_id",
            },
        )?;
        let path = build_path(
            "/payouts/{payout_id}/breakup",
            &[("payout_id", payout_id.as_str())],
        )?;
        let request = client.request(reqwest::Method::GET, &path);
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for PayoutsBreakupRetrieveBuilder {
    type Output = crate::error::Result<crate::models::BreakupRetrieveResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<crate::models::BreakupRetrieveResponse>,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct PayoutsBreakupDetailsResource {
    client: crate::Client,
}

impl PayoutsBreakupDetailsResource {
    #[must_use = "request builders do nothing until you send or await them"]
    pub fn list(&self) -> PayoutsBreakupDetailsListBuilder {
        PayoutsBreakupDetailsListBuilder {
            client: self.client.clone(),
            payout_id: None,
            query: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn download_csv(&self) -> PayoutsBreakupDetailsDownloadCsvBuilder {
        PayoutsBreakupDetailsDownloadCsvBuilder {
            client: self.client.clone(),
            payout_id: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn download_xlsx(&self) -> PayoutsBreakupDetailsDownloadXlsxBuilder {
        PayoutsBreakupDetailsDownloadXlsxBuilder {
            client: self.client.clone(),
            payout_id: None,
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct PayoutsBreakupDetailsListBuilder {
    client: crate::Client,
    payout_id: Option<String>,
    query: Option<serde_json::Value>,
}

impl PayoutsBreakupDetailsListBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn payout_id(mut self, payout_id: impl Into<String>) -> Self {
        self.payout_id = Some(payout_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(
        self,
    ) -> crate::error::Result<
        crate::models::DefaultPageNumberPagination<crate::models::DetailListResponse>,
    > {
        let client = self.client;
        let payout_id = self.payout_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "payouts.breakup.details.list",
                param: "payout_id",
            },
        )?;
        let query = crate::query::params(self.query)?;
        let path = build_path(
            "/payouts/{payout_id}/breakup/details",
            &[("payout_id", payout_id.as_str())],
        )?;
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        let mut page = client.handle_response::<crate::models::DefaultPageNumberPagination<crate::models::DetailListResponse>>(request).await?;
        page.set_pagination_context(crate::pagination::PaginationContext::new(
            client.clone(),
            reqwest::Method::GET,
            path,
            query,
        ));
        Ok(page)
    }
}

impl std::future::IntoFuture for PayoutsBreakupDetailsListBuilder {
    type Output = crate::error::Result<
        crate::models::DefaultPageNumberPagination<crate::models::DetailListResponse>,
    >;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<
                        crate::models::DefaultPageNumberPagination<
                            crate::models::DetailListResponse,
                        >,
                    >,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct PayoutsBreakupDetailsDownloadCsvBuilder {
    client: crate::Client,
    payout_id: Option<String>,
}

impl PayoutsBreakupDetailsDownloadCsvBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn payout_id(mut self, payout_id: impl Into<String>) -> Self {
        self.payout_id = Some(payout_id.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<()> {
        let client = self.client;
        let payout_id = self.payout_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "payouts.breakup.details.download_csv",
                param: "payout_id",
            },
        )?;
        let path = build_path(
            "/payouts/{payout_id}/breakup/details/csv",
            &[("payout_id", payout_id.as_str())],
        )?;
        let request = client.request(reqwest::Method::GET, &path);
        client.handle_empty(request).await
    }
}

impl std::future::IntoFuture for PayoutsBreakupDetailsDownloadCsvBuilder {
    type Output = crate::error::Result<()>;
    type IntoFuture = std::pin::Pin<
        Box<dyn std::future::Future<Output = crate::error::Result<()>> + Send + 'static>,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct PayoutsBreakupDetailsDownloadXlsxBuilder {
    client: crate::Client,
    payout_id: Option<String>,
}

impl PayoutsBreakupDetailsDownloadXlsxBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn payout_id(mut self, payout_id: impl Into<String>) -> Self {
        self.payout_id = Some(payout_id.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<Vec<u8>> {
        let client = self.client;
        let payout_id = self.payout_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "payouts.breakup.details.download_xlsx",
                param: "payout_id",
            },
        )?;
        let path = build_path(
            "/payouts/{payout_id}/breakup/details/xlsx",
            &[("payout_id", payout_id.as_str())],
        )?;
        let request = client.request(reqwest::Method::GET, &path);
        client.handle_bytes(request).await
    }
}

impl std::future::IntoFuture for PayoutsBreakupDetailsDownloadXlsxBuilder {
    type Output = crate::error::Result<Vec<u8>>;
    type IntoFuture = std::pin::Pin<
        Box<dyn std::future::Future<Output = crate::error::Result<Vec<u8>>> + Send + 'static>,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct ProductsResource {
    client: crate::Client,
}

impl ProductsResource {
    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn translations(&self) -> ProductsTranslationsResource {
        ProductsTranslationsResource {
            client: self.client.clone(),
        }
    }

    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn images(&self) -> ProductsImagesResource {
        ProductsImagesResource {
            client: self.client.clone(),
        }
    }

    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn short_links(&self) -> ProductsShortLinksResource {
        ProductsShortLinksResource {
            client: self.client.clone(),
        }
    }

    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn localized_prices(&self) -> ProductsLocalizedPricesResource {
        ProductsLocalizedPricesResource {
            client: self.client.clone(),
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn create(&self) -> ProductsCreateBuilder {
        ProductsCreateBuilder {
            client: self.client.clone(),
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn retrieve(&self) -> ProductsRetrieveBuilder {
        ProductsRetrieveBuilder {
            client: self.client.clone(),
            id: None,
            query: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn update(&self) -> ProductsUpdateBuilder {
        ProductsUpdateBuilder {
            client: self.client.clone(),
            id: None,
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn list(&self) -> ProductsListBuilder {
        ProductsListBuilder {
            client: self.client.clone(),
            query: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn archive(&self) -> ProductsArchiveBuilder {
        ProductsArchiveBuilder {
            client: self.client.clone(),
            id: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn unarchive(&self) -> ProductsUnarchiveBuilder {
        ProductsUnarchiveBuilder {
            client: self.client.clone(),
            id: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn update_files(&self) -> ProductsUpdateFilesBuilder {
        ProductsUpdateFilesBuilder {
            client: self.client.clone(),
            id: None,
            body: None,
            idempotency_key: None,
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct ProductsCreateBuilder {
    client: crate::Client,
    body: Option<crate::models::ProductsCreateParams>,
    idempotency_key: Option<String>,
}

impl ProductsCreateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::ProductsCreateParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::Product> {
        let client = self.client;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "products.create",
        })?;
        let path = "/products".to_string();
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for ProductsCreateBuilder {
    type Output = crate::error::Result<crate::models::Product>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::Product>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct ProductsRetrieveBuilder {
    client: crate::Client,
    id: Option<String>,
    query: Option<serde_json::Value>,
}

impl ProductsRetrieveBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::Product> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "products.retrieve",
                param: "id",
            },
        )?;
        let query = crate::query::params(self.query)?;
        let path = build_path("/products/{id}", &[("id", id.as_str())])?;
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for ProductsRetrieveBuilder {
    type Output = crate::error::Result<crate::models::Product>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::Product>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct ProductsUpdateBuilder {
    client: crate::Client,
    id: Option<String>,
    body: Option<crate::models::ProductsUpdateParams>,
    idempotency_key: Option<String>,
}

impl ProductsUpdateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::ProductsUpdateParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<()> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "products.update",
                param: "id",
            },
        )?;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "products.update",
        })?;
        let path = build_path("/products/{id}", &[("id", id.as_str())])?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::PATCH, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_empty(request).await
    }
}

impl std::future::IntoFuture for ProductsUpdateBuilder {
    type Output = crate::error::Result<()>;
    type IntoFuture = std::pin::Pin<
        Box<dyn std::future::Future<Output = crate::error::Result<()>> + Send + 'static>,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct ProductsListBuilder {
    client: crate::Client,
    query: Option<serde_json::Value>,
}

impl ProductsListBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(
        self,
    ) -> crate::error::Result<
        crate::models::DefaultPageNumberPagination<crate::models::ProductListResponse>,
    > {
        let client = self.client;
        let query = crate::query::params(self.query)?;
        let path = "/products".to_string();
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        let mut page = client.handle_response::<crate::models::DefaultPageNumberPagination<crate::models::ProductListResponse>>(request).await?;
        page.set_pagination_context(crate::pagination::PaginationContext::new(
            client.clone(),
            reqwest::Method::GET,
            path,
            query,
        ));
        Ok(page)
    }
}

impl std::future::IntoFuture for ProductsListBuilder {
    type Output = crate::error::Result<
        crate::models::DefaultPageNumberPagination<crate::models::ProductListResponse>,
    >;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<
                        crate::models::DefaultPageNumberPagination<
                            crate::models::ProductListResponse,
                        >,
                    >,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct ProductsArchiveBuilder {
    client: crate::Client,
    id: Option<String>,
    idempotency_key: Option<String>,
}

impl ProductsArchiveBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<()> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "products.archive",
                param: "id",
            },
        )?;
        let path = build_path("/products/{id}", &[("id", id.as_str())])?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::DELETE, &path),
            self.idempotency_key,
        );
        client.handle_empty(request).await
    }
}

impl std::future::IntoFuture for ProductsArchiveBuilder {
    type Output = crate::error::Result<()>;
    type IntoFuture = std::pin::Pin<
        Box<dyn std::future::Future<Output = crate::error::Result<()>> + Send + 'static>,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct ProductsUnarchiveBuilder {
    client: crate::Client,
    id: Option<String>,
    idempotency_key: Option<String>,
}

impl ProductsUnarchiveBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<()> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "products.unarchive",
                param: "id",
            },
        )?;
        let path = build_path("/products/{id}/unarchive", &[("id", id.as_str())])?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path),
            self.idempotency_key,
        );
        client.handle_empty(request).await
    }
}

impl std::future::IntoFuture for ProductsUnarchiveBuilder {
    type Output = crate::error::Result<()>;
    type IntoFuture = std::pin::Pin<
        Box<dyn std::future::Future<Output = crate::error::Result<()>> + Send + 'static>,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct ProductsUpdateFilesBuilder {
    client: crate::Client,
    id: Option<String>,
    body: Option<crate::models::ProductsUpdateFilesParams>,
    idempotency_key: Option<String>,
}

impl ProductsUpdateFilesBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::ProductsUpdateFilesParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::ProductUpdateFilesResponse> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "products.update_files",
                param: "id",
            },
        )?;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "products.update_files",
        })?;
        let path = build_path("/products/{id}/files", &[("id", id.as_str())])?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::PUT, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for ProductsUpdateFilesBuilder {
    type Output = crate::error::Result<crate::models::ProductUpdateFilesResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<crate::models::ProductUpdateFilesResponse>,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct ProductsTranslationsResource {
    client: crate::Client,
}

impl ProductsTranslationsResource {
    #[must_use = "request builders do nothing until you send or await them"]
    pub fn update(&self) -> ProductsTranslationsUpdateBuilder {
        ProductsTranslationsUpdateBuilder {
            client: self.client.clone(),
            id: None,
            locale: None,
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn list(&self) -> ProductsTranslationsListBuilder {
        ProductsTranslationsListBuilder {
            client: self.client.clone(),
            id: None,
            query: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn delete(&self) -> ProductsTranslationsDeleteBuilder {
        ProductsTranslationsDeleteBuilder {
            client: self.client.clone(),
            id: None,
            locale: None,
            idempotency_key: None,
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct ProductsTranslationsUpdateBuilder {
    client: crate::Client,
    id: Option<String>,
    locale: Option<String>,
    body: Option<crate::models::ProductsTranslationsUpdateParams>,
    idempotency_key: Option<String>,
}

impl ProductsTranslationsUpdateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn locale(mut self, locale: impl Into<String>) -> Self {
        self.locale = Some(locale.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::ProductsTranslationsUpdateParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::ProductTranslation> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "products.translations.update",
                param: "id",
            },
        )?;
        let locale = self.locale.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "products.translations.update",
                param: "locale",
            },
        )?;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "products.translations.update",
        })?;
        let path = build_path(
            "/products/{id}/translations/{locale}",
            &[("id", id.as_str()), ("locale", locale.as_str())],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::PUT, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for ProductsTranslationsUpdateBuilder {
    type Output = crate::error::Result<crate::models::ProductTranslation>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<crate::models::ProductTranslation>,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct ProductsTranslationsListBuilder {
    client: crate::Client,
    id: Option<String>,
    query: Option<serde_json::Value>,
}

impl ProductsTranslationsListBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(
        self,
    ) -> crate::error::Result<crate::models::ProductTranslationsListResponse> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "products.translations.list",
                param: "id",
            },
        )?;
        let query = crate::query::params(self.query)?;
        let path = build_path("/products/{id}/translations", &[("id", id.as_str())])?;
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for ProductsTranslationsListBuilder {
    type Output = crate::error::Result<crate::models::ProductTranslationsListResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<crate::models::ProductTranslationsListResponse>,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct ProductsTranslationsDeleteBuilder {
    client: crate::Client,
    id: Option<String>,
    locale: Option<String>,
    idempotency_key: Option<String>,
}

impl ProductsTranslationsDeleteBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn locale(mut self, locale: impl Into<String>) -> Self {
        self.locale = Some(locale.into());
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<()> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "products.translations.delete",
                param: "id",
            },
        )?;
        let locale = self.locale.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "products.translations.delete",
                param: "locale",
            },
        )?;
        let path = build_path(
            "/products/{id}/translations/{locale}",
            &[("id", id.as_str()), ("locale", locale.as_str())],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::DELETE, &path),
            self.idempotency_key,
        );
        client.handle_empty(request).await
    }
}

impl std::future::IntoFuture for ProductsTranslationsDeleteBuilder {
    type Output = crate::error::Result<()>;
    type IntoFuture = std::pin::Pin<
        Box<dyn std::future::Future<Output = crate::error::Result<()>> + Send + 'static>,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct ProductsImagesResource {
    client: crate::Client,
}

impl ProductsImagesResource {
    #[must_use = "request builders do nothing until you send or await them"]
    pub fn update(&self) -> ProductsImagesUpdateBuilder {
        ProductsImagesUpdateBuilder {
            client: self.client.clone(),
            id: None,
            query: None,
            idempotency_key: None,
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct ProductsImagesUpdateBuilder {
    client: crate::Client,
    id: Option<String>,
    query: Option<serde_json::Value>,
    idempotency_key: Option<String>,
}

impl ProductsImagesUpdateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::ImageUpdateResponse> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "products.images.update",
                param: "id",
            },
        )?;
        let query = crate::query::params(self.query)?;
        let path = build_path("/products/{id}/images", &[("id", id.as_str())])?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::PUT, &path).query(&query),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for ProductsImagesUpdateBuilder {
    type Output = crate::error::Result<crate::models::ImageUpdateResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<crate::models::ImageUpdateResponse>,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct ProductsShortLinksResource {
    client: crate::Client,
}

impl ProductsShortLinksResource {
    #[must_use = "request builders do nothing until you send or await them"]
    pub fn create(&self) -> ProductsShortLinksCreateBuilder {
        ProductsShortLinksCreateBuilder {
            client: self.client.clone(),
            id: None,
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn list(&self) -> ProductsShortLinksListBuilder {
        ProductsShortLinksListBuilder {
            client: self.client.clone(),
            query: None,
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct ProductsShortLinksCreateBuilder {
    client: crate::Client,
    id: Option<String>,
    body: Option<crate::models::ProductsShortLinksCreateParams>,
    idempotency_key: Option<String>,
}

impl ProductsShortLinksCreateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::ProductsShortLinksCreateParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::ShortLinkCreateResponse> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "products.short_links.create",
                param: "id",
            },
        )?;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "products.short_links.create",
        })?;
        let path = build_path("/products/{id}/short_links", &[("id", id.as_str())])?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for ProductsShortLinksCreateBuilder {
    type Output = crate::error::Result<crate::models::ShortLinkCreateResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<crate::models::ShortLinkCreateResponse>,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct ProductsShortLinksListBuilder {
    client: crate::Client,
    query: Option<serde_json::Value>,
}

impl ProductsShortLinksListBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(
        self,
    ) -> crate::error::Result<
        crate::models::DefaultPageNumberPagination<crate::models::ShortLinkListResponse>,
    > {
        let client = self.client;
        let query = crate::query::params(self.query)?;
        let path = "/products/short_links".to_string();
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        let mut page = client.handle_response::<crate::models::DefaultPageNumberPagination<crate::models::ShortLinkListResponse>>(request).await?;
        page.set_pagination_context(crate::pagination::PaginationContext::new(
            client.clone(),
            reqwest::Method::GET,
            path,
            query,
        ));
        Ok(page)
    }
}

impl std::future::IntoFuture for ProductsShortLinksListBuilder {
    type Output = crate::error::Result<
        crate::models::DefaultPageNumberPagination<crate::models::ShortLinkListResponse>,
    >;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<
                        crate::models::DefaultPageNumberPagination<
                            crate::models::ShortLinkListResponse,
                        >,
                    >,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct ProductsLocalizedPricesResource {
    client: crate::Client,
}

impl ProductsLocalizedPricesResource {
    #[must_use = "request builders do nothing until you send or await them"]
    pub fn create(&self) -> ProductsLocalizedPricesCreateBuilder {
        ProductsLocalizedPricesCreateBuilder {
            client: self.client.clone(),
            product_id: None,
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn retrieve(&self) -> ProductsLocalizedPricesRetrieveBuilder {
        ProductsLocalizedPricesRetrieveBuilder {
            client: self.client.clone(),
            product_id: None,
            id: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn update(&self) -> ProductsLocalizedPricesUpdateBuilder {
        ProductsLocalizedPricesUpdateBuilder {
            client: self.client.clone(),
            product_id: None,
            id: None,
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn list(&self) -> ProductsLocalizedPricesListBuilder {
        ProductsLocalizedPricesListBuilder {
            client: self.client.clone(),
            product_id: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn archive(&self) -> ProductsLocalizedPricesArchiveBuilder {
        ProductsLocalizedPricesArchiveBuilder {
            client: self.client.clone(),
            product_id: None,
            id: None,
            idempotency_key: None,
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct ProductsLocalizedPricesCreateBuilder {
    client: crate::Client,
    product_id: Option<String>,
    body: Option<crate::models::ProductsLocalizedPricesCreateParams>,
    idempotency_key: Option<String>,
}

impl ProductsLocalizedPricesCreateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn product_id(mut self, product_id: impl Into<String>) -> Self {
        self.product_id = Some(product_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::ProductsLocalizedPricesCreateParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::LocalizedPrice> {
        let client = self.client;
        let product_id = self.product_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "products.localized_prices.create",
                param: "product_id",
            },
        )?;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "products.localized_prices.create",
        })?;
        let path = build_path(
            "/products/{product_id}/localized-prices",
            &[("product_id", product_id.as_str())],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for ProductsLocalizedPricesCreateBuilder {
    type Output = crate::error::Result<crate::models::LocalizedPrice>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::LocalizedPrice>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct ProductsLocalizedPricesRetrieveBuilder {
    client: crate::Client,
    product_id: Option<String>,
    id: Option<String>,
}

impl ProductsLocalizedPricesRetrieveBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn product_id(mut self, product_id: impl Into<String>) -> Self {
        self.product_id = Some(product_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::LocalizedPrice> {
        let client = self.client;
        let product_id = self.product_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "products.localized_prices.retrieve",
                param: "product_id",
            },
        )?;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "products.localized_prices.retrieve",
                param: "id",
            },
        )?;
        let path = build_path(
            "/products/{product_id}/localized-prices/{id}",
            &[("product_id", product_id.as_str()), ("id", id.as_str())],
        )?;
        let request = client.request(reqwest::Method::GET, &path);
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for ProductsLocalizedPricesRetrieveBuilder {
    type Output = crate::error::Result<crate::models::LocalizedPrice>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::LocalizedPrice>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct ProductsLocalizedPricesUpdateBuilder {
    client: crate::Client,
    product_id: Option<String>,
    id: Option<String>,
    body: Option<crate::models::ProductsLocalizedPricesUpdateParams>,
    idempotency_key: Option<String>,
}

impl ProductsLocalizedPricesUpdateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn product_id(mut self, product_id: impl Into<String>) -> Self {
        self.product_id = Some(product_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::ProductsLocalizedPricesUpdateParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::LocalizedPrice> {
        let client = self.client;
        let product_id = self.product_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "products.localized_prices.update",
                param: "product_id",
            },
        )?;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "products.localized_prices.update",
                param: "id",
            },
        )?;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "products.localized_prices.update",
        })?;
        let path = build_path(
            "/products/{product_id}/localized-prices/{id}",
            &[("product_id", product_id.as_str()), ("id", id.as_str())],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::PATCH, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for ProductsLocalizedPricesUpdateBuilder {
    type Output = crate::error::Result<crate::models::LocalizedPrice>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::LocalizedPrice>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct ProductsLocalizedPricesListBuilder {
    client: crate::Client,
    product_id: Option<String>,
}

impl ProductsLocalizedPricesListBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn product_id(mut self, product_id: impl Into<String>) -> Self {
        self.product_id = Some(product_id.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::ListLocalizedPricesResponse> {
        let client = self.client;
        let product_id = self.product_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "products.localized_prices.list",
                param: "product_id",
            },
        )?;
        let path = build_path(
            "/products/{product_id}/localized-prices",
            &[("product_id", product_id.as_str())],
        )?;
        let request = client.request(reqwest::Method::GET, &path);
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for ProductsLocalizedPricesListBuilder {
    type Output = crate::error::Result<crate::models::ListLocalizedPricesResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<crate::models::ListLocalizedPricesResponse>,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct ProductsLocalizedPricesArchiveBuilder {
    client: crate::Client,
    product_id: Option<String>,
    id: Option<String>,
    idempotency_key: Option<String>,
}

impl ProductsLocalizedPricesArchiveBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn product_id(mut self, product_id: impl Into<String>) -> Self {
        self.product_id = Some(product_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<()> {
        let client = self.client;
        let product_id = self.product_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "products.localized_prices.archive",
                param: "product_id",
            },
        )?;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "products.localized_prices.archive",
                param: "id",
            },
        )?;
        let path = build_path(
            "/products/{product_id}/localized-prices/{id}",
            &[("product_id", product_id.as_str()), ("id", id.as_str())],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::DELETE, &path),
            self.idempotency_key,
        );
        client.handle_empty(request).await
    }
}

impl std::future::IntoFuture for ProductsLocalizedPricesArchiveBuilder {
    type Output = crate::error::Result<()>;
    type IntoFuture = std::pin::Pin<
        Box<dyn std::future::Future<Output = crate::error::Result<()>> + Send + 'static>,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct MiscResource {
    client: crate::Client,
}

impl MiscResource {
    #[must_use = "request builders do nothing until you send or await them"]
    pub fn list_locales(&self) -> MiscListLocalesBuilder {
        MiscListLocalesBuilder {
            client: self.client.clone(),
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn list_supported_countries(&self) -> MiscListSupportedCountriesBuilder {
        MiscListSupportedCountriesBuilder {
            client: self.client.clone(),
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct MiscListLocalesBuilder {
    client: crate::Client,
}

impl MiscListLocalesBuilder {
    pub async fn send(self) -> crate::error::Result<crate::models::MiscListLocalesResponse> {
        let client = self.client;
        let path = "/locales".to_string();
        let request = client.request(reqwest::Method::GET, &path);
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for MiscListLocalesBuilder {
    type Output = crate::error::Result<crate::models::MiscListLocalesResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<crate::models::MiscListLocalesResponse>,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct MiscListSupportedCountriesBuilder {
    client: crate::Client,
}

impl MiscListSupportedCountriesBuilder {
    pub async fn send(
        self,
    ) -> crate::error::Result<crate::models::MiscListSupportedCountriesResponse> {
        let client = self.client;
        let path = "/checkout/supported_countries".to_string();
        let request = client.request(reqwest::Method::GET, &path);
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for MiscListSupportedCountriesBuilder {
    type Output = crate::error::Result<crate::models::MiscListSupportedCountriesResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<
                        crate::models::MiscListSupportedCountriesResponse,
                    >,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct DiscountsResource {
    client: crate::Client,
}

impl DiscountsResource {
    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn customers(&self) -> DiscountsCustomersResource {
        DiscountsCustomersResource {
            client: self.client.clone(),
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn create(&self) -> DiscountsCreateBuilder {
        DiscountsCreateBuilder {
            client: self.client.clone(),
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn retrieve(&self) -> DiscountsRetrieveBuilder {
        DiscountsRetrieveBuilder {
            client: self.client.clone(),
            discount_id: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn update(&self) -> DiscountsUpdateBuilder {
        DiscountsUpdateBuilder {
            client: self.client.clone(),
            discount_id: None,
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn list(&self) -> DiscountsListBuilder {
        DiscountsListBuilder {
            client: self.client.clone(),
            query: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn delete(&self) -> DiscountsDeleteBuilder {
        DiscountsDeleteBuilder {
            client: self.client.clone(),
            discount_id: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn retrieve_by_code(&self) -> DiscountsRetrieveByCodeBuilder {
        DiscountsRetrieveByCodeBuilder {
            client: self.client.clone(),
            code: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn retrieve_reservations(&self) -> DiscountsRetrieveReservationsBuilder {
        DiscountsRetrieveReservationsBuilder {
            client: self.client.clone(),
            discount_id: None,
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct DiscountsCreateBuilder {
    client: crate::Client,
    body: Option<crate::models::DiscountsCreateParams>,
    idempotency_key: Option<String>,
}

impl DiscountsCreateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::DiscountsCreateParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::Discount> {
        let client = self.client;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "discounts.create",
        })?;
        let path = "/discounts".to_string();
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for DiscountsCreateBuilder {
    type Output = crate::error::Result<crate::models::Discount>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::Discount>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct DiscountsRetrieveBuilder {
    client: crate::Client,
    discount_id: Option<String>,
}

impl DiscountsRetrieveBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn discount_id(mut self, discount_id: impl Into<String>) -> Self {
        self.discount_id = Some(discount_id.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::Discount> {
        let client = self.client;
        let discount_id = self.discount_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "discounts.retrieve",
                param: "discount_id",
            },
        )?;
        let path = build_path(
            "/discounts/{discount_id}",
            &[("discount_id", discount_id.as_str())],
        )?;
        let request = client.request(reqwest::Method::GET, &path);
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for DiscountsRetrieveBuilder {
    type Output = crate::error::Result<crate::models::Discount>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::Discount>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct DiscountsUpdateBuilder {
    client: crate::Client,
    discount_id: Option<String>,
    body: Option<crate::models::DiscountsUpdateParams>,
    idempotency_key: Option<String>,
}

impl DiscountsUpdateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn discount_id(mut self, discount_id: impl Into<String>) -> Self {
        self.discount_id = Some(discount_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::DiscountsUpdateParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::Discount> {
        let client = self.client;
        let discount_id = self.discount_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "discounts.update",
                param: "discount_id",
            },
        )?;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "discounts.update",
        })?;
        let path = build_path(
            "/discounts/{discount_id}",
            &[("discount_id", discount_id.as_str())],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::PATCH, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for DiscountsUpdateBuilder {
    type Output = crate::error::Result<crate::models::Discount>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::Discount>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct DiscountsListBuilder {
    client: crate::Client,
    query: Option<serde_json::Value>,
}

impl DiscountsListBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(
        self,
    ) -> crate::error::Result<crate::models::DefaultPageNumberPagination<crate::models::Discount>>
    {
        let client = self.client;
        let query = crate::query::params(self.query)?;
        let path = "/discounts".to_string();
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        let mut page = client
            .handle_response::<crate::models::DefaultPageNumberPagination<crate::models::Discount>>(
                request,
            )
            .await?;
        page.set_pagination_context(crate::pagination::PaginationContext::new(
            client.clone(),
            reqwest::Method::GET,
            path,
            query,
        ));
        Ok(page)
    }
}

impl std::future::IntoFuture for DiscountsListBuilder {
    type Output =
        crate::error::Result<crate::models::DefaultPageNumberPagination<crate::models::Discount>>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<
                        crate::models::DefaultPageNumberPagination<crate::models::Discount>,
                    >,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct DiscountsDeleteBuilder {
    client: crate::Client,
    discount_id: Option<String>,
    idempotency_key: Option<String>,
}

impl DiscountsDeleteBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn discount_id(mut self, discount_id: impl Into<String>) -> Self {
        self.discount_id = Some(discount_id.into());
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<()> {
        let client = self.client;
        let discount_id = self.discount_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "discounts.delete",
                param: "discount_id",
            },
        )?;
        let path = build_path(
            "/discounts/{discount_id}",
            &[("discount_id", discount_id.as_str())],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::DELETE, &path),
            self.idempotency_key,
        );
        client.handle_empty(request).await
    }
}

impl std::future::IntoFuture for DiscountsDeleteBuilder {
    type Output = crate::error::Result<()>;
    type IntoFuture = std::pin::Pin<
        Box<dyn std::future::Future<Output = crate::error::Result<()>> + Send + 'static>,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct DiscountsRetrieveByCodeBuilder {
    client: crate::Client,
    code: Option<String>,
}

impl DiscountsRetrieveByCodeBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn code(mut self, code: impl Into<String>) -> Self {
        self.code = Some(code.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::Discount> {
        let client = self.client;
        let code = self.code.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "discounts.retrieve_by_code",
                param: "code",
            },
        )?;
        let path = build_path("/discounts/code/{code}", &[("code", code.as_str())])?;
        let request = client.request(reqwest::Method::GET, &path);
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for DiscountsRetrieveByCodeBuilder {
    type Output = crate::error::Result<crate::models::Discount>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::Discount>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct DiscountsRetrieveReservationsBuilder {
    client: crate::Client,
    discount_id: Option<String>,
}

impl DiscountsRetrieveReservationsBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn discount_id(mut self, discount_id: impl Into<String>) -> Self {
        self.discount_id = Some(discount_id.into());
        self
    }

    pub async fn send(
        self,
    ) -> crate::error::Result<crate::models::DiscountRetrieveReservationsResponse> {
        let client = self.client;
        let discount_id = self.discount_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "discounts.retrieve_reservations",
                param: "discount_id",
            },
        )?;
        let path = build_path(
            "/discounts/{discount_id}/reservations",
            &[("discount_id", discount_id.as_str())],
        )?;
        let request = client.request(reqwest::Method::GET, &path);
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for DiscountsRetrieveReservationsBuilder {
    type Output = crate::error::Result<crate::models::DiscountRetrieveReservationsResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<
                        crate::models::DiscountRetrieveReservationsResponse,
                    >,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct DiscountsCustomersResource {
    client: crate::Client,
}

impl DiscountsCustomersResource {
    #[must_use = "request builders do nothing until you send or await them"]
    pub fn list(&self) -> DiscountsCustomersListBuilder {
        DiscountsCustomersListBuilder {
            client: self.client.clone(),
            discount_id: None,
            query: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn attach(&self) -> DiscountsCustomersAttachBuilder {
        DiscountsCustomersAttachBuilder {
            client: self.client.clone(),
            discount_id: None,
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn detach(&self) -> DiscountsCustomersDetachBuilder {
        DiscountsCustomersDetachBuilder {
            client: self.client.clone(),
            discount_id: None,
            customer_id: None,
            idempotency_key: None,
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct DiscountsCustomersListBuilder {
    client: crate::Client,
    discount_id: Option<String>,
    query: Option<serde_json::Value>,
}

impl DiscountsCustomersListBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn discount_id(mut self, discount_id: impl Into<String>) -> Self {
        self.discount_id = Some(discount_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(
        self,
    ) -> crate::error::Result<
        crate::models::DefaultPageNumberPagination<crate::models::DiscountCustomer>,
    > {
        let client = self.client;
        let discount_id = self.discount_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "discounts.customers.list",
                param: "discount_id",
            },
        )?;
        let query = crate::query::params(self.query)?;
        let path = build_path(
            "/discounts/{discount_id}/customers",
            &[("discount_id", discount_id.as_str())],
        )?;
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        let mut page = client.handle_response::<crate::models::DefaultPageNumberPagination<crate::models::DiscountCustomer>>(request).await?;
        page.set_pagination_context(crate::pagination::PaginationContext::new(
            client.clone(),
            reqwest::Method::GET,
            path,
            query,
        ));
        Ok(page)
    }
}

impl std::future::IntoFuture for DiscountsCustomersListBuilder {
    type Output = crate::error::Result<
        crate::models::DefaultPageNumberPagination<crate::models::DiscountCustomer>,
    >;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<
                        crate::models::DefaultPageNumberPagination<crate::models::DiscountCustomer>,
                    >,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct DiscountsCustomersAttachBuilder {
    client: crate::Client,
    discount_id: Option<String>,
    body: Option<crate::models::DiscountsCustomersAttachParams>,
    idempotency_key: Option<String>,
}

impl DiscountsCustomersAttachBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn discount_id(mut self, discount_id: impl Into<String>) -> Self {
        self.discount_id = Some(discount_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::DiscountsCustomersAttachParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::CustomerAttachResponse> {
        let client = self.client;
        let discount_id = self.discount_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "discounts.customers.attach",
                param: "discount_id",
            },
        )?;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "discounts.customers.attach",
        })?;
        let path = build_path(
            "/discounts/{discount_id}/customers",
            &[("discount_id", discount_id.as_str())],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for DiscountsCustomersAttachBuilder {
    type Output = crate::error::Result<crate::models::CustomerAttachResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<crate::models::CustomerAttachResponse>,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct DiscountsCustomersDetachBuilder {
    client: crate::Client,
    discount_id: Option<String>,
    customer_id: Option<String>,
    idempotency_key: Option<String>,
}

impl DiscountsCustomersDetachBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn discount_id(mut self, discount_id: impl Into<String>) -> Self {
        self.discount_id = Some(discount_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn customer_id(mut self, customer_id: impl Into<String>) -> Self {
        self.customer_id = Some(customer_id.into());
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<()> {
        let client = self.client;
        let discount_id = self.discount_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "discounts.customers.detach",
                param: "discount_id",
            },
        )?;
        let customer_id = self.customer_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "discounts.customers.detach",
                param: "customer_id",
            },
        )?;
        let path = build_path(
            "/discounts/{discount_id}/customers/{customer_id}",
            &[
                ("discount_id", discount_id.as_str()),
                ("customer_id", customer_id.as_str()),
            ],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::DELETE, &path),
            self.idempotency_key,
        );
        client.handle_empty(request).await
    }
}

impl std::future::IntoFuture for DiscountsCustomersDetachBuilder {
    type Output = crate::error::Result<()>;
    type IntoFuture = std::pin::Pin<
        Box<dyn std::future::Future<Output = crate::error::Result<()>> + Send + 'static>,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct AddonsResource {
    client: crate::Client,
}

impl AddonsResource {
    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn translations(&self) -> AddonsTranslationsResource {
        AddonsTranslationsResource {
            client: self.client.clone(),
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn create(&self) -> AddonsCreateBuilder {
        AddonsCreateBuilder {
            client: self.client.clone(),
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn retrieve(&self) -> AddonsRetrieveBuilder {
        AddonsRetrieveBuilder {
            client: self.client.clone(),
            id: None,
            query: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn update(&self) -> AddonsUpdateBuilder {
        AddonsUpdateBuilder {
            client: self.client.clone(),
            id: None,
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn list(&self) -> AddonsListBuilder {
        AddonsListBuilder {
            client: self.client.clone(),
            query: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn delete(&self) -> AddonsDeleteBuilder {
        AddonsDeleteBuilder {
            client: self.client.clone(),
            id: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn unarchive(&self) -> AddonsUnarchiveBuilder {
        AddonsUnarchiveBuilder {
            client: self.client.clone(),
            id: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn update_images(&self) -> AddonsUpdateImagesBuilder {
        AddonsUpdateImagesBuilder {
            client: self.client.clone(),
            id: None,
            idempotency_key: None,
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct AddonsCreateBuilder {
    client: crate::Client,
    body: Option<crate::models::AddonsCreateParams>,
    idempotency_key: Option<String>,
}

impl AddonsCreateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::AddonsCreateParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::AddonResponse> {
        let client = self.client;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "addons.create",
        })?;
        let path = "/addons".to_string();
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for AddonsCreateBuilder {
    type Output = crate::error::Result<crate::models::AddonResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::AddonResponse>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct AddonsRetrieveBuilder {
    client: crate::Client,
    id: Option<String>,
    query: Option<serde_json::Value>,
}

impl AddonsRetrieveBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::AddonResponse> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "addons.retrieve",
                param: "id",
            },
        )?;
        let query = crate::query::params(self.query)?;
        let path = build_path("/addons/{id}", &[("id", id.as_str())])?;
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for AddonsRetrieveBuilder {
    type Output = crate::error::Result<crate::models::AddonResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::AddonResponse>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct AddonsUpdateBuilder {
    client: crate::Client,
    id: Option<String>,
    body: Option<crate::models::AddonsUpdateParams>,
    idempotency_key: Option<String>,
}

impl AddonsUpdateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::AddonsUpdateParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::AddonResponse> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "addons.update",
                param: "id",
            },
        )?;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "addons.update",
        })?;
        let path = build_path("/addons/{id}", &[("id", id.as_str())])?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::PATCH, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for AddonsUpdateBuilder {
    type Output = crate::error::Result<crate::models::AddonResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::AddonResponse>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct AddonsListBuilder {
    client: crate::Client,
    query: Option<serde_json::Value>,
}

impl AddonsListBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(
        self,
    ) -> crate::error::Result<
        crate::models::DefaultPageNumberPagination<crate::models::AddonResponse>,
    > {
        let client = self.client;
        let query = crate::query::params(self.query)?;
        let path = "/addons".to_string();
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        let mut page = client.handle_response::<crate::models::DefaultPageNumberPagination<crate::models::AddonResponse>>(request).await?;
        page.set_pagination_context(crate::pagination::PaginationContext::new(
            client.clone(),
            reqwest::Method::GET,
            path,
            query,
        ));
        Ok(page)
    }
}

impl std::future::IntoFuture for AddonsListBuilder {
    type Output = crate::error::Result<
        crate::models::DefaultPageNumberPagination<crate::models::AddonResponse>,
    >;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<
                        crate::models::DefaultPageNumberPagination<crate::models::AddonResponse>,
                    >,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct AddonsDeleteBuilder {
    client: crate::Client,
    id: Option<String>,
    idempotency_key: Option<String>,
}

impl AddonsDeleteBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<()> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "addons.delete",
                param: "id",
            },
        )?;
        let path = build_path("/addons/{id}", &[("id", id.as_str())])?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::DELETE, &path),
            self.idempotency_key,
        );
        client.handle_empty(request).await
    }
}

impl std::future::IntoFuture for AddonsDeleteBuilder {
    type Output = crate::error::Result<()>;
    type IntoFuture = std::pin::Pin<
        Box<dyn std::future::Future<Output = crate::error::Result<()>> + Send + 'static>,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct AddonsUnarchiveBuilder {
    client: crate::Client,
    id: Option<String>,
    idempotency_key: Option<String>,
}

impl AddonsUnarchiveBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<()> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "addons.unarchive",
                param: "id",
            },
        )?;
        let path = build_path("/addons/{id}/unarchive", &[("id", id.as_str())])?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path),
            self.idempotency_key,
        );
        client.handle_empty(request).await
    }
}

impl std::future::IntoFuture for AddonsUnarchiveBuilder {
    type Output = crate::error::Result<()>;
    type IntoFuture = std::pin::Pin<
        Box<dyn std::future::Future<Output = crate::error::Result<()>> + Send + 'static>,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct AddonsUpdateImagesBuilder {
    client: crate::Client,
    id: Option<String>,
    idempotency_key: Option<String>,
}

impl AddonsUpdateImagesBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::AddonUpdateImagesResponse> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "addons.update_images",
                param: "id",
            },
        )?;
        let path = build_path("/addons/{id}/images", &[("id", id.as_str())])?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::PUT, &path),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for AddonsUpdateImagesBuilder {
    type Output = crate::error::Result<crate::models::AddonUpdateImagesResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<crate::models::AddonUpdateImagesResponse>,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct AddonsTranslationsResource {
    client: crate::Client,
}

impl AddonsTranslationsResource {
    #[must_use = "request builders do nothing until you send or await them"]
    pub fn update(&self) -> AddonsTranslationsUpdateBuilder {
        AddonsTranslationsUpdateBuilder {
            client: self.client.clone(),
            id: None,
            locale: None,
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn list(&self) -> AddonsTranslationsListBuilder {
        AddonsTranslationsListBuilder {
            client: self.client.clone(),
            id: None,
            query: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn delete(&self) -> AddonsTranslationsDeleteBuilder {
        AddonsTranslationsDeleteBuilder {
            client: self.client.clone(),
            id: None,
            locale: None,
            idempotency_key: None,
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct AddonsTranslationsUpdateBuilder {
    client: crate::Client,
    id: Option<String>,
    locale: Option<String>,
    body: Option<crate::models::AddonsTranslationsUpdateParams>,
    idempotency_key: Option<String>,
}

impl AddonsTranslationsUpdateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn locale(mut self, locale: impl Into<String>) -> Self {
        self.locale = Some(locale.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::AddonsTranslationsUpdateParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::Translation> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "addons.translations.update",
                param: "id",
            },
        )?;
        let locale = self.locale.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "addons.translations.update",
                param: "locale",
            },
        )?;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "addons.translations.update",
        })?;
        let path = build_path(
            "/addons/{id}/translations/{locale}",
            &[("id", id.as_str()), ("locale", locale.as_str())],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::PUT, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for AddonsTranslationsUpdateBuilder {
    type Output = crate::error::Result<crate::models::Translation>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::Translation>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct AddonsTranslationsListBuilder {
    client: crate::Client,
    id: Option<String>,
    query: Option<serde_json::Value>,
}

impl AddonsTranslationsListBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::TranslationsListResponse> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "addons.translations.list",
                param: "id",
            },
        )?;
        let query = crate::query::params(self.query)?;
        let path = build_path("/addons/{id}/translations", &[("id", id.as_str())])?;
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for AddonsTranslationsListBuilder {
    type Output = crate::error::Result<crate::models::TranslationsListResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<crate::models::TranslationsListResponse>,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct AddonsTranslationsDeleteBuilder {
    client: crate::Client,
    id: Option<String>,
    locale: Option<String>,
    idempotency_key: Option<String>,
}

impl AddonsTranslationsDeleteBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn locale(mut self, locale: impl Into<String>) -> Self {
        self.locale = Some(locale.into());
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<()> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "addons.translations.delete",
                param: "id",
            },
        )?;
        let locale = self.locale.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "addons.translations.delete",
                param: "locale",
            },
        )?;
        let path = build_path(
            "/addons/{id}/translations/{locale}",
            &[("id", id.as_str()), ("locale", locale.as_str())],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::DELETE, &path),
            self.idempotency_key,
        );
        client.handle_empty(request).await
    }
}

impl std::future::IntoFuture for AddonsTranslationsDeleteBuilder {
    type Output = crate::error::Result<()>;
    type IntoFuture = std::pin::Pin<
        Box<dyn std::future::Future<Output = crate::error::Result<()>> + Send + 'static>,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct BrandsResource {
    client: crate::Client,
}

impl BrandsResource {
    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn policies(&self) -> BrandsPoliciesResource {
        BrandsPoliciesResource {
            client: self.client.clone(),
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn create(&self) -> BrandsCreateBuilder {
        BrandsCreateBuilder {
            client: self.client.clone(),
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn retrieve(&self) -> BrandsRetrieveBuilder {
        BrandsRetrieveBuilder {
            client: self.client.clone(),
            id: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn update(&self) -> BrandsUpdateBuilder {
        BrandsUpdateBuilder {
            client: self.client.clone(),
            id: None,
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn list(&self) -> BrandsListBuilder {
        BrandsListBuilder {
            client: self.client.clone(),
            query: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn archive(&self) -> BrandsArchiveBuilder {
        BrandsArchiveBuilder {
            client: self.client.clone(),
            id: None,
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn update_images(&self) -> BrandsUpdateImagesBuilder {
        BrandsUpdateImagesBuilder {
            client: self.client.clone(),
            id: None,
            idempotency_key: None,
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct BrandsCreateBuilder {
    client: crate::Client,
    body: Option<crate::models::BrandsCreateParams>,
    idempotency_key: Option<String>,
}

impl BrandsCreateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::BrandsCreateParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::Brand> {
        let client = self.client;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "brands.create",
        })?;
        let path = "/brands".to_string();
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for BrandsCreateBuilder {
    type Output = crate::error::Result<crate::models::Brand>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::Brand>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct BrandsRetrieveBuilder {
    client: crate::Client,
    id: Option<String>,
}

impl BrandsRetrieveBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::Brand> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "brands.retrieve",
                param: "id",
            },
        )?;
        let path = build_path("/brands/{id}", &[("id", id.as_str())])?;
        let request = client.request(reqwest::Method::GET, &path);
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for BrandsRetrieveBuilder {
    type Output = crate::error::Result<crate::models::Brand>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::Brand>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct BrandsUpdateBuilder {
    client: crate::Client,
    id: Option<String>,
    body: Option<crate::models::BrandsUpdateParams>,
    idempotency_key: Option<String>,
}

impl BrandsUpdateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::BrandsUpdateParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::Brand> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "brands.update",
                param: "id",
            },
        )?;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "brands.update",
        })?;
        let path = build_path("/brands/{id}", &[("id", id.as_str())])?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::PATCH, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for BrandsUpdateBuilder {
    type Output = crate::error::Result<crate::models::Brand>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::Brand>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct BrandsListBuilder {
    client: crate::Client,
    query: Option<serde_json::Value>,
}

impl BrandsListBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::BrandListResponse> {
        let client = self.client;
        let query = crate::query::params(self.query)?;
        let path = "/brands".to_string();
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for BrandsListBuilder {
    type Output = crate::error::Result<crate::models::BrandListResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::BrandListResponse>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct BrandsArchiveBuilder {
    client: crate::Client,
    id: Option<String>,
    body: Option<crate::models::BrandsArchiveParams>,
    idempotency_key: Option<String>,
}

impl BrandsArchiveBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::BrandsArchiveParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::BrandArchiveResponse> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "brands.archive",
                param: "id",
            },
        )?;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "brands.archive",
        })?;
        let path = build_path("/brands/{id}/archive", &[("id", id.as_str())])?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for BrandsArchiveBuilder {
    type Output = crate::error::Result<crate::models::BrandArchiveResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<crate::models::BrandArchiveResponse>,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct BrandsUpdateImagesBuilder {
    client: crate::Client,
    id: Option<String>,
    idempotency_key: Option<String>,
}

impl BrandsUpdateImagesBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::BrandUpdateImagesResponse> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "brands.update_images",
                param: "id",
            },
        )?;
        let path = build_path("/brands/{id}/images", &[("id", id.as_str())])?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::PUT, &path),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for BrandsUpdateImagesBuilder {
    type Output = crate::error::Result<crate::models::BrandUpdateImagesResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<crate::models::BrandUpdateImagesResponse>,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct BrandsPoliciesResource {
    client: crate::Client,
}

impl BrandsPoliciesResource {
    #[must_use = "request builders do nothing until you send or await them"]
    pub fn retrieve(&self) -> BrandsPoliciesRetrieveBuilder {
        BrandsPoliciesRetrieveBuilder {
            client: self.client.clone(),
            id: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn update(&self) -> BrandsPoliciesUpdateBuilder {
        BrandsPoliciesUpdateBuilder {
            client: self.client.clone(),
            id: None,
            body: None,
            idempotency_key: None,
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct BrandsPoliciesRetrieveBuilder {
    client: crate::Client,
    id: Option<String>,
}

impl BrandsPoliciesRetrieveBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::BrandPolicies> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "brands.policies.retrieve",
                param: "id",
            },
        )?;
        let path = build_path("/brands/{id}/policies", &[("id", id.as_str())])?;
        let request = client.request(reqwest::Method::GET, &path);
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for BrandsPoliciesRetrieveBuilder {
    type Output = crate::error::Result<crate::models::BrandPolicies>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::BrandPolicies>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct BrandsPoliciesUpdateBuilder {
    client: crate::Client,
    id: Option<String>,
    body: Option<crate::models::BrandsPoliciesUpdateParams>,
    idempotency_key: Option<String>,
}

impl BrandsPoliciesUpdateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::BrandsPoliciesUpdateParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::BrandPolicies> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "brands.policies.update",
                param: "id",
            },
        )?;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "brands.policies.update",
        })?;
        let path = build_path("/brands/{id}/policies", &[("id", id.as_str())])?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::PUT, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for BrandsPoliciesUpdateBuilder {
    type Output = crate::error::Result<crate::models::BrandPolicies>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::BrandPolicies>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct WebhooksResource {
    client: crate::Client,
}

impl WebhooksResource {
    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn headers(&self) -> WebhooksHeadersResource {
        WebhooksHeadersResource {
            client: self.client.clone(),
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn create(&self) -> WebhooksCreateBuilder {
        WebhooksCreateBuilder {
            client: self.client.clone(),
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn retrieve(&self) -> WebhooksRetrieveBuilder {
        WebhooksRetrieveBuilder {
            client: self.client.clone(),
            webhook_id: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn update(&self) -> WebhooksUpdateBuilder {
        WebhooksUpdateBuilder {
            client: self.client.clone(),
            webhook_id: None,
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn list(&self) -> WebhooksListBuilder {
        WebhooksListBuilder {
            client: self.client.clone(),
            query: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn delete(&self) -> WebhooksDeleteBuilder {
        WebhooksDeleteBuilder {
            client: self.client.clone(),
            webhook_id: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn retrieve_secret(&self) -> WebhooksRetrieveSecretBuilder {
        WebhooksRetrieveSecretBuilder {
            client: self.client.clone(),
            webhook_id: None,
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct WebhooksCreateBuilder {
    client: crate::Client,
    body: Option<crate::models::WebhooksCreateParams>,
    idempotency_key: Option<String>,
}

impl WebhooksCreateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::WebhooksCreateParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::WebhookDetails> {
        let client = self.client;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "webhooks.create",
        })?;
        let path = "/webhooks".to_string();
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for WebhooksCreateBuilder {
    type Output = crate::error::Result<crate::models::WebhookDetails>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::WebhookDetails>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct WebhooksRetrieveBuilder {
    client: crate::Client,
    webhook_id: Option<String>,
}

impl WebhooksRetrieveBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn webhook_id(mut self, webhook_id: impl Into<String>) -> Self {
        self.webhook_id = Some(webhook_id.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::WebhookDetails> {
        let client = self.client;
        let webhook_id = self.webhook_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "webhooks.retrieve",
                param: "webhook_id",
            },
        )?;
        let path = build_path(
            "/webhooks/{webhook_id}",
            &[("webhook_id", webhook_id.as_str())],
        )?;
        let request = client.request(reqwest::Method::GET, &path);
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for WebhooksRetrieveBuilder {
    type Output = crate::error::Result<crate::models::WebhookDetails>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::WebhookDetails>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct WebhooksUpdateBuilder {
    client: crate::Client,
    webhook_id: Option<String>,
    body: Option<crate::models::WebhooksUpdateParams>,
    idempotency_key: Option<String>,
}

impl WebhooksUpdateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn webhook_id(mut self, webhook_id: impl Into<String>) -> Self {
        self.webhook_id = Some(webhook_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::WebhooksUpdateParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::WebhookDetails> {
        let client = self.client;
        let webhook_id = self.webhook_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "webhooks.update",
                param: "webhook_id",
            },
        )?;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "webhooks.update",
        })?;
        let path = build_path(
            "/webhooks/{webhook_id}",
            &[("webhook_id", webhook_id.as_str())],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::PATCH, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for WebhooksUpdateBuilder {
    type Output = crate::error::Result<crate::models::WebhookDetails>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::WebhookDetails>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct WebhooksListBuilder {
    client: crate::Client,
    query: Option<serde_json::Value>,
}

impl WebhooksListBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(
        self,
    ) -> crate::error::Result<crate::models::CursorPagePagination<crate::models::WebhookDetails>>
    {
        let client = self.client;
        let query = crate::query::params(self.query)?;
        let path = "/webhooks".to_string();
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        let mut page = client
            .handle_response::<crate::models::CursorPagePagination<crate::models::WebhookDetails>>(
                request,
            )
            .await?;
        page.set_pagination_context(crate::pagination::PaginationContext::new(
            client.clone(),
            reqwest::Method::GET,
            path,
            query,
        ));
        Ok(page)
    }
}

impl std::future::IntoFuture for WebhooksListBuilder {
    type Output =
        crate::error::Result<crate::models::CursorPagePagination<crate::models::WebhookDetails>>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<
                        crate::models::CursorPagePagination<crate::models::WebhookDetails>,
                    >,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct WebhooksDeleteBuilder {
    client: crate::Client,
    webhook_id: Option<String>,
    idempotency_key: Option<String>,
}

impl WebhooksDeleteBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn webhook_id(mut self, webhook_id: impl Into<String>) -> Self {
        self.webhook_id = Some(webhook_id.into());
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<()> {
        let client = self.client;
        let webhook_id = self.webhook_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "webhooks.delete",
                param: "webhook_id",
            },
        )?;
        let path = build_path(
            "/webhooks/{webhook_id}",
            &[("webhook_id", webhook_id.as_str())],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::DELETE, &path),
            self.idempotency_key,
        );
        client.handle_empty(request).await
    }
}

impl std::future::IntoFuture for WebhooksDeleteBuilder {
    type Output = crate::error::Result<()>;
    type IntoFuture = std::pin::Pin<
        Box<dyn std::future::Future<Output = crate::error::Result<()>> + Send + 'static>,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct WebhooksRetrieveSecretBuilder {
    client: crate::Client,
    webhook_id: Option<String>,
}

impl WebhooksRetrieveSecretBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn webhook_id(mut self, webhook_id: impl Into<String>) -> Self {
        self.webhook_id = Some(webhook_id.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::WebhookRetrieveSecretResponse> {
        let client = self.client;
        let webhook_id = self.webhook_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "webhooks.retrieve_secret",
                param: "webhook_id",
            },
        )?;
        let path = build_path(
            "/webhooks/{webhook_id}/secret",
            &[("webhook_id", webhook_id.as_str())],
        )?;
        let request = client.request(reqwest::Method::GET, &path);
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for WebhooksRetrieveSecretBuilder {
    type Output = crate::error::Result<crate::models::WebhookRetrieveSecretResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<crate::models::WebhookRetrieveSecretResponse>,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct WebhooksHeadersResource {
    client: crate::Client,
}

impl WebhooksHeadersResource {
    #[must_use = "request builders do nothing until you send or await them"]
    pub fn retrieve(&self) -> WebhooksHeadersRetrieveBuilder {
        WebhooksHeadersRetrieveBuilder {
            client: self.client.clone(),
            webhook_id: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn update(&self) -> WebhooksHeadersUpdateBuilder {
        WebhooksHeadersUpdateBuilder {
            client: self.client.clone(),
            webhook_id: None,
            body: None,
            idempotency_key: None,
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct WebhooksHeadersRetrieveBuilder {
    client: crate::Client,
    webhook_id: Option<String>,
}

impl WebhooksHeadersRetrieveBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn webhook_id(mut self, webhook_id: impl Into<String>) -> Self {
        self.webhook_id = Some(webhook_id.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::HeaderRetrieveResponse> {
        let client = self.client;
        let webhook_id = self.webhook_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "webhooks.headers.retrieve",
                param: "webhook_id",
            },
        )?;
        let path = build_path(
            "/webhooks/{webhook_id}/headers",
            &[("webhook_id", webhook_id.as_str())],
        )?;
        let request = client.request(reqwest::Method::GET, &path);
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for WebhooksHeadersRetrieveBuilder {
    type Output = crate::error::Result<crate::models::HeaderRetrieveResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<crate::models::HeaderRetrieveResponse>,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct WebhooksHeadersUpdateBuilder {
    client: crate::Client,
    webhook_id: Option<String>,
    body: Option<crate::models::WebhooksHeadersUpdateParams>,
    idempotency_key: Option<String>,
}

impl WebhooksHeadersUpdateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn webhook_id(mut self, webhook_id: impl Into<String>) -> Self {
        self.webhook_id = Some(webhook_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::WebhooksHeadersUpdateParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<()> {
        let client = self.client;
        let webhook_id = self.webhook_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "webhooks.headers.update",
                param: "webhook_id",
            },
        )?;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "webhooks.headers.update",
        })?;
        let path = build_path(
            "/webhooks/{webhook_id}/headers",
            &[("webhook_id", webhook_id.as_str())],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::PATCH, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_empty(request).await
    }
}

impl std::future::IntoFuture for WebhooksHeadersUpdateBuilder {
    type Output = crate::error::Result<()>;
    type IntoFuture = std::pin::Pin<
        Box<dyn std::future::Future<Output = crate::error::Result<()>> + Send + 'static>,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct WebhookEventsResource {
    client: crate::Client,
}

impl WebhookEventsResource {}

#[derive(Clone, Debug)]
pub struct UsageEventsResource {
    client: crate::Client,
}

impl UsageEventsResource {
    #[must_use = "request builders do nothing until you send or await them"]
    pub fn retrieve(&self) -> UsageEventsRetrieveBuilder {
        UsageEventsRetrieveBuilder {
            client: self.client.clone(),
            event_id: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn list(&self) -> UsageEventsListBuilder {
        UsageEventsListBuilder {
            client: self.client.clone(),
            query: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn ingest(&self) -> UsageEventsIngestBuilder {
        UsageEventsIngestBuilder {
            client: self.client.clone(),
            body: None,
            idempotency_key: None,
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct UsageEventsRetrieveBuilder {
    client: crate::Client,
    event_id: Option<String>,
}

impl UsageEventsRetrieveBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn event_id(mut self, event_id: impl Into<String>) -> Self {
        self.event_id = Some(event_id.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::Event> {
        let client = self.client;
        let event_id = self.event_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "usage_events.retrieve",
                param: "event_id",
            },
        )?;
        let path = build_path("/events/{event_id}", &[("event_id", event_id.as_str())])?;
        let request = client.request(reqwest::Method::GET, &path);
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for UsageEventsRetrieveBuilder {
    type Output = crate::error::Result<crate::models::Event>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::Event>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct UsageEventsListBuilder {
    client: crate::Client,
    query: Option<serde_json::Value>,
}

impl UsageEventsListBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(
        self,
    ) -> crate::error::Result<crate::models::DefaultPageNumberPagination<crate::models::Event>>
    {
        let client = self.client;
        let query = crate::query::params(self.query)?;
        let path = "/events".to_string();
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        let mut page = client
            .handle_response::<crate::models::DefaultPageNumberPagination<crate::models::Event>>(
                request,
            )
            .await?;
        page.set_pagination_context(crate::pagination::PaginationContext::new(
            client.clone(),
            reqwest::Method::GET,
            path,
            query,
        ));
        Ok(page)
    }
}

impl std::future::IntoFuture for UsageEventsListBuilder {
    type Output =
        crate::error::Result<crate::models::DefaultPageNumberPagination<crate::models::Event>>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<
                        crate::models::DefaultPageNumberPagination<crate::models::Event>,
                    >,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct UsageEventsIngestBuilder {
    client: crate::Client,
    body: Option<crate::models::UsageEventsIngestParams>,
    idempotency_key: Option<String>,
}

impl UsageEventsIngestBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::UsageEventsIngestParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::UsageEventIngestResponse> {
        let client = self.client;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "usage_events.ingest",
        })?;
        let path = "/events/ingest".to_string();
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for UsageEventsIngestBuilder {
    type Output = crate::error::Result<crate::models::UsageEventIngestResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<crate::models::UsageEventIngestResponse>,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct MetersResource {
    client: crate::Client,
}

impl MetersResource {
    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn translations(&self) -> MetersTranslationsResource {
        MetersTranslationsResource {
            client: self.client.clone(),
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn create(&self) -> MetersCreateBuilder {
        MetersCreateBuilder {
            client: self.client.clone(),
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn retrieve(&self) -> MetersRetrieveBuilder {
        MetersRetrieveBuilder {
            client: self.client.clone(),
            id: None,
            query: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn update(&self) -> MetersUpdateBuilder {
        MetersUpdateBuilder {
            client: self.client.clone(),
            id: None,
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn list(&self) -> MetersListBuilder {
        MetersListBuilder {
            client: self.client.clone(),
            query: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn archive(&self) -> MetersArchiveBuilder {
        MetersArchiveBuilder {
            client: self.client.clone(),
            id: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn unarchive(&self) -> MetersUnarchiveBuilder {
        MetersUnarchiveBuilder {
            client: self.client.clone(),
            id: None,
            idempotency_key: None,
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct MetersCreateBuilder {
    client: crate::Client,
    body: Option<crate::models::MetersCreateParams>,
    idempotency_key: Option<String>,
}

impl MetersCreateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::MetersCreateParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::Meter> {
        let client = self.client;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "meters.create",
        })?;
        let path = "/meters".to_string();
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for MetersCreateBuilder {
    type Output = crate::error::Result<crate::models::Meter>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::Meter>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct MetersRetrieveBuilder {
    client: crate::Client,
    id: Option<String>,
    query: Option<serde_json::Value>,
}

impl MetersRetrieveBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::Meter> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "meters.retrieve",
                param: "id",
            },
        )?;
        let query = crate::query::params(self.query)?;
        let path = build_path("/meters/{id}", &[("id", id.as_str())])?;
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for MetersRetrieveBuilder {
    type Output = crate::error::Result<crate::models::Meter>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::Meter>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct MetersUpdateBuilder {
    client: crate::Client,
    id: Option<String>,
    body: Option<crate::models::MetersUpdateParams>,
    idempotency_key: Option<String>,
}

impl MetersUpdateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::MetersUpdateParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::Meter> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "meters.update",
                param: "id",
            },
        )?;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "meters.update",
        })?;
        let path = build_path("/meters/{id}", &[("id", id.as_str())])?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::PATCH, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for MetersUpdateBuilder {
    type Output = crate::error::Result<crate::models::Meter>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::Meter>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct MetersListBuilder {
    client: crate::Client,
    query: Option<serde_json::Value>,
}

impl MetersListBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(
        self,
    ) -> crate::error::Result<crate::models::DefaultPageNumberPagination<crate::models::Meter>>
    {
        let client = self.client;
        let query = crate::query::params(self.query)?;
        let path = "/meters".to_string();
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        let mut page = client
            .handle_response::<crate::models::DefaultPageNumberPagination<crate::models::Meter>>(
                request,
            )
            .await?;
        page.set_pagination_context(crate::pagination::PaginationContext::new(
            client.clone(),
            reqwest::Method::GET,
            path,
            query,
        ));
        Ok(page)
    }
}

impl std::future::IntoFuture for MetersListBuilder {
    type Output =
        crate::error::Result<crate::models::DefaultPageNumberPagination<crate::models::Meter>>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<
                        crate::models::DefaultPageNumberPagination<crate::models::Meter>,
                    >,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct MetersArchiveBuilder {
    client: crate::Client,
    id: Option<String>,
    idempotency_key: Option<String>,
}

impl MetersArchiveBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<()> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "meters.archive",
                param: "id",
            },
        )?;
        let path = build_path("/meters/{id}", &[("id", id.as_str())])?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::DELETE, &path),
            self.idempotency_key,
        );
        client.handle_empty(request).await
    }
}

impl std::future::IntoFuture for MetersArchiveBuilder {
    type Output = crate::error::Result<()>;
    type IntoFuture = std::pin::Pin<
        Box<dyn std::future::Future<Output = crate::error::Result<()>> + Send + 'static>,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct MetersUnarchiveBuilder {
    client: crate::Client,
    id: Option<String>,
    idempotency_key: Option<String>,
}

impl MetersUnarchiveBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<()> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "meters.unarchive",
                param: "id",
            },
        )?;
        let path = build_path("/meters/{id}/unarchive", &[("id", id.as_str())])?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path),
            self.idempotency_key,
        );
        client.handle_empty(request).await
    }
}

impl std::future::IntoFuture for MetersUnarchiveBuilder {
    type Output = crate::error::Result<()>;
    type IntoFuture = std::pin::Pin<
        Box<dyn std::future::Future<Output = crate::error::Result<()>> + Send + 'static>,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct MetersTranslationsResource {
    client: crate::Client,
}

impl MetersTranslationsResource {
    #[must_use = "request builders do nothing until you send or await them"]
    pub fn update(&self) -> MetersTranslationsUpdateBuilder {
        MetersTranslationsUpdateBuilder {
            client: self.client.clone(),
            id: None,
            locale: None,
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn list(&self) -> MetersTranslationsListBuilder {
        MetersTranslationsListBuilder {
            client: self.client.clone(),
            id: None,
            query: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn delete(&self) -> MetersTranslationsDeleteBuilder {
        MetersTranslationsDeleteBuilder {
            client: self.client.clone(),
            id: None,
            locale: None,
            idempotency_key: None,
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct MetersTranslationsUpdateBuilder {
    client: crate::Client,
    id: Option<String>,
    locale: Option<String>,
    body: Option<crate::models::MetersTranslationsUpdateParams>,
    idempotency_key: Option<String>,
}

impl MetersTranslationsUpdateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn locale(mut self, locale: impl Into<String>) -> Self {
        self.locale = Some(locale.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::MetersTranslationsUpdateParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::Translation> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "meters.translations.update",
                param: "id",
            },
        )?;
        let locale = self.locale.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "meters.translations.update",
                param: "locale",
            },
        )?;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "meters.translations.update",
        })?;
        let path = build_path(
            "/meters/{id}/translations/{locale}",
            &[("id", id.as_str()), ("locale", locale.as_str())],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::PUT, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for MetersTranslationsUpdateBuilder {
    type Output = crate::error::Result<crate::models::Translation>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::Translation>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct MetersTranslationsListBuilder {
    client: crate::Client,
    id: Option<String>,
    query: Option<serde_json::Value>,
}

impl MetersTranslationsListBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::TranslationsListResponse> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "meters.translations.list",
                param: "id",
            },
        )?;
        let query = crate::query::params(self.query)?;
        let path = build_path("/meters/{id}/translations", &[("id", id.as_str())])?;
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for MetersTranslationsListBuilder {
    type Output = crate::error::Result<crate::models::TranslationsListResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<crate::models::TranslationsListResponse>,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct MetersTranslationsDeleteBuilder {
    client: crate::Client,
    id: Option<String>,
    locale: Option<String>,
    idempotency_key: Option<String>,
}

impl MetersTranslationsDeleteBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn locale(mut self, locale: impl Into<String>) -> Self {
        self.locale = Some(locale.into());
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<()> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "meters.translations.delete",
                param: "id",
            },
        )?;
        let locale = self.locale.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "meters.translations.delete",
                param: "locale",
            },
        )?;
        let path = build_path(
            "/meters/{id}/translations/{locale}",
            &[("id", id.as_str()), ("locale", locale.as_str())],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::DELETE, &path),
            self.idempotency_key,
        );
        client.handle_empty(request).await
    }
}

impl std::future::IntoFuture for MetersTranslationsDeleteBuilder {
    type Output = crate::error::Result<()>;
    type IntoFuture = std::pin::Pin<
        Box<dyn std::future::Future<Output = crate::error::Result<()>> + Send + 'static>,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct BalancesResource {
    client: crate::Client,
}

impl BalancesResource {
    #[must_use = "request builders do nothing until you send or await them"]
    pub fn retrieve_ledger(&self) -> BalancesRetrieveLedgerBuilder {
        BalancesRetrieveLedgerBuilder {
            client: self.client.clone(),
            query: None,
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct BalancesRetrieveLedgerBuilder {
    client: crate::Client,
    query: Option<serde_json::Value>,
}

impl BalancesRetrieveLedgerBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(
        self,
    ) -> crate::error::Result<
        crate::models::DefaultPageNumberPagination<crate::models::BalanceLedgerEntry>,
    > {
        let client = self.client;
        let query = crate::query::params(self.query)?;
        let path = "/balances/ledger".to_string();
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        let mut page = client.handle_response::<crate::models::DefaultPageNumberPagination<crate::models::BalanceLedgerEntry>>(request).await?;
        page.set_pagination_context(crate::pagination::PaginationContext::new(
            client.clone(),
            reqwest::Method::GET,
            path,
            query,
        ));
        Ok(page)
    }
}

impl std::future::IntoFuture for BalancesRetrieveLedgerBuilder {
    type Output = crate::error::Result<
        crate::models::DefaultPageNumberPagination<crate::models::BalanceLedgerEntry>,
    >;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<
                        crate::models::DefaultPageNumberPagination<
                            crate::models::BalanceLedgerEntry,
                        >,
                    >,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct CreditEntitlementsResource {
    client: crate::Client,
}

impl CreditEntitlementsResource {
    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn translations(&self) -> CreditEntitlementsTranslationsResource {
        CreditEntitlementsTranslationsResource {
            client: self.client.clone(),
        }
    }

    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn balances(&self) -> CreditEntitlementsBalancesResource {
        CreditEntitlementsBalancesResource {
            client: self.client.clone(),
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn create(&self) -> CreditEntitlementsCreateBuilder {
        CreditEntitlementsCreateBuilder {
            client: self.client.clone(),
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn retrieve(&self) -> CreditEntitlementsRetrieveBuilder {
        CreditEntitlementsRetrieveBuilder {
            client: self.client.clone(),
            id: None,
            query: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn update(&self) -> CreditEntitlementsUpdateBuilder {
        CreditEntitlementsUpdateBuilder {
            client: self.client.clone(),
            id: None,
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn list(&self) -> CreditEntitlementsListBuilder {
        CreditEntitlementsListBuilder {
            client: self.client.clone(),
            query: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn delete(&self) -> CreditEntitlementsDeleteBuilder {
        CreditEntitlementsDeleteBuilder {
            client: self.client.clone(),
            id: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn undelete(&self) -> CreditEntitlementsUndeleteBuilder {
        CreditEntitlementsUndeleteBuilder {
            client: self.client.clone(),
            id: None,
            idempotency_key: None,
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct CreditEntitlementsCreateBuilder {
    client: crate::Client,
    body: Option<crate::models::CreditEntitlementsCreateParams>,
    idempotency_key: Option<String>,
}

impl CreditEntitlementsCreateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::CreditEntitlementsCreateParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::CreditEntitlement> {
        let client = self.client;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "credit_entitlements.create",
        })?;
        let path = "/credit-entitlements".to_string();
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for CreditEntitlementsCreateBuilder {
    type Output = crate::error::Result<crate::models::CreditEntitlement>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::CreditEntitlement>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct CreditEntitlementsRetrieveBuilder {
    client: crate::Client,
    id: Option<String>,
    query: Option<serde_json::Value>,
}

impl CreditEntitlementsRetrieveBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::CreditEntitlement> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "credit_entitlements.retrieve",
                param: "id",
            },
        )?;
        let query = crate::query::params(self.query)?;
        let path = build_path("/credit-entitlements/{id}", &[("id", id.as_str())])?;
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for CreditEntitlementsRetrieveBuilder {
    type Output = crate::error::Result<crate::models::CreditEntitlement>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::CreditEntitlement>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct CreditEntitlementsUpdateBuilder {
    client: crate::Client,
    id: Option<String>,
    body: Option<crate::models::CreditEntitlementsUpdateParams>,
    idempotency_key: Option<String>,
}

impl CreditEntitlementsUpdateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::CreditEntitlementsUpdateParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<()> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "credit_entitlements.update",
                param: "id",
            },
        )?;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "credit_entitlements.update",
        })?;
        let path = build_path("/credit-entitlements/{id}", &[("id", id.as_str())])?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::PATCH, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_empty(request).await
    }
}

impl std::future::IntoFuture for CreditEntitlementsUpdateBuilder {
    type Output = crate::error::Result<()>;
    type IntoFuture = std::pin::Pin<
        Box<dyn std::future::Future<Output = crate::error::Result<()>> + Send + 'static>,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct CreditEntitlementsListBuilder {
    client: crate::Client,
    query: Option<serde_json::Value>,
}

impl CreditEntitlementsListBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(
        self,
    ) -> crate::error::Result<
        crate::models::DefaultPageNumberPagination<crate::models::CreditEntitlement>,
    > {
        let client = self.client;
        let query = crate::query::params(self.query)?;
        let path = "/credit-entitlements".to_string();
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        let mut page = client.handle_response::<crate::models::DefaultPageNumberPagination<crate::models::CreditEntitlement>>(request).await?;
        page.set_pagination_context(crate::pagination::PaginationContext::new(
            client.clone(),
            reqwest::Method::GET,
            path,
            query,
        ));
        Ok(page)
    }
}

impl std::future::IntoFuture for CreditEntitlementsListBuilder {
    type Output = crate::error::Result<
        crate::models::DefaultPageNumberPagination<crate::models::CreditEntitlement>,
    >;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<
                        crate::models::DefaultPageNumberPagination<
                            crate::models::CreditEntitlement,
                        >,
                    >,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct CreditEntitlementsDeleteBuilder {
    client: crate::Client,
    id: Option<String>,
    idempotency_key: Option<String>,
}

impl CreditEntitlementsDeleteBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<()> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "credit_entitlements.delete",
                param: "id",
            },
        )?;
        let path = build_path("/credit-entitlements/{id}", &[("id", id.as_str())])?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::DELETE, &path),
            self.idempotency_key,
        );
        client.handle_empty(request).await
    }
}

impl std::future::IntoFuture for CreditEntitlementsDeleteBuilder {
    type Output = crate::error::Result<()>;
    type IntoFuture = std::pin::Pin<
        Box<dyn std::future::Future<Output = crate::error::Result<()>> + Send + 'static>,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct CreditEntitlementsUndeleteBuilder {
    client: crate::Client,
    id: Option<String>,
    idempotency_key: Option<String>,
}

impl CreditEntitlementsUndeleteBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<()> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "credit_entitlements.undelete",
                param: "id",
            },
        )?;
        let path = build_path("/credit-entitlements/{id}/undelete", &[("id", id.as_str())])?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path),
            self.idempotency_key,
        );
        client.handle_empty(request).await
    }
}

impl std::future::IntoFuture for CreditEntitlementsUndeleteBuilder {
    type Output = crate::error::Result<()>;
    type IntoFuture = std::pin::Pin<
        Box<dyn std::future::Future<Output = crate::error::Result<()>> + Send + 'static>,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct CreditEntitlementsTranslationsResource {
    client: crate::Client,
}

impl CreditEntitlementsTranslationsResource {
    #[must_use = "request builders do nothing until you send or await them"]
    pub fn update(&self) -> CreditEntitlementsTranslationsUpdateBuilder {
        CreditEntitlementsTranslationsUpdateBuilder {
            client: self.client.clone(),
            id: None,
            locale: None,
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn list(&self) -> CreditEntitlementsTranslationsListBuilder {
        CreditEntitlementsTranslationsListBuilder {
            client: self.client.clone(),
            id: None,
            query: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn delete(&self) -> CreditEntitlementsTranslationsDeleteBuilder {
        CreditEntitlementsTranslationsDeleteBuilder {
            client: self.client.clone(),
            id: None,
            locale: None,
            idempotency_key: None,
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct CreditEntitlementsTranslationsUpdateBuilder {
    client: crate::Client,
    id: Option<String>,
    locale: Option<String>,
    body: Option<crate::models::CreditEntitlementsTranslationsUpdateParams>,
    idempotency_key: Option<String>,
}

impl CreditEntitlementsTranslationsUpdateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn locale(mut self, locale: impl Into<String>) -> Self {
        self.locale = Some(locale.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::CreditEntitlementsTranslationsUpdateParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::CreditEntitlementTranslation> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "credit_entitlements.translations.update",
                param: "id",
            },
        )?;
        let locale = self.locale.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "credit_entitlements.translations.update",
                param: "locale",
            },
        )?;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "credit_entitlements.translations.update",
        })?;
        let path = build_path(
            "/credit-entitlements/{id}/translations/{locale}",
            &[("id", id.as_str()), ("locale", locale.as_str())],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::PUT, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for CreditEntitlementsTranslationsUpdateBuilder {
    type Output = crate::error::Result<crate::models::CreditEntitlementTranslation>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<crate::models::CreditEntitlementTranslation>,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct CreditEntitlementsTranslationsListBuilder {
    client: crate::Client,
    id: Option<String>,
    query: Option<serde_json::Value>,
}

impl CreditEntitlementsTranslationsListBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(
        self,
    ) -> crate::error::Result<crate::models::CreditEntitlementTranslationsListResponse> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "credit_entitlements.translations.list",
                param: "id",
            },
        )?;
        let query = crate::query::params(self.query)?;
        let path = build_path(
            "/credit-entitlements/{id}/translations",
            &[("id", id.as_str())],
        )?;
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for CreditEntitlementsTranslationsListBuilder {
    type Output = crate::error::Result<crate::models::CreditEntitlementTranslationsListResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<
                        crate::models::CreditEntitlementTranslationsListResponse,
                    >,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct CreditEntitlementsTranslationsDeleteBuilder {
    client: crate::Client,
    id: Option<String>,
    locale: Option<String>,
    idempotency_key: Option<String>,
}

impl CreditEntitlementsTranslationsDeleteBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn locale(mut self, locale: impl Into<String>) -> Self {
        self.locale = Some(locale.into());
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<()> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "credit_entitlements.translations.delete",
                param: "id",
            },
        )?;
        let locale = self.locale.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "credit_entitlements.translations.delete",
                param: "locale",
            },
        )?;
        let path = build_path(
            "/credit-entitlements/{id}/translations/{locale}",
            &[("id", id.as_str()), ("locale", locale.as_str())],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::DELETE, &path),
            self.idempotency_key,
        );
        client.handle_empty(request).await
    }
}

impl std::future::IntoFuture for CreditEntitlementsTranslationsDeleteBuilder {
    type Output = crate::error::Result<()>;
    type IntoFuture = std::pin::Pin<
        Box<dyn std::future::Future<Output = crate::error::Result<()>> + Send + 'static>,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct CreditEntitlementsBalancesResource {
    client: crate::Client,
}

impl CreditEntitlementsBalancesResource {
    #[must_use = "request builders do nothing until you send or await them"]
    pub fn retrieve(&self) -> CreditEntitlementsBalancesRetrieveBuilder {
        CreditEntitlementsBalancesRetrieveBuilder {
            client: self.client.clone(),
            credit_entitlement_id: None,
            customer_id: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn list(&self) -> CreditEntitlementsBalancesListBuilder {
        CreditEntitlementsBalancesListBuilder {
            client: self.client.clone(),
            credit_entitlement_id: None,
            query: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn create_ledger_entry(&self) -> CreditEntitlementsBalancesCreateLedgerEntryBuilder {
        CreditEntitlementsBalancesCreateLedgerEntryBuilder {
            client: self.client.clone(),
            credit_entitlement_id: None,
            customer_id: None,
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn list_grants(&self) -> CreditEntitlementsBalancesListGrantsBuilder {
        CreditEntitlementsBalancesListGrantsBuilder {
            client: self.client.clone(),
            credit_entitlement_id: None,
            customer_id: None,
            query: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn list_ledger(&self) -> CreditEntitlementsBalancesListLedgerBuilder {
        CreditEntitlementsBalancesListLedgerBuilder {
            client: self.client.clone(),
            credit_entitlement_id: None,
            customer_id: None,
            query: None,
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct CreditEntitlementsBalancesRetrieveBuilder {
    client: crate::Client,
    credit_entitlement_id: Option<String>,
    customer_id: Option<String>,
}

impl CreditEntitlementsBalancesRetrieveBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn credit_entitlement_id(mut self, credit_entitlement_id: impl Into<String>) -> Self {
        self.credit_entitlement_id = Some(credit_entitlement_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn customer_id(mut self, customer_id: impl Into<String>) -> Self {
        self.customer_id = Some(customer_id.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::CustomerCreditBalance> {
        let client = self.client;
        let credit_entitlement_id = self
            .credit_entitlement_id
            .filter(|value| !value.is_empty())
            .ok_or(crate::error::Error::MissingPathParam {
                operation: "credit_entitlements.balances.retrieve",
                param: "credit_entitlement_id",
            })?;
        let customer_id = self.customer_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "credit_entitlements.balances.retrieve",
                param: "customer_id",
            },
        )?;
        let path = build_path(
            "/credit-entitlements/{credit_entitlement_id}/balances/{customer_id}",
            &[
                ("credit_entitlement_id", credit_entitlement_id.as_str()),
                ("customer_id", customer_id.as_str()),
            ],
        )?;
        let request = client.request(reqwest::Method::GET, &path);
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for CreditEntitlementsBalancesRetrieveBuilder {
    type Output = crate::error::Result<crate::models::CustomerCreditBalance>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<crate::models::CustomerCreditBalance>,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct CreditEntitlementsBalancesListBuilder {
    client: crate::Client,
    credit_entitlement_id: Option<String>,
    query: Option<serde_json::Value>,
}

impl CreditEntitlementsBalancesListBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn credit_entitlement_id(mut self, credit_entitlement_id: impl Into<String>) -> Self {
        self.credit_entitlement_id = Some(credit_entitlement_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(
        self,
    ) -> crate::error::Result<
        crate::models::DefaultPageNumberPagination<crate::models::CustomerCreditBalance>,
    > {
        let client = self.client;
        let credit_entitlement_id = self
            .credit_entitlement_id
            .filter(|value| !value.is_empty())
            .ok_or(crate::error::Error::MissingPathParam {
                operation: "credit_entitlements.balances.list",
                param: "credit_entitlement_id",
            })?;
        let query = crate::query::params(self.query)?;
        let path = build_path(
            "/credit-entitlements/{credit_entitlement_id}/balances",
            &[("credit_entitlement_id", credit_entitlement_id.as_str())],
        )?;
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        let mut page = client.handle_response::<crate::models::DefaultPageNumberPagination<crate::models::CustomerCreditBalance>>(request).await?;
        page.set_pagination_context(crate::pagination::PaginationContext::new(
            client.clone(),
            reqwest::Method::GET,
            path,
            query,
        ));
        Ok(page)
    }
}

impl std::future::IntoFuture for CreditEntitlementsBalancesListBuilder {
    type Output = crate::error::Result<
        crate::models::DefaultPageNumberPagination<crate::models::CustomerCreditBalance>,
    >;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<
                        crate::models::DefaultPageNumberPagination<
                            crate::models::CustomerCreditBalance,
                        >,
                    >,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct CreditEntitlementsBalancesCreateLedgerEntryBuilder {
    client: crate::Client,
    credit_entitlement_id: Option<String>,
    customer_id: Option<String>,
    body: Option<crate::models::CreditEntitlementsBalancesCreateLedgerEntryParams>,
    idempotency_key: Option<String>,
}

impl CreditEntitlementsBalancesCreateLedgerEntryBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn credit_entitlement_id(mut self, credit_entitlement_id: impl Into<String>) -> Self {
        self.credit_entitlement_id = Some(credit_entitlement_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn customer_id(mut self, customer_id: impl Into<String>) -> Self {
        self.customer_id = Some(customer_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn body(
        mut self,
        body: crate::models::CreditEntitlementsBalancesCreateLedgerEntryParams,
    ) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(
        self,
    ) -> crate::error::Result<crate::models::BalanceCreateLedgerEntryResponse> {
        let client = self.client;
        let credit_entitlement_id = self
            .credit_entitlement_id
            .filter(|value| !value.is_empty())
            .ok_or(crate::error::Error::MissingPathParam {
                operation: "credit_entitlements.balances.create_ledger_entry",
                param: "credit_entitlement_id",
            })?;
        let customer_id = self.customer_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "credit_entitlements.balances.create_ledger_entry",
                param: "customer_id",
            },
        )?;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "credit_entitlements.balances.create_ledger_entry",
        })?;
        let path = build_path(
            "/credit-entitlements/{credit_entitlement_id}/balances/{customer_id}/ledger-entries",
            &[
                ("credit_entitlement_id", credit_entitlement_id.as_str()),
                ("customer_id", customer_id.as_str()),
            ],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for CreditEntitlementsBalancesCreateLedgerEntryBuilder {
    type Output = crate::error::Result<crate::models::BalanceCreateLedgerEntryResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<crate::models::BalanceCreateLedgerEntryResponse>,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct CreditEntitlementsBalancesListGrantsBuilder {
    client: crate::Client,
    credit_entitlement_id: Option<String>,
    customer_id: Option<String>,
    query: Option<serde_json::Value>,
}

impl CreditEntitlementsBalancesListGrantsBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn credit_entitlement_id(mut self, credit_entitlement_id: impl Into<String>) -> Self {
        self.credit_entitlement_id = Some(credit_entitlement_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn customer_id(mut self, customer_id: impl Into<String>) -> Self {
        self.customer_id = Some(customer_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(
        self,
    ) -> crate::error::Result<
        crate::models::DefaultPageNumberPagination<crate::models::BalanceListGrantsResponse>,
    > {
        let client = self.client;
        let credit_entitlement_id = self
            .credit_entitlement_id
            .filter(|value| !value.is_empty())
            .ok_or(crate::error::Error::MissingPathParam {
                operation: "credit_entitlements.balances.list_grants",
                param: "credit_entitlement_id",
            })?;
        let customer_id = self.customer_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "credit_entitlements.balances.list_grants",
                param: "customer_id",
            },
        )?;
        let query = crate::query::params(self.query)?;
        let path = build_path(
            "/credit-entitlements/{credit_entitlement_id}/balances/{customer_id}/grants",
            &[
                ("credit_entitlement_id", credit_entitlement_id.as_str()),
                ("customer_id", customer_id.as_str()),
            ],
        )?;
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        let mut page = client.handle_response::<crate::models::DefaultPageNumberPagination<crate::models::BalanceListGrantsResponse>>(request).await?;
        page.set_pagination_context(crate::pagination::PaginationContext::new(
            client.clone(),
            reqwest::Method::GET,
            path,
            query,
        ));
        Ok(page)
    }
}

impl std::future::IntoFuture for CreditEntitlementsBalancesListGrantsBuilder {
    type Output = crate::error::Result<
        crate::models::DefaultPageNumberPagination<crate::models::BalanceListGrantsResponse>,
    >;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<
                        crate::models::DefaultPageNumberPagination<
                            crate::models::BalanceListGrantsResponse,
                        >,
                    >,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct CreditEntitlementsBalancesListLedgerBuilder {
    client: crate::Client,
    credit_entitlement_id: Option<String>,
    customer_id: Option<String>,
    query: Option<serde_json::Value>,
}

impl CreditEntitlementsBalancesListLedgerBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn credit_entitlement_id(mut self, credit_entitlement_id: impl Into<String>) -> Self {
        self.credit_entitlement_id = Some(credit_entitlement_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn customer_id(mut self, customer_id: impl Into<String>) -> Self {
        self.customer_id = Some(customer_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(
        self,
    ) -> crate::error::Result<
        crate::models::DefaultPageNumberPagination<crate::models::CreditLedgerEntry>,
    > {
        let client = self.client;
        let credit_entitlement_id = self
            .credit_entitlement_id
            .filter(|value| !value.is_empty())
            .ok_or(crate::error::Error::MissingPathParam {
                operation: "credit_entitlements.balances.list_ledger",
                param: "credit_entitlement_id",
            })?;
        let customer_id = self.customer_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "credit_entitlements.balances.list_ledger",
                param: "customer_id",
            },
        )?;
        let query = crate::query::params(self.query)?;
        let path = build_path(
            "/credit-entitlements/{credit_entitlement_id}/balances/{customer_id}/ledger",
            &[
                ("credit_entitlement_id", credit_entitlement_id.as_str()),
                ("customer_id", customer_id.as_str()),
            ],
        )?;
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        let mut page = client.handle_response::<crate::models::DefaultPageNumberPagination<crate::models::CreditLedgerEntry>>(request).await?;
        page.set_pagination_context(crate::pagination::PaginationContext::new(
            client.clone(),
            reqwest::Method::GET,
            path,
            query,
        ));
        Ok(page)
    }
}

impl std::future::IntoFuture for CreditEntitlementsBalancesListLedgerBuilder {
    type Output = crate::error::Result<
        crate::models::DefaultPageNumberPagination<crate::models::CreditLedgerEntry>,
    >;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<
                        crate::models::DefaultPageNumberPagination<
                            crate::models::CreditLedgerEntry,
                        >,
                    >,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct EntitlementsResource {
    client: crate::Client,
}

impl EntitlementsResource {
    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn translations(&self) -> EntitlementsTranslationsResource {
        EntitlementsTranslationsResource {
            client: self.client.clone(),
        }
    }

    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn files(&self) -> EntitlementsFilesResource {
        EntitlementsFilesResource {
            client: self.client.clone(),
        }
    }

    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn grants(&self) -> EntitlementsGrantsResource {
        EntitlementsGrantsResource {
            client: self.client.clone(),
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn create(&self) -> EntitlementsCreateBuilder {
        EntitlementsCreateBuilder {
            client: self.client.clone(),
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn retrieve(&self) -> EntitlementsRetrieveBuilder {
        EntitlementsRetrieveBuilder {
            client: self.client.clone(),
            id: None,
            query: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn update(&self) -> EntitlementsUpdateBuilder {
        EntitlementsUpdateBuilder {
            client: self.client.clone(),
            id: None,
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn list(&self) -> EntitlementsListBuilder {
        EntitlementsListBuilder {
            client: self.client.clone(),
            query: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn delete(&self) -> EntitlementsDeleteBuilder {
        EntitlementsDeleteBuilder {
            client: self.client.clone(),
            id: None,
            idempotency_key: None,
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct EntitlementsCreateBuilder {
    client: crate::Client,
    body: Option<crate::models::EntitlementsCreateParams>,
    idempotency_key: Option<String>,
}

impl EntitlementsCreateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::EntitlementsCreateParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::Entitlement> {
        let client = self.client;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "entitlements.create",
        })?;
        let path = "/entitlements".to_string();
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for EntitlementsCreateBuilder {
    type Output = crate::error::Result<crate::models::Entitlement>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::Entitlement>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct EntitlementsRetrieveBuilder {
    client: crate::Client,
    id: Option<String>,
    query: Option<serde_json::Value>,
}

impl EntitlementsRetrieveBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::Entitlement> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "entitlements.retrieve",
                param: "id",
            },
        )?;
        let query = crate::query::params(self.query)?;
        let path = build_path("/entitlements/{id}", &[("id", id.as_str())])?;
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for EntitlementsRetrieveBuilder {
    type Output = crate::error::Result<crate::models::Entitlement>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::Entitlement>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct EntitlementsUpdateBuilder {
    client: crate::Client,
    id: Option<String>,
    body: Option<crate::models::EntitlementsUpdateParams>,
    idempotency_key: Option<String>,
}

impl EntitlementsUpdateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::EntitlementsUpdateParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::Entitlement> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "entitlements.update",
                param: "id",
            },
        )?;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "entitlements.update",
        })?;
        let path = build_path("/entitlements/{id}", &[("id", id.as_str())])?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::PATCH, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for EntitlementsUpdateBuilder {
    type Output = crate::error::Result<crate::models::Entitlement>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::Entitlement>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct EntitlementsListBuilder {
    client: crate::Client,
    query: Option<serde_json::Value>,
}

impl EntitlementsListBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(
        self,
    ) -> crate::error::Result<crate::models::DefaultPageNumberPagination<crate::models::Entitlement>>
    {
        let client = self.client;
        let query = crate::query::params(self.query)?;
        let path = "/entitlements".to_string();
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        let mut page = client.handle_response::<crate::models::DefaultPageNumberPagination<crate::models::Entitlement>>(request).await?;
        page.set_pagination_context(crate::pagination::PaginationContext::new(
            client.clone(),
            reqwest::Method::GET,
            path,
            query,
        ));
        Ok(page)
    }
}

impl std::future::IntoFuture for EntitlementsListBuilder {
    type Output = crate::error::Result<
        crate::models::DefaultPageNumberPagination<crate::models::Entitlement>,
    >;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<
                        crate::models::DefaultPageNumberPagination<crate::models::Entitlement>,
                    >,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct EntitlementsDeleteBuilder {
    client: crate::Client,
    id: Option<String>,
    idempotency_key: Option<String>,
}

impl EntitlementsDeleteBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<()> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "entitlements.delete",
                param: "id",
            },
        )?;
        let path = build_path("/entitlements/{id}", &[("id", id.as_str())])?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::DELETE, &path),
            self.idempotency_key,
        );
        client.handle_empty(request).await
    }
}

impl std::future::IntoFuture for EntitlementsDeleteBuilder {
    type Output = crate::error::Result<()>;
    type IntoFuture = std::pin::Pin<
        Box<dyn std::future::Future<Output = crate::error::Result<()>> + Send + 'static>,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct EntitlementsTranslationsResource {
    client: crate::Client,
}

impl EntitlementsTranslationsResource {
    #[must_use = "request builders do nothing until you send or await them"]
    pub fn update(&self) -> EntitlementsTranslationsUpdateBuilder {
        EntitlementsTranslationsUpdateBuilder {
            client: self.client.clone(),
            id: None,
            locale: None,
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn list(&self) -> EntitlementsTranslationsListBuilder {
        EntitlementsTranslationsListBuilder {
            client: self.client.clone(),
            id: None,
            query: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn delete(&self) -> EntitlementsTranslationsDeleteBuilder {
        EntitlementsTranslationsDeleteBuilder {
            client: self.client.clone(),
            id: None,
            locale: None,
            idempotency_key: None,
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct EntitlementsTranslationsUpdateBuilder {
    client: crate::Client,
    id: Option<String>,
    locale: Option<String>,
    body: Option<crate::models::EntitlementsTranslationsUpdateParams>,
    idempotency_key: Option<String>,
}

impl EntitlementsTranslationsUpdateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn locale(mut self, locale: impl Into<String>) -> Self {
        self.locale = Some(locale.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::EntitlementsTranslationsUpdateParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::EntitlementTranslation> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "entitlements.translations.update",
                param: "id",
            },
        )?;
        let locale = self.locale.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "entitlements.translations.update",
                param: "locale",
            },
        )?;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "entitlements.translations.update",
        })?;
        let path = build_path(
            "/entitlements/{id}/translations/{locale}",
            &[("id", id.as_str()), ("locale", locale.as_str())],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::PUT, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for EntitlementsTranslationsUpdateBuilder {
    type Output = crate::error::Result<crate::models::EntitlementTranslation>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<crate::models::EntitlementTranslation>,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct EntitlementsTranslationsListBuilder {
    client: crate::Client,
    id: Option<String>,
    query: Option<serde_json::Value>,
}

impl EntitlementsTranslationsListBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(
        self,
    ) -> crate::error::Result<crate::models::EntitlementTranslationsListResponse> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "entitlements.translations.list",
                param: "id",
            },
        )?;
        let query = crate::query::params(self.query)?;
        let path = build_path("/entitlements/{id}/translations", &[("id", id.as_str())])?;
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for EntitlementsTranslationsListBuilder {
    type Output = crate::error::Result<crate::models::EntitlementTranslationsListResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<
                        crate::models::EntitlementTranslationsListResponse,
                    >,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct EntitlementsTranslationsDeleteBuilder {
    client: crate::Client,
    id: Option<String>,
    locale: Option<String>,
    idempotency_key: Option<String>,
}

impl EntitlementsTranslationsDeleteBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn locale(mut self, locale: impl Into<String>) -> Self {
        self.locale = Some(locale.into());
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<()> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "entitlements.translations.delete",
                param: "id",
            },
        )?;
        let locale = self.locale.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "entitlements.translations.delete",
                param: "locale",
            },
        )?;
        let path = build_path(
            "/entitlements/{id}/translations/{locale}",
            &[("id", id.as_str()), ("locale", locale.as_str())],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::DELETE, &path),
            self.idempotency_key,
        );
        client.handle_empty(request).await
    }
}

impl std::future::IntoFuture for EntitlementsTranslationsDeleteBuilder {
    type Output = crate::error::Result<()>;
    type IntoFuture = std::pin::Pin<
        Box<dyn std::future::Future<Output = crate::error::Result<()>> + Send + 'static>,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct EntitlementsFilesResource {
    client: crate::Client,
}

impl EntitlementsFilesResource {
    #[must_use = "request builders do nothing until you send or await them"]
    pub fn delete(&self) -> EntitlementsFilesDeleteBuilder {
        EntitlementsFilesDeleteBuilder {
            client: self.client.clone(),
            id: None,
            file_id: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn upload(&self) -> EntitlementsFilesUploadBuilder {
        EntitlementsFilesUploadBuilder {
            client: self.client.clone(),
            id: None,
            idempotency_key: None,
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct EntitlementsFilesDeleteBuilder {
    client: crate::Client,
    id: Option<String>,
    file_id: Option<String>,
    idempotency_key: Option<String>,
}

impl EntitlementsFilesDeleteBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn file_id(mut self, file_id: impl Into<String>) -> Self {
        self.file_id = Some(file_id.into());
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<()> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "entitlements.files.delete",
                param: "id",
            },
        )?;
        let file_id = self.file_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "entitlements.files.delete",
                param: "file_id",
            },
        )?;
        let path = build_path(
            "/entitlements/{id}/files/{file_id}",
            &[("id", id.as_str()), ("file_id", file_id.as_str())],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::DELETE, &path),
            self.idempotency_key,
        );
        client.handle_empty(request).await
    }
}

impl std::future::IntoFuture for EntitlementsFilesDeleteBuilder {
    type Output = crate::error::Result<()>;
    type IntoFuture = std::pin::Pin<
        Box<dyn std::future::Future<Output = crate::error::Result<()>> + Send + 'static>,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct EntitlementsFilesUploadBuilder {
    client: crate::Client,
    id: Option<String>,
    idempotency_key: Option<String>,
}

impl EntitlementsFilesUploadBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::FileUploadResponse> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "entitlements.files.upload",
                param: "id",
            },
        )?;
        let path = build_path("/entitlements/{id}/files", &[("id", id.as_str())])?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for EntitlementsFilesUploadBuilder {
    type Output = crate::error::Result<crate::models::FileUploadResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<crate::models::FileUploadResponse>,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct EntitlementsGrantsResource {
    client: crate::Client,
}

impl EntitlementsGrantsResource {
    #[must_use = "request builders do nothing until you send or await them"]
    pub fn create(&self) -> EntitlementsGrantsCreateBuilder {
        EntitlementsGrantsCreateBuilder {
            client: self.client.clone(),
            id: None,
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn update(&self) -> EntitlementsGrantsUpdateBuilder {
        EntitlementsGrantsUpdateBuilder {
            client: self.client.clone(),
            id: None,
            grant_id: None,
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn list(&self) -> EntitlementsGrantsListBuilder {
        EntitlementsGrantsListBuilder {
            client: self.client.clone(),
            id: None,
            query: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn fulfill_license_key(&self) -> EntitlementsGrantsFulfillLicenseKeyBuilder {
        EntitlementsGrantsFulfillLicenseKeyBuilder {
            client: self.client.clone(),
            grant_id: None,
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn list_all(&self) -> EntitlementsGrantsListAllBuilder {
        EntitlementsGrantsListAllBuilder {
            client: self.client.clone(),
            query: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn revoke(&self) -> EntitlementsGrantsRevokeBuilder {
        EntitlementsGrantsRevokeBuilder {
            client: self.client.clone(),
            id: None,
            grant_id: None,
            idempotency_key: None,
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct EntitlementsGrantsCreateBuilder {
    client: crate::Client,
    id: Option<String>,
    body: Option<crate::models::EntitlementsGrantsCreateParams>,
    idempotency_key: Option<String>,
}

impl EntitlementsGrantsCreateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::EntitlementsGrantsCreateParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::EntitlementGrant> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "entitlements.grants.create",
                param: "id",
            },
        )?;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "entitlements.grants.create",
        })?;
        let path = build_path("/entitlements/{id}/grants", &[("id", id.as_str())])?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for EntitlementsGrantsCreateBuilder {
    type Output = crate::error::Result<crate::models::EntitlementGrant>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::EntitlementGrant>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct EntitlementsGrantsUpdateBuilder {
    client: crate::Client,
    id: Option<String>,
    grant_id: Option<String>,
    body: Option<crate::models::EntitlementsGrantsUpdateParams>,
    idempotency_key: Option<String>,
}

impl EntitlementsGrantsUpdateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn grant_id(mut self, grant_id: impl Into<String>) -> Self {
        self.grant_id = Some(grant_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::EntitlementsGrantsUpdateParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::EntitlementGrant> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "entitlements.grants.update",
                param: "id",
            },
        )?;
        let grant_id = self.grant_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "entitlements.grants.update",
                param: "grant_id",
            },
        )?;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "entitlements.grants.update",
        })?;
        let path = build_path(
            "/entitlements/{id}/grants/{grant_id}",
            &[("id", id.as_str()), ("grant_id", grant_id.as_str())],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::PATCH, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for EntitlementsGrantsUpdateBuilder {
    type Output = crate::error::Result<crate::models::EntitlementGrant>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::EntitlementGrant>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct EntitlementsGrantsListBuilder {
    client: crate::Client,
    id: Option<String>,
    query: Option<serde_json::Value>,
}

impl EntitlementsGrantsListBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(
        self,
    ) -> crate::error::Result<
        crate::models::DefaultPageNumberPagination<crate::models::EntitlementGrant>,
    > {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "entitlements.grants.list",
                param: "id",
            },
        )?;
        let query = crate::query::params(self.query)?;
        let path = build_path("/entitlements/{id}/grants", &[("id", id.as_str())])?;
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        let mut page = client.handle_response::<crate::models::DefaultPageNumberPagination<crate::models::EntitlementGrant>>(request).await?;
        page.set_pagination_context(crate::pagination::PaginationContext::new(
            client.clone(),
            reqwest::Method::GET,
            path,
            query,
        ));
        Ok(page)
    }
}

impl std::future::IntoFuture for EntitlementsGrantsListBuilder {
    type Output = crate::error::Result<
        crate::models::DefaultPageNumberPagination<crate::models::EntitlementGrant>,
    >;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<
                        crate::models::DefaultPageNumberPagination<crate::models::EntitlementGrant>,
                    >,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct EntitlementsGrantsFulfillLicenseKeyBuilder {
    client: crate::Client,
    grant_id: Option<String>,
    body: Option<crate::models::EntitlementsGrantsFulfillLicenseKeyParams>,
    idempotency_key: Option<String>,
}

impl EntitlementsGrantsFulfillLicenseKeyBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn grant_id(mut self, grant_id: impl Into<String>) -> Self {
        self.grant_id = Some(grant_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::EntitlementsGrantsFulfillLicenseKeyParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::EntitlementGrant> {
        let client = self.client;
        let grant_id = self.grant_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "entitlements.grants.fulfill_license_key",
                param: "grant_id",
            },
        )?;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "entitlements.grants.fulfill_license_key",
        })?;
        let path = build_path(
            "/grants/{grant_id}/license-key",
            &[("grant_id", grant_id.as_str())],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for EntitlementsGrantsFulfillLicenseKeyBuilder {
    type Output = crate::error::Result<crate::models::EntitlementGrant>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::EntitlementGrant>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct EntitlementsGrantsListAllBuilder {
    client: crate::Client,
    query: Option<serde_json::Value>,
}

impl EntitlementsGrantsListAllBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(
        self,
    ) -> crate::error::Result<
        crate::models::DefaultPageNumberPagination<crate::models::EntitlementGrant>,
    > {
        let client = self.client;
        let query = crate::query::params(self.query)?;
        let path = "/entitlements/grants".to_string();
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        let mut page = client.handle_response::<crate::models::DefaultPageNumberPagination<crate::models::EntitlementGrant>>(request).await?;
        page.set_pagination_context(crate::pagination::PaginationContext::new(
            client.clone(),
            reqwest::Method::GET,
            path,
            query,
        ));
        Ok(page)
    }
}

impl std::future::IntoFuture for EntitlementsGrantsListAllBuilder {
    type Output = crate::error::Result<
        crate::models::DefaultPageNumberPagination<crate::models::EntitlementGrant>,
    >;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<
                        crate::models::DefaultPageNumberPagination<crate::models::EntitlementGrant>,
                    >,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct EntitlementsGrantsRevokeBuilder {
    client: crate::Client,
    id: Option<String>,
    grant_id: Option<String>,
    idempotency_key: Option<String>,
}

impl EntitlementsGrantsRevokeBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn grant_id(mut self, grant_id: impl Into<String>) -> Self {
        self.grant_id = Some(grant_id.into());
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::EntitlementGrant> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "entitlements.grants.revoke",
                param: "id",
            },
        )?;
        let grant_id = self.grant_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "entitlements.grants.revoke",
                param: "grant_id",
            },
        )?;
        let path = build_path(
            "/entitlements/{id}/grants/{grant_id}",
            &[("id", id.as_str()), ("grant_id", grant_id.as_str())],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::DELETE, &path),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for EntitlementsGrantsRevokeBuilder {
    type Output = crate::error::Result<crate::models::EntitlementGrant>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::EntitlementGrant>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct ProductCollectionsResource {
    client: crate::Client,
}

impl ProductCollectionsResource {
    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn translations(&self) -> ProductCollectionsTranslationsResource {
        ProductCollectionsTranslationsResource {
            client: self.client.clone(),
        }
    }

    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn groups(&self) -> ProductCollectionsGroupsResource {
        ProductCollectionsGroupsResource {
            client: self.client.clone(),
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn create(&self) -> ProductCollectionsCreateBuilder {
        ProductCollectionsCreateBuilder {
            client: self.client.clone(),
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn retrieve(&self) -> ProductCollectionsRetrieveBuilder {
        ProductCollectionsRetrieveBuilder {
            client: self.client.clone(),
            id: None,
            query: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn update(&self) -> ProductCollectionsUpdateBuilder {
        ProductCollectionsUpdateBuilder {
            client: self.client.clone(),
            id: None,
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn list(&self) -> ProductCollectionsListBuilder {
        ProductCollectionsListBuilder {
            client: self.client.clone(),
            query: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn delete(&self) -> ProductCollectionsDeleteBuilder {
        ProductCollectionsDeleteBuilder {
            client: self.client.clone(),
            id: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn unarchive(&self) -> ProductCollectionsUnarchiveBuilder {
        ProductCollectionsUnarchiveBuilder {
            client: self.client.clone(),
            id: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn update_images(&self) -> ProductCollectionsUpdateImagesBuilder {
        ProductCollectionsUpdateImagesBuilder {
            client: self.client.clone(),
            id: None,
            query: None,
            idempotency_key: None,
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct ProductCollectionsCreateBuilder {
    client: crate::Client,
    body: Option<crate::models::ProductCollectionsCreateParams>,
    idempotency_key: Option<String>,
}

impl ProductCollectionsCreateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::ProductCollectionsCreateParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::ProductCollection> {
        let client = self.client;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "product_collections.create",
        })?;
        let path = "/product-collections".to_string();
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for ProductCollectionsCreateBuilder {
    type Output = crate::error::Result<crate::models::ProductCollection>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::ProductCollection>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct ProductCollectionsRetrieveBuilder {
    client: crate::Client,
    id: Option<String>,
    query: Option<serde_json::Value>,
}

impl ProductCollectionsRetrieveBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::ProductCollection> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "product_collections.retrieve",
                param: "id",
            },
        )?;
        let query = crate::query::params(self.query)?;
        let path = build_path("/product-collections/{id}", &[("id", id.as_str())])?;
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for ProductCollectionsRetrieveBuilder {
    type Output = crate::error::Result<crate::models::ProductCollection>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::ProductCollection>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct ProductCollectionsUpdateBuilder {
    client: crate::Client,
    id: Option<String>,
    body: Option<crate::models::ProductCollectionsUpdateParams>,
    idempotency_key: Option<String>,
}

impl ProductCollectionsUpdateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::ProductCollectionsUpdateParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<()> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "product_collections.update",
                param: "id",
            },
        )?;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "product_collections.update",
        })?;
        let path = build_path("/product-collections/{id}", &[("id", id.as_str())])?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::PATCH, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_empty(request).await
    }
}

impl std::future::IntoFuture for ProductCollectionsUpdateBuilder {
    type Output = crate::error::Result<()>;
    type IntoFuture = std::pin::Pin<
        Box<dyn std::future::Future<Output = crate::error::Result<()>> + Send + 'static>,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct ProductCollectionsListBuilder {
    client: crate::Client,
    query: Option<serde_json::Value>,
}

impl ProductCollectionsListBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(
        self,
    ) -> crate::error::Result<
        crate::models::DefaultPageNumberPagination<crate::models::ProductCollectionListResponse>,
    > {
        let client = self.client;
        let query = crate::query::params(self.query)?;
        let path = "/product-collections".to_string();
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        let mut page =
            client
                .handle_response::<crate::models::DefaultPageNumberPagination<
                    crate::models::ProductCollectionListResponse,
                >>(request)
                .await?;
        page.set_pagination_context(crate::pagination::PaginationContext::new(
            client.clone(),
            reqwest::Method::GET,
            path,
            query,
        ));
        Ok(page)
    }
}

impl std::future::IntoFuture for ProductCollectionsListBuilder {
    type Output = crate::error::Result<
        crate::models::DefaultPageNumberPagination<crate::models::ProductCollectionListResponse>,
    >;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<
                        crate::models::DefaultPageNumberPagination<
                            crate::models::ProductCollectionListResponse,
                        >,
                    >,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct ProductCollectionsDeleteBuilder {
    client: crate::Client,
    id: Option<String>,
    idempotency_key: Option<String>,
}

impl ProductCollectionsDeleteBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<()> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "product_collections.delete",
                param: "id",
            },
        )?;
        let path = build_path("/product-collections/{id}", &[("id", id.as_str())])?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::DELETE, &path),
            self.idempotency_key,
        );
        client.handle_empty(request).await
    }
}

impl std::future::IntoFuture for ProductCollectionsDeleteBuilder {
    type Output = crate::error::Result<()>;
    type IntoFuture = std::pin::Pin<
        Box<dyn std::future::Future<Output = crate::error::Result<()>> + Send + 'static>,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct ProductCollectionsUnarchiveBuilder {
    client: crate::Client,
    id: Option<String>,
    idempotency_key: Option<String>,
}

impl ProductCollectionsUnarchiveBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(
        self,
    ) -> crate::error::Result<crate::models::ProductCollectionUnarchiveResponse> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "product_collections.unarchive",
                param: "id",
            },
        )?;
        let path = build_path(
            "/product-collections/{id}/unarchive",
            &[("id", id.as_str())],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for ProductCollectionsUnarchiveBuilder {
    type Output = crate::error::Result<crate::models::ProductCollectionUnarchiveResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<
                        crate::models::ProductCollectionUnarchiveResponse,
                    >,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct ProductCollectionsUpdateImagesBuilder {
    client: crate::Client,
    id: Option<String>,
    query: Option<serde_json::Value>,
    idempotency_key: Option<String>,
}

impl ProductCollectionsUpdateImagesBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(
        self,
    ) -> crate::error::Result<crate::models::ProductCollectionUpdateImagesResponse> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "product_collections.update_images",
                param: "id",
            },
        )?;
        let query = crate::query::params(self.query)?;
        let path = build_path("/product-collections/{id}/images", &[("id", id.as_str())])?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::PUT, &path).query(&query),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for ProductCollectionsUpdateImagesBuilder {
    type Output = crate::error::Result<crate::models::ProductCollectionUpdateImagesResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<
                        crate::models::ProductCollectionUpdateImagesResponse,
                    >,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct ProductCollectionsTranslationsResource {
    client: crate::Client,
}

impl ProductCollectionsTranslationsResource {
    #[must_use = "request builders do nothing until you send or await them"]
    pub fn update(&self) -> ProductCollectionsTranslationsUpdateBuilder {
        ProductCollectionsTranslationsUpdateBuilder {
            client: self.client.clone(),
            id: None,
            locale: None,
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn list(&self) -> ProductCollectionsTranslationsListBuilder {
        ProductCollectionsTranslationsListBuilder {
            client: self.client.clone(),
            id: None,
            query: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn delete(&self) -> ProductCollectionsTranslationsDeleteBuilder {
        ProductCollectionsTranslationsDeleteBuilder {
            client: self.client.clone(),
            id: None,
            locale: None,
            idempotency_key: None,
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct ProductCollectionsTranslationsUpdateBuilder {
    client: crate::Client,
    id: Option<String>,
    locale: Option<String>,
    body: Option<crate::models::ProductCollectionsTranslationsUpdateParams>,
    idempotency_key: Option<String>,
}

impl ProductCollectionsTranslationsUpdateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn locale(mut self, locale: impl Into<String>) -> Self {
        self.locale = Some(locale.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::ProductCollectionsTranslationsUpdateParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::Translation> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "product_collections.translations.update",
                param: "id",
            },
        )?;
        let locale = self.locale.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "product_collections.translations.update",
                param: "locale",
            },
        )?;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "product_collections.translations.update",
        })?;
        let path = build_path(
            "/product-collections/{id}/translations/{locale}",
            &[("id", id.as_str()), ("locale", locale.as_str())],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::PUT, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for ProductCollectionsTranslationsUpdateBuilder {
    type Output = crate::error::Result<crate::models::Translation>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::Translation>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct ProductCollectionsTranslationsListBuilder {
    client: crate::Client,
    id: Option<String>,
    query: Option<serde_json::Value>,
}

impl ProductCollectionsTranslationsListBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::TranslationsListResponse> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "product_collections.translations.list",
                param: "id",
            },
        )?;
        let query = crate::query::params(self.query)?;
        let path = build_path(
            "/product-collections/{id}/translations",
            &[("id", id.as_str())],
        )?;
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for ProductCollectionsTranslationsListBuilder {
    type Output = crate::error::Result<crate::models::TranslationsListResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<crate::models::TranslationsListResponse>,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct ProductCollectionsTranslationsDeleteBuilder {
    client: crate::Client,
    id: Option<String>,
    locale: Option<String>,
    idempotency_key: Option<String>,
}

impl ProductCollectionsTranslationsDeleteBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn locale(mut self, locale: impl Into<String>) -> Self {
        self.locale = Some(locale.into());
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<()> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "product_collections.translations.delete",
                param: "id",
            },
        )?;
        let locale = self.locale.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "product_collections.translations.delete",
                param: "locale",
            },
        )?;
        let path = build_path(
            "/product-collections/{id}/translations/{locale}",
            &[("id", id.as_str()), ("locale", locale.as_str())],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::DELETE, &path),
            self.idempotency_key,
        );
        client.handle_empty(request).await
    }
}

impl std::future::IntoFuture for ProductCollectionsTranslationsDeleteBuilder {
    type Output = crate::error::Result<()>;
    type IntoFuture = std::pin::Pin<
        Box<dyn std::future::Future<Output = crate::error::Result<()>> + Send + 'static>,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct ProductCollectionsGroupsResource {
    client: crate::Client,
}

impl ProductCollectionsGroupsResource {
    #[must_use = "resource accessors do nothing unless chained to a request"]
    pub fn items(&self) -> ProductCollectionsGroupsItemsResource {
        ProductCollectionsGroupsItemsResource {
            client: self.client.clone(),
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn create(&self) -> ProductCollectionsGroupsCreateBuilder {
        ProductCollectionsGroupsCreateBuilder {
            client: self.client.clone(),
            id: None,
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn update(&self) -> ProductCollectionsGroupsUpdateBuilder {
        ProductCollectionsGroupsUpdateBuilder {
            client: self.client.clone(),
            id: None,
            group_id: None,
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn delete(&self) -> ProductCollectionsGroupsDeleteBuilder {
        ProductCollectionsGroupsDeleteBuilder {
            client: self.client.clone(),
            id: None,
            group_id: None,
            idempotency_key: None,
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct ProductCollectionsGroupsCreateBuilder {
    client: crate::Client,
    id: Option<String>,
    body: Option<crate::models::ProductCollectionsGroupsCreateParams>,
    idempotency_key: Option<String>,
}

impl ProductCollectionsGroupsCreateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::ProductCollectionsGroupsCreateParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::ProductCollectionGroupResponse> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "product_collections.groups.create",
                param: "id",
            },
        )?;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "product_collections.groups.create",
        })?;
        let path = build_path("/product-collections/{id}/groups", &[("id", id.as_str())])?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for ProductCollectionsGroupsCreateBuilder {
    type Output = crate::error::Result<crate::models::ProductCollectionGroupResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<crate::models::ProductCollectionGroupResponse>,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct ProductCollectionsGroupsUpdateBuilder {
    client: crate::Client,
    id: Option<String>,
    group_id: Option<String>,
    body: Option<crate::models::ProductCollectionsGroupsUpdateParams>,
    idempotency_key: Option<String>,
}

impl ProductCollectionsGroupsUpdateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn group_id(mut self, group_id: impl Into<String>) -> Self {
        self.group_id = Some(group_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::ProductCollectionsGroupsUpdateParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<()> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "product_collections.groups.update",
                param: "id",
            },
        )?;
        let group_id = self.group_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "product_collections.groups.update",
                param: "group_id",
            },
        )?;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "product_collections.groups.update",
        })?;
        let path = build_path(
            "/product-collections/{id}/groups/{group_id}",
            &[("id", id.as_str()), ("group_id", group_id.as_str())],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::PATCH, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_empty(request).await
    }
}

impl std::future::IntoFuture for ProductCollectionsGroupsUpdateBuilder {
    type Output = crate::error::Result<()>;
    type IntoFuture = std::pin::Pin<
        Box<dyn std::future::Future<Output = crate::error::Result<()>> + Send + 'static>,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct ProductCollectionsGroupsDeleteBuilder {
    client: crate::Client,
    id: Option<String>,
    group_id: Option<String>,
    idempotency_key: Option<String>,
}

impl ProductCollectionsGroupsDeleteBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn group_id(mut self, group_id: impl Into<String>) -> Self {
        self.group_id = Some(group_id.into());
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<()> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "product_collections.groups.delete",
                param: "id",
            },
        )?;
        let group_id = self.group_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "product_collections.groups.delete",
                param: "group_id",
            },
        )?;
        let path = build_path(
            "/product-collections/{id}/groups/{group_id}",
            &[("id", id.as_str()), ("group_id", group_id.as_str())],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::DELETE, &path),
            self.idempotency_key,
        );
        client.handle_empty(request).await
    }
}

impl std::future::IntoFuture for ProductCollectionsGroupsDeleteBuilder {
    type Output = crate::error::Result<()>;
    type IntoFuture = std::pin::Pin<
        Box<dyn std::future::Future<Output = crate::error::Result<()>> + Send + 'static>,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct ProductCollectionsGroupsItemsResource {
    client: crate::Client,
}

impl ProductCollectionsGroupsItemsResource {
    #[must_use = "request builders do nothing until you send or await them"]
    pub fn create(&self) -> ProductCollectionsGroupsItemsCreateBuilder {
        ProductCollectionsGroupsItemsCreateBuilder {
            client: self.client.clone(),
            id: None,
            group_id: None,
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn update(&self) -> ProductCollectionsGroupsItemsUpdateBuilder {
        ProductCollectionsGroupsItemsUpdateBuilder {
            client: self.client.clone(),
            id: None,
            group_id: None,
            item_id: None,
            body: None,
            idempotency_key: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn delete(&self) -> ProductCollectionsGroupsItemsDeleteBuilder {
        ProductCollectionsGroupsItemsDeleteBuilder {
            client: self.client.clone(),
            id: None,
            group_id: None,
            item_id: None,
            idempotency_key: None,
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct ProductCollectionsGroupsItemsCreateBuilder {
    client: crate::Client,
    id: Option<String>,
    group_id: Option<String>,
    body: Option<crate::models::ProductCollectionsGroupsItemsCreateParams>,
    idempotency_key: Option<String>,
}

impl ProductCollectionsGroupsItemsCreateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn group_id(mut self, group_id: impl Into<String>) -> Self {
        self.group_id = Some(group_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::ProductCollectionsGroupsItemsCreateParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::ItemCreateResponse> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "product_collections.groups.items.create",
                param: "id",
            },
        )?;
        let group_id = self.group_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "product_collections.groups.items.create",
                param: "group_id",
            },
        )?;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "product_collections.groups.items.create",
        })?;
        let path = build_path(
            "/product-collections/{id}/groups/{group_id}/items",
            &[("id", id.as_str()), ("group_id", group_id.as_str())],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for ProductCollectionsGroupsItemsCreateBuilder {
    type Output = crate::error::Result<crate::models::ItemCreateResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<crate::models::ItemCreateResponse>,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct ProductCollectionsGroupsItemsUpdateBuilder {
    client: crate::Client,
    id: Option<String>,
    group_id: Option<String>,
    item_id: Option<String>,
    body: Option<crate::models::ProductCollectionsGroupsItemsUpdateParams>,
    idempotency_key: Option<String>,
}

impl ProductCollectionsGroupsItemsUpdateBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn group_id(mut self, group_id: impl Into<String>) -> Self {
        self.group_id = Some(group_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn item_id(mut self, item_id: impl Into<String>) -> Self {
        self.item_id = Some(item_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::ProductCollectionsGroupsItemsUpdateParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<()> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "product_collections.groups.items.update",
                param: "id",
            },
        )?;
        let group_id = self.group_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "product_collections.groups.items.update",
                param: "group_id",
            },
        )?;
        let item_id = self.item_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "product_collections.groups.items.update",
                param: "item_id",
            },
        )?;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "product_collections.groups.items.update",
        })?;
        let path = build_path(
            "/product-collections/{id}/groups/{group_id}/items/{item_id}",
            &[
                ("id", id.as_str()),
                ("group_id", group_id.as_str()),
                ("item_id", item_id.as_str()),
            ],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::PATCH, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_empty(request).await
    }
}

impl std::future::IntoFuture for ProductCollectionsGroupsItemsUpdateBuilder {
    type Output = crate::error::Result<()>;
    type IntoFuture = std::pin::Pin<
        Box<dyn std::future::Future<Output = crate::error::Result<()>> + Send + 'static>,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct ProductCollectionsGroupsItemsDeleteBuilder {
    client: crate::Client,
    id: Option<String>,
    group_id: Option<String>,
    item_id: Option<String>,
    idempotency_key: Option<String>,
}

impl ProductCollectionsGroupsItemsDeleteBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn group_id(mut self, group_id: impl Into<String>) -> Self {
        self.group_id = Some(group_id.into());
        self
    }

    #[must_use = "setters return an updated request builder"]
    pub fn item_id(mut self, item_id: impl Into<String>) -> Self {
        self.item_id = Some(item_id.into());
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<()> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "product_collections.groups.items.delete",
                param: "id",
            },
        )?;
        let group_id = self.group_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "product_collections.groups.items.delete",
                param: "group_id",
            },
        )?;
        let item_id = self.item_id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "product_collections.groups.items.delete",
                param: "item_id",
            },
        )?;
        let path = build_path(
            "/product-collections/{id}/groups/{group_id}/items/{item_id}",
            &[
                ("id", id.as_str()),
                ("group_id", group_id.as_str()),
                ("item_id", item_id.as_str()),
            ],
        )?;
        let request = set_idempotency_key(
            client.request(reqwest::Method::DELETE, &path),
            self.idempotency_key,
        );
        client.handle_empty(request).await
    }
}

impl std::future::IntoFuture for ProductCollectionsGroupsItemsDeleteBuilder {
    type Output = crate::error::Result<()>;
    type IntoFuture = std::pin::Pin<
        Box<dyn std::future::Future<Output = crate::error::Result<()>> + Send + 'static>,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct ModerationResource {
    client: crate::Client,
}

impl ModerationResource {
    #[must_use = "request builders do nothing until you send or await them"]
    pub fn retrieve_usage(&self) -> ModerationRetrieveUsageBuilder {
        ModerationRetrieveUsageBuilder {
            client: self.client.clone(),
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn screen(&self) -> ModerationScreenBuilder {
        ModerationScreenBuilder {
            client: self.client.clone(),
            body: None,
            idempotency_key: None,
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct ModerationRetrieveUsageBuilder {
    client: crate::Client,
}

impl ModerationRetrieveUsageBuilder {
    pub async fn send(
        self,
    ) -> crate::error::Result<crate::models::ModerationRetrieveUsageResponse> {
        let client = self.client;
        let path = "/moderation/usage".to_string();
        let request = client.request(reqwest::Method::GET, &path);
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for ModerationRetrieveUsageBuilder {
    type Output = crate::error::Result<crate::models::ModerationRetrieveUsageResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<crate::models::ModerationRetrieveUsageResponse>,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct ModerationScreenBuilder {
    client: crate::Client,
    body: Option<crate::models::ModerationScreenParams>,
    idempotency_key: Option<String>,
}

impl ModerationScreenBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn body(mut self, body: crate::models::ModerationScreenParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the idempotency key of this call. Without it, each call gets a new key.
    #[must_use = "setters return an updated request builder"]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::ModerationScreenResponse> {
        let client = self.client;
        let body = self.body.ok_or(crate::error::Error::MissingBody {
            operation: "moderation.screen",
        })?;
        let path = "/moderation/screen".to_string();
        let request = set_idempotency_key(
            client.request(reqwest::Method::POST, &path).json(&body),
            self.idempotency_key,
        );
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for ModerationScreenBuilder {
    type Output = crate::error::Result<crate::models::ModerationScreenResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<crate::models::ModerationScreenResponse>,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct AppInstallationResource {
    client: crate::Client,
}

impl AppInstallationResource {
    #[must_use = "request builders do nothing until you send or await them"]
    pub fn retrieve_settings(&self) -> AppInstallationRetrieveSettingsBuilder {
        AppInstallationRetrieveSettingsBuilder {
            client: self.client.clone(),
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct AppInstallationRetrieveSettingsBuilder {
    client: crate::Client,
}

impl AppInstallationRetrieveSettingsBuilder {
    pub async fn send(
        self,
    ) -> crate::error::Result<crate::models::AppInstallationRetrieveSettingsResponse> {
        let client = self.client;
        let path = "/app-installation/settings".to_string();
        let request = client.request(reqwest::Method::GET, &path);
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for AppInstallationRetrieveSettingsBuilder {
    type Output = crate::error::Result<crate::models::AppInstallationRetrieveSettingsResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<
                        crate::models::AppInstallationRetrieveSettingsResponse,
                    >,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct AuditLogsResource {
    client: crate::Client,
}

impl AuditLogsResource {
    #[must_use = "request builders do nothing until you send or await them"]
    pub fn retrieve(&self) -> AuditLogsRetrieveBuilder {
        AuditLogsRetrieveBuilder {
            client: self.client.clone(),
            id: None,
        }
    }

    #[must_use = "request builders do nothing until you send or await them"]
    pub fn list(&self) -> AuditLogsListBuilder {
        AuditLogsListBuilder {
            client: self.client.clone(),
            query: None,
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct AuditLogsRetrieveBuilder {
    client: crate::Client,
    id: Option<String>,
}

impl AuditLogsRetrieveBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub async fn send(self) -> crate::error::Result<crate::models::AuditEntry> {
        let client = self.client;
        let id = self.id.filter(|value| !value.is_empty()).ok_or(
            crate::error::Error::MissingPathParam {
                operation: "audit_logs.retrieve",
                param: "id",
            },
        )?;
        let path = build_path("/audit-logs/{id}", &[("id", id.as_str())])?;
        let request = client.request(reqwest::Method::GET, &path);
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for AuditLogsRetrieveBuilder {
    type Output = crate::error::Result<crate::models::AuditEntry>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::AuditEntry>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct AuditLogsListBuilder {
    client: crate::Client,
    query: Option<serde_json::Value>,
}

impl AuditLogsListBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(
        self,
    ) -> crate::error::Result<crate::models::ItemsCursorPagination<crate::models::AuditEntry>> {
        let client = self.client;
        let query = crate::query::params(self.query)?;
        let path = "/audit-logs".to_string();
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        let mut page = client
            .handle_response::<crate::models::ItemsCursorPagination<crate::models::AuditEntry>>(
                request,
            )
            .await?;
        page.set_pagination_context(crate::pagination::PaginationContext::new(
            client.clone(),
            reqwest::Method::GET,
            path,
            query,
        ));
        Ok(page)
    }
}

impl std::future::IntoFuture for AuditLogsListBuilder {
    type Output =
        crate::error::Result<crate::models::ItemsCursorPagination<crate::models::AuditEntry>>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<
                        crate::models::ItemsCursorPagination<crate::models::AuditEntry>,
                    >,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct SecurityHistoryResource {
    client: crate::Client,
}

impl SecurityHistoryResource {
    #[must_use = "request builders do nothing until you send or await them"]
    pub fn list(&self) -> SecurityHistoryListBuilder {
        SecurityHistoryListBuilder {
            client: self.client.clone(),
            query: None,
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct SecurityHistoryListBuilder {
    client: crate::Client,
    query: Option<serde_json::Value>,
}

impl SecurityHistoryListBuilder {
    #[must_use = "setters return an updated request builder"]
    pub fn query(mut self, query: serde_json::Value) -> Self {
        self.query = Some(query);
        self
    }

    pub async fn send(
        self,
    ) -> crate::error::Result<crate::models::ItemsCursorPagination<crate::models::AuditEntry>> {
        let client = self.client;
        let query = crate::query::params(self.query)?;
        let path = "/security-history".to_string();
        let request = client.request(reqwest::Method::GET, &path).query(&query);
        let mut page = client
            .handle_response::<crate::models::ItemsCursorPagination<crate::models::AuditEntry>>(
                request,
            )
            .await?;
        page.set_pagination_context(crate::pagination::PaginationContext::new(
            client.clone(),
            reqwest::Method::GET,
            path,
            query,
        ));
        Ok(page)
    }
}

impl std::future::IntoFuture for SecurityHistoryListBuilder {
    type Output =
        crate::error::Result<crate::models::ItemsCursorPagination<crate::models::AuditEntry>>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::error::Result<
                        crate::models::ItemsCursorPagination<crate::models::AuditEntry>,
                    >,
                > + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

#[derive(Clone, Debug)]
pub struct MeResource {
    client: crate::Client,
}

impl MeResource {
    #[must_use = "request builders do nothing until you send or await them"]
    pub fn retrieve(&self) -> MeRetrieveBuilder {
        MeRetrieveBuilder {
            client: self.client.clone(),
        }
    }
}

#[must_use = "request builders do nothing until you send or await them"]
#[derive(Clone, Debug)]
pub struct MeRetrieveBuilder {
    client: crate::Client,
}

impl MeRetrieveBuilder {
    pub async fn send(self) -> crate::error::Result<crate::models::MeResponse> {
        let client = self.client;
        let path = "/me".to_string();
        let request = client.request(reqwest::Method::GET, &path);
        client.handle_response(request).await
    }
}

impl std::future::IntoFuture for MeRetrieveBuilder {
    type Output = crate::error::Result<crate::models::MeResponse>;
    type IntoFuture = std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::error::Result<crate::models::MeResponse>>
                + Send
                + 'static,
        >,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

impl WebhooksResource {
    /// Returns the event of a webhook without a check of its signature. Anyone can send such a webhook.
    pub fn unsafe_unwrap(
        &self,
        payload: impl AsRef<[u8]>,
    ) -> crate::error::Result<crate::models::WebhookEvent> {
        Ok(serde_json::from_slice(payload.as_ref())?)
    }
}

impl WebhooksResource {
    /// Checks that a webhook has a valid signature and a timestamp within 5 minutes of the current time,
    /// and returns its event.
    ///
    /// - `payload`: the body of the request, exactly as it arrived.
    /// - `headers`: the headers of the request, for example a `&HeaderMap`.
    /// - `key`: the webhook key. With `None`, the `DODO_PAYMENTS_WEBHOOK_KEY` environment variable has it.
    ///
    /// # Errors
    ///
    /// [`Error::Webhook`](crate::Error::Webhook) if the webhook is not valid,
    /// [`Error::Config`](crate::Error::Config) if the key is not valid, and
    /// [`Error::Json`](crate::Error::Json) if the payload does not fit the model of its event.
    pub fn unwrap<N: AsRef<str>, V: AsRef<[u8]>>(
        &self,
        payload: impl AsRef<[u8]>,
        headers: impl IntoIterator<Item = (N, V)>,
        key: Option<&str>,
    ) -> crate::error::Result<crate::models::WebhookEvent> {
        let payload = payload.as_ref();
        crate::webhooks::verify(payload, headers, key)?;
        Ok(serde_json::from_slice(payload)?)
    }
}

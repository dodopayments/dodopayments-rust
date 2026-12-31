use dodopayments::{Client, ClientConfig};

fn make_client() -> Option<Client> {
    let base_url = std::env::var("TEST_API_BASE_URL").ok()?;
    Client::new(ClientConfig::new(base_url).with_api_key("My API Key")).ok()
}

#[tokio::test]
async fn checkout_sessions_create() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client
        .checkout_sessions()
        .create()
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn checkout_sessions_retrieve() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client.checkout_sessions().retrieve().id(id).await;
}

#[tokio::test]
async fn checkout_sessions_expire() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client.checkout_sessions().expire().id(id).await;
}

#[tokio::test]
async fn checkout_sessions_preview() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client
        .checkout_sessions()
        .preview()
        .body(Default::default())
        .query(serde_json::json!({}))
        .await;
}

#[tokio::test]
async fn payments_create() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client.payments().create().body(Default::default()).await;
}

#[tokio::test]
async fn payments_retrieve() {
    let Some(client) = make_client() else {
        return;
    };
    let payment_id = "payment_id";
    let _ = client.payments().retrieve().payment_id(payment_id).await;
}

#[tokio::test]
async fn payments_list() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client.payments().list().query(serde_json::json!({})).await;
}

#[tokio::test]
async fn payments_cancel() {
    let Some(client) = make_client() else {
        return;
    };
    let payment_id = "payment_id";
    let _ = client.payments().cancel().payment_id(payment_id).await;
}

#[tokio::test]
async fn payments_retrieve_line_items() {
    let Some(client) = make_client() else {
        return;
    };
    let payment_id = "payment_id";
    let _ = client
        .payments()
        .retrieve_line_items()
        .payment_id(payment_id)
        .query(serde_json::json!({}))
        .await;
}

#[tokio::test]
async fn payments_retrieve_retry_state() {
    let Some(client) = make_client() else {
        return;
    };
    let payment_id = "payment_id";
    let _ = client
        .payments()
        .retrieve_retry_state()
        .payment_id(payment_id)
        .await;
}

#[tokio::test]
async fn payments_retry() {
    let Some(client) = make_client() else {
        return;
    };
    let payment_id = "payment_id";
    let _ = client.payments().retry().payment_id(payment_id).await;
}

#[tokio::test]
async fn subscriptions_create() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client
        .subscriptions()
        .create()
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn subscriptions_retrieve() {
    let Some(client) = make_client() else {
        return;
    };
    let subscription_id = "subscription_id";
    let _ = client
        .subscriptions()
        .retrieve()
        .subscription_id(subscription_id)
        .query(serde_json::json!({}))
        .await;
}

#[tokio::test]
async fn subscriptions_update() {
    let Some(client) = make_client() else {
        return;
    };
    let subscription_id = "subscription_id";
    let _ = client
        .subscriptions()
        .update()
        .subscription_id(subscription_id)
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn subscriptions_list() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client
        .subscriptions()
        .list()
        .query(serde_json::json!({}))
        .await;
}

#[tokio::test]
async fn subscriptions_cancel_change_plan() {
    let Some(client) = make_client() else {
        return;
    };
    let subscription_id = "subscription_id";
    let _ = client
        .subscriptions()
        .cancel_change_plan()
        .subscription_id(subscription_id)
        .await;
}

#[tokio::test]
async fn subscriptions_change_plan() {
    let Some(client) = make_client() else {
        return;
    };
    let subscription_id = "subscription_id";
    let _ = client
        .subscriptions()
        .change_plan()
        .subscription_id(subscription_id)
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn subscriptions_charge() {
    let Some(client) = make_client() else {
        return;
    };
    let subscription_id = "subscription_id";
    let _ = client
        .subscriptions()
        .charge()
        .subscription_id(subscription_id)
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn subscriptions_preview_change_plan() {
    let Some(client) = make_client() else {
        return;
    };
    let subscription_id = "subscription_id";
    let _ = client
        .subscriptions()
        .preview_change_plan()
        .subscription_id(subscription_id)
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn subscriptions_retrieve_credit_usage() {
    let Some(client) = make_client() else {
        return;
    };
    let subscription_id = "subscription_id";
    let _ = client
        .subscriptions()
        .retrieve_credit_usage()
        .subscription_id(subscription_id)
        .await;
}

#[tokio::test]
async fn subscriptions_retrieve_upcoming_invoice() {
    let Some(client) = make_client() else {
        return;
    };
    let subscription_id = "subscription_id";
    let _ = client
        .subscriptions()
        .retrieve_upcoming_invoice()
        .subscription_id(subscription_id)
        .await;
}

#[tokio::test]
async fn subscriptions_retrieve_usage_history() {
    let Some(client) = make_client() else {
        return;
    };
    let subscription_id = "subscription_id";
    let _ = client
        .subscriptions()
        .retrieve_usage_history()
        .subscription_id(subscription_id)
        .query(serde_json::json!({}))
        .await;
}

#[tokio::test]
async fn subscriptions_start_trial() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client
        .subscriptions()
        .start_trial()
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn subscriptions_update_payment_method() {
    let Some(client) = make_client() else {
        return;
    };
    let subscription_id = "subscription_id";
    let _ = client
        .subscriptions()
        .update_payment_method()
        .subscription_id(subscription_id)
        .body(serde_json::json!({}))
        .await;
}

#[tokio::test]
async fn invoices_create() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client.invoices().create().body(Default::default()).await;
}

#[tokio::test]
async fn invoices_retrieve() {
    let Some(client) = make_client() else {
        return;
    };
    let invoice_id = "invoice_id";
    let _ = client.invoices().retrieve().invoice_id(invoice_id).await;
}

#[tokio::test]
async fn invoices_update() {
    let Some(client) = make_client() else {
        return;
    };
    let invoice_id = "invoice_id";
    let _ = client
        .invoices()
        .update()
        .invoice_id(invoice_id)
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn invoices_list() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client.invoices().list().query(serde_json::json!({})).await;
}

#[tokio::test]
async fn invoices_delete() {
    let Some(client) = make_client() else {
        return;
    };
    let invoice_id = "invoice_id";
    let _ = client.invoices().delete().invoice_id(invoice_id).await;
}

#[tokio::test]
async fn invoices_add_note() {
    let Some(client) = make_client() else {
        return;
    };
    let invoice_id = "invoice_id";
    let _ = client
        .invoices()
        .add_note()
        .invoice_id(invoice_id)
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn invoices_create_hosted_link() {
    let Some(client) = make_client() else {
        return;
    };
    let invoice_id = "invoice_id";
    let _ = client
        .invoices()
        .create_hosted_link()
        .invoice_id(invoice_id)
        .await;
}

#[tokio::test]
async fn invoices_duplicate() {
    let Some(client) = make_client() else {
        return;
    };
    let invoice_id = "invoice_id";
    let _ = client.invoices().duplicate().invoice_id(invoice_id).await;
}

#[tokio::test]
async fn invoices_finalize() {
    let Some(client) = make_client() else {
        return;
    };
    let invoice_id = "invoice_id";
    let _ = client
        .invoices()
        .finalize()
        .invoice_id(invoice_id)
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn invoices_list_events() {
    let Some(client) = make_client() else {
        return;
    };
    let invoice_id = "invoice_id";
    let _ = client.invoices().list_events().invoice_id(invoice_id).await;
}

#[tokio::test]
async fn invoices_mark_uncollectable() {
    let Some(client) = make_client() else {
        return;
    };
    let invoice_id = "invoice_id";
    let _ = client
        .invoices()
        .mark_uncollectable()
        .invoice_id(invoice_id)
        .await;
}

#[tokio::test]
async fn invoices_preview() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client
        .invoices()
        .preview()
        .body(Default::default())
        .query(serde_json::json!({}))
        .await;
}

#[tokio::test]
async fn invoices_preview_existing() {
    let Some(client) = make_client() else {
        return;
    };
    let invoice_id = "invoice_id";
    let _ = client
        .invoices()
        .preview_existing()
        .invoice_id(invoice_id)
        .query(serde_json::json!({}))
        .await;
}

#[tokio::test]
async fn invoices_retry() {
    let Some(client) = make_client() else {
        return;
    };
    let invoice_id = "invoice_id";
    let _ = client.invoices().retry().invoice_id(invoice_id).await;
}

#[tokio::test]
async fn invoices_send() {
    let Some(client) = make_client() else {
        return;
    };
    let invoice_id = "invoice_id";
    let _ = client.invoices().send().invoice_id(invoice_id).await;
}

#[tokio::test]
async fn invoices_update_dunning() {
    let Some(client) = make_client() else {
        return;
    };
    let invoice_id = "invoice_id";
    let _ = client
        .invoices()
        .update_dunning()
        .invoice_id(invoice_id)
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn invoices_void() {
    let Some(client) = make_client() else {
        return;
    };
    let invoice_id = "invoice_id";
    let _ = client.invoices().void().invoice_id(invoice_id).await;
}

#[tokio::test]
async fn invoices_payments_retrieve() {
    let Some(client) = make_client() else {
        return;
    };
    let payment_id = "payment_id";
    let _ = client
        .invoices()
        .payments()
        .retrieve()
        .payment_id(payment_id)
        .query(serde_json::json!({}))
        .await;
}

#[tokio::test]
async fn invoices_payments_retrieve_payout() {
    let Some(client) = make_client() else {
        return;
    };
    let payout_id = "payout_id";
    let _ = client
        .invoices()
        .payments()
        .retrieve_payout()
        .payout_id(payout_id)
        .query(serde_json::json!({}))
        .await;
}

#[tokio::test]
async fn invoices_payments_retrieve_refund() {
    let Some(client) = make_client() else {
        return;
    };
    let refund_id = "refund_id";
    let _ = client
        .invoices()
        .payments()
        .retrieve_refund()
        .refund_id(refund_id)
        .query(serde_json::json!({}))
        .await;
}

#[tokio::test]
async fn licenses_activate() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client.licenses().activate().body(Default::default()).await;
}

#[tokio::test]
async fn licenses_deactivate() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client
        .licenses()
        .deactivate()
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn licenses_validate() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client.licenses().validate().body(Default::default()).await;
}

#[tokio::test]
async fn license_keys_create() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client
        .license_keys()
        .create()
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn license_keys_retrieve() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client.license_keys().retrieve().id(id).await;
}

#[tokio::test]
async fn license_keys_update() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client
        .license_keys()
        .update()
        .id(id)
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn license_keys_list() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client
        .license_keys()
        .list()
        .query(serde_json::json!({}))
        .await;
}

#[tokio::test]
async fn license_key_instances_retrieve() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client.license_key_instances().retrieve().id(id).await;
}

#[tokio::test]
async fn license_key_instances_update() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client
        .license_key_instances()
        .update()
        .id(id)
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn license_key_instances_list() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client
        .license_key_instances()
        .list()
        .query(serde_json::json!({}))
        .await;
}

#[tokio::test]
async fn customers_create() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client.customers().create().body(Default::default()).await;
}

#[tokio::test]
async fn customers_retrieve() {
    let Some(client) = make_client() else {
        return;
    };
    let customer_id = "customer_id";
    let _ = client.customers().retrieve().customer_id(customer_id).await;
}

#[tokio::test]
async fn customers_update() {
    let Some(client) = make_client() else {
        return;
    };
    let customer_id = "customer_id";
    let _ = client
        .customers()
        .update()
        .customer_id(customer_id)
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn customers_list() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client.customers().list().query(serde_json::json!({})).await;
}

#[tokio::test]
async fn customers_delete_payment_method() {
    let Some(client) = make_client() else {
        return;
    };
    let customer_id = "customer_id";
    let payment_method_id = "payment_method_id";
    let _ = client
        .customers()
        .delete_payment_method()
        .customer_id(customer_id)
        .payment_method_id(payment_method_id)
        .await;
}

#[tokio::test]
async fn customers_list_credit_entitlements() {
    let Some(client) = make_client() else {
        return;
    };
    let customer_id = "customer_id";
    let _ = client
        .customers()
        .list_credit_entitlements()
        .customer_id(customer_id)
        .await;
}

#[tokio::test]
async fn customers_list_entitlement_grants() {
    let Some(client) = make_client() else {
        return;
    };
    let customer_id = "customer_id";
    let _ = client
        .customers()
        .list_entitlement_grants()
        .customer_id(customer_id)
        .query(serde_json::json!({}))
        .await;
}

#[tokio::test]
async fn customers_list_entitlements() {
    let Some(client) = make_client() else {
        return;
    };
    let customer_id = "customer_id";
    let _ = client
        .customers()
        .list_entitlements()
        .customer_id(customer_id)
        .await;
}

#[tokio::test]
async fn customers_retrieve_payment_methods() {
    let Some(client) = make_client() else {
        return;
    };
    let customer_id = "customer_id";
    let _ = client
        .customers()
        .retrieve_payment_methods()
        .customer_id(customer_id)
        .query(serde_json::json!({}))
        .await;
}

#[tokio::test]
async fn customers_customer_portal_create() {
    let Some(client) = make_client() else {
        return;
    };
    let customer_id = "customer_id";
    let _ = client
        .customers()
        .customer_portal()
        .create()
        .customer_id(customer_id)
        .query(serde_json::json!({}))
        .await;
}

#[tokio::test]
async fn customers_wallets_list() {
    let Some(client) = make_client() else {
        return;
    };
    let customer_id = "customer_id";
    let _ = client
        .customers()
        .wallets()
        .list()
        .customer_id(customer_id)
        .await;
}

#[tokio::test]
async fn customers_wallets_ledger_entries_create() {
    let Some(client) = make_client() else {
        return;
    };
    let customer_id = "customer_id";
    let _ = client
        .customers()
        .wallets()
        .ledger_entries()
        .create()
        .customer_id(customer_id)
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn customers_wallets_ledger_entries_list() {
    let Some(client) = make_client() else {
        return;
    };
    let customer_id = "customer_id";
    let _ = client
        .customers()
        .wallets()
        .ledger_entries()
        .list()
        .customer_id(customer_id)
        .query(serde_json::json!({}))
        .await;
}

#[tokio::test]
async fn customers_emails_list() {
    let Some(client) = make_client() else {
        return;
    };
    let customer_id = "customer_id";
    let _ = client
        .customers()
        .emails()
        .list()
        .customer_id(customer_id)
        .query(serde_json::json!({}))
        .await;
}

#[tokio::test]
async fn customers_emails_retrieve_body() {
    let Some(client) = make_client() else {
        return;
    };
    let customer_id = "customer_id";
    let email_log_id = "email_log_id";
    let _ = client
        .customers()
        .emails()
        .retrieve_body()
        .customer_id(customer_id)
        .email_log_id(email_log_id)
        .await;
}

#[tokio::test]
async fn blocklist_customers_create() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client
        .blocklist()
        .customers()
        .create()
        .body(serde_json::json!({}))
        .await;
}

#[tokio::test]
async fn blocklist_customers_retrieve() {
    let Some(client) = make_client() else {
        return;
    };
    let entry_id = "entry_id";
    let _ = client
        .blocklist()
        .customers()
        .retrieve()
        .entry_id(entry_id)
        .await;
}

#[tokio::test]
async fn blocklist_customers_list() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client
        .blocklist()
        .customers()
        .list()
        .query(serde_json::json!({}))
        .await;
}

#[tokio::test]
async fn blocklist_customers_delete() {
    let Some(client) = make_client() else {
        return;
    };
    let entry_id = "entry_id";
    let _ = client
        .blocklist()
        .customers()
        .delete()
        .entry_id(entry_id)
        .await;
}

#[tokio::test]
async fn blocklist_customers_notes_create() {
    let Some(client) = make_client() else {
        return;
    };
    let entry_id = "entry_id";
    let _ = client
        .blocklist()
        .customers()
        .notes()
        .create()
        .entry_id(entry_id)
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn blocklist_customers_notes_update() {
    let Some(client) = make_client() else {
        return;
    };
    let entry_id = "entry_id";
    let note_id = "note_id";
    let _ = client
        .blocklist()
        .customers()
        .notes()
        .update()
        .entry_id(entry_id)
        .note_id(note_id)
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn refunds_create() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client.refunds().create().body(Default::default()).await;
}

#[tokio::test]
async fn refunds_retrieve() {
    let Some(client) = make_client() else {
        return;
    };
    let refund_id = "refund_id";
    let _ = client.refunds().retrieve().refund_id(refund_id).await;
}

#[tokio::test]
async fn refunds_list() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client.refunds().list().query(serde_json::json!({})).await;
}

#[tokio::test]
async fn disputes_retrieve() {
    let Some(client) = make_client() else {
        return;
    };
    let dispute_id = "dispute_id";
    let _ = client.disputes().retrieve().dispute_id(dispute_id).await;
}

#[tokio::test]
async fn disputes_list() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client.disputes().list().query(serde_json::json!({})).await;
}

#[tokio::test]
async fn disputes_accept() {
    let Some(client) = make_client() else {
        return;
    };
    let dispute_id = "dispute_id";
    let _ = client.disputes().accept().dispute_id(dispute_id).await;
}

#[tokio::test]
async fn disputes_challenge() {
    let Some(client) = make_client() else {
        return;
    };
    let dispute_id = "dispute_id";
    let _ = client
        .disputes()
        .challenge()
        .dispute_id(dispute_id)
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn disputes_evidences_retrieve() {
    let Some(client) = make_client() else {
        return;
    };
    let dispute_id = "dispute_id";
    let evidence_id = "evidence_id";
    let _ = client
        .disputes()
        .evidences()
        .retrieve()
        .dispute_id(dispute_id)
        .evidence_id(evidence_id)
        .await;
}

#[tokio::test]
async fn disputes_evidences_list() {
    let Some(client) = make_client() else {
        return;
    };
    let dispute_id = "dispute_id";
    let _ = client
        .disputes()
        .evidences()
        .list()
        .dispute_id(dispute_id)
        .query(serde_json::json!({}))
        .await;
}

#[tokio::test]
async fn disputes_evidence_files_create() {
    let Some(client) = make_client() else {
        return;
    };
    let dispute_id = "dispute_id";
    let _ = client
        .disputes()
        .evidence_files()
        .create()
        .dispute_id(dispute_id)
        .await;
}

#[tokio::test]
async fn payouts_list() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client.payouts().list().query(serde_json::json!({})).await;
}

#[tokio::test]
async fn payouts_breakup_retrieve() {
    let Some(client) = make_client() else {
        return;
    };
    let payout_id = "payout_id";
    let _ = client
        .payouts()
        .breakup()
        .retrieve()
        .payout_id(payout_id)
        .await;
}

#[tokio::test]
async fn payouts_breakup_details_list() {
    let Some(client) = make_client() else {
        return;
    };
    let payout_id = "payout_id";
    let _ = client
        .payouts()
        .breakup()
        .details()
        .list()
        .payout_id(payout_id)
        .query(serde_json::json!({}))
        .await;
}

#[tokio::test]
async fn payouts_breakup_details_download_csv() {
    let Some(client) = make_client() else {
        return;
    };
    let payout_id = "payout_id";
    let _ = client
        .payouts()
        .breakup()
        .details()
        .download_csv()
        .payout_id(payout_id)
        .await;
}

#[tokio::test]
async fn payouts_breakup_details_download_xlsx() {
    let Some(client) = make_client() else {
        return;
    };
    let payout_id = "payout_id";
    let _ = client
        .payouts()
        .breakup()
        .details()
        .download_xlsx()
        .payout_id(payout_id)
        .await;
}

#[tokio::test]
async fn products_create() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client.products().create().body(Default::default()).await;
}

#[tokio::test]
async fn products_retrieve() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client
        .products()
        .retrieve()
        .id(id)
        .query(serde_json::json!({}))
        .await;
}

#[tokio::test]
async fn products_update() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client
        .products()
        .update()
        .id(id)
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn products_list() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client.products().list().query(serde_json::json!({})).await;
}

#[tokio::test]
async fn products_archive() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client.products().archive().id(id).await;
}

#[tokio::test]
async fn products_unarchive() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client.products().unarchive().id(id).await;
}

#[tokio::test]
async fn products_update_files() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client
        .products()
        .update_files()
        .id(id)
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn products_translations_update() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let locale = "locale";
    let _ = client
        .products()
        .translations()
        .update()
        .id(id)
        .locale(locale)
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn products_translations_list() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client
        .products()
        .translations()
        .list()
        .id(id)
        .query(serde_json::json!({}))
        .await;
}

#[tokio::test]
async fn products_translations_delete() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let locale = "locale";
    let _ = client
        .products()
        .translations()
        .delete()
        .id(id)
        .locale(locale)
        .await;
}

#[tokio::test]
async fn products_images_update() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client
        .products()
        .images()
        .update()
        .id(id)
        .query(serde_json::json!({}))
        .await;
}

#[tokio::test]
async fn products_short_links_create() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client
        .products()
        .short_links()
        .create()
        .id(id)
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn products_short_links_list() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client
        .products()
        .short_links()
        .list()
        .query(serde_json::json!({}))
        .await;
}

#[tokio::test]
async fn products_localized_prices_create() {
    let Some(client) = make_client() else {
        return;
    };
    let product_id = "product_id";
    let _ = client
        .products()
        .localized_prices()
        .create()
        .product_id(product_id)
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn products_localized_prices_retrieve() {
    let Some(client) = make_client() else {
        return;
    };
    let product_id = "product_id";
    let id = "id";
    let _ = client
        .products()
        .localized_prices()
        .retrieve()
        .product_id(product_id)
        .id(id)
        .await;
}

#[tokio::test]
async fn products_localized_prices_update() {
    let Some(client) = make_client() else {
        return;
    };
    let product_id = "product_id";
    let id = "id";
    let _ = client
        .products()
        .localized_prices()
        .update()
        .product_id(product_id)
        .id(id)
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn products_localized_prices_list() {
    let Some(client) = make_client() else {
        return;
    };
    let product_id = "product_id";
    let _ = client
        .products()
        .localized_prices()
        .list()
        .product_id(product_id)
        .await;
}

#[tokio::test]
async fn products_localized_prices_archive() {
    let Some(client) = make_client() else {
        return;
    };
    let product_id = "product_id";
    let id = "id";
    let _ = client
        .products()
        .localized_prices()
        .archive()
        .product_id(product_id)
        .id(id)
        .await;
}

#[tokio::test]
async fn misc_list_locales() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client.misc().list_locales().await;
}

#[tokio::test]
async fn misc_list_supported_countries() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client.misc().list_supported_countries().await;
}

#[tokio::test]
async fn discounts_create() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client.discounts().create().body(Default::default()).await;
}

#[tokio::test]
async fn discounts_retrieve() {
    let Some(client) = make_client() else {
        return;
    };
    let discount_id = "discount_id";
    let _ = client.discounts().retrieve().discount_id(discount_id).await;
}

#[tokio::test]
async fn discounts_update() {
    let Some(client) = make_client() else {
        return;
    };
    let discount_id = "discount_id";
    let _ = client
        .discounts()
        .update()
        .discount_id(discount_id)
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn discounts_list() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client.discounts().list().query(serde_json::json!({})).await;
}

#[tokio::test]
async fn discounts_delete() {
    let Some(client) = make_client() else {
        return;
    };
    let discount_id = "discount_id";
    let _ = client.discounts().delete().discount_id(discount_id).await;
}

#[tokio::test]
async fn discounts_retrieve_by_code() {
    let Some(client) = make_client() else {
        return;
    };
    let code = "code";
    let _ = client.discounts().retrieve_by_code().code(code).await;
}

#[tokio::test]
async fn discounts_retrieve_reservations() {
    let Some(client) = make_client() else {
        return;
    };
    let discount_id = "discount_id";
    let _ = client
        .discounts()
        .retrieve_reservations()
        .discount_id(discount_id)
        .await;
}

#[tokio::test]
async fn upsell_funnels_create() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client
        .upsell_funnels()
        .create()
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn upsell_funnels_retrieve() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client.upsell_funnels().retrieve().id(id).await;
}

#[tokio::test]
async fn upsell_funnels_update() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client
        .upsell_funnels()
        .update()
        .id(id)
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn upsell_funnels_list() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client
        .upsell_funnels()
        .list()
        .query(serde_json::json!({}))
        .await;
}

#[tokio::test]
async fn upsell_funnels_archive() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client.upsell_funnels().archive().id(id).await;
}

#[tokio::test]
async fn upsell_funnels_publish() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client.upsell_funnels().publish().id(id).await;
}

#[tokio::test]
async fn upsell_funnels_restore() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client.upsell_funnels().restore().id(id).await;
}

#[tokio::test]
async fn upsell_funnels_retrieve_product_options() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client
        .upsell_funnels()
        .retrieve_product_options()
        .query(serde_json::json!({}))
        .await;
}

#[tokio::test]
async fn upsell_funnels_retrieve_report() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client
        .upsell_funnels()
        .retrieve_report()
        .id(id)
        .query(serde_json::json!({}))
        .await;
}

#[tokio::test]
async fn upsell_funnels_unpublish() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client.upsell_funnels().unpublish().id(id).await;
}

#[tokio::test]
async fn upsell_funnels_update_draft() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client
        .upsell_funnels()
        .update_draft()
        .id(id)
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn upsell_journeys_retrieve() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client.upsell_journeys().retrieve().id(id).await;
}

#[tokio::test]
async fn addons_create() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client.addons().create().body(Default::default()).await;
}

#[tokio::test]
async fn addons_retrieve() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client
        .addons()
        .retrieve()
        .id(id)
        .query(serde_json::json!({}))
        .await;
}

#[tokio::test]
async fn addons_update() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client
        .addons()
        .update()
        .id(id)
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn addons_list() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client.addons().list().query(serde_json::json!({})).await;
}

#[tokio::test]
async fn addons_delete() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client.addons().delete().id(id).await;
}

#[tokio::test]
async fn addons_unarchive() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client.addons().unarchive().id(id).await;
}

#[tokio::test]
async fn addons_update_images() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client.addons().update_images().id(id).await;
}

#[tokio::test]
async fn addons_translations_update() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let locale = "locale";
    let _ = client
        .addons()
        .translations()
        .update()
        .id(id)
        .locale(locale)
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn addons_translations_list() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client
        .addons()
        .translations()
        .list()
        .id(id)
        .query(serde_json::json!({}))
        .await;
}

#[tokio::test]
async fn addons_translations_delete() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let locale = "locale";
    let _ = client
        .addons()
        .translations()
        .delete()
        .id(id)
        .locale(locale)
        .await;
}

#[tokio::test]
async fn brands_create() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client.brands().create().body(Default::default()).await;
}

#[tokio::test]
async fn brands_retrieve() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client.brands().retrieve().id(id).await;
}

#[tokio::test]
async fn brands_update() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client
        .brands()
        .update()
        .id(id)
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn brands_list() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client.brands().list().query(serde_json::json!({})).await;
}

#[tokio::test]
async fn brands_archive() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client
        .brands()
        .archive()
        .id(id)
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn brands_update_images() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client.brands().update_images().id(id).await;
}

#[tokio::test]
async fn brands_policies_retrieve() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client.brands().policies().retrieve().id(id).await;
}

#[tokio::test]
async fn brands_policies_update() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client
        .brands()
        .policies()
        .update()
        .id(id)
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn webhooks_create() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client.webhooks().create().body(Default::default()).await;
}

#[tokio::test]
async fn webhooks_retrieve() {
    let Some(client) = make_client() else {
        return;
    };
    let webhook_id = "webhook_id";
    let _ = client.webhooks().retrieve().webhook_id(webhook_id).await;
}

#[tokio::test]
async fn webhooks_update() {
    let Some(client) = make_client() else {
        return;
    };
    let webhook_id = "webhook_id";
    let _ = client
        .webhooks()
        .update()
        .webhook_id(webhook_id)
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn webhooks_list() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client.webhooks().list().query(serde_json::json!({})).await;
}

#[tokio::test]
async fn webhooks_delete() {
    let Some(client) = make_client() else {
        return;
    };
    let webhook_id = "webhook_id";
    let _ = client.webhooks().delete().webhook_id(webhook_id).await;
}

#[tokio::test]
async fn webhooks_retrieve_secret() {
    let Some(client) = make_client() else {
        return;
    };
    let webhook_id = "webhook_id";
    let _ = client
        .webhooks()
        .retrieve_secret()
        .webhook_id(webhook_id)
        .await;
}

#[tokio::test]
async fn webhooks_headers_retrieve() {
    let Some(client) = make_client() else {
        return;
    };
    let webhook_id = "webhook_id";
    let _ = client
        .webhooks()
        .headers()
        .retrieve()
        .webhook_id(webhook_id)
        .await;
}

#[tokio::test]
async fn webhooks_headers_update() {
    let Some(client) = make_client() else {
        return;
    };
    let webhook_id = "webhook_id";
    let _ = client
        .webhooks()
        .headers()
        .update()
        .webhook_id(webhook_id)
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn usage_events_retrieve() {
    let Some(client) = make_client() else {
        return;
    };
    let event_id = "event_id";
    let _ = client.usage_events().retrieve().event_id(event_id).await;
}

#[tokio::test]
async fn usage_events_list() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client
        .usage_events()
        .list()
        .query(serde_json::json!({}))
        .await;
}

#[tokio::test]
async fn usage_events_ingest() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client
        .usage_events()
        .ingest()
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn meters_create() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client.meters().create().body(Default::default()).await;
}

#[tokio::test]
async fn meters_retrieve() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client
        .meters()
        .retrieve()
        .id(id)
        .query(serde_json::json!({}))
        .await;
}

#[tokio::test]
async fn meters_update() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client
        .meters()
        .update()
        .id(id)
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn meters_list() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client.meters().list().query(serde_json::json!({})).await;
}

#[tokio::test]
async fn meters_archive() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client.meters().archive().id(id).await;
}

#[tokio::test]
async fn meters_unarchive() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client.meters().unarchive().id(id).await;
}

#[tokio::test]
async fn meters_translations_update() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let locale = "locale";
    let _ = client
        .meters()
        .translations()
        .update()
        .id(id)
        .locale(locale)
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn meters_translations_list() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client
        .meters()
        .translations()
        .list()
        .id(id)
        .query(serde_json::json!({}))
        .await;
}

#[tokio::test]
async fn meters_translations_delete() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let locale = "locale";
    let _ = client
        .meters()
        .translations()
        .delete()
        .id(id)
        .locale(locale)
        .await;
}

#[tokio::test]
async fn balances_retrieve_ledger() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client
        .balances()
        .retrieve_ledger()
        .query(serde_json::json!({}))
        .await;
}

#[tokio::test]
async fn credit_entitlements_create() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client
        .credit_entitlements()
        .create()
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn credit_entitlements_retrieve() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client
        .credit_entitlements()
        .retrieve()
        .id(id)
        .query(serde_json::json!({}))
        .await;
}

#[tokio::test]
async fn credit_entitlements_update() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client
        .credit_entitlements()
        .update()
        .id(id)
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn credit_entitlements_list() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client
        .credit_entitlements()
        .list()
        .query(serde_json::json!({}))
        .await;
}

#[tokio::test]
async fn credit_entitlements_delete() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client.credit_entitlements().delete().id(id).await;
}

#[tokio::test]
async fn credit_entitlements_undelete() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client.credit_entitlements().undelete().id(id).await;
}

#[tokio::test]
async fn credit_entitlements_translations_update() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let locale = "locale";
    let _ = client
        .credit_entitlements()
        .translations()
        .update()
        .id(id)
        .locale(locale)
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn credit_entitlements_translations_list() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client
        .credit_entitlements()
        .translations()
        .list()
        .id(id)
        .query(serde_json::json!({}))
        .await;
}

#[tokio::test]
async fn credit_entitlements_translations_delete() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let locale = "locale";
    let _ = client
        .credit_entitlements()
        .translations()
        .delete()
        .id(id)
        .locale(locale)
        .await;
}

#[tokio::test]
async fn credit_entitlements_balances_retrieve() {
    let Some(client) = make_client() else {
        return;
    };
    let credit_entitlement_id = "credit_entitlement_id";
    let customer_id = "customer_id";
    let _ = client
        .credit_entitlements()
        .balances()
        .retrieve()
        .credit_entitlement_id(credit_entitlement_id)
        .customer_id(customer_id)
        .await;
}

#[tokio::test]
async fn credit_entitlements_balances_list() {
    let Some(client) = make_client() else {
        return;
    };
    let credit_entitlement_id = "credit_entitlement_id";
    let _ = client
        .credit_entitlements()
        .balances()
        .list()
        .credit_entitlement_id(credit_entitlement_id)
        .query(serde_json::json!({}))
        .await;
}

#[tokio::test]
async fn credit_entitlements_balances_create_ledger_entry() {
    let Some(client) = make_client() else {
        return;
    };
    let credit_entitlement_id = "credit_entitlement_id";
    let customer_id = "customer_id";
    let _ = client
        .credit_entitlements()
        .balances()
        .create_ledger_entry()
        .credit_entitlement_id(credit_entitlement_id)
        .customer_id(customer_id)
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn credit_entitlements_balances_list_grants() {
    let Some(client) = make_client() else {
        return;
    };
    let credit_entitlement_id = "credit_entitlement_id";
    let customer_id = "customer_id";
    let _ = client
        .credit_entitlements()
        .balances()
        .list_grants()
        .credit_entitlement_id(credit_entitlement_id)
        .customer_id(customer_id)
        .query(serde_json::json!({}))
        .await;
}

#[tokio::test]
async fn credit_entitlements_balances_list_ledger() {
    let Some(client) = make_client() else {
        return;
    };
    let credit_entitlement_id = "credit_entitlement_id";
    let customer_id = "customer_id";
    let _ = client
        .credit_entitlements()
        .balances()
        .list_ledger()
        .credit_entitlement_id(credit_entitlement_id)
        .customer_id(customer_id)
        .query(serde_json::json!({}))
        .await;
}

#[tokio::test]
async fn entitlements_create() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client
        .entitlements()
        .create()
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn entitlements_retrieve() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client
        .entitlements()
        .retrieve()
        .id(id)
        .query(serde_json::json!({}))
        .await;
}

#[tokio::test]
async fn entitlements_update() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client
        .entitlements()
        .update()
        .id(id)
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn entitlements_list() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client
        .entitlements()
        .list()
        .query(serde_json::json!({}))
        .await;
}

#[tokio::test]
async fn entitlements_delete() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client.entitlements().delete().id(id).await;
}

#[tokio::test]
async fn entitlements_translations_update() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let locale = "locale";
    let _ = client
        .entitlements()
        .translations()
        .update()
        .id(id)
        .locale(locale)
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn entitlements_translations_list() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client
        .entitlements()
        .translations()
        .list()
        .id(id)
        .query(serde_json::json!({}))
        .await;
}

#[tokio::test]
async fn entitlements_translations_delete() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let locale = "locale";
    let _ = client
        .entitlements()
        .translations()
        .delete()
        .id(id)
        .locale(locale)
        .await;
}

#[tokio::test]
async fn entitlements_files_delete() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let file_id = "file_id";
    let _ = client
        .entitlements()
        .files()
        .delete()
        .id(id)
        .file_id(file_id)
        .await;
}

#[tokio::test]
async fn entitlements_files_upload() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client.entitlements().files().upload().id(id).await;
}

#[tokio::test]
async fn entitlements_grants_create() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client
        .entitlements()
        .grants()
        .create()
        .id(id)
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn entitlements_grants_update() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let grant_id = "grant_id";
    let _ = client
        .entitlements()
        .grants()
        .update()
        .id(id)
        .grant_id(grant_id)
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn entitlements_grants_list() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client
        .entitlements()
        .grants()
        .list()
        .id(id)
        .query(serde_json::json!({}))
        .await;
}

#[tokio::test]
async fn entitlements_grants_fulfill_license_key() {
    let Some(client) = make_client() else {
        return;
    };
    let grant_id = "grant_id";
    let _ = client
        .entitlements()
        .grants()
        .fulfill_license_key()
        .grant_id(grant_id)
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn entitlements_grants_list_all() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client
        .entitlements()
        .grants()
        .list_all()
        .query(serde_json::json!({}))
        .await;
}

#[tokio::test]
async fn entitlements_grants_revoke() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let grant_id = "grant_id";
    let _ = client
        .entitlements()
        .grants()
        .revoke()
        .id(id)
        .grant_id(grant_id)
        .await;
}

#[tokio::test]
async fn product_collections_create() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client
        .product_collections()
        .create()
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn product_collections_retrieve() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client
        .product_collections()
        .retrieve()
        .id(id)
        .query(serde_json::json!({}))
        .await;
}

#[tokio::test]
async fn product_collections_update() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client
        .product_collections()
        .update()
        .id(id)
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn product_collections_list() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client
        .product_collections()
        .list()
        .query(serde_json::json!({}))
        .await;
}

#[tokio::test]
async fn product_collections_delete() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client.product_collections().delete().id(id).await;
}

#[tokio::test]
async fn product_collections_unarchive() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client.product_collections().unarchive().id(id).await;
}

#[tokio::test]
async fn product_collections_update_images() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client
        .product_collections()
        .update_images()
        .id(id)
        .query(serde_json::json!({}))
        .await;
}

#[tokio::test]
async fn product_collections_translations_update() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let locale = "locale";
    let _ = client
        .product_collections()
        .translations()
        .update()
        .id(id)
        .locale(locale)
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn product_collections_translations_list() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client
        .product_collections()
        .translations()
        .list()
        .id(id)
        .query(serde_json::json!({}))
        .await;
}

#[tokio::test]
async fn product_collections_translations_delete() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let locale = "locale";
    let _ = client
        .product_collections()
        .translations()
        .delete()
        .id(id)
        .locale(locale)
        .await;
}

#[tokio::test]
async fn product_collections_groups_create() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client
        .product_collections()
        .groups()
        .create()
        .id(id)
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn product_collections_groups_update() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let group_id = "group_id";
    let _ = client
        .product_collections()
        .groups()
        .update()
        .id(id)
        .group_id(group_id)
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn product_collections_groups_delete() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let group_id = "group_id";
    let _ = client
        .product_collections()
        .groups()
        .delete()
        .id(id)
        .group_id(group_id)
        .await;
}

#[tokio::test]
async fn product_collections_groups_items_create() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let group_id = "group_id";
    let _ = client
        .product_collections()
        .groups()
        .items()
        .create()
        .id(id)
        .group_id(group_id)
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn product_collections_groups_items_update() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let group_id = "group_id";
    let item_id = "item_id";
    let _ = client
        .product_collections()
        .groups()
        .items()
        .update()
        .id(id)
        .group_id(group_id)
        .item_id(item_id)
        .body(Default::default())
        .await;
}

#[tokio::test]
async fn product_collections_groups_items_delete() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let group_id = "group_id";
    let item_id = "item_id";
    let _ = client
        .product_collections()
        .groups()
        .items()
        .delete()
        .id(id)
        .group_id(group_id)
        .item_id(item_id)
        .await;
}

#[tokio::test]
async fn moderation_retrieve_usage() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client.moderation().retrieve_usage().await;
}

#[tokio::test]
async fn moderation_screen() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client.moderation().screen().body(Default::default()).await;
}

#[tokio::test]
async fn app_installation_retrieve_settings() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client.app_installation().retrieve_settings().await;
}

#[tokio::test]
async fn audit_logs_retrieve() {
    let Some(client) = make_client() else {
        return;
    };
    let id = "id";
    let _ = client.audit_logs().retrieve().id(id).await;
}

#[tokio::test]
async fn audit_logs_list() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client
        .audit_logs()
        .list()
        .query(serde_json::json!({}))
        .await;
}

#[tokio::test]
async fn security_history_list() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client
        .security_history()
        .list()
        .query(serde_json::json!({}))
        .await;
}

#[tokio::test]
async fn me_retrieve() {
    let Some(client) = make_client() else {
        return;
    };
    let _ = client.me().retrieve().await;
}

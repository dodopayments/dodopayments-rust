use crate::client::Client;
use crate::error::Result;

/// Carries the client and original request shape so a page can fetch its successor.
#[derive(Clone, Debug)]
pub(crate) struct PaginationContext {
    client: Client,
    method: reqwest::Method,
    path: String,
    query: Vec<(String, serde_json::Value)>,
}

impl PaginationContext {
    pub(crate) fn new(
        client: Client,
        method: reqwest::Method,
        path: String,
        query: Vec<(String, serde_json::Value)>,
    ) -> Self {
        Self {
            client,
            method,
            path,
            query,
        }
    }

    pub(crate) fn int_param(&self, name: &str) -> i64 {
        self.query
            .iter()
            .find(|(key, _)| key == name)
            .and_then(|(_, value)| {
                value
                    .as_i64()
                    .or_else(|| value.as_str().and_then(|text| text.parse().ok()))
            })
            // Page numbers are 0-indexed: an omitted page param is the first page (0), so
            // get_next_page advances to 1. Defaulting to 1 here would skip the second page.
            .unwrap_or(0)
    }

    pub(crate) fn with_param(&self, name: &str, value: serde_json::Value) -> Self {
        let mut next = self.clone();
        next.query.retain(|(key, _)| key != name);
        next.query.push((name.to_string(), value));
        next
    }

    pub(crate) async fn fetch<T: serde::de::DeserializeOwned>(&self) -> Result<T> {
        let request = self
            .client
            .request(self.method.clone(), &self.path)
            .query(&self.query);
        self.client.handle_response::<T>(request).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::ClientConfig;

    #[test]
    fn missing_page_number_defaults_to_zero() {
        let client = Client::new(ClientConfig::new("https://example.invalid")).unwrap();
        let ctx = PaginationContext::new(
            client.clone(),
            reqwest::Method::GET,
            "/items".to_string(),
            vec![("page_size".to_string(), serde_json::json!(10))],
        );
        assert_eq!(ctx.int_param("page_number"), 0);

        let ctx = PaginationContext::new(
            client,
            reqwest::Method::GET,
            "/items".to_string(),
            vec![("page_number".to_string(), serde_json::json!(2))],
        );
        assert_eq!(ctx.int_param("page_number"), 2);
    }
}

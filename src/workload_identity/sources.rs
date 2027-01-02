use std::future::Future;
use std::time::Duration;

use super::{redact, SubjectTokenSource};
use crate::error::{Error, Result};
use crate::transport::check_status;

const KUBERNETES_TOKEN_PATH: &str = "/var/run/secrets/tokens/dodo-token";
const GCP_IDENTITY_URL: &str =
    "http://metadata.google.internal/computeMetadata/v1/instance/service-accounts/default/identity";
const GITHUB_REQUEST_URL_ENV: &str = "ACTIONS_ID_TOKEN_REQUEST_URL";
const GITHUB_REQUEST_TOKEN_ENV: &str = "ACTIONS_ID_TOKEN_REQUEST_TOKEN";
const TFC_TOKEN_ENV: &str = "TFC_WORKLOAD_IDENTITY_TOKEN";
const TFC_DODO_TOKEN_ENV: &str = "TFC_WORKLOAD_IDENTITY_TOKEN_DODO";
const VERCEL_TOKEN_ENV: &str = "VERCEL_OIDC_TOKEN";
const VERCEL_TOKEN_FILE_ENV: &str = "VERCEL_OIDC_TOKEN_FILE";
const VERCEL_EXCHANGE_URL: &str = "https://oidc.vercel.com/~token";
const VERCEL_EXCHANGE_TIMEOUT: Duration = Duration::from_secs(10);

/// Requests a token from the GitHub Actions OIDC endpoint for each exchange.
/// The default audience is the origin of the client base URL.
pub fn github_actions(audience: Option<&str>) -> SubjectTokenSource {
    let audience = audience.map(str::to_owned);
    SubjectTokenSource::with_context("github_actions", move |context| {
        let audience = audience.clone();
        async move {
            let request_url = required_env(GITHUB_REQUEST_URL_ENV)?;
            let request_token = required_env(GITHUB_REQUEST_TOKEN_ENV)?;
            let mut url = reqwest::Url::parse(&request_url).map_err(|error| {
                Error::Config(format!(
                    "{GITHUB_REQUEST_URL_ENV} is not a valid URL: {error}"
                ))
            })?;
            let audience = audience.unwrap_or_else(|| context.default_audience());
            url.query_pairs_mut().append_pair("audience", &audience);
            let response = context
                .http
                .get(url)
                .timeout(context.timeout)
                .header(
                    reqwest::header::AUTHORIZATION,
                    format!("bearer {request_token}"),
                )
                .send()
                .await?;
            let body: GithubIdToken = check_status(response).await?.json().await?;
            non_empty(body.value, "the GitHub Actions OIDC token")
        }
    })
}

#[derive(serde::Deserialize)]
struct GithubIdToken {
    value: String,
}

/// Reads the GitLab CI `id_tokens` value from `env_var` (default `DODO_PAYMENTS_ID_TOKEN`).
pub fn gitlab(env_var: Option<&str>) -> SubjectTokenSource {
    let env_var = env_var.unwrap_or(crate::ID_TOKEN_ENV).to_owned();
    SubjectTokenSource::with_context("gitlab", move |_| {
        let value = required_env(&env_var);
        async move { value }
    })
}

/// Reads `TFC_WORKLOAD_IDENTITY_TOKEN`, or `TFC_WORKLOAD_IDENTITY_TOKEN_DODO`.
pub fn terraform_cloud() -> SubjectTokenSource {
    SubjectTokenSource::with_context("terraform_cloud", |_| {
        let value = env_value(TFC_TOKEN_ENV)
            .or_else(|| env_value(TFC_DODO_TOKEN_ENV))
            .ok_or_else(|| {
                Error::Config(format!(
                    "missing {TFC_TOKEN_ENV} or {TFC_DODO_TOKEN_ENV} environment variable"
                ))
            });
        async move { value }
    })
}

/// Requests an identity token from the GCP metadata server for each exchange.
/// The default audience is the origin of the client base URL.
pub fn gcp(audience: Option<&str>) -> SubjectTokenSource {
    let audience = audience.map(str::to_owned);
    SubjectTokenSource::with_context("gcp", move |context| {
        let audience = audience.clone();
        async move {
            let audience = audience.unwrap_or_else(|| context.default_audience());
            let response = context
                .http
                .get(GCP_IDENTITY_URL)
                .timeout(context.timeout)
                .query(&[("audience", audience.as_str()), ("format", "full")])
                .header("Metadata-Flavor", "Google")
                .send()
                .await?;
            let token = check_status(response).await?.text().await?;
            non_empty(token, "the GCP identity token")
        }
    })
}

/// Exchanges the Vercel OIDC token for a token with the Dodo Payments audience, for each
/// exchange. Reads the token from the file in `VERCEL_OIDC_TOKEN_FILE` or from
/// `VERCEL_OIDC_TOKEN`. The audience is the origin of the client base URL.
pub fn vercel() -> SubjectTokenSource {
    vercel_source(None, VERCEL_EXCHANGE_URL.to_owned())
}

/// Is the same as [`vercel`], but uses `audience` when you supply it.
pub fn vercel_with_audience(audience: Option<&str>) -> SubjectTokenSource {
    vercel_source(audience.map(str::to_owned), VERCEL_EXCHANGE_URL.to_owned())
}

fn vercel_source(audience: Option<String>, exchange_url: String) -> SubjectTokenSource {
    SubjectTokenSource::with_context("vercel", move |context| {
        let audience = audience.clone();
        let exchange_url = exchange_url.clone();
        let base_token = vercel_base_token();
        async move {
            let base_token = base_token?;
            let audience = audience.unwrap_or_else(|| context.default_audience());
            let response = context
                .http
                .post(exchange_url)
                .timeout(VERCEL_EXCHANGE_TIMEOUT)
                .header(reqwest::header::ACCEPT, "application/json")
                .json(&VercelExchangeRequest {
                    token: &base_token,
                    aud: &audience,
                })
                .send()
                .await?;
            let status = response.status();
            let headers = Box::new(response.headers().clone());
            let body = response.text().await?;
            let error = |message, body| Error::Api {
                status: status.as_u16(),
                code: None,
                message,
                headers,
                body,
            };
            if !status.is_success() {
                let body = redact(body.trim(), &base_token);
                let excerpt: String = body.chars().take(200).collect();
                let message = format!("the Vercel OIDC token exchange failed: {excerpt}");
                return Err(error(message, body));
            }
            serde_json::from_str::<VercelExchangeResponse>(&body)
                .ok()
                .and_then(|body| body.token)
                .map(|token| token.trim().to_string())
                .filter(|token| !token.is_empty())
                .ok_or_else(|| {
                    let message = "the Vercel OIDC token exchange response has no token";
                    error(message.to_string(), String::new())
                })
        }
    })
}

fn vercel_base_token() -> Result<String> {
    match env_value(VERCEL_TOKEN_FILE_ENV) {
        Some(path) => read_token_file(path),
        None => required_env(VERCEL_TOKEN_ENV),
    }
}

#[derive(serde::Serialize)]
struct VercelExchangeRequest<'a> {
    token: &'a str,
    aud: &'a str,
}

#[derive(serde::Deserialize)]
struct VercelExchangeResponse {
    token: Option<String>,
}

/// Reads a projected service account token from `path`
/// (default `/var/run/secrets/tokens/dodo-token`) for each exchange.
pub fn kubernetes(path: Option<&str>) -> SubjectTokenSource {
    file_source(
        "kubernetes",
        path.unwrap_or(KUBERNETES_TOKEN_PATH).to_owned(),
    )
}

/// Reads the token from `path` for each exchange. Without a path, reads the path from the
/// `DODO_PAYMENTS_IDENTITY_TOKEN_FILE` environment variable.
pub fn file(path: Option<&str>) -> SubjectTokenSource {
    match path {
        Some(path) => file_source("file", path.to_owned()),
        None => SubjectTokenSource::with_context("file", |_| {
            let value = required_env(crate::IDENTITY_TOKEN_FILE_ENV).and_then(read_token_file);
            async move { value }
        }),
    }
}

/// Calls `f` for each exchange. Use it with AWS STS `GetWebIdentityToken` or a similar call.
pub fn aws<F, Fut>(f: F) -> SubjectTokenSource
where
    F: Fn() -> Fut + Send + Sync + 'static,
    Fut: Future<Output = Result<String>> + Send + 'static,
{
    let mut source = SubjectTokenSource::from_fn(f);
    source.kind = "aws";
    source
}

/// Always gives the same token. Use it for tests.
pub fn static_token(token: impl Into<String>) -> SubjectTokenSource {
    let token = token.into();
    SubjectTokenSource::with_context("static", move |_| {
        let token = token.clone();
        async move { Ok(token) }
    })
}

/// Finds a subject token source from the environment, in this order: GitHub Actions,
/// Terraform Cloud, the `DODO_PAYMENTS_IDENTITY_TOKEN_FILE` file, the Kubernetes default path.
pub fn auto() -> Option<SubjectTokenSource> {
    if env_value(GITHUB_REQUEST_URL_ENV).is_some() && env_value(GITHUB_REQUEST_TOKEN_ENV).is_some()
    {
        return Some(github_actions(None));
    }
    if env_value(TFC_TOKEN_ENV).is_some() || env_value(TFC_DODO_TOKEN_ENV).is_some() {
        return Some(terraform_cloud());
    }
    if let Some(path) = env_value(crate::IDENTITY_TOKEN_FILE_ENV) {
        return Some(file(Some(&path)));
    }
    if std::path::Path::new(KUBERNETES_TOKEN_PATH).is_file() {
        return Some(kubernetes(None));
    }
    None
}

fn file_source(kind: &'static str, path: String) -> SubjectTokenSource {
    SubjectTokenSource::with_context(kind, move |_| {
        let value = read_token_file(path.clone());
        async move { value }
    })
}

fn read_token_file(path: String) -> Result<String> {
    let contents = std::fs::read_to_string(&path).map_err(|error| {
        Error::Config(format!(
            "cannot read the identity token file {path}: {error}"
        ))
    })?;
    non_empty(contents, "the identity token file")
}

pub(super) fn env_value(name: &str) -> Option<String> {
    std::env::var(name)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn required_env(name: &str) -> Result<String> {
    env_value(name).ok_or_else(|| Error::Config(format!("missing {name} environment variable")))
}

fn non_empty(token: String, what: &str) -> Result<String> {
    let token = token.trim();
    if token.is_empty() {
        return Err(Error::Config(format!("{what} is empty")));
    }
    Ok(token.to_string())
}

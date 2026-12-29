use std::time::Duration;

use reqwest::{Client, StatusCode};
use serde::Deserialize;
use thiserror::Error;
use url::Url;

use crate::fl;
use crate::ha::models::{EntityAction, EntityState, build_service_call};

const REQUEST_TIMEOUT_SECS: u64 = 10;

#[derive(Debug, Error, Clone)]
pub enum HaError {
    #[error("{}", fl!("error-invalid-url", url = .0.as_str()))]
    InvalidUrl(String),
    #[error("{}", fl!("error-missing-config"))]
    MissingConfig,
    #[error("{}", fl!("error-unauthorized"))]
    Unauthorized,
    #[error("{}", fl!("error-http", status = usize::from(*status), msg = body.as_str()))]
    HttpStatus { status: u16, body: String },
    #[error("{}", fl!("error-network", msg = .0.as_str()))]
    Network(String),
    #[error("{}", fl!("error-parse", msg = .0.as_str()))]
    Parse(String),
}

#[derive(Debug, Deserialize)]
struct ApiMessage {
    message: String,
}

pub fn normalize_base_url(raw: &str) -> Result<String, HaError> {
    let trimmed = raw.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        return Err(HaError::MissingConfig);
    }

    let parsed = Url::parse(trimmed).map_err(|_| HaError::InvalidUrl(trimmed.to_owned()))?;
    if !matches!(parsed.scheme(), "http" | "https") || parsed.host_str().is_none() {
        return Err(HaError::InvalidUrl(trimmed.to_owned()));
    }

    Ok(trimmed.to_owned())
}

#[derive(Clone)]
pub struct HaClient {
    base_url: String,
    token: String,
    http: Client,
}

impl HaClient {
    pub fn new(base_url: &str, token: &str, accept_invalid_certs: bool) -> Result<Self, HaError> {
        let normalized = normalize_base_url(base_url)?;
        let token = token.trim();
        if token.is_empty() {
            return Err(HaError::MissingConfig);
        }

        let http = Client::builder()
            .timeout(Duration::from_secs(REQUEST_TIMEOUT_SECS))
            .danger_accept_invalid_certs(accept_invalid_certs)
            .build()
            .map_err(|err| HaError::Network(err.to_string()))?;

        Ok(Self {
            base_url: normalized,
            token: token.to_owned(),
            http,
        })
    }

    async fn check_status(resp: reqwest::Response) -> Result<reqwest::Response, HaError> {
        let status = resp.status();
        if status.is_success() {
            return Ok(resp);
        }
        if status == StatusCode::UNAUTHORIZED {
            return Err(HaError::Unauthorized);
        }
        let body = resp.text().await.unwrap_or_default();
        Err(HaError::HttpStatus {
            status: status.as_u16(),
            body,
        })
    }

    pub async fn test_connection(&self) -> Result<String, HaError> {
        let url = format!("{}/api/", self.base_url);
        let resp = self
            .http
            .get(&url)
            .bearer_auth(&self.token)
            .send()
            .await
            .map_err(|err| HaError::Network(err.to_string()))?;

        let resp = Self::check_status(resp).await?;
        let msg: ApiMessage = resp
            .json()
            .await
            .map_err(|err| HaError::Parse(err.to_string()))?;
        Ok(msg.message)
    }

    pub async fn fetch_states(&self) -> Result<Vec<EntityState>, HaError> {
        let url = format!("{}/api/states", self.base_url);
        let resp = self
            .http
            .get(&url)
            .bearer_auth(&self.token)
            .send()
            .await
            .map_err(|err| HaError::Network(err.to_string()))?;

        let resp = Self::check_status(resp).await?;
        resp.json::<Vec<EntityState>>()
            .await
            .map_err(|err| HaError::Parse(err.to_string()))
    }

    #[allow(dead_code)]
    pub async fn fetch_state(&self, entity_id: &str) -> Result<EntityState, HaError> {
        let url = format!("{}/api/states/{entity_id}", self.base_url);
        let resp = self
            .http
            .get(&url)
            .bearer_auth(&self.token)
            .send()
            .await
            .map_err(|err| HaError::Network(err.to_string()))?;

        let resp = Self::check_status(resp).await?;
        resp.json::<EntityState>()
            .await
            .map_err(|err| HaError::Parse(err.to_string()))
    }

    pub async fn call_service(&self, action: &EntityAction) -> Result<Vec<EntityState>, HaError> {
        let (domain, service, payload) = build_service_call(action);
        let url = format!("{}/api/services/{domain}/{service}", self.base_url);
        let resp = self
            .http
            .post(&url)
            .bearer_auth(&self.token)
            .json(&payload)
            .send()
            .await
            .map_err(|err| HaError::Network(err.to_string()))?;

        let resp = Self::check_status(resp).await?;
        let text = resp
            .text()
            .await
            .map_err(|err| HaError::Network(err.to_string()))?;

        if text.trim().is_empty() {
            return Ok(Vec::new());
        }

        serde_json::from_str::<Vec<EntityState>>(&text)
            .map_err(|err| HaError::Parse(err.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_base_url_accepts_valid_http_and_https() {
        assert_eq!(
            normalize_base_url("http://homeassistant.local:8123/").unwrap(),
            "http://homeassistant.local:8123"
        );
        assert_eq!(
            normalize_base_url("  https://ha.example.com///  ").unwrap(),
            "https://ha.example.com"
        );
    }

    #[test]
    fn normalize_base_url_rejects_empty_and_invalid_schemes() {
        assert!(matches!(
            normalize_base_url(""),
            Err(HaError::MissingConfig)
        ));
        assert!(matches!(
            normalize_base_url("   "),
            Err(HaError::MissingConfig)
        ));
        assert!(matches!(
            normalize_base_url("homeassistant.local:8123"),
            Err(HaError::InvalidUrl(_))
        ));
        assert!(matches!(
            normalize_base_url("ftp://example.com"),
            Err(HaError::InvalidUrl(_))
        ));
    }
}

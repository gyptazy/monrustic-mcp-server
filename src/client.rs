//! HTTP client for the Monrustic REST API.
// The dead_code lint fires on this module because the call sites are generated
// by the #[tool(tool_box)] proc macro in server.rs and are not visible to the
// lint at analysis time.
#![allow(dead_code)]

use anyhow::{bail, Context, Result};
use reqwest::{Client, Response};
use serde_json::{json, Value};

pub struct MonrusticClient {
    http: Client,
    base_url: String,
    api_key: String,
}

impl MonrusticClient {
    pub fn new(base_url: String, api_key: String) -> Result<Self> {
        // Strip trailing slash so callers can always prefix paths with "/".
        let base_url = base_url.trim_end_matches('/').to_string();
        let http = Client::builder()
            .build()
            .context("failed to build HTTP client")?;
        Ok(Self { http, base_url, api_key })
    }

    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }

    fn auth(&self, builder: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        builder.header("Authorization", format!("Bearer {}", self.api_key))
    }

    async fn check(&self, res: Response) -> Result<Value> {
        let status = res.status();
        let body: Value = res.json().await.context("failed to parse response body")?;
        if !status.is_success() {
            let msg = body["error"].as_str().unwrap_or("unknown error");
            bail!("API returned {status}: {msg}");
        }
        Ok(body)
    }

    async fn get(&self, path: &str) -> Result<Value> {
        let res = self.auth(self.http.get(self.url(path))).send().await.context("HTTP GET failed")?;
        self.check(res).await
    }

    async fn post(&self, path: &str, body: Value) -> Result<Value> {
        let res = self
            .auth(self.http.post(self.url(path)))
            .json(&body)
            .send()
            .await
            .context("HTTP POST failed")?;
        self.check(res).await
    }

    async fn post_empty(&self, path: &str) -> Result<Value> {
        let res = self.auth(self.http.post(self.url(path))).send().await.context("HTTP POST failed")?;
        self.check(res).await
    }

    async fn delete(&self, path: &str) -> Result<Value> {
        let res = self.auth(self.http.delete(self.url(path))).send().await.context("HTTP DELETE failed")?;
        self.check(res).await
    }

    // -------------------------------------------------------------------------
    // Monitoring read operations
    // -------------------------------------------------------------------------

    /// Overall dashboard summary.
    pub async fn get_summary(&self) -> Result<Value> {
        self.get("/api/summary").await
    }

    /// All hosts with aggregated service status and group membership.
    pub async fn list_hosts(&self) -> Result<Value> {
        self.get("/api/hosts").await
    }

    /// Single host by ID, including live agent session data when available.
    pub async fn get_host(&self, id: i64) -> Result<Value> {
        self.get(&format!("/api/hosts/{id}")).await
    }

    /// Services, optionally filtered by host and/or status.
    pub async fn list_services(&self, host_id: Option<i64>, status: Option<&str>) -> Result<Value> {
        let mut params: Vec<String> = Vec::new();
        if let Some(h) = host_id {
            params.push(format!("host_id={h}"));
        }
        if let Some(s) = status {
            params.push(format!("status={}", s.to_uppercase()));
        }
        let path = if params.is_empty() {
            "/api/services".to_string()
        } else {
            format!("/api/services?{}", params.join("&"))
        };
        self.get(&path).await
    }

    /// Single service by ID.
    pub async fn get_service(&self, id: i64) -> Result<Value> {
        self.get(&format!("/api/services/{id}")).await
    }

    /// Check result history for a service.
    pub async fn get_service_history(&self, id: i64, hours: Option<i64>) -> Result<Value> {
        let path = match hours {
            Some(h) => format!("/api/services/{id}/history?hours={h}"),
            None => format!("/api/services/{id}/history"),
        };
        self.get(&path).await
    }

    /// All host groups with member status.
    pub async fn list_host_groups(&self) -> Result<Value> {
        self.get("/api/hostgroups").await
    }

    /// Current and upcoming downtimes.
    pub async fn list_downtimes(&self) -> Result<Value> {
        self.get("/api/downtimes").await
    }

    /// Alert delivery log (requires admin API key).
    pub async fn get_alerting_log(&self) -> Result<Value> {
        self.get("/api/alerting/log").await
    }

    // -------------------------------------------------------------------------
    // Write / action operations (require Editor or Admin role)
    // -------------------------------------------------------------------------

    /// Trigger an immediate check and return the fresh result.
    pub async fn trigger_check(&self, service_id: i64) -> Result<Value> {
        self.post_empty(&format!("/api/services/{service_id}/check")).await
    }

    /// Acknowledge a service problem.
    pub async fn acknowledge_service(&self, service_id: i64, comment: &str) -> Result<Value> {
        self.post(&format!("/api/services/{service_id}/acknowledge"), json!({ "comment": comment })).await
    }

    /// Remove an acknowledgement from a service.
    pub async fn unacknowledge_service(&self, service_id: i64) -> Result<Value> {
        self.delete(&format!("/api/services/{service_id}/acknowledge")).await
    }

    /// Acknowledge a host problem.
    pub async fn acknowledge_host(&self, host_id: i64, comment: &str) -> Result<Value> {
        self.post(&format!("/api/hosts/{host_id}/acknowledge"), json!({ "comment": comment })).await
    }

    /// Remove an acknowledgement from a host.
    pub async fn unacknowledge_host(&self, host_id: i64) -> Result<Value> {
        self.delete(&format!("/api/hosts/{host_id}/acknowledge")).await
    }

    /// Schedule a downtime for a host or a service.
    pub async fn create_downtime(
        &self,
        host_id: Option<i64>,
        service_id: Option<i64>,
        end_ts: i64,
        comment: &str,
    ) -> Result<Value> {
        self.post(
            "/api/downtimes",
            json!({
                "host_id": host_id,
                "service_id": service_id,
                "end_ts": end_ts,
                "comment": comment,
            }),
        )
        .await
    }

    /// Cancel a scheduled or active downtime.
    pub async fn delete_downtime(&self, downtime_id: i64) -> Result<Value> {
        self.delete(&format!("/api/downtimes/{downtime_id}")).await
    }
}

//! MCP server implementation: tool definitions and dispatch.

use std::sync::Arc;

use rmcp::{
    model::{Implementation, ProtocolVersion, ServerCapabilities, ServerInfo},
    tool,
    ServerHandler,
};
use serde_json::Value;

use crate::client::MonrusticClient;

// ---------------------------------------------------------------------------
// Return-type helpers
//
// rmcp's #[tool] macro requires the return type to implement IntoCallToolResult.
// `Result<T: IntoContents, E: IntoContents>` satisfies this: the Ok branch
// becomes a success result and the Err branch sets is_error = true.
// Both String and &str implement IntoContents, so Result<String, String> is
// the simplest usable type.
// ---------------------------------------------------------------------------

// ok/err are called from the tool method bodies; the lint doesn't see those
// call sites because they're inside proc-macro-generated dispatch code.
#[allow(dead_code)]
fn ok(v: Value) -> Result<String, String> {
    serde_json::to_string_pretty(&v).map_err(|e| e.to_string())
}

#[allow(dead_code)]
fn err(e: anyhow::Error) -> Result<String, String> {
    Err(e.to_string())
}

// ---------------------------------------------------------------------------
// Server struct
// ---------------------------------------------------------------------------

#[derive(Clone)]
pub struct MonrusticMcp {
    // `client` is read inside tool method bodies; the lint misses those because
    // the call site is inside proc-macro-generated dispatch code.
    #[allow(dead_code)]
    client: Arc<MonrusticClient>,
}

impl MonrusticMcp {
    pub fn new(client: MonrusticClient) -> Self {
        Self { client: Arc::new(client) }
    }
}

// ---------------------------------------------------------------------------
// Tool implementations
// ---------------------------------------------------------------------------

#[tool(tool_box)]
impl MonrusticMcp {
    /// Overall monitoring dashboard.
    #[tool(description = "Return a summary of the entire monitoring state: total host/service \
        counts, counts broken down by status (OK, WARNING, CRITICAL, UNKNOWN, PENDING), and \
        a list of active problems. Use this for a quick health overview.")]
    async fn get_summary(&self) -> Result<String, String> {
        match self.client.get_summary().await {
            Ok(v) => ok(v),
            Err(e) => err(e),
        }
    }

    /// List all monitored hosts.
    #[tool(description = "Return all monitored hosts. Each entry includes id, name, address, \
        os_type, monitoring mode (passive/active), enabled flag, aggregate service status, \
        per-status service counts, group membership, host reachability state \
        (UP/DOWN/UNREACHABLE/PENDING), parent/child relationships, and ack/downtime flags.")]
    async fn list_hosts(&self) -> Result<String, String> {
        match self.client.list_hosts().await {
            Ok(v) => ok(v),
            Err(e) => err(e),
        }
    }

    /// Get a single host by ID.
    #[tool(description = "Return full details for one host by its numeric ID, including live \
        agent session data when the host uses active monitoring.")]
    async fn get_host(
        &self,
        #[tool(param)]
        #[schemars(description = "Numeric host ID")]
        id: i64,
    ) -> Result<String, String> {
        match self.client.get_host(id).await {
            Ok(v) => ok(v),
            Err(e) => err(e),
        }
    }

    /// List services, optionally filtered.
    #[tool(description = "Return monitored services. Optionally filter by host_id or status \
        (OK, WARNING, CRITICAL, UNKNOWN, PENDING). Each service includes its check type, \
        current status, last check output, performance metrics, interval, and ack/downtime state.")]
    async fn list_services(
        &self,
        #[tool(param)]
        #[schemars(description = "Only return services for this host ID (optional)")]
        host_id: Option<i64>,
        #[tool(param)]
        #[schemars(description = "Only return services in this status: OK, WARNING, CRITICAL, UNKNOWN, or PENDING (optional)")]
        status: Option<String>,
    ) -> Result<String, String> {
        match self.client.list_services(host_id, status.as_deref()).await {
            Ok(v) => ok(v),
            Err(e) => err(e),
        }
    }

    /// Get a single service by ID.
    #[tool(description = "Return full details for one service by its numeric ID.")]
    async fn get_service(
        &self,
        #[tool(param)]
        #[schemars(description = "Numeric service ID")]
        id: i64,
    ) -> Result<String, String> {
        match self.client.get_service(id).await {
            Ok(v) => ok(v),
            Err(e) => err(e),
        }
    }

    /// Check result history for a service.
    #[tool(description = "Return the check result history for a service. Each entry contains \
        a Unix timestamp, status, output message, duration in milliseconds, and performance \
        metrics. Results are ordered oldest-to-newest.")]
    async fn get_service_history(
        &self,
        #[tool(param)]
        #[schemars(description = "Numeric service ID")]
        id: i64,
        #[tool(param)]
        #[schemars(description = "How many hours of history to return (1–2160, default 24)")]
        hours: Option<i64>,
    ) -> Result<String, String> {
        match self.client.get_service_history(id, hours).await {
            Ok(v) => ok(v),
            Err(e) => err(e),
        }
    }

    /// List all host groups.
    #[tool(description = "Return all host groups with their member hosts, aggregate status \
        counts, and overall group status.")]
    async fn list_host_groups(&self) -> Result<String, String> {
        match self.client.list_host_groups().await {
            Ok(v) => ok(v),
            Err(e) => err(e),
        }
    }

    /// List current and upcoming downtimes.
    #[tool(description = "Return current and upcoming downtimes. Each entry shows whether \
        the downtime covers a host or a service, the start and end Unix timestamps, \
        the author and comment, and whether the downtime is scheduled, active, or ended.")]
    async fn list_downtimes(&self) -> Result<String, String> {
        match self.client.list_downtimes().await {
            Ok(v) => ok(v),
            Err(e) => err(e),
        }
    }

    /// Alert delivery log.
    #[tool(description = "Return the recent alert delivery log showing which alerts were sent, \
        to whom, and whether delivery succeeded or failed. Requires an Admin-level API key.")]
    async fn get_alerting_log(&self) -> Result<String, String> {
        match self.client.get_alerting_log().await {
            Ok(v) => ok(v),
            Err(e) => err(e),
        }
    }

    /// Trigger an immediate check on a service.
    #[tool(description = "Execute a service check right now, outside the normal schedule, \
        and return the fresh result (status, message, metrics, duration_ms). Not available \
        for agent-based services. Requires an Editor-level API key.")]
    async fn trigger_check(
        &self,
        #[tool(param)]
        #[schemars(description = "Numeric service ID to check immediately")]
        service_id: i64,
    ) -> Result<String, String> {
        match self.client.trigger_check(service_id).await {
            Ok(v) => ok(v),
            Err(e) => err(e),
        }
    }

    /// Acknowledge a service problem.
    #[tool(description = "Acknowledge a service that is in WARNING, CRITICAL, or UNKNOWN state. \
        Suppresses repeat alerts for the current problem. A comment is required. \
        Requires an Editor-level API key.")]
    async fn acknowledge_service(
        &self,
        #[tool(param)]
        #[schemars(description = "Numeric service ID to acknowledge")]
        service_id: i64,
        #[tool(param)]
        #[schemars(description = "Comment explaining why the problem is acknowledged")]
        comment: String,
    ) -> Result<String, String> {
        match self.client.acknowledge_service(service_id, &comment).await {
            Ok(v) => ok(v),
            Err(e) => err(e),
        }
    }

    /// Remove an acknowledgement from a service.
    #[tool(description = "Remove the acknowledgement from a service so that alerts resume \
        if the problem persists. Requires an Editor-level API key.")]
    async fn unacknowledge_service(
        &self,
        #[tool(param)]
        #[schemars(description = "Numeric service ID to unacknowledge")]
        service_id: i64,
    ) -> Result<String, String> {
        match self.client.unacknowledge_service(service_id).await {
            Ok(v) => ok(v),
            Err(e) => err(e),
        }
    }

    /// Acknowledge a host problem.
    #[tool(description = "Acknowledge a host that is DOWN or UNREACHABLE. \
        Suppresses repeat alerts for the current host state. A comment is required. \
        Requires an Editor-level API key.")]
    async fn acknowledge_host(
        &self,
        #[tool(param)]
        #[schemars(description = "Numeric host ID to acknowledge")]
        host_id: i64,
        #[tool(param)]
        #[schemars(description = "Comment explaining why the problem is acknowledged")]
        comment: String,
    ) -> Result<String, String> {
        match self.client.acknowledge_host(host_id, &comment).await {
            Ok(v) => ok(v),
            Err(e) => err(e),
        }
    }

    /// Remove an acknowledgement from a host.
    #[tool(description = "Remove the acknowledgement from a host so that alerts resume \
        if the problem persists. Requires an Editor-level API key.")]
    async fn unacknowledge_host(
        &self,
        #[tool(param)]
        #[schemars(description = "Numeric host ID to unacknowledge")]
        host_id: i64,
    ) -> Result<String, String> {
        match self.client.unacknowledge_host(host_id).await {
            Ok(v) => ok(v),
            Err(e) => err(e),
        }
    }

    /// Schedule a maintenance downtime.
    #[tool(description = "Schedule a downtime for a host or a service. During an active \
        downtime no alerts are sent for that object. Provide either host_id OR service_id — \
        not both. end_ts is a Unix timestamp (seconds since epoch) that must be in the future. \
        Requires an Editor-level API key.")]
    async fn create_downtime(
        &self,
        #[tool(param)]
        #[schemars(description = "Host ID to put in downtime (mutually exclusive with service_id)")]
        host_id: Option<i64>,
        #[tool(param)]
        #[schemars(description = "Service ID to put in downtime (mutually exclusive with host_id)")]
        service_id: Option<i64>,
        #[tool(param)]
        #[schemars(description = "Unix timestamp when the downtime ends (must be in the future)")]
        end_ts: i64,
        #[tool(param)]
        #[schemars(description = "Comment describing the reason for the downtime")]
        comment: String,
    ) -> Result<String, String> {
        match self.client.create_downtime(host_id, service_id, end_ts, &comment).await {
            Ok(v) => ok(v),
            Err(e) => err(e),
        }
    }

    /// Cancel a downtime.
    #[tool(description = "Cancel a scheduled or active downtime by its ID. After deletion, \
        alerts resume immediately if the host or service is still in a problem state. \
        Requires an Editor-level API key.")]
    async fn delete_downtime(
        &self,
        #[tool(param)]
        #[schemars(description = "Numeric downtime ID to cancel")]
        downtime_id: i64,
    ) -> Result<String, String> {
        match self.client.delete_downtime(downtime_id).await {
            Ok(v) => ok(v),
            Err(e) => err(e),
        }
    }
}

// ---------------------------------------------------------------------------
// ServerHandler — metadata and capability declaration
// ---------------------------------------------------------------------------

impl ServerHandler for MonrusticMcp {
    fn get_info(&self) -> ServerInfo {
        ServerInfo {
            protocol_version: ProtocolVersion::V_2024_11_05,
            capabilities: ServerCapabilities::builder().enable_tools().build(),
            server_info: Implementation {
                name: "monrustic-mcp-server".to_string(),
                version: env!("CARGO_PKG_VERSION").to_string(),
            },
            instructions: Some(
                "MCP server for Monrustic, a lightweight self-hosted infrastructure monitoring \
                platform. Use get_summary for a health overview. Use list_hosts / list_services \
                to explore monitored infrastructure and find problems. Use acknowledge_* to \
                silence alerts for known issues and create_downtime for planned maintenance. \
                All IDs are integers. Write operations (acknowledge, downtime, trigger_check) \
                require an Editor-level API key; get_alerting_log requires Admin; all other \
                tools work with Viewer keys."
                    .to_string(),
            ),
        }
    }
}

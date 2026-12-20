# Security Policy

## Reporting a Vulnerability

If you discover a security vulnerability in Monrustic MCP Server, please **do not open a public GitHub issue**. Instead, report it privately so we can address it before public disclosure.

**Report via GitHub private advisory:**
[https://github.com/gyptazy/monrustic-mcp-server/security/advisories/new](https://github.com/gyptazy/monrustic-mcp-server/security/advisories/new)

Alternatively, you can reach the maintainer by email at the address listed on [https://monrustic.net](https://monrustic.net).

Please include in your report:
- A description of the vulnerability and its potential impact
- Steps to reproduce or a proof-of-concept
- Affected versions
- Any suggested mitigations, if you have them

We aim to acknowledge reports within **3 business days** and to provide a fix or mitigation plan within **14 days** for confirmed issues, depending on severity and complexity.

We kindly ask that you give us a reasonable time to address the issue before any public disclosure (coordinated disclosure).

---

## Supported Versions

Only the latest release receives security fixes. We encourage everyone to run the most recent version.

| Version | Supported |
|---------|-----------|
| Latest  | Yes       |
| Older   | No        |

---

## Security Design

### API Key Handling

The MCP server authenticates against the Monrustic REST API with a Bearer token passed via `--api-key` or the `MONRUSTIC_API_KEY` environment variable. The key is held in process memory only and is never written to disk by the MCP server itself. It is transmitted to the Monrustic server on every API request via the `Authorization: Bearer` HTTP header.

API keys are scoped to a role (Viewer, Editor, Admin) in Monrustic. The MCP server requests only what the key permits; it cannot escalate beyond the role the key was created with.

### stdio Transport

The MCP server communicates with the AI client over **stdin/stdout** using the standard MCP protocol. No network port is opened or listened on. The process is launched and owned by the AI client (Claude Desktop, Cursor, etc.) and exits when the client closes the connection. There is no persistent daemon and no attack surface from the network side of the MCP server itself.

### REST API Communication

All requests to the Monrustic server are made over HTTP or HTTPS using `reqwest` with the system's native TLS stack. The server URL is specified by the caller; use an HTTPS URL in production to protect the API key and monitoring data in transit.

### Principle of Least Privilege

The MCP server runs as the user who launched the AI client — no elevated privileges are required or requested. The container image (`Dockerfile`) runs the binary as a dedicated non-root system user (`monrustic-mcp-server`, uid 999). The process makes outbound HTTP requests only and opens no listening sockets.

---

## Hardening Recommendations

- **Use the `MONRUSTIC_API_KEY` environment variable** instead of the `--api-key` command-line argument. Command-line arguments are visible to other processes via `ps` and may be recorded in shell history.
- **Use the least-privileged API key role.** Create a Viewer-role key if the AI assistant only needs to read monitoring data. Only grant Editor or Admin when write operations (acknowledge, downtime, trigger check, alerting log) are explicitly needed.
- **Use HTTPS for the `--url`.** A plain HTTP URL exposes the API key and all monitoring data on the network. Run the Monrustic server behind a TLS-terminating reverse proxy and always pass an `https://` URL to the MCP server.
- **Do not commit the API key to version control.** MCP client configuration files (e.g. `claude_desktop_config.json`) that contain the key should be excluded from repositories via `.gitignore`.
- **In container deployments, pass the key at runtime.** Use `-e MONRUSTIC_API_KEY=...` or a secrets manager. Never bake the key into the image with `--build-arg` or `ENV`, as it would be visible in the image's layer history.
- **Keep Monrustic MCP Server up to date.** Only the latest release receives security fixes.

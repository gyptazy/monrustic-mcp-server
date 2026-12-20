# Monrustic - Because easy monitoring is fantastic!
## Monrustic MCP Server
<img align="left" src="https://i.ibb.co/Vcn48x8Q/monrustic.png"/>

<br clear="left">

<p float="center">
  <img src="https://img.shields.io/github/license/gyptazy/monrustic-mcp-server"/>
  <img src="https://img.shields.io/github/contributors/gyptazy/monrustic-mcp-server"/>
  <img src="https://img.shields.io/github/last-commit/gyptazy/monrustic-mcp-server/main"/>
  <img src="https://img.shields.io/github/issues-raw/gyptazy/monrustic-mcp-server"/>
  <img src="https://img.shields.io/github/issues-pr/gyptazy/monrustic-mcp-server"/>
</p>

The MCP server of [Monrustic](https://monrustic.net), a lightweight monitoring system written in Rust. It exposes the Monrustic REST API as [Model Context Protocol (MCP)](https://modelcontextprotocol.io) tools so that AI assistants (Claude, Cursor, and any other MCP-capable client) can query and manage monitored infrastructure: hosts, services, downtimes, acknowledgements, and alerts. Requires a running [Monrustic server](https://github.com/gyptazy/monrustic-server) instance.

## TOC
- [Features](#features)
- [How it works](#how-it-works)
- [Installation](#installation)
  - [Debian Repository](#debian-repository)
  - [Debian Package](#debian-package)
  - [RedHat Package](#redhat-package)
  - [FreeBSD Package](#freebsd-package)
  - [Manual Installation](#manual-installation)
  - [Container Image](#container-image)
  - [From Source](#from-source)
  - [Package Contents](#package-contents)
- [Configure](#configure)
  - [Creating an API Key](#creating-an-api-key)
  - [Using in MCP Clients](#using-in-mcp-clients)
- [Tools](#tools)
- [Docs](#docs)
- [License](#license)
- [Community & Support](#community--support)
- [Author](#author)

## Features
* **16 MCP tools** covering the full Monrustic API surface — read and write
* **Read tools** (Viewer-level API key): dashboard summary, host and service listings, check history, host groups, downtimes, alerting log
* **Write tools** (Editor-level API key): trigger immediate checks, acknowledge and unacknowledge service and host problems, schedule and cancel maintenance downtimes
* **Lightweight**: a single Rust binary without runtime dependencies
* **Secure**: communicates with the Monrustic server using a Bearer API key over HTTP/HTTPS; no credentials are stored on disk
* **Standard transport**: stdio, as expected by all MCP clients

## How it works
* The MCP server speaks the Model Context Protocol over **stdin/stdout**. The AI client launches it as a subprocess and exchanges JSON-RPC messages through its standard streams.
* Each MCP tool call is translated into one or more HTTP requests against the Monrustic REST API (`/api/...`), authenticated with the configured Bearer token.
* Results are returned to the AI as pretty-printed JSON so the assistant can reason about host states, service statuses, check output and performance metrics.
* The binary writes log output to **stderr**, keeping stdout clean for the MCP transport.

```
AI Client (Claude, Cursor, ...)
       │  MCP over stdio
       ▼
monrustic-mcp-server
       │  REST API (HTTP/HTTPS + Bearer token)
       ▼
Monrustic Server :8080
```

## Installation
Every [release](https://github.com/gyptazy/monrustic-mcp-server/releases) provides packages for x86_64 and aarch64, a tarball with the binary, and FreeBSD packages. The Linux binaries need glibc 2.28 or newer: Debian 10+, Ubuntu 20.04+, RHEL / Rocky / AlmaLinux 8+.

### Debian Repository
The official Monrustic Debian packages are shipped via the [gyptazy.com](https://gyptazy.com) open-source solutions repository. You can add the repository and install the packages by running the following commands:

```sh
# Add the official gyptazy.com repository
curl https://git.gyptazy.com/api/packages/gyptazy/debian/repository.key -o /etc/apt/keyrings/gyptazy.asc
echo "deb [signed-by=/etc/apt/keyrings/gyptazy.asc] https://packages.gyptazy.com/api/packages/gyptazy/debian trixie main" | sudo tee -a /etc/apt/sources.list.d/gyptazy.list
apt-get update

# Install Monrustic MCP server
apt-get install -y monrustic-mcp-server
```

### Debian Package
```sh
wget https://github.com/gyptazy/monrustic-mcp-server/releases/download/v<VERSION>/monrustic-mcp-server_<VERSION>-1_amd64.deb
apt-get -y install ./monrustic-mcp-server_<VERSION>-1_amd64.deb
```

### RedHat Package
```sh
wget https://github.com/gyptazy/monrustic-mcp-server/releases/download/v<VERSION>/monrustic-mcp-server-<VERSION>-1.x86_64.rpm
dnf install ./monrustic-mcp-server-<VERSION>-1.x86_64.rpm
```

### FreeBSD Package
There is a package per FreeBSD major version and architecture (amd64, aarch64); pkg only installs the one built for the running major version and architecture:

```sh
fetch https://github.com/gyptazy/monrustic-mcp-server/releases/download/v<VERSION>/monrustic-mcp-server-<VERSION>-freebsd14-amd64.pkg
pkg add ./monrustic-mcp-server-<VERSION>-freebsd14-amd64.pkg
```

### Manual Installation
When running the Monrustic MCP server on a system that is not officially supported and packaged, you can perform a manual installation. Therefore, simply grab the generic `monrustic-mcp-server-<VERSION>-x86_64-linux.tar.gz` archive and run the following commands:

```sh
wget https://github.com/gyptazy/monrustic-mcp-server/releases/download/v<VERSION>/monrustic-mcp-server-<VERSION>-x86_64-linux.tar.gz
tar xfvz monrustic-mcp-server-<VERSION>-x86_64-linux.tar.gz
cd monrustic-mcp-server-<VERSION>
install -m 0755 monrustic-mcp-server /usr/local/bin/
```

No configuration file is needed. All options are passed as command-line flags or environment variables (see [Configure](#configure)).

### Container Image
The official Monrustic MCP server container image is available for amd64 and arm64 at the following registry:

```
packages.gyptazy.com/gyptazy/monrustic-mcp-server:latest
```

Run it with `-i` (interactive) so the MCP client can communicate via stdio:

```sh
docker run --rm -i \
  -e MONRUSTIC_URL=http://monitoring.example.com:8080 \
  -e MONRUSTIC_API_KEY=mrk_... \
  packages.gyptazy.com/gyptazy/monrustic-mcp-server:latest
```

### From Source
```sh
cargo build --release
```

The binary is `target/release/monrustic-mcp-server`. After building, follow the instructions from the manual installation chapter. Packages are built with [cargo-deb](https://github.com/kornelski/cargo-deb) and [cargo-generate-rpm](https://github.com/cat-in-136/cargo-generate-rpm) (`cargo deb`, `cargo generate-rpm`), the FreeBSD package on FreeBSD with `sh packaging/freebsd/build-pkg.sh` after `cargo build --release`.

### Package Contents
The following file is shipped by the Monrustic MCP server packages:

| Path (Linux) | Path (FreeBSD) | Content |
|---|---|---|
| `/usr/bin/monrustic-mcp-server` | `/usr/local/bin/monrustic-mcp-server` | the MCP server |

## Configure

### Creating an API Key
The MCP server authenticates against Monrustic with a personal API key. API keys are created in the Monrustic web interface and are scoped to a role, so you can grant the MCP server only the permissions it needs.

**1. Open the API key settings.** Log into the Monrustic web interface and click your username in the top-right corner to open your profile. Navigate to **API Keys**.

**2. Create a new key.** Click **New API key**, enter a descriptive name (e.g. `Claude MCP`) and choose the role that matches your intended use:

| Role | What the MCP server can do |
|---|---|
| **Viewer** | All read tools: `get_summary`, `list_hosts`, `get_host`, `list_services`, `get_service`, `get_service_history`, `list_host_groups`, `list_downtimes` |
| **Editor** | Everything a Viewer can do, plus: `trigger_check`, `acknowledge_service`, `unacknowledge_service`, `acknowledge_host`, `unacknowledge_host`, `create_downtime`, `delete_downtime` |
| **Admin** | Everything an Editor can do, plus: `get_alerting_log` |

**3. Copy the key.** The key is shown only once immediately after creation. It starts with `mrk_`. Copy it now — it cannot be retrieved again. If it is lost, delete the old key and create a new one.

> [!CAUTION]
> Treat the API key like a password. Do not commit it to version control. Use an environment variable (`MONRUSTIC_API_KEY`) rather than a command-line argument when running in shared or logged environments.

### Using in MCP Clients
Pass `--url` and `--api-key` as arguments, or use the `MONRUSTIC_URL` and `MONRUSTIC_API_KEY` environment variables.

**Claude Desktop** (`~/Library/Application Support/Claude/claude_desktop_config.json` on macOS, `%APPDATA%\Claude\claude_desktop_config.json` on Windows):

```json
{
  "mcpServers": {
    "monrustic": {
      "command": "/usr/local/bin/monrustic-mcp-server",
      "args": ["--url", "http://localhost:8080", "--api-key", "mrk_..."]
    }
  }
}
```

Using environment variables instead (recommended to keep the key out of the config file):

```json
{
  "mcpServers": {
    "monrustic": {
      "command": "/usr/local/bin/monrustic-mcp-server",
      "args": ["--url", "http://localhost:8080"],
      "env": {
        "MONRUSTIC_API_KEY": "mrk_..."
      }
    }
  }
}
```

**Cursor** (`.cursor/mcp.json` in your project root or `~/.cursor/mcp.json` globally):

```json
{
  "mcpServers": {
    "monrustic": {
      "command": "/usr/local/bin/monrustic-mcp-server",
      "args": ["--url", "http://localhost:8080", "--api-key", "mrk_..."]
    }
  }
}
```

After saving the configuration, restart the client. The Monrustic tools will appear in the assistant's tool list.

## Tools

| Tool | Required role | Description |
|---|---|---|
| `get_summary` | Viewer | Dashboard overview: total counts and per-status breakdown of hosts and services, active problems |
| `list_hosts` | Viewer | All hosts with status, service counts, groups, reachability state and ack/downtime flags |
| `get_host` | Viewer | Full details for one host by ID, including live agent session data |
| `list_services` | Viewer | Services, optionally filtered by `host_id` or `status` (OK / WARNING / CRITICAL / UNKNOWN / PENDING) |
| `get_service` | Viewer | Full details for one service by ID |
| `get_service_history` | Viewer | Check result history for a service (default 24 h, up to 2160 h) |
| `list_host_groups` | Viewer | All host groups with member hosts and aggregate status |
| `list_downtimes` | Viewer | Current and upcoming downtimes with status (scheduled / active / ended) |
| `get_alerting_log` | Admin | Recent alert delivery log with delivery status per channel |
| `trigger_check` | Editor | Run a service check immediately and return the fresh result |
| `acknowledge_service` | Editor | Acknowledge a WARNING / CRITICAL / UNKNOWN service to suppress repeat alerts |
| `unacknowledge_service` | Editor | Remove a service acknowledgement |
| `acknowledge_host` | Editor | Acknowledge a DOWN or UNREACHABLE host |
| `unacknowledge_host` | Editor | Remove a host acknowledgement |
| `create_downtime` | Editor | Schedule a maintenance downtime for a host or service |
| `delete_downtime` | Editor | Cancel a scheduled or active downtime |

All IDs are integers. The `get_summary` tool is the best starting point: it gives the AI a complete health overview from which it can decide which further tools to call.

## Docs
More information and details can be found in the official Monrustic docs at: [monrustic.net/docs](https://monrustic.net/docs).

## License
AGPL-3.0, see [LICENSE](LICENSE).

## Community & Support
Have questions, ideas, or need help with Monrustic?  
There are multiple ways to get support and connect with the community.

[Join the Monrustic Discord server](https://discord.gg/p9UxdMnx) for real-time discussions, help, and exchange with other users.

If you found a bug, want to request a feature, or suggest an improvement, please [create](https://github.com/gyptazy/monrustic-mcp-server/issues) an issue on GitHub. Your feedback is invaluable in making Monrustic better for everyone!

## Author
* [Florian Paul Azim Hoberg (gyptazy)](https://gyptazy.com/monrustic/)
* [monrustic.net](https://monrustic.net)

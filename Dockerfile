# Container image of the Monrustic MCP server.
#
#   docker build -t monrustic-mcp-server .
#
# The MCP server speaks the Model Context Protocol over stdin/stdout and
# translates tool calls into requests against the Monrustic REST API.
# Run it with -i (interactive) so the MCP client can communicate via stdio:
#
#   docker run --rm -i \
#     -e MONRUSTIC_URL=http://monitoring.example.com:8080 \
#     -e MONRUSTIC_API_KEY=mrk_... \
#     monrustic-mcp-server
#
# Or pass arguments directly:
#
#   docker run --rm -i monrustic-mcp-server \
#     --url http://monitoring.example.com:8080 \
#     --api-key mrk_...
#
# Example Claude Desktop configuration:
#
#   "monrustic": {
#     "command": "docker",
#     "args": ["run", "--rm", "-i",
#              "-e", "MONRUSTIC_API_KEY=mrk_...",
#              "monrustic-mcp-server",
#              "--url", "http://monitoring.example.com:8080"]
#   }

FROM rust:1-trixie AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release

FROM debian:trixie-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && groupadd --system --gid 999 monrustic-mcp-server \
    && useradd --system --uid 999 --gid monrustic-mcp-server \
       --home-dir /nonexistent --no-create-home \
       --shell /usr/sbin/nologin monrustic-mcp-server
COPY --from=build /src/target/release/monrustic-mcp-server /usr/bin/monrustic-mcp-server

USER monrustic-mcp-server
ENTRYPOINT ["/usr/bin/monrustic-mcp-server"]

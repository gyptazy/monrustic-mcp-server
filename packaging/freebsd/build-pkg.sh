#!/bin/sh
# Builds the FreeBSD package of the MCP server with pkg-create(8). Run on FreeBSD:
#
#   cargo build --release
#   sh packaging/freebsd/build-pkg.sh [binary] [output directory] [architecture]
#
# The architecture (amd64 or aarch64) is that of the binary, by default the one of this system;
# a binary cross-built for another architecture can be packaged as well. Writes
# monrustic-mcp-server-<version>-freebsd<major>-<arch>.pkg for the FreeBSD major version of
# this system; pkg only installs a package on the major version it was built for.
set -eu

cd "$(dirname "$0")/../.."
bin=${1:-target/release/monrustic-mcp-server}
out=${2:-dist}
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
major=$(freebsd-version -u | cut -d. -f1)
arch=${3:-$(uname -p)}

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
stage=$work/stage

install -d "$stage/usr/local/bin" \
    "$stage/usr/local/share/doc/monrustic-mcp-server"
install -m 0755 "$bin" "$stage/usr/local/bin/monrustic-mcp-server"
install -m 0644 README.md "$stage/usr/local/share/doc/monrustic-mcp-server/README.md"

{
    echo "bin/monrustic-mcp-server"
    echo "share/doc/monrustic-mcp-server/README.md"
} > "$work/plist"

cat > "$work/manifest" <<EOF
name: monrustic-mcp-server
version: "$version"
origin: net/monrustic-mcp-server
comment: "MCP server for the Monrustic monitoring platform"
www: "https://monrustic.net"
maintainer: "gyptazy@gyptazy.com"
prefix: /usr/local
abi: "FreeBSD:$major:$arch"
licenselogic: single
licenses: [AGPLv3]
categories: [net]
desc: <<EOD
Exposes the Monrustic REST API as Model Context Protocol (MCP) tools so that
AI assistants (Claude, Cursor, and any other MCP-capable client) can query and
manage monitored hosts, services, downtimes and alerts via the standard stdio
transport. Requires a running Monrustic server instance.
EOD
messages: [
  { type: install, message: <<EOD
Configure your MCP client to launch monrustic-mcp-server:

  monrustic-mcp-server --url http://<server>:8080 --api-key mrk_...

Or use the MONRUSTIC_URL and MONRUSTIC_API_KEY environment variables.
Create an API key in the Monrustic web interface under Profile -> API Keys.
EOD
  }
]
EOF

mkdir -p "$out"
pkg create -M "$work/manifest" -p "$work/plist" -r "$stage" -o "$work"
mv "$work/monrustic-mcp-server-$version.pkg" "$out/monrustic-mcp-server-$version-freebsd$major-$arch.pkg"
echo "$out/monrustic-mcp-server-$version-freebsd$major-$arch.pkg"

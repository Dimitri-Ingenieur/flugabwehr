#!/usr/bin/env bash
# Baut das Release-Archiv für Linux x86_64 unter dist/.
set -euo pipefail

cd "$(dirname "$0")/.."

VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
NAME="flugabwehr-${VERSION}-linux-x86_64"
DIST="dist"

cargo build --release --locked

STAGE=$(mktemp -d)
trap 'rm -rf "$STAGE"' EXIT

mkdir -p "$DIST" "$STAGE/$NAME"
install -m 755 target/release/flugabwehr "$STAGE/$NAME/flugabwehr"
install -m 644 README.md LICENSE "$STAGE/$NAME/"

tar -C "$STAGE" -czf "$DIST/$NAME.tar.gz" "$NAME"
( cd "$DIST" && sha256sum "$NAME.tar.gz" > "$NAME.tar.gz.sha256" )

echo "$DIST/$NAME.tar.gz"

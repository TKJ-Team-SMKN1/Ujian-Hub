#!/usr/bin/env sh
set -eu

TRUNK_VERSION="0.22.2"
TRUNK_ARCHIVE="trunk-x86_64-unknown-linux-musl.tar.gz"
TRUNK_SHA256="4a90216d93c553f3d8b7401fce0dee588e0fb1eb1c6a379ebac81fabe820f25b"
DOWNLOAD_URL="https://github.com/trunk-rs/trunk/releases/download/v${TRUNK_VERSION}/${TRUNK_ARCHIVE}"
TMP_DIR="${TMPDIR:-/tmp}/ujian-hub-trunk-${TRUNK_VERSION}"
CARGO_BIN="${CARGO_HOME:-$HOME/.cargo}/bin"

mkdir -p "$TMP_DIR" "$CARGO_BIN"
curl --fail --location --silent --show-error "$DOWNLOAD_URL" -o "$TMP_DIR/trunk.tar.gz"
printf '%s  %s\n' "$TRUNK_SHA256" "$TMP_DIR/trunk.tar.gz" | sha256sum --check --status
tar -xzf "$TMP_DIR/trunk.tar.gz" -C "$TMP_DIR"
TRUNK_BIN="$(find "$TMP_DIR" -type f -name trunk -perm -u+x -print -quit)"
test -n "$TRUNK_BIN"
install -m 0755 "$TRUNK_BIN" "$CARGO_BIN/trunk"

if [ -n "${GITHUB_PATH:-}" ]; then
  printf '%s\n' "$CARGO_BIN" >> "$GITHUB_PATH"
fi

"$CARGO_BIN/trunk" --version

#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
version="${STOCKFISH_VERSION:-sf_19}"
archive="stockfish-linux-x86-64-universal.tar.gz"
url="https://github.com/official-stockfish/Stockfish/releases/download/${version}/${archive}"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

curl -fsSL "$url" -o "$tmp/stockfish.tar.gz"
tar -xzf "$tmp/stockfish.tar.gz" -C "$tmp"
mkdir -p "$root/engines"
install -m 0755 "$tmp/stockfish/stockfish-linux-x86-64-universal" "$root/engines/stockfish"
install -m 0644 "$tmp/stockfish/Copying.txt" "$root/engines/Stockfish-Copying.txt"
printf 'Installed %s\n' "$root/engines/stockfish"

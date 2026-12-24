#!/bin/sh
set -eu
cd "$(dirname "$0")"
cargo build --release --locked --target-dir target
mkdir -p "$HOME/.local/bin"
install -m 755 target/release/larpvim "$HOME/.local/bin/larpvim"

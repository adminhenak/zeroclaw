#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")"

echo "=== Building zeroclaw with musl (static binary, no glibc dependency) ==="

# Ensure musl target is installed
rustup target add x86_64-unknown-linux-musl

# Ensure musl tools are installed
if ! command -v x86_64-linux-musl-gcc &>/dev/null; then
    echo "Installing musl-tools..."
    sudo apt-get install -y musl-tools
fi

export CC=x86_64-linux-musl-gcc
export CFLAGS="-U_FORTIFY_SOURCE"

cargo build --release --target x86_64-unknown-linux-musl

echo "=== Build complete! ==="
ls -lh target/x86_64-unknown-linux-musl/release/zeroclaw
file target/x86_64-unknown-linux-musl/release/zeroclaw

echo "=== Deploying to ai001 ==="
scp target/x86_64-unknown-linux-musl/release/zeroclaw ai001:~/.cargo/bin/zeroclaw.new
ssh ai001 "chmod +x ~/.cargo/bin/zeroclaw.new && mv ~/.cargo/bin/zeroclaw ~/.cargo/bin/zeroclaw.bak && mv ~/.cargo/bin/zeroclaw.new ~/.cargo/bin/zeroclaw"
echo "=== Deployed! Testing... ==="
ssh ai001 "zeroclaw --version"

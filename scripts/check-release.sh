#!/bin/sh
# Local validation only. No publishing, remotes or CI dispatch.
set -eu
cargo fmt --check
cargo test --locked
cargo test --no-default-features --locked
cargo test --all-features --locked
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo clippy --locked --all-targets --no-default-features -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --locked --all-features --no-deps
cargo +1.89.0 check --locked
cargo +1.92.0 check --locked --all-features
for feature in native unity flutter react media async mmap indexed; do
    cargo +1.89.0 check --locked --no-default-features --features "$feature"
done
cargo deny --all-features check advisories licenses
if [ -n "${BASELINE:-}" ]; then
    cargo semver-checks --release-type minor --baseline-root "$BASELINE" --default-features
fi
if [ -n "${APK_DIR:-}" ]; then
    cargo run --locked --release --example frameworks -- "$APK_DIR"
    cargo run --locked --release --example studio -- "$APK_DIR"
    cargo run --locked --release --example deep -- "$APK_DIR"
    cargo build --locked --release --bin pulse-inspect
    python3 scripts/verify-golden.py "$APK_DIR" target/release/pulse-inspect
    python3 scripts/verify-studio.py "$APK_DIR" target/release/pulse-inspect
    python3 scripts/verify-native.py "$APK_DIR" target/release/pulse-inspect
    python3 scripts/verify-samples.py "$APK_DIR" target/release/pulse-inspect
fi
cargo package --allow-dirty --locked

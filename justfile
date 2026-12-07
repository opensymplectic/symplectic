default:
    @just --list

build:
    cargo build --all-features

fmt:
    cargo fmt --all

fmt-check:
    cargo fmt --all -- --check

lint:
    cargo clippy --all-targets --all-features -- -D warnings

test:
    cargo test --all-features

doc:
    cargo doc --no-deps --all-features

audit:
    cargo deny check

check: fmt-check lint test doc audit

regression:
    cargo test --release --all-features
    cargo test --release --all-features -- --ignored

package:
    cargo package --all-features

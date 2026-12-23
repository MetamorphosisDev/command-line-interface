set shell := ["pwsh", "-NoProfile", "-Command"]

# Run application
run:
    cargo run

# Build development version
build:
    cargo build

# Build optimized release version
release:
    cargo build --release


# QUALITY CHECKS
# Check formatting without modifying files
fmt:
    cargo fmt --all -- --check

# Run Clippy with strict warnings
lint:
    cargo clippy --all-targets --all-features -- -D warnings -A dead-code

# Check compilation across all targets and features
check:
    cargo check --all-targets --all-features

# Run all tests
test:
    cargo test --all-targets --all-features

# Verify documentation examples
doc:
    cargo doc --no-deps --all-features


# Run every quality check
validate:
    cargo fmt --all
    cargo fmt --all -- --check
    cargo check --all-targets --all-features
    cargo clippy --all-targets --all-features -- -D warnings -A dead-code
    cargo test --all-targets --all-features
    cargo doc --no-deps --all-features

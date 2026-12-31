set shell := ["sh", "-c"]
set windows-shell := ["powershell.exe", "-c"]

[doc('Build every crate')]
build:
    cargo build

[doc('Compile every crate and target without running it')]
check:
    cargo check --workspace --all-targets

[doc('Run the continuous integration pipeline')]
ci:
    cargo +nightly fmt --all --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace

[doc('Format every crate')]
fmt:
    cargo +nightly fmt --all

[doc('Lint every crate with tigerstyle-lsp and clippy, and check the format')]
lint:
    tigerstyle-lsp check crates --format concise
    cargo clippy --workspace --all-targets
    cargo +nightly fmt --all --check

[default]
[doc('List every recipe')]
list:
    @just --list

[doc('Fetch the spec and regenerate crates/rift/src/generated')]
srcgen:
    cargo run --package srcgen
    cargo +nightly fmt --all

[doc('Regenerate crates/rift/src/generated from the spec already fetched')]
srcgen-offline:
    cargo run --package srcgen -- --offline
    cargo +nightly fmt --all

[doc('Run every test suite')]
test:
    cargo test --workspace

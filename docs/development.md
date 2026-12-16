# Development and release

Install stable Rust with rustfmt and Clippy. Run from the repository root.

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-features
cargo build --locked --release
target/release/mcp-lens check fixtures/valid/search.json --strict
```

On Windows use target/release/mcp-lens.exe. Integration tests exercise the built executable through pipes and files. Keep fixtures synthetic and review Cargo.lock changes with the associated manifest change.

Before tagging v0.1.0, confirm the repository namespace and private reporting channel. Verify GitHub runner availability and green CI on Linux and macOS (x86_64 and ARM64) and Windows x86_64. Smoke-test native artifacts with the fixtures. Update the changelog, obtain release approval, tag the verified revision and package each binary with LICENSE, README and SHA-256 checksums. CI only builds and tests.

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

## Release procedure

1. Update Cargo.toml, Cargo.lock, README examples and CHANGELOG.md together. Run `bash scripts/package.sh` after the release build on a supported host. It checks the extracted executable on valid, recursive and invalid inputs.
2. Push through the protected main workflow. Check all five jobs on the intended commit. CI uploads archives and individual checksums for 14 days. Pull requests cannot publish releases.
3. On a clean checkout of that commit, run `bash scripts/collect.sh RUN_ID` with GitHub CLI authenticated. It requires a successful main push and verifies one archive per target in a fresh directory.
4. Review the archives and release notes. With publication approval, use the exact verified SHA as the GitHub release target. Attach all five tar.gz files and SHA256SUMS. Download the published files and verify checksums and tag again.

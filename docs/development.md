# Development and release

Clone the [repository](https://github.com/Systemscommons/mcp-lens) and install stable Rust with rustfmt and Clippy. Run these checks from the repository root before opening a pull request.

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-features
cargo build --locked --release
target/release/mcp-lens check fixtures/valid/search.json --strict
```

On Windows use target/release/mcp-lens.exe. Integration tests exercise the built executable through pipes and files. Keep fixtures synthetic and review Cargo.lock changes with the associated manifest change.

## Publishing a release (maintainers)

1. Update Cargo.toml, Cargo.lock, README examples and CHANGELOG.md together. Run `bash scripts/package.sh` after the release build on a supported host. It checks the extracted executable on valid, recursive and invalid inputs.
2. Merge the reviewed pull request into `main`. Check all five jobs on the resulting push commit. CI uploads archives and individual checksums for 14 days. Pull requests cannot publish releases.
3. On a clean checkout of that commit, run `bash scripts/collect.sh RUN_ID` with GitHub CLI authenticated. It requires a successful main push and verifies one archive per target in a fresh directory.
4. Review the archives and release notes. Use the exact verified SHA as the GitHub release target. Attach all five `.tar.gz` files and `SHA256SUMS`. Download the published files and verify checksums and tag again.

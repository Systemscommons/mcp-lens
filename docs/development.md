# Development and release

Clone the [repository](https://github.com/Systemscommons/mcp-lens) and install rustup. The checked-in toolchain pins Rust, rustfmt, Clippy and the runtime license documentation used in packaging. Run these checks from the repository root before opening a pull request.

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-features
cargo build --locked --release
target/release/mcp-lens check fixtures/valid/search.json --strict
```

On Windows use target/release/mcp-lens.exe. Integration tests exercise the built executable through pipes and files. Keep fixtures synthetic and review Cargo.lock changes with the associated manifest change.

CI also tests Rust 1.88.0, runs the [real-server export walkthrough](exporting.md)
and checks dependencies against the current RustSec advisory database with
`cargo audit --deny warnings` (install `cargo-audit` 0.23.0 with `--locked`).
Python example requirements and their resolved dependencies are separately
checked with `pip-audit -r examples/requirements.txt` (pip-audit 2.10.1).
Scheduled weekly checks detect newly published Rust and Python advisories even without code
changes. GitHub Dependabot alerts/security updates and secret scanning/push
protection are enabled for this public repository.

## Publishing a release (maintainers)

1. Update Cargo.toml, Cargo.lock, README examples and CHANGELOG.md together. With Python 3.9+ available, run `bash scripts/package.sh` after the release build on a supported host. It collects original license/notice texts for every locked dependency and the Rust standard library, validates their inventory, and checks the extracted executable against its bundled valid, recursive and invalid fixtures. `THIRD_PARTY.md` describes the license process.
2. Merge the reviewed pull request into `main`. Require all five native checks, minimum-Rust tests, Rust and Python dependency audits and export example on the resulting push commit. Only after they pass does the separate `attest` job receive OIDC/attestation permissions. Pull requests cannot attest releases. CI archives and signed provenance bundles are retained for 14 days.
3. On a clean checkout of that commit, run `bash scripts/collect.sh RUN_ID` with a current GitHub CLI authenticated. It requires a successful main push, checks every notice inventory, verifies signed attestations against the expected repository, workflow, full commit SHA and `refs/heads/main`, and verifies one archive per target in a fresh directory.
4. Review the archives and release notes. Use the exact verified SHA as the GitHub release target. Attach all five `.tar.gz` files, `SHA256SUMS` and `provenance.json`. Include the full commit SHA and verification command in the release notes. Download the published files into a new directory and repeat checksum, notice-inventory, attestation and tag checks. Preserve the release's original tags and assets; issue a new version for corrections.

Actions are pinned by commit digest; Dependabot proposes updates. The pinned
Rust toolchain improves repeatability, but this workflow does not claim
byte-for-byte reproducible builds or operating-system code signatures.

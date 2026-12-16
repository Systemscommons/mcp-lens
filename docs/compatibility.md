# Compatibility

## Source builds

The minimum supported Rust version is **1.88.0**. CI runs all CLI integration
tests with that version. `Cargo.lock` is committed; use `--locked` to retain the
tested dependency graph. Release builds use **Rust 1.100.1**, pinned with rustfmt,
Clippy and runtime license documentation in `rust-toolchain.toml`.

A linker and the platform's C runtime/development tools are required for source
builds. Python is not needed to run MCP Lens. Packaging needs Python 3.9+;
the optional MCP export helper needs Python 3.11+ and its pinned SDK dependency.

## Prebuilt binaries

| Archive target | Runtime contract | Native CI coverage |
| --- | --- | --- |
| `x86_64-unknown-linux-gnu` | Linux x64 with glibc 2.39+ | Ubuntu 24.04 |
| `aarch64-unknown-linux-gnu` | Linux ARM64 with glibc 2.39+ | Ubuntu 24.04 ARM |
| `x86_64-apple-darwin` | macOS Intel; deployment target 11.0 | macOS 15 Intel |
| `aarch64-apple-darwin` | macOS Apple Silicon; deployment target 11.0 | macOS 26 ARM |
| `x86_64-pc-windows-msvc` | Windows x64, MSVC runtime | Windows Server 2025 |

Every listed runner builds the release executable and runs the integration suite
and extracted-binary smoke checks. The macOS deployment target controls linking;
it is not evidence that older macOS releases have been runtime tested. Likewise,
Windows desktop versions and Linux distributions other than the listed runners
have not been runtime verified. Build from source if your system is outside this
coverage and report reproducible compatibility problems with the OS version.

Linux archives do not target musl/Alpine. Windows ARM64 and 32-bit platforms do
not have native archives. macOS/Windows executables are not platform code-signed
or notarized. GitHub provenance verification is separate from platform trust
prompts and does not change those OS policies.

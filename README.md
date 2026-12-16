# MCP Lens

[![CI](https://github.com/Systemscommons/mcp-lens/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Systemscommons/mcp-lens/actions/workflows/ci.yml)

**Inspect. Validate. Understand.**

MCP Lens checks [Model Context Protocol](https://modelcontextprotocol.io/) tool definitions before they reach a client. Run it on a saved export to find broken schema references, duplicate names, ambiguous descriptions and capabilities that deserve review.

This Rust CLI runs offline. It needs no credentials or running MCP server. Systems Commons maintains MCP Lens independently of the MCP project.

## Quick start

Save this example as `tools.json`.

```json
{
  "tools": [{
    "name": "get_status",
    "description": "Return the current service status.",
    "inputSchema": {"type": "object", "additionalProperties": false}
  }]
}
```

With [MCP Lens installed](#installation), run `mcp-lens check tools.json`.

```text
Tools inspected: 1 | 0 errors | 0 warnings | 0 info | PASSED
```

Remove the `inputSchema` field and the comma before it, then repeat the command. The first tool now fails validation.

```text
ERROR ML002 Missing input schema at "/tools/0" ("get_status")
  Tool lacks inputSchema. Declare inputSchema with type object
Tools inspected: 1 | 1 errors | 0 warnings | 0 info | FAILED
```

## Installation

### Download a binary

Choose an archive and download `SHA256SUMS` from [GitHub Releases](https://github.com/Systemscommons/mcp-lens/releases).

| Platform | Archive name ends in |
| --- | --- |
| macOS, Apple Silicon | `aarch64-apple-darwin.tar.gz` |
| macOS, Intel | `x86_64-apple-darwin.tar.gz` |
| Linux, ARM64 | `aarch64-unknown-linux-gnu.tar.gz` |
| Linux, x64 | `x86_64-unknown-linux-gnu.tar.gz` |
| Windows, x64 | `x86_64-pc-windows-msvc.tar.gz` |

See [compatibility](docs/compatibility.md) for runtime requirements and tested systems. Archives have GitHub build provenance attestations; executables do not have Apple or Windows code signatures. Compare the SHA-256 digest with the entry for the exact filename in `SHA256SUMS` before extracting. Stop if they differ.

For example, on Apple Silicon, run `shasum -a 256 mcp-lens-v0.1.2-aarch64-apple-darwin.tar.gz`. After verifying the digest, extract the archive into a new directory.

```sh
mkdir mcp-lens-bin
tar -xzf mcp-lens-v0.1.2-aarch64-apple-darwin.tar.gz -C mcp-lens-bin
./mcp-lens-bin/mcp-lens --version
```

On Linux use `sha256sum`. On Windows use PowerShell `Get-FileHash -Algorithm SHA256`, extract with `tar -xzf` into an empty directory and run `.\mcp-lens.exe --version` there. Move the executable to a directory on `PATH` to run it from anywhere.

For cryptographic build verification, also download `provenance.json` and use
[GitHub CLI](https://cli.github.com/) with the release's full commit SHA:

```sh
gh attestation verify mcp-lens-v0.1.2-aarch64-apple-darwin.tar.gz --repo Systemscommons/mcp-lens --bundle provenance.json --signer-workflow Systemscommons/mcp-lens/.github/workflows/ci.yml --source-digest RELEASE_COMMIT_SHA --source-ref refs/heads/main --deny-self-hosted-runners
```

The signed bundle binds each archive digest to the repository, workflow and
commit; see [release verification](docs/development.md#publishing-a-release-maintainers).
Keep the bundled [third-party license notices](THIRD_PARTY.md) when redistributing binaries.

### Build from source

Install Rust 1.88+ and a platform linker. The checkout pins the release toolchain
in `rust-toolchain.toml`; rustup installs it automatically. Cargo downloads
dependencies on the first build. Use `cargo +1.88.0` explicitly to build with the
tested minimum version. See [compatibility](docs/compatibility.md).

```sh
git clone https://github.com/Systemscommons/mcp-lens.git
cd mcp-lens
cargo install --locked --path .
mcp-lens check fixtures/valid/search.json
```

To try the CLI without installing it, use `cargo run --locked -- check fixtures/valid/search.json` in the checkout.

## Input and diagnostics

To inspect your own running server, follow the [tested export walkthrough](docs/exporting.md).

Pass a file or `-` for standard input. Each UTF-8 JSON document should represent one server. MCP Lens accepts a tool array, a `tools/list` result with a `tools` array, or a response containing `result.tools`. It reads the first supported array in that order. Combine pages to check for duplicate names across a paginated export.

```sh
mcp-lens check - --format json < fixtures/edge-cases/tree.json
mcp-lens check tools.json --strict
```

The [rule catalog](docs/rules.md) explains the 22 diagnostics. Text output includes suggested fixes. JSON reports contain `tools`, `errors`, `warnings`, `info`, `failed` and `findings`. Each finding includes a rule ID, severity, title, explanation, remediation, tool name when available and a JSON Pointer.

## Use in CI

```sh
mcp-lens check tools.json --format json --fail-on warning > report.json
```

Preserve the command’s exit status when uploading a report. Diagnostics for exit 2 go to standard error.

| Exit | Meaning |
| --- | --- |
| 0 | Inspection passed the selected threshold |
| 1 | Findings reached the failure threshold |
| 2 | Invalid input, arguments or execution failure |

The default threshold is `--fail-on error`. Use either `--strict` or `--fail-on warning` to fail on warnings too. For advisory reports, `--fail-on never` preserves counts and suppresses exit 1. Add `--quiet` to keep totals and omit details. Run `mcp-lens check --help` for all options.

## Scope

MCP Lens inspects JSON Schema draft 2020-12 definitions. It never invokes tools or retrieves references. It cannot verify runtime permissions, evaluate returned instances or establish server safety. Wording checks can miss problems or flag safe tools. Input is capped at 4 MiB. See [inspection details and limits](docs/architecture.md).

## Community

[Report a bug or suggest a feature](https://github.com/Systemscommons/mcp-lens/issues/new/choose). For vulnerabilities, use [private reporting](SECURITY.md).

- [Contributing](CONTRIBUTING.md) and [development setup](docs/development.md)
- [Code of conduct](CODE_OF_CONDUCT.md)
- [Roadmap](ROADMAP.md) and [changelog](CHANGELOG.md)

MCP Lens is licensed under the [Apache License 2.0](LICENSE).

# MCP Lens

[![CI](https://github.com/Systemscommons/mcp-lens/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Systemscommons/mcp-lens/actions/workflows/ci.yml)

**Inspect. Validate. Understand.**

MCP Lens is an independent Systems Commons Rust CLI for inspecting Model Context Protocol tool exports. Catch broken schemas before clients load them, find ambiguous descriptions and review unusually broad capabilities in CI. Inspection runs locally without a server, credentials or model. This project has no official MCP affiliation.

## Install and try it

### Prebuilt CLI

Download the matching archive and SHA256SUMS from [GitHub Releases](https://github.com/Systemscommons/mcp-lens/releases/latest). Choose aarch64 for Apple Silicon or Linux ARM64, x86_64 for Intel Macs, Linux x64 or Windows x64. Linux builds target glibc. Archives are unsigned.

For example, on Apple Silicon, compare the printed digest with the archive entry in SHA256SUMS before extracting. Stop if they differ.

```sh
shasum -a 256 mcp-lens-v0.1.0-aarch64-apple-darwin.tar.gz
mkdir mcp-lens-bin
tar -xzf mcp-lens-v0.1.0-aarch64-apple-darwin.tar.gz -C mcp-lens-bin
./mcp-lens-bin/mcp-lens --version
```

On Linux use `sha256sum`. On Windows use PowerShell `Get-FileHash -Algorithm SHA256`, extract with `tar -xzf` into an empty directory and run `.\mcp-lens.exe --version`. Move the executable to a directory on PATH to use it from anywhere.

### Build from source

```sh
git clone https://github.com/Systemscommons/mcp-lens.git
cd mcp-lens
```

From this checkout with stable Rust and a platform linker installed, run

```sh
cargo install --locked --path .
mcp-lens check fixtures/valid/search.json
mcp-lens check - --format json < fixtures/edge-cases/tree.json
mcp-lens check fixtures/invalid/delete.json --strict
```

The first build downloads dependencies. For a checkout-only run use `cargo run --locked -- check fixtures/valid/search.json`. The last install example intentionally exits 1. Its report ends with

```text
ERROR ML002 Missing input schema at "/0" ("delete_all")
  Tool lacks inputSchema. Declare inputSchema with type object
Tools inspected: 1 | 1 errors | 2 warnings | 1 info | FAILED
```

## Input

Pass a file or `-` for stdin. Supply one UTF-8 JSON document containing an array of tools, a tools/list result like this one, or a response with the array under `result.tools`.

```json
{"tools":[{"name":"get_status","description":"Return the service status.","inputSchema":{"type":"object","additionalProperties":false}}]}
```

Each export represents one server. Combine pages before checking for duplicate names. Lens reads the first supported array and ignores envelope metadata.

## Checks and CI

The [rule catalog](docs/rules.md) covers tool structure, naming, description quality, input and output schemas, references and capability hints. See the [architecture](docs/architecture.md) for scope and limits.

```sh
mcp-lens check tools.json --format json --fail-on warning > report.json
```

Keep the command's exit status when uploading the report. Exit 0 means the configured threshold passed, 1 means findings failed it and 2 means invalid input, arguments or execution failure. Diagnostics for exit 2 go to stderr.

- Default `--format text` prints findings and totals. JSON includes tools, errors, warnings, info, failed and findings. Each finding has rule, severity, title, explanation, remediation, tool and pointer.
- Default `--fail-on error` fails on errors. Use `--strict` or `--fail-on warning` for warnings too. Choose one. `--fail-on never` preserves counts and suppresses exit 1.
- `--quiet` keeps totals and omits details (empty findings array in JSON). Use `--help`, `check --help` or `--version` for discovery.

## Limits

Static wording checks can miss problems or flag safe tools. Lens cannot establish runtime safety, test server behavior or validate returned instances. It never invokes tools or fetches references. Non-fragment URI references and dynamic scope require separate review. Only draft 2020-12 is inspected. Input is capped at 4 MiB.

See the [roadmap](ROADMAP.md), [code of conduct](CODE_OF_CONDUCT.md), [Contributing](CONTRIBUTING.md), [Development](docs/development.md), [Security](SECURITY.md) and [Changelog](CHANGELOG.md). Licensed under [Apache 2.0](LICENSE).

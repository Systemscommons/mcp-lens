# MCP Lens

**Inspect. Validate. Understand.**

MCP Lens is an independent Systems Commons Rust CLI for inspecting Model Context Protocol tool exports. Catch broken schemas before clients load them, find ambiguous descriptions and review unusually broad capabilities in CI. Inspection runs locally without a server, credentials or model. This project has no official MCP affiliation.

## Install and try it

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

Static wording checks can miss problems or flag safe tools. Lens cannot establish runtime safety, test server behavior or validate returned instances. It never invokes tools or fetches references. External and complex references require separate review. Only draft 2020-12 is inspected. Input is capped at 4 MiB.

See [Contributing](CONTRIBUTING.md), [Development](docs/development.md), [Security](SECURITY.md) and [Changelog](CHANGELOG.md). Licensed under [Apache 2.0](LICENSE).

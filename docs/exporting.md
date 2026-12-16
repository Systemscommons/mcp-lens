# Export tools from a running server

MCP Lens reads saved JSON. To obtain it, a separate MCP client must connect to a
server and request `tools/list`. This walkthrough uses the official Python MCP
SDK, pinned in [examples/requirements.txt](../examples/requirements.txt).

The export step starts the server command you supply. Choose a server you trust
and use only the credentials and permissions it needs. It initializes a session
and lists tools; it does not call any tools. The Rust inspector itself stays
offline and never starts a server.

## Try a real server locally

From a repository checkout, with Python 3.11+ and MCP Lens installed:

```sh
python3 -m venv .venv
.venv/bin/python -m pip install -r examples/requirements.txt
.venv/bin/python examples/export_tools.py -- .venv/bin/python examples/demo_server.py > tools.json
mcp-lens check tools.json --strict
```

On Windows, run the following in **Command Prompt (`cmd.exe`)** so redirection
preserves UTF-8 instead of Windows PowerShell 5.1's UTF-16 default:

```bat
python -m venv .venv
.venv\Scripts\python.exe -m pip install -r examples\requirements.txt
.venv\Scripts\python.exe examples\export_tools.py -- .venv\Scripts\python.exe examples\demo_server.py > tools.json
mcp-lens check tools.json --strict
```

The server advertises `get_status`. A successful strict inspection exits 0.
The SDK may supply optional fields and output schemas; the complete original
tool definitions remain in the export. The helper sends the listing request
directly through the session so the SDK's high-level tool-policy filters do not
remove definitions before inspection. The SDK still validates protocol message
shapes; for a server with malformed tool metadata, save its original JSON
response with a debugging client instead. This walkthrough runs in CI.

## Export your own stdio server

Replace the command following `--` with the command and arguments you normally
use to launch your server. Configure its environment locally before exporting;
do not put tokens in a command committed to source control. For example:

```sh
.venv/bin/python examples/export_tools.py -- /absolute/path/to/your-server --config /path/to/local-config.json > tools.json
mcp-lens check tools.json --format json --fail-on warning > report.json
```

The exporter follows every `nextCursor` so MCP Lens can detect duplicate names
across pages. It rejects repeated cursors, more than 4096 tools, exports over
4 MiB, and sessions exceeding 30 seconds. A failed export exits nonzero; do not
inspect or publish its output. Server logs go to stderr, separately from JSON.

The helper supports stdio. For HTTP servers, use a trusted MCP client that
supports your server's transport and authentication, save each `tools/list`
result, and combine the `tools` arrays from all pages into one `{"tools": [...]}`
document. Do not copy tokens or full client configuration into the export.
Tool descriptions and schema defaults can still contain private information;
review exports and reports before sharing them.

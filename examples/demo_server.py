"""A real stdio MCP server for the export walkthrough; no external services."""

from mcp.server.mcpserver import MCPServer

mcp = MCPServer("MCP Lens walkthrough")


@mcp.tool()
def get_status() -> str:
    """Return the current demonstration service status."""
    return "ready"


if __name__ == "__main__":
    mcp.run(transport="stdio")

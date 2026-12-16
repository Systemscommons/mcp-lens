"""Export all tools from a trusted stdio MCP server without calling any tool."""

import asyncio
import json
import os
import sys

from mcp import ClientSession, StdioServerParameters
from mcp.client.stdio import stdio_client
from mcp.types import ListToolsRequest, ListToolsResult, PaginatedRequestParams


async def export(arguments):
    # Forward the caller's environment for locally configured servers. Neither
    # environment values nor server stderr are included in the exported JSON.
    server = StdioServerParameters(command=arguments[0], args=arguments[1:], env=dict(os.environ))
    tools, seen = [], set()
    async with asyncio.timeout(30):
        async with stdio_client(server) as (read, write):
            async with ClientSession(read, write) as session:
                await session.initialize()
                cursor = None
                while True:
                    # Preserve the listing before the SDK's high-level client
                    # applies its own policy filters to advertised tools.
                    result = await session.send_request(
                        ListToolsRequest(params=PaginatedRequestParams(cursor=cursor)),
                        ListToolsResult,
                    )
                    tools.extend(tool.model_dump(by_alias=True, exclude_none=True) for tool in result.tools)
                    if len(tools) > 4096:
                        raise ValueError("Export exceeds MCP Lens's 4096-tool limit")
                    cursor = result.next_cursor
                    if not cursor:
                        break
                    if cursor in seen:
                        raise ValueError("Server repeated a pagination cursor")
                    seen.add(cursor)
    document = json.dumps({"tools": tools}, indent=2, ensure_ascii=False) + "\n"
    if len(document.encode("utf-8")) > 4 * 1024 * 1024:
        raise ValueError("Export exceeds MCP Lens's 4 MiB limit")
    return document


if __name__ == "__main__":
    args = sys.argv[1:]
    if args[:1] == ["--"]:
        args = args[1:]
    if not args:
        sys.exit("Usage: export_tools.py -- COMMAND [ARG ...] (Python 3.11+)")
    try:
        # Write only a complete successful export to stdout.
        sys.stdout.write(asyncio.run(export(args)))
    except Exception as error:
        sys.exit(f"Export failed: {error}")

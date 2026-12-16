"""Exercise pagination and failure handling without executing a server command."""

from contextlib import asynccontextmanager
import json
import unittest
from unittest.mock import AsyncMock, patch

from mcp.types import ListToolsResult, Tool

import export_tools


class ExportTests(unittest.IsolatedAsyncioTestCase):
    async def run_export(self, pages):
        session = AsyncMock()
        session.list_tools.side_effect = pages

        @asynccontextmanager
        async def transport(_server):
            yield (None, None)

        @asynccontextmanager
        async def client(_read, _write):
            yield session

        with patch.object(export_tools, "stdio_client", transport), patch.object(export_tools, "ClientSession", client):
            result = await export_tools.export(["unused-server-command"])
        return result, session

    async def test_all_pages_preserve_tool_definitions(self):
        first = Tool(name="first", description="Read the first value.", inputSchema={"type": "object"})
        second = Tool(name="second", description="Read the second value.", inputSchema={"type": "object"})
        raw, session = await self.run_export([
            ListToolsResult(tools=[first], nextCursor="page2"),
            ListToolsResult(tools=[second]),
        ])
        self.assertEqual(json.loads(raw)["tools"], [
            first.model_dump(by_alias=True, exclude_none=True),
            second.model_dump(by_alias=True, exclude_none=True),
        ])
        self.assertEqual([call.kwargs for call in session.list_tools.call_args_list], [
            {"cursor": None}, {"cursor": "page2"},
        ])

    async def test_repeated_cursor_fails(self):
        with self.assertRaisesRegex(ValueError, "repeated"):
            await self.run_export([
                ListToolsResult(tools=[], nextCursor="same"),
                ListToolsResult(tools=[], nextCursor="same"),
            ])

    async def test_too_many_tools_fails(self):
        tool = Tool(name="example", inputSchema={"type": "object"})
        with self.assertRaisesRegex(ValueError, "4096"):
            await self.run_export([ListToolsResult(tools=[tool] * 4097)])


if __name__ == "__main__":
    unittest.main()

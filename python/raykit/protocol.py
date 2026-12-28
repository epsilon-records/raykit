"""MCP stdio transport. Only the protocol writes to stdout."""

import asyncio
import base64
import json

from mcp import types
from mcp.server import Server
from mcp.server.stdio import stdio_server
from pydantic import ValidationError

from . import Preview, RenderError, scenes

server = Server("raykit")


# The render schema comes from Preview, so MCP and HTTP accept the same requests.
@server.list_tools()
async def tools():
    return [
        types.Tool(
            name="list_scenes",
            description="List bundled scene IDs",
            inputSchema={
                "type": "object",
                "properties": {},
                "additionalProperties": False,
            },
        ),
        types.Tool(
            name="render",
            description="Render a bundled scene as JPEG",
            inputSchema=Preview.model_json_schema(),
        ),
    ]


# An exception raised here reaches the client as a result marked as an error.
@server.call_tool()
async def call(name, arguments):
    try:
        if name == "list_scenes" and not arguments:
            return [types.TextContent(type="text", text=json.dumps(scenes()))]
        if name == "render":
            request = Preview.model_validate(arguments)
            # The render blocks, so run it in a thread and keep answering protocol messages.
            data = await asyncio.to_thread(request.jpeg)
            return [
                types.ImageContent(
                    type="image",
                    mimeType="image/jpeg",
                    data=base64.b64encode(data).decode("ascii"),
                )
            ]
        raise RenderError("invalid_request")
    except ValidationError:
        raise RenderError("invalid_request") from None


async def serve():
    """Serve one client on stdin and stdout. Fails early if no renderer is installed."""
    scenes()
    async with stdio_server() as (reader, writer):
        await server.run(reader, writer, server.create_initialization_options())


def main():
    """Entry point of `raykit-mcp`."""
    asyncio.run(serve())

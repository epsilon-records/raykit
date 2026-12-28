"""Check that the SDK, CLI, HTTP, terminal and MCP interfaces agree.

Run against installed Python wheel and ray-tracer executable, from the repository root.
"""

import asyncio
import base64
import io
import json
import os
import subprocess
import tempfile
from datetime import UTC, datetime, timedelta
from email.utils import parsedate_to_datetime
from pathlib import Path

import raykit
from fastapi.testclient import TestClient
from mcp import ClientSession, StdioServerParameters
from mcp.client.stdio import stdio_client
from openapi_spec_validator import validate
from PIL import Image
from raykit.api import app

# A small valid request, and invalid ones that every interface must refuse.
params = {"scene": "sphere", "width": 24, "height": 12}
bad = [
    {"scene": "../LICENSE"},
    {"scene": "sphere", "output": "file.jpg"},
    {"scene": "sphere", "width": True},
    {"scene": "sphere", "height": 513},
    {"scene": "sphere", "width": 0},
    {"scene": "sphere", "obj": "/etc/passwd"},
]


async def check_mcp(names, data):
    """Start `raykit-mcp` and compare its answers with the other interfaces."""
    async with (
        stdio_client(StdioServerParameters(command="raykit-mcp")) as streams,
        ClientSession(*streams) as client,
    ):
        await client.initialize()
        assert {t.name for t in (await client.list_tools()).tools} == {
            "list_scenes",
            "render",
        }
        assert (
            json.loads((await client.call_tool("list_scenes", {})).content[0].text)
            == names
        )
        for request in bad:
            assert (await client.call_tool("render", request)).isError
        result = await client.call_tool("render", params)
        assert not result.isError, result
        assert result.content[0].mimeType == "image/jpeg"
        assert base64.b64decode(result.content[0].data) == data


def check_versions(client, schema, names):
    """Check the version headers and that the old paths still work until their sunset."""
    api = schema["info"]["version"]
    current = client.get("/v1/version")
    assert current.json() == {"api": api, "major": "v1", "package": "0.1.0"}
    assert api.split(".")[0] == "1"
    responses = (
        current,
        client.get("/v1/missing"),
        client.post("/v1/render", content="{}"),
        client.post("/v1/render", json={"scene": "x" * 4096}),
    )
    assert [r.status_code for r in responses] == [200, 404, 415, 413]
    for response in responses:
        assert response.headers["x-api-version"] == api
        assert "deprecation" not in response.headers
    old = client.get("/scenes"), client.post("/render", json=params)
    assert old[0].json() == names
    assert old[1].content == client.post("/v1/render", json=params).content
    for path, response in zip(("/scenes", "/render"), old, strict=True):
        assert response.status_code == 200
        assert response.headers["x-api-version"] == api
        since = int(response.headers["deprecation"].removeprefix("@"))
        sunset = parsedate_to_datetime(response.headers["sunset"])
        assert sunset - datetime.fromtimestamp(since, UTC) >= timedelta(days=365)
        assert f'</v1{path}>; rel="successor-version"' in response.headers["link"]
    # Discovery stays unversioned.
    assert "x-api-version" not in client.get("/openapi.json").headers


def check_key(client, schema, names):
    """Check that a configured key protects both sets of paths but not the discovery pages."""
    assert schema["components"]["securitySchemes"]["ApiKey"]["scheme"] == "bearer"
    for path, method in (("scenes", "get"), ("render", "post")):
        security = schema["paths"][f"/v1/{path}"][method]["security"]
        assert {} in security and {"ApiKey": []} in security
    os.environ["RAYKIT_API_KEY"] = "test-key"
    try:
        for path in ("/v1/scenes", "/scenes"):
            for value in (None, "Bearer wrong", "Bearer é", "Basic test-key"):
                sent = {"Authorization": value.encode()} if value else {}
                response = client.get(path, headers=sent)
                assert response.status_code == 401
                assert response.json() == {"error": "unauthorized"}
                assert response.headers["www-authenticate"] == "Bearer"
            allowed = client.get(path, headers={"Authorization": "Bearer test-key"})
            assert allowed.json() == names
        assert client.post("/v1/render", json=params).status_code == 401
        assert client.get("/v1/version").status_code == 200
        assert client.get("/openapi.json").status_code == 200
    finally:
        del os.environ["RAYKIT_API_KEY"]
    for path in ("/docs", "/docs/docs.js", "/docs/style.css"):
        page = client.get(path)
        assert page.status_code == 200
        assert "script-src 'self'" in page.headers["content-security-policy"]
    assert client.get("/docs/other.js").status_code == 422


def main():
    """Compare everything with the published contract and with the bytes of the CLI."""
    client = TestClient(app, base_url="http://localhost")
    schema = client.get("/openapi.json").json()
    validate(schema)
    responses = schema["paths"]["/v1/render"]["post"]["responses"]
    for code, response in responses.items():
        assert list(response["content"]) == [
            "image/jpeg" if code == "200" else "application/json"
        ]
    assert schema == json.loads(Path("docs/openapi.json").read_text())
    names = list(raykit.scenes())
    assert set(schema["paths"]) == {"/v1/scenes", "/v1/render", "/v1/version"}
    assert client.get("/v1/scenes").json() == names
    check_versions(client, schema, names)
    check_key(client, schema, names)
    data = raykit.render(**params)
    image = Image.open(io.BytesIO(data))
    image.load()
    assert image.size == (24, 12) and image.format == "JPEG"
    assert data == subprocess.check_output(
        ["ray-tracer", "preview", "sphere", "24", "12"]
    )
    response = client.post("/v1/render", json=params)
    assert (
        response.headers["content-type"] == "image/jpeg" and response.content == data
    ), response.text[:100]
    for request in bad:
        result = client.post("/v1/render", json=request)
        assert result.status_code == 422 and result.json() == {
            "error": "invalid_request"
        }
    assert client.post("/v1/render", json={"scene": "x" * 4096}).status_code == 413
    assert client.post("/v1/render", content="{}").status_code == 415
    with tempfile.TemporaryDirectory() as folder:
        subprocess.run(
            ["raykit-tui"],
            cwd=folder,
            input=f"{names.index('sphere') + 1}\n24\n12\nq\n",
            text=True,
            check=True,
            stdout=subprocess.PIPE,
        )
        assert Path(folder, "sphere-24x12.jpg").read_bytes() == data
    asyncio.run(check_mcp(names, data))
    print("OpenAPI, SDK, CLI, HTTP, terminal and MCP passed")


if __name__ == "__main__":
    main()

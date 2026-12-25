"""Loopback HTTP server."""

import os
import secrets
from importlib.metadata import version
from pathlib import Path
from typing import Annotated, Literal

import uvicorn
from fastapi import APIRouter, Depends, FastAPI, Request, Response
from fastapi.exceptions import RequestValidationError
from fastapi.responses import FileResponse, JSONResponse
from fastapi.security import HTTPAuthorizationCredentials, HTTPBearer
from pydantic import BaseModel
from starlette.middleware.trustedhost import TrustedHostMiddleware

from . import Preview, RenderError, scenes

# The contract version. See docs/api-versioning.md before changing it.
API_VERSION = "1.1.0"
POLICY = "https://github.com/epsilon-records/raykit/blob/master/docs/api-versioning.md"
# Paths that predate /v1. They keep working until the sunset date.
LEGACY = {"/scenes", "/render"}
DEPRECATED = "@1798070400"  # 2026-12-24
SUNSET = "Fri, 24 Dec 2027 00:00:00 GMT"

# The built-in documentation pages are off. /docs below serves RayKit's own page.
app = FastAPI(title="RayKit", version=API_VERSION, docs_url=None, redoc_url=None)
v1 = APIRouter()
# Refusing other Host headers stops a website from reaching this server by DNS rebinding.
app.add_middleware(TrustedHostMiddleware, allowed_hosts=["localhost", "127.0.0.1"])


# Comments and not docstrings from here on, because FastAPI publishes the docstrings of
# models and routes in docs/openapi.json.
class Error(BaseModel):
    error: str


class Version(BaseModel):
    api: str
    major: Literal["v1"]
    package: str


class Unauthorized(Exception):
    """The request lacks the configured API key."""


# Every error has the same body: {"error": CODE}.
def failure(code, status):
    return JSONResponse({"error": code}, status_code=status)


# With auto_error off, a missing key reaches authorize, which decides if one is needed.
bearer = HTTPBearer(
    auto_error=False,
    scheme_name="ApiKey",
    description="Required only when the server was started with RAYKIT_API_KEY.",
)


# Raise Unauthorized unless the key matches or none is configured. The environment is read
# for each request. compare_digest takes the same time wherever the keys differ.
def authorize(
    sent: Annotated[HTTPAuthorizationCredentials | None, Depends(bearer)],
):
    key = os.environ.get("RAYKIT_API_KEY", "")
    if key and not (
        sent and secrets.compare_digest(sent.credentials.encode(), key.encode())
    ):
        raise Unauthorized


# The empty entry marks the key as optional in the contract.
protected = {
    "dependencies": [Depends(authorize)],
    "openapi_extra": {"security": [{}]},
}


# Refuse a POST that is not JSON (415) or is larger than 4096 bytes (413). The bytes
# are counted as they arrive, so this does not depend on Content-Length.
@app.middleware("http")
async def limit(request: Request, call_next):
    if request.method == "POST":
        if (
            request.headers.get("content-type", "").split(";")[0].strip().lower()
            != "application/json"
        ):
            return failure("invalid_request", 415)
        size = 0
        chunks = []
        async for part in request.stream():
            size += len(part)
            if size > 4096:
                return failure("invalid_request", 413)
            chunks.append(part)
        # The stream can be read only once, so keep the body for the route to parse.
        request._body = b"".join(chunks)
    return await call_next(request)


# Registered last, so it also labels responses that other middleware returns early.
@app.middleware("http")
async def label(request: Request, call_next):
    response = await call_next(request)
    path = request.url.path
    if path in LEGACY or path.startswith("/v1/"):
        response.headers["X-API-Version"] = API_VERSION
    if path in LEGACY:
        response.headers["Deprecation"] = DEPRECATED
        response.headers["Sunset"] = SUNSET
        response.headers["Link"] = (
            f'</v1{path}>; rel="successor-version", <{POLICY}>; rel="deprecation"'
        )
    return response


# Hide the validation details, which would repeat the client's input.
@app.exception_handler(RequestValidationError)
async def invalid(request, exc):
    return failure("invalid_request", 422)


@app.exception_handler(Unauthorized)
async def unauthorized(request, exc):
    response = failure("unauthorized", 401)
    response.headers["WWW-Authenticate"] = "Bearer"
    return response


# 504 when the render took too long, 503 when it cannot run now.
@app.exception_handler(RenderError)
async def failed(request, exc):
    return failure(str(exc), 504 if str(exc) == "timeout" else 503)


errors = {status: {"model": Error} for status in (401, 503, 504)}


@v1.get("/scenes", responses=errors, **protected)
def catalog() -> list[str]:
    """List the scene IDs that render accepts."""
    return list(scenes())


class JPEG(Response):
    media_type = "image/jpeg"


@v1.post(
    "/render",
    response_class=Response,
    responses={
        **errors,
        200: {
            "content": {
                "image/jpeg": {"schema": {"type": "string", "format": "binary"}}
            }
        },
        **{status: {"model": Error} for status in (413, 415, 422)},
    },
    **protected,
)
def render(request: Preview) -> Response:
    """Render a bundled scene as a JPEG."""
    return JPEG(request.jpeg())


@v1.get("/version")
def api_version() -> Version:
    """Report the API and package versions. Never needs a key."""
    return Version(api=API_VERSION, major="v1", package=version("epsilon-raykit"))


app.include_router(v1, prefix="/v1")
# Aliases rather than redirects, because many clients do not follow a 308.
app.add_api_route("/scenes", catalog, include_in_schema=False, **protected)
app.add_api_route(
    "/render", render, methods=["POST"], include_in_schema=False, **protected
)

DOCS = Path(__file__).parent / "docs"
# The page handles an API key. Allow only its own script and style, and calls to this server.
DOCS_HEADERS = {
    "Cache-Control": "no-store",
    "Content-Security-Policy": "default-src 'none'; script-src 'self'; "
    "style-src 'self'; connect-src 'self'; img-src blob:; base-uri 'none'; "
    "form-action 'none'; frame-ancestors 'none'",
    "Referrer-Policy": "no-referrer",
    "X-Content-Type-Options": "nosniff",
}


@app.get("/docs", include_in_schema=False)
def docs():
    return FileResponse(DOCS / "index.html", headers=DOCS_HEADERS)


# The Literal type is the allowlist: any other name gets a 422 and no file is read.
@app.get("/docs/{name}", include_in_schema=False)
def docs_asset(name: Literal["docs.js", "style.css"]):
    return FileResponse(DOCS / name, headers=DOCS_HEADERS)


def main():
    """Serve on 127.0.0.1:8000. Listing the scenes first fails early without a renderer."""
    scenes()
    uvicorn.run(app, host="127.0.0.1", port=8000, limit_concurrency=16)

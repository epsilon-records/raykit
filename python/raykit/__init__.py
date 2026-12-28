"""Local RayKit SDK. Install the matching ray-tracer executable on PATH."""

import subprocess
from functools import lru_cache
from threading import BoundedSemaphore

from pydantic import BaseModel, ConfigDict, Field, ValidationError, field_validator

# One render at a time per process. A second one fails at once with `busy`
# instead of waiting.
_slot = BoundedSemaphore(1)


class RenderError(RuntimeError):
    # Codes raised here: timeout, renderer_unavailable, busy and invalid_request.
    """Stable error code shared by the SDK and servers."""


def _run(*args: str) -> bytes:
    """Run the `ray-tracer` executable from PATH and return its stdout.

    Raises `RenderError` with `timeout` after 30 seconds, or `renderer_unavailable` if the
    program is missing or fails. Its stderr is dropped, so no local detail reaches a client.
    """
    try:
        return subprocess.run(
            ["ray-tracer", *args],
            check=True,
            stdout=subprocess.PIPE,
            stderr=subprocess.DEVNULL,
            timeout=30,
        ).stdout
    except subprocess.TimeoutExpired:
        raise RenderError("timeout") from None
    except (OSError, subprocess.CalledProcessError):
        raise RenderError("renderer_unavailable") from None


# Cached for the life of the process, because the list is compiled into the executable.
# A failure is not cached.
@lru_cache(maxsize=1)
def scenes() -> tuple[str, ...]:
    """Return all bundled scene identifiers."""
    return tuple(_run("scenes").decode().splitlines())


# The one definition of a valid request, shared by the SDK, HTTP and MCP. This is a comment
# and not a docstring because Pydantic would publish a docstring in both schemas.
# Unknown fields and loosely typed values such as "160" or true are refused.
class Preview(BaseModel):
    model_config = ConfigDict(extra="forbid", strict=True)
    scene: str = Field(max_length=64, examples=["sphere"])
    # Sizes are in pixels.
    width: int = Field(default=160, ge=1, le=512)
    height: int = Field(default=90, ge=1, le=512)

    # The value goes on a command line, so only known IDs may pass.
    @field_validator("scene")
    @classmethod
    def known(cls, value: str) -> str:
        if value not in scenes():
            raise ValueError("unknown scene")
        return value

    # Return the JPEG bytes or raise RenderError.
    def jpeg(self) -> bytes:
        if not _slot.acquire(blocking=False):
            raise RenderError("busy")
        try:
            return _run("preview", self.scene, str(self.width), str(self.height))
        finally:
            _slot.release()


def render(scene: str, width: int = 160, height: int = 90) -> bytes:
    """Return a JPEG or raise RenderError."""
    try:
        return Preview(scene=scene, width=width, height=height).jpeg()
    except ValidationError:
        raise RenderError("invalid_request") from None

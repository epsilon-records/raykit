"""Drive the API reference page in Chromium against a real server.

Needs Playwright, the installed `raykit-api` and a free port 8000.
"""

import os
import socket
import subprocess
import time
import urllib.request

from playwright.sync_api import expect, sync_playwright

BASE = "http://127.0.0.1:8000"
KEY = "test-key-for-docs"


def refuse(code):
    """Return a route handler that answers with an error status and a wait of 7 seconds."""
    return lambda route: route.fulfill(
        status=code, headers={"Retry-After": "7"}, json={"error": "test"}
    )


def check(page):
    """Use the page as a reader would and check that the key does not leak."""
    seen = []
    page.on("request", lambda request: seen.append(request))
    logs = []
    page.on("console", lambda message: logs.append(message.text))
    page.goto(BASE + "/docs")
    scenes = page.get_by_role("region", name="GET /v1/scenes")
    render = page.get_by_role("region", name="POST /v1/render")
    field = page.get_by_label("API key")
    status = page.locator("#key-status")
    expect(field).to_have_attribute("type", "password")
    expect(status).to_have_text("No key set.")

    scenes.get_by_role("button", name="Send request").click()
    expect(scenes.get_by_role("status")).to_contain_text("401")
    expect(scenes.get_by_role("status")).to_contain_text("needs a valid API key")

    field.fill(KEY)
    page.get_by_role("button", name="Use key").click()
    expect(status).to_have_text("Key set for this tab.")
    expect(field).to_have_value("")
    scenes.get_by_role("button", name="Send request").click()
    expect(scenes.get_by_role("status")).to_contain_text('"sphere"')
    render.get_by_role("button", name="Send request").click()
    image = render.get_by_role("img", name="Rendered preview")
    expect(image).to_be_visible()
    assert image.evaluate("i => i.decode().then(() => i.naturalWidth)") == 160

    for code, text in (
        (402, "Payment is required"),
        (403, "not allowed"),
        (429, "The server asks for 7 seconds."),
    ):
        page.route(
            "**/v1/scenes",
            refuse(code),
        )
        scenes.get_by_role("button", name="Send request").click()
        expect(scenes.get_by_role("status")).to_contain_text(text)
        page.unroute("**/v1/scenes")

    # A connection lost after the headers must not leave the button disabled.
    page.evaluate("""() => {
        const real = window.fetch;
        window.fetch = async () => {
            window.fetch = real;
            return new Response(new ReadableStream({ start: (c) => c.error() }));
        };
    }""")
    scenes.get_by_role("button", name="Send request").click()
    expect(scenes.get_by_role("status")).to_contain_text("ended early")
    expect(scenes.get_by_role("button", name="Send request")).to_be_enabled()

    # The key reaches this server's Authorization header and nothing else.
    assert KEY not in page.content() + page.url + "".join(logs)
    stored = "localStorage.length + sessionStorage.length + document.cookie.length"
    assert page.evaluate(stored) == 0
    for request in seen:
        assert request.url.startswith((BASE, "blob:" + BASE))
        assert KEY not in request.url + (request.post_data or "")

    page.get_by_role("button", name="Clear key").click()
    expect(status).to_have_text("No key set.")
    scenes.get_by_role("button", name="Send request").click()
    expect(scenes.get_by_role("status")).to_contain_text("401")
    assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")


def main():
    """Start a server that needs a key and check a wide and a narrow window."""
    with socket.socket() as probe:
        if probe.connect_ex(("127.0.0.1", 8000)) == 0:
            raise SystemExit("Port 8000 is in use. Stop that server first.")
    server = subprocess.Popen(["raykit-api"], env=os.environ | {"RAYKIT_API_KEY": KEY})
    try:
        for attempt in range(60):
            try:
                urllib.request.urlopen(BASE + "/v1/version", timeout=2).close()
                assert server.poll() is None, "raykit-api exited"
                break
            except OSError:
                if attempt == 59 or server.poll() is not None:
                    raise
                time.sleep(0.5)
        with sync_playwright() as playwright:
            browser = playwright.chromium.launch()
            for width in (1280, 390):
                check(browser.new_page(viewport={"width": width, "height": 844}))
            browser.close()
    finally:
        server.terminate()
        server.wait()
    print("API reference passed")


if __name__ == "__main__":
    main()

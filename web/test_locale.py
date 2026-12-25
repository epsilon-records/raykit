"""Check language routing in Chromium. Run after web/check_site.py --publish."""

import json
import threading
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

from playwright.sync_api import expect, sync_playwright

DIST = Path(__file__).resolve().parents[1] / "dist"
ACCOUNT = "https://epsilonkit.id/api/me/preferences"


class Quiet(SimpleHTTPRequestHandler):
    """Serves files without logging."""

    def log_message(self, *args):
        pass


class Server(ThreadingHTTPServer):
    """Serves each request in its own thread."""

    def handle_error(self, request, client_address):
        """Ignore connections that a redirect closes early."""


def visit(browser, base, language, stored=None, account=None):
    """Open a page with browser, cookie and account languages. Record account calls."""
    context = browser.new_context(locale=language)
    if stored:
        context.add_cookies([{"name": "eps_lang", "value": stored, "url": base}])
    calls = []

    # Stand in for the account service. No request leaves this machine.
    def answer(route):
        request = route.request
        calls.append((request.method, request.post_data))
        headers = {
            "Access-Control-Allow-Origin": base,
            "Access-Control-Allow-Credentials": "true",
            "Access-Control-Allow-Methods": "GET, PUT",
            "Access-Control-Allow-Headers": "content-type",
        }
        status = 200 if account else 401
        route.fulfill(status=status, headers=headers, json={"language": account})

    context.route(ACCOUNT, answer)
    return context.new_page(), calls


def check(browser, base):
    """Check where each combination of path and preferences ends up."""
    # Browser language, stored choice, account choice, opened path and expected address.
    for language, stored, account, path, result in (
        ("en-US", None, None, "/", "/"),
        ("fr-FR", None, None, "/", "/"),
        ("nl-NL", None, None, "/?a=1#start", "/nl/?a=1#start"),
        ("de-AT", None, None, "/", "/de/"),
        ("de-DE", "en", None, "/", "/"),
        ("en-US", "nl", None, "/", "/nl/"),
        ("en-US", "nl", "de", "/", "/de/"),
        ("de-DE", "de", "nl", "/nl/", "/nl/"),
        ("nl-NL", "nl", "nl", "/de/", "/de/"),
        ("en-US", "xx", None, "/", "/"),
    ):
        page, calls = visit(browser, base, language, stored, account)
        page.goto(base + path, wait_until="commit")
        page.wait_for_url(base + result)
        page.wait_for_load_state()
        page.wait_for_timeout(200)
        assert page.url == base + result, (language, stored, account, path, page.url)
        # Visitors without a stored choice cause no cross-site request.
        assert bool(calls) == (stored in ("en", "nl", "de") and path == "/")
        page.context.close()

    # Opening the English link in a new tab keeps the choice too.
    page, _ = visit(browser, base, "nl-NL")
    page.goto(base + "/nl/")
    with page.context.expect_page() as opened:
        page.locator(".languages a", has_text="English").click(button="middle")
    opened.value.wait_for_url(base + "/")
    opened.value.wait_for_timeout(300)
    assert opened.value.url == base + "/", opened.value.url
    page.context.close()

    # A click while the account is loading wins over the late answer.
    page, _ = visit(browser, base, "en-US", stored="nl")
    held = []
    page.route(ACCOUNT, lambda route: held.append(route))
    page.goto(base + "/#start")
    page.locator(".languages a", has_text="English").click()
    page.wait_for_timeout(2500)  # The lookup times out after 2 seconds.
    assert held and page.url == base + "/#start", page.url
    page.context.close()

    page, calls = visit(browser, base, "de-DE", account="de")
    page.goto(base + "/de/")
    expect(page.locator("html")).to_have_attribute("lang", "de")
    expect(page.get_by_role("cell", name="1.447,57")).to_be_visible()
    page.locator(".works a").first.click()
    page.locator("#zoom").click()
    expect(page.locator("#zoom")).to_have_text("Einpassen")
    page.keyboard.press("Escape")
    languages = page.get_by_role("navigation", name="Sprache")
    for link in languages.get_by_role("link").all():
        box = link.bounding_box()
        assert box["height"] >= 48 and box["width"] >= 48
    languages.get_by_role("link", name="English").click()
    page.wait_for_url(base + "/")
    page.wait_for_timeout(300)
    assert page.url == base + "/", "the new choice must beat a stale account value"
    assert ("PUT", json.dumps({"language": "en"}, separators=(",", ":"))) in calls
    assert page.evaluate("localStorage.eps_lang") == "en"
    cookie = next(c for c in page.context.cookies() if c["name"] == "eps_lang")
    assert (cookie["value"], cookie["sameSite"]) == ("en", "Lax")
    page.context.close()


def check_releases(browser, base):
    """Check that every language links to the release notes on a narrow screen."""
    for path, link in (
        ("/", "Release notes"),
        ("/nl/", "Releaseopmerkingen"),
        ("/de/", "Versionshinweise"),
    ):
        page = browser.new_page(viewport={"width": 390, "height": 844})
        page.goto(base + path)
        page.get_by_role("link", name=link).click()
        page.wait_for_url(base + "/releases/")
        expect(page.locator("h1")).to_have_text("Release notes")
        expect(page.locator("h2").first).to_be_visible()
        assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
        page.close()


if __name__ == "__main__":
    handler = partial(Quiet, directory=DIST)
    server = Server(("127.0.0.1", 0), handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    with sync_playwright() as playwright:
        browser = playwright.chromium.launch()
        check(browser, f"http://127.0.0.1:{server.server_port}")
        check_releases(browser, f"http://127.0.0.1:{server.server_port}")
        browser.close()
    print("Language routing passed")

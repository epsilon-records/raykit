"""Check that every local address on the built pages leads to a file in the build.

Addresses are resolved from the page's own address, as a browser does. A relative path that
works on the homepage fails here when a page in a folder, such as /docs/, uses it.
"""

import json
import re
from html.parser import HTMLParser
from pathlib import Path
from urllib.parse import unquote, urljoin, urlsplit

BASE = "https://raykit.co/"
# `url(...)` and the quoted form of `@import`.
CSS_URL = re.compile(r"""(?:url\(\s*['"]?|@import\s+['"])([^'")\s]+)""")


class Addresses(HTMLParser):
    """The addresses in the links, images, scripts and styles of a page, and its ids."""

    def __init__(self, text):
        super().__init__()
        self.urls = []
        self.ids = set()
        self.in_style = False
        self.feed(text)
        self.close()

    def handle_starttag(self, tag, attrs):
        self.in_style = tag == "style"
        for name, value in attrs:
            if not value:
                continue
            if name == "id":
                self.ids.add(value)
            elif name in ("href", "src", "poster"):
                self.urls.append(value)
            elif name in ("srcset", "imagesrcset"):
                self.urls += [c.split()[0] for c in value.split(",") if c.strip()]
            elif name == "style":
                self.urls += CSS_URL.findall(value)
            elif name == "content" and value.startswith(BASE):
                self.urls.append(value)

    def handle_data(self, data):
        if self.in_style:
            self.urls += CSS_URL.findall(data)


def check(output):
    """Fail with a list of every local address in the build that has no file or anchor."""
    output = Path(output)
    pages = {
        path: Addresses(path.read_text(encoding="utf-8"))
        for path in sorted(output.rglob("*.html"))
    }
    found = [(path, url) for path, page in pages.items() for url in page.urls]
    for path in sorted(output.rglob("*.css")):
        text = path.read_text(encoding="utf-8")
        found += [(path, url) for url in CSS_URL.findall(text)]
    manifest = output / "manifest.json"
    icons = json.loads(manifest.read_text(encoding="utf-8"))["icons"]
    found += [(manifest, icon["src"]) for icon in icons]

    broken = []
    for source, url in found:
        name = source.relative_to(output).as_posix()
        if url.startswith("#") and source in pages:
            if url != "#" and unquote(url[1:]) not in pages[source].ids:
                broken.append(f"{name}: {url}")
            continue
        address = BASE + name.removesuffix("index.html")
        if source.name == "404.html":
            # The error page answers at any depth, so its addresses must not depend on it.
            address = BASE + name.removesuffix("404.html") + "missing/page"
        parts = urlsplit(urljoin(address, url))
        if f"{parts.scheme}://{parts.netloc}/" != BASE:
            continue
        target = output / unquote(parts.path).lstrip("/")
        if parts.path.endswith("/"):
            target /= "index.html"
        page = pages.get(target)
        if not target.is_file() or (
            page and parts.fragment and unquote(parts.fragment) not in page.ids
        ):
            broken.append(f"{name}: {url}")
    assert not broken, "Broken local addresses:\n" + "\n".join(dict.fromkeys(broken))

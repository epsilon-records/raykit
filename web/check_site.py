"""Validate the static gallery and optionally stage it in a fresh dist directory."""

import argparse
import json
import os
import re
import shutil
import xml.etree.ElementTree as ET
from datetime import datetime
from html.parser import HTMLParser
from pathlib import Path

import built_links
import i18n
import releases

ROOT = Path(__file__).resolve().parents[1]
BASE = "https://raykit.co/"


class Page(HTMLParser):
    """The start tags and JSON-LD of a page, from a path or from HTML text."""

    def __init__(self, path):
        super().__init__()
        self.tags = []
        self.schema = []
        self.feed(path.read_text(encoding="utf-8") if isinstance(path, Path) else path)
        self.close()

    def handle_starttag(self, tag, attrs):
        self.tags.append((tag, dict(attrs)))

    # Script content arrives directly after its start tag, so the last tag names its type.
    def handle_data(self, data):
        if (
            self.tags
            and self.tags[-1][1].get("type") == "application/ld+json"
            and data.strip()
        ):
            self.schema.extend(json.loads(data)["@graph"])

    def all(self, tag, **attrs):
        """Return the attributes of every such tag that has at least these attributes."""
        return [a for t, a in self.tags if t == tag and attrs.items() <= a.items()]

    def one(self, tag, **attrs):
        """Return the attributes of the only such tag. Fail if there are none or several."""
        matches = self.all(tag, **attrs)
        assert len(matches) == 1, (tag, attrs)
        return matches[0]


def check_humans():
    """Check the credits file: required lines per section, date and content type."""
    humans = (ROOT / "humans.txt").read_text(encoding="utf-8")
    team, site = humans.index("/* TEAM */"), humans.index("/* SITE */")
    assert team < site
    for section, required in (
        (
            humans[team:site],
            (
                "Founder/Engineer: Nathaniel Houk",
                "Company: Epsilon Records",
                "Location: Amsterdam, Netherlands",
                "Contact: hello@epsilonrecords.com",
            ),
        ),
        (
            humans[site:],
            (
                "Language: English, Dutch, German",
                "Doctype: HTML5",
                "Standards: HTML5, CSS3, JavaScript",
                "Components: ",
                "Software: ",
            ),
        ),
    ):
        for line in required:
            assert line in section, line
    updated = re.search(r"Last update: (\d{4}/\d{2}/\d{2})$", humans[site:], re.M)
    assert updated
    datetime.strptime(updated[1], "%Y/%m/%d")
    headers = (ROOT / "_headers").read_text(encoding="utf-8")
    assert "/humans.txt\n  Content-Type: text/plain; charset=utf-8\n" in headers


def check_lighthouse():
    """Check that a deploy fails unless all four Lighthouse scores are perfect."""
    # Python 3.11+. The Netlify build image may be older and skips this check.
    import tomllib

    config = tomllib.loads((ROOT / "netlify.toml").read_text(encoding="utf-8"))
    gates = [
        p for p in config["plugins"] if p["package"] == "@netlify/plugin-lighthouse"
    ]
    assert len(gates) == 1
    assert gates[0]["inputs"] == {
        "fail_deploy_on_score_thresholds": "true",
        "thresholds": {
            "performance": 1.0,
            "accessibility": 1.0,
            "best-practices": 1.0,
            "seo": 1.0,
        },
    }


def check_locales(home):
    """Every language needs the same structure, reciprocal links and its own metadata."""
    i18n.check()
    localized = i18n.pages()
    links = {
        "en": BASE,
        "nl": BASE + "nl/",
        "de": BASE + "de/",
        "x-default": BASE,
    }
    for locale, og in i18n.LOCALES.items():
        page = home if locale == "en" else Page(localized[f"{locale}/index.html"])
        assert [tag for tag, _ in page.tags] == [tag for tag, _ in home.tags]
        page.one("html", lang=locale)
        page.one("link", rel="canonical", href=links[locale])
        page.one("meta", property="og:url", content=links[locale])
        page.one("meta", property="og:locale", content=og)
        others = {
            a["content"] for a in page.all("meta", property="og:locale:alternate")
        }
        assert others == set(i18n.LOCALES.values()) - {og}
        assert {
            a["hreflang"]: a["href"] for a in page.all("link", rel="alternate")
        } == links
        site = next(node for node in page.schema if node["@type"] == "WebSite")
        assert site["inLanguage"] == site["mainEntity"]["inLanguage"] == locale
        assert site["url"] == links[locale]
        current = [a for a in page.all("a") if a.get("aria-current") == "page"]
        assert [a["hreflang"] for a in current] == [locale]
    return links


def check_releases():
    """Check the release notes page and return the local files it needs."""
    notes = Page(releases.page())
    for tag in ("title", "main", "h1"):
        notes.one(tag)
    notes.one("meta", name="description")
    notes.one("link", rel="canonical", href=BASE + "releases/")
    assert notes.all("h2"), "CHANGELOG.md has no release"
    files = {a.get("href") for t, a in notes.tags if t in ("a", "link")}
    return {url.strip("/") for url in files if not url.startswith("https://")} - {""}


def candidates(images):
    """Return the files named in the `srcset` of these images, without the sizes."""
    return {
        candidate.split()[0]
        for image in images
        for candidate in image.get("srcset", "").split(",")
        if candidate
    }


def check():  # noqa: PLR0912, PLR0915 - one merged gallery and docs validation pass
    """Check the whole site and return the files to publish, relative to the root."""
    check_humans()
    home = Page(ROOT / "index.html")
    error = Page(ROOT / "404.html")
    guide = Page(ROOT / "docs" / "index.html")
    files = check_releases() | {
        "index.html",
        "404.html",
        "robots.txt",
        "llms.txt",
        "humans.txt",
        "sitemap.xml",
        "_headers",
        "_redirects",
    }
    for page in (home, error, guide):
        for tag in ("title", "main", "h1"):
            page.one(tag)
        page.one("meta", name="description")
        page.one("meta", name="theme-color", content="#101012")
        for _, attrs in page.tags:
            url = attrs.get("src") or attrs.get("href", "")
            if url.startswith("#"):
                assert any(a.get("id") == url[1:] for _, a in page.tags), url
            elif not url.startswith("https://"):
                target = url.split("#", 1)[0]
                if target.endswith("/"):
                    target += "index.html"
                target = target.lstrip("/")
                if target and target.split("/")[0] not in ("nl", "de", "releases"):
                    files.add(target)
    error.one("meta", name="robots", content="noindex")
    assert not home.all("meta", name="robots")
    status = {
        "target": "_blank",
        "rel": "noopener",
        "aria-label": "System status (opens in new tab)",
    }
    home.one("a", href="https://epsilon.fail", **status)
    home.one("link", rel="canonical", href=BASE)
    home.one("link", rel="author", href="/humans.txt", type="text/plain")
    home.one("meta", property="og:url", content=BASE)
    guide.one("link", rel="canonical", href=BASE + "docs/")
    assert not guide.all("meta", name="robots")
    assert {node["@type"] for node in home.schema} >= {
        "WebSite",
        "SoftwareApplication",
        "Organization",
    }
    for key in ("image", "image:alt", "title", "description"):
        value = home.one("meta", property="og:" + key)["content"]
        assert value and value == home.one("meta", name="twitter:" + key)["content"]
        if key == "image":
            # Social networks need an absolute address.
            assert value.startswith(BASE)
            files.add(value[len(BASE) :])
    images = [a for a in home.all("img") if "src" in a]
    hero = images[0]
    responsive = [a for a in images if "srcset" in a]
    sources = home.all("source", type="image/avif")
    assert [(a["sizes"], a["srcset"]) for a in sources] == [
        (a["sizes"], a["srcset"].replace(".jpg", ".avif")) for a in responsive
    ]
    home.one(
        "link",
        rel="preload",
        type="image/avif",
        imagesrcset=sources[0]["srcset"],
        imagesizes=sources[0]["sizes"],
    )
    files |= candidates(sources + images)
    for img in images:
        assert img["alt"].strip() and int(img["width"]) > 0 and int(img["height"]) > 0
        # Every image except the first must load lazily.
        assert img is hero or img["loading"] == "lazy"
    xml = ET.parse(ROOT / "sitemap.xml")
    links = check_locales(home)
    entries = xml.findall("{*}url")
    assert [n.find("{*}loc").text for n in entries] == [
        BASE,
        links["nl"],
        links["de"],
        BASE + "releases/",
        BASE + "docs/",
    ]
    for entry in entries:
        alternates = {
            n.attrib["hreflang"]: n.attrib["href"] for n in entry.findall("{*}link")
        }
        if alternates:
            assert alternates == links
    # Lighthouse flags links without a target, so every anchor needs an href.
    assert all(a.get("href") for a in home.all("a"))
    originals = [
        BASE + a["href"]
        for a in home.all("a")
        if a["href"].endswith(".jpg") and a.get("id") != "download"
    ]
    assert len(originals) == len(images) == 27
    assert sorted(n.text for n in xml.findall(".//{*}image/{*}loc")) == sorted(
        originals
    )
    assert "Sitemap: " + BASE + "sitemap.xml" in (ROOT / "robots.txt").read_text(
        encoding="utf-8"
    )
    for icon in json.loads((ROOT / "manifest.json").read_text(encoding="utf-8"))[
        "icons"
    ]:
        files.add(icon["src"].lstrip("/"))
    # Nothing outside the repository may be published, even through a link.
    for name in files:
        assert (ROOT / name).is_file() and (ROOT / name).resolve().is_relative_to(
            ROOT
        ), name
    return files


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--publish", action="store_true")
    args = parser.parse_args()
    if not args.publish:
        check_lighthouse()
    assets = check()
    if args.publish:
        output = ROOT / "dist"
        if output.exists() and os.environ.get("NETLIFY") == "true":
            # Keep cached builds out of the new publish directory.
            import tempfile

            output.rename(Path(tempfile.mkdtemp(dir=ROOT)) / "previous")
        output.mkdir()
        for asset in assets:
            (output / asset).parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / asset, output / asset)
        for name, page in (
            i18n.pages() | {"releases/index.html": releases.page()}
        ).items():
            (output / name).parent.mkdir(exist_ok=True)
            (output / name).write_text(page, encoding="utf-8")
        if os.environ.get("CONTEXT") != "production":
            # Keep previews out of search engines.
            with (output / "_headers").open("a", encoding="utf-8") as headers:
                headers.write("/*\n  X-Robots-Tag: noindex\n")
        built_links.check(output)
    print(f"Verified {len(assets)} gallery files")

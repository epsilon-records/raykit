"""Build the Dutch and German pages from the English HTML and the message catalogs.

The English text is the key in `web/i18n/LOCALE.json`. A text without a translation is an
error, so no page can end up half translated.
"""

import html
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
BASE = "https://raykit.co/"
LOCALES = {"en": "en_US", "nl": "nl_NL", "de": "de_DE"}
# Split HTML into comments, tags and text. Enough for this site's own pages, not for any HTML.
TOKENS = re.compile(r"(<![^>]*>|<[^>]+>)", re.DOTALL)
ATTRIBUTE = re.compile(r'([\w:-]+)="([^"]*)"')
# Attributes and meta tags whose values readers see or hear.
TEXT_ATTRIBUTES = {"alt", "aria-label", "data-fit"}
TEXT_METAS = {"description", "title", "image:alt"}
# Code, structured data and elements marked with their own language stay as written.
VERBATIM = {"script", "pre"}
# NUMBER is a text that is only a decimal number. FIGURE is any number inside a text.
NUMBER = re.compile(r"[\d,]+\.\d+")
FIGURE = re.compile(r"\d+(?:[.,]\d+)*")
# Dutch and German use the comma and the point the other way round from English.
SWAP = str.maketrans(",.", ".,")


def catalog(locale):
    """Return the translations of a locale by English text."""
    return json.loads((ROOT / f"web/i18n/{locale}.json").read_text(encoding="utf-8"))


def glossary():
    """Return the names and terms that no translation may change."""
    return set(
        json.loads((ROOT / "web/i18n/glossary.json").read_text(encoding="utf-8"))[
            "keep"
        ]
    )


class Translator:
    """Translates pages into one locale and remembers in `seen` which texts it met."""

    def __init__(self, locale):
        self.locale = locale
        self.messages = {} if locale == "en" else catalog(locale)
        self.keep = glossary()
        self.seen = set()

    def text(self, raw):
        """Translate one text and keep the spaces and line breaks around it.

        Glossary terms and texts without a word, such as symbols, stay as they are. Raises
        `KeyError` for a text without a translation.
        """
        source = " ".join(html.unescape(raw).split())
        if NUMBER.fullmatch(source) and self.locale != "en":
            return raw.replace(source, source.translate(SWAP))
        if not re.search(r"[^\W\d_]{2}|[^\W\d_] ", source) or source in self.keep:
            return raw
        self.seen.add(source)
        if self.locale == "en":
            return raw
        if source not in self.messages:
            raise KeyError(f"{self.locale}: no translation for {source!r}")
        start = raw[: len(raw) - len(raw.lstrip(" \n"))]
        end = raw[len(raw.rstrip(" \n")) :]
        return start + html.escape(self.messages[source], quote=True) + end

    def tag(self, raw):
        """Translate the readable attributes of a tag and make its links absolute."""
        attributes = dict(ATTRIBUTE.findall(raw))
        meta = (attributes.get("name") or attributes.get("property", "")).split(":", 1)
        translated = (
            raw.startswith("<meta")
            and (meta[-1] if meta[0] in ("og", "twitter") else meta[0]) in TEXT_METAS
        )

        def replace(match):
            name, value = match.groups()
            if name in TEXT_ATTRIBUTES or (name == "content" and translated):
                value = self.text(value)
            elif name in ("href", "src"):
                value = absolute(value)
            elif name in ("srcset", "imagesrcset"):
                value = ", ".join(absolute(part.strip()) for part in value.split(","))
            return f'{name}="{value}"'

        return ATTRIBUTE.sub(replace, raw)

    def page(self, source):
        """Translate one English page. The English locale only collects its strings."""
        parts = []
        verbatim = None
        for token in TOKENS.split(source):
            name = re.match(r"</?([a-z][a-z0-9]*)", token)
            if verbatim:
                if token == f"</{verbatim}>":
                    verbatim = None
                parts.append(token)
            elif token.startswith("<!"):
                parts.append(token)
            elif name:
                parts.append(self.tag(token))
                own_language = " lang=" in token and name[1] != "html"
                if token[1] != "/" and (name[1] in VERBATIM or own_language):
                    verbatim = name[1]
            else:
                parts.append(self.text(token) if token.strip() else token)
        return "".join(parts)


def absolute(url):
    """Return a relative address from the site root, because these pages live in a folder."""
    if not url or re.match(r"[a-z]+:|[/#]", url):
        return url
    return "/" + url


def swap(page, old, new, count=1):
    """Replace text that must occur exactly `count` times, so that a page edit is noticed."""
    assert page.count(old) == count, (old, page.count(old))
    return page.replace(old, new)


def localize(locale, name="index.html"):
    """Return one page in a locale, with its own language, address and metadata."""
    page = Translator(locale).page((ROOT / name).read_text(encoding="utf-8"))
    page = swap(page, '<html lang="en">', f'<html lang="{locale}">')
    if name != "index.html":
        return page.replace('href="/"', f'href="/{locale}/"')
    url = f"{BASE}{locale}/"
    page = swap(page, f'rel="canonical" href="{BASE}"', f'rel="canonical" href="{url}"')
    page = swap(page, f'og:url" content="{BASE}"', f'og:url" content="{url}"')
    page = swap(page, '"inLanguage": "en"', f'"inLanguage": "{locale}"', 2)
    page = swap(page, f'"url": "{BASE}"', f'"url": "{url}"')
    page = swap(page, f'"url": "{BASE}#gallery"', f'"url": "{url}#gallery"')
    ours, english = LOCALES[locale], LOCALES["en"]
    # Exchange the two Open Graph locales by way of a placeholder.
    page = swap(page, f'content="{ours}"', 'content="OTHER"')
    page = swap(page, f'content="{english}"', f'content="{ours}"')
    page = swap(page, 'content="OTHER"', f'content="{english}"')
    page = swap(page, ' lang="en" aria-current="page"', ' lang="en"')
    return swap(
        page,
        f'hreflang="{locale}" lang="{locale}"',
        f'hreflang="{locale}" lang="{locale}" aria-current="page"',
    )


def pages():
    """Map each published path to its localized HTML."""
    return {
        f"{locale}/{name}": localize(locale, name)
        for locale in LOCALES
        if locale != "en"
        for name in ("index.html", "404.html")
    }


def check():
    """Fail on missing, unused or empty translations, changed terms and changed numbers."""
    source = Translator("en")
    for name in ("index.html", "404.html"):
        source.page((ROOT / name).read_text(encoding="utf-8"))
    keep = sorted(source.keep, key=len, reverse=True)
    for locale in LOCALES:
        if locale == "en":
            continue
        messages = catalog(locale)
        assert set(messages) == source.seen, (
            locale,
            sorted(set(messages) ^ source.seen),
        )
        for english, translation in messages.items():
            assert translation.strip(), english
            for term in keep:
                if re.search(rf"\b{re.escape(term)}\b", english):
                    assert term in translation, (locale, term, english)
            numbers = [FIGURE.findall(text) for text in (english, translation)]
            assert len(numbers[0]) == len(numbers[1]), (locale, english)
            for ours, theirs in zip(*numbers, strict=True):
                assert theirs in (ours, ours.translate(SWAP)), (locale, ours, theirs)

"""Build the release notes page from CHANGELOG.md.

Supports headings, list items on one line, paragraphs, `code` and links. Nothing else.
"""

import html
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
HEADING = re.compile(r"(#{1,3}) (.+)")
LINK = re.compile(r"\[([^\]]+)\]\((https://[^)\s]+)\)")

PAGE = """<!doctype html>
<html lang="en">
  <head>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1" />
    <title>Release notes — RayKit</title>
    <meta name="description" content="What changed in each RayKit release." />
    <meta name="theme-color" content="#101012" />
    <link rel="canonical" href="https://raykit.co/releases/" />
    <link rel="manifest" href="/manifest.json" />
    <link rel="icon" href="/favicon.ico" type="image/x-icon" />
    <link rel="icon" href="/favicon.svg" type="image/svg+xml" sizes="any" />
    <link rel="apple-touch-icon" href="/apple-touch-icon.png" sizes="180x180" />
    <link rel="stylesheet" href="/web/style.css" />
  </head>
  <body>
    <header>
      <a class="brand" href="/"><strong>RayKit <small>by Epsilon</small></strong></a>
      <a href="https://github.com/epsilon-records/raykit">GitHub ↗</a>
    </header>
    <main class="notes">
{notes}
    </main>
    <footer>
      <a href="/">Back to RayKit</a> &nbsp; · &nbsp; <a href="https://epsilon.fail" target="_blank" rel="noopener" aria-label="System status (opens in new tab)">System status</a>
    </footer>
  </body>
</html>
"""


def inline(text):
    """Convert `code` and absolute links. Anything else must be plain text."""
    parts = []
    for i, part in enumerate(text.split("`")):
        if i % 2:
            parts.append(f"<code>{html.escape(part)}</code>")
            continue
        assert not re.search(r"[*<>]|\]\((?!https://)", part), text
        parts.append(LINK.sub(r'<a href="\2">\1</a>', html.escape(part)))
    assert len(parts) % 2, text
    return "".join(parts)


def page():
    """Return the complete HTML page."""
    notes = []
    items = []

    def close():
        """Finish the open list, if there is one."""
        if items:
            notes.append("<ul>\n" + "\n".join(items) + "\n</ul>")
            items.clear()

    for line in (ROOT / "CHANGELOG.md").read_text(encoding="utf-8").splitlines():
        if line.startswith("- "):
            items.append(f"<li>{inline(line[2:])}</li>")
        elif line:
            close()
            heading = HEADING.fullmatch(line)
            tag = f"h{len(heading[1])}" if heading else "p"
            notes.append(f"<{tag}>{inline(heading[2] if heading else line)}</{tag}>")
    close()
    return PAGE.format(notes="\n".join(notes))

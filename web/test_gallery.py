"""Check the gallery page in Chromium: images, layout, viewer and keyboard.

Run with python3 web/test_gallery.py after installing Playwright and Chromium.
"""

from pathlib import Path

from playwright.sync_api import expect, sync_playwright


def check(page):
    """Check one window size. The page is opened as a file, without a server."""
    page.goto((Path(__file__).resolve().parents[1] / "index.html").as_uri())
    expect(page.locator("header .brand")).to_have_text("RayKit by Epsilon")
    expect(page.get_by_role("region", name="Native Rust studies")).to_be_visible()
    expect(
        page.get_by_text(
            "RayKit was inspired by The Ray Tracer Challenge by Jamis Buck.", exact=True
        )
    ).to_have_count(1)
    root = Path(__file__).resolve().parents[1]
    renders = {
        str(path.relative_to(root)) for path in (root / "docs/bonus").glob("*.jpg")
    }
    assert len(renders) == 7
    readme = (root / "README.md").read_text(encoding="utf-8")
    studies = page.locator("#bonus .studies a")
    expect(studies).to_have_count(len(renders))
    for link in studies.all():
        study = link.locator("img")
        src = study.get_attribute("src")
        renders.remove(src)
        expect(link).to_have_attribute("href", src)
        expect(study).to_be_visible()
        assert study.get_attribute("alt").strip() and link.inner_text().strip()
        assert readme.count(f"]({src})]({src})") == 1
        study.scroll_into_view_if_needed()
        study.evaluate("img => img.decode()")
    expect(page.locator("#benchmarks tbody tr")).to_have_count(6)
    table = page.locator("#benchmarks table").bounding_box()
    assert table["x"] + table["width"] <= page.viewport_size["width"]
    frames = page.locator(".works a")
    hero = frames.first.locator("img")
    assert hero.evaluate("async img => (await img.decode(), img.currentSrc)").endswith(
        ".avif"
    )
    assert page.evaluate(
        "async () => (await document.fonts.load('700 16px Barlow')).length"
    )
    for section in ("night-signals", "day-studies"):
        expect(page.locator(f"#{section} .works a")).to_have_count(10)
    for frame in frames.all():
        expect(frame).to_be_visible()
        frame.scroll_into_view_if_needed()
        frame.locator("img").evaluate("img => img.decode()")
    assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
    page.locator('a[href="#day-studies"]').click()
    expect(page.locator("#day-studies h2")).to_be_in_viewport()
    frames.nth(10).press("Enter")
    expect(page.locator("dialog")).to_be_visible()
    page.keyboard.press("ArrowLeft")
    expect(page.locator("#title")).to_have_text("Polar Relay")
    # Step through all 20 frames. The viewer wraps from the last to the first.
    for i in range(20):
        page.keyboard.press("ArrowRight")
        frame = frames.nth((10 + i) % 20)
        expect(page.locator("#title")).to_have_text(frame.locator("h3").text_content())
        page.locator("#full").evaluate("img => img.decode()")
        assert page.eval_on_selector("#full", "img => img.naturalWidth") == 3840
        assert page.eval_on_selector("#download", "a => a.href") == frame.evaluate(
            "a => a.href"
        )
    page.locator("#zoom").click()
    expect(page.locator("#zoom")).to_have_text("Fit")
    page.keyboard.press("Escape")
    expect(frames.nth(10)).to_be_focused()


if __name__ == "__main__":
    with sync_playwright() as playwright:
        browser = playwright.chromium.launch()
        for width in (1440, 390):
            check(
                browser.new_page(
                    viewport={"width": width, "height": 844}, is_mobile=width < 760
                )
            )
        browser.close()

"""Optional browser checks. Run from the checkout with Python and Playwright."""

import re
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory
from xml.etree import ElementTree

from playwright.sync_api import expect, sync_playwright


def on_path(page, selector):
    """Find the point the viewer draws halfway along an SVG path."""
    return page.evaluate("""selector => {
        const path = art.querySelector(selector);
        const point = world(path).transformPoint(path.getPointAtLength(path.getTotalLength() / 2));
        const view = camera();
        return [view.cx + point.x * view.scale, view.cy + point.y * view.scale];
    }""", selector)


def wait_lit(page, selector, count):
    page.wait_for_function(
        "([css, n]) => [...lit].filter(el => el.matches(css)).length === n", arg=[selector, count]
    )


def check_framed_calls(page, count):
    """Sample the pinned call or function's curves, rim crossings and spokes."""
    assert page.evaluate("""async count => {
        const calls = direct.size ? [...direct] : currentPin.item.calls || currentPin.group.curves;
        if (calls.length !== count || overlay.hidden) return false;
        const view = camera();
        const paths = calls.flatMap(line => [line, ...(line.leads || [])].map(el => el.lastElementChild));
        const ids = new Set(calls.flatMap(line => line.ends || [line.dataset.from, line.dataset.to]));
        const waves = await Promise.all([...ids].map(functionWave));
        const top = $('header').getBoundingClientRect().bottom;
        const bottom = Math.min($('footer').getBoundingClientRect().top, $('#pins').getBoundingClientRect().top);
        for (const path of paths.concat(waves)) {
            const matrix = world(path), length = path.getTotalLength();
            for (let i = 0; i <= 32; i++) {
                const p = matrix.transformPoint(path.getPointAtLength(i * length / 32));
                const x = view.cx + p.x * view.scale, y = view.cy + p.y * view.scale;
                if (x < 10 || x > innerWidth - 10 || y < top || y > bottom) return false;
            }
        }
        return true;
    }""", count)


def check_function_traces(page, count):
    """Fit the direct calls without replacing the selected function."""
    before = page.evaluate("camera()")
    name = page.locator(".selection").text_content()
    page.get_by_role("button", name="Show traces", exact=True).click()
    expect(page.locator("#relations")).to_be_hidden()
    expect(page.locator(".toggle")).to_be_focused()
    expect(page.locator(".selection")).to_have_text(name)
    assert page.evaluate("direct.size === 0")
    check_framed_calls(page, count)
    page.go_back()
    expect(page.locator("#relations")).to_be_visible()
    expect(page.locator(".selection")).to_have_text(name)
    assert page.evaluate("camera()") == before


def check_list_traces(page):
    """Reach a thread by name even when both endpoints are off screen."""
    page.keyboard.press("/")
    search = page.get_by_role("searchbox")
    hour = "dial::hands::hour"
    search.fill(hour)
    expect(page.locator("#lookup section small").first).to_have_text("function")
    search.press("Enter")
    expect(page.locator(".toggle")).to_be_focused()
    expect(page.locator("#relations")).to_be_hidden()
    page.keyboard.press("Enter")
    expect(page.locator("#relations")).to_be_visible()
    expect(page.locator("#relations summary")).to_have_text(["Called by (1)", "Calls (1)"])
    check_function_traces(page, 2)
    before = page.evaluate("camera()")
    for action, title in [
        ("from clock", "clock → " + hour),
        ("to dial::angle", hour + " → dial::angle"),
    ]:
        trace = page.get_by_role("button", name="Show trace " + action, exact=True)
        trace.click(modifiers=["Shift"])
        expect(page.locator(".toggle")).to_have_count(2)
        assert page.evaluate("camera()") == before
        trace.click(modifiers=["Shift"])
        expect(page.locator(".toggle")).to_have_count(1)
        trace.tap()
        expect(page.locator("#relations")).to_be_hidden()
        expect(page.locator(".selection")).to_have_text(title)
        expect(page.locator(".toggle")).to_be_focused()
        assert page.evaluate("direct.size === 1 && direct.has(currentPin.item)")
        assert page.evaluate("camera()") != before
        page.go_back()
        expect(page.locator(".selection")).to_have_text(hour)
        expect(page.locator("#relations")).to_be_visible()
        assert page.evaluate("camera()") == before
    # The name visits just the function, independently of the Trace button.
    page.get_by_role("button", name="dial::angle", exact=True).click()
    expect(page.locator(".selection")).to_have_text("dial::angle")
    expect(page.locator(".toggle")).to_be_focused()
    expect(page.locator("#relations")).to_be_hidden()
    assert page.evaluate("camera()") != before
    page.go_back()
    expect(page.locator(".selection")).to_have_text(hour)
    expect(page.locator("#relations")).to_be_visible()
    assert page.evaluate("camera()") == before
    page.keyboard.press("Escape")
    page.keyboard.press("0")


def check_show_trace(page):
    """Frame a call from either end. Neither framing nor Back may lose the pin."""
    expect(page.locator(".actions .sigil")).to_have_count(2)
    page.evaluate("window.chosen = currentPin.item")
    page.evaluate("window.originalMap = art")
    label = page.locator(".selection").text_content()

    def action(name):
        if page.locator("#relations").is_hidden():
            page.locator(".toggle").click()
        page.get_by_role("button", name=name, exact=True).click()
        expect(page.locator("#relations")).to_be_hidden()
        expect(page.locator(".selection")).to_have_text(label)
        assert page.evaluate("""art === originalMap && !overlay.hidden && Number.isFinite(zoom)
            && (currentPin.item) === chosen""")
        return page.evaluate("camera()")

    caller = action("Zoom to caller")
    whole = action("Show trace")
    check_framed_calls(page, 1)
    page.go_back()
    expect(page.locator("#relations")).to_be_visible()
    assert page.evaluate("camera()") == caller
    page.go_forward()
    expect(page.locator("#relations")).to_be_hidden()
    assert page.evaluate("camera()") == whole
    assert action("Zoom to callee") != caller
    assert action("Show trace") == whole


def open_details(page):
    """A fresh selection leaves the map unobstructed until requested."""
    toggle = page.get_by_role("button", name="Selection details")
    expect(toggle).to_have_attribute("aria-expanded", "false")
    expect(page.locator("#relations")).to_be_hidden()
    expect(page.locator("#relations section > *")).to_have_count(0)
    toggle.click()
    expect(toggle).to_have_attribute("aria-expanded", "true")
    expect(page.locator("#relations")).to_be_visible()


def open_output(page, area=None, mode=None):
    page.get_by_role("button", name="Print and export").click()
    if area:
        page.locator(f"#output input[value={area}]").check()
    if mode:
        page.locator(f"#output input[value={mode}]").check()
    page.wait_for_function("proof && proofImage.complete && proofImage.naturalWidth > 0")


def download_svg(page, area, frame=None):
    open_output(page, area, "svg")
    if frame:
        page.locator("#shape").select_option(frame)
    with page.expect_download() as download:
        page.locator("#save").click()
    expect(page.locator("#output")).to_be_hidden()
    return ElementTree.parse(download.value.path()).getroot()


def check_output(page):
    """Prepare a different frame without moving the camera or changing the pin."""
    # A nearly square subject fits better in portrait once the caption
    # has its own space. A wide trace still belongs in landscape.
    assert page.evaluate("""() => {
        function landscape(right) {
            const frame = outputFrame({left: 0, top: 0, right, bottom: 100}, null, 1);
            return frame.width > frame.height;
        }
        return !landscape(100.00000000000001) && !landscape(102) && landscape(120);
    }""")
    selection = page.locator("#output input[value=selection]")
    open_output(page)
    expect(page.locator("#output input[value=whole]")).to_be_checked()
    expect(selection).to_be_disabled()
    expect(page.locator("#output-theme")).to_have_value("ink")
    assert page.evaluate("!!proof.svg.querySelector('.map-key')")
    page.locator("#shape").select_option("poster")
    page.wait_for_function("proof && proof.svg.querySelector('.poster .map-key')")
    assert page.evaluate("!!proof.svg.querySelector('.poster .heading')")
    page.keyboard.press("Escape")

    curve = on_path(page, '[data-from="crate"][data-to="dial"] [data-trace] path')
    page.mouse.click(*curve)
    # Start far from either end of the call.
    page.evaluate("centerView(450, 450, 5)")
    before = page.evaluate("[bookmark(), history.length]")
    open_output(page)
    expect(selection).to_be_checked()
    expect(page.locator("#proof-note")).to_have_text("clock → dial::hands::hour")
    assert page.evaluate("""() => {
        const svg = proof.svg, crop = svg.querySelector('clipPath rect');
        const root = svg.querySelector('[clip-path] > g');
        const m = transform(root);
        const ends = currentPin.local.ends.map(id => visibleMember(id).wave);
        return !!svg.querySelector('[data-trace].selected') && ends.every(wave => {
            const p = m.multiply(world(wave)).transformPoint(midpoint(wave));
            return p.x > 0 && p.y > 0 && p.x < crop.width.baseVal.value && p.y < crop.height.baseVal.value;
        });
    }""")
    if page.context.browser.browser_type.name == "chromium":
        pdf = page.pdf(format="Letter", prefer_css_page_size=True)
        assert len(re.findall(rb"/Type\s*/Page\b", pdf)) == 1
    page.locator("#output input[value=whole]").check()
    page.wait_for_function("proof && proof.svg.querySelector('.map-key')")
    assert page.evaluate("!proof.svg.querySelector('.selected')")
    page.locator("#output input[value=svg]").check()
    save = page.locator("#save")
    note = page.locator("#crop-note")
    expect(note).to_be_hidden()
    page.locator("#output input[value=view]").check()
    expect(note).to_be_visible()
    selection.check()
    expect(note).to_be_visible()
    expect(save).to_have_accessible_description(re.compile("names outside the frame"))
    expect(page.locator("#output-theme")).to_have_value("mocha")
    page.locator("#shape").select_option("wallpaper")
    page.locator("#output-theme").select_option("latte")
    page.locator("#background").check()
    with page.expect_download() as download:
        save.click()
    svg = ElementTree.parse(download.value.path()).getroot()
    assert "names outside the frame" not in "".join(svg.itertext())
    assert (svg.get("width"), svg.get("height")) == ("3840", "2160")
    assert svg.find("./{*}rect").get("fill") == "#eff1f5"
    assert svg.findtext("./{*}text[@class='selected']") == "clock → dial::hands::hour"
    assert len(svg.findall(".//*[@data-trace][@class='selected']")) == 1
    dim = svg.find(".//*[@opacity='.22']")
    assert dim is not None and dim.find(".//*[@class='selected']") is None
    assert svg.find(".//{*}image") is None
    expect(page.locator("#palette")).to_have_value("mocha")
    assert page.evaluate("[bookmark(), history.length]") == before
    open_output(page, mode="paper")
    expect(note).to_be_hidden()
    page.keyboard.press("Escape")
    assert page.evaluate("[bookmark(), history.length]") == before
    page.keyboard.press("Escape")
    open_output(page)
    expect(page.locator("#output input[value=view]")).to_be_checked()
    expect(selection).to_be_disabled()
    page.keyboard.press("Escape")
    page.keyboard.press("0")


def check_poster(page):
    """A wall print contains a complete dial, independent of the live crop."""
    page.locator("#trace").select_option("dial")
    open_output(page)
    on_screen = page.evaluate("proof.svg.outerHTML")
    page.keyboard.press("Escape")
    page.evaluate("centerView(-450, -450, 5)")
    before = page.evaluate("[bookmark(), history.length]")
    open_output(page)
    expect(page.locator("#shape")).to_have_value("poster")
    assert page.evaluate("proof.svg.outerHTML") == on_screen
    assert page.evaluate("""() => {
        const svg = proof.svg;
        const ids = [...svg.querySelectorAll('[id]')].map(el => el.id);
        return ids.length === new Set(ids).size &&
            [...svg.querySelectorAll('use, textPath')].every(el => ids.includes(el.href.baseVal.slice(1))) &&
            svg.querySelectorAll('#lettering').length === 1 &&
            svg.querySelectorAll('[data-kind=module]').length === 1 &&
            !svg.querySelector('[data-from], [data-lead], [data-port^="in "], [data-port^="out "]') &&
            svg.querySelectorAll('[data-trace]').length === 2 &&
            svg.querySelector('.poster').textContent.includes('clock::dial');
    }""")
    # Firefox snapshots a synchronous print before new <use> elements paint.
    # All their strokes must already be present when beforeprint returns.
    assert page.evaluate("""() => {
        const svg = proof.svg, copies = [...svg.querySelectorAll('use')];
        const marks = node => node.querySelectorAll('path, circle').length;
        const expected = copies.reduce((n, copy) =>
            n + marks(svg.getElementById(copy.href.baseVal.slice(1))), marks(svg));
        window.dispatchEvent(new Event('beforeprint'));
        const complete = copies.length && !plate.querySelector('use') && marks(plate) === expected;
        window.dispatchEvent(new Event('afterprint'));
        return complete;
    }""")
    if page.context.browser.browser_type.name == "chromium":
        for paper in ("A4", "Letter"):
            pdf = page.pdf(format=paper, prefer_css_page_size=True)
            assert len(re.findall(rb"/Type\s*/Page\b", pdf)) == 1
    page.locator("#output input[value=svg]").check()
    with page.expect_download() as download:
        page.locator("#save").click()
    svg = ElementTree.parse(download.value.path()).getroot()
    assert (svg.get("width"), svg.get("height")) == ("2160", "3055")
    assert svg.find(".//*[@class='poster']") is not None
    assert svg.find(".//{*}use") is not None
    assert svg.find(".//{*}image") is None
    assert page.evaluate("[bookmark(), history.length]") == before
    page.keyboard.press("Escape")
    page.keyboard.press("0")
    page.keyboard.press("/")
    page.get_by_role("searchbox").fill("dial::hands::hour")
    page.keyboard.press("Enter")
    expect(page.locator(".selection")).to_have_text("dial::hands::hour")
    open_output(page, mode="paper")
    expect(page.locator("#shape")).to_have_value("auto")
    page.locator("#shape").select_option("poster")
    page.wait_for_function("proof && proof.svg.querySelector('.poster')")
    assert page.evaluate("proof.svg.querySelector('.poster').textContent.includes('pub fn hour(')")
    assert page.evaluate("!!proof.svg.querySelector('[data-kind=member].selected')")
    page.keyboard.press("Escape")
    page.keyboard.press("Escape")
    page.keyboard.press("0")


def check_multiple(page):
    """Shift-click toggles independent selections without moving the drawing."""
    hour = on_path(page, '[data-from="crate"][data-to="dial"] [data-trace] path')
    split = on_path(page, '[data-from="crate"][data-to="time"] [data-trace] path')

    def centre(name):
        return page.evaluate("name => {const {e,f} = rings.get(name).screen; return [e,f]}", name)

    def extend(*points):
        page.keyboard.down("Shift")
        for point in points:
            page.mouse.click(*point)
        page.keyboard.up("Shift")

    start = page.evaluate("camera()")
    rows = page.locator("#pins .toggle")
    pile = page.locator("#show-pins")
    page.mouse.click(*hour)
    extend(split, (60, 110))
    expect(rows).to_have_count(2)
    wait_lit(page, "[data-trace]", 2)
    assert page.evaluate("direct.size === 2 && camera().scale === snapshot.view.scale")
    titles = ["clock → dial::hands::hour", "clock → time::split"]
    page.evaluate("window.dispatchEvent(new Event('beforeprint'))")
    expect(page.locator("svg.focused > path.selected")).to_have_count(2)
    expect(page.locator("svg.focused > text.selected")).to_have_text(titles)
    page.evaluate("window.dispatchEvent(new Event('afterprint'))")
    extend(hour)
    expect(rows).to_have_count(1)
    expect(rows).to_contain_text("time::split")
    extend(hour, centre("dial"))
    expect(rows).to_have_count(3)
    expect(pile).to_be_hidden()
    for i in range(3):
        expect(rows.nth(i)).to_be_visible()
    rows.first.click()
    expect(page.locator("aside .pair")).to_contain_text("time::split")
    rows.nth(1).click()
    expect(rows.first).to_have_attribute("aria-expanded", "false")
    expect(page.locator("aside .pair")).to_contain_text("dial::hands::hour")
    extend(centre("time"))
    expect(pile).to_have_text("4 selected")
    expect(rows.first).to_be_hidden()
    expect(page.locator("#relations")).to_be_hidden()
    assert page.evaluate("camera()") == start
    page.evaluate("window.dispatchEvent(new Event('beforeprint'))")
    expect(page.locator("svg.focused > text.selected")).to_have_text("clock · 4 selections")
    page.evaluate("window.dispatchEvent(new Event('afterprint'))")
    open_output(page)
    expect(page.locator("#proof-note")).to_have_text("clock · 4 selections")
    assert page.evaluate("proof.svg.querySelectorAll('[data-trace].selected').length >= 2")
    page.keyboard.press("Escape")
    pile.click()
    rows.first.click()
    page.get_by_role("button", name="Show trace", exact=True).click()
    expect(rows.first).to_be_hidden()
    expect(pile).to_have_text("4 selected")
    assert page.evaluate("direct.size === 2 && pins.size === 4")
    page.go_back()
    expect(rows.first).to_have_attribute("aria-expanded", "true")
    assert page.evaluate("camera()") == start
    page.go_forward()
    expect(rows.first).to_be_hidden()
    assert page.evaluate("direct.size === 2 && pins.size === 4")
    pile.click()
    rows.first.click()
    page.get_by_role("button", name="Show all selected").click()
    expect(pile).to_have_attribute("aria-expanded", "false")
    assert page.evaluate("""() => ['dial', 'time'].every(name => {
        const ring = rings.get(name), {a, e, f} = ring.screen;
        const r = a * ring.radius;
        return e - r > 0 && e + r < innerWidth && f - r > 45 &&
            f + r < document.querySelector('#pins').getBoundingClientRect().top;
    })""")
    page.evaluate("window.dispatchEvent(new Event('beforeprint'))")
    expect(page.locator("svg.focused [data-kind=module].selected")).to_have_count(2)
    page.evaluate("window.dispatchEvent(new Event('afterprint'))")
    page.locator("#fit").click()
    pile.click()
    page.locator(".remove").last.click()
    expect(pile).to_be_hidden()
    expect(rows).to_have_count(3)
    extend(centre("time"))
    page.locator("#clear-all").click()
    expect(page.locator("aside")).to_be_hidden()
    assert page.evaluate("!pins.size && overlay.hidden")
    extend(hour, split)
    page.mouse.click(*centre("dial"))
    expect(rows).to_have_count(1)
    expect(rows).to_contain_text("clock::dial")
    extend(hour)
    page.keyboard.press("Escape")
    expect(page.locator("aside")).to_be_hidden()
    assert page.evaluate("!pins.size && overlay.hidden")

    # The Shift modifier works from search and within the same open
    # relationship list. The first member has node ID zero.
    page.mouse.click(*hour)
    rows.first.click()
    caller = page.locator("aside .pair button").first
    caller.click(modifiers=["Shift"])
    expect(rows).to_have_count(2)
    expect(page.locator("aside .pair button").first).to_have_text("clock")
    assert page.evaluate("pins.has(0) && currentPin.item.ends[0] === 0")
    page.keyboard.press("/")
    page.locator("#lookup input").fill("time::split")
    page.locator("#lookup section button").first.click(modifiers=["Shift"])
    expect(rows).to_have_count(3)
    expect(page.locator("#lookup")).to_be_hidden()
    for count in (2, 3):
        page.keyboard.press("/")
        page.locator("#lookup input").fill("time::split")
        page.locator("#lookup input").press("Shift+Enter")
        expect(rows).to_have_count(count)
    assert page.evaluate("camera()") == start
    page.get_by_role("button", name="Show all selected").click()
    assert page.evaluate("pins.has(ids.get('time::split')) && direct.size === 1")
    page.go_back()
    expect(rows).to_have_count(3)
    assert page.evaluate("pins.has(0) && pins.has(ids.get('time::split'))")
    caller.click(modifiers=["Shift"])
    expect(rows).to_have_count(2)
    page.keyboard.press("Escape")


def check(engine, path, crowded, types, dense, seal, nested, workspace, chart, parser):
    browser = engine.launch()
    page = browser.new_page(has_touch=True, offline=True)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.on(
        "request", lambda r: errors.append(r.url) if r.url.startswith("http") else None
    )
    page.goto(path.as_uri())
    trace = page.locator("#trace")
    expect(trace).to_have_value("")
    expect(page.locator(".toggle")).to_be_hidden()
    expect(page.locator("h1")).to_have_text("clock")
    expect(page.locator("h1 em")).to_have_css("font-family", "Almendra, serif")
    expect(page.locator("#key")).to_be_visible()
    page.locator("#legend").click()
    expect(page.locator("#map-key")).to_be_visible()
    expect(page.locator("#map-key")).to_contain_text("Between circles")
    expect(page.locator("#guide")).to_contain_text("Sigils")
    credit = page.get_by_role("link", name="Drawn with Arcanum")
    expect(credit).to_have_attribute("target", "_blank")
    expect(credit).to_have_attribute("rel", re.compile(r"\bnoopener\b"))
    expect(page.locator("#call-key")).to_contain_text("number of call sites")
    expect(page.locator("#call-key")).to_contain_text("pub(crate)")
    expect(page.locator("nav button")).to_have_text(["Find", "Print & export"])
    page.keyboard.press("Escape")
    check_output(page)
    check_poster(page)
    check_wheel(page)
    check_multiple(page)
    check_list_traces(page)

    assert page.evaluate("""async () => {
        await document.fonts.ready;
        return [...document.fonts].some(f => f.family === 'Almendra' && f.status === 'loaded');
    }""")
    # Both calls originate at the same function. Halfway to the next
    # circle, hovering should pick out just one of them.
    curve = on_path(page, '[data-from="crate"][data-to="dial"] [data-trace] path')
    before = page.evaluate("camera()")
    expect(page.locator("main svg")).to_have_count(0)
    page.evaluate("window.baseMap = sheet.toDataURL()")
    page.mouse.move(*curve)
    expect(page.locator("#caption")).to_have_text("clock → dial::hands::hour × 1")
    assert page.evaluate("""() => {
        const box = caption.getBoundingClientRect();
        const controls = $('footer').getBoundingClientRect();
        return Math.abs(box.x + box.width / 2 - (controls.x + controls.width / 2)) < 1 &&
            Math.abs(controls.top - box.bottom - 8) < 1;
    }""")
    expect(page.locator("#focus")).to_be_visible()
    page.wait_for_function("hint?.ends && !activeTrace && !currentPin?.group")
    assert page.evaluate("""([x, y]) => {
        const alpha = (x, y) => overlay.getContext('2d').getImageData(x, y, 1, 1).data[3];
        const hour = members.get(ids.get('dial::hands::hour'));
        const p = hour.ring.screen.transformPoint(midpoint(hour.wave));
        const {e, f} = rings.get('time').screen;
        return sheet.toDataURL() === window.baseMap && alpha(p.x, p.y) === 0 &&
            alpha(e, f) === 0 && alpha(x, y) > 0 &&
            getComputedStyle(overlay).transitionDuration === '0s';
    }""", curve)
    page.evaluate("window.dispatchEvent(new Event('beforeprint'))")
    expect(page.locator("main svg")).to_have_count(1)
    expect(page.locator("main svg .map-key")).to_have_count(1)
    expect(page.locator(".focused")).to_have_count(0)
    page.evaluate("window.dispatchEvent(new Event('afterprint'))")
    # Clicking the same curve must immediately fade its surroundings.
    page.mouse.click(*curve)
    assert page.evaluate("camera()") == before
    assert page.evaluate("""() => {
        const {e, f} = rings.get('time').screen;
        return overlay.getContext('2d').getImageData(e, f, 1, 1).data[3] >= 190;
    }""")
    expect(page.locator("aside h2")).to_have_text("clock → dial::hands::hour")
    expect(page.locator(".selection b")).to_have_text(["clock", "hour"])
    expect(page.locator("#relations")).to_be_hidden()
    # A second hover should neither steal the pin nor change Ctrl+P.
    before_hover = page.evaluate("bookmark()")
    page.mouse.move(*on_path(page, '[data-from="crate"][data-to="time"] [data-trace] path'))
    page.wait_for_function("hint && hint !== currentPin?.local")
    page.evaluate("window.dispatchEvent(new Event('beforeprint'))")
    expect(page.locator("svg.focused > text.selected")).to_have_text("clock → dial::hands::hour")
    expect(page.locator("svg.focused > path.selected")).to_have_count(1)
    assert page.evaluate("""plate.querySelector('path.selected').getAttribute('d') ===
        currentPin?.local.lastElementChild.getAttribute('d')""")
    page.evaluate("window.dispatchEvent(new Event('afterprint'))")
    assert page.evaluate("bookmark()") == before_hover
    open_details(page)
    expect(page.locator("aside .pair")).to_have_count(1)
    expect(page.locator("aside h2")).to_be_hidden()
    expect(page.locator("aside .pair button")).to_have_text(["clock", "dial::hands::hour"])
    expect(page.locator(".route.back svg")).to_be_visible()
    expect(page.locator(".route.calls svg")).to_be_visible()
    page.get_by_role("button", name="All calls to dial").click()
    expect(page.locator("aside h2")).to_be_visible()
    expect(page.locator("aside .pair")).to_have_count(2)
    page.locator(".remove").click()
    assert page.evaluate("camera()") == before

    # The hour sigil has one caller on another circle and one local callee.
    # Both must light up here without moving the camera.
    trace.select_option("dial")
    open_details(page)
    page.get_by_role("button", name="Zoom here").click()
    expect(page.locator("#fit")).not_to_have_text("100%")
    badge = page.evaluate("""() => {
        const arc = members.get(ids.get('dial::hands::hour'));
        const circle = arc.wave.label.querySelector('circle[r="12.000"]');
        const p = arc.ring.screen.multiply(transform(circle.parentElement)).transformPoint();
        return [p.x, p.y];
    }""")
    page.mouse.move(*badge)
    expect(page.locator("#caption")).to_have_text("dial::hands::hour")
    page.mouse.click(*badge)
    expect(page.locator("aside h2")).to_have_text("dial::hands::hour")
    assert page.evaluate("""() =>
        [...lit].filter(el => el.ends).map(el => el.firstElementChild.textContent).sort()
    """) == ["clock → dial::hands::hour × 1", "dial::hands::hour → dial::angle × 1"]
    wait_lit(page, "[data-port]", 4)
    open_details(page)
    page.get_by_role("button", name="clock", exact=True).click()
    expect(page.locator("aside h2")).to_have_text("clock")
    wait_lit(page, "[data-trace]", 3)
    open_details(page)
    page.get_by_role("button", name="dial::hands::hour", exact=True).click()
    expect(page.locator("aside h2")).to_have_text("dial::hands::hour")
    open_details(page)
    page.get_by_role("button", name="Back to dial").click()
    page.mouse.move(15, 15)

    # Print the visible window, with its focus, and leave the camera alone.
    page.get_by_role("button", name="Zoom here").click()
    expect(page.locator("h1 em")).to_have_text("clock::dial")
    before = page.evaluate("camera()")
    trace.select_option("dial")
    open_details(page)
    page.evaluate("window.print = () => window.dispatchEvent(new Event('beforeprint'))")
    open_output(page, "view", "paper")
    page.locator("#print-now").click()
    expect(page.locator("svg.focused > text.selected")).to_have_text("clock::dial")
    expect(page.locator("svg.focused [data-kind=module].selected")).to_have_count(1)
    expect(page.locator("svg.focused clipPath rect")).to_have_attribute("width", "1280")
    page.emulate_media(media="print")
    expect(page.locator("#dock")).to_be_hidden()
    assert page.evaluate("""() => {
        const box = plate.getBoundingClientRect();
        return box.top === 0 && box.left === 0 && box.bottom === innerHeight &&
            box.right === innerWidth && document.documentElement.scrollHeight === innerHeight;
    }""")
    expect(page.locator("#print-plate [data-kind=child]").first).to_be_visible()
    page.evaluate("window.dispatchEvent(new Event('afterprint'))")
    expect(page.locator("main svg")).to_have_count(0)
    page.emulate_media(media="screen")
    expect(trace).to_have_value("dial")
    expect(page.locator(".selection")).to_have_text("clock::dial")
    assert page.evaluate("camera()") == before

    page.locator("aside summary").filter(has_text="Internal calls").click()
    page.locator("aside button").filter(has_text="hour → dial::angle").click()
    expect(page.locator("aside h2")).to_have_text("dial::hands::hour → dial::angle")
    expect(page.locator("aside .pair")).to_have_count(1)
    expect(page.locator("aside .pair")).to_contain_text("dial::angle")
    wait_lit(page, "[data-trace]", 1)
    wait_lit(page, "[data-port]", 2)
    assert page.evaluate("[...lit].filter(el => el.nodeId != null).length") == 2
    page.locator("aside button").filter(has_text="Back to dial").click()
    wait_lit(page, "[data-trace]", 0)
    wait_lit(page, "[data-port]", 0)

    # Sample the curve in the module's local coordinates. It must run
    # outside the name band and inside the labelled arcs, even at its bend.
    mid = page.evaluate("""() => {
        const ring = rings.get('dial');
        const p = ring.traces.find(t => t.firstElementChild.textContent.includes('hour →')).lastElementChild;
        const local = transform(ring.chart);
        const length = p.getTotalLength();
        for (let i = 0; i <= 40; i++) {
            const point = p.getPointAtLength(length * i / 40);
            const q = local.transformPoint(point);
            const r = Math.hypot(q.x, q.y);
            if (r < 25 || r > 45) throw Error('Curve outside call band at ' + r);
        }
        const point = ring.screen.transformPoint(p.getPointAtLength(length / 2));
        return [point.x, point.y];
    }""")
    page.mouse.click(*mid)
    expect(page.locator("aside h2")).to_have_text("dial::hands::hour → dial::angle")
    open_details(page)
    page.locator("aside button").filter(has_text="Back to dial").click()

    # An arc and its circle share a single target. Even repeated taps
    # only select or clear. Navigation is explicit in the panel.
    point = on_path(page, '[data-kind=child]:has([data-child="dial::hands"]) > path')
    page.mouse.move(*point)
    expect(page.locator("#caption")).to_have_text("dial::hands")
    for value in ("", "dial"):
        page.touchscreen.tap(*point)
        expect(trace).to_have_value(value)
        assert page.evaluate("camera()") == before
    open_details(page)
    page.get_by_role("button", name="hands", exact=True).click()
    expect(page.locator(".toggle")).to_be_hidden()
    assert page.evaluate("camera()") != before
    page.go_back()
    expect(trace).to_have_value("dial")
    expect(page.locator("#relations")).to_be_visible()
    assert page.evaluate("camera()") == before

    # The module panel also lists both callers and callees.
    page.locator("#relations").get_by_role("button", name=re.compile(r"^crate\b")).click()
    expect(page.locator("aside .pair")).to_have_count(2)
    assert page.evaluate("currentPin.group.curves.length === 1 && currentPin.group.single.pairs.length === 2")
    page.locator("aside .pair button").filter(has_text="hands::hour").click()
    expect(trace).to_have_value("")
    expect(page.locator(".selection b")).to_have_text("hour")
    open_details(page)
    expect(page.get_by_role("button", name="dial::angle", exact=True)).to_be_visible()
    page.locator("aside section button").filter(has_text="clock").click()
    expect(page.locator(".selection b")).to_have_text("clock")
    expect(page.locator("#relations")).to_be_hidden()
    page.go_back()
    expect(page.locator(".selection b")).to_have_text("hour")
    expect(page.locator("#relations")).to_be_visible()
    expect(page.locator("#key")).to_be_visible()
    expect(page.locator(".actions .sigil")).to_have_count(1)

    # Print keeps the pin. SVG keeps the palette. Both fit the same crop.
    page.locator("#in").click()
    before = page.evaluate("camera()")
    page.emulate_media(media="print")
    expect(page.locator("aside")).to_be_hidden()
    expect(page.locator("#sheet")).to_be_hidden()
    page.evaluate("window.dispatchEvent(new Event('beforeprint'))")
    expect(page.locator("main svg")).to_be_visible()
    expect(page.locator("svg.focused > text.selected")).to_have_text("dial::hands::hour")
    expect(page.locator("svg.focused [data-kind=member].selected").first).to_be_visible()
    expect(page.locator("svg.focused [data-trace].selected path").first).to_have_css("stroke", "rgb(0, 0, 0)")
    page.evaluate("window.dispatchEvent(new Event('afterprint'))")
    page.emulate_media(media="screen")
    palette = page.get_by_role("combobox", name="Palette")
    palette.select_option("latte")
    expect(page.locator("html")).to_have_class("latte")
    assert page.evaluate("""() => {
        const data = detail.getContext('2d').getImageData(0, 0, detail.width, detail.height).data;
        return data.some((v, i) => i % 4 === 0 && v === 76 && data[i+1] === 79 && data[i+2] === 105);
    }""")
    day = download_svg(page, "view")
    assert day.findtext("./{*}title") == "dial::hands::hour"
    assert day.findall(".//*[@data-trace][@class='selected']")
    assert day.find(".//*[@opacity='.22']") is not None
    assert day.find("./{*}text[@class='selected']") is None
    assert day.find('.//*[@fill="#4c4f69"]') is not None
    assert day.find('.//*[@fill="#cdd6f4"]') is None
    # Clear the pin to save the same crop at full contrast.
    page.keyboard.press("Escape")
    assert page.evaluate("camera()") == before
    palette.select_option("ink")
    svg = download_svg(page, "view")
    assert svg.findtext("./{*}title") == "clock::dial"
    assert svg.get("viewBox") == "0 0 1280 720"
    assert "data:font/ttf" in svg.findtext(".//{*}style")
    assert any(t.text == "hour" for t in svg.findall(".//{*}text"))
    assert svg.find(".//{*}textPath") is not None
    for element in svg.iter():
        assert element.get("class") != "selected"
        for attr in ("fill", "stroke"):
            assert element.get(attr) in (None, "#000", "none")

    assert page.evaluate("camera()") == before
    expect(page.locator("#key text").first).to_have_attribute("fill", "#000")
    page.set_viewport_size({"width": 390, "height": 844})
    expect(page.locator("#key")).to_be_hidden()
    expect(page.locator("#legend svg").last).to_be_visible()
    page.locator("#find").tap()
    page.locator("#lookup input").fill("clock::time::split")
    page.locator("#lookup input").press("Enter")
    expect(page.locator(".selection b")).to_have_text("split")
    assert page.evaluate("document.documentElement.scrollWidth === innerWidth")
    page.set_viewport_size({"width": 844, "height": 390})
    open_details(page)
    expect(page.locator("aside button span").filter(has_text="clock")).to_be_visible()

    # The crop prints expanded labels. Fit restores the full sheet.
    page.set_viewport_size({"width": 1160, "height": 720})
    page.goto(crowded.as_uri())
    page.wait_for_function("snapshot")
    assert page.evaluate("art.querySelector('[data-detail]').omit")
    page.locator("#in").click()
    assert page.evaluate("!art.querySelector('[data-detail]').omit")
    page.evaluate("window.dispatchEvent(new Event('beforeprint'))")
    expect(page.locator("[data-detail]").first).to_have_count(1)
    page.evaluate("window.dispatchEvent(new Event('afterprint'))")
    page.locator("#fit").click()
    page.evaluate("window.dispatchEvent(new Event('beforeprint'))")
    prefix = page.locator(".prefix").first
    detail = page.locator("[data-detail]").first
    page.emulate_media(media="print")
    expect(prefix).to_have_css("display", "inline")
    expect(detail).to_have_css("display", "none")
    page.evaluate("window.dispatchEvent(new Event('afterprint'))")
    page.emulate_media(media="screen")
    page.locator("#fit").click()

    # In name order this cycle jumps five slots on every call. Grouping
    # neighbours should shorten the paths without changing who calls whom.
    trace.select_option("inks")
    open_details(page)
    page.get_by_role("button", name="Zoom here").click()
    assert page.evaluate("""() => {
        const lines = rings.get('inks').traces;
        const distance = lines.reduce((n, line) => n + line.lastElementChild.getTotalLength(), 0);
        return lines.length === 12 && distance < 6000;
    }""")
    point = on_path(page, '[data-trace="0 5"] path')
    page.mouse.click(*point)
    open_details(page)
    pair = page.locator("aside .pair")
    expect(pair).to_have_count(1)
    expect(pair.locator("button").first).to_contain_text("long_module_name_00::mix")
    expect(pair.locator("button").last).to_contain_text("long_module_name_05::mix")
    check_types(page, types)
    check_dense_map(page, dense)
    check_nested_map(page, nested)
    check_workspace(page, workspace)
    # Single call charts use direct links instead of the map's node IDs.
    page.goto(chart.as_uri())
    page.wait_for_function("snapshot")
    check_list_traces(page)
    page.mouse.click(*on_path(page, "[data-from] path"))
    open_details(page)
    check_show_trace(page)
    page.evaluate("window.dispatchEvent(new Event('beforeprint'))")
    expect(page.locator("svg.focused [data-from].selected")).to_have_count(1)
    expect(page.locator("svg.focused > text.selected")).to_have_text(page.locator(".selection").text_content())
    page.evaluate("window.dispatchEvent(new Event('afterprint'))")
    page.locator(".toggle").click()
    page.locator("aside .pair button").first.click(modifiers=["Shift"])
    page.locator("aside .pair button").last.click(modifiers=["Shift"])
    expect(page.locator(".toggle")).to_have_count(3)
    page.get_by_role("button", name="Show all selected").click()
    page.evaluate("window.dispatchEvent(new Event('beforeprint'))")
    expect(page.locator("svg.focused > text.selected")).to_have_count(3)
    expect(page.locator("svg.focused [data-from].selected").first).to_be_attached()
    page.evaluate("window.dispatchEvent(new Event('afterprint'))")
    svg = download_svg(page, "selection")
    assert len(svg.findall("./{*}text[@class='selected']")) == 3
    # The same sigils and bands also work for an item's syntax.
    page.goto(seal.as_uri())
    page.wait_for_function("snapshot")
    page.locator("#legend").click()
    expect(page.locator("#syntax-key")).to_be_visible()
    expect(page.locator("#call-key")).to_be_hidden()
    expect(page.locator("#guide")).to_contain_text("Sigils")
    page.keyboard.press("Escape")
    pos = page.evaluate("""() => {
        const p = world(marks.get('dial')[0]);
        const view = camera();
        return [view.cx + view.scale * p.e, view.cy + view.scale * p.f];
    }""")
    page.mouse.move(*pos)
    expect(page.locator("#caption")).to_have_text("dial")
    expect(page.locator("#focus")).to_be_hidden()
    page.mouse.click(*pos)
    expect(trace).to_have_value("dial")
    expect(page.locator("aside")).to_be_hidden()
    page.evaluate("window.dispatchEvent(new Event('beforeprint'))")
    expect(page.locator("svg.focused > text.selected")).to_have_text("dial")
    expect(page.locator("svg.focused [data-kind].selected").first).to_have_count(1)
    page.evaluate("window.dispatchEvent(new Event('afterprint'))")
    page.locator("#in").click()
    page.evaluate("window.dispatchEvent(new Event('beforeprint'))")
    expect(page.locator("svg.focused #viewport")).to_have_count(1)
    expect(page.locator("svg.focused > text.selected")).to_have_text("dial")
    expect(page.locator("svg.focused [data-kind].selected").first).to_have_count(1)
    page.evaluate("window.dispatchEvent(new Event('afterprint'))")
    assert download_svg(page, "selection").findtext("./{*}text[@class='selected']") == "dial"
    svg = download_svg(page, "view")
    assert svg.get("viewBox") == page.evaluate("['0', '0', innerWidth, innerHeight].join(' ')")
    assert svg.find(".//*[@id='viewport']") is not None

    page.goto(parser.as_uri())
    page.wait_for_function("snapshot")
    page.mouse.move(*on_path(page, '[data-kind="operator"] [data-wave]'))
    expect(page.locator("#caption")).to_have_text("? · operator · 4 occurrences")
    page.mouse.move(*on_path(page, '[data-kind="call"] [data-wave]'))
    expect(page.locator("#caption")).to_have_text("strip_prefix · call")
    assert not errors, errors
    browser.close()
    print(engine.name, "OK")


def check_types(page, path):
    page.goto(path.as_uri())
    page.set_viewport_size({"width": 320, "height": 568})
    page.keyboard.press("t")
    close = page.get_by_role("button", name="Close search")
    expect(close).to_be_visible()
    filters = page.locator("#type-results").bounding_box()
    assert close.bounding_box()["x"] >= filters["x"] + filters["width"]
    page.set_viewport_size({"width": 390, "height": 844})
    results = page.locator("#lookup section")
    search = page.get_by_role("searchbox")
    search.fill("Data")
    search.press("Enter")
    expect(results.locator("h3")).to_have_text("struct optics::Data")
    expect(results).to_contain_text("No functions declared here")
    assert page.evaluate("!ids.has('optics::Data')")
    results.get_by_role("button", name="Back to results").click()
    expect(search).to_have_value("Data")
    search.fill("Lens")
    search.press("Enter")
    expect(results.locator("h3")).to_have_text("struct shape::Lens")
    results.get_by_role("button", name="optics::Lens").tap()
    expect(results.locator("h3")).to_have_text("impl optics::Lens")
    expect(results.locator("h4")).to_have_count(2)
    expect(results).to_contain_text("fn focus(&mut self) -> f64")
    results.locator("button.method").filter(has_text="focus").tap()
    expect(page.locator(".selection")).to_have_text("optics::Lens::focus")
    open_details(page)
    expect(page.locator("aside")).to_contain_text("impl Adjust for Lens")
    expect(page.locator("aside .signature")).to_have_text("fn focus(&mut self) -> f64")
    expect(page.get_by_role("button", name="optics::Lens::polish", exact=True)).to_be_visible()

    page.locator("#up").tap()
    page.locator("#trace").select_option("optics")
    open_details(page)
    page.get_by_role("button", name="Zoom here").tap()
    point = on_path(page, '[data-kind=owner]:has([data-owner="optics::Lens"]) > path')
    page.touchscreen.tap(*point)
    expect(page.locator("#lookup")).to_be_visible()
    expect(results.locator("h3")).to_have_text("impl optics::Lens")
    page.keyboard.press("Escape")
    expect(page.locator("#lookup")).to_be_hidden()
    expect(page.locator("h1 em")).to_have_text("types::optics")
    page.locator("#find").tap()
    search.fill("impl Adjust")
    page.locator("#type-results").tap()
    expect(search).to_have_value("impl Adjust")
    expect(page.locator("#type-results")).to_have_attribute("aria-pressed", "true")
    expect(results.get_by_role("button")).to_have_count(1)
    expect(results).to_contain_text("optics::Lens")
    search.press("Escape")
    expect(page.locator("#lookup")).to_be_hidden()

    # A type-only module is searchable without inventing a function.
    page.locator("#find").tap()
    search.fill("shape")
    expect(results.locator("small")).to_have_text(["module", "struct"])
    search.press("ArrowDown")
    expect(results.get_by_role("button").first).to_be_focused()
    page.keyboard.press("ArrowDown")
    expect(results.get_by_role("button").last).to_be_focused()
    page.keyboard.press("ArrowUp")
    page.keyboard.press("ArrowUp")
    expect(search).to_be_focused()
    expect(search).to_have_value("shape")
    search.press("Enter")
    expect(page.locator("h1 em")).to_have_text("types::shape")
    expect(page.locator("#trace")).to_be_enabled()
    expect(page.locator("#find")).to_be_visible()
    page.locator("#up").tap()
    page.locator("#trace").select_option("shape")
    open_details(page)
    expect(page.locator("aside")).to_contain_text("0 functions")

    # A module on a shared dial can own all its functions through a child.
    # Both names should frame the same spokes and leave out the Lens methods.
    views = []
    for name in ("optics", "optics::filters", "optics::filters::colour"):
        page.locator("#find").tap()
        search.fill(name)
        search.press("Enter")
        views.append(page.evaluate("camera()"))
    assert views[0] != views[1] == views[2]
    page.locator("#find").tap()
    search.fill("optics::filters::colour::red")
    search.press("Enter")
    open_details(page)
    expect(page.locator("#relations")).to_contain_text("No resolved calls.")
    expect(page.get_by_role("button", name="Show traces")).to_have_count(0)


def check_wheel(page):
    # At ordinary reading distances both large and small maps should
    # move a single snapshot, even across several changes of direction.
    page.wait_for_function("snapshot")
    page.mouse.move(12, 15)
    assert page.evaluate("""async () => {
        magnify(2.5 / zoom);
        const before = snapshot;
        const p = {clientX: 450, clientY: 320};
        const wheel = deltaY => stage.dispatchEvent(new WheelEvent('wheel', {
            ...p, deltaY, cancelable: true
        }));
        const changes = [];
        const observer = new MutationObserver(entries => changes.push(...entries));
        observer.observe(art, {subtree: true, attributes: true, childList: true});
        for (const delta of [-100, 100, 100, -100]) {
            if (!wheel(delta)) return false;
            await new Promise(requestAnimationFrame);
            if (!moving || detail.hidden || snapshot !== before) return false;
        }
        observer.disconnect();
        return changes.length === 0 && Math.abs(zoom - 2.5) < 1e-6 &&
            Math.abs(x) < .01 && Math.abs(y) < .01;
    }""")
    page.wait_for_function("!moving")
    expect(page.locator("#fit")).to_have_text("250%")
    page.locator("#fit").click()


def check_dense_map(page, path):
    page.set_viewport_size({"width": 1280, "height": 800})
    page.goto(path.as_uri())
    expect(page.locator("#palette")).to_have_value("latte")
    check_wheel(page)
    assert page.evaluate("""() => {
        const a = rings.get('sender');
        return a.compact && a.tile && a.traces.length === 320 &&
            links.length === 1 && links[0].pairs.length === 320;
    }""")
    # Probe the actual curves in both rings. A few outside midpoints
    # overlap almost exactly as the 320 callers approach one callee.
    assert page.evaluate("""() => {
        const view = camera();
        function hits(lines) {
            return lines.filter(line => {
                const path = line.lastElementChild;
                const p = world(path).transformPoint(midpoint(path));
                return pick({clientX: view.cx + p.x * view.scale,
                             clientY: view.cy + p.y * view.scale}) === line;
            }).length;
        }
        return hits(links[0].pairs) >= 300 && hits(rings.get('sender').traces) === 320;
    }""")
    # Choosing an internal line on the cached circle should give the
    # same single-pair panel as choosing a line between circles.
    point = on_path(page, "[data-functions] [data-trace] path")
    page.mouse.click(*point)
    expect(page.locator("aside h2")).to_contain_text(" → sender::")
    open_details(page)
    expect(page.locator("aside .pair")).to_have_count(1)
    wait_lit(page, "[data-port]", 2)
    page.locator(".remove").click()
    expect(page.locator("#sheet")).to_be_visible()
    page.mouse.move(12, 15)
    page.locator("#trace").select_option("sender")
    open_details(page)
    page.get_by_role("button", name="Zoom here").click()
    expect(page.locator(".selection b")).to_have_text("sender")
    page.locator(".remove").click()
    assert page.evaluate("rings.get('sender').compact")

    # Click on a cached stroke. Its function and all three neighbours
    # should still be identifiable before any names have been drawn.
    x, y, name = page.evaluate("""() => {
        const ring = rings.get("sender");
        const slot = ring.members[40];
        const p = ring.screen.transformPoint(midpoint(slot.wave));
        return [p.x, p.y, slot.dataset.child];
    }""")
    page.mouse.move(x, y)
    expect(page.locator("#caption")).to_have_text(name)
    wait_lit(page, "[data-functions] [data-trace]", 2)
    wait_lit(page, "[data-from] [data-trace]", 1)
    expect(page.locator("#focus")).to_be_visible()
    page.mouse.move(15, 15)
    wait_lit(page, "[data-trace]", 0)
    expect(page.locator("#focus")).to_be_hidden()
    page.mouse.click(x, y)
    expect(page.locator("aside h2")).to_have_text(name)
    open_details(page)
    page.get_by_role("button", name="receiver::collect", exact=True).hover()
    wait_lit(page, "[data-trace]", 1)
    page.mouse.move(15, 15)
    wait_lit(page, "[data-trace]", 3)
    page.get_by_role("button", name="Zoom to function").click()
    # Watch one actual spoke change from a stroke to a name. Drawing it
    # on the way back out must restore the same opacity, even inside a fade.
    assert page.evaluate("""() => {
        const {ring, wave} = activeTrace;
        if (!wave.label.querySelector('text') || wave.em * ring.screen.a < 15) return false;
        const ctx = context(document.createElement('canvas'));
        ctx.globalAlpha = .5;
        let bar, name;
        ctx.stroke = path => { if (path === pen(wave)) bar = ctx.globalAlpha; };
        ctx.fillText = () => { name = ctx.globalAlpha; };
        function sample(size) {
            bar = name = 0;
            spoke(ctx, wave, size / wave.em);
            return [bar, name];
        }
        const [a, b, c, back] = [7, 10, 13, 10].map(sample);
        return a[0] > b[0] && b[0] > c[0] && !c[0] &&
            !a[1] && a[1] < b[1] && b[1] < c[1] && c[1] === .5 &&
            b[0] === back[0] && b[1] === back[1] && ctx.globalAlpha === .5;
    }""")
    page.mouse.move(390, 370)
    page.mouse.down()
    page.mouse.move(440, 395, steps=4)
    page.mouse.up()
    expect(page.locator("#detail")).to_be_visible()
    page.mouse.wheel(0, -48)
    page.wait_for_function("!moving")
    expect(page.locator("aside h2")).to_have_text(name)
    # Print while only a small fraction of the spokes are in the viewport.
    page.evaluate("window.dispatchEvent(new Event('beforeprint'))")
    assert 0 < page.locator("[data-kind=member] text").count() < 321
    expect(page.locator("svg.focused > text.selected")).to_have_text(name)
    expect(page.locator("svg.focused [data-trace].selected")).to_have_count(3)
    page.evaluate("window.dispatchEvent(new Event('afterprint'))")
    before = page.evaluate("camera()")
    page.keyboard.press("Escape")
    expect(page.locator("aside")).to_be_hidden()
    assert page.evaluate("camera()") == before
    page.keyboard.press("0")
    assert page.evaluate("rings.get('sender').compact")

    # A coloured background in the SVG must still leave white paper.
    page.emulate_media(media="print")
    page.evaluate("window.dispatchEvent(new Event('beforeprint'))")
    expect(page.locator("main svg > rect")).to_have_css("fill", "rgb(255, 255, 255)")
    expect(page.locator("svg.focused")).to_have_count(0)
    expect(page.locator("main svg :is(canvas, image)")).to_have_count(0)
    expect(page.locator("[data-trace]")).to_have_count(640)
    expect(page.locator("[data-kind=member] text")).to_have_count(321)
    page.evaluate("window.dispatchEvent(new Event('afterprint'))")
    page.emulate_media(media="screen")
    assert page.evaluate("rings.get('sender').compact")
    svg = download_svg(page, "whole")
    assert len(svg.findall(".//*[@data-trace]")) == 640
    assert len(svg.findall(".//*[@data-kind='member']")) == 321
    assert svg.find(".//{*}foreignObject") is None
    assert svg.find(".//{*}image") is None
    assert svg.find('.//*[@fill="#4c4f69"]') is not None
    assert svg.find("./{*}rect").get("fill") == "#eff1f5"

    # Follow a caller near the bottom of a long list. Even if the window
    # changes size in between, Back should restore the list and its view.
    page.keyboard.press("/")
    page.get_by_role("searchbox").fill("receiver::collect")
    page.keyboard.press("Enter")
    expect(page.locator(".toggle")).to_be_focused()
    page.keyboard.press("Enter")
    callers = page.locator("#relations summary")
    expect(callers).to_have_text("Called by (320)")
    expect(page.locator(".neighbour")).to_have_count(0)
    check_function_traces(page, 320)
    callers.click()
    wire = page.get_by_role("button", name="Show trace from sender::run315")
    wire.scroll_into_view_if_needed()
    offset = page.evaluate("relations.scrollTop")
    assert offset > 0
    before = map_position(page)
    wire.press("Enter")
    expect(page.locator(".selection b")).to_have_text(["run315", "collect"])
    expect(page.locator("#relations")).to_be_hidden()
    page.set_viewport_size({"width": 1280, "height": 740})
    page.wait_for_function("snapshot.height === 740")
    page.go_back()
    expect(page.locator("#relations")).to_be_visible()
    expect(wire).to_be_in_viewport()
    assert page.evaluate("relations.scrollTop") == offset
    assert map_position(page) == before


def map_position(page):
    """Zoom and drawing coordinates under the centre of the viewport."""
    return page.evaluate("[zoom, -x / camera().scale, -y / camera().scale].map(n => n.toFixed(6))")


def check_nested_map(page, path):
    # Shift-select a function below the detail threshold. Its internal and
    # external calls must become available without zooming there first.
    size = page.viewport_size
    page.set_viewport_size({"width": 320, "height": 360})
    page.goto(path.as_uri())
    page.wait_for_function("snapshot")
    # The whole sky already fits. The endpoints inside it cannot extend
    # the bounds of a comparison, so its layer should stay unopened.
    assert page.evaluate("""async () => {
        const parts = await selectionParts(['sky', ...linesByPair.values()]);
        return parts.lines.length > 1 && !rings.get('sky').interior;
    }""")
    tick, bell = "sky::north::clock::tick", "sky::north::bell::ring"
    page.keyboard.press("/")
    search = page.get_by_role("searchbox")
    search.fill(tick)
    before = page.evaluate("camera()")
    search.press("ArrowDown")
    expect(page.locator("#lookup section button").first).to_be_focused()
    page.keyboard.press("Shift+Enter")
    expect(page.locator(".selection")).to_have_text(tick)
    assert page.evaluate("camera()") == before
    page.locator(".toggle").click()
    wire = page.get_by_role("button", name="Show trace to sky::north::clock::reset")
    expect(wire).to_be_visible()
    expect(page.get_by_role("button", name="Show trace from main")).to_be_attached()
    expect(page.locator(".neighbour small")).to_have_text("×2")
    assert page.evaluate("zoom === 1")
    check_function_traces(page, 3)
    wire.scroll_into_view_if_needed()
    offset = page.evaluate("relations.scrollTop")
    assert offset > 0
    wire.click()
    expect(page.locator("#relations")).to_be_hidden()
    page.go_back()
    expect(wire).to_be_in_viewport()
    assert page.evaluate("relations.scrollTop") == offset

    # Printing between a zoom and the next frame must leave the visible
    # children free to load.
    page.set_viewport_size({"width": 320, "height": 200})
    page.reload()
    page.wait_for_function("snapshot")
    assert page.evaluate("""() => {
        const sky = rings.get('sky');
        const {a, e, f} = sky.position;
        centerView(e, f, 1 / a);
        window.dispatchEvent(new Event('beforeprint'));
        return queue.has(sky);
    }""")
    page.wait_for_function("!queue.size")
    page.evaluate("window.dispatchEvent(new Event('afterprint'))")
    page.wait_for_function("!queue.size && rings.get('sky').children.some(c => c.open)")
    # Changing the shape of the window preserves the point under its centre.
    before = map_position(page)
    page.set_viewport_size(size)
    page.wait_for_function("snapshot.width === innerWidth && !queue.size")
    assert map_position(page) == before
    page.keyboard.press("0")
    page.wait_for_function("zoom === 1 && !queue.size")
    trace = page.locator("#trace")
    title = page.locator("aside h2")
    assert page.evaluate("""() => {
        const sky = rings.get('sky');
        return sky.children.length === 2 && sky.leads.length === 2 && sky.traces.length === 1 &&
            sky.leads.every(g => g.strength > 0 && g.strength < .5 &&
                g.line.dataset.trace === g.dataset.lead && g.line.leads.includes(g));
    }""")
    # Enlarging a rim through 100 px used to add all the ticks, stars and
    # counts in a single frame. The same zoom must look identical on return.
    assert page.evaluate("""() => {
        const sky = rings.get('sky');
        const {a, e, f} = sky.position;
        function opacity(radius) {
            centerView(e, f, radius / (500 * a));
            return sky.bezel.omit ? 0 : sky.bezel.fade;
        }
        const values = [55, 85, 99, 101, 115, 145].map(opacity);
        const back = opacity(99);
        fit();
        return values[0] === 0 && values.at(-1) === 1 && values[2] === back &&
            values[3] - values[2] < .05 && values.every((v, i) => !i || v > values[i-1]);
    }""")
    page.wait_for_function("zoom === 1 && !queue.size")
    # Pick both an external call and one drawn inside the miniature.
    page.mouse.click(*on_path(page, '[data-from="crate"] [data-trace] path'))
    expect(title).to_have_text("main → " + tick)
    open_details(page)
    expect(page.locator("aside")).to_contain_text("2 call sites")
    assert page.evaluate("activeTrace.leads[0].ring === rings.get('sky')")
    # The highlighted outer line and its continuation inside the rim
    # must survive moving them above the faded surroundings in colour.
    paths = page.evaluate("""[activeTrace, ...activeTrace.leads]
        .map(line => line.lastElementChild.getAttribute('d'))""")
    selection = download_svg(page, "selection")
    for attr, geometry in zip(("data-trace", "data-lead"), paths, strict=True):
        line = selection.find(f".//*[@{attr}][@class='selected']/{{*}}path")
        assert line is not None and line.get("d") == geometry
    check_show_trace(page)
    page.locator("#fit").click()
    page.locator(".remove").click()
    page.mouse.click(*on_path(page, "[data-functions] [data-trace] path"))
    expect(title).to_have_text(tick + " → " + bell)
    assert page.evaluate("activeTrace.inner === rings.get('sky')")

    # Print and export use exactly the same routes, even with a call pinned.
    paths = page.evaluate("""() => [...art.querySelectorAll('[data-trace] path')]
        .map(p => p.getAttribute('d'))""")
    svg = download_svg(page, "whole")
    assert len(svg.findall('.//*[@class="map-key"]//{*}text')) == 6
    assert len(svg.findall(".//*[@data-ray]")) == 53
    assert [p.get("d") for p in svg.findall(".//*[@data-trace]/{*}path")] == paths
    page.evaluate("window.dispatchEvent(new Event('beforeprint'))")
    expect(page.locator("[data-mini]")).to_have_count(2)
    expect(page.locator("[data-ray]")).to_have_count(53)
    expect(page.locator("[data-lead]")).to_have_count(2)
    assert page.locator("[data-trace] path").evaluate_all("ps => ps.map(p => p.getAttribute('d'))") == paths
    page.evaluate("window.dispatchEvent(new Event('afterprint'))")

    # A call crosses the same point and the name stays near the rim
    # through both the miniature and the label detail thresholds.
    assert page.evaluate("""async name => {
        const ring = await circleAt(atlas.nodes[ids.get(name)][1]);
        const {e, f, a} = ring.position;
        const wire = currentPin?.local;
        const path = wire.lastElementChild;
        const geometry = path.getAttribute('d');
        for (const r of [38, 45, 39, 50, 62, 100, 185, 310, 50, 38]) {
            centerView(e, f, r / (500 * a));
            if (r === 50 && (Math.abs(ring.mini.blend - .5) > .001 ||
                ring.name.preferred !== 5 * ring.mini.labels[0].preferred)) return false;
            if (r < 40 && (ring.mini.blend || ring.mini.labels[0].preferred)) return false;
            if (r >= 62 && ring.mini.blend !== 1) return false;
            const end = visibleMember(ids.get(name));
            const title = ring.active ? ring.name : ring.mini.labels[0];
            const arc = reference(title.firstElementChild);
            const p = world(title).transformPoint(midpoint(arc));
            const height = (f - p.y) / (500 * a);
            if (title.omit || title.textContent !== 'clock' ||
                height < .75 || height > .85) return false;
            if (art !== originalMap || wire !== currentPin?.local || !lit.has(wire) ||
                path.getAttribute('d') !== geometry || !lit.has(end) ||
                (end.ring === ring) !== (r >= 40)) return false;
        }
        fit();
        return true;
    }""", tick)
    open_details(page)
    page.get_by_role("button", name="Back to sky").click()
    expect(page.locator("aside")).to_contain_text("Child modules (2)")
    expect(page.locator("aside")).to_contain_text("north::clock")
    expect(page.locator("aside")).to_contain_text("north::bell")
    expect(page.locator("aside")).to_contain_text("Calls between children (1)")
    page.get_by_text("Functions (53)", exact=True).click()
    star = page.locator("aside").get_by_text("sky::north::clock::star_47", exact=True)
    star.click()
    expect(title).to_have_text("sky::north::clock::star_47")
    page.go_back()
    expect(star).to_be_in_viewport()
    page.locator("aside").get_by_text(tick, exact=True).click()
    expect(title).to_have_text(tick)
    open_details(page)
    expect(page.locator("aside")).to_contain_text("main")
    expect(page.get_by_role("button", name=bell, exact=True)).to_be_visible()
    reset = "sky::north::clock::reset"
    page.get_by_role("button", name=reset, exact=True).click()
    expect(page.locator("h1 em")).to_have_text("nested::sky::north::clock")
    expect(title).to_have_text(reset)
    expect(page.locator(".toggle")).to_have_attribute("aria-expanded", "false")
    wait_lit(page, "[data-trace]", 1)
    page.go_back()
    expect(title).to_have_text(tick)
    expect(page.locator(".toggle")).to_have_attribute("aria-expanded", "true")
    assert page.evaluate("art === originalMap")
    page.locator(".remove").click()

    # Find the same label on the canvas. Select its local call on the
    # nested dial and make sure the printed path survives the crop.
    point = page.evaluate("""name => {
        const member = visibleMember(ids.get(name));
        const p = member.ring.screen.transformPoint(midpoint(member.wave));
        return [p.x, p.y];
    }""", tick)
    page.mouse.click(*point)
    expect(title).to_have_text(tick)
    # The compact ray and the readable name toggle the same selection.
    page.locator("#fit").click()
    assert page.evaluate("name => pins.has(ids.get(name)) && lit.has(visibleMember(ids.get(name)))", tick)
    page.keyboard.press("/")
    page.locator("#lookup input").fill(tick)
    page.locator("#lookup section button").first.click(modifiers=["Shift"])
    expect(page.locator("aside")).to_be_hidden()
    page.keyboard.press("/")
    page.locator("#lookup input").fill(tick)
    page.locator("#lookup input").press("Enter")
    expect(title).to_have_text(tick)
    open_details(page)
    page.get_by_role("button", name="Back to sky::north::clock").click()
    page.locator("aside summary").filter(has_text="Internal calls").click()
    page.locator("aside button").filter(has_text=tick + " → " + reset).click()
    expect(title).to_have_text(tick + " → " + reset)
    check_show_trace(page)
    page.evaluate("window.dispatchEvent(new Event('beforeprint'))")
    expect(page.locator("svg.focused > text.selected")).to_have_text(tick + " → " + reset)
    expect(page.locator("svg.focused [data-trace].selected")).to_have_count(1)
    assert page.evaluate("""() => {
        const svg = plate.querySelector('svg');
        const ids = [...svg.querySelectorAll('[id]')].map(el => el.id);
        return new Set(ids).size === ids.length &&
            [...svg.querySelectorAll('textPath, use')].every(el => ids.includes(el.href.baseVal.slice(1)));
    }""")
    page.evaluate("window.dispatchEvent(new Event('afterprint'))")

    # A skipped ancestor has no separate dial. Up still reaches the
    # enclosing circle, and the root breadcrumb returns to fit.
    page.locator("#up").click()
    expect(page.locator("h1 em")).to_have_text("nested::sky")
    point = page.evaluate("""() => {
        const {e, f} = rings.get('sky::north::clock').screen;
        return [e, f];
    }""")
    before = page.evaluate("camera()")
    for name in ("sky::north::clock", "", "sky::north::clock"):
        page.touchscreen.tap(*point)
        expect(trace).to_have_value(name)
        assert page.evaluate("camera()") == before
    # At a distance the same pin belongs to the miniature. Another
    # miniature connected by a call must keep its lighter ink.
    assert page.evaluate("""() => {
        const ring = rings.get('sky::north::clock');
        const {e, f, a} = ring.position;
        centerView(e, f, 30 / (500 * a));
        return !ring.active && related.has(ring.mini);
    }""")
    page.evaluate("window.dispatchEvent(new Event('beforeprint'))")
    expect(page.locator("svg.focused [data-mini].selected > title")).to_have_text("sky::north::clock")
    expect(page.locator("svg.focused [data-mini].neighbour > title")).to_have_text("sky::north::bell")
    page.evaluate("window.dispatchEvent(new Event('afterprint'))")
    open_details(page)
    page.get_by_role("button", name="Zoom here").tap()
    expect(page.locator("h1 em")).to_have_text("nested::sky::north::clock")
    page.get_by_role("button", name="Up to nested", exact=True).first.press("Enter")
    expect(page.locator("h1 em")).to_have_text("nested")
    expect(page.locator("#fit")).to_have_text("100%")
    expect(page.locator(".toggle")).to_be_hidden()
    check_panel_position(page)


def check_workspace(page, path):
    page.goto(path.as_uri())
    page.wait_for_function("snapshot")
    title = page.locator("h1 em")
    expect(title).to_have_text("observatory")
    page.locator("#legend").click()
    expect(page.locator("#crate-key")).to_be_visible()
    page.keyboard.press("Escape")
    assert page.evaluate("""() => [...rings.values()].filter(r => !r.mini).every(r => r.frame) &&
        rings.get('observatory').children.every(c => c.frame)""")
    # A cross-package call can be followed through a library and a binary.
    page.mouse.click(*on_path(page, "[data-from] [data-trace] path"))
    expect(page.locator("aside h2")).to_contain_text("observe → glass::lens::focus")
    page.locator(".remove").click()
    # The space inside the top corner is outside the circular dial.
    tip = page.evaluate("""() => {
        const ring = rings.get('observatory');
        const {a, e, f} = ring.screen;
        return [e, f - 0.93 * a * ring.radius];
    }""")
    page.mouse.click(*tip)
    expect(page.locator("#trace")).to_have_value("observatory")
    open_details(page)
    page.get_by_role("button", name="Zoom here").click()
    expect(title).to_have_text("observatory::observatory")
    page.wait_for_function("!queue.size")
    assert page.evaluate("rings.get('observatory').children.every(c => c.full.frame)")
    point = page.evaluate("""() => {
        const {e, f} = rings.get('observatory::observatory_bin').screen;
        return [e, f];
    }""")
    page.mouse.click(*point)
    expect(page.locator("#trace option:checked")).to_have_text("observatory::observatory_bin · crate")
    page.get_by_role("button", name="Up to observatory", exact=True).first.press("Enter")
    expect(title).to_have_text("observatory")
    expect(page.locator("#trace")).to_have_value("")

    # The library has its own child map. Pin its rim, then add the
    # outgoing call where it crosses the inside of that same rim.
    library = "observatory::observatory"
    page.keyboard.press("/")
    page.get_by_role("searchbox").fill("observatory::" + library)
    page.keyboard.press("Enter")
    expect(title).to_have_text("observatory::" + library)
    page.wait_for_function("!queue.size")
    rim, crossing = page.evaluate("""name => {
        const ring = rings.get(name), {a, e, f} = ring.screen;
        const lead = ring.leads.find(l => !l.line.inner);
        const path = lead.lastElementChild, view = camera();
        const p = world(path).transformPoint(midpoint(path));
        return [[e, f - 420 * a], [view.cx + view.scale * p.x, view.cy + view.scale * p.y]];
    }""", library)
    page.mouse.click(*rim)
    expect(page.locator("#trace")).to_have_value(library)
    # The overlay must leave the ordinary artwork intact inside the ring.
    assert page.evaluate("""name => {
        const {a, e, f} = rings.get(name).screen;
        const d = overlay.width / innerWidth, r = 300 * a * d;
        const pixels = context(overlay).getImageData(e*d-r, f*d-r, 2*r, 2*r);
        return !overlay.hidden && pixels.data.every((v, i) => i%4 !== 3 || v === 0);
    }""", library)
    open_output(page, "selection", "paper")
    page.locator("#shape").select_option("poster")
    page.wait_for_function("proof && proof.svg.querySelector('.poster')")
    assert page.evaluate("""() => {
        const svg = proof.svg;
        return svg.querySelectorAll('.crate-frame').length === 1 &&
            !svg.querySelector('[data-lead], [data-from]') &&
            !!svg.querySelector('[data-trace]');
    }""")
    page.keyboard.press("Escape")
    svg = download_svg(page, "selection", "auto")
    inside = svg.findall(".//*[@data-kind='crate'][@class='selected']//*[@data-lead]")
    assert len(inside) == 2 and all(float(g.get("stroke-opacity")) < 1 for g in inside)
    # Only the segment through the enclosing package is emphasized.
    assert len(svg.findall(".//*[@data-lead][@class='neighbour']")) == 1
    assert not svg.findall(".//*[@data-lead][@class='selected']")
    page.keyboard.down("Shift")
    page.mouse.click(*crossing)
    page.keyboard.up("Shift")
    expect(page.locator(".toggle")).to_have_count(2)
    assert page.evaluate("name => direct.size === 1 && pins.has(name)", library)
    svg = download_svg(page, "selection")
    bright = svg.findall(".//*[@data-lead][@class='selected']")
    assert len(bright) == 3 and len({g.get("data-lead") for g in bright}) == 1


def check_panel_position(page):
    # Put a real call under the space reserved for the optional panel.
    # Opening and folding it must never move or repaint the artwork.
    for width, height, x, y in [(1280, 800, 1100, 643), (320, 568, 163, 427), (390, 844, 193, 703)]:
        page.set_viewport_size({"width": width, "height": height})
        page.evaluate("new Promise(done => requestAnimationFrame(() => requestAnimationFrame(done)))")
        page.evaluate("""([px, py]) => {
            const path = art.querySelector('[data-from="crate"] [data-trace] path');
            const p = world(path).transformPoint(midpoint(path));
            zoom = 2.5;
            x = px - innerWidth / 2 - camera().scale * p.x;
            y = py - innerHeight / 2 - camera().scale * p.y;
            settle();
            window.beforePin = snapshot;
        }""", [x, y])
        before = page.evaluate("camera()")
        page.touchscreen.tap(x, y)
        expect(page.locator("aside h2")).to_contain_text("main → sky::north::clock::tick")
        assert page.evaluate("camera()") == before
        assert page.evaluate("([x,y]) => document.elementFromPoint(x, y) === stage", [x, y])
        expect(page.locator(".selection")).to_be_visible()
        expect(page.locator(".selection b")).to_have_text(["main", "tick"])
        expect(page.locator(".selection")).to_have_text("main → sky::north::clock::tick")
        expect(page.locator(".toggle")).to_have_accessible_name(
            "Selection details for main → sky::north::clock::tick"
        )
        assert page.evaluate("""() => {
            const l = $('#legend').getBoundingClientRect();
            const r = $('.handle').getBoundingClientRect();
            const z = $('footer').getBoundingClientRect();
            const fits = innerWidth <= 600 ? r.bottom < z.top && r.top >= z.y - 55 :
                z.right < r.x && innerHeight - r.bottom <= 20;
            return l.x <= 20 && l.right < z.x && fits && innerWidth - r.right <= 20 &&
                innerHeight - l.bottom <= 20 && $('#trace').clientWidth >= 90 &&
                document.documentElement.scrollWidth === innerWidth;
        }""")
        pin = page.evaluate("bookmark()")
        open_details(page)
        assert page.evaluate("camera()") == before
        page.locator(".toggle").tap()
        expect(page.locator("#relations")).to_be_hidden()
        assert page.evaluate("bookmark()") == pin
        assert page.evaluate("snapshot === beforePin")
        # Chromium can release the touch highlight between Space down
        # and up, cancelling the native button's keyboard click.
        page.wait_for_function("!$('.toggle').matches(':active')")
        page.locator(".toggle").press("Enter")
        expect(page.locator("#relations")).to_be_visible()
        expect(page.locator("aside .pair")).to_have_count(1)
        page.locator(".toggle").press("Space")
        expect(page.locator("#relations")).to_be_hidden()
        page.locator(".remove").tap()
        expect(page.locator(".toggle")).to_be_hidden()
        assert page.evaluate("camera()") == before
        assert page.evaluate("snapshot === beforePin")

        # Even identically named methods keep separate rows and the
        # qualified path in the accessible label on a narrow display.
        long_call = "nested::" + "long_path::" * 10 + "Clock::new → other::Dial::new"
        page.evaluate("""name => {
            pin('crate');
            const summary = $('.selection');
            summary.replaceChildren();
            writeSummary(summary, name);
        }""", long_call)
        expect(page.locator(".selection b")).to_have_text(["new", "new"])
        assert page.evaluate("""() => {
            const box = $('.toggle').getBoundingClientRect();
            return [...document.querySelectorAll('.selection b')].every(b => {
                const r = b.getBoundingClientRect();
                return r.left >= box.left && r.right <= box.right && r.width >= b.scrollWidth - 1;
            }) && box.right <= $('.remove').getBoundingClientRect().left;
        }""")
        page.locator(".remove").click()

    # Both module lists scroll on a phone. Reopen one halfway through,
    # then switch to a fresh selection while the card is folded.
    page.locator("#trace").select_option("sky")
    open_details(page)
    offset = page.evaluate("relations.scrollTop = relations.scrollHeight / 4; relations.scrollTop")
    assert offset > 0
    page.locator(".toggle").tap()
    page.locator(".toggle").tap()
    assert page.evaluate("relations.scrollTop") == offset
    page.locator(".toggle").tap()
    page.locator("#trace").select_option("crate")
    open_details(page)
    assert page.evaluate("relations.scrollHeight > relations.clientHeight && relations.scrollTop === 0")
    page.locator(".remove").tap()
    page.set_viewport_size({"width": 1280, "height": 800})


def drawings(folder):
    crowded = Path(folder) / "crowded.rs"
    crowded.write_text(
        "mod inks {"
        + "".join(
            f"mod long_module_name_{i:02} {{ pub fn mix() "
            f"{{ super::long_module_name_{(i+5)%12:02}::mix(); }} }}"
            for i in range(12)
        )
        + "}",
        encoding="utf-8",
    )
    types = Path(folder) / "types.rs"
    types.write_text("""
        mod shape { pub struct Lens; }
        mod optics {
            use super::shape::Lens;
            struct Data;
            mod filters { mod colour { fn red() {} fn blue() {} } }
            impl Lens { fn polish(&self) {} }
            impl Adjust for Lens { fn focus(&mut self) -> f64 { self.polish(); 0.5 } }
        }
    """, encoding="utf-8")
    dense = Path(folder) / "dense.rs"
    dense.write_text(
        "mod receiver { pub fn collect() {} } mod sender {"
        + "".join(
            f"fn run{i:03}() {{ run{(i+1)%320:03}(); crate::receiver::collect(); }}"
            for i in range(320)
        )
        + "}",
        encoding="utf-8",
    )

    nested = Path(folder) / "nested.rs"
    nested.write_text(
        "mod sky { pub mod north {"
        "pub mod clock { pub fn tick() { reset(); super::bell::ring(); } fn reset() {}"
        + "".join(f"fn star_{i}() {{}}" for i in range(50))
        + "} pub mod bell { pub fn ring() { crate::listen(); } } } }"
        "fn listen() {} fn main() { sky::north::clock::tick(); sky::north::clock::tick(); }",
        encoding="utf-8",
    )

    project = Path(folder) / "observatory"
    (project / "src").mkdir(parents=True, exist_ok=True)
    (project / "glass/src").mkdir(parents=True, exist_ok=True)
    manifest = project / "Cargo.toml"
    manifest.write_text("""
        [package]
        name = "observatory"
        version = "0.1.0"
        edition = "2024"
        [workspace]
        members = ["glass"]
        [dependencies]
        glass = { path = "glass" }
    """, encoding="utf-8")
    (project / "src/main.rs").write_text("fn main() { observatory::observe(); }")
    (project / "src/lib.rs").write_text(
        "pub fn observe() { glass::lens::focus(); }"
        "pub mod preview { pub fn point() { super::observe(); } }"
    )
    (project / "glass/Cargo.toml").write_text(
        "[package]\nname='glass'\nversion='0.1.0'\nedition='2024'"
    )
    (project / "glass/src/lib.rs").write_text("pub mod lens { pub fn focus() {} }")

    def draw(*args, name=None):
        target = Path(folder) / (name or Path(args[0]).with_suffix(".html").name)
        subprocess.run(
            ["cargo", "run", "--quiet", "--locked", "--", *args, "-o", target],
            check=True,
        )
        return target

    clock = "gallery/clock/clock.rs"
    return (
        draw(clock), draw(crowded), draw(types), draw(dense, "--theme", "latte", "--background"),
        draw(clock, "--item", "dial", "--view", "seal", name="seal.html"),
        draw(nested),
        draw("--workspace", "--manifest-path", manifest, name="workspace.html"),
        draw(clock, "--item", "hands::hour", "--view", "calls", name="chart.html"),
        draw("gallery/parser/parser.rs"),
    )


if __name__ == "__main__":
    with TemporaryDirectory() as folder, sync_playwright() as playwright:
        files = drawings(folder)
        for browser_type in (playwright.chromium, playwright.firefox):
            check(browser_type, *files)

use crate::{
    Drawings, Page,
    files::{pdf, png, print_page, read_svg, save},
    navigation::on_path,
};
use serde_json::json;
use thirtyfour::Key;

pub fn open_output(page: &Page, area: &str, mode: &str) {
    page.button("Print and export").click();
    for option in [area, mode] {
        if !option.is_empty() {
            page.el(&format!("#output input[value={option}]"))
                .check(true);
        }
    }
    page.wait("proof && proofImage.complete && proofImage.naturalWidth > 0");
}

pub fn svg(page: &Page, area: &str, frame: &str) {
    open_output(page, area, "svg");
    if !frame.is_empty() {
        page.el("#shape").select(frame);
    }
    read_svg(page);
}

pub fn page_sizes(page: &Page) {
    // Download the actual files offline, independently of the system printer.
    let before = page.js("bookmark()");
    open_output(page, "whole", "pdf");
    page.el("#shape").select("poster");
    let size = page.el("#paper-size");
    let portrait = page.el("input[value=portrait]");
    let landscape = page.el("input[value=landscape]");
    let (w, h) = (page.el("#page-width"), page.el("#page-height"));
    let unit = page.el("#page-unit");
    // A preset can become custom before the preview is ready. Switching
    // units and back should recover the exact size, even from whole pixels.
    page.js(r#"(() => {
        for (const key of ['a2', 'custom']) {
            paperSize.value = key;
            paperSize.dispatchEvent(new Event('change', {bubbles: true}));
        }
    })()"#);
    w.value("420");
    h.value("594");
    unit.select("in");
    w.value("16.5354");
    unit.select("mm");
    w.value("420");
    h.value("594");
    page.el("#output input[value=png]").check(true);
    unit.select("px");
    w.value("4961");
    unit.select("mm");
    w.value("420");
    h.value("594");
    page.el("#output input[value=pdf]").check(true);
    size.select("a0");
    page.el("#output-theme").select("latte");
    page.el("#output input[value=png]").check(true);
    page.el("#output-theme").value("latte");
    page.el("#output input[value=pdf]").check(true);
    page.el("#output-theme").value("latte");
    page.el("#ppi").hidden();
    let data = save(page, "pdf");
    let commands = pdf(&data, 841. * 72. / 25.4, 1189. * 72. / 25.4);
    assert!(!String::from_utf8_lossy(&data).contains("/Subtype /Image"));
    let label: String = "minute"
        .encode_utf16()
        .map(|unit| format!("{unit:04x}"))
        .collect();
    assert!(String::from_utf8_lossy(&commands).contains(&format!("/ActualText <feff{label}>")));

    open_output(page, "view", "pdf");
    // Follow the frame until the reader picks an orientation. A frame or
    // area change must leave that choice and the actual output size alone.
    size.select("poster24");
    page.el("#shape").select("wallpaper");
    landscape.checked(true);
    page.el("#shape").select("poster");
    portrait.checked(true);
    portrait.click();
    page.el("#shape").select("wallpaper");
    portrait.checked(true);
    page.el("#shape").select("poster");
    landscape.check(true);
    page.el("#shape").select("square");
    size.value("poster24");
    landscape.checked(true);
    page.el("#output-help").contains("36 × 24 in");
    page.el("#output input[value=whole]").check(true);
    page.el("#shape").select("poster");
    size.el("option:checked").text("Poster · 36 × 24 in");
    pdf(&save(page, "pdf"), 36. * 72., 24. * 72.);

    open_output(page, "view", "pdf");
    page.el("#shape").select("poster");
    size.select("poster18");
    portrait.press(Key::Right);
    landscape.checked(true);
    page.el("#output-help").contains("24 × 18 in");
    size.el("option:checked").text("Poster · 24 × 18 in");
    size.el("option[value=a2]").text("A2 · 594 × 420 mm");
    size.select("custom");
    w.value("24");
    size.select("a2");
    page.el("#output-help").contains("594 × 420 mm");
    size.select("custom");
    portrait.check(true);
    w.value("420");
    size.el("option[value=poster18]")
        .text("Poster · 18 × 24 in");
    unit.select("in");
    w.fill("0");
    page.el("#proof span").contains("positive width");
    landscape.enabled(false);
    page.el("#save").enabled(false);
    h.fill("15");
    // Change units in the same turn as an edit, before the preview can rebuild.
    page.js(r#"(() => {
        pageWidth.value = 10;
        pageWidth.dispatchEvent(new Event('input'));
        pageUnit.value = 'mm';
        pageUnit.dispatchEvent(new Event('change', {bubbles: true}));
    })()"#);
    w.value("254");
    h.value("381");
    unit.select("in");
    w.value("10");
    h.value("15");
    w.fill("22.5");
    landscape.checked(true);
    page.wait("proof && proof.size.width === 1620");
    page.check(
        r#"(() => {
        const box = proof.svg.viewBox.baseVal;
        const corner = proof.svg.querySelector('.sheet-frame > g > g');
        return Math.abs(box.width / box.height - 1.5) < .0001 &&
            Math.abs(transform(corner).e - 731) < .001;
    })()"#,
    );
    pdf(&save(page, "pdf"), 22.5 * 72., 15. * 72.);

    open_output(page, "whole", "png");
    size.select("a0");
    page.el("#ppi").select("600");
    page.el("#proof span").contains("lower resolution");
    page.el("#save").enabled(false);
    size.select("letter");
    page.el("#ppi").select("150");
    page.el("#output-help").contains("1275 × 1650 px");
    size.el("option:checked").text("US Letter · 8.5 × 11 in");
    let rows = png(&save(page, "png"), 1275, 1650, Some(5906));

    // Cross a strip boundary and check both the ink and the background.

    // Firefox composites the fractional SVG edge slightly differently.
    // Check the exact palette in the interior and opacity across every strip.
    let mut background = 0;
    let mut gold = 0;
    for row in rows.as_chunks::<{ 4 * 1275 + 1 }>().0 {
        for pixel in row[1..].as_chunks::<4>().0 {
            assert_eq!(pixel[3], 255);
            background += usize::from(pixel == b"\x1e\x1e\x2e\xff");
            gold += usize::from(pixel == b"\xf9\xe2\xaf\xff");
        }
    }
    assert!(background > 1275 * 1650 / 2 && gold > 0);

    open_output(page, "view", "png");
    size.select("drawing");
    page.el("#orientation").hidden();
    size.select("custom");
    unit.value("px");
    page.el("#ppi").hidden();
    w.fill("320");
    h.fill("320");
    portrait.enabled(false);
    landscape.checked(false);
    h.fill("512");
    portrait.checked(true);
    landscape.check(true);
    page.el("#shape").select("poster");
    landscape.checked(true);
    w.value("512");
    h.value("320");
    page.el("#background").check(false);
    let rows = png(&save(page, "png"), 512, 320, None);

    assert_eq!(rows[4], 0);
    assert_eq!(page.js("bookmark()"), before);
    open_output(page, "", "paper");
    size.hidden();
    page.key(Key::Escape);
}

pub fn view_frames(page: &Page) {
    // Pan across one old corner. Each new page should have four of its own.
    page.run("centerView(220, -190, 1.8)");
    let before = page.js("bookmark()");
    open_output(page, "view", "");
    page.check("!proof.svg.querySelector('.sheet-frame')");
    for shape in ["poster", "square", "wallpaper"] {
        page.el("#shape").select(shape);
        page.wait("proof && proofImage.complete && proofImage.naturalWidth > 0");
        page.check_call(r#"shape => {
            const svg = proof.svg, box = svg.viewBox.baseVal;
            const clip = svg.querySelector('[clip-path]');
            const trim = svg.querySelector(':scope > .sheet-frame');
            const ratio = {poster: Math.SQRT1_2, square: 1, wallpaper: 16/9}[shape];
            if (Math.abs(box.width / box.height - ratio) > .0001 ||
                !clip.querySelector('.plot') || clip.querySelector('.sheet-frame, .heading, .summary') ||
                svg.querySelectorAll('.sheet-frame').length !== 1 || !trim ||
                svg.querySelectorAll('.heading').length !== Number(shape === 'poster')) return false;
            const corners = new Set();
            for (const q of trim.querySelectorAll(':scope > g:not([class])')) {
                const m = transform(trim).multiply(transform(q)).multiply(transform(q.lastElementChild));
                const x = (m.e - box.x) / box.width, y = (m.f - box.y) / box.height;
                if (x <= 0 || x >= 1 || y <= 0 || y >= 1 ||
                    Math.min(x, 1-x) > .03 || Math.min(y, 1-y) > .03) return false;
                corners.add([Math.round(x), Math.round(y)].join());
            }
            return corners.size === 4;
        }"#, json!(shape));
        if shape == "poster" {
            print_page(page, 8.5, 11.);
        }
    }
    page.key(Key::Escape);
    assert_eq!(page.js("bookmark()"), before);
    page.key("0");
}

pub fn output(page: &Page) {
    // Prepare a different frame without moving the camera or changing the pin.
    // A nearly square subject fits better in portrait once the caption
    // has its own space. A wide trace still belongs in landscape.
    page.check(
        r#"(() => {
        function landscape(right) {
            const frame = outputFrame({left: 0, top: 0, right, bottom: 100}, null, 1);
            return frame.width > frame.height;
        }
        return !landscape(100.00000000000001) && !landscape(102) && landscape(120);
    })()"#,
    );
    let selection = page.el("#output input[value=selection]");
    open_output(page, "", "");
    page.el("#output input[value=whole]").checked(true);
    selection.enabled(false);
    page.el("#output-theme").value("ink");
    page.check("!!proof.svg.querySelector('.map-key')");
    page.el("#shape").select("poster");
    page.wait("proof && proof.svg.querySelector('.poster .map-key')");
    page.check("!!proof.svg.querySelector('.poster .heading')");
    page.key(Key::Escape);
    view_frames(page);

    let curve = on_path(
        page,
        r#"[data-from="clock.rs"][data-to="dial"] [data-trace] path"#,
    );
    page.click(&curve);
    // Start far from either end of the call.
    page.run("centerView(450, 450, 5)");
    let before = page.js("[bookmark(), history.length]");
    open_output(page, "", "");
    selection.checked(true);
    page.el("#proof-note").text("clock → dial::hands::hour");
    page.check(r#"(() => {
        const svg = proof.svg, crop = svg.querySelector('clipPath rect');
        const root = svg.querySelector('[clip-path] > g');
        const m = transform(root);
        const ends = currentPin.local.ends.map(id => visibleMember(id).wave);
        return !!svg.querySelector('[data-trace].selected') && ends.every(wave => {
            const p = m.multiply(world(wave)).transformPoint(midpoint(wave));
            return p.x > 0 && p.y > 0 && p.x < crop.width.baseVal.value && p.y < crop.height.baseVal.value;
        });
    })()"#);
    print_page(page, 8.5, 11.);
    page.el("#output input[value=whole]").check(true);
    page.wait("proof && proof.svg.querySelector('.map-key')");
    page.check("!proof.svg.querySelector('.selected')");
    page.el("#output input[value=svg]").check(true);
    let save_button = page.el("#save");
    let note = page.el("#crop-note");
    note.hidden();
    page.el("#output input[value=view]").check(true);
    note.visible();
    selection.check(true);
    note.visible();
    save_button.attr("aria-describedby", "crop-note output-help");
    note.contains("names outside the frame");
    page.el("#output-theme").value("mocha");
    page.el("#shape").select("wallpaper");
    page.el("#output-theme").select("latte");
    page.el("#background").check(true);
    read_svg(page);
    page.check(r#"(() => {
        const guides = [...exported.querySelectorAll('[data-port].selected > [stroke-opacity]')];
        const dim = exported.querySelector('[opacity=".22"]');
        return !exported.textContent.includes('names outside the frame') &&
            exported.getAttribute('width') === '3840' && exported.getAttribute('height') === '2160' &&
            exported.querySelector(':scope > rect').getAttribute('fill') === '#eff1f5' &&
            exported.querySelector(':scope > text.selected').textContent === 'clock → dial::hands::hour' &&
            exported.querySelectorAll('[data-trace].selected').length === 1 &&
            exported.querySelector(':scope > g.sheet-frame.selected') &&
            guides.length === 2 && guides.every(g => {
                const opacity = Number(g.getAttribute('stroke-opacity'));
                return opacity >= .5 && opacity < 1;
            }) && dim && !dim.querySelector('.selected') && !exported.querySelector('image');
    })()"#);

    page.el("#palette").value("mocha");
    assert_eq!(page.js("[bookmark(), history.length]"), before);
    open_output(page, "selection", "pdf");
    note.contains("Cropped PDFs");
    page.el("#shape").select("poster");
    page.el("#paper-size").select("letter");
    page.el("#output-theme").select("mocha");
    let data = save(page, "pdf");
    pdf(&data, 612., 792.);
    // Keep the dim surroundings as a group and the call arrow as a vector.
    let text = String::from_utf8_lossy(&data);
    assert!(text.contains("/S /Transparency") && !text.contains("/Subtype /Image"));
    open_output(page, "", "paper");
    note.hidden();
    page.key(Key::Escape);
    assert_eq!(page.js("[bookmark(), history.length]"), before);
    page.key(Key::Escape);
    open_output(page, "", "");
    page.el("#output input[value=view]").checked(true);
    selection.enabled(false);
    page.key(Key::Escape);
    page.key("0");
}

pub fn poster(page: &Page, nested: bool) {
    // A wall print contains a complete dial, independent of the live crop.
    page.el("#trace").select("dial");
    open_output(page, "", "");
    let on_screen = page.js("proof.svg.outerHTML");
    page.key(Key::Escape);
    page.run("centerView(-450, -450, 5)");
    let before = page.js("[bookmark(), history.length]");
    open_output(page, "", "");
    page.el("#shape").value("poster");
    assert_eq!(page.js("proof.svg.outerHTML"), on_screen);
    page.check_call(r#"nested => {
        const svg = proof.svg;
        const ids = [...svg.querySelectorAll('[id]')].map(el => el.id);
        const pairs = new Set([...svg.querySelectorAll('[data-trace]')].map(el => el.dataset.trace));
        const leads = [...svg.querySelectorAll('[data-lead]')];
        return ids.length === new Set(ids).size &&
            [...svg.querySelectorAll('use, textPath')].every(el => ids.includes(el.href.baseVal.slice(1))) &&
            svg.querySelectorAll('#lettering').length === 1 &&
            svg.querySelectorAll('[data-kind=module]').length === (nested ? 2 : 1) &&
            svg.querySelectorAll('[data-kind=member]').length === 3 &&
            !svg.querySelector('[data-from], [data-port^="in "], [data-port^="out "]') &&
            svg.querySelectorAll('[data-trace]').length === 2 && pairs.size === 2 &&
            leads.length === (nested ? 2 : 0) && leads.every(el => pairs.delete(el.dataset.lead)) &&
            svg.querySelector('.poster').textContent.includes('clock::dial');
    }"#, json!(nested));
    // Firefox snapshots a synchronous print before new <use> elements paint.
    // All their strokes must already be present when beforeprint returns.
    page.check(
        r#"(() => {
        const svg = proof.svg, copies = [...svg.querySelectorAll('use')];
        const marks = node => node.querySelectorAll('path, circle').length;
        const expected = copies.reduce((n, copy) =>
            n + marks(svg.getElementById(copy.href.baseVal.slice(1))), marks(svg));
        window.dispatchEvent(new Event('beforeprint'));
        const complete = copies.length && !plate.querySelector('use') && marks(plate) === expected;
        window.dispatchEvent(new Event('afterprint'));
        return complete;
    })()"#,
    );
    print_page(page, 8.27, 11.69);
    print_page(page, 8.5, 11.);
    page.el("#output input[value=svg]").check(true);
    read_svg(page);
    page.check("exported.getAttribute('width') === '2160' && exported.getAttribute('height') === '3055' &&
    exported.querySelector('.poster') && exported.querySelector('use') && !exported.querySelector('image')");

    assert_eq!(page.js("[bookmark(), history.length]"), before);
    page.key(Key::Escape);
    page.key("0");
    page.key("/");
    page.search().fill("dial::hands::hour");
    page.key(Key::Enter);
    page.el(".selection").text("dial::hands::hour");
    open_output(page, "", "paper");
    page.el("#shape").value("auto");
    page.el("#shape").select("poster");
    page.wait("proof && proof.svg.querySelector('.poster')");
    page.check("proof.svg.querySelector('.poster').textContent.includes('pub fn hour(')");
    page.check("!!proof.svg.querySelector('[data-kind=member].selected')");
    page.key(Key::Escape);
    page.key(Key::Escape);
    page.key("0");
}

pub fn downloads(page: &Page, files: &Drawings) {
    page.open(&files.url("clock-bands"));
    page.settled();
    output(page);
    page_sizes(page);
}

pub fn posters(page: &Page, files: &Drawings) {
    for name in ["clock", "clock-bands"] {
        page.open(&files.url(name));
        page.settled();
        poster(page, name == "clock");
    }
}

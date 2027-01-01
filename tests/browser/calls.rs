use crate::{
    Drawings, Page,
    export::{open_output, svg},
    navigation::{details, framed_calls, guides, on_path, open_details, wait_lit},
    traces::{list_traces, show_trace, traces},
};
use serde_json::json;
use thirtyfour::Key;

pub fn print_media(page: &Page, print: bool) {
    if page.chrome {
        page.cdp(
            "Emulation.setEmulatedMedia",
            json!({"media":if print {"print"} else {"screen"}}),
        );
    } else if print {
        // WebDriver cannot emulate print media on Firefox. Activate the
        // viewer's own print rules for the interval between print events.
        page.run(
            "window.printRules = [...document.styleSheets].flatMap(s => [...s.cssRules])
            .filter(r => r.media?.mediaText === 'print');
            for(const r of printRules) r.media.mediaText = 'all'",
        );
    } else {
        page.run("for(const r of printRules) r.media.mediaText = 'print'");
    }
}

pub fn calls(page: &Page, files: &Drawings) {
    page.open(&files.url("clock-bands"));
    let trace = page.el("#trace");
    trace.value("");
    page.el(".toggle").hidden();
    page.el("h1").text("clock");
    page.el("h1 em").css("font-family", "Almendra, serif");
    page.el("#key").visible();
    // The compact key gives type and trait a column of their own.
    let rows = page.js(r#"(() => {
        const rows = new Map();
        for (const label of document.querySelectorAll('#key text')) {
            const {y} = label.getBoundingClientRect();
            if (!rows.has(y)) rows.set(y, []);
            rows.get(y).push(label.textContent);
        }
        return [...rows.values()];
    })()"#);
    assert_eq!(
        rows,
        json!([
            ["child modules", "caller to callee", "type"],
            ["one function", "internal calls", "trait"]
        ])
    );
    page.el("#legend").click();
    page.el("#map-key").visible();
    page.el("#map-key")
        .contains("Larger circles contain more functions");
    page.el("#map-key").contains("Between circles");
    page.el("#guide").contains("Sigils");
    let credit = page.el("a").named("Drawn with Arcanum");
    credit.attr("target", "_blank");
    page.check("document.querySelector('#guide a').relList.contains('noopener')");
    page.el("#call-key").contains("number of call sites");
    page.el("#call-key").contains("pub(crate)");
    page.el("#signature-help").hidden();
    page.el("#impl-key").hidden();
    page.el("#crate-key").hidden();
    page.el("#inset-key").hidden();
    page.el("#module-band-key").visible();
    page.el("#type-shortcut").hidden();
    page.el("nav button").texts(&["Find", "Print & export"]);
    page.key(Key::Escape);
    guides(page, 4);

    page.check(
        r#"(async () => {
        await document.fonts.ready;
        return [...document.fonts].some(f => f.family === 'Almendra' && f.status === 'loaded');
    })()"#,
    );
    // Both calls originate at the same function. Halfway to the next
    // circle, hovering should pick out just one of them.
    let curve = on_path(
        page,
        r#"[data-from="clock.rs"][data-to="dial"] [data-trace] path"#,
    );
    let before = page.js("camera()");
    page.el("main svg").count(0);
    page.run("window.baseMap = sheet.toDataURL()");
    page.hover(&curve);
    page.el("#caption").text("clock → dial::hands::hour × 1");
    page.check(
        r#"(() => {
        const box = caption.getBoundingClientRect();
        const controls = $('footer').getBoundingClientRect();
        return Math.abs(box.x + box.width / 2 - (controls.x + controls.width / 2)) < 1 &&
            Math.abs(controls.top - box.bottom - 8) < 1;
    })()"#,
    );
    page.el("#focus").visible();
    page.wait("hint?.ends && !activeTrace && !currentPin?.group");
    page.check_call(
        r#"([x, y]) => {
        const alpha = (x, y) => overlay.getContext('2d').getImageData(x, y, 1, 1).data[3];
        const hour = members.get(ids.get('dial::hands::hour'));
        const p = hour.ring.screen.transformPoint(midpoint(hour.wave));
        const {e, f} = rings.get('time').screen;
        return sheet.toDataURL() === window.baseMap && alpha(p.x, p.y) === 0 &&
            alpha(e, f) === 0 && alpha(x, y) > 0 &&
            getComputedStyle(overlay).transitionDuration === '0s';
    }"#,
        json!(curve),
    );
    page.run("window.dispatchEvent(new Event('beforeprint'))");
    page.el("main svg").count(1);
    page.el("main svg .map-key").count(1);
    page.el(".focused").count(0);
    page.run("window.dispatchEvent(new Event('afterprint'))");
    // Clicking the same curve must immediately fade its surroundings.
    page.click(&curve);
    assert_eq!(page.js("camera()"), before);
    page.check(
        r#"(() => {
        const {e, f} = rings.get('time').screen;
        return overlay.getContext('2d').getImageData(e, f, 1, 1).data[3] > .8 * 255;
    })()"#,
    );
    page.el("aside h2").text("clock → dial::hands::hour");
    page.el(".selection b").texts(&["clock", "hour"]);
    page.el("#relations").hidden();
    // A second hover should neither steal the pin nor change Ctrl+P.
    let before_hover = page.js("bookmark()");
    page.hover(&on_path(
        page,
        r#"[data-from="clock.rs"][data-to="time"] [data-trace] path"#,
    ));
    page.wait("hint && hint !== currentPin?.local");
    page.run("window.dispatchEvent(new Event('beforeprint'))");
    page.el("svg.focused > text.selected")
        .text("clock → dial::hands::hour");
    page.el("svg.focused > path.selected").count(1);
    page.check(
        r#"plate.querySelector('path.selected').getAttribute('d') ===
        currentPin?.local.lastElementChild.getAttribute('d')"#,
    );
    page.run("window.dispatchEvent(new Event('afterprint'))");
    assert_eq!(page.js("bookmark()"), before_hover);
    open_details(page);
    page.el("aside .pair").count(1);
    page.el("aside h2").hidden();
    page.el("aside .pair button")
        .texts(&["clock", "dial::hands::hour"]);
    page.el(".route.back svg").visible();
    page.el(".route.calls svg").visible();
    page.button("All calls to dial").click();
    page.el("aside h2").visible();
    page.el("aside .pair").count(2);
    page.el(".remove").click();
    assert_eq!(page.js("camera()"), before);

    // The hour sigil has one caller on another circle and one local callee.
    // Both must light up here without moving the camera.
    trace.select("dial");
    details(page);
    traces(page, 2, Some(&["dial", "clock.rs"]));
    page.button("Zoom here").click();
    page.wait("document.querySelector('#fit').textContent !== '100%'");
    let badge = page.js(r#"(() => {
        const arc = members.get(ids.get('dial::hands::hour'));
        const circle = arc.wave.label.querySelector('circle[r="12.000"]');
        const p = arc.ring.screen.multiply(transform(circle.parentElement)).transformPoint();
        return [p.x, p.y];
    })()"#);
    page.hover(&badge);
    page.el("#caption").text("dial::hands::hour");
    page.click(&badge);
    page.el("aside h2").text("dial::hands::hour");
    assert_eq!(
        page.js(r#"(() =>
        [...lit].filter(el => el.ends).map(el => el.firstElementChild.textContent).sort())()"#),
        json!([
            "clock → dial::hands::hour × 1",
            "dial::hands::hour → dial::angle × 1"
        ])
    );
    wait_lit(page, "[data-port]", 4);
    details(page);
    page.button("clock").click();
    page.el("aside h2").text("clock");
    wait_lit(page, "[data-trace]", 3);
    details(page);
    page.button("dial::hands::hour").click();
    page.el("aside h2").text("dial::hands::hour");
    details(page);
    page.button("Back to dial").click();
    page.hover(&json!([15, 15]));

    // Print the visible window, with its focus, and leave the camera alone.
    page.button("Zoom here").click();
    page.el("h1 em").text("clock::dial");
    let before = page.js("camera()");
    trace.select("dial");
    details(page);
    page.run("window.print = () => window.dispatchEvent(new Event('beforeprint'))");
    open_output(page, "view", "paper");
    page.el("#print-now").click();
    page.el("svg.focused > text.selected").text("clock::dial");
    page.el("svg.focused [data-kind=module].selected").count(1);
    page.el("svg.focused clipPath rect").attr("width", "1280");
    print_media(page, true);
    page.el("#dock").hidden();
    page.check(
        r#"(() => {
        const box = plate.getBoundingClientRect();
        return box.top === 0 && box.left === 0 && box.bottom === innerHeight &&
            box.right === innerWidth && document.documentElement.scrollHeight === innerHeight;
    })()"#,
    );
    page.el("#print-plate [data-kind=child]").at(0).visible();
    page.run("window.dispatchEvent(new Event('afterprint'))");
    page.el("main svg").count(0);
    print_media(page, false);
    trace.value("dial");
    page.el(".selection").text("clock::dial");
    assert_eq!(page.js("camera()"), before);

    page.el("aside summary")
        .containing("Internal calls")
        .click();
    page.el("aside button")
        .containing("hour → dial::angle")
        .click();
    page.el("aside h2").text("dial::hands::hour → dial::angle");
    page.el("aside .pair").count(1);
    page.el("aside .pair").contains("dial::angle");
    wait_lit(page, "[data-trace]", 1);
    wait_lit(page, "[data-port]", 2);
    assert_eq!(
        page.js("[...lit].filter(el => el.nodeId != null).length"),
        2
    );
    page.el("aside button").containing("Back to dial").click();
    wait_lit(page, "[data-trace]", 0);
    wait_lit(page, "[data-port]", 0);

    // Sample the curve in the module's local coordinates. It must run
    // outside the name band and inside the labelled arcs, even at its bend.
    let mid = page.js(r#"(() => {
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
    })()"#);
    page.click(&mid);
    page.el("aside h2").text("dial::hands::hour → dial::angle");
    details(page);
    page.el("aside button").containing("Back to dial").click();

    // An arc and its circle share a single target. Even repeated taps
    // only select or clear. Navigation is explicit in the panel.
    let point = on_path(
        page,
        r#"[data-kind=child]:has([data-child="dial::hands"]) > path"#,
    );
    page.hover(&point);
    page.el("#caption").text("dial::hands");
    for value in ["", "dial"] {
        page.tap(&point);
        trace.value(value);
        assert_eq!(page.js("camera()"), before);
    }
    details(page);
    page.button("hands").click();
    details(page);
    assert_ne!(page.js("camera()"), before);
    page.back();
    trace.value("dial");
    page.el("#relations").visible();
    assert_eq!(page.js("camera()"), before);

    // The module panel also lists both callers and callees.
    page.el("#relations button").named("clock.rs").click();
    page.el("aside .pair").count(2);
    page.check(
        "currentPin.group.curves.length === 1 && currentPin.group.single.pairs.length === 2",
    );
    page.el("aside .pair button")
        .containing("hands::hour")
        .click();
    trace.value("");
    page.el(".selection b").text("hour");
    details(page);
    page.button("dial::angle").visible();
    page.el("aside section button").containing("clock").click();
    page.el(".selection b").text("clock");
    page.el("#relations").visible();
    page.back();
    page.el(".selection b").text("hour");
    page.el("#relations").visible();
    page.el("#key").visible();
    page.el(".actions .sigil").count(1);

    // Print keeps the pin. SVG keeps the palette. Both fit the same crop.
    page.el("#in").click();
    let before = page.js("camera()");
    print_media(page, true);
    page.el("aside").hidden();
    page.el("#sheet").hidden();
    page.run("window.dispatchEvent(new Event('beforeprint'))");
    page.el("main svg").visible();
    page.el("svg.focused > text.selected")
        .text("dial::hands::hour");
    page.el("svg.focused [data-kind=member].selected")
        .at(0)
        .visible();
    page.el("svg.focused [data-trace].selected path")
        .at(0)
        .css("stroke", "rgb(0, 0, 0)");
    page.run("window.dispatchEvent(new Event('afterprint'))");
    print_media(page, false);
    let palette = page.el("#palette");
    palette.select("latte");
    page.el("html").attr("class", "latte");
    page.check(r#"(() => {
        const data = detail.getContext('2d').getImageData(0, 0, detail.width, detail.height).data;
        return data.some((v, i) => i % 4 === 0 && v === 76 && data[i+1] === 79 && data[i+2] === 105);
    })()"#);
    svg(page, "view", "");
    page.check(r##"exported.querySelector(':scope > title').textContent === 'dial::hands::hour' &&
    exported.querySelector('[data-trace].selected') && exported.querySelector('[opacity=".22"]') &&
    !exported.querySelector(':scope > text.selected') && exported.querySelector('[fill="#4c4f69"]') &&
    !exported.querySelector('[fill="#cdd6f4"]')"##);

    // Clear the pin to save the same crop at full contrast.
    page.key(Key::Escape);
    assert_eq!(page.js("camera()"), before);
    palette.select("ink");
    svg(page, "view", "");
    page.check(r#"exported.querySelector(':scope > title').textContent === 'clock::dial' &&
    exported.getAttribute('viewBox') === '0 0 1280 720' && exported.querySelector('style').textContent.includes('data:font/ttf') &&
    [...exported.querySelectorAll('text')].some(t => t.textContent === 'hour') &&
    exported.querySelector('textPath') && !exported.querySelector('.selected') &&
    [exported,...exported.querySelectorAll('*')].every(el =>
        ['fill','stroke'].every(attr => [null,'#000','none'].includes(el.getAttribute(attr))))"#);

    assert_eq!(page.js("camera()"), before);
    page.el("#key text").at(0).attr("fill", "#000");
    page.viewport(390, 844);
    page.el("#key").hidden();
    page.el("#legend svg").at(-1).visible();
    page.el("#find").tap();
    page.el("#lookup input").fill("clock::time::split");
    page.el("#lookup input").press(Key::Enter);
    page.el(".selection b").text("split");
    page.check("document.documentElement.scrollWidth === innerWidth");
    page.viewport(844, 390);
    details(page);
    page.el("aside button span").containing("clock").visible();
}

pub fn crowded(page: &Page, files: &Drawings) {
    let trace = page.el("#trace");
    page.viewport(1160, 720);
    page.open(&files.url("crowded"));
    page.wait("snapshot");
    page.check("art.querySelector('[data-detail]').omit");
    page.el("#in").click();
    page.check("!art.querySelector('[data-detail]').omit");
    page.run("window.dispatchEvent(new Event('beforeprint'))");
    page.el("[data-detail]").at(0).count(1);
    page.run("window.dispatchEvent(new Event('afterprint'))");
    page.el("#fit").click();
    page.run("window.dispatchEvent(new Event('beforeprint'))");
    let prefix = page.el(".prefix").at(0);
    let detail = page.el("[data-detail]").at(0);
    print_media(page, true);
    prefix.css("display", "inline");
    detail.css("display", "none");
    page.run("window.dispatchEvent(new Event('afterprint'))");
    print_media(page, false);
    page.el("#fit").click();

    // In name order this cycle jumps five slots on every call. Grouping
    // neighbours should shorten the paths without changing who calls whom.
    trace.select("inks");
    open_details(page);
    page.button("Zoom here").click();
    page.check(
        r#"(() => {
        const lines = rings.get('inks').traces;
        const distance = lines.reduce((n, line) => n + line.lastElementChild.getTotalLength(), 0);
        return lines.length === 12 && distance < 6000;
    })()"#,
    );
    let point = on_path(page, r#"[data-trace="0 5"] path"#);
    page.click(&point);
    details(page);
    let pair = page.el("aside .pair");
    pair.count(1);
    pair.el("button").at(0).contains("long_module_name_00::mix");
    pair.el("button")
        .at(-1)
        .contains("long_module_name_05::mix");
}

pub fn functions(page: &Page, files: &Drawings) {
    page.open(&files.url("chart"));
    page.wait("snapshot");
    page.el("#legend").click();
    page.el("#chart-key").visible();
    page.el("#map-key").hidden();
    page.key(Key::Escape);
    page.el("#trace").select("clock.rs");
    open_details(page);
    page.el("aside").contains("Members (1)");
    page.el("aside").contains("dial::hands::hour");
    page.el(".toggle").click();
    page.key(Key::Escape);
    list_traces(page);
    page.click(&on_path(page, "[data-from] path"));
    open_details(page);
    show_trace(page);
    page.run("window.dispatchEvent(new Event('beforeprint'))");
    page.el("svg.focused [data-from].selected").count(1);
    page.el("svg.focused > text.selected")
        .text(&page.el(".selection").content());
    page.run("window.dispatchEvent(new Event('afterprint'))");
    page.el("aside .pair button").at(0).shift_click();
    page.el("aside .pair button").at(-1).shift_click();
    page.el(".toggle").count(3);
    page.button("Show all selected").click();
    page.run("window.dispatchEvent(new Event('beforeprint'))");
    page.el("svg.focused > text.selected").count(3);
    page.el("svg.focused [data-from].selected").at(0).count(1);
    page.run("window.dispatchEvent(new Event('afterprint'))");
    svg(page, "selection", "");
    page.check("exported.querySelectorAll(':scope > text.selected').length === 3");

    // A short loop back to the same function shouldn't fill the whole screen.
    page.open(&files.url("recursive"));
    page.el("#trace").select("gcd");
    open_details(page);
    page.button("Zoom to traces").click();
    page.el("#relations").visible();
    framed_calls(page, 1, None);
    page.check("zoom < 2");
    // One function still belongs to a module, with the usual search and calls.
    page.open(&files.url("single"));
    page.wait("snapshot");
    page.el("#legend").click();
    page.el("#map-key").visible();
    page.el("#call-key").visible();
    page.key(Key::Escape);
    page.key("/");
    let search = page.search();
    search.fill("gcd");
    search.press(Key::Enter);
    page.el(".selection").text("gcd");
    open_details(page);
    page.el("aside .signature")
        .text("pub fn gcd(a: u64, b: u64) -> u64");
    page.button("Show signature").count(0);
    page.button("Zoom to traces").visible();
    page.el(".toggle").click();
    page.run("window.dispatchEvent(new Event('beforeprint'))");
    page.el("svg.focused > text.selected").text("gcd");
    page.el("svg.focused [data-kind=member].selected").count(1);
    page.run("window.dispatchEvent(new Event('afterprint'))");
    svg(page, "selection", "");
    page.check("exported.querySelector(':scope > text.selected').textContent === 'gcd'");
    page.el("#in").click();
    svg(page, "view", "");
    page.check("exported.getAttribute('viewBox') === ['0','0',innerWidth,innerHeight].join(' ') && exported.querySelector('#viewport')");

    page.open(&files.url("snowflake"));
    page.wait("snapshot");
    assert_eq!(page.js("art.querySelectorAll('[data-trace]').length"), 4);
    let pair = on_path(page, r#"[data-trace][data-count="3"] path"#);
    page.hover(&pair);
    page.el("#caption").text("koch::outline → koch::edge × 3");
    page.click(&pair);
    open_details(page);
    page.el("aside").contains("3 call sites");
}

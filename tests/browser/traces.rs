use crate::{
    Drawings, Page,
    export::open_output,
    navigation::{framed_calls, on_path, open_details, wait_lit},
};
use serde_json::{Value, json};
use thirtyfour::Key;

pub fn traces(page: &Page, count: usize, circles: Option<&[&str]>) {
    // Fit direct calls without replacing the selected function or circle.
    let before = page.js("camera()");
    let name = page.el(".selection").content();
    page.button("Zoom to traces").click();
    page.el("#relations").visible();
    page.el(".toggle").attr("aria-expanded", "true");
    page.el(".selection").text(&name);
    page.check("direct.size === 0");
    framed_calls(page, count, circles);
    page.back();
    page.el("#relations").visible();
    page.el(".selection").text(&name);
    assert_eq!(page.js("camera()"), before);
}

pub fn trace_export(page: &Page) {
    // The clock shares its name with the drawing. Follow all three calls and print them.
    page.key("/");
    let results = page.el("#lookup section small");
    results.at(0).text("overview");
    let search = page.search();
    search.fill("cloc()");
    page.el("#lookup section").contains("Remove ()");
    search.fill("clock()");
    results.texts(&["function"]);
    search.fill("clock");
    results.at(0).text("function");
    results.at(1).text("overview");
    page.key(Key::Enter);
    page.el(".toggle").focused();
    page.key(Key::Enter);
    traces(page, 3, None);

    // Back restores the ordinary pin. Forward restores the wider framing.
    open_output(page, "", "");
    page.el("#output input[value=selection]").checked(true);
    page.key(Key::Escape);
    page.forward();
    page.el("#relations").visible();
    open_output(page, "", "");
    page.el("#output input[value=view]").checked(true);
    let names = page.js(
        r#"Array.from(proof.svg.querySelectorAll('[data-kind=member] > title'),
        title => title.textContent)"#,
    );
    for name in [
        "clock",
        "dial::hands::hour",
        "dial::hands::minute",
        "time::split",
    ] {
        assert!(names.as_array().unwrap().contains(&json!(name)), "{name}");
    }
    page.key(Key::Escape);
    page.button("Zoom to selection").click();
    page.el("#relations").visible();
    open_output(page, "", "");
    page.el("#output input[value=selection]").checked(true);
    page.key(Key::Escape);
    page.el(".toggle").click();
    page.key(Key::Escape);
    page.key("0");
}

pub fn list_traces(page: &Page) {
    // Reach a thread by name even when both endpoints are off screen.
    page.key("/");
    let search = page.search();
    let hour = "dial::hands::hour";
    search.fill("dial  hour()");
    page.el("#lookup section button span").texts(&[hour]);
    page.el("#lookup section small").at(0).text("function");
    search.press(Key::Enter);
    page.el(".toggle").focused();
    page.el("#relations").hidden();
    page.check_call(
        r#"async name => {
        const wave = await functionWave(atlas ? ids.get(name) : name);
        const size = wave.em * world(wave).a * camera().scale;
        return size >= 12 && size <= 30;
    }"#,
        json!(hour),
    );
    page.key(Key::Enter);
    page.el("#relations").visible();
    page.el("#relations summary")
        .texts(&["Called by (1)", "Calls (1)"]);
    traces(page, 2, None);
    let before = page.js("camera()");
    for (action, title) in [
        ("from clock", &format!("clock → {hour}")),
        ("to dial::angle", &format!("{hour} → dial::angle")),
    ] {
        let trace = page.button(&format!("Trace {action}"));
        trace.shift_click();
        page.el(".toggle").count(2);
        trace.attr("class", "wire pinned");
        assert_eq!(page.js("camera()"), before);
        trace.shift_enter();
        page.el(".toggle").count(1);
        trace.attr("class", "wire");
        trace.tap();
        page.el("#relations").visible();
        page.el(".selection").text(title);
        page.el(".toggle").focused();
        page.check("direct.size === 1 && direct.has(currentPin.item)");
        assert_ne!(page.js("camera()"), before);
        page.back();
        page.el(".selection").text(hour);
        page.el("#relations").visible();
        // Returning after a tap shouldn't leave a single row previewed.
        page.check("activeTrace === currentPin.local");
        assert_eq!(page.js("camera()"), before);
    }
    // The name visits just the function, independently of the Trace button.
    page.button("dial::angle").click();
    page.el(".selection").text("dial::angle");
    page.el(".toggle").focused();
    page.el("#relations").visible();
    assert_ne!(page.js("camera()"), before);
    page.back();
    page.el(".selection").text(hour);
    page.el("#relations").visible();
    assert_eq!(page.js("camera()"), before);
    page.el(".toggle").click();
    page.key(Key::Escape);
    page.key("0");
}

pub fn dial_framing(page: &Page) {
    // Visiting a single spoke or a small band can leave the whole dial readable.
    let size = page.size();
    for (width, height, query) in [
        (1200, 1331, "clock::dial"),
        (1200, 1331, "clock::dial::hands"),
        (1200, 1331, "dial::angle"),
        (576, 320, "clock::dial"),
    ] {
        page.viewport(width, height);
        page.key("/");
        let search = page.search();
        search.fill(query);
        search.press(Key::Enter);
        page.el("h1 em").text("clock::dial");
        page.check(
            r#"(() => {
            const ring = rings.get('dial'), {a, e, f} = ring.screen, r = a * ring.radius;
            const top = $('header').getBoundingClientRect().bottom;
            const bottom = Math.min($('footer').getBoundingClientRect().top,
                $('#legend').getBoundingClientRect().top);
            // A single spoke stops at 24px even if the shorter key leaves more room.
            const wave = currentPin?.item?.wave;
            const framed = wave ? Math.abs(wave.em * a - 24) < .01 :
                r * 2 > .7 * Math.min(innerWidth, bottom - top);
            return framed &&
                e - r > 0 && e + r < innerWidth && f - r > top && f + r < bottom;
        })()"#,
        );
        if query == "dial::angle" {
            page.el(".selection").text(query);
            page.check("rings.get('dial').waves.every(w => w.em * w.ring.screen.a >= 12)");
            let before = page.js("camera()");
            page.key("+");
            assert_ne!(page.js("camera()"), before);
            open_details(page);
            page.button("Zoom to selection").click();
            page.el("#relations").visible();
            page.check(
                r#"(() => {
                const {right, top, bottom} = selectionArea();
                const ring = rings.get('dial'), {a, e, f} = ring.screen, r = a * ring.radius;
                return e - r > 0 && e + r < right && f - r > top && f + r < bottom;
            })()"#,
            );
            page.el(".toggle").click();
        }
    }
    page.viewport(size.0, size.1);
    page.key("0");
}

pub fn show_trace(page: &Page) {
    // Frame a call from either end. Neither framing nor Back may lose the pin.
    page.el(".actions .sigil").count(2);
    page.run("window.chosen = currentPin.item");
    page.run("window.originalMap = art");
    let label = page.el(".selection").content();

    let action = |name: &str| {
        page.button(name).click();
        page.el("#relations").visible();
        page.el(".selection").text(&label);
        page.check(
            r#"art === originalMap && !overlay.hidden && Number.isFinite(zoom)
            && (currentPin.item) === chosen"#,
        );
        page.js("camera()")
    };

    let caller = action("Zoom to caller");
    let whole = action("Zoom to trace");
    framed_calls(page, 1, None);
    page.back();
    page.el("#relations").visible();
    assert_eq!(page.js("camera()"), caller);
    page.forward();
    page.el("#relations").visible();
    assert_eq!(page.js("camera()"), whole);
    assert_ne!(action("Zoom to callee"), caller);
    assert_eq!(action("Zoom to trace"), whole);
}

pub fn wheel(page: &Page) {
    page.wait("snapshot");
    page.hover(&json!([12, 15]));
    page.check(
        r#"(async () => {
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
    })()"#,
    );
    page.wait("!moving");
    page.el("#fit").text("250%");
    page.el("#fit").click();
}

fn multiple(page: &Page) {
    // Shift-click toggles independent selections without moving the drawing.
    let hour = on_path(
        page,
        r#"[data-from="clock.rs"][data-to="dial"] [data-trace] path"#,
    );
    let split = on_path(
        page,
        r#"[data-from="clock.rs"][data-to="time"] [data-trace] path"#,
    );

    let centre = |name: &str| {
        page.call(
            "name => {const {e,f} = rings.get(name).screen; return [e,f]}",
            json!(name),
        )
    };

    let extend = |points: &[&Value]| {
        page.perform(page.actions().key_down(Key::Shift));
        for point in points {
            page.click(point);
        }
        page.perform(page.actions().key_up(Key::Shift));
    };

    let start = page.js("camera()");
    let rows = page.el("#pins .toggle");
    let pile = page.el("#show-pins");
    page.click(&hour);
    extend(&[&split, &json!([60, 110])]);
    rows.count(2);
    wait_lit(page, "[data-trace]", 2);
    page.check("direct.size === 2 && camera().scale === snapshot.view.scale");
    let titles = ["clock → dial::hands::hour", "clock → time::split"];
    page.run("window.dispatchEvent(new Event('beforeprint'))");
    page.el("svg.focused > path.selected").count(2);
    page.el("svg.focused > text.selected").texts(&titles);
    page.run("window.dispatchEvent(new Event('afterprint'))");
    extend(&[&hour]);
    rows.count(1);
    rows.contains("time::split");
    extend(&[&hour, &centre("dial")]);
    rows.count(3);
    pile.hidden();
    for i in 0..3 {
        rows.at(i).visible();
    }
    rows.at(0).click();
    page.el("aside .pair").contains("time::split");
    rows.at(1).click();
    rows.at(0).attr("aria-expanded", "false");
    page.el("aside .pair").contains("dial::hands::hour");
    extend(&[&centre("time")]);
    pile.text("4 selected");
    rows.at(1).attr("aria-expanded", "true");
    page.el("#relations").visible();
    pile.click();
    rows.at(0).hidden();
    page.el("#relations").hidden();
    assert_eq!(page.js("camera()"), start);
    page.run("window.dispatchEvent(new Event('beforeprint'))");
    page.el("svg.focused > text.selected")
        .text("clock · 4 selections");
    page.run("window.dispatchEvent(new Event('afterprint'))");
    open_output(page, "", "");
    page.el("#proof-note").text("clock · 4 selections");
    page.check("proof.svg.querySelectorAll('[data-trace].selected').length >= 2");
    page.key(Key::Escape);
    pile.click();
    rows.at(0).click();
    page.button("Zoom to trace").click();
    rows.at(0).visible();
    pile.text("4 selected");
    page.check("direct.size === 2 && pins.size === 4");
    page.back();
    rows.at(0).attr("aria-expanded", "true");
    assert_eq!(page.js("camera()"), start);
    page.forward();
    rows.at(0).visible();
    page.check("direct.size === 2 && pins.size === 4");
    page.button("Show all selected").click();
    pile.attr("aria-expanded", "true");
    page.check(
        r#"(() => ['dial', 'time'].every(name => {
        const ring = rings.get(name), {a, e, f} = ring.screen;
        const r = a * ring.radius;
        const {right, top, bottom} = selectionArea();
        return e - r > 0 && e + r < right && f - r > top && f + r < bottom;
    }))()"#,
    );
    page.run("window.dispatchEvent(new Event('beforeprint'))");
    page.el("svg.focused [data-kind=module].selected").count(2);
    page.run("window.dispatchEvent(new Event('afterprint'))");
    page.el("#fit").click();
    page.el(".remove").at(-1).click();
    pile.hidden();
    rows.count(3);
    extend(&[&centre("time")]);
    page.el("#clear-all").click();
    page.el("aside").hidden();
    page.check("!pins.size && overlay.hidden");
    extend(&[&hour, &split]);
    page.click(&centre("dial"));
    rows.count(1);
    rows.contains("clock::dial");
    rows.at(0).click();
    extend(&[&hour]);
    page.key(Key::Escape);
    page.el("aside").hidden();
    page.check("!pins.size && overlay.hidden");

    // The Shift modifier works from search and within the same open
    // relationship list. The first member has node ID zero.
    page.click(&hour);
    rows.at(0).click();
    let caller = page.el("aside .pair button").at(0);
    caller.shift_click();
    rows.count(2);
    caller.text("clock");
    caller.attr("aria-description", "Pinned. Shift+Enter to unpin.");
    page.check("pins.has(0) && currentPin.item.ends[0] === 0");
    page.key("/");
    page.el("#lookup input").fill("time::split");
    page.el("#lookup section button").at(0).shift_click();
    rows.count(3);
    page.el("#lookup").hidden();
    for count in [2, 3] {
        page.key("/");
        page.el("#lookup input").fill("time::split");
        page.el("#lookup input").shift_enter();
        rows.count(count);
    }
    assert_eq!(page.js("camera()"), start);
    page.button("Show all selected").click();
    page.check("pins.has(ids.get('time::split')) && direct.size === 1");
    page.back();
    rows.count(3);
    page.check("pins.has(0) && pins.has(ids.get('time::split'))");
    caller.shift_click();
    rows.count(2);
    rows.at(0).click();
    page.key(Key::Escape);
}
pub fn selection(page: &Page, files: &Drawings) {
    page.open(&files.url("clock-bands"));
    page.settled();
    dial_framing(page);
    trace_export(page);
    wheel(page);
    multiple(page);
    list_traces(page);
}

pub fn clock_traces(page: &Page, files: &Drawings) {
    page.open(&files.url("clock"));
    page.settled();
    list_traces(page);
    trace_export(page);
}

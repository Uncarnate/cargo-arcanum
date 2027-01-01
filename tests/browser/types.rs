use crate::{
    Drawings, Page,
    navigation::{details, on_path, open_details},
};
use serde_json::json;
use thirtyfour::Key;

/// The three line colours also label normal-sized text in the legend.
fn signature_colours(page: &Page) {
    for palette in ["latte", "ink", "mocha"] {
        page.el("#palette").select(palette);
        page.el("#legend").click();
        page.check(r#"(() => {
            // WCAG relative luminance of the browser's computed sRGB values.
            function luminance(css) {
                const [r,g,b] = css.match(/\d+/g).map(value => {
                    const x = Number(value) / 255;
                    return x <= .04045 ? x / 12.92 : ((x + .055) / 1.055) ** 2.4;
                });
                return .2126*r + .7152*g + .0722*b;
            }
            const panel = luminance(getComputedStyle(document.querySelector('#guide')).backgroundColor);
            const colors = [...document.querySelectorAll('#signature-help [data-role]')].map(el => getComputedStyle(el).color);
            return new Set(colors).size === 3 && colors.every(css => {
                const color = luminance(css);
                return (Math.max(color, panel)+.05) / (Math.min(color,panel)+.05) >= 4.5;
            });
        })()"#);
        page.key(Key::Escape);
    }
}

pub fn signatures(page: &Page, files: &Drawings) {
    let panel = page.el("#relations");
    let show = panel.el("button").named("Show signature");
    page.open(&files.url("orbits"));
    signature_colours(page);
    page.el("#legend").click();
    page.el("#signature-help [data-role]")
        .texts(&["Parameter", "Return type", "Both"]);
    page.el("#signature-help").visible();
    page.el("#inset-key").visible();
    page.el("#impl-key").hidden();
    page.key(Key::Escape);
    page.el("#find").click();
    let search = page.el("#lookup input");
    search.fill("offset()");
    search.press(Key::Enter);
    page.el(".selection b").text("offset");
    // Selecting a function should show calls until we ask for a type.
    assert_eq!(page.js("signaturePaths"), json!([]));
    open_details(page);
    // Both zoom actions share the row above the signature toggle, in keyboard order too.
    let actions = panel.el("section .actions button");
    actions.texts(&["Zoom to selection", "Zoom to traces", "Show signature"]);
    let size = page.size();
    for (width, font) in [(941, ""), (320, ""), (320, "16px")] {
        page.viewport(width, 740);
        // Wide system fonts can put the label on two lines. Keep both zoom targets in reach.
        if !font.is_empty() {
            page.run("document.querySelectorAll('#relations section .actions button').forEach(b => b.style.fontSize='16px')");
        }
        page.check(
            r#"(() => {
        const buttons = [...document.querySelectorAll('#relations section .actions button')];
        const [zoom, traces, signature] = buttons.map(b => b.getBoundingClientRect());
        return zoom.y === traces.y && zoom.x < traces.x && zoom.bottom < signature.y &&
            zoom.x === signature.x && Math.abs(traces.right - signature.right) < 1 &&
            buttons.every(b => b.scrollWidth <= b.clientWidth);
    })()"#,
        );
    }
    page.run("document.querySelectorAll('#relations section .actions button').forEach(b => b.style.fontSize='')");
    page.viewport(size.0, size.1);
    let names = page.el(".signature a");
    names.texts(&["Point"; 3]);
    names.at(0).press(Key::Enter);
    panel.visible();
    names.at(0).focused();
    page.el(".type-trace").text("Parameter & return · Point");
    assert_eq!(page.js("signaturePaths"), json!(["orrery::Point"]));
    page.wait("signatureRoutes?.length === 1 && signatureRoutes[0].path instanceof Path2D");
    panel.el("a[aria-current=true]").count(3);
    show.attr("aria-pressed", "true");
    assert_eq!(page.js("[...lit].some(el => el.ends)"), false);
    page.check("[...printParts().keys()].some(el => el.ends)");
    page.wait(
        r#"/Parameter & return.*Point/.test(document.querySelector('.toggle').ariaDescription)"#,
    );
    page.back();
    page.wait("!document.querySelector('.toggle').ariaDescription?.includes('Point')");
    names.at(0).focused();
    assert_eq!(page.js("signaturePaths"), json!([]));
    page.check("[...lit].some(el => el.ends)");

    // Call previews share the overlay with the pinned signature. Check
    // the dashed stroke itself, not just the state of the toggle.
    let check_signature_stroke = || {
        page.check(
            r#"(() => {
            const ctx = overlay.getContext('2d'), stroke = ctx.stroke;
            let dashed = false;
            ctx.stroke = function(...args) {
                if (args[0] === signatureRoutes[0].path && ctx.getLineDash().length) dashed = true;
                stroke.apply(this, args);
            };
            try { emphasize() } finally { ctx.stroke = stroke }
            return dashed && !typeLabels.hidden;
        })()"#,
        );
    };

    show.click();
    let wire = panel.el(".neighbour .wire").at(0);
    wire.hover();
    page.wait("activeTrace?.ends");
    check_signature_stroke();
    page.hover(&json!([12, 12]));
    wire.focus();
    page.wait("activeTrace?.ends");
    check_signature_stroke();
    panel.el("button").named("Zoom to traces").click();
    page.wait("showingTraces && !moving && [...lit].some(el => el.ends)");
    show.attr("aria-pressed", "true");
    let pair = page
        .js("currentPin.item.calls[0].dataset.trace")
        .as_str()
        .unwrap()
        .to_owned();
    page.hover(&on_path(
        page,
        &format!(r#"[data-trace="{pair}"] path:last-child"#),
    ));
    page.wait("hint?.ends");
    check_signature_stroke();
    panel.el("button").named("Zoom to selection").click();
    show.attr("aria-pressed", "true");
    page.check("!showingTraces && signaturePaths.length === 1");
    page.back();
    page.wait("showingTraces && signaturePaths.length === 1");
    show.click();
    page.check("!signaturePaths.length && typeLabels.hidden");

    page.run("showType('orrery::Point')");
    let group = page
        .el("#lookup details")
        .containing("Used in signatures (5)");
    group.el("button").count(0);
    group.el("summary").click();
    group.el("button").count(5);
    group.el("button").containing("offset").contains("both");
    group.el("button").containing("velocity").click();
    page.el(".selection b").text("velocity");
    names.text("Point");
    page.back();
    names.texts(&["Point"; 3]);

    // A function can have a signature to explore even without calls.
    page.open(&files.url("brushes"));
    page.wait("snapshot");
    page.key("/");
    search.fill("mix()");
    search.press(Key::Enter);
    page.el(".selection b").text("mix");
    open_details(page);
    names.texts(&["Ink", "Paper"]);
    panel.el("button").named("Zoom to traces").count(0);
    let before = names.at(0).rect();
    show.click();
    show.attr("aria-pressed", "true");
    assert_eq!(page.js("signaturePaths"), json!(["Ink", "Paper"]));
    page.check(
        r#"(() => {
        const {cx, scale} = camera();
        const right = relations.getBoundingClientRect().left;
        return signatureRoutes.length === 2 && signatureRoutes.every(({rim, radius}) =>
            cx + (rim.e + radius) * scale < right && cx + (rim.e - radius) * scale > 0);
    })()"#,
    );
    for (i, label) in [(0, "Parameter · Ink"), (1, "Return type · Paper")] {
        names.at(i).click();
        page.el(".type-trace").text(label);
        panel.visible();
        show.attr("aria-pressed", "false");
        assert_eq!(names.at(0).rect(), before);
    }
    page.back();
    names.at(0).attr("aria-current", "true");
    page.back();
    show.attr("aria-pressed", "true");
    show.press(Key::Enter);
    page.el(".type-trace").count(0);
    show.focused();
    let size = page.size();
    page.viewport(390, 780);
    for control in [names.at(0), show] {
        control.tap();
        panel.visible();
        page.el(".type-trace").visible();
        page.back();
        panel.visible();
    }
    page.viewport(size.0, size.1);

    // Large reverse lists stay lazy. Search covers the unopened pages.
    page.key("t");
    let search = page.search();
    search.fill("Brush");
    search.press(Key::Enter);
    let group = panel.el("details.uses");
    group.el("summary").click();
    group.el("button:not(.more)").count(50);
    let refine = group.el("input[type=search]").displayed();
    refine.fill("paint50");
    group.el("button").count(1);
    refine.press(Key::Enter);
    page.el(".selection b").text("paint50");
    page.el(".signature a").text("Brush");

    // Reopening the disclosure on Back must leave the focused row in place.
    page.run("pin('Brush')");
    let uses = panel.el("details.uses");
    uses.el("summary").click();
    uses.el(".more").click();
    let rows = uses.el("button");
    rows.count(51);
    rows.at(-1).focus();
    let offset = page.js("relations.scrollTop").as_f64().unwrap();
    assert!(offset > 0.);
    rows.at(-1).press(Key::Enter);
    page.el(".selection b").text("paint50");
    page.back();
    rows.count(51);
    rows.at(-1).focused();
    assert!((page.js("relations.scrollTop").as_f64().unwrap() - offset).abs() < 2.);
}
pub fn bands(page: &Page, files: &Drawings) {
    for file in ["bands", "harbour", "mixed-bands"] {
        // Find highlights a type's own band and methods on a shared call chart.
        page.open(&files.url(file));
        page.el("#legend").click();
        page.el("#type-band-key").visible();
        if file == "mixed-bands" {
            page.el("#type-key").visible();
        } else {
            page.el("#type-key").hidden();
        }
        page.el("#type-shortcut").visible();
        // Beacon's implementations share its dial. A different type with a
        // frame elsewhere does not give them dotted outlines.
        page.el("#impl-key").hidden();
        page.key(Key::Escape);
        page.key("t");
        page.el("#lookup button[value=trait]").click();
        page.el("#lookup section button").click();
        page.el("#lookup").hidden();
        page.el("#trace").value("harbour::Beacon");
        page.el(".toggle").focused();
        page.key(Key::Enter);
        details(page);
        page.el("aside .type").contains("pub trait harbour::Beacon");
        assert_eq!(
            page.js(r#"(() => {
        const selected = [...printParts().keys()].filter(el => el.dataset.kind);
        return selected.map(el => el.firstElementChild.textContent).sort();
    })()"#),
            json!([
                "harbour::Beacon",
                "harbour::Beacon::lit",
                "harbour::Beacon::pattern"
            ])
        );
    }
    // Point is searchable in this chart, but has no methods to put on a band.
    page.open(&files.url("no-bands"));
    page.el("#legend").click();
    page.el("#type-shortcut").visible();
    page.el("#type-band-key").hidden();
}
pub fn types(page: &Page, files: &Drawings) {
    let path = files.url("types");
    page.open(&path);
    page.viewport(320, 568);
    page.el("#legend").tap();
    page.el("#type-key").contains("scalloped frames");
    page.el("#impl-key").visible();
    page.el("#type-band-key").hidden();
    // The key stays readable and dismissible even at the bottom on a phone.
    let guide = page.el("#guide");
    page.check("guide.scrollWidth <= guide.clientWidth");
    guide.el("a").named("Drawn with Arcanum").scroll();
    let close_legend = guide.el("button").named("Close legend");
    close_legend.in_view(0.);
    close_legend.tap();
    page.key("t");
    let close = page.button("Close search");
    close.visible();
    let filters = page.el("#lookup .filters");
    filters
        .el("button")
        .displayed()
        .texts(&["All", "Module", "Type", "Trait", "Fn"]);
    filters.el("[aria-pressed=true]").texts(&["Type", "Trait"]);
    page.check("document.querySelector('#lookup .filters').scrollWidth <= document.querySelector('#lookup .filters').clientWidth");
    assert!(close.rect()["bottom"].as_f64().unwrap() <= filters.rect()["y"].as_f64().unwrap());
    page.viewport(390, 844);
    let results = page.el("#lookup section");
    let search = page.search();
    filters.el("button,summary").named("Trait").tap();
    results.el("small").texts(&["pub trait"]);
    search.fill("optics");
    filters.el("button,summary").named("Module").tap();
    search.value("optics");
    search.focused();
    page.check("new Set([...document.querySelectorAll('#lookup section small')].map(e => e.textContent)).size === 1 && document.querySelector('#lookup section small').textContent === 'module'");
    filters.el("button,summary").named("Fn").tap();
    search.value("optics");
    page.check("new Set([...document.querySelectorAll('#lookup section small')].map(e => e.textContent)).size === 1 && document.querySelector('#lookup section small').textContent === 'function'");
    search.fill("pol");
    results.el("button span").texts(&["optics::Lens::polish"]);
    search.fill("pol()");
    results.contains("No matching functions");
    search.fill("");
    filters.el("button,summary").named("Type").tap();
    results.el("small").containing("pub trait").count(0);
    search.fill("Data");
    search.press(Key::Enter);
    page.el("#lookup").hidden();
    page.expect("location.href", format!("{path}#type=optics::Data"));
    page.el(".toggle").focused();
    page.el("#relations").hidden();
    // The expander belongs to the reader. Going Back to a folded entry
    // keeps it open, and going Forward never undoes an explicit close.
    page.key("t");
    filters.el("button,summary").named("Trait").tap();
    results.el("button").tap();
    page.expect("location.href", format!("{path}#type=controls::Adjust"));
    page.el(".toggle").focused();
    page.key(Key::Enter);
    details(page);
    page.back();
    page.el("#trace").value("optics::Data");
    details(page);
    page.el(".toggle").tap();
    page.forward();
    page.el("#trace").value("controls::Adjust");
    page.el("#relations").hidden();
    page.back();
    page.el("#trace").value("optics::Data");
    open_details(page);

    let before = page.js("camera()");
    for count in [2, 1] {
        page.key("t");
        search.fill("Adjust");
        results.el(".pinned").count(2 - count);
        search.shift_enter();
        page.el(".toggle").count(count);
        page.el("#relations h2").contains("optics::Data");
        assert_eq!(page.js("camera()"), before);
    }
    details(page);
    page.el("aside .type").tap();
    results.el("h3").text("struct optics::Data");
    results.contains("Private to this module");
    results.contains("No methods declared here");
    results.el("button").named("Show on map").visible();
    page.check("!ids.has('optics::Data')");
    results.el("button").named("‹ Back to selection").click();
    details(page);
    page.key("t");
    filters.el("button,summary").named("Type").tap();
    // An impl without methods has no separate circle. The declaration
    // browser still returns to the selected row on the second page.
    search.fill("Sample");
    results.el(".more").click();
    let sample = results.el("button").named("outside::Sample54");
    sample.focus();
    let scroll = || page.js("document.querySelector('#lookup section').scrollTop");
    let offset = scroll();
    assert!(offset.as_f64().unwrap() > 0.);
    sample.press(Key::Enter);
    results.el("h3").text("impl outside::Sample54");
    results.el("button").named("‹ Back to results").click();
    sample.focused();
    assert_eq!(scroll(), offset);
    search.fill("impl Lens");
    results
        .el("button span")
        .texts(&["optics::Lens", "lens::Sample00"]);
    page.el("#all-results").click();
    search.fill("lens");
    results.el("small").at(0).text("module");
    search.fill("Lens");
    results.el("small").at(0).text("pub struct");
    page.viewport(576, 320);
    search.press(Key::Enter);
    page.el("#lookup").hidden();
    page.expect("location.href", format!("{path}#type=shape::Lens"));
    details(page);
    // In landscape there is room for the diamond beside the panel.
    page.check(r#"(() => {
        const {radius, screen: {a, e, f}} = rings.get('shape::Lens'), r = a * radius;
        return r > 70 && e - r > 0 && e + r < relations.getBoundingClientRect().left &&
            f - r > $('header').getBoundingClientRect().bottom && f + r < $('footer').getBoundingClientRect().top;
    })()"#);
    page.viewport(390, 844);
    page.el("aside .type").click();
    results.el("h3").text("pub struct shape::Lens");
    results.el("summary").text("Implements (1)");
    results.el("details").contains("controls::Adjust");
    results.el("button").named("optics::Lens").tap();
    results.el("h3").text("impl optics::Lens");
    results
        .el("button")
        .named("pub struct shape::Lens")
        .visible();
    results.el("h4").count(2);
    results.contains("fn focus(&mut self) -> f64");
    results.el("button.method").containing("focus").tap();
    page.el(".selection").text("optics::Lens::focus");
    details(page);
    page.el("aside").contains("impl Adjust for Lens");
    page.el("aside .signature")
        .text("fn focus(&mut self) -> f64");
    page.button("optics::Lens::polish").visible();

    page.el("#up").tap();
    page.el("#trace").select("optics");
    details(page);
    // A method calling another one inside the same ring does not cross its rim.
    page.button("Zoom to traces").count(0);
    page.button("Zoom here").tap();

    let tap_type = |name: &str| {
        page.wait(&format!("rings.get({})?.mini && !queue.size", json!(name)));
        let point = page.call(
            r#"name => {
            const {e, f} = rings.get(name).position;
            const {cx, cy, scale} = camera();
            return [cx + e * scale, cy + f * scale];
        }"#,
            json!(name),
        );
        page.tap(&point);
        page.el(".selection").text(&format!("types::{name}"));
        details(page);
    };

    tap_type("optics::Lens");
    page.el("#trace option:checked").text("optics::Lens · impl");
    page.el(".impl-summary").text("Implements Adjust");
    page.el("#relations").contains("Implements (1)");
    page.el("aside").contains("Methods (2)");
    page.button("impl optics::Lens").tap();
    results.el("h3").text("impl optics::Lens");
    page.key(Key::Escape);
    page.el("#lookup").hidden();
    page.el("h1 em").text("types::optics");
    page.el(".remove").tap();
    tap_type("optics::Data");
    page.el("aside").contains("No methods declared here");
    page.button("Zoom to traces").count(0);
    page.button("struct optics::Data").tap();
    results.el("h3").text("struct optics::Data");
    page.key(Key::Escape);
    page.el(".remove").tap();
    page.check(
        r#"(() => {
        const lens = rings.get('optics::Lens'), data = rings.get('optics::Data');
        return lens.members.length === 2 && lens.mini.rays.length === 2 &&
            !data.members.length && !data.mini.rays.length &&
            !ids.has(data.label) && rings.get('optics').children.length === 4;
    })()"#,
    );
    page.el("#find").tap();
    search.fill("impl Adjust");
    page.el("#type-results").tap();
    search.value("impl Adjust");
    page.el("#type-results").attr("aria-pressed", "true");
    results.el("button").displayed().count(1);
    results.contains("optics::Lens");
    search.press(Key::Escape);
    page.el("#lookup").hidden();

    // A type-only module is searchable without inventing a function.
    page.el("#find").tap();
    search.fill("shape");
    results.el("small").texts(&["module", "pub struct"]);
    search.press(Key::Down);
    results.el("button").displayed().at(0).focused();
    page.key(Key::Down);
    results.el("button").displayed().at(-1).focused();
    page.key(Key::Up);
    page.key(Key::Up);
    search.focused();
    search.value("shape");
    search.press(Key::Enter);
    page.el("h1 em").text("types::shape");
    // A module and its only type are concentric. The link and Up button
    // must identify either one on a phone, even after lazy detail loads.
    tap_type("shape::Lens");
    page.el("#trace option:checked")
        .text("shape::Lens · struct");
    page.el(".impl-summary").text("Implements Adjust");
    page.el("#relations details button")
        .containing("controls::Adjust")
        .tap();
    results.el("h3").text("pub trait controls::Adjust");
    results.el("summary").text("Implemented by (1)");
    results.el("details").contains("shape::Lens");
    results.el("button").named("‹ Back to selection").tap();
    page.el("#relations").visible();
    page.el("#trace").value("shape::Lens");
    page.button("pub struct shape::Lens").tap();
    results.el("h3").text("pub struct shape::Lens");
    results.contains("Impls in other modules");
    results.el("button").named("optics::Lens").in_view(0.);
    results.el("button").named("optics::Lens").tap();
    results.el("button").named("pub struct shape::Lens").tap();
    results.el("h3").text("pub struct shape::Lens");
    results.el("button").named("Show on map").tap();
    page.expect("location.href", format!("{path}#type=shape::Lens"));
    page.el("h1 em").text("types::shape::Lens");
    page.el("#up").tap();
    page.expect("location.href", format!("{path}#module=shape"));
    page.wait("!queue.size");
    page.el("h1 em").text("types::shape");
    page.back();
    page.el("h1 em").text("types::shape::Lens");
    page.forward();
    page.el("h1 em").text("types::shape");
    page.el("#trace").enabled(true);
    page.el("#find").visible();
    page.el("#up").tap();
    page.expect("location.href", path);
    page.el("#trace").select("shape");
    details(page);
    page.el("aside").contains("0 functions");

    // Even a module with a single child has a distinct navigation step.
    let mut scales = Vec::new();
    for name in ["optics", "optics::filters", "optics::filters::colour"] {
        page.el("#find").tap();
        search.fill(name);
        search.press(Key::Enter);
        page.el("h1 em").text(&format!("types::{name}"));
        scales.push(page.js("camera().scale").as_f64().unwrap());
    }
    assert!(scales[0] < scales[1] && scales[1] < scales[2]);
    page.el("#up").tap();
    page.el("h1 em").text("types::optics::filters");
    page.el("#find").tap();
    search.fill("optics::filters::colour::red");
    search.press(Key::Enter);
    details(page);
    page.el("#relations").contains("No resolved calls.");
    page.button("Zoom to traces").count(0);
}

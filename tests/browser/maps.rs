use crate::{
    Drawings, Page,
    calls::print_media,
    export::{open_output, svg},
    navigation::{details, framed_calls, guides, on_path, open_details, wait_lit},
    traces::{show_trace, traces, wheel},
};
use serde_json::{Value, json};
use thirtyfour::Key;

/// Zoom and drawing coordinates under the centre of the viewport.
fn map_position(page: &Page) -> Value {
    page.js("[zoom,-x / camera().scale,-y / camera().scale].map(n=>n.toFixed(6))")
}

pub fn dense_map(page: &Page, files: &Drawings) {
    page.viewport(1280, 800);
    page.open(&files.url("dense"));
    page.el("#palette").value("latte");
    wheel(page);
    // 320 outgoing functions share a single incoming marker and guide.
    guides(page, 321);
    page.check(
        r#"(() => {
        const a = rings.get('sender');
        return a.compact && a.tile && a.traces.length === 320 &&
            links.length === 1 && links[0].pairs.length === 320;
    })()"#,
    );
    // Probe the actual curves in both rings. A few outside midpoints
    // overlap almost exactly as the 320 callers approach one callee.
    page.check(
        r#"(() => {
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
    })()"#,
    );
    // Choosing an internal line on the cached circle should give the
    // same single-pair panel as choosing a line between circles.
    let point = on_path(page, "[data-functions] [data-trace] path");
    page.click(&point);
    page.el("aside h2").contains(" → sender::");
    open_details(page);
    page.el("aside .pair").count(1);
    wait_lit(page, "[data-port]", 2);
    page.el(".remove").click();
    page.el("#sheet").visible();
    page.hover(&json!([12, 15]));
    page.el("#trace").select("sender");
    details(page);
    traces(page, 320, Some(&["sender", "receiver"]));
    page.button("Zoom here").click();
    page.el(".selection b").text("sender");
    page.el(".remove").click();
    page.check("rings.get('sender').compact");

    // Click on a cached stroke. Its function and all three neighbours
    // should still be identifiable before any names have been drawn.
    let (x, y, name): (f64, f64, String) = serde_json::from_value(page.js(r#"(() => {
        const ring = rings.get("sender");
        const slot = ring.members[40];
        const p = ring.screen.transformPoint(midpoint(slot.wave));
        return [p.x, p.y, slot.dataset.child];
    })()"#))
    .unwrap();
    page.hover(&json!([x, y]));
    page.el("#caption").text(&name);
    wait_lit(page, "[data-functions] [data-trace]", 2);
    wait_lit(page, "[data-from] [data-trace]", 1);
    page.el("#focus").visible();
    page.hover(&json!([15, 15]));
    wait_lit(page, "[data-trace]", 0);
    page.el("#focus").hidden();
    page.click(&json!([x, y]));
    page.el("aside h2").text(&name);
    details(page);
    page.button("receiver::collect").hover();
    wait_lit(page, "[data-trace]", 1);
    page.hover(&json!([15, 15]));
    wait_lit(page, "[data-trace]", 3);
    page.button("Zoom to selection").click();
    // Watch one actual spoke change from a stroke to a name. Drawing it
    // on the way back out must restore the same opacity, even inside a fade.
    page.check(
        r#"(() => {
        const {ring, wave} = activeTrace;
        const size = wave.em * ring.screen.a;
        if (!wave.label.querySelector('text') || size < 15 || size > 24) return false;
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
        const [a, barOnly, b, c, back] = [5, 7.9, 8, 11, 8].map(sample);
        return a[0] > barOnly[0] && barOnly[0] > 0 && !b[0] && !c[0] &&
            !a[1] && !barOnly[1] && b[1] > 0 && b[1] < c[1] && c[1] === .5 &&
            b[0] === back[0] && b[1] === back[1] && ctx.globalAlpha === .5;
    })()"#,
    );
    page.perform(
        page.actions()
            .move_to(390, 370)
            .click_and_hold()
            .move_to(402, 376)
            .move_to(415, 382)
            .move_to(427, 389)
            .move_to(440, 395)
            .release(),
    );

    page.el("#detail").visible();
    page.input(json!([{"type":"wheel", "id":"wheel", "actions":[
        {"type":"scroll","x":440,"y":395,"deltaX":0,"deltaY":-48,"duration":0}
    ]}]));
    page.wait("!moving");
    page.el("aside h2").text(&name);
    // Print while only a small fraction of the spokes are in the viewport.
    page.run("window.dispatchEvent(new Event('beforeprint'))");
    page.check(
        "(n => n > 0 && n < 321)(document.querySelectorAll('[data-kind=member] text').length)",
    );
    page.el("svg.focused > text.selected").text(&name);
    page.el("svg.focused [data-trace].selected").count(3);
    page.run("window.dispatchEvent(new Event('afterprint'))");
    let before = page.js("camera()");
    page.key(Key::Escape);
    page.el("aside").hidden();
    assert_eq!(page.js("camera()"), before);
    page.key("0");
    page.check("rings.get('sender').compact");

    // A coloured background in the SVG must still leave white paper.
    print_media(page, true);
    page.run("window.dispatchEvent(new Event('beforeprint'))");
    page.el("main svg > rect").css("fill", "rgb(255, 255, 255)");
    page.el("svg.focused").count(0);
    page.el("main svg :is(canvas, image)").count(0);
    page.el("[data-trace]").count(640);
    page.el("[data-kind=member] text").count(321);
    page.run("window.dispatchEvent(new Event('afterprint'))");
    print_media(page, false);
    page.check("rings.get('sender').compact");
    svg(page, "whole", "");
    page.check(
        r##"exported.querySelectorAll('[data-trace]').length === 640 &&
    exported.querySelectorAll('[data-kind=member]').length === 321 &&
    !exported.querySelector('foreignObject, image') && exported.querySelector('[fill="#4c4f69"]') &&
    exported.querySelector(':scope > rect').getAttribute('fill') === '#eff1f5'"##,
    );

    // Follow a caller near the bottom of a long list. Even if the window
    // changes size in between, Back should restore the list and its view.
    page.key("/");
    page.search().fill("receiver::collect");
    page.key(Key::Enter);
    page.el(".toggle").focused();
    details(page);
    let callers = page.el("#relations summary");
    callers.text("Called by (320)");
    page.el(".neighbour").count(0);
    traces(page, 320, None);
    callers.click();
    let wire = page.button("Trace from sender::run315");
    page.button("sender::run315").focus();
    page.key(Key::Tab);
    wire.focused();
    let offset = page.js("relations.scrollTop");
    assert!(offset.as_f64().unwrap() > 0.);
    let before = map_position(page);
    page.key(Key::Enter);
    page.el(".selection b").texts(&["run315", "collect"]);
    page.el("#relations").visible();
    page.viewport(1280, 740);
    page.wait("snapshot.height === 740");
    page.back();
    page.el("#relations").visible();
    wire.in_view(0.);
    wire.focused();
    assert_eq!(page.js("relations.scrollTop"), offset);
    page.key(Key::Right);
    assert_eq!(map_position(page), before);

    // Adding a fourth selection from a list keeps the list at hand.
    for i in 314..317 {
        let row = page.button(&format!("sender::run{i}"));
        row.shift_click();
        row.in_view(0.);
    }
    page.el("#show-pins").attr("aria-expanded", "true");
    page.el(".neighbour .pinned").count(3);
    wire.in_view(0.);
    page.key("/");
    page.search().fill("run315");
    page.el("#lookup .pinned").count(1);
    page.shift_enter();
    page.el(".neighbour .pinned").count(2);
    page.el("#show-pins").hidden();
}

pub fn zoom_limit(page: &Page, files: &Drawings) {
    // Even the smallest badge in a still-compressed circle can fill the stage.
    let size = page.size();
    page.viewport(320, 360);
    page.open(&files.url("deep"));
    page.wait("snapshot && !queue.size");
    page.check(
        r#"(async () => {
        const path = 'deeper::'.repeat(18) + 'Clock';
        if (rings.has(path)) return false;
        const rect = stage.getBoundingClientRect();
        const wheel = () => stage.dispatchEvent(new WheelEvent('wheel', {
            deltaY: -15000, clientX: rect.width / 2, clientY: rect.top + rect.height / 2
        }));
        wheel();
        const limit = zoom;
        settle();
        const wave = await functionWave(ids.get(path + '::tick'));
        const diameter = wave.diameter * world(wave).a * camera().scale;
        // At this depth, accumulating single-precision canvas translations
        // can push the badge offscreen while its hit area stays centred.
        const badge = transform(spokeLabel(wave).querySelector('.sigil').parentElement);
        const {e, f} = world(wave).multiply(badge);
        centerView(e, f, camera().scale);
        wheel();
        const ctx = detail.getContext('2d');
        const rim = side => ctx.getImageData(
            detail.width / 2 + side * diameter / 2, detail.height / 2, 1, 1
        ).data[0] > 100;
        return Math.abs(diameter - Math.min(rect.width, rect.height)) < .1 &&
            zoom === limit && !moving && rim(-1) && rim(1) &&
            $('#fit').scrollWidth <= $('#fit').clientWidth;
    })()"#,
    );
    let limit = page.js("zoom").as_f64().unwrap();
    page.key("-");
    assert!(page.js("zoom").as_f64().unwrap() < limit);
    page.el("#in").click();
    assert!((page.js("zoom").as_f64().unwrap() - limit).abs() < 1e-6);
    // SVG has its own transform stack. A clipped proof can be blank while
    // the same badge fills the canvas correctly.
    open_output(page, "view", "svg");
    page.check(
        r#"(() => {
        const c = document.createElement('canvas');
        c.width = proofImage.naturalWidth;
        c.height = proofImage.naturalHeight;
        const ctx = c.getContext('2d');
        ctx.drawImage(proofImage, 0, 0);
        const rect = stage.getBoundingClientRect(), radius = Math.min(rect.width, rect.height) / 2;
        return [-1, 1].every(side => ctx.getImageData(
            c.width / 2 + side * radius, c.height / 2, 1, 1
        ).data[0] > 100);
    })()"#,
    );
    page.key(Key::Escape);
    page.viewport(size.0, size.1);
    page.key("0");
}

pub fn module_chain(page: &Page, files: &Drawings) {
    // A single-child module still has a distinct address, rim and Up step.
    let base = files.url("nested");
    let leaf = "sky::north::clock";
    page.open(&format!("{base}#module={leaf}"));
    page.wait("!queue.size && rings.get('sky::north::clock')?.active");
    page.check(
        r#"(() => {
        const ring = rings.get('sky::north::clock');
        return ring.free.length === 52 && !ring.children.length &&
            !ring.interior && ring.traces.length === 1;
    })()"#,
    );
    for name in [leaf, "sky::north", "sky"] {
        page.el("h1 em").text(&format!("nested::{name}"));
        page.expect("location.href", format!("{base}#module={name}"));
        page.el("#up").click();
    }
    page.expect("location.href", base);
    // From the overview, Find must open the same chain for a free function.
    page.key("/");
    page.search().fill(&format!("{leaf}::tick"));
    page.key(Key::Enter);
    page.el(".selection").text(&format!("{leaf}::tick"));
    page.el("h1 em").text(&format!("nested::{leaf}"));
    open_details(page);
    traces(page, 3, None);
    // Reverse a zoom while a function is pinned. The wider map should
    // still be visible around the shrinking crop, with the same pin.
    page.check(
        r#"(async () => {
        magnify(2);
        const before = snapshot, selected = currentPin;
        magnify(.5, 0, 0, true);
        await new Promise(requestAnimationFrame);
        const box = overlay.getBoundingClientRect();
        return moving && snapshot === before && currentPin === selected &&
            !overlay.hidden && box.left <= 0 && box.right >= innerWidth &&
            !surround.hidden && Math.max(surround.width, surround.height) <= 768;
    })()"#,
    );
    page.wait("!moving && !queue.size");
    page.el("#surround").hidden();
    page.button(&format!("Trace to {leaf}::reset")).click();
    framed_calls(page, 1, None);
}

pub fn nested_map(page: &Page, files: &Drawings) {
    let size = page.size();
    page.viewport(320, 360);
    page.open(&files.url("nested-bands"));
    page.wait("snapshot");
    // The whole sky already fits. The endpoints inside it cannot extend
    // the bounds of a comparison, so its layer should stay unopened.
    page.check(
        r#"(async () => {
        const parts = await selectionParts(['sky', ...linesByPair.values()]);
        return parts.lines.length > 1 && !rings.get('sky').interior;
    })()"#,
    );
    let (tick, bell) = ("sky::north::clock::tick", "sky::north::bell::ring");
    page.key("/");
    let search = page.search();
    search.fill(tick);
    let before = page.js("camera()");
    search.press(Key::Down);
    page.el("#lookup section button").at(0).focused();
    page.shift_enter();
    page.el(".selection").text(tick);
    assert_eq!(page.js("camera()"), before);
    page.el(".toggle").click();
    let wire = page.button("Trace to sky::north::clock::reset");
    wire.visible();
    page.button("Trace from main").count(1);
    page.el(".neighbour small").text("×2");
    page.check("zoom === 1");
    traces(page, 3, None);
    wire.scroll();
    let offset = page.js("relations.scrollTop");
    assert!(offset.as_f64().unwrap() > 0.);
    wire.click();
    page.el("#relations").visible();
    page.back();
    wire.in_view(0.);
    assert_eq!(page.js("relations.scrollTop"), offset);

    // Printing between a zoom and the next frame must leave the visible
    // children free to load.
    page.viewport(320, 200);
    page.reload();
    page.wait("snapshot");
    page.check(
        r#"(() => {
        const sky = rings.get('sky');
        const {a, e, f} = sky.position;
        centerView(e, f, 1 / a);
        window.dispatchEvent(new Event('beforeprint'));
        return queue.has(sky);
    })()"#,
    );
    page.wait("!queue.size");
    page.run("window.dispatchEvent(new Event('afterprint'))");
    page.wait("!queue.size && rings.get('sky').children.some(c => c.open)");
    // Changing the shape of the window preserves the point under its centre.
    let before = map_position(page);
    page.viewport(size.0, size.1);
    page.wait("snapshot.width === innerWidth && !queue.size");
    assert_eq!(map_position(page), before);
    page.key("0");
    page.wait("zoom === 1 && !queue.size");
    let trace = page.el("#trace");
    let title = page.el("aside h2");
    page.check(
        r#"(() => {
        const sky = rings.get('sky');
        return sky.children.length === 2 && sky.leads.length === 2 && sky.traces.length === 1 &&
            sky.leads.every(g => g.strength > 0 && g.strength < .5 &&
                g.line.dataset.trace === g.dataset.lead && g.line.leads.includes(g));
    })()"#,
    );
    // Enlarging a rim through 100 px used to add all the ticks, stars and
    // counts in a single frame. The same zoom must look identical on return.
    page.check(
        r#"(() => {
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
    })()"#,
    );
    page.wait("zoom === 1 && !queue.size");
    // Pick both an external call and one drawn inside the miniature.
    page.click(&on_path(
        page,
        r#"[data-from="nested.rs"] [data-trace] path"#,
    ));
    title.text(&format!("main → {tick}"));
    open_details(page);
    page.el("aside").contains("2 call sites");
    page.check("activeTrace.leads[0].ring === rings.get('sky')");
    // The highlighted outer line and its continuation inside the rim
    // must survive moving them above the faded surroundings in colour.
    let paths = page.js(r#"[activeTrace, ...activeTrace.leads]
        .map(line => line.lastElementChild.getAttribute('d'))"#);
    svg(page, "selection", "");
    for (attr, geometry) in ["data-trace", "data-lead"]
        .into_iter()
        .zip(paths.as_array().unwrap())
    {
        assert_eq!(
            page.js(&format!(
                "exported.querySelector('[{attr}].selected > path').getAttribute('d')"
            )),
            *geometry
        );
    }
    assert_eq!(paths.as_array().unwrap().len(), 2);

    show_trace(page);
    page.el("#fit").click();
    page.el(".remove").click();
    page.click(&on_path(page, "[data-functions] [data-trace] path"));
    title.text(&format!("{tick} → {bell}"));
    page.check("activeTrace.inner === rings.get('sky')");

    // Print and export use exactly the same routes, even with a call pinned.
    let paths = page.js(r#"(() => [...art.querySelectorAll('[data-trace] path')]
        .map(p => p.getAttribute('d')))()"#);
    svg(page, "whole", "");
    page.check(
        r#"(() => {
        const labels = [...exported.querySelectorAll('.map-key text')].map(t => t.textContent);
        return labels.length === 6 && labels.includes('type') && labels.includes('trait') &&
            exported.querySelectorAll('[data-ray]').length === 53;
    })()"#,
    );
    assert_eq!(
        page.js(
            "[...exported.querySelectorAll('[data-trace] > path')].map(p=>p.getAttribute('d'))"
        ),
        paths
    );

    page.run("window.dispatchEvent(new Event('beforeprint'))");
    page.el("[data-mini]").count(2);
    page.el("[data-ray]").count(53);
    page.el("[data-lead]").count(2);
    assert_eq!(
        page.js("[...document.querySelectorAll('[data-trace] path')].map(p=>p.getAttribute('d'))"),
        paths
    );
    page.run("window.dispatchEvent(new Event('afterprint'))");

    // A call crosses the same point and the name stays near the rim
    // through both the miniature and the label detail thresholds.
    page.check_call(r#"async name => {
        const ring = await circleAt(atlas.nodes[ids.get(name)][1]);
        const {e, f, a} = ring.position;
        const wire = currentPin?.local;
        const path = wire.lastElementChild;
        const geometry = path.getAttribute('d');
        for (const r of [24, 38, 45, 39, 50, 62, 100, 185, 310, 50, 38, 24]) {
            centerView(e, f, r / (500 * a));
            // A small, selectable circle needs its name before the count.
            const [nameplate, count] = ring.mini.labels;
            if (r === 24 && (nameplate.fade < .9 || count.fade > .1 ||
                nameplate.preferred * r / 100 < 6)) return false;
            if (r === 50 && (Math.abs(ring.mini.blend - .5) > .001 ||
                ring.name.preferred !== 5 * nameplate.preferred)) return false;
            if (r < 40 && ring.mini.blend) return false;
            if (r >= 38 && r < 40 && nameplate.preferred) return false;
            if (r >= 62 && ring.mini.blend !== 1) return false;
            const end = visibleMember(ids.get(name));
            // Both SVGs contain "clock". Even halfway through the fade,
            // the canvas must paint its final letter once at full opacity.
            const ctx = context(document.createElement('canvas'));
            const letters = [];
            ctx.fillText = ch => { if (ch === 'k') letters.push(ctx.globalAlpha); };
            paintGroup(ctx, ring.mini.parentElement, r / 100);
            if (letters.length !== 1 || letters[0] !== 1) return false;
            const title = ring.mini.blend === 1 ? ring.name : nameplate;
            const arc = reference(title.firstElementChild);
            const p = world(title).transformPoint(midpoint(arc));
            const height = (f - p.y) / (500 * a);
            if (title.omit || title.textContent !== 'clock' ||
                height < .75 || height > .85) return false;
            // The name can grow independently of the rim. Its sigil
            // stays just before the first letter on both sides of the fade.
            const word = title.parentElement, mark = word.nextElementSibling;
            const label = word.fitted || transform(word), glyph = mark.fitted || transform(mark);
            const gap = (Math.atan2(label.b, label.a) - Math.atan2(glyph.e, -glyph.f)) * title.baseline;
            const em = title.preferred || title.em;
            const space = gap / em - title.half / 100;
            if (!mark.querySelector('.sigil') || mark.omit || !(space > .5 && space < 1.1) ||
                Math.abs(glyph.a * 20 - em) > .01) return false;
            if (art !== originalMap || wire !== currentPin?.local || !lit.has(wire) ||
                path.getAttribute('d') !== geometry || !lit.has(end) ||
                (end.ring === ring) !== (r >= 40)) return false;
        }
        fit();
        return true;
    }"#, json!(tick));
    details(page);
    page.button("Back to sky").click();
    page.el("aside").contains("Child modules (2)");
    page.el("aside").contains("north::clock");
    page.el("aside").contains("north::bell");
    page.el("aside").contains("Calls between children (1)");
    page.el("button,summary").named("Functions (53)").click();
    let star = page
        .el("aside")
        .el("button,summary")
        .named("sky::north::clock::star_47");
    star.click();
    title.text("sky::north::clock::star_47");
    page.back();
    star.in_view(0.);
    page.el("aside").el("button,summary").named(tick).click();
    title.text(tick);
    details(page);
    page.el("aside").contains("main");
    page.button(bell).visible();
    let reset = "sky::north::clock::reset";
    page.button(reset).click();
    page.el("h1 em").text("nested::sky::north::clock");
    title.text(reset);
    details(page);
    wait_lit(page, "[data-trace]", 1);
    page.back();
    title.text(tick);
    page.el(".toggle").attr("aria-expanded", "true");
    page.check("art === originalMap");
    page.el(".remove").click();

    // Find the same label on the canvas. Select its local call on the
    // nested dial and make sure the printed path survives the crop.
    let point = page.call(
        r#"name => {
        const member = visibleMember(ids.get(name));
        const p = member.ring.screen.transformPoint(midpoint(member.wave));
        return [p.x, p.y];
    }"#,
        json!(tick),
    );
    page.click(&point);
    title.text(tick);
    // The compact ray and the readable name toggle the same selection.
    page.el("#fit").click();
    page.check_call(
        "name => pins.has(ids.get(name)) && lit.has(visibleMember(ids.get(name)))",
        json!(tick),
    );
    page.key("/");
    page.el("#lookup input").fill(tick);
    page.el("#lookup section button").at(0).shift_click();
    page.el("aside").hidden();
    page.key("/");
    page.el("#lookup input").fill(tick);
    page.el("#lookup input").press(Key::Enter);
    title.text(tick);
    details(page);
    page.button("Back to sky::north::clock").click();
    traces(
        page,
        2,
        Some(&["sky::north::clock", "sky::north::bell", "nested.rs"]),
    );
    page.el("aside summary")
        .containing("Internal calls")
        .click();
    page.el("aside button")
        .containing(&format!("{tick} → {reset}"))
        .click();
    title.text(&format!("{tick} → {reset}"));
    show_trace(page);
    page.run("window.dispatchEvent(new Event('beforeprint'))");
    page.el("svg.focused > text.selected")
        .text(&format!("{tick} → {reset}"));
    page.el("svg.focused [data-trace].selected").count(1);
    page.check(r#"(() => {
        const svg = plate.querySelector('svg');
        const ids = [...svg.querySelectorAll('[id]')].map(el => el.id);
        return new Set(ids).size === ids.length &&
            [...svg.querySelectorAll('textPath, use')].every(el => ids.includes(el.href.baseVal.slice(1)));
    })()"#);
    page.run("window.dispatchEvent(new Event('afterprint'))");

    // A skipped ancestor has no separate dial. Up still reaches the
    // enclosing circle, and the root breadcrumb returns to fit.
    page.el("#up").click();
    page.el("h1 em").text("nested::sky");
    let point = page.js(r#"(() => {
        const {e, f} = rings.get('sky::north::clock').screen;
        return [e, f];
    })()"#);
    let before = page.js("camera()");
    for name in ["sky::north::clock", "", "sky::north::clock"] {
        page.tap(&point);
        trace.value(name);
        assert_eq!(page.js("camera()"), before);
    }
    // At a distance the same pin belongs to the miniature. Another
    // miniature connected by a call must keep its lighter ink.
    page.check(
        r#"(() => {
        const ring = rings.get('sky::north::clock');
        const {e, f, a} = ring.position;
        centerView(e, f, 30 / (500 * a));
        return !ring.active && related.has(ring.mini);
    })()"#,
    );
    page.run("window.dispatchEvent(new Event('beforeprint'))");
    page.el("svg.focused [data-mini].selected > title")
        .text("sky::north::clock");
    page.el("svg.focused [data-mini].neighbour > title")
        .text("sky::north::bell");
    page.run("window.dispatchEvent(new Event('afterprint'))");
    details(page);
    page.button("Zoom here").tap();
    page.el("h1 em").text("nested::sky::north::clock");
    page.el(".toggle").tap();
    page.button("Up to nested").at(0).press(Key::Enter);
    page.el("h1 em").text("nested");
    page.el("#fit").text("100%");
    page.el(".toggle").hidden();
    panel_position(page);
}

pub fn module_links(page: &Page, files: &Drawings) {
    let uri = files.url("mixed");
    let link = format!("{uri}#module=sky::chart");
    let title = page.el("h1 em");
    page.open(&link);
    title.text("mixed::sky::chart");
    page.wait("!queue.size");
    let before = map_position(page);
    page.el("aside").hidden();
    page.el("#up").click();
    page.expect("location.href", format!("{uri}#module=sky"));
    page.back();
    title.text("mixed::sky::chart");
    assert_eq!(map_position(page), before);
    page.forward();
    title.text("mixed::sky");
    page.key("/");
    page.search().fill("sky::chart");
    page.key(Key::Enter);
    page.expect("location.href", link.as_str());
    page.reload();
    title.text("mixed::sky::chart");
    page.wait("!queue.size");
    assert_eq!(map_position(page), before);

    // A function among child circles is selectable by its own name.
    // Both lines clear the sigil and the whole width is a hit target.
    page.check(r#"(() => {
        const m = visibleMember(ids.get('sky::chart::mark_newly_hidden_entities_invisible'));
        const wave = m.wave, label = spokeLabel(wave);
        const badge = transform(label.querySelector('.sigil').parentElement);
        const top = badge.f - wave.diameter / 2;
        const point = x => m.ring.position.transformPoint(wave.getPointAtLength(x));
        return label.querySelectorAll('text').length === 2 && midpoint(wave).y + wave.em < top &&
            [0, wave.getTotalLength()].every(x => pickInset(m.ring, point(x), camera().scale) === m);
    })()"#);
    let name = "sky::chart::draw";
    // The separate loop below the sigil remains a selectable call.
    let self_loop = page.call(
        r#"name => {
        const id = ids.get(name), loop = linesByPair.get(id + ' ' + id);
        const p = loop.inner.map.transformPoint(midpoint(loop.lastElementChild));
        const view = camera();
        return [view.cx + view.scale * p.x, view.cy + view.scale * p.y];
    }"#,
        json!(name),
    );
    page.tap(&self_loop);
    page.el(".selection").text(&format!("{name} → {name}"));
    page.key(Key::Escape);
    let point = page.call(
        r#"name => {
        const member = visibleMember(ids.get(name)), wave = member.wave;
        const badge = spokeLabel(wave).querySelector('.sigil');
        const {a, e, f} = member.ring.screen, p = transform(badge.parentElement);
        return [e + a * p.e, f + a * p.f];
    }"#,
        json!(name),
    );
    page.click(&point);
    page.el(".selection").text(name);
    open_details(page);
    page.el("#relations").contains("Back to sky::chart");
    page.el("#relations").contains("stroke");
    traces(page, 3, None);
    page.button("Zoom to selection").click();
    page.el("#relations").visible();
    svg(page, "selection", "square");
    page.check_call("name => [...exported.querySelectorAll('[data-kind=member].selected > title')].some(t=>t.textContent===name)", json!(name));

    page.key(Key::Escape);
    let length = page.js("history.length");
    page.key("0");
    page.expect("location.href", uri.as_str());
    assert_eq!(page.js("history.length"), length);
    // Pasting a URL into the same tab also works. A stale or malformed
    // link should leave us with a usable overview.
    page.open(&format!("{uri}#module=sky%3A%3Achart"));
    title.text("mixed::sky::chart");
    // The child module lists its caller by its own name and includes
    // the free-standing sigil when framing its neighbours.
    page.run("pin('sky::chart::pen')");
    details(page);
    let caller = page.el("#relations").el("button").named(name);
    caller.visible();
    page.button("Zoom to traces").click();
    page.el("#relations").visible();
    page.check_call(r#"name => {
        const m = visibleMember(ids.get(name));
        const {a, e, f} = m.ring.screen;
        const badge = transform(spokeLabel(m.wave).querySelector('.sigil').parentElement);
        const x = e + a * badge.e, y = f + a * badge.f, r = a * m.wave.diameter / 2;
        return lit.has(m) && x > r && x + r < innerWidth &&
            y - r > $('header').getBoundingClientRect().bottom && y + r < $('footer').getBoundingClientRect().top;
    }"#, json!(name));
    page.back();
    caller.click();
    page.el(".selection").text(name);
    page.open(&format!("{uri}#module=missing%ZZ"));
    title.text("mixed");
    page.el("#fit").text("100%");

    // A type is addressable like a module, with a distinct frame and
    // one search result for the declaration and the methods it groups.
    let type_link = format!("{uri}#type=sky::chart::Brush");
    page.open(&type_link);
    page.reload();
    title.text("mixed::sky::chart::Brush");
    let point = page.js(r#"(() => {
        const ring = rings.get('sky::chart::Brush');
        const {a, e, f} = ring.screen;
        return [e, f - a * ring.radius * .93];
    })()"#);
    page.click(&point);
    open_details(page);
    page.el("aside").contains("Methods (2)");
    page.button("struct sky::chart::Brush").click();
    let results = page.el("#lookup section");
    results.el("h3").text("struct sky::chart::Brush");
    results.el("button").named("Show on map").click();
    page.expect("location.href", type_link.as_str());
    svg(page, "view", "square");
    page.check("exported.querySelector('.type-frame')");
    page.el("#up").click();
    page.expect("location.href", link.as_str());
    page.key("/");
    page.search().fill("Brush");
    results.el("small").containing("struct").count(1);
    results.el("small").containing("module").count(0);
    page.key(Key::Escape);

    // A declaration can own a real diamond without owning a function.
    page.open(&format!("{uri}#type=sky::chart::Point"));
    page.reload();
    title.text("mixed::sky::chart::Point");
    let centre = page.js(r#"(() => {
        const ring = rings.get('sky::chart::Point');
        if (ring.members.length || ring.mini.rays.length || ids.has(ring.label)) return;
        if (![ring.element, ring.mini].every(g => g.querySelector('.type-frame .public-type'))) return;
        return [ring.screen.e, ring.screen.f];
    })()"#);
    assert!(centre.is_array());
    page.hover(&centre);
    page.el("#caption").text("pub struct sky::chart::Point");
    page.click(&centre);
    open_details(page);
    page.el("aside").contains("No methods declared here");
    page.button("Zoom to traces").count(0);
    page.button("pub struct sky::chart::Point").click();
    results.el("button").named("Show on map").click();
    page.expect("location.href", format!("{uri}#type=sky::chart::Point"));
    page.el(".selection").text("mixed::sky::chart::Point");
    svg(page, "selection", "square");
    page.check(
        "(() => {
        const selected = exported.querySelector('[data-kind=type].selected');
        return selected.querySelector('.public-type') && !selected.querySelector('[data-wave]');
    })()",
    );

    page.key("t");
    page.search().fill("Ink");
    results.el("small").at(0).text("pub(crate) trait");
    page.search().press(Key::Enter);
    page.el("#lookup").hidden();
    details(page);
    page.el("aside .type")
        .contains("pub(crate) trait sky::chart::Ink");
    page.expect("location.href", format!("{uri}#type=sky::chart::Ink"));
    title.text("mixed::sky::chart::Ink");
    page.check(r#"(() => {
        const ring = rings.get('sky::chart::Ink');
        return [ring.element, ring.mini].every(g =>
            g.querySelector('.trait-frame > path') && !g.querySelector('.type-frame, .public-type'));
    })()"#);

    // At tablet widths the details span the whole row above the controls.
    // A long signature must wrap without pushing that grid off the screen.
    let size = page.size();
    page.viewport(800, 600);
    page.key("/");
    page.search().fill("mark_newly_hidden_entities_invisible()");
    page.key(Key::Enter);
    page.el(".selection b")
        .text("mark_newly_hidden_entities_invisible");
    details(page);
    page.el(".signature").contains("previously_visible");
    for selector in ["#relations", "#pins", "footer"] {
        page.el(selector).in_view(1.);
    }
    page.viewport(size.0, size.1);
}

pub fn workspace(page: &Page, files: &Drawings) {
    page.open(&files.url("workspace"));
    page.wait("snapshot");
    let title = page.el("h1 em");
    title.text("observatory");
    page.check("byPath.has('observatory::observatory::lib.rs')");
    // Long paths leave room for the drawing and keep the destination visible.
    let size = page.size();
    page.key("/");
    let filters = page.el("#lookup .filters");
    filters
        .el("button")
        .displayed()
        .texts(&["All", "Crate", "Module", "Fn"]);
    filters.el("button,summary").named("Crate").click();
    page.check("JSON.stringify([...new Set([...document.querySelectorAll('#lookup section small')].map(e=>e.textContent))].sort()) === '[\"crate\",\"package\"]'");

    filters.el("button,summary").named("All").click();
    page.search().fill("observatory::observatory_bin::main");
    page.key(Key::Enter);
    title.text("observatory::observatory::observatory_bin");
    page.viewport(540, 320);
    page.wait("snapshot.width === innerWidth && !queue.size");
    page.check(
        "(() => {
        const el = document.querySelector('h1 em');
        return el.clientHeight <= 36 && el.scrollHeight - el.clientHeight - el.scrollTop < 2;
    })()",
    );
    page.back();
    title.text("observatory");
    page.viewport(size.0, size.1);
    page.wait("snapshot.width === innerWidth && !queue.size");
    page.el("#legend").click();
    page.el("#crate-key").visible();
    page.key(Key::Escape);
    page.check(
        r#"(() => [...rings.values()].filter(r => !r.mini).every(r => r.frame) &&
        rings.get('observatory').children.every(c => c.frame))()"#,
    );
    // A cross-package call can be followed through a library and a binary.
    page.click(&on_path(page, "[data-from] [data-trace] path"));
    page.el("aside h2").contains("observe → glass::lens::focus");
    page.el(".remove").click();
    // The space inside the top corner is outside the circular dial.
    let tip = page.js(r#"(() => {
        const ring = rings.get('observatory');
        const {a, e, f} = ring.screen;
        return [e, f - 0.93 * a * ring.radius];
    })()"#);
    page.click(&tip);
    page.el("#trace").value("observatory");
    // Keep the selected hexagon clear. Even the thick corner of the
    // neighbouring hexagon should be dimmer than the connecting thread.
    page.check(
        r#"(() => {
        const ctx = overlay.getContext('2d'), d = overlay.width / innerWidth;
        function shade(name) {
            const {screen: {a, e, f}, radius} = rings.get(name);
            return ctx.getImageData(e * d, (f - .93 * a * radius) * d, 1, 1).data[3] / 255;
        }
        return shade('observatory') === 0 && shade('glass') > .5;
    })()"#,
    );
    open_details(page);
    traces(page, 1, Some(&["observatory", "glass"]));
    page.button("Zoom here").click();
    title.text("observatory::observatory");
    page.wait("!queue.size");
    page.check("rings.get('observatory').children.every(c => c.full.frame)");
    let point = page.js(r#"(() => {
        // The free function main now occupies the centre of its crate.
        const {a, e, f} = rings.get('observatory::observatory_bin').screen;
        return [e, f - 420 * a];
    })()"#);
    page.click(&point);
    page.el("#trace option:checked")
        .text("observatory::observatory_bin · crate");
    page.button("Up to observatory").at(0).press(Key::Enter);
    title.text("observatory");
    page.el("#trace").value("");

    // The library has its own child map. Pin its rim, then add the
    // outgoing call where it crosses the inside of that same rim.
    let library = "observatory::observatory";
    page.key("/");
    page.search().fill(&format!("observatory::{library}"));
    page.key(Key::Enter);
    title.text(&format!("observatory::{library}"));
    page.wait("!queue.size");
    let [rim, crossing]: [Value; 2] = serde_json::from_value(page.call(
        r#"name => {
        const ring = rings.get(name), {a, e, f} = ring.screen;
        const lead = ring.leads.find(l => !l.line.inner);
        const path = lead.lastElementChild, view = camera();
        const p = world(path).transformPoint(midpoint(path));
        return [[e, f - 420 * a], [view.cx + view.scale * p.x, view.cy + view.scale * p.y]];
    }"#,
        json!(library),
    ))
    .unwrap();
    // Find followed the open details into the library. Tapping its rim
    // clears that selection, and selecting it again reopens the list.
    details(page);
    page.el("#trace").value(library);
    page.click(&rim);
    page.el("aside").hidden();
    page.click(&rim);
    details(page);
    page.el("#trace").value(library);
    // The overlay must leave the ordinary artwork intact inside the ring.
    page.check_call(
        r#"name => {
        const {a, e, f} = rings.get(name).screen;
        const d = overlay.width / innerWidth, r = 300 * a * d;
        const pixels = context(overlay).getImageData(e*d-r, f*d-r, 2*r, 2*r);
        return !overlay.hidden && pixels.data.every((v, i) => i%4 !== 3 || v === 0);
    }"#,
        json!(library),
    );
    open_output(page, "selection", "paper");
    page.el("#shape").select("poster");
    page.wait("proof && proof.svg.querySelector('.poster')");
    page.check(
        r#"(() => {
        const svg = proof.svg;
        const internal = svg.querySelector('[data-trace]').dataset.trace;
        const leads = [...svg.querySelectorAll('[data-lead]')];
        return svg.querySelectorAll('.crate-frame').length === 1 &&
            svg.querySelector('[data-kind="crate"] .inscription .sigil') &&
            !svg.querySelector('[data-from]') &&
            leads.length === 2 && leads.every(l => l.dataset.lead === internal);
    })()"#,
    );
    page.key(Key::Escape);
    svg(page, "selection", "auto");

    // Two boundary crossings continue into lib.rs. A third pair connects
    // lib.rs to preview, with a lead inside each of those two modules.
    page.check(r#"(() => {
        const inside = [...exported.querySelectorAll('[data-kind=crate].selected [data-lead]')];
        const ends = inside.map(e => e.dataset.lead);
        return new Set(ends).size === 3 && ends.every(p => ends.filter(q => q === p).length === 2) &&
            inside.every(g => parseFloat(g.getAttribute('stroke-opacity')) < 1);
    })()"#);

    // Only the segment through the enclosing package is emphasized.
    page.check("exported.querySelectorAll('[data-lead].neighbour').length === 1 && !exported.querySelector('[data-lead].selected')");

    page.perform(page.actions().key_down(Key::Shift));
    page.click(&crossing);
    page.perform(page.actions().key_up(Key::Shift));
    page.el(".toggle").count(2);
    page.check_call(
        "name => direct.size === 1 && pins.has(name)",
        json!(library),
    );
    svg(page, "selection", "");

    // Follow one continuous call through both leaf modules, both crates and the package.
    page.check(
        "(() => {
        const bright = [...exported.querySelectorAll('[data-lead].selected')];
        return bright.length === 5 && new Set(bright.map(el => el.dataset.lead)).size === 1;
    })()",
    );
}

pub fn panel_position(page: &Page) {
    for (width, height, x, y) in [
        (1280, 800, 1100, 643),
        (601, 750, 466, 605),
        (320, 568, 163, 427),
        (390, 844, 193, 703),
    ] {
        page.viewport(width, height);
        page.js("new Promise(done => requestAnimationFrame(() => requestAnimationFrame(done)))");
        page.call(
            r#"([px, py]) => {
            const path = art.querySelector('[data-from="nested.rs"] [data-trace] path');
            const p = world(path).transformPoint(midpoint(path));
            zoom = 2.5;
            x = px - innerWidth / 2 - camera().scale * p.x;
            y = py - innerHeight / 2 - camera().scale * p.y;
            settle();
            window.beforePin = snapshot;
        }"#,
            json!([x, y]),
        );
        let before = page.js("camera()");
        page.tap(&json!([x, y]));
        page.el("aside h2")
            .contains("main → sky::north::clock::tick");
        assert_eq!(page.js("camera()"), before);
        page.check_call(
            "([x,y]) => document.elementFromPoint(x, y) === stage",
            json!([x, y]),
        );
        page.el(".selection").visible();
        page.el(".selection b").texts(&["main", "tick"]);
        page.el(".selection").text("main → sky::north::clock::tick");
        page.el(".toggle").attr(
            "aria-label",
            "Selection details for main → sky::north::clock::tick",
        );
        page.check(
            r#"(() => {
            const l = $('#legend').getBoundingClientRect();
            const r = $('.handle').getBoundingClientRect();
            const z = $('footer').getBoundingClientRect();
            const fits = innerWidth <= 600 ? r.bottom < z.top && r.top >= z.y - 55 :
                z.right < r.x && innerHeight - r.bottom <= 20;
            return l.x <= 20 && l.right < z.x && fits && innerWidth - r.right <= 20 &&
                innerHeight - l.bottom <= 20 && $('#trace').clientWidth >= 90 &&
                document.documentElement.scrollWidth === innerWidth;
        })()"#,
        );
        let pin = page.js("bookmark()");
        open_details(page);
        assert_eq!(page.js("camera()"), before);
        page.el(".toggle").tap();
        page.el("#relations").hidden();
        assert_eq!(page.js("bookmark()"), pin);
        page.check("snapshot === beforePin");
        // Chromium can release the touch highlight between Space down
        // and up, cancelling the native button's keyboard click.
        page.wait("!$('.toggle').matches(':active')");
        page.el(".toggle").press(Key::Enter);
        page.el("#relations").visible();
        page.el("aside .pair").count(1);
        page.el(".toggle").press(Key::Space);
        page.el("#relations").hidden();
        page.el(".remove").tap();
        page.el(".toggle").hidden();
        assert_eq!(page.js("camera()"), before);
        page.check("snapshot === beforePin");

        // Even identically named methods keep separate rows and the
        // qualified path in the accessible label on a narrow display.
        let long_call = format!(
            "nested::{}Clock::new → other::Dial::new",
            "long_path::".repeat(10)
        );
        page.call(
            r#"name => {
            pin('nested.rs');
            const summary = $('.selection');
            summary.replaceChildren();
            writeSummary(summary, name);
        }"#,
            json!(long_call),
        );
        page.el(".selection b").texts(&["new", "new"]);
        page.check(
            r#"(() => {
            const box = $('.toggle').getBoundingClientRect();
            return [...document.querySelectorAll('.selection b')].every(b => {
                const r = b.getBoundingClientRect();
                return r.left >= box.left && r.right <= box.right && r.width >= b.scrollWidth - 1;
            }) && box.right <= $('.remove').getBoundingClientRect().left;
        })()"#,
        );
        page.el(".remove").click();
    }

    // Both module lists scroll on a phone. Reopen one halfway through,
    // then switch to a fresh selection while the card is folded.
    page.el("#trace").select("sky");
    open_details(page);
    let offset = page.js("(relations.scrollTop=relations.scrollHeight / 4, relations.scrollTop)");
    assert!(offset.as_f64().unwrap() > 0.);
    page.el(".toggle").tap();
    page.el(".toggle").tap();
    assert_eq!(page.js("relations.scrollTop"), offset);
    page.el(".toggle").tap();
    page.el("#trace").select("nested.rs");
    open_details(page);
    page.check("relations.scrollHeight > relations.clientHeight && relations.scrollTop === 0");
    page.el(".remove").tap();
    page.viewport(1280, 800);
}

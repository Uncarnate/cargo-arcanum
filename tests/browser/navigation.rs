use crate::{Drawings, Page};
use serde_json::{Value, json};
use thirtyfour::Key;

/// Find the point the viewer draws halfway along an SVG path.
pub fn on_path(page: &Page, selector: &str) -> Value {
    page.call(
        r#"selector => {
        const path = art.querySelector(selector);
        const point = world(path).transformPoint(path.getPointAtLength(path.getTotalLength() / 2));
        const view = camera();
        return [view.cx + point.x * view.scale, view.cy + point.y * view.scale];
    }"#,
        json!(selector),
    )
}

pub fn wait_lit(page: &Page, selector: &str, count: usize) {
    page.expect(
        &format!(
            "[...lit].filter(el => el.matches({})).length",
            json!(selector)
        ),
        count,
    );
}

/// Each shared rim marker leads to the outer tip of its own name.
pub fn guides(page: &Page, count: usize) {
    page.check_call(
        r#"count => {
        const ends = [...ports].filter(([name]) => /^(in|out) /.test(name));
        if (ends.length !== count) return false;
        return ends.every(([name, port]) => {
            const id = Number(name.split(' ')[1]);
            const wave = port.ring.members.find(m => m.nodeId === id).wave;
            const tip = wave.getPointAtLength(wave.getTotalLength());
            const guide = port.querySelector('[stroke-opacity]');
            if (!(guide?.strength > 0 && guide.strength < .5)) return false;
            const path = guide.firstElementChild;
            const near = path.getPointAtLength(path.getTotalLength());
            const far = path.getPointAtLength(0);
            const gap = Math.hypot(near.x - tip.x, near.y - tip.y);
            const mark = port.lastElementChild;
            const anchor = mark.localName === 'circle' ?
                new DOMPoint(mark.cx.baseVal.value, mark.cy.baseVal.value) :
                transform(mark).transformPoint(new DOMPoint());
            return gap > 0 && gap < 8 && Math.hypot(far.x - anchor.x, far.y - anchor.y) < .01;
        });
    }"#,
        json!(count),
    );
}

/// Check paths and both endpoints, including whole neighbouring circles.
pub fn framed_calls(page: &Page, count: usize, labels: Option<&[&str]>) {
    page.check_call(r#"async ([count, labels]) => {
        const group = currentPin.group, view = camera();
        if (overlay.hidden) return false;
        const {right, top, bottom} = selectionArea();
        const inset = labels ? 0 : 10;
        const fits = (x, y, r = 0) => x - r >= inset && x + r <= right - inset && y - r >= top && y + r <= bottom;
        let paths;
        if (labels) {
            if (lit.size || group.related.length !== labels.length) return false;
            for (const {module} of group.related) {
                const {a, e, f} = module.position;
                if (!labels.includes(module.label) ||
                    !fits(view.cx + view.scale * e, view.cy + view.scale * f, view.scale * a * module.radius)) return false;
            }
            const pieces = group.curves.flatMap(item => item.pairs || item);
            if (pieces.filter(piece => piece.ends).length !== count) return false;
            paths = pieces.map(el => el.lastElementChild);
        } else {
            const calls = direct.size ? [...direct] : currentPin.item.calls || group.curves;
            if (calls.length !== count) return false;
            paths = calls.flatMap(line => [line, ...(line.leads || [])].map(el => el.lastElementChild));
            const ids = new Set(calls.flatMap(line => line.ends || [line.dataset.from, line.dataset.to]));
            paths.push(...await Promise.all([...ids].map(functionWave)));
        }
        for (const path of paths) {
            const matrix = world(path), length = path.getTotalLength();
            for (let i = 0; i <= 32; i++) {
                const p = matrix.transformPoint(path.getPointAtLength(i * length / 32));
                if (!fits(view.cx + p.x * view.scale, view.cy + p.y * view.scale)) return false;
            }
        }
        return true;
    }"#, json!([count,labels]));
}

/// A fresh selection leaves the map unobstructed until requested.
pub fn open_details(page: &Page) {
    let toggle = page
        .el("button[aria-label^='Selection details']")
        .displayed();
    toggle.attr("aria-expanded", "false");
    page.el("#relations").hidden();
    page.el("#relations section > *").count(0);
    toggle.click();
    details(page);
}

pub fn details(page: &Page) {
    page.el(".toggle").attr("aria-expanded", "true");
    page.el("#relations").visible();
}

/// A module keeps its own circle. Its free functions are independent targets.
pub fn clock(page: &Page, files: &Drawings) {
    page.viewport(390, 844);
    page.open(&format!("{}#module=dial", files.url("clock")));
    page.wait("!queue.size && rings.get('dial::hands')?.active");
    page.el("h1 em").text("clock::dial");
    page.el("#legend").tap();
    page.el("#inset-key").visible();
    for id in ["#module-band-key", "#ticks-key", "#spokes-key"] {
        page.el(id).hidden();
    }
    page.key(Key::Escape);
    let before = page.js("camera()");
    for name in ["dial::hands::hour", "dial::hands::minute", "dial::angle"] {
        let point = page.call(
            r#"name => {
            const member = visibleMember(ids.get(name)), wave = member.wave;
            const {a, e, f} = member.ring.screen;
            const symbol = spokeLabel(wave).querySelector('.sigil');
            const badge = transform(symbol.parentElement);
            const label = member.ring.screen.transformPoint(midpoint(wave));
            if (!member.ring.free.includes(member) || nameOpacity(wave.em * a) < .8 ||
                pick({clientX:label.x, clientY:label.y}) !== member) return;
            return [e + a * badge.e, f + a * badge.f];
        }"#,
            json!(name),
        );
        assert!(point.is_array(), "{name}");
        page.tap(&point);
        page.el(".selection").text(name);
        assert_eq!(page.js("camera()"), before);
        if name.ends_with("hour") {
            open_details(page);
            page.el("#relations summary")
                .texts(&["Called by (1)", "Calls (1)"]);
            page.button("Trace to dial::angle").tap();
            page.el(".selection").text(&format!("{name} → dial::angle"));
            framed_calls(page, 1, None);
            page.back();
            page.el(".selection").text(name);
            page.el(".toggle").tap();
        }
        page.key(Key::Escape);
    }
    page.key("/");
    page.search().fill("clock::dial::hands");
    page.key(Key::Enter);
    page.el("h1 em").text("clock::dial::hands");
    page.el("#up").tap();
    page.el("h1 em").text("clock::dial");
}

pub fn scoped_maps(page: &Page, files: &Drawings) {
    page.open(&format!("{}#module=dial::hands", files.url("dial")));
    page.el("h1 em").text("clock::dial::hands");
    page.el("h1 .crumb").click();
    page.expect("location.hash", "#module=dial");
    page.el("h1 em").text("clock::dial");
    page.el("#up").hidden();
    page.el("h1 .crumb").count(0);
    for (file, key, label, kind) in [
        ("hands", "module", "dial::hands", "module"),
        ("orbit", "type", "orrery::Orbit", "struct"),
        ("point", "type", "orrery::Point", "struct"),
    ] {
        page.open(&files.url(file));
        page.el("#trace option")
            .at(-1)
            .text(&format!("{label} · {kind}"));
        page.key("/");
        page.search().fill(label);
        page.el("#lookup section button").at(0).contains(kind);
        page.key(Key::Enter);
        page.expect("location.hash", format!("#{key}={label}"));
        page.el("#trace").select(label);
        let root = if file == "hands" { "clock" } else { "orbits" };
        page.el("aside h2").text(&format!("{root}::{label}"));
    }
}

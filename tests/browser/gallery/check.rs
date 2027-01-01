//! Check the site under its real Pages subdirectory, including touch, deep
//! links, browser history, responsive layouts and a downloaded offline map.
use super::{BASE, Drawing};
use crate::Page;
use anyhow::Result;
use axum::Router;
use regex::Regex;
use std::{collections::BTreeSet, fs, path::Path};
use thirtyfour::Key;
use tokio::net::TcpListener;
use tower_http::services::ServeDir;

pub(super) fn gallery(page: &Page, drawings: &[Drawing], site: &Path) -> Result<()> {
    let listener = page.rt.block_on(TcpListener::bind("127.0.0.1:0"))?;
    let url = format!("http://{}/cargo-arcanum/", listener.local_addr()?);
    let app = Router::new().nest_service("/cargo-arcanum", ServeDir::new(site));
    let server = page.rt.spawn(axum::serve(listener, app).into_future());
    page.offline(false)?;
    tour(page, &url, site);
    guide(page, &url, site);
    navigation(page, &url);
    harbour(page);
    filters(page, drawings);
    questions(page, drawings);
    server.abort();
    Ok(())
}

fn references(page: &Page, selector: &str) -> Vec<String> {
    serde_json::from_value(page.call(
        r#"root => [...document.querySelector(root)
        .querySelectorAll('[href],[src],[poster]')].flatMap(el =>
        ['href', 'src', 'poster'].map(attr => el.getAttribute(attr)).filter(Boolean))"#,
        selector.into(),
    ))
    .unwrap()
}

fn links(page: &Page, site: &Path, doc: &str, links: &[String]) {
    for link in links.iter().collect::<BTreeSet<_>>() {
        if url::Url::parse(link).is_ok() {
            continue;
        }
        let (path, fragment) = link.split_once('#').unwrap_or((link, ""));
        let path = path.split('?').next().unwrap();
        if !matches!(path, "" | "./") {
            assert!(
                !path.starts_with('/') && site.join(path).is_file(),
                "Broken link {link} in {doc}"
            );
        }
        if !fragment.is_empty() && (path.is_empty() || path == doc) {
            page.el(&format!("#{fragment}")).count(1);
        }
    }
}

fn guide(page: &Page, url: &str, site: &Path) {
    let mut refs = references(page, "html");
    let mut pages = BTreeSet::from(["index.html".to_owned()]);
    for link in &refs {
        let path = link.split(['?', '#']).next().unwrap();
        if path.ends_with(".html") && !path.contains("://") {
            pages.insert(path.to_string());
        }
    }
    let files = fs::read_dir(site)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|s| s.ends_with(".html"))
        .collect::<BTreeSet<_>>();
    assert_eq!(pages, files);
    let pattern = Regex::new(&format!(r#"{}([^)"\s]*)"#, regex::escape(BASE))).unwrap();
    for doc in [
        "README.md",
        "GUIDE.md",
        "gallery/README.md",
        "gallery/projects/README.md",
        "gallery/film/README.md",
    ] {
        let text = fs::read_to_string(doc).unwrap();
        refs.extend(pattern.captures_iter(&text).map(|m| m[1].to_owned()));
    }
    links(page, site, "index.html", &refs);
    page.el("header a[href='guide.html']").tap();
    page.el("h1").text("Reader’s guide");
    refs.retain(|link| link.starts_with("guide.html#"));
    refs.extend(references(page, "html"));
    links(page, site, "guide.html", &refs);
    page.js("Promise.all([...document.images].map(image => {
        image.loading='eager'; return image.decode();
    }))");
    for width in [1280, 320, 390] {
        page.viewport(width, 844);
        page.check("document.documentElement.scrollWidth <= innerWidth");
        page.el("#trace").tap();
        page.el("#dial .caller").visible();
        page.el("#dial .callee").visible();
        page.el("#dial code").texts(&["hour", "angle"]);
        page.check(
            "(() => {
            const dial = document.querySelector('#dial'), box = dial.getBoundingClientRect();
            return [...dial.querySelectorAll('span')].every(label => {
                const r = label.getBoundingClientRect();
                return r.left >= box.left && r.right <= box.right;
            });
        })()",
        );
        page.el("#trace").tap();
        page.el("#dial .caller").hidden();
    }
    page.viewport(1000, 540);
    page.open(&format!("{url}guide.html#print-and-export"));
    let heading = page.el("#print-and-export");
    let active = page.el(".index [aria-current][href='#print-and-export']");
    heading.in_view(0.);
    active.in_view(0.);
    for height in [1000, 540] {
        page.viewport(1000, height);
        active.in_view(0.);
    }
    page.el(".index summary").tap();
    active.hidden();
    page.el(".index summary").tap();
    active.in_view(0.);
    heading.in_view(0.);
    page.viewport(390, 844);
    page.el(".index summary").tap();
    page.el(".index a[href='#inside-a-constellation']").tap();
    page.el("#inside-a-constellation").in_view(0.);
    page.el("figure a[href='zola.html#module=imageproc::processor']")
        .tap();
    page.el("h1 em").contains("::imageproc::processor");
    page.el("#legend").tap();
    page.el("a").named("Illustrated reader’s guide").tap();
    page.expect(
        "location.href",
        format!("{url}guide.html#inside-a-constellation"),
    );
    page.el("#inside-a-constellation").in_view(0.);
    page.open(url);
}

fn tour(page: &Page, url: &str, site: &Path) {
    let dialog = page.el("#tour");
    let film = dialog.el("video");
    let watch = page.el(".watch");
    let cut = |name: &str, ratio: f64| {
        dialog.visible();
        film.attr("src", &format!("{name}.mp4"));
        film.attr("poster", &format!("{name}-still.webp"));
        links(page, site, "index.html", &references(page, "#tour"));
        let rect = film.rect();
        assert!(
            (rect["width"].as_f64().unwrap() - rect["height"].as_f64().unwrap() * ratio).abs() < 1.
        );
        page.check("document.querySelector('#tour').scrollHeight <= document.querySelector('#tour').clientHeight");
    };
    page.viewport(390, 844);
    page.open(&format!("{url}#tour"));
    cut("arcanum-tour-portrait", 9. / 16.);
    // Rotation changes the next link without replacing the film in progress.
    page.viewport(812, 375);
    watch.attr("href", "arcanum-tour.mp4");
    cut("arcanum-tour-portrait", 9. / 16.);
    page.key(Key::Escape);
    page.expect("location.href", url);
    watch.tap();
    cut("arcanum-tour", 16. / 9.);
    page.button("Close tour").tap();
    page.viewport(390, 844);
    watch.attr("href", "arcanum-tour-portrait.mp4");
    watch.tap();
    cut("arcanum-tour-portrait", 9. / 16.);
    page.button("Close tour").tap();
    dialog.hidden();
}

fn navigation(page: &Page, url: &str) {
    page.check("document.documentElement.scrollWidth <= innerWidth");
    for selector in [".open", ".chart"] {
        page.el(selector).attr("href", "arcanum.html#module=art");
    }
    let title = page.el("h1 em");
    let back = page.el("#gallery-link");
    page.el(".chart").tap();
    title.text("cargo_arcanum::art");
    page.settled();
    page.check("rings.get('art').free.length && rings.get('art').children.length");
    page.el("#up").tap();
    page.expect("location.href", format!("{url}arcanum.html"));
    page.back();
    title.text("cargo_arcanum::art");
    page.open(&format!("{url}arcanum.html#module=art::chart"));
    title.text("cargo_arcanum::art::chart");
    page.el("#up").tap();
    page.expect("location.href", format!("{url}arcanum.html#module=art"));
    back.tap();
    page.el("#arcanum").in_view(0.);
    page.el("#orbits a[href$='#type=orrery::Orbit']").tap();
    title.text("orbits::orrery::Orbit");
    page.el("#up").tap();
    page.expect("location.href", format!("{url}orbits.html#module=orrery"));
    back.tap();
    page.el("#clock a[href$='#module=dial']").tap();
    title.text("clock::dial");
    back.tap();
}

fn harbour(page: &Page) {
    page.el("#beacons a[href$='#module=harbour']").tap();
    page.el("h1 em").text("beacons::harbour");
    page.wait("rings.has('harbour::Beacon') && !queue.size");
    page.check(
        r#"['Beacon','Lighthouse','Buoy'].every(name => {
        const ring = rings.get('harbour::' + name);
        const frame = name === 'Beacon' ? '.trait-frame' : '.type-frame';
        return [ring,ring.mini].every(r => r.frame.parentElement.matches(frame));
    })"#,
    );
    let centre = page.js("(() => {
        const {cx,cy,scale} = camera();
        const {e,f} = rings.get('harbour::Beacon').position;
        return [cx + e * scale, cy + f * scale];
    })()");
    page.tap(&centre);
    page.el("#trace option:checked")
        .text("harbour::Beacon · trait");
    page.el(".impl-summary")
        .text("Implemented by Buoy, Lighthouse");
    page.el(".toggle").tap();
    page.el("#relations").contains("Implemented by (2)");
    page.button("Zoom to traces").count(0);
    page.el(".remove").tap();
    page.el("#trace").select("harbour");
    page.el("#relations").visible();
    let sections = page.el("#relations details");
    sections
        .containing("Traits (1)")
        .contains("pub trait Beacon");
    sections
        .containing("Types (2)")
        .contains("pub struct Lighthouse");
    page.el(".remove").tap();
    let results = page.el("#lookup section");
    page.el("#find").tap();
    page.el("#lookup .filters [value=trait]").tap();
    results.el("button").named("harbour::Beacon").tap();
    page.el("#trace").value("harbour::Beacon");
    page.el("#relations").contains("Implemented by (2)");
    for name in ["Buoy", "Lighthouse"] {
        page.el("#find").tap();
        page.search().fill("impl Beacon");
        results.el("button").count(2);
        results.el("button").containing(name).tap();
        page.el("#lookup").hidden();
        page.el("#trace").value(&format!("harbour::{name}"));
        page.el("#relations").visible();
        page.el("#relations .type").tap();
        results.el("h4").text(&format!("impl Beacon for {name}"));
        results.el(".method").contains("fn lit(");
        results.el("button").named("‹ Back to selection").tap();
    }
    page.el("#gallery-link").tap();
}

fn filters(page: &Page, drawings: &[Drawing]) {
    let visible = page.el(".maps li").displayed();
    for (name, kind) in [
        ("All", None),
        ("Projects", Some(false)),
        ("Examples", Some(true)),
    ] {
        page.button(name).click();
        let cards: Vec<_> = drawings
            .iter()
            .filter(|d| kind.is_none_or(|k| d.example() == k))
            .map(|d| &d.name)
            .collect();
        page.expect(
            &format!("{}.map(card => card.id)", visible.list()),
            serde_json::json!(cards),
        );
        for width in [1280, 820] {
            page.viewport(width, 844);
            page.check(&format!(r#"(card =>
                Math.abs(card.getBoundingClientRect().right - card.parentElement.getBoundingClientRect().right) < 1
            )({})"#,visible.at(-1).one()));
        }
    }
    page.viewport(390, 844);
    page.el("#rose p a").tap();
    page.el("g[transform^='rotate(']").count(12);
    page.back();
}

fn questions(page: &Page, drawings: &[Drawing]) {
    page.el("#clock [download]").click();
    let saved = page.downloads.path().join("clock.html");
    fs::write(&saved, page.download("html")).unwrap();

    let prompts: &[(&str, &str, &[&str])] = &[
        (
            "beacons",
            "lights()",
            &["harbour::Buoy::lit", "harbour::Lighthouse::lit"],
        ),
        ("clock", "clock", &["dial::hands::hour"]),
        ("rover", "Rover::advance", &["terrain::Map::clear"]),
        ("snowflake", "edge", &["koch::edge, 4 call sites"]),
        ("rose", "petal()", &["main", "jewel, 2 call sites"]),
        (
            "uemulator",
            "Presenter::poll",
            &["uemulator_virgl::renderer::Renderer::present"],
        ),
        (
            "simd-json",
            "Deserializer::from_slice",
            &["value::borrowed::to_value", "value::owned::to_value"],
        ),
        (
            "hyperfine",
            "validate_measurement",
            &["benchmark::Benchmark::run, 2 call sites"],
        ),
        (
            "fish-shell",
            "complete_variable",
            &["fish_wcstringutil::string_fuzzy_match_string"],
        ),
        (
            "atuin",
            "SearchState::recent",
            &["atuin_client::database::Sqlite::search_rows"],
        ),
        (
            "zola",
            "State::end_heading",
            &["utils::slugs::slugify_anchors"],
        ),
        (
            "resvg",
            "path::render",
            &[
                "resvg::path::fill_path, 2 call sites",
                "resvg::path::stroke_path, 2 call sites",
            ],
        ),
    ];
    for &(name, query, related) in prompts {
        let drawing = drawings.iter().find(|d| d.name == name).unwrap();
        if let Some(project) = &drawing.project {
            let link = page.el(&format!("#{name} p a"));
            link.attr("href", &format!("{name}.html#module={}", project.module));
            link.tap();
            page.el("h1 em").contains(&format!("::{}", project.module));
        } else {
            page.el(&format!("#{name} .drawing")).tap();
            page.el(&format!("#sheet[aria-label*='{name}']")).count(1);
        }
        page.el("#loading-map").count(0);
        page.el("#find").tap();
        page.search().fill(query);
        page.el("#lookup section button").at(0).tap();
        page.el(".toggle").tap();
        for label in related {
            page.el("#relations button").named(label).at(0).visible();
        }
        if name == "beacons" {
            page.button("Show signature").tap();
            page.el(".type-trace").text("Signature · 2 types");
            page.el("#relations").visible();
        }
        page.button("Zoom to traces").tap();
        page.el("#relations").visible();
        if name == "beacons" {
            page.el(".type-trace").visible();
        }
        page.el("#gallery-link").tap();
        page.el(&format!("#{name}")).in_view(0.);
    }
    page.offline(true).unwrap();
    page.file(&saved, "");
    page.el("#sheet[aria-label*='clock']").count(1);
    page.el("#gallery-link").count(0);
    page.el("#guide a[href^='guide.html']").count(0);
}

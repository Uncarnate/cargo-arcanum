use std::{
    collections::BTreeSet,
    fs,
    path::Path,
    process::{Command, Output},
};

use roxmltree::Document;
use tempfile::tempdir;

fn data<'a>(html: &'a str, id: &str) -> &'a str {
    html.split_once(&format!("id=\"{id}\">"))
        .unwrap()
        .1
        .split_once("</script>")
        .unwrap()
        .0
}

fn run(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cargo-arcanum"))
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap()
}

fn draw(dir: &Path, args: &[&str]) -> String {
    let result = run(dir, args);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    String::from_utf8(result.stdout).unwrap()
}

fn fails(dir: &Path, args: &[&str], message: &str) {
    let result = run(dir, args);
    let error = String::from_utf8_lossy(&result.stderr);
    assert!(!result.status.success() && result.stdout.is_empty());
    assert!(error.contains(message), "{error}");
}

fn render(source: &str) -> String {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("spell.rs"), source).unwrap();
    draw(dir.path(), &["arcanum", "spell.rs", "-o", "-"])
}

/// Compare the geometry inside a sigil, independently of its colour and position.
fn mark(svg: &str, kind: &str, label: &str) -> Vec<String> {
    let doc = Document::parse(svg).unwrap();
    let group = doc
        .descendants()
        .find(|g| {
            g.attribute("data-kind") == Some(kind)
                && g.first_element_child().and_then(|t| t.text()) == Some(label)
        })
        .unwrap_or_else(|| panic!("missing {kind} '{label}'"));
    let sigil = group
        .descendants()
        .find(|n| n.attribute("class") == Some("sigil"))
        .unwrap();
    let geometry: Vec<_> = sigil
        .descendants()
        .flat_map(|node| node.attributes())
        .filter(|attr| matches!(attr.name(), "d" | "transform" | "cx" | "cy" | "r"))
        .map(|attr| attr.value().to_owned())
        .collect();
    assert!(!geometry.is_empty());
    geometry
}

#[test]
fn the_two_euclids_share_a_name_and_an_operator() {
    let iterative = render(include_str!("../gallery/euclid/euclid.rs"));
    let recursive = render(include_str!("../gallery/recursive/recursive.rs"));
    assert!(iterative.contains("12 spokes in 12 points"));
    assert!(recursive.contains("10 spokes in 10 points"));
    for (kind, label) in [("operator", "%"), ("function", "gcd")] {
        assert_eq!(mark(&iterative, kind, label), mark(&recursive, kind, label));
    }
    mark(&iterative, "loop", "while");
    assert_eq!(
        mark(&recursive, "recursive call", "gcd"),
        mark(&recursive, "function", "gcd")
    );
    assert!(!iterative.contains(r#"data-kind="recursive call""#));
    assert!(!recursive.contains(r#"data-kind="loop""#));
}

#[test]
fn tide_shows_the_declared_variants_and_method_once_each() {
    let svg = render(include_str!("../gallery/automaton/automaton.rs"));
    let doc = Document::parse(&svg).unwrap();
    let labels: Vec<_> = doc
        .descendants()
        .filter_map(|g| Some((g.attribute("data-kind")?, g.first_element_child()?.text()?)))
        .collect();
    assert_eq!(
        labels,
        [
            ("enum", "Tide"),
            ("method", "advance"),
            ("variant", "Low"),
            ("variant", "Flood"),
            ("variant", "High"),
            ("variant", "Ebb"),
        ]
    );
    assert!(svg.contains("5 spokes in 5 points"));
}

#[test]
fn trivia_and_trailing_commas_do_not_move_the_stars() {
    let svg = render("fn orbit(moon:u32) -> u32 { moon * 2 }");
    let spaced =
        render("/// A moon\nfn orbit ( moon: u32, ) -> u32 {\n moon /* sky */ * 2 // night\n}");
    assert!(svg == spaced);
    assert!(svg == render("fn orbit(moon:u32) -> u32 { moon * 2 }"));
    let changed = render("fn orbit(moon:u32) -> u32 { moon * 3 }");
    assert!(svg != changed);
    assert_eq!(
        mark(&svg, "parameter", "moon"),
        mark(&changed, "parameter", "moon")
    );
}

#[test]
fn names_repeat_across_roles_but_renames_change_the_seal() {
    let a = render("fn pair(a: u32) -> u32 { a + a }");
    let n = render("fn pair(n: u32) -> u32 { n + n }");
    assert_eq!(mark(&a, "parameter", "a"), mark(&a, "reference", "a"));
    assert_ne!(mark(&a, "parameter", "a"), mark(&n, "parameter", "n"));
    assert_eq!(mark(&a, "function", "pair"), mark(&n, "function", "pair"));
}

#[test]
fn standalone_svg_embeds_one_font_and_keeps_curved_names_as_text() {
    use base64::{Engine, engine::general_purpose::STANDARD};

    let svg = render("fn lumière(été: u32) -> bool { été < 20 }");
    let doc = Document::parse(&svg).unwrap();
    let root = doc.root_element();
    assert_eq!(root.tag_name().name(), "svg");
    assert_eq!(root.attribute("width"), Some("2160"));
    let mut ids = BTreeSet::new();
    for node in root.descendants() {
        assert!(!matches!(
            node.tag_name().name(),
            "rect" | "script" | "image"
        ));
        if let Some(id) = node.attribute("id") {
            assert!(ids.insert(id));
        }
    }
    assert!(!ids.iter().any(|id| id.starts_with("glyph")));
    assert!(
        root.descendants()
            .any(|n| n.has_tag_name("textPath") && n.text() == Some("lumière"))
    );
    assert_eq!(svg.matches("data:font/ttf;base64,").count(), 1);
    let font = svg
        .split_once("data:font/ttf;base64,")
        .unwrap()
        .1
        .split_once(')')
        .unwrap()
        .0;
    assert_eq!(
        STANDARD.decode(font).unwrap(),
        include_bytes!("../assets/Almendra-Italic.ttf")
    );
    assert!(
        root.descendants()
            .any(|n| n.has_tag_name("metadata")
                && n.text().unwrap().contains("SIL OPEN FONT LICENSE"))
    );
    for node in root
        .descendants()
        .filter(|n| n.has_tag_name("use") || n.has_tag_name("textPath"))
    {
        let link = node
            .attribute(("http://www.w3.org/1999/xlink", "href"))
            .unwrap();
        assert!(ids.contains(link.strip_prefix('#').unwrap()));
    }
    for attribute in root.descendants().flat_map(|n| n.attributes()) {
        assert!(!attribute.value().contains("NaN") && !attribute.value().contains("inf"));
    }
    mark(&svg, "operator", "<");
}

#[test]
fn ink_is_transparent_and_wallpaper_supports_a_solid_background() {
    let dir = Path::new("gallery");
    let svg = draw(
        dir,
        &["quicksort/quicksort.rs", "--theme", "ink", "-o", "-"],
    );
    let doc = Document::parse(&svg).unwrap();
    for node in doc.descendants() {
        assert!(!node.has_tag_name("rect"));
        for attr in ["stroke", "fill"] {
            assert!(matches!(node.attribute(attr), None | Some("#000" | "none")));
        }
    }
    let svg = draw(
        dir,
        &[
            "automaton/automaton.rs",
            "--canvas",
            "wallpaper",
            "--background",
            "-o",
            "-",
        ],
    );
    let doc = Document::parse(&svg).unwrap();
    assert_eq!(doc.root_element().attribute("width"), Some("3840"));
    assert_eq!(doc.root_element().attribute("height"), Some("2160"));
    let background = doc.descendants().find(|n| n.has_tag_name("rect")).unwrap();
    assert_eq!(background.attribute("fill"), Some("#1e1e2e"));
}

#[test]
fn latte_translates_the_same_colours_in_svg_and_html() {
    let dir = tempdir().unwrap();
    let dir = dir.path();
    fs::write(dir.join("clock.rs"), "fn tick() { tock(); } fn tock() {}").unwrap();
    let latte = draw(
        dir,
        &["clock.rs", "--theme", "latte", "--background", "-o", "-"],
    );
    let svg = Document::parse(&latte).unwrap();
    let background = svg.descendants().find(|n| n.has_tag_name("rect")).unwrap();
    assert_eq!(background.attribute("fill"), Some("#eff1f5"));
    assert!(latte.contains(r##"fill="#4c4f69""##));
    assert!(latte.contains(r##"stroke="#df8e1d""##));

    draw(
        dir,
        &[
            "clock.rs",
            "--theme",
            "latte",
            "--background",
            "-o",
            "clock.html",
        ],
    );
    let html = fs::read_to_string(dir.join("clock.html")).unwrap();
    assert!(html.contains(r#"<html lang="en" class="latte">"#));
    let palette: serde_json::Value = serde_json::from_str(data(&html, "latte")).unwrap();
    let mut drawing = draw(dir, &["clock.rs", "--background", "-o", "-"]);
    for (dark, day) in palette.as_object().unwrap() {
        drawing = drawing.replace(dark, day.as_str().unwrap());
    }
    assert!(drawing == latte);
}

fn assert_offline_viewer(html: &str) {
    // The legend links to Arcanum. Opening a map needs no remote resources.
    let credit = format!(r#"<a href="{}""#, env!("CARGO_PKG_REPOSITORY"));
    assert!(html.contains(&credit));
    assert!(!html.contains("src="));
    assert!(!html.replacen(&credit, "", 1).contains("https://"));
}

#[test]
fn viewer_contains_the_whole_plate_without_network_or_source_literals() {
    let dir = tempdir().unwrap();
    let file = "fire&ice.rs";
    fs::write(
        dir.path().join(file),
        r#"fn fire() { let note = "hidden"; } fn ice() {}"#,
    )
    .unwrap();
    draw(dir.path(), &[file, "--canvas", "poster", "-o", "book.html"]);
    let html = fs::read_to_string(dir.path().join("book.html")).unwrap();
    let svg = draw(dir.path(), &[file, "--canvas", "poster", "-o", "-"]);
    assert!(html.contains(&svg) && html.contains("@media print"));
    assert!(html.contains("fire&amp;ice"));
    assert!(!svg.contains("hidden"));
    assert_offline_viewer(&html);
    assert!(!html.contains("__ARTWORK__") && !html.contains("__NAME__"));
}

#[test]
fn signatures_stop_at_the_body_and_keep_the_written_types() {
    let dir = tempdir().unwrap();
    let dir = dir.path();
    fs::write(
        dir.join("glass.rs"),
        r#"
        mod api {
            struct Lens;
            impl Lens {
                /// Hidden documentation.
                #[inline]
                pub(crate) async unsafe fn focus<'a, const N: usize>(
                    &'a mut self, #[cfg(test)] log: bool, /* a private comment */ mask: [u8; N],
                ) -> &'a mut Self where Self: Sized { let secret_value = 5; self }
                fn split(self) -> (u32,) { (0,) }
            }
            trait Open { fn open(&self); }
            extern "C" fn launch() {}
        }
    "#,
    )
    .unwrap();
    for view in ["constellation", "calls"] {
        draw(
            dir,
            &[
                "glass.rs",
                "--item",
                "api",
                "--view",
                view,
                "-o",
                "glass.html",
            ],
        );
        let html = fs::read_to_string(dir.join("glass.html")).unwrap();
        let key = if view == "calls" {
            "signatures"
        } else {
            "index"
        };
        let index: serde_json::Value = serde_json::from_str(data(&html, key)).unwrap();
        let rows = index.get("nodes").unwrap_or(&index).as_array().unwrap();
        let signature = |name: &str| {
            let row = rows.iter().find(|row| row[0] == name).unwrap();
            row.as_array().unwrap().last().unwrap().as_str().unwrap()
        };
        assert_eq!(
            signature("api::Lens::focus"),
            "pub(crate) async unsafe fn focus<'a, const N: usize>(&'a mut self, mask: [u8; N]) -> &'a mut Self where Self: Sized"
        );
        assert_eq!(signature("api::Lens::split"), "fn split(self) -> (u32,)");
        assert_eq!(signature("api::Open::open"), "fn open(&self)");
        assert_eq!(signature("api::launch"), r#"extern "C" fn launch()"#);
        assert!(!html.contains("Hidden documentation") && !html.contains("secret_value"));
    }
}

#[test]
fn tests_are_opt_in_for_source_files_and_nested_modules() {
    let dir = tempdir().unwrap();
    let dir = dir.path();
    fs::write(
        dir.join("sky.rs"),
        r#"
        mod tests { pub fn public_api() {} }
        #[cfg(feature = "test")] fn optional() {}
        #[cfg(any(test, feature = "mock"))] fn shared() {}
        #[cfg(not(test))] fn normal() {}
        #[test] fn unit() {}
        #[tokio::test(flavor = "current_thread")] async fn asynchronous() {}
        #[cfg(all(unix, test))] mod helpers { pub struct Fixture; }
        #[cfg(not(any(unix, not(test))))] fn nested() {}
        #[cfg(any(test, false))] fn boolean() {}
        #[cfg_attr(not(test), cfg(test))] fn conditional() {}
        fn hidden() { #![cfg(test)] }
        mod inline { #![cfg(test)] fn inside() {} }
        mod outside;
    "#,
    )
    .unwrap();
    fs::write(dir.join("outside.rs"), "#![cfg(test)] fn outside() {}").unwrap();
    assert_eq!(
        draw(dir, &["sky.rs", "--list"]),
        "sky\nsky::normal\nsky::optional\nsky::shared\nsky::tests\nsky::tests::public_api\n"
    );
    let all = draw(dir, &["sky.rs", "--tests", "--list"]);
    for path in [
        "normal",
        "unit",
        "asynchronous",
        "helpers::Fixture",
        "nested",
        "boolean",
        "conditional",
        "hidden",
        "inline::inside",
        "outside::outside",
    ] {
        assert!(all.contains(&format!("sky::{path}\n")), "{all}");
    }
    fails(dir, &["sky.rs", "-i", "unit"], "no item");
    fails(dir, &["outside.rs", "--list"], "--tests");
    assert_eq!(draw(dir, &["outside.rs", "--list", "--tests"]), "outside\n");

    fs::write(
        dir.join("night.rs"),
        r#"#[cfg(test)] #[path="absent.rs"] mod fixtures; fn star() {}"#,
    )
    .unwrap();
    assert_eq!(draw(dir, &["night.rs", "--list"]), "star\n");
}

#[test]
fn selection_respects_inline_modules_impls_and_path_overrides() {
    let dir = tempdir().unwrap();
    let dir = dir.path();
    fs::write(
        dir.join("root.rs"),
        r#"
        mod left { pub fn glow() {} }
        #[path="dusk.rs"] mod right;
        impl Star { fn rise(&self) {} }
        struct Star;
    "#,
    )
    .unwrap();
    fs::write(dir.join("dusk.rs"), "pub fn glow() {}").unwrap();
    let paths = draw(dir, &["root.rs", "--list"]);
    assert_eq!(
        paths.lines().collect::<Vec<_>>(),
        [
            "root",
            "root::Star",
            "root::Star::rise",
            "root::left",
            "root::left::glow",
            "root::right",
            "root::right::glow"
        ]
    );
    fails(dir, &["root.rs", "-i", "glow"], "ambiguous");
    fails(dir, &["root.rs", "-i", "sun"], "--list");
    let subset = draw(dir, &["root.rs", "-i", "right::glow", "-o", "-"]);
    let standalone = draw(dir, &["dusk.rs", "-o", "-"]);
    assert!(subset.contains(">root::right::glow</text>"));
    assert!(standalone.contains(">glow</text>"));
    assert_eq!(
        mark(&subset, "function", "glow"),
        mark(&standalone, "function", "glow")
    );
    let method = draw(
        dir,
        &["root.rs", "-i", "rise", "--view", "calls", "-o", "-"],
    );
    assert!(method.contains(">root::Star::rise</text>"));
}

#[test]
fn even_duplicate_trait_methods_are_selectable() {
    let temp = tempdir().unwrap();
    let dir = temp.path();
    fs::write(
        dir.join("book.rs"),
        r#"
        struct Book;
        impl Display for Book { fn fmt(&self) { render(); } }
        impl Debug for Book { fn fmt(&self) { inspect(); } }
    "#,
    )
    .unwrap();
    let paths = draw(dir, &["book.rs", "--list"]);
    assert!(paths.contains("Book::fmt@1\nBook::fmt@2"));
    fails(dir, &["book.rs", "-i", "fmt"], "ambiguous");
    let second = draw(dir, &["book.rs", "-i", "fmt@2", "-o", "-"]);
    mark(&second, "call", "inspect");
    assert!(!second.contains("render"));

    draw(dir, &["book.rs", "--view", "calls", "-o", "book.html"]);
    let html = fs::read_to_string(dir.join("book.html")).unwrap();
    let types: serde_json::Value = serde_json::from_str(data(&html, "types")).unwrap();
    assert_eq!(
        types["Book"]["methods"],
        serde_json::json!([["Book::fmt@1", 0], ["Book::fmt@2", 1]])
    );
    assert!(html.contains("<desc>impl Display for Book</desc>"));
    assert!(html.contains("<desc>impl Debug for Book</desc>"));
}

#[test]
fn types_are_searchable_without_adding_call_nodes() {
    use serde_json::{Value, json};
    let dir = tempdir().unwrap();
    let dir = dir.path();
    fs::write(
        dir.join("lib.rs"),
        r#"
        mod sky {
            struct Data { value: usize }
            impl Lens { fn look() {} }
            struct Lens;
            impl crate::Focus<u32> for Lens {
                type Output = i32;
                const MESSAGE: &str = "hidden message";
                fn adjust() { Self::look(); }
            }
            trait Read { fn read(&self); }
            enum Colour { Blue }
            type Width = u32;
            union Shape { i: u64 }
        }
        struct Outside;
    "#,
    )
    .unwrap();
    draw(
        dir,
        &[
            "lib.rs",
            "--item",
            "sky",
            "--view",
            "constellation",
            "-o",
            "types.html",
        ],
    );
    let html = fs::read_to_string(dir.join("types.html")).unwrap();
    let types: Value = serde_json::from_str(data(&html, "types")).unwrap();
    assert_eq!(types.as_object().unwrap().len(), 6);
    assert_eq!(
        types["sky::Data"],
        json!({"kind":"struct", "impls":[], "methods":[]})
    );
    assert_eq!(
        types["sky::Lens"],
        json!({
            "kind":"struct",
            "impls":["impl Lens", "impl crate::Focus for Lens"],
            "methods":[["sky::Lens::adjust",1],["sky::Lens::look",0]]
        })
    );
    assert_eq!(
        types["sky::Read"]["methods"],
        json!([["sky::Read::read", null]])
    );
    for (name, kind) in [
        ("sky::Width", "type"),
        ("sky::Colour", "enum"),
        ("sky::Shape", "union"),
    ] {
        assert_eq!(types[name]["kind"], kind);
    }
    let index: Value = serde_json::from_str(data(&html, "index")).unwrap();
    assert_eq!(index["nodes"].as_array().unwrap().len(), 3);
    assert!(!index.to_string().contains("Data"));
    assert!(data(&html, "drawing").contains(r#"data-trace="0 1" data-count="1""#));
    assert!(!html.contains("hidden message"));

    // Even a portrait with no call graph has a Types list.
    draw(dir, &["lib.rs", "-i", "sky::Data", "-o", "data.html"]);
    let html = fs::read_to_string(dir.join("data.html")).unwrap();
    let selected: Value = serde_json::from_str(data(&html, "types")).unwrap();
    assert_eq!(selected, json!({"sky::Data": types["sky::Data"]}));
}

#[test]
fn an_impl_can_link_to_a_declaration_in_another_module() {
    let dir = tempdir().unwrap();
    let dir = dir.path();
    fs::write(
        dir.join("lib.rs"),
        r#"
        mod shape { pub struct Lens; }
        mod other { struct Lens; }
        mod optics {
            use super::shape::Lens;
            impl Lens { pub fn polish(&self) {} }
        }
        fn clean(lens: shape::Lens) { lens.polish(); }
    "#,
    )
    .unwrap();
    draw(
        dir,
        &[
            "lib.rs",
            "--item",
            "clean",
            "--view",
            "calls",
            "-o",
            "lens.html",
        ],
    );
    let html = fs::read_to_string(dir.join("lens.html")).unwrap();
    let types: serde_json::Value = serde_json::from_str(data(&html, "types")).unwrap();
    assert_eq!(types["optics::Lens"]["declaration"], "shape::Lens");
    assert_eq!(types["shape::Lens"]["kind"], "struct");
    assert_eq!(types["optics::Lens"]["kind"], "impl");
    assert!(types.get("other::Lens").is_none());
}

#[test]
fn direct_recursive_calls_are_distinct_from_other_receivers() {
    let dir = tempdir().unwrap();
    fs::write(
        dir.path().join("lib.rs"),
        r#"
        struct Tree;
        impl Tree {
            fn walk(&self) { self.walk(); other.walk(); }
            fn grow() { Self::grow(); neighbour::grow(); }
        }
    "#,
    )
    .unwrap();
    for method in ["walk", "grow"] {
        let svg = draw(dir.path(), &["lib.rs", "-i", method, "-o", "-"]);
        mark(&svg, "recursive call", method);
        mark(&svg, "call", method);
    }
}

#[test]
fn sparse_and_crowded_seals_fit_the_same_canvas() {
    for count in [0, 1, 2, 9, 14, 220] {
        let bindings: String = (0..count).map(|i| format!("let x{i} = {i};")).collect();
        let svg = render(&format!("fn stars() {{ {bindings} }}"));
        let doc = Document::parse(&svg).unwrap();
        let bindings = doc
            .descendants()
            .filter(|node| node.attribute("data-kind") == Some("binding"));
        assert_eq!(bindings.count(), count);
        assert!(!svg.contains("NaN") && !svg.contains("inf"));
    }
}

#[test]
fn the_font_license_is_available_outside_a_cargo_project() {
    let dir = tempdir().unwrap();
    let license = draw(dir.path(), &["--font-license"]);
    assert!(license.contains("Ana Sanfelippo"));
    assert!(license.contains("SIL OPEN FONT LICENSE Version 1.1"));
}

#[test]
fn cargo_writes_an_offline_map_by_default_and_svg_on_request() {
    let dir = tempdir().unwrap();
    let dir = dir.path();
    fs::create_dir(dir.join("src")).unwrap();
    fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname = 'clock'\nversion = '0.1.0'\nedition = '2024'\n",
    )
    .unwrap();
    fs::write(
        dir.join("src/lib.rs"),
        include_str!("../gallery/clock/clock.rs"),
    )
    .unwrap();

    // Cargo passes the subcommand itself as the first argument.
    assert!(draw(dir, &["arcanum"]).is_empty());
    let html = fs::read_to_string(dir.join("arcanum.html")).unwrap();
    assert!(html.starts_with("<!doctype html>"));
    assert!(data(&html, "index").contains("dial::hands::hour"));
    assert!(!dir.join("arcanum.svg").exists());

    draw(dir, &["-o", "clock.svg"]);
    let svg = fs::read_to_string(dir.join("clock.svg")).unwrap();
    assert_eq!(svg, draw(dir, &["-o", "-"]));
    let doc = Document::parse(&svg).unwrap();
    assert!(doc.root_element().has_tag_name("svg"));
}

#[test]
fn bad_inputs_fail_without_overwriting_source_or_an_existing_drawing() {
    let dir = tempdir().unwrap();
    let dir = dir.path();
    fs::write(dir.join("a.rs"), "fn valid() {}").unwrap();
    fails(dir, &["a.rs", "-o", "a.rs"], ".svg");
    assert_eq!(
        fs::read_to_string(dir.join("a.rs")).unwrap(),
        "fn valid() {}"
    );
    fs::write(dir.join("arcanum.html"), "keep").unwrap();
    fs::write(dir.join("bad.rs"), "\nfn broken( {").unwrap();
    fails(dir, &["bad.rs"], "bad.rs:2");
    fails(dir, &["a.rs", "--workspace"], "cannot be used with");
    fs::write(dir.join("cycle.rs"), "#[path=\"cycle.rs\"] mod nested;").unwrap();
    fails(dir, &["cycle.rs"], "cyclic module");
    assert_eq!(
        fs::read_to_string(dir.join("arcanum.html")).unwrap(),
        "keep"
    );
}

#[test]
fn integration_tests_keep_the_library_importable_when_names_collide() {
    let dir = tempdir().unwrap();
    let dir = dir.path();
    fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname='fixture-test'\nversion='0.1.0'\nedition='2024'\n[lib]\npath='lib.rs'",
    )
    .unwrap();
    fs::write(dir.join("lib.rs"), "pub fn shine() {}").unwrap();
    fs::create_dir(dir.join("tests")).unwrap();
    fs::write(
        dir.join("tests/fixture.rs"),
        "#[test] fn outside() { fixture_test::shine() }",
    )
    .unwrap();
    assert_eq!(
        draw(dir, &["--list"]),
        "fixture_test\nfixture_test::shine\n"
    );
    let map = draw(dir, &["--tests", "-o", "-"]);
    assert!(map.contains("fixture_test_2::outside → fixture_test::shine × 1"));
}

#[test]
fn cargo_obeys_workspace_selection_and_keeps_library_and_binary_distinct() {
    let temp = tempdir().unwrap();
    let dir = temp.path();
    let write = |file: &str, code: &str| {
        let path = dir.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, code).unwrap();
    };
    write(
        "Cargo.toml",
        r#"
        [workspace]
        resolver = "3"
        members = ["comet-trail", "dust", "sky"]
        default-members = ["comet-trail"]
    "#,
    );
    for member in ["comet-trail", "dust", "sky"] {
        let deps = match member {
            "comet-trail" => {
                "[dependencies]\ndust = { path = \"../dust\" }\nsky = { path = \"../sky\" }"
            }
            "sky" => "[dependencies]\ndust = { path = \"../dust\" }",
            _ => "",
        };
        write(
            &format!("{member}/Cargo.toml"),
            &format!(
                r#"
            [package]
            name = "{member}"
            edition = "2024"
            version = "0.1.0"
            {deps}
        "#
            ),
        );
    }
    write(
        "dust/src/lib.rs",
        "pub enum Ice { Water, Methane } pub fn sparkle() {}",
    );
    write("sky/src/lib.rs", "pub extern crate dust as grains;");
    write(
        "comet-trail/src/main.rs",
        "fn main() { dust::sparkle(); sky::grains::sparkle(); }",
    );
    write("comet-trail/src/lib.rs", "mod head;");
    write("comet-trail/src/head.rs", "mod tail;");
    write("comet-trail/src/head/tail/mod.rs", "fn linger() {}");
    // Use deliberately invalid syntax in targets that should never be read.
    write("comet-trail/examples/ignored.rs", "fn bad(");
    write("comet-trail/benches/ignored.rs", "fn bad(");
    write(
        "comet-trail/tests/comet-trail.rs",
        "#[test] fn bright() { dust::sparkle() }",
    );
    write("comet-trail/build.rs", "fn bad(");
    let paths = draw(dir, &["--list"]);
    assert!(paths.contains("comet_trail::comet_trail::head::tail::linger"));
    assert!(paths.contains("comet_trail::comet_trail_bin::main"));
    assert!(!paths.contains("bright"));
    assert!(!paths.contains("dust"));
    let all = draw(dir, &["--workspace", "--list"]);
    let name = dir.file_name().unwrap().to_str().unwrap();
    assert!(all.contains(&format!("{name}::dust::Ice")) && all.contains("::linger"));
    let one = draw(
        dir,
        &["-p", "dust", "--manifest-path", "Cargo.toml", "--list"],
    );
    assert_eq!(one, "dust\ndust::Ice\ndust::sparkle\n");
    let map = draw(dir, &["--workspace", "--view", "constellation", "-o", "-"]);
    assert!(map.contains(&format!("<title>{name} · Arcanum</title>")));
    assert!(map.contains(">3 packages · "));
    assert_eq!(map.matches(r#"data-kind="package""#).count(), 1);
    assert_eq!(map.matches(r#"data-kind="crate""#).count(), 2);
    // The package contains both its library and its binary.
    assert_eq!(map.matches(r#"class="crate-frame""#).count(), 6); // includes the key
    assert_eq!(map, draw(&dir.join("sky"), &["--workspace", "-o", "-"]));
    assert!(map.contains(r#"data-from="comet_trail" data-to="dust" data-count="2""#));
    assert!(map.contains("comet_trail::comet_trail_bin::main → dust::sparkle × 2"));
    assert!(!map.contains(r#"data-to="sky""#));
    let tested = draw(dir, &["--workspace", "--tests", "-o", "-"]);
    assert!(tested.contains("comet_trail::comet_trail_test::bright → dust::sparkle × 1"));
    assert!(tested.contains("comet_trail::comet_trail_bin::main → dust::sparkle × 2"));
    fails(dir, &["-p", "missing"], "not in this workspace");
    assert!(!dir.join("target").exists());

    // A named root gives the workspace its title even when that package
    // isn't selected by default.
    write("src/lib.rs", "pub fn orbit() {}");
    write(
        "Cargo.toml",
        r#"
        [package]
        name = "night-sky"
        version = "0.1.0"
        edition = "2024"
        [workspace]
        members = ["comet-trail", "dust", "sky"]
        default-members = ["sky", "dust"]
    "#,
    );
    let selected = draw(dir, &["--list"]);
    assert!(selected.contains("night-sky::dust::Ice"));
    assert!(!selected.contains("::orbit"));
    let all = draw(dir, &["--workspace", "--list"]);
    assert!(all.contains("night-sky::night_sky::orbit"));
}

#[test]
fn workspace_cover_keeps_calls_between_adjacent_packages_visible() {
    let tmp = tempdir().unwrap();
    let dir = tmp.path();
    fs::write(
        dir.join("Cargo.toml"),
        "[workspace]\nmembers=['stars/*']\nresolver='3'",
    )
    .unwrap();
    for i in 0..135 {
        let path = dir.join(format!("stars/s{i:02}"));
        fs::create_dir_all(path.join("src")).unwrap();
        let deps = if i == 0 {
            "[dependencies]\ns01 = {path='../s01'}"
        } else {
            ""
        };
        fs::write(
            path.join("Cargo.toml"),
            format!("[package]\nname='s{i:02}'\nversion='0.1.0'\nedition='2024'\n{deps}"),
        )
        .unwrap();
        let call = if i == 0 { "s01::shine();" } else { "" };
        fs::write(
            path.join("src/lib.rs"),
            format!("pub fn shine() {{ {call} }}"),
        )
        .unwrap();
    }
    let svg = draw(dir, &["--workspace", "-o", "-"]);
    assert_eq!(svg.matches("data-functions=").count(), 135);
    assert_eq!(svg.matches(r#"data-kind="crate""#).count(), 135);
    assert!(svg.contains(">135 crates · "));
    assert!(svg.contains(r#"data-from="s00" data-to="s01" data-count="1""#));
}

#[test]
fn the_offline_map_draws_every_function_and_call_once_across_zoom_levels() {
    use base64::{Engine, engine::general_purpose::STANDARD};
    use miniz_oxide::inflate::decompress_to_vec_zlib;
    use serde_json::Value;

    let dir = tempdir().unwrap();
    let dir = dir.path();
    let mut code =
        String::from("mod art { pub mod glyph { pub fn draw() { shade(); } fn shade() {} }");
    for i in 0..135 {
        code.push_str(&format!(
            "fn write_{i}() {{ glyph::draw(); glyph::draw(); }}"
        ));
    }
    code.push_str("} fn main() { art::glyph::draw(); }");
    fs::write(dir.join("lib.rs"), code).unwrap();
    draw(dir, &["lib.rs", "-o", "book.html"]);
    let html = fs::read_to_string(dir.join("book.html")).unwrap();
    let index: Value = serde_json::from_str(data(&html, "index")).unwrap();
    let regions = index["regions"].as_array().unwrap();
    let nodes = index["nodes"].as_array().unwrap();
    assert_eq!(index["prefix"], "lib::");
    assert_eq!(html.matches("data:font/ttf;base64,").count(), 1);
    assert_eq!(nodes.len(), 138);
    let cover = Document::parse(data(&html, "drawing").trim()).unwrap();
    let count = |attr| {
        cover
            .descendants()
            .filter(|n| n.has_attribute(attr))
            .count()
    };
    assert_eq!(count("data-mini"), 2);
    assert_eq!(count("data-ray"), 137);
    assert_eq!(count("data-wave"), 1); // Only main is outside the child map.
    assert_eq!(count("data-trace"), 136);
    assert_eq!(count("data-crossing"), 0);
    assert_eq!(count("data-lead"), 1);
    assert!(!html.contains("Show function ring"));
    assert!(!html.contains("Show child map"));
    // The index knows every band, including numbered groups in a large
    // flat module. Only art has an interior to load. Its child dials reuse
    // the 136 routes from the cover and add just the call to shade.
    let mut slots = vec![0; regions.len() + 1];
    for node in nodes {
        let id = node[1].as_u64().unwrap() as usize;
        slots[id] += 1;
        assert!(id > 0 && slots[id] <= 48);
        let path = regions[id - 1][1].as_str().unwrap();
        match node[0].as_str().unwrap() {
            "main" => assert_eq!(path, "crate"),
            "art::glyph::draw" | "art::glyph::shade" => assert_eq!(path, "art::glyph"),
            _ => assert!(path.starts_with("art::self · ")),
        }
    }
    for (i, region) in regions.iter().enumerate() {
        assert!((region[0].as_u64().unwrap() as usize) <= i);
    }
    assert_eq!(
        html.matches(r#"type="application/octet-stream""#).count(),
        1
    );
    let art = regions
        .iter()
        .position(|region| region[1] == "art")
        .unwrap()
        + 1;
    let compressed = STANDARD
        .decode(data(&html, &format!("layer-{art}")))
        .unwrap();
    let svg = String::from_utf8(decompress_to_vec_zlib(&compressed).unwrap()).unwrap();
    assert!(!svg.contains("data:font/ttf") && !svg.contains("data-crossing"));
    let detail = Document::parse(&svg).unwrap();
    let mut drawn = BTreeSet::new();
    let mut calls = std::collections::BTreeMap::new();
    for doc in [&cover, &detail] {
        for item in doc.descendants() {
            if item.attribute("data-kind") == Some("member") {
                assert!(drawn.insert(item.first_element_child().unwrap().text().unwrap()));
            }
            if let Some(pair) = item.attribute("data-trace") {
                assert!(
                    calls
                        .insert(pair, item.attribute("data-count").unwrap())
                        .is_none()
                );
            }
        }
    }
    assert_eq!(
        drawn,
        nodes.iter().map(|n| n[0].as_str().unwrap()).collect()
    );
    assert_eq!(calls.len(), 137);
    let id = |name: &str| nodes.iter().position(|n| n[0] == name).unwrap();
    let draw = id("art::glyph::draw");
    let shade = id("art::glyph::shade");
    for (from, node) in nodes.iter().enumerate() {
        let (to, count) = match node[0].as_str().unwrap() {
            "art::glyph::shade" => continue,
            "art::glyph::draw" => (shade, "1"),
            "main" => (draw, "1"),
            _ => (draw, "2"),
        };
        assert_eq!(calls[format!("{from} {to}").as_str()], count);
    }
    assert_offline_viewer(&html);
    assert!(!html.contains("__INDEX__") && !html.contains("__SCRIPT__"));
}

#[test]
#[cfg(unix)]
fn the_viewer_treats_source_names_as_text_even_in_the_navigation_index() {
    let dir = tempdir().unwrap();
    let dir = dir.path();
    let file = "a<script>__INDEX__&b.rs";
    fs::write(dir.join(file), "mod moon { fn glow() {} }").unwrap();
    draw(dir, &[file, "--view", "constellation", "-o", "moon.html"]);
    let html = fs::read_to_string(dir.join("moon.html")).unwrap();
    assert_eq!(html.matches("<script>").count(), 1);
    assert!(html.contains("a&lt;script&gt;__INDEX__&amp;b"));
    assert!(html.contains(r#"a\u003cscript>__INDEX__&b"#));
}

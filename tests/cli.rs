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

fn layer(html: &str, id: usize) -> String {
    use base64::{Engine, engine::general_purpose::STANDARD};
    use miniz_oxide::inflate::decompress_to_vec_zlib;

    let bytes = STANDARD.decode(data(html, &format!("layer-{id}"))).unwrap();
    String::from_utf8(decompress_to_vec_zlib(&bytes).unwrap()).unwrap()
}

fn command(dir: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_cargo-arcanum"));
    command
        .current_dir(dir)
        .env_remove("CARGO_TERM_COLOR")
        .env_remove("CLICOLOR_FORCE")
        .env_remove("FORCE_COLOR");
    command
}

fn run(dir: &Path, args: &[&str]) -> Output {
    command(dir).args(args).output().unwrap()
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
fn a_single_function_stays_on_its_module_ring() {
    let svg = render("fn orbit() { let secret = 1 + 2; }");
    assert!(svg.contains(">1 circle · 1 fn</text>"));
    assert!(svg.contains("1 spoke in 4 points"));
    assert!(!svg.contains("secret"));
    mark(&svg, "member", "orbit");
    let pair = render("fn orbit() {} fn moon() { orbit(); }");
    assert_eq!(
        mark(&svg, "member", "orbit"),
        mark(&pair, "member", "orbit")
    );
    assert_ne!(
        mark(&pair, "member", "orbit"),
        mark(&pair, "member", "moon")
    );
}

#[test]
fn the_mark_beside_a_module_name_uses_the_same_spelling_as_a_function() {
    let svg = render("mod moon { pub fn moon() {} } mod sun { pub fn moon() {} }");
    let doc = Document::parse(&svg).unwrap();
    let mut labels = BTreeSet::new();
    for label in doc
        .descendants()
        .filter(|n| n.attribute("class") == Some("inscription"))
    {
        let name = label
            .descendants()
            .find(|n| n.has_tag_name("textPath"))
            .unwrap();
        let mark = label
            .descendants()
            .find(|n| n.attribute("class") == Some("sigil"))
            .unwrap();
        let ink = mark
            .descendants()
            .find_map(|n| n.attribute("stroke"))
            .unwrap();
        assert_eq!(name.parent_element().unwrap().attribute("fill"), Some(ink));
        labels.insert(name.text().unwrap());
    }
    assert_eq!(labels, BTreeSet::from(["moon", "sun"]));
    assert_eq!(
        mark(&svg, "module", "moon"),
        mark(&svg, "member", "sun::moon")
    );
    assert_ne!(mark(&svg, "module", "sun"), mark(&svg, "module", "moon"));
}

#[test]
fn standalone_svg_keeps_the_methods_and_type_name_on_one_dial() {
    let svg = render("enum Tide { Low, High } impl Tide { fn advance(self) {} }");
    let doc = Document::parse(&svg).unwrap();
    let labels: Vec<_> = doc
        .descendants()
        .filter_map(|g| Some((g.attribute("data-kind")?, g.first_element_child()?.text()?)))
        .collect();
    assert_eq!(
        labels,
        [
            ("module", "spell.rs"),
            ("owner", "Tide"),
            ("member", "Tide::advance")
        ]
    );
    assert!(svg.contains("<desc>impl Tide</desc>"));
}

#[test]
fn even_a_single_type_has_one_frame_and_one_address_in_the_viewer() {
    use serde_json::{Value, json};

    let dir = tempdir().unwrap();
    // A type must stay together, whatever its method count.
    for count in [1, 75] {
        let mut source = String::from("pub struct Tide; impl Tide {");
        for i in 0..count {
            source.push_str(&format!("fn advance_{i}() {{}}"));
        }
        source.push('}');
        fs::write(dir.path().join("sea.rs"), source).unwrap();
        draw(dir.path(), &["sea.rs", "-o", "sea.html"]);
        let html = fs::read_to_string(dir.path().join("sea.html")).unwrap();
        let index: Value = serde_json::from_str(data(&html, "index")).unwrap();
        assert_eq!(index["regions"], json!([[0, "sea.rs"], [1, "Tide"]]));
        let nodes = index["nodes"].as_array().unwrap();
        assert_eq!(nodes.len(), count);
        assert!(nodes.iter().all(|n| n[1] == 2));
        let cover = data(&html, "drawing");
        assert_eq!(cover.matches(r#"class="type-frame""#).count(), 1);
        assert_eq!(cover.matches("data-ray=").count(), count);
        let methods = layer(&html, 1);
        assert_eq!(methods.matches("data-wave=").count(), count);
        assert!(!methods.contains(r#"data-kind="owner""#));
    }
}

#[test]
fn a_scoped_map_keeps_the_selected_circle_and_its_children() {
    use serde_json::{Value, json};

    let dir = tempdir().unwrap();
    fs::write(
        dir.path().join("test.rs"),
        "mod dial {
            fn angle() {}
            mod hands { fn hour() { super::angle() } }
            struct Hand;
            impl Hand { fn move_to(&self) {} }
            struct Face;
        }",
    )
    .unwrap();
    let map = |name: &str| {
        draw(
            dir.path(),
            &[
                "test.rs",
                "--item",
                name,
                "--view",
                "constellation",
                "-o",
                "map.html",
            ],
        );
        let html = fs::read_to_string(dir.path().join("map.html")).unwrap();
        let index: Value = serde_json::from_str(data(&html, "index")).unwrap();
        (html, index)
    };
    let (html, index) = map("dial");
    let regions = index["regions"].as_array().unwrap();
    assert_eq!(regions[0], json!([0, "dial"]));
    assert_eq!(regions.len(), 4);
    for name in ["hands", "Hand", "Face"] {
        assert!(regions.contains(&json!([1, format!("dial::{name}")])));
    }
    assert!(data(&html, "drawing").contains(r#"data-mini=""><title>dial::hands</title>"#));
    for name in ["Hand", "move_to"] {
        let (html, index) = map(name);
        assert_eq!(index["regions"], json!([[0, "dial::Hand"]]));
        assert!(data(&html, "drawing").contains(r#"class="type-frame""#));
    }
    let (html, index) = map("angle");
    assert_eq!(index["regions"], json!([[0, "dial"]]));
    assert_eq!(index["nodes"].as_array().unwrap().len(), 1);
    assert!(!data(&html, "drawing").contains("dial::Face"));
}

#[test]
fn selecting_a_methodless_type_draws_its_frame_without_a_fake_function() {
    use serde_json::{Value, json};

    let dir = tempdir().unwrap();
    let dir = dir.path();
    fs::write(
        dir.join("sky.rs"),
        "mod sky { pub struct Point; pub trait Marker {} }",
    )
    .unwrap();
    for (name, frame) in [("Point", "type-frame"), ("Marker", "trait-frame")] {
        draw(dir, &["sky.rs", "--item", name, "-o", "mark.html"]);
        let html = fs::read_to_string(dir.join("mark.html")).unwrap();
        let index: Value = serde_json::from_str(data(&html, "index")).unwrap();
        assert_eq!(index["regions"], json!([[0, format!("sky::{name}")]]));
        assert_eq!(index["nodes"], json!([]));
        let svg = draw(dir, &["sky.rs", "--item", name, "-o", "-"]);
        for drawing in [data(&html, "drawing"), &svg] {
            assert!(drawing.contains(frame));
            assert!(!drawing.contains("data-wave="));
            assert!(!drawing.contains("data-trace="));
        }
        fails(
            dir,
            &["sky.rs", "--view", "calls", "--item", name],
            "no functions to draw",
        );
    }
}

#[test]
fn free_functions_keep_their_own_sigils_with_or_without_siblings() {
    let dir = tempdir().unwrap();
    for (count, sibling) in [
        (1, ""),
        (2, "struct Marker;"),
        (48, "mod other { fn helper() {} }"),
        (49, ""),
    ] {
        let mut code = String::from("mod outer { mod inner {");
        for i in 0..count {
            code.push_str(&format!("fn ping_{i}() {{}}"));
        }
        code.push_str("} ");
        code.push_str(sibling);
        code.push('}');
        fs::write(dir.path().join("test.rs"), code).unwrap();
        draw(dir.path(), &["test.rs", "-o", "test.html"]);
        let html = fs::read_to_string(dir.path().join("test.html")).unwrap();
        let cover = data(&html, "drawing");
        assert!(cover.contains(r#"data-mini=""><title>outer::inner</title>"#));
        assert!(!cover.contains(r#"data-kind="child""#));
        let inside = layer(&html, 1);
        let doc = Document::parse(&inside).unwrap();
        let inner = doc
            .descendants()
            .find(|n| {
                n.attribute("data-kind") == Some("module")
                    && n.first_element_child().unwrap().text() == Some("inner")
            })
            .unwrap();
        let functions: Vec<_> = inner
            .descendants()
            .filter(|n| n.attribute("data-kind") == Some("member"))
            .collect();
        assert_eq!(functions.len(), count);
        for f in functions {
            assert!(f.attribute("data-radius").unwrap().parse::<f64>().unwrap() > 0.);
            assert!(f.descendants().any(|n| n.has_attribute("data-wave")));
        }
        // A free function is complete in the enclosing layer.
        assert_eq!(
            html.matches(r#"type="application/octet-stream""#).count(),
            1
        );
    }
}

#[test]
fn a_long_file_stays_in_one_module_on_the_map() {
    let dir = tempdir().unwrap();
    let source: String = (0..49).map(|i| format!("fn ping_{i}() {{}}")).collect();
    fs::write(dir.path().join("radio.rs"), source).unwrap();
    draw(dir.path(), &["radio.rs", "-o", "radio.html"]);
    let html = fs::read_to_string(dir.path().join("radio.html")).unwrap();
    let index: serde_json::Value = serde_json::from_str(data(&html, "index")).unwrap();
    assert_eq!(index["regions"], serde_json::json!([[0, "radio.rs"]]));
    let cover = data(&html, "drawing");
    assert_eq!(cover.matches("data-wave=").count(), 49);
    assert_eq!(cover.matches(r#"data-kind="module""#).count(), 1);

    let sheet = draw(dir.path(), &["radio.rs", "--view", "calls", "-o", "-"]);
    assert_eq!(sheet.matches(r#"data-kind="module""#).count(), 2);
}

#[test]
fn a_small_parent_keeps_a_path_to_a_nested_type() {
    let dir = tempdir().unwrap();
    for methods in ["", "impl Lens { fn focus() {} }"] {
        let source = format!(
            "mod camera {{
                pub fn run() {{ optics::capture(); }}
                mod optics {{ pub fn capture() {{}} pub struct Lens; {methods} }}
            }}"
        );
        fs::write(dir.path().join("scene.rs"), source).unwrap();
        draw(dir.path(), &["scene.rs", "-o", "scene.html"]);
        let html = fs::read_to_string(dir.path().join("scene.html")).unwrap();
        let index: serde_json::Value = serde_json::from_str(data(&html, "index")).unwrap();
        assert_eq!(
            index["regions"],
            serde_json::json!([
                [0, "camera"],
                [1, "camera::optics"],
                [2, "camera::optics::Lens"]
            ])
        );
        let parent = data(&html, "drawing");
        assert_eq!(parent.matches("data-trace=").count(), 1);
        assert_eq!(layer(&html, 1).matches(r#"class="type-frame""#).count(), 1);
        let lens = layer(&html, 2);
        assert_eq!(
            lens.matches("data-wave=").count(),
            usize::from(!methods.is_empty())
        );
    }
}

#[test]
fn narrow_type_bands_wrap_paths_without_adding_spokes() {
    let mut source = String::from(
        "mod witness_gen {
            struct Point;
            struct WitnessExecutionClassification;
            mod script { struct DependencyProfile; pub fn run() {} }",
    );
    for i in 0..45 {
        source.push_str(&format!("fn check_{i}() {{}}"));
    }
    source.push('}');
    let svg = render(&source);
    let doc = Document::parse(&svg).unwrap();
    let rows = |path: &str| {
        let band = doc
            .descendants()
            .find(|n| {
                n.attribute("data-kind") == Some("owner")
                    && n.first_element_child().and_then(|t| t.text()) == Some(path)
            })
            .unwrap();
        band.descendants()
            .filter(|n| n.has_tag_name("textPath"))
            .map(|n| n.text().unwrap())
            .collect::<Vec<_>>()
    };
    assert_eq!(rows("witness_gen::Point"), ["Point"]);
    assert_eq!(
        rows("witness_gen::WitnessExecutionClassification"),
        ["Witness", "Execution", "Classification"]
    );
    assert_eq!(
        rows("witness_gen::script::DependencyProfile"),
        ["script::", "Dependency", "Profile"]
    );
    assert_eq!(svg.matches("data-wave=").count(), 46);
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
        mark(&svg, "member", "orbit"),
        mark(&changed, "member", "orbit")
    );
}

#[test]
fn standalone_svg_embeds_one_font_and_keeps_curved_names_as_text() {
    use base64::{Engine, engine::general_purpose::STANDARD};

    let svg = render("mod lumière { fn jour(été: u32) -> bool { été < 20 } }");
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
    mark(&svg, "member", "lumière::jour");
}

#[test]
fn ink_is_transparent_and_wallpaper_supports_a_solid_background() {
    let dir = Path::new("gallery");
    let svg = draw(
        dir,
        &["snowflake/snowflake.rs", "--theme", "ink", "-o", "-"],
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
            "orbits/orbits.rs",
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
    let svg = data(&html, "drawing");
    let plate = Document::parse(svg.trim()).unwrap();
    assert!(html.contains("@media print"));
    assert_eq!(
        plate
            .descendants()
            .filter(|n| n.has_attribute("data-wave"))
            .count(),
        2
    );
    assert!(svg.contains("<title>fire</title>") && svg.contains("<title>ice</title>"));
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
    assert_eq!(
        draw(dir, &["outside.rs", "--list", "--tests"]),
        "outside\noutside::outside\n"
    );

    fs::write(
        dir.join("night.rs"),
        r#"#[cfg(test)] #[path="absent.rs"] mod fixtures; fn star() {}"#,
    )
    .unwrap();
    assert_eq!(draw(dir, &["night.rs", "--list"]), "night\nnight::star\n");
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
        mark(&subset, "function", "right::glow"),
        mark(&standalone, "member", "glow")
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
    assert!(paths.contains("book::Book::fmt@1\nbook::Book::fmt@2"));
    fails(dir, &["book.rs", "-i", "fmt"], "ambiguous");
    let second = draw(dir, &["book.rs", "-i", "fmt@2", "-o", "-"]);
    mark(&second, "function", "Book::fmt@2");
    assert!(second.contains("<desc>impl Debug for Book</desc>"));
    assert!(!second.contains("impl Display for Book"));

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
fn signature_links_use_display_offsets_and_resolved_declarations() {
    use serde_json::Value;

    let dir = tempdir().unwrap();
    let dir = dir.path();
    fs::write(
        dir.join("sky.rs"),
        r#"
        mod sky { pub struct Point; }
        use sky::Point as Spot;
        struct T;
        trait Make { fn make() -> Self; }
        impl Spot {
            fn copy(&self) -> Self { Spot }
            fn take(self: Box<Self>) {}
        }
        fn offset(𐐀: u8, a: /* note */ &[Spot], b: sky::Point,) -> Option<Spot> { None }
        fn unrelated<T>(it: T) -> T { let _point: Spot = Spot; it }
        "#,
    )
    .unwrap();
    draw(dir, &["sky.rs", "-o", "sky.html"]);
    let html = fs::read_to_string(dir.join("sky.html")).unwrap();
    let index: Value = serde_json::from_str(data(&html, "index")).unwrap();
    let mut links = Vec::new();
    for span in index["mentions"].as_array().unwrap() {
        let at = |i: usize| span[i].as_u64().unwrap() as usize;
        let node = &index["nodes"][at(0)];
        let target = &index["regions"][at(1) - 1][1];
        assert_eq!(target, "sky::Point");
        // Like JS slice(), count the astral character as two units. The
        // comment and the final parameter comma are absent from the display.
        let text: Vec<_> = node[2].as_str().unwrap().encode_utf16().collect();
        let token = String::from_utf16(&text[at(2)..at(3)]).unwrap();
        links.push((node[0].as_str().unwrap(), token, at(4)));
    }
    links.sort_by_key(|link| link.0);
    // T is shadowed, a function body is out of scope, and a trait's Self
    // represents its unknown implementor. None should create a link.
    assert_eq!(
        links,
        [
            ("Spot::copy", "Self".into(), 1),
            ("Spot::take", "Self".into(), 0),
            ("offset", "Spot".into(), 0),
            ("offset", "Point".into(), 0),
            ("offset", "Spot".into(), 1),
        ]
    );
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
            pub trait Read { fn read(&self); }
            pub(crate) enum Colour { Blue }
            pub(super) type Width = u32;
            pub(in /* hidden message */ crate::sky) union Shape { i: u64 }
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
    assert_eq!(types["sky::Read"]["visibility"], "pub");
    assert_eq!(types["sky::Colour"]["visibility"], "pub(crate)");
    assert_eq!(types["sky::Width"]["visibility"], "pub(super)");
    assert_eq!(types["sky::Shape"]["visibility"], "pub(in crate::sky)");
    for (name, kind) in [
        ("sky::Width", "type"),
        ("sky::Colour", "enum"),
        ("sky::Shape", "union"),
    ] {
        assert_eq!(types[name]["kind"], kind);
    }
    let index: Value = serde_json::from_str(data(&html, "index")).unwrap();
    assert_eq!(index["nodes"].as_array().unwrap().len(), 3);
    // A type with no methods has an address but never a call node.
    assert!(!index["nodes"].to_string().contains("Data"));
    assert!(
        index["regions"]
            .as_array()
            .unwrap()
            .contains(&json!([1, "sky::Data"]))
    );
    let drawing = data(&html, "drawing");
    let detail = layer(&html, 1);
    assert!(detail.contains(r#"data-trace="0 1" data-count="1""#));
    assert_eq!(detail.matches("data-trace=").count(), 1);
    assert!(!drawing.contains("data-trace="));
    assert_eq!(drawing.matches("data-ray=").count(), 3);
    assert_eq!(detail.matches("data-wave=").count(), 3);
    assert_eq!(drawing.matches(r#"class="type-frame""#).count(), 5);
    assert_eq!(drawing.matches(r#"class="trait-frame""#).count(), 1);
    assert_eq!(detail.matches(r#"class="trait-frame""#).count(), 1);
    let cover = Document::parse(drawing).unwrap();
    let vacant = cover
        .descendants()
        .filter(|el| {
            el.has_attribute("data-mini") && !el.descendants().any(|n| n.has_attribute("data-ray"))
        })
        .count();
    assert_eq!(vacant, 4);
    for name in types.as_object().unwrap().keys() {
        assert_eq!(
            drawing.matches(&format!("<title>{name}</title>")).count(),
            1
        );
    }
    assert!(!drawing.contains("sky::Lens::Output"));
    assert!(!html.contains("hidden message"));

    // Even on an otherwise empty ring a declaration has a name and no spoke.
    fs::write(dir.join("data.rs"), "struct Data { value: usize }").unwrap();
    draw(dir, &["data.rs", "-o", "data.html"]);
    let html = fs::read_to_string(dir.join("data.html")).unwrap();
    let selected: Value = serde_json::from_str(data(&html, "types")).unwrap();
    assert_eq!(selected, json!({"Data": types["sky::Data"]}));
    assert!(data(&html, "drawing").contains("1 circle · 0 fn"));
    assert!(data(&html, "drawing").contains("<title>Data</title>"));
    assert!(!data(&html, "drawing").contains("data-wave="));
    let detail = layer(&html, 1);
    assert!(!detail.contains("data-wave=") && !detail.contains("data-trace="));
    draw(dir, &["lib.rs", "-i", "sky::Data", "-o", "only.html"]);
    let html = fs::read_to_string(dir.join("only.html")).unwrap();
    let selected: Value = serde_json::from_str(data(&html, "types")).unwrap();
    assert_eq!(selected, json!({"sky::Data": types["sky::Data"]}));
}

#[test]
fn trait_links_resolve_written_impls_without_inventing_calls() {
    use serde_json::{Value, json};
    let dir = tempdir().unwrap();
    let dir = dir.path();
    fs::write(
        dir.join("lib.rs"),
        r#"
        mod coast { pub trait Beacon<T> {} }
        mod river { pub trait Beacon<T> {} }
        mod port { pub use crate::coast::Beacon as Light; }
        mod harbour {
            use super::port::Light as Signal;
            pub struct Buoy;
            impl Signal<u8> for Buoy {}
            impl Signal<u16> for Buoy {}
            impl crate::river::Beacon<u8> for Buoy {}
            impl Buoy { fn new() -> Self { Self } }
            struct Marker;
            impl !Signal<u8> for Marker {}
            impl other::Beacon<u8> for Marker {}
            impl<T: Copy> Signal<u32> for T {}
            impl Signal<u32> for String {}
        }
        mod ambiguous {
            use super::coast::*;
            use super::river::*;
            struct Tower;
            impl Beacon<u8> for Tower {}
        }
        "#,
    )
    .unwrap();
    draw(dir, &["lib.rs", "-o", "traits.html"]);
    let html = fs::read_to_string(dir.join("traits.html")).unwrap();
    let types: Value = serde_json::from_str(data(&html, "types")).unwrap();
    assert_eq!(
        types["harbour::Buoy"]["traits"],
        json!(["coast::Beacon", "river::Beacon"])
    );
    assert_eq!(types["harbour::Buoy"]["impls"][0], "impl Signal for Buoy");
    assert_eq!(
        types["harbour::Marker"]["impls"][0],
        "impl !Signal for Marker"
    );
    assert!(types["harbour::Marker"].get("traits").is_none());
    assert_eq!(types["harbour::T"]["impls"][0], "impl Signal for T");
    assert!(types["harbour::T"].get("traits").is_none());
    assert!(types["harbour::String"].get("traits").is_none());
    assert!(types["ambiguous::Tower"].get("traits").is_none());
    assert!(!data(&html, "drawing").contains("data-trace="));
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
        mod marker {
            use super::shape::Lens;
            impl Focus for Lens {}
        }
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
    assert_eq!(types["shape::Lens"]["visibility"], "pub");
    assert_eq!(types["optics::Lens"]["kind"], "impl");
    assert!(types["optics::Lens"].get("visibility").is_none());
    assert!(types.get("other::Lens").is_none());
    assert!(types.get("marker::Lens").is_none());

    // An impl block has a location even if the trait requires no methods.
    draw(dir, &["lib.rs", "-o", "all.html"]);
    let html = fs::read_to_string(dir.join("all.html")).unwrap();
    let types: serde_json::Value = serde_json::from_str(data(&html, "types")).unwrap();
    assert_eq!(types["marker::Lens"]["declaration"], "shape::Lens");
    assert_eq!(types["marker::Lens"]["methods"], serde_json::json!([]));
    assert_eq!(data(&html, "drawing").matches("data-trace=").count(), 1);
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
        assert!(svg.contains(&format!(
            "<title>Tree::{method} → Tree::{method} × 1</title>"
        )));
        assert_eq!(svg.matches("data-from=").count(), 1);
    }
}

#[test]
fn only_modules_types_and_functions_are_listed() {
    let dir = tempdir().unwrap();
    fs::write(
        dir.path().join("lib.rs"),
        "macro_rules! rise { () => {} } const SKY: u8 = 2; fn rise() {} struct Moon;",
    )
    .unwrap();
    assert_eq!(
        draw(dir.path(), &["lib.rs", "--list"]),
        "lib\nlib::Moon\nlib::rise\n"
    );
    let help = draw(dir.path(), &["--help"]);
    assert!(!help.contains("seal"));
    fails(dir.path(), &["--view", "seal"], "invalid value");
}

#[test]
fn cargo_colours_are_for_people_only() {
    let dir = tempdir().unwrap();
    let dir = dir.path();
    fs::write(dir.join("spell.rs"), "fn glow() {}").unwrap();
    let plain = draw(dir, &["arcanum", "--help"]);
    assert!(!plain.contains('\x1b'));
    for example in [
        "cargo arcanum",
        "cargo arcanum --list",
        "cargo arcanum --item main -o main.html",
        "cargo arcanum src/lib.rs --canvas poster --theme ink -o print.svg",
    ] {
        assert!(plain.lines().any(|line| line.trim() == example));
    }
    let help = draw(dir, &["arcanum", "--color=always", "--help"]);
    assert!(help.contains("\x1b[92mUsage:") && help.contains("\x1b[96m--open"));
    let saved = command(dir)
        .env("CARGO_TERM_COLOR", "always")
        .args(["arcanum", "spell.rs"])
        .output()
        .unwrap();
    assert!(saved.status.success() && saved.stdout.is_empty());
    assert!(String::from_utf8_lossy(&saved.stderr).contains("\x1b[92m        Drew"));
    let plain = command(dir)
        .env("CARGO_TERM_COLOR", "always")
        .args(["spell.rs", "--color", "never"])
        .output()
        .unwrap();
    assert_eq!(plain.stderr, b"        Drew spell in arcanum.html\n");
    let error = run(dir, &["--color", "always", "missing.rs"]);
    assert!(!error.status.success() && error.stdout.is_empty());
    assert!(String::from_utf8_lossy(&error.stderr).contains("\x1b[91merror:"));
    for args in [
        &["spell.rs", "-o", "-"][..],
        &["spell.rs", "--list"],
        &["--font-license"],
    ] {
        let mut coloured = vec!["--color", "always"];
        coloured.extend(args);
        assert_eq!(draw(dir, &coloured), draw(dir, args));
    }
}

#[test]
fn open_requires_a_file_and_keeps_it_if_the_browser_fails() {
    let dir = tempdir().unwrap();
    let dir = dir.path();
    fs::write(dir.join("spell.rs"), "fn glow() {}").unwrap();
    fails(dir, &["--open", "--list"], "--open");
    fails(dir, &["--open", "--font-license"], "--open");
    fails(dir, &["--open", "-o", "-"], "--open needs a file");
    assert!(!dir.join("arcanum.html").exists());
    let result = command(dir)
        .env("BROWSER", dir.join("missing-browser"))
        .args(["arcanum", "spell.rs", "--open", "-o", "my drawing.html"])
        .output()
        .unwrap();
    assert!(!result.status.success() && result.stdout.is_empty());
    let error = String::from_utf8(result.stderr).unwrap();
    assert!(
        error.contains("could not open my drawing.html in your browser"),
        "{error}"
    );
    assert_offline_viewer(&fs::read_to_string(dir.join("my drawing.html")).unwrap());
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
    assert!(data(&html, "drawing").contains("<title>lib.rs</title>"));
    assert!(!dir.join("arcanum.svg").exists());

    draw(dir, &["-o", "clock.svg"]);
    let svg = fs::read_to_string(dir.join("clock.svg")).unwrap();
    assert_eq!(svg, draw(dir, &["-o", "-"]));
    let doc = Document::parse(&svg).unwrap();
    assert!(doc.root_element().has_tag_name("svg"));
}

#[test]
fn root_ring_uses_the_target_filename_and_keeps_rust_paths() {
    let dir = tempdir().unwrap();
    let dir = dir.path();
    fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname='probe'\nversion='0.1.0'\nedition='2024'\n[[bin]]\nname='launch'\npath='code/start.rs'",
    )
    .unwrap();
    fs::create_dir(dir.join("code")).unwrap();
    fs::write(
        dir.join("code/start.rs"),
        r#"#[path = "other.rs"] mod engine; fn main() { engine::start(); }"#,
    )
    .unwrap();
    fs::write(
        dir.join("code/other.rs"),
        "pub fn start() { crate::main(); }",
    )
    .unwrap();
    let svg = draw(dir, &["-o", "-"]);
    assert!(svg.contains("<title>start.rs → engine × 1</title>"));
    assert!(svg.contains("<title>engine::start → main × 1</title>"));
    assert!(!svg.contains("code/") && !svg.contains("other.rs"));
    let chart = draw(dir, &["--item", "main", "-o", "-"]);
    assert!(chart.contains("<title>start.rs</title>"));
    assert!(chart.contains("<title>main → engine::start × 1</title>"));
    assert!(draw(dir, &["--list"]).contains("launch::main\n"));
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
fn a_binary_in_another_package_cannot_hide_the_library_it_calls() {
    let temp = tempdir().unwrap();
    let dir = temp.path();
    fs::write(
        dir.join("Cargo.toml"),
        "[workspace]\nresolver='3'\nmembers=['sky', 'sky-cli']",
    )
    .unwrap();
    for name in ["sky", "sky-cli"] {
        fs::create_dir_all(dir.join(name).join("src")).unwrap();
    }
    fs::write(
        dir.join("sky/Cargo.toml"),
        "[package]\nname='sky'\nversion='0.1.0'\nedition='2024'",
    )
    .unwrap();
    fs::write(dir.join("sky/src/lib.rs"), "pub fn shine() {}").unwrap();
    fs::write(
        dir.join("sky-cli/Cargo.toml"),
        r#"[package]
name = "sky-cli"
version = "0.1.0"
edition = "2024"
[[bin]]
name = "sky"
path = "src/main.rs"
[dependencies]
sky = { path = "../sky" }
"#,
    )
    .unwrap();
    fs::write(
        dir.join("sky-cli/src/main.rs"),
        "fn main() { sky::shine(); }",
    )
    .unwrap();
    let map = draw(dir, &["--workspace", "-o", "-"]);
    assert!(map.contains("sky_cli::main → sky::shine × 1"));
    assert!(!map.contains("sky@"));
    assert_eq!(draw(dir, &["-p", "sky-cli", "--list"]), "sky\nsky::main\n");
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
    assert_eq!(map.matches(r#"class="crate-frame""#).count(), 5);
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
    assert_eq!(count("data-mini"), 1);
    assert_eq!(count("data-ray"), 2);
    assert_eq!(count("data-wave"), 136); // The 135 free functions and main.
    assert_eq!(count("data-trace"), 136);
    assert_eq!(count("data-crossing"), 0);
    // The outer call continues inside both lib.rs and art.
    assert_eq!(count("data-lead"), 2);
    assert!(!html.contains("Show function ring"));
    assert!(!html.contains("Show child map"));
    // Even a crowd of free functions belongs directly to art. The detail
    // layer only needs to add glyph's two functions and the call to shade.
    assert_eq!(regions.len(), 3);
    for node in nodes {
        let id = node[1].as_u64().unwrap() as usize;
        let path = regions[id - 1][1].as_str().unwrap();
        match node[0].as_str().unwrap() {
            "main" => assert_eq!(path, "lib.rs"),
            "art::glyph::draw" | "art::glyph::shade" => assert_eq!(path, "art::glyph"),
            _ => assert_eq!(path, "art"),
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
    let svg = layer(&html, art);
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

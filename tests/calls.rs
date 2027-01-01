use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    process::Command,
};

use roxmltree::Document;
use tempfile::tempdir;

fn draw(source: &str, flags: &[&str]) -> String {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("lib.rs"), source).unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_cargo-arcanum"))
        .current_dir(dir.path())
        .args(["lib.rs", "-o", "-"])
        .args(flags)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    String::from_utf8(result.stdout).unwrap()
}

fn assert_edges<const N: usize>(svg: &str, expected: [((&str, &str), usize); N]) {
    let doc = Document::parse(svg).unwrap();
    let mut result = BTreeMap::new();
    for group in doc.descendants().filter(|n| n.has_attribute("data-from")) {
        let from = group.attribute("data-from").unwrap();
        let to = group.attribute("data-to").unwrap();
        let count = group.attribute("data-count").unwrap().parse().unwrap();
        assert!(result.insert((from, to), count).is_none());
    }
    assert_eq!(result, BTreeMap::from(expected));
}

const CLOCK: &str = include_str!("../gallery/clock/clock.rs");

#[test]
fn test_only_statements_and_imports_do_not_contribute_calls() {
    let source = r#"
        mod dial { pub fn angle() {} }
        #[cfg(test)] use dial::angle as check;
        fn now() {
            dial::angle();
            #[cfg(test)] check();
            #[cfg(test)] { dial::angle(); }
        }
        #[test] fn noon() { check(); }
    "#;
    let normal = draw(source, &[]);
    assert!(normal.contains("<title>now → dial::angle × 1</title>"));
    assert!(!normal.contains("noon"));
    let bare = "mod dial { pub fn angle() {} } fn now() { dial::angle(); }";
    assert!(
        normal == draw(bare, &[]),
        "tests changed the default drawing"
    );
    let tested = draw(source, &["--tests"]);
    assert!(tested.contains("<title>now → dial::angle × 3</title>"));
    assert!(tested.contains("<title>noon → dial::angle × 1</title>"));
}

#[test]
fn even_a_small_project_uses_one_constellation_with_directed_calls() {
    let svg = draw(CLOCK, &[]);
    for flags in [
        &["--view", "calls"][..],
        &["--view", "constellation"],
        &["--view", "calls", "--item", "lib"],
    ] {
        assert!(svg == draw(CLOCK, flags));
    }
    assert_edges(&svg, [(("lib.rs", "dial"), 2), (("lib.rs", "time"), 1)]);
    assert_eq!(circles(&svg)["dial"], (3, 2));
    assert!(svg.contains("<title>dial::hands::hour → dial::angle × 1</title>"));
    assert!(svg.contains("<title>dial::hands::minute → dial::angle × 1</title>"));
    assert!(svg.contains(">3 circles · 5 fn · 5 call sites</text>"));
    assert!(svg.contains(">caller to callee</text>"));

    let detail = draw(CLOCK, &["--item", "dial", "--view", "calls"]);
    assert_edges(
        &detail,
        [
            (("clock", "dial::hands::hour"), 1),
            (("clock", "dial::hands::minute"), 1),
            (("dial::hands::hour", "dial::angle"), 1),
            (("dial::hands::minute", "dial::angle"), 1),
        ],
    );
    let doc = Document::parse(&detail).unwrap();
    let scopes: Vec<_> = doc
        .descendants()
        .filter(|n| matches!(n.attribute("data-kind"), Some("scope" | "file")))
        .map(|n| n.first_element_child().unwrap().text().unwrap())
        .collect();
    assert_eq!(scopes, ["lib.rs", "dial", "dial::hands"]);
    let module = draw(CLOCK, &["--item", "dial"]);
    assert!(module == draw(CLOCK, &["--item", "dial", "--view", "constellation"]));
    assert!(!module.contains("clock →"));
}

#[test]
fn the_rim_follows_pub_declarations_even_without_callers() {
    let source = r#"
        mod api {
            pub fn unused() {}
            pub(crate) fn crate_only() {}
            pub(super) fn parent_only() {}
            pub(in crate) fn restricted() {}
            fn helper() {}
            pub struct Lens;
            impl Lens { pub fn focus(&self) {} fn reset(&self) {} }
            mod child { pub fn open() { super::helper(); } }
        }
    "#;
    for args in [&[][..], &["--item", "api", "--view", "calls"]] {
        let svg = draw(source, args);
        assert!(svg.contains("<title>api::child::open → api::helper × 1</title>"));
        let doc = Document::parse(&svg).unwrap();
        let slot = doc
            .descendants()
            .find(|n| n.attribute("class") == Some("public"))
            .unwrap();
        let href = format!("#{}", slot.parent().unwrap().attribute("id").unwrap());
        let rotations: BTreeSet<_> = doc
            .descendants()
            .filter(|n| n.attribute(("http://www.w3.org/1999/xlink", "href")) == Some(&href))
            .map(|n| n.attribute("transform").unwrap())
            .collect();
        let spokes: Vec<_> = doc
            .descendants()
            .filter(|n| n.has_attribute("data-wave"))
            .map(|n| {
                n.parent()
                    .unwrap()
                    .first_element_child()
                    .unwrap()
                    .text()
                    .unwrap()
            })
            .collect();
        assert_eq!(spokes.len(), 8);
        for (i, name) in spokes.iter().enumerate() {
            let angle = format!("rotate({:.4})", i as f64 * 360. / spokes.len() as f64);
            assert_eq!(
                rotations.contains(angle.as_str()),
                matches!(
                    *name,
                    "api::unused" | "api::Lens::focus" | "api::child::open"
                ),
                "{name}"
            );
        }
    }
}

fn translation(node: roxmltree::Node<'_, '_>) -> (f64, f64) {
    let transform = node
        .parent_element()
        .unwrap()
        .attribute("transform")
        .unwrap();
    let args = transform.strip_prefix("translate(").unwrap();
    let (xy, _) = args.split_once(')').unwrap();
    let (x, y) = xy.split_once(' ').unwrap();
    (x.parse().unwrap(), y.parse().unwrap())
}

#[test]
fn placement_favours_more_threads_at_equal_site_counts() {
    // Five equally sized circles. Give each destination six call sites,
    // then change which one receives them from six different functions.
    let functions: String = (0..6).map(|i| format!("pub fn f{i}() {{}}")).collect();
    let names = ["b", "c", "d", "e"];
    let peers: String = names
        .iter()
        .map(|name| format!("mod {name} {{ {functions} }}"))
        .collect();
    for (busy, quiet) in [("b", "e"), ("e", "b")] {
        let repeated = format!("crate::{quiet}::f0(); crate::c::f0(); crate::d::f0();").repeat(6);
        let mut source = format!("{peers} mod a {{ fn f0() {{ {repeated} crate::{busy}::f0(); }}");
        for i in 1..6 {
            source.push_str(&format!("fn f{i}() {{ crate::{busy}::f0(); }}"));
        }
        source.push('}');
        let svg = draw(&source, &[]);
        assert_edges(&svg, names.map(|to| (("a", to), 6)));

        let doc = Document::parse(&svg).unwrap();
        let mut centres = BTreeMap::new();
        for group in doc
            .descendants()
            .filter(|n| n.has_attribute("data-functions"))
        {
            let name = group
                .descendants()
                .find(|n| n.has_tag_name("title"))
                .unwrap();
            centres.insert(name.text().unwrap(), translation(group));
        }
        let (x, y) = centres["a"];
        let distance = |to: &str| (x - centres[to].0).hypot(y - centres[to].1);
        assert!(distance(busy) < distance(quiet));
    }
}

#[test]
fn the_printed_key_fits_inside_the_lower_left_corner_on_each_canvas() {
    let numbers = |s: &str| {
        s.split_whitespace()
            .map(|n| n.parse::<f64>().unwrap())
            .collect::<Vec<_>>()
    };
    for canvas in ["square", "poster", "wallpaper"] {
        let svg = draw(CLOCK, &["--canvas", canvas]);
        let doc = Document::parse(&svg).unwrap();
        let frame = numbers(doc.root_element().attribute("viewBox").unwrap());
        let key = doc
            .descendants()
            .find(|n| n.attribute("class") == Some("map-key"))
            .unwrap();
        let labels: Vec<_> = key
            .descendants()
            .filter(|n| n.has_tag_name("text"))
            .filter_map(|n| n.text())
            .collect();
        assert_eq!(labels.len(), 6);
        assert!(labels.contains(&"type") && labels.contains(&"trait"));
        let (x, y) = translation(key);
        let left = x - frame[0];
        let bottom = frame[1] + frame[3] - y - 60.;
        assert!((21.0..100.0).contains(&left) && left + 324. < frame[2] / 2.);
        assert!((21.0..60.0).contains(&bottom));
    }
}

#[test]
fn focusing_a_function_includes_both_sides_of_the_call() {
    let svg = draw(CLOCK, &["--view", "calls", "--item", "hands::hour"]);
    assert_edges(
        &svg,
        [
            (("clock", "dial::hands::hour"), 1),
            (("dial::hands::hour", "dial::angle"), 1),
        ],
    );
    assert!(svg == draw(CLOCK, &["--item", "hands::hour"]));
}

#[test]
fn focusing_a_type_follows_impls_but_a_module_keeps_its_own_functions() {
    let source = r#"
        mod shape { pub struct Lens; }
        mod other { pub struct Lens; impl Lens { fn adjust(&self) {} } }
        mod optics {
            use super::shape::Lens;
            impl Lens { pub fn polish(&self) { wipe(); } }
            fn wipe() {}
        }
        fn clean(lens: shape::Lens) { lens.polish(); }
    "#;
    let chart = draw(source, &["--item", "shape::Lens"]);
    assert_edges(
        &chart,
        [
            (("clean", "optics::Lens::polish"), 1),
            (("optics::Lens::polish", "optics::wipe"), 1),
        ],
    );
    assert!(!chart.contains("other::Lens"));
    let module = draw(source, &["--item", "shape"]);
    assert!(!module.contains("polish"));
}

#[test]
fn grouped_imports_and_qualified_paths_do_not_conflate_same_named_functions() {
    let svg = draw(
        r#"
        mod art {
            pub mod glyph { pub fn draw() {} }
            pub mod margin { pub fn draw() {} }
            pub mod orbit {
                use super::{glyph, margin::draw as frame};
                pub fn compose() { glyph::draw(); frame(); glyph::draw(); }
            }
        }
        mod other { pub fn draw() {} }
        use crate::art::orbit::*;
        fn run() { compose(); crate::art::margin::draw(); }
    "#,
        &["--view", "calls", "--item", "art"],
    );
    assert_edges(
        &svg,
        [
            (("art::orbit::compose", "art::glyph::draw"), 2),
            (("art::orbit::compose", "art::margin::draw"), 1),
            (("run", "art::orbit::compose"), 1),
            (("run", "art::margin::draw"), 1),
        ],
    );
}

#[test]
fn typed_receivers_find_the_impl_and_reexports_keep_the_declaration_path() {
    let svg = draw(
        r#"
        mod art {
            pub struct Pen;
            mod extension {
                use super::Pen;
                impl Pen {
                    pub fn draw(&self) { self.stroke(); }
                    fn stroke(&self) {}
                }
            }
            mod detail { pub fn caption() {} }
            pub use detail::caption;
        }
        use art::Pen;
        fn run(p: &mut Pen) { p.draw(); art::caption(); }
        fn unknown(p: Unrelated) { p.draw(); }
    "#,
        &["--view", "calls", "--item", "art"],
    );
    assert_edges(
        &svg,
        [
            (("run", "art::extension::Pen::draw"), 1),
            (
                ("art::extension::Pen::draw", "art::extension::Pen::stroke"),
                1,
            ),
            (("run", "art::detail::caption"), 1),
        ],
    );
}

#[test]
fn shadowed_locals_and_ambiguous_globs_do_not_become_calls() {
    let svg = draw(
        r#"
        mod left { pub fn ambiguous() {} }
        mod right { pub fn ambiguous() {} }
        use left::*;
        use right::*;
        fn write() {}
        fn run() {
            { let write = || {}; write(); }
            write();
            callbacks.iter().for_each(|write| write());
            ambiguous();
        }
    "#,
        &["--view", "calls", "--item", "run"],
    );
    assert_edges(&svg, [(("run", "write"), 1)]);
}

#[test]
fn recursive_edges_and_empty_modules_survive_the_layout() {
    let svg = draw("mod empty {} fn recur() { recur(); }", &[]);
    assert!(svg.contains("<title>empty</title>"));
    assert!(svg.contains("<title>recur → recur × 1</title>"));
    let source = "fn forever() { forever(); }";
    let map = draw(source, &[]);
    assert_eq!(circles(&map)["lib.rs"], (1, 1));
    assert!(map.contains("<title>forever → forever × 1</title>"));
    let one = draw(source, &["--item", "forever"]);
    assert_edges(&one, [(("forever", "forever"), 1)]);
    assert!(!one.contains("NaN"));
}

fn circles(svg: &str) -> BTreeMap<String, (usize, usize)> {
    let doc = Document::parse(svg).unwrap();
    doc.descendants()
        .filter(|n| n.has_attribute("data-functions"))
        .map(|n| {
            let name = n
                .descendants()
                .find(|i| i.has_tag_name("title"))
                .unwrap()
                .text()
                .unwrap();
            let count = |key: &str| n.attribute(key).unwrap().parse().unwrap();
            (
                name.to_owned(),
                (count("data-functions"), count("data-internal")),
            )
        })
        .collect()
}

#[test]
fn every_pair_has_a_path_even_between_circles_or_within_one_child_module() {
    let svg = draw(
        r#"
        mod art {
            pub fn root() { glyph::draw(); }
            pub mod glyph {
                pub fn draw() { helper(); super::ink::stroke(); super::ink::stroke(); }
                fn helper() {}
            }
            mod ink { pub fn stroke() { super::root(); } }
        }
        fn main() { art::root(); }
        "#,
        &["--view", "constellation"],
    );
    assert_edges(&svg, [(("lib.rs", "art"), 1)]);
    assert_eq!(circles(&svg)["art"], (4, 5));
    assert!(svg.contains(">2 circles · 5 fn · 6 call sites</text>"));
    let doc = Document::parse(&svg).unwrap();
    // The call to stroke occurs twice. It shares its neighbours' pen
    // width and carries the exact count in its title.
    let widths: BTreeSet<_> = doc
        .descendants()
        .filter(|n| n.has_attribute("data-functions"))
        .flat_map(|g| g.descendants())
        .filter(|n| n.has_attribute("data-trace"))
        .map(|g| {
            g.last_element_child()
                .unwrap()
                .attribute("stroke-width")
                .unwrap()
        })
        .collect();
    assert_eq!(widths.len(), 1);
    let traces: BTreeMap<_, _> = doc
        .descendants()
        .filter_map(|g| Some((g.attribute("data-trace")?, g.first_element_child()?.text()?)))
        .collect();
    assert_eq!(
        traces,
        BTreeMap::from([
            ("0 1", "main → art::root × 1"),
            ("1 2", "art::root → art::glyph::draw × 1"),
            ("2 3", "art::glyph::draw → art::glyph::helper × 1"),
            ("2 4", "art::glyph::draw → art::ink::stroke × 2"),
            ("4 1", "art::ink::stroke → art::root × 1"),
        ])
    );
}

#[test]
fn a_root_declaration_has_a_band_even_if_only_its_children_have_functions() {
    let svg = draw(
        "struct Point; mod shapes {
            mod data { struct Colour; }
            mod inner { struct Size; mod math { fn area() {} } }
        }",
        &[],
    );
    assert_eq!(circles(&svg)["lib.rs"], (0, 0));
    assert_eq!(circles(&svg)["shapes"], (1, 0));
    assert!(svg.contains("<title>Point</title>"));
    assert!(svg.contains("<title>shapes::data::Colour</title>"));
    assert!(svg.contains("<title>shapes::inner::Size</title>"));
    assert_eq!(svg.matches("data-wave=").count(), 1);
    assert!(!svg.contains("NaN"));
}

#[test]
fn module_and_function_can_share_a_name_without_swallowing_a_type() {
    let svg = draw(
        "mod search { pub struct PatternMatcher; pub fn find() {} }
         fn search() { search::find(); }
         fn main() { search(); }",
        &[],
    );
    assert_eq!(circles(&svg)["lib.rs"], (2, 1));
    assert_eq!(circles(&svg)["search"], (1, 0));
    assert!(svg.contains("<title>search::PatternMatcher</title>"));
    assert!(svg.contains("<title>main → search@2 × 1</title>"));
    assert!(svg.contains("<title>search@2 → search::find × 1</title>"));
}

#[test]
fn cfg_modules_keep_their_own_types_methods_and_calls() {
    let svg = draw(
        "#[cfg(unix)] mod os { struct Handle; impl Handle { fn start() { Self::open(); } fn open() {} } }
         #[cfg(windows)] mod os { struct Handle; impl Handle { fn open() {} } }
         fn call() { os::Handle::open(); }",
        &[],
    );
    assert_eq!(circles(&svg)["os@1"], (2, 1));
    assert_eq!(circles(&svg)["os@2"], (1, 0));
    assert!(svg.contains("<title>os@1::Handle::start → os@1::Handle::open × 1</title>"));
    assert!(svg.contains("<title>os@2::Handle</title>"));
    assert!(!svg.contains("call →"));
}

#[test]
fn a_mixed_module_groups_methods_by_type_beside_free_functions() {
    let stars = (0..50)
        .map(|i| format!("fn star_{i}() {{}}"))
        .collect::<String>();
    let svg = draw(
        &format!(
            r#"
            mod sky {{
                pub struct Point;
                struct Lens;
                impl Lens {{ fn focus() {{ field::scan(); }} }}
                impl Read for Lens {{ fn read() {{ Self::focus(); }} }}
                fn look() {{ Lens::focus(); }}
                mod field {{ pub fn scan() {{}} {stars} }}
            }}"#
        ),
        &[],
    );
    assert_eq!(circles(&svg)["sky"], (54, 3));
    let doc = Document::parse(&svg).unwrap();
    let names = |attr| {
        doc.descendants()
            .filter(|n| n.has_attribute(attr))
            .filter_map(|n| n.descendants().find(|c| c.has_tag_name("title"))?.text())
            .collect::<BTreeSet<_>>()
    };
    assert_eq!(
        names("data-mini"),
        BTreeSet::from(["sky::Lens", "sky::Point", "sky::field"])
    );
    assert_eq!(names("data-ray").len(), 53);
    assert_eq!(svg.matches(r#"class="type-frame""#).count(), 2);
    assert_eq!(svg.matches("<title>sky::Point</title>").count(), 1);
    assert!(!svg.contains(r#"class="vacant""#));
    assert!(svg.contains("<title>sky::look</title>"));
    assert!(!svg.contains("sky::self"));
}

#[test]
fn type_frames_and_bands_distinguish_traits_from_visibility() {
    // No local functions. The child changes only how much space is available.
    for count in [1, 49] {
        let functions = (0..count)
            .map(|i| format!("fn f{i}() {{}}"))
            .collect::<String>();
        let svg = draw(
            &format!(
                r#"mod api {{
                pub trait Read {{}}
                trait Write {{}}
                pub struct Point;
                pub(crate) struct Hidden;
                pub(super) type Width = u8;
                pub(in crate::api) enum Colour {{ Blue }}
                mod work {{ {functions} }}
            }}"#
            ),
            &[],
        );
        let doc = Document::parse(&svg).unwrap();
        assert_eq!(circles(&svg)["api"], (count, 0));
        let nested = count > 48;
        let mut seen = BTreeMap::new();
        for item in doc
            .descendants()
            .filter(|n| n.has_attribute("data-mini") || n.attribute("data-kind") == Some("owner"))
        {
            let name = item.first_element_child().unwrap().text().unwrap();
            if name == "api::work" {
                continue;
            }
            assert_eq!(item.has_attribute("data-mini"), nested, "{name}");
            let frame = if nested {
                let class = match name {
                    "api::Read" | "api::Write" => "trait-frame",
                    _ => "type-frame",
                };
                item.children()
                    .find(|n| n.attribute("class") == Some(class))
                    .unwrap()
            } else {
                item
            };
            let outlines = frame
                .children()
                .filter(|n| n.has_tag_name("path") && !n.has_attribute("class"))
                .count();
            let marks = frame
                .children()
                .filter(|n| n.attribute("class") == Some("public-type"))
                .count();
            assert!(seen.insert(name, (outlines, marks)).is_none());
            assert!(
                !item
                    .descendants()
                    .any(|n| n.has_attribute("data-ray") || n.has_attribute("data-wave"))
            );
        }
        assert_eq!(
            seen,
            BTreeMap::from([
                ("api::Read", (if nested { 1 } else { 2 }, 1)),
                ("api::Write", (if nested { 1 } else { 2 }, 0)),
                ("api::Point", (1, 1)),
                ("api::Hidden", (1, 0)),
                ("api::Width", (1, 0)),
                ("api::Colour", (1, 0)),
            ])
        );
    }
}

#[test]
fn leaf_arcs_distinguish_methods_and_retain_recursion() {
    let svg = draw(
        r#"
        mod ink {
            struct A;
            struct B;
            impl A { fn write() { B::write(); B::write(); } }
            impl B { fn write() { Self::write(); } }
        }
        "#,
        &["--view", "constellation"],
    );
    assert_edges(&svg, []);
    assert_eq!(circles(&svg)["ink"], (2, 3));
    assert!(svg.contains("<title>ink::A::write</title>"));
    assert!(svg.contains("<title>ink::B::write</title>"));
    assert!(svg.contains("<title>ink::A::write → ink::B::write × 2</title>"));
    assert!(svg.contains("<title>ink::B::write → ink::B::write × 1</title>"));
}

#[test]
fn crowded_arcs_have_distinct_printed_labels_and_expandable_names() {
    let mut source = String::from("mod art {");
    for i in 0..20 {
        source.push_str(&format!("mod very_long_module_{i} {{ fn render() {{}} }}"));
    }
    source.push('}');
    let svg = draw(&source, &["--view", "constellation"]);
    let doc = Document::parse(&svg).unwrap();
    let labels: BTreeSet<_> = doc
        .descendants()
        .filter(|n| n.attribute("data-kind") == Some("child"))
        .map(|arc| {
            let mut titles = arc
                .descendants()
                .filter(|n| n.has_tag_name("title") || n.has_tag_name("textPath"))
                .filter_map(|n| n.text());
            let path = titles.next().unwrap();
            let short = titles.next().unwrap();
            let full = titles.next().unwrap();
            assert_eq!(path, format!("art::{full}"));
            assert!(arc.descendants().any(|n| {
                n.has_attribute("data-detail") && n.attribute("display") == Some("none")
            }));
            short
        })
        .collect();
    assert_eq!(labels.len(), 20);
    assert!(labels.iter().all(|s| s.starts_with('v')));
}

#[test]
fn a_module_depicts_its_members_even_when_none_call_each_other() {
    fn module(body: &str) -> (String, String) {
        let source = format!("mod sky {{ fn clear() {{ {body} }} fn rise() {{}} }}");
        let svg = draw(&source, &["--view", "constellation"]);
        let doc = Document::parse(&svg).unwrap();
        let circle = doc
            .descendants()
            .find(|n| n.has_attribute("data-functions"))
            .unwrap();
        assert_eq!(circle.attribute("data-internal"), Some("0"));
        let names: Vec<_> = circle
            .descendants()
            .filter(|n| n.attribute("data-kind") == Some("member"))
            .map(|n| n.first_element_child().unwrap().text().unwrap())
            .collect();
        assert_eq!(names, ["sky::clear", "sky::rise"]);
        let sectors = doc.descendants().find(|n| n.has_tag_name("defs")).unwrap();
        (
            svg[circle.range()].to_owned(),
            svg[sectors.range()].to_owned(),
        )
    }

    // At the same spoke count, a change in the body bends the repeated
    // lines in the centre while preserving the rim and the name sigils.
    let (branch, branch_sectors) = module("match 0 { _ => {} }");
    let (repeat, repeat_sectors) = module("loop { break; }");
    assert_eq!(branch, repeat);
    assert_ne!(branch_sectors, repeat_sectors);
}

#[test]
fn a_method_keeps_its_sigil_and_colour_across_scales() {
    const SOURCE: &str = r#"
        mod sky {
            struct Lens;
            struct Star;
            impl Lens { fn focus() { Self::aim(); Self::aim(); } fn aim() {} }
            impl Mirror for Star { fn focus() {} }
        }
    "#;
    fn badge<'a>(svg: &'a str, kind: &str, label: &str) -> &'a str {
        let doc = Document::parse(svg).unwrap();
        let item = doc
            .descendants()
            .find(|n| {
                n.attribute("data-kind") == Some(kind)
                    && n.first_element_child().and_then(|t| t.text()) == Some(label)
            })
            .unwrap();
        let ring = item
            .descendants()
            .find(|n| n.has_tag_name("circle") && n.attribute("r") == Some("12.000"))
            .unwrap();
        let badge = ring.parent_element().unwrap();
        let last = badge.last_element_child().unwrap();
        &svg[ring.range().start..last.range().end]
    }
    let map = draw(SOURCE, &["--view", "constellation"]);
    let detail = draw(SOURCE, &["--view", "calls", "--item", "sky"]);
    assert!(map.contains(">1 circle · 3 fn · 2 call sites</text>"));
    for path in ["sky::Lens::focus", "sky::Lens::aim", "sky::Star::focus"] {
        assert_eq!(
            badge(&map, "member", path),
            badge(&detail, "function", path)
        );
    }
    let document = Document::parse(&map).unwrap();
    let bands: Vec<_> = document
        .descendants()
        .filter(|n| n.attribute("data-kind") == Some("owner"))
        .map(|n| n.first_element_child().unwrap().text().unwrap())
        .collect();
    assert_eq!(bands, ["sky::Lens", "sky::Star"]);
    assert!(detail.contains("<desc>impl Mirror for Star</desc>"));
    assert!(detail.contains(">3 fn · 2 call sites</textPath>"));
    assert_edges(&detail, [(("sky::Lens::focus", "sky::Lens::aim"), 2)]);
}

#[test]
fn spoke_names_keep_their_colour_when_they_resolve_from_strokes() {
    let source = "mod optics {
        struct Prism;
        impl Prism { fn split_long_names_into_two_lines_for_the_reader() {} }
        fn focus() {}
    }";
    for view in ["constellation", "calls"] {
        let svg = draw(source, &["--view", view, "--item", "optics"]);
        let doc = Document::parse(&svg).unwrap();
        let mut colours = BTreeSet::new();
        let mut lines = 0;
        for wave in doc.descendants().filter(|n| n.has_attribute("data-wave")) {
            let colour = wave.attribute("stroke").unwrap();
            colours.insert(colour);
            let spoke = wave.parent_element().unwrap();
            for label in spoke.descendants().filter(|n| n.has_tag_name("text")) {
                assert_eq!(label.attribute("fill"), Some(colour));
                lines += 1;
            }
        }
        assert_eq!(colours.len(), 2);
        assert_eq!(lines, 3);
    }
}

#[test]
fn a_long_module_path_is_preserved_in_map_and_chart_titles() {
    let source = "mod sky { pub mod northern_constellations { pub mod observation_log {
        pub fn read() {}
    } } }";
    let path = "lib::sky::northern_constellations::observation_log";
    for view in ["constellation", "calls"] {
        let svg = draw(source, &["--item", "observation_log", "--view", view]);
        let doc = Document::parse(&svg).unwrap();
        assert_eq!(
            doc.root_element().first_element_child().unwrap().text(),
            Some(format!("{path} · Arcanum").as_str())
        );
        let heading = doc
            .descendants()
            .find(|n| n.attribute("class") == Some("heading"))
            .unwrap();
        assert!(
            heading
                .descendants()
                .any(|n| n.has_tag_name("text") && n.text() == Some(path))
        );
        if view == "calls" {
            assert!(
                doc.descendants()
                    .any(|n| n.has_tag_name("textPath") && n.text() == Some("observation_log"))
            );
        }
    }
}

#[test]
fn the_innermost_band_keeps_intermediate_modules_and_long_identifiers() {
    let svg = draw(
        "mod a { mod b { mod long_module_name_for_engraving_at_high_zoom {
           struct Dial; impl Dial { fn adjust_direction() {} }
        } } }",
        &["--view", "calls", "--item", "a"],
    );
    let doc = Document::parse(&svg).unwrap();
    assert!(doc.descendants().any(|n| n.has_tag_name("textPath")
        && n.text() == Some("long_module_name_for_engraving_at_high_zoom::Dial")));
    let label: String = doc
        .descendants()
        .filter(|n| n.has_tag_name("text"))
        .filter_map(|n| n.text())
        .collect();
    assert!(label.contains("adjust_direction"));
}

#[test]
fn a_wide_neighbourhood_keeps_every_caller_and_callee() {
    let mut source = String::from("fn leaf() {} fn unrelated() {} fn collect() { leaf();");
    for i in 0..180 {
        source.push_str(&format!("write_{i}();"));
    }
    source.push('}');
    for i in 0..180 {
        source.push_str(&format!(
            "fn write_{i}() {{}} fn read_{i}() {{ collect(); }}"
        ));
    }
    let svg = draw(&source, &["--view", "calls", "--item", "collect"]);
    let doc = Document::parse(&svg).unwrap();
    let links: BTreeSet<_> = doc
        .descendants()
        .filter_map(|n| Some((n.attribute("data-from")?, n.attribute("data-to")?)))
        .collect();
    assert_eq!(links.len(), 361);
    assert!(links.contains(&("collect", "leaf")));
    for i in 0..180 {
        assert!(links.contains(&("collect", &format!("write_{i}"))));
        assert!(links.contains(&(&format!("read_{i}"), "collect")));
    }
    assert!(svg.contains(">362 fn · 361 call sites</textPath>"));
    assert!(!svg.contains("unrelated"));
}

#[test]
fn large_projects_preserve_all_directed_calls_and_function_counts() {
    // Hundreds of callers share one destination. Each gets a continuous
    // line of its own, even in the gap between the two circles.
    let mut source = String::from("mod empty {} mod art { pub mod glyph { pub fn draw() {} } }");
    source.push_str("mod render { fn frame() {}");
    for i in 0..180 {
        source.push_str(&format!(
            "fn draw_{i}() {{ frame(); crate::art::glyph::draw(); crate::art::glyph::draw(); }}"
        ));
    }
    source.push('}');
    let default = draw(&source, &[]);
    let constellation = draw(&source, &["--view", "constellation"]);
    assert!(default == constellation);
    let svg = constellation;
    assert!(svg.contains("<title>art::glyph</title>"));
    // A flat module keeps one function ring.
    assert!(!svg.contains("data-mini"));
    assert_edges(&svg, [(("render", "art"), 360)]);
    let document = Document::parse(&svg).unwrap();
    assert_eq!(
        document
            .descendants()
            .filter(|n| n.attribute("data-kind") == Some("member"))
            .count(),
        182
    );
    let mut names = BTreeSet::new();
    let mut paths = BTreeSet::new();
    for line in document
        .descendants()
        .filter(|n| n.has_attribute("data-trace"))
    {
        let title = line.first_element_child().unwrap().text().unwrap();
        assert!(names.insert(title));
        let path = line.children().find(|n| n.has_tag_name("path")).unwrap();
        let d = path.attribute("d").unwrap();
        assert!(paths.insert(d));
        assert_eq!(d.matches('M').count(), 1, "one continuous call");
        assert!(d.contains(['C', 'Q']));
        if title.ends_with("× 2") {
            assert_eq!(
                line.parent_element().unwrap().attribute("data-from"),
                Some("render")
            );
        }
    }
    assert_eq!(names.len(), 360);
    for i in 0..180 {
        assert!(names.contains(format!("render::draw_{i} → render::frame × 1").as_str()));
        assert!(names.contains(format!("render::draw_{i} → art::glyph::draw × 2").as_str()));
    }
    assert_eq!(
        circles(&svg),
        BTreeMap::from([
            ("art".to_owned(), (1, 0)),
            ("empty".to_owned(), (0, 0)),
            ("render".to_owned(), (181, 180))
        ])
    );
    assert!(!svg.contains("NaN"));
}

#[test]
fn a_free_function_sits_beside_child_modules_and_keeps_its_calls() {
    let extra: String = (0..50).map(|i| format!("fn star_{i}() {{}}")).collect();
    let source = format!(
        "mod sky {{
            pub fn draw() {{ pen::stroke(); draw(); draw(); }}
            fn clear() {{ draw(); }}
            pub(crate) fn prepare() {{}}
            mod pen {{ pub fn stroke() {{}} {extra} }}
        }}"
    );
    let svg = draw(&source, &[]);
    let doc = Document::parse(&svg).unwrap();
    let mut members = BTreeMap::new();
    let mut modules = Vec::new();
    let mut traces = BTreeSet::new();
    for node in doc.descendants() {
        let title = || node.first_element_child().unwrap().text().unwrap();
        if node.has_attribute("data-mini") {
            modules.push(title());
        } else if node.attribute("data-kind") == Some("member") {
            let public = node
                .descendants()
                .find(|n| n.attribute("class") == Some("public"));
            if let Some(mark) = public {
                assert_eq!(mark.children().filter(|n| n.is_element()).count(), 1);
                assert!(mark.first_element_child().unwrap().has_attribute("fill"));
            }
            assert!(members.insert(title(), public.is_some()).is_none());
        } else if node.has_attribute("data-trace") {
            assert!(traces.insert(title()));
            // All callers in this fixture are free functions. Only the
            // child module supplies its own incoming marker.
            assert!(node.children().any(|n| n.has_tag_name("circle")));
            let arrow = node
                .children()
                .any(|n| n.has_tag_name("path") && n.has_attribute("fill"));
            assert_eq!(arrow, title().contains("→ sky::draw "));
            assert!(node.last_element_child().unwrap().has_attribute("stroke"));
        }
    }
    assert_eq!(modules, ["sky::pen"]);
    assert_eq!(
        members,
        BTreeMap::from([
            ("sky::clear", false),
            ("sky::draw", true),
            ("sky::prepare", false)
        ])
    );
    assert_eq!(
        traces,
        BTreeSet::from([
            "sky::clear → sky::draw × 1",
            "sky::draw → sky::draw × 2",
            "sky::draw → sky::pen::stroke × 1",
        ])
    );
}

#[test]
fn a_nested_map_shows_each_function_once_and_keeps_calls_on_their_own_level() {
    let extra: String = (0..50).map(|i| format!("fn star_{i}() {{}}")).collect();
    let source = format!(
        "mod sky {{ pub mod north {{
            pub mod clock {{ pub fn tick() {{ reset(); super::bell::ring(); }} fn reset() {{}} {extra} }}
            pub mod bell {{ pub fn ring() {{ crate::listen(); }} }}
        }} }}
        fn listen() {{}}
        fn main() {{ sky::north::clock::tick(); sky::north::clock::tick(); }}"
    );
    let svg = draw(&source, &[]);
    let doc = Document::parse(&svg).unwrap();
    let inset = doc
        .descendants()
        .find(|n| {
            n.attribute("data-kind") == Some("module")
                && n.first_element_child().and_then(|title| title.text()) == Some("sky")
        })
        .unwrap();
    assert!(!inset.descendants().any(|n| n.has_attribute("data-wave")));
    assert!(inset.descendants().any(|n| n.text() == Some("sky::north")));
    let children: BTreeSet<_> = inset
        .descendants()
        .filter(|n| n.has_attribute("data-mini"))
        .map(|n| n.first_element_child().unwrap().text().unwrap())
        .collect();
    assert_eq!(
        children,
        BTreeSet::from(["sky::north::clock", "sky::north::bell"])
    );
    let functions: BTreeSet<_> = inset
        .descendants()
        .filter(|n| n.has_attribute("data-ray"))
        .map(|n| n.first_element_child().unwrap().text().unwrap())
        .collect();
    assert_eq!(functions.len(), 53);
    assert!(functions.contains("sky::north::clock::reset"));

    // Only the call between children is visible in the miniature.
    // The two calls to tick share one incoming continuation at the rim.
    let pairs: Vec<_> = inset
        .descendants()
        .filter(|n| n.has_attribute("data-trace"))
        .map(|n| n.first_element_child().unwrap().text().unwrap())
        .collect();
    assert_eq!(
        pairs,
        ["sky::north::clock::tick → sky::north::bell::ring × 1"]
    );
    let opened = draw(&source, &["--item", "sky::north"]);
    assert!(
        opened.contains("<title>sky::north::clock::tick → sky::north::clock::reset × 1</title>")
    );
    let mut outside: BTreeMap<_, _> = doc
        .descendants()
        .filter(|n| {
            n.parent_element()
                .is_some_and(|p| p.has_attribute("data-from"))
        })
        .filter_map(|n| {
            Some((
                n.attribute("data-trace")?,
                n.last_element_child()?.attribute("stroke")?,
            ))
        })
        .collect();
    assert_eq!(outside.len(), 2);
    for lead in inset.descendants().filter(|n| n.has_attribute("data-lead")) {
        let opacity: f64 = lead.attribute("stroke-opacity").unwrap().parse().unwrap();
        assert!(opacity > 0. && opacity < 0.5);
        assert_eq!(
            lead.attribute("fill-opacity"),
            lead.attribute("stroke-opacity")
        );
        let ink = outside
            .remove(lead.attribute("data-lead").unwrap())
            .unwrap();
        assert_eq!(
            lead.last_element_child().unwrap().attribute("stroke"),
            Some(ink)
        );
        assert!(!lead.has_attribute("data-rim"));
    }
    assert!(outside.is_empty());
    assert_edges(&svg, [(("lib.rs", "sky"), 2), (("sky", "lib.rs"), 1)]);
}

#[test]
fn a_flat_file_and_a_wide_tree_keep_every_leaf() {
    for (n, flat) in [(145, true), (110, false)] {
        let source: String = (0..n)
            .map(|i| {
                if flat {
                    format!("fn star_{i}() {{}}")
                } else {
                    format!("mod star_{i} {{ fn glow() {{}} }}")
                }
            })
            .collect();
        let svg = draw(&source, &[]);
        let groups = circles(&svg);
        assert_eq!(groups.len(), if flat { 4 } else { n });
        assert_eq!(groups.values().map(|(count, _)| *count).sum::<usize>(), n);
    }
}

#[test]
fn selecting_a_module_rebases_its_children_and_its_own_functions() {
    let svg = draw(CLOCK, &["--view", "constellation", "--item", "dial"]);
    assert_eq!(
        circles(&svg),
        BTreeMap::from([("hands".to_owned(), (2, 0)), ("dial".to_owned(), (1, 0))])
    );
    assert_edges(&svg, [(("hands", "dial"), 2)]);
}

#[test]
fn a_block_import_shadows_only_inside_that_block_even_before_its_declaration() {
    let svg = draw(
        r#"
        mod left { pub fn render() {} }
        mod right { pub fn draw() {} }
        use crate::left::render;
        fn run() {
            {
                render();
                use crate::right::draw as render;
            }
            render();
        }
    "#,
        &["--view", "calls", "--item", "run"],
    );
    assert_edges(
        &svg,
        [(("run", "left::render"), 1), (("run", "right::draw"), 1)],
    );
}

#[test]
fn destructuring_does_not_turn_callback_variables_into_function_edges() {
    let svg = draw(
        r#"
        fn write() {}
        fn run() {
            let (write, _) = (|| {}, 0);
            write();
        }
        fn other() {
            { let Some(write) = Some(|| {}) else { return }; write(); }
            { write(); fn write() {} }
            for write in [|| {}] { write(); }
            if let Some(write) = Some(|| {}) { write(); } else { write(); }
            match Some(|| {}) { Some(write) => write(), None => {} }
            write();
        }
    "#,
        &["--view", "calls", "--item", "write"],
    );
    assert_edges(&svg, [(("other", "write"), 2)]);
}

#[test]
fn self_calls_can_reach_methods_defined_in_a_sibling_module() {
    let svg = draw(
        r#"
        struct Pen;
        mod art {
            impl crate::Pen {
                pub fn draw(&self) { self.ink(); }
            }
        }
        mod color {
            use super::Pen;
            impl Pen { pub fn ink(&self) {} }
        }
        fn paint(p: &Pen) { p.draw(); }
    "#,
        &["--view", "calls", "--item", "art"],
    );
    assert_edges(
        &svg,
        [
            (("paint", "art::Pen::draw"), 1),
            (("art::Pen::draw", "color::Pen::ink"), 1),
        ],
    );
}

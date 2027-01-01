//! Real, self-contained viewer files. Generate once with Cargo's test binary
//! and keep them in a temporary directory for the duration of the suite.
use std::{fs, path::Path, process::Command};
use tempfile::TempDir;
use url::Url;

pub struct Drawings(TempDir);

impl Drawings {
    pub fn url(&self, name: &str) -> String {
        let file = self.0.path().join(format!("{name}.html"));
        Url::from_file_path(file.canonicalize().unwrap())
            .unwrap()
            .into()
    }

    pub fn new() -> Self {
        let output = tempfile::tempdir().unwrap();
        let dir = output.path();
        let draw = |name: &str, source: &Path, args: &[&str]| {
            let result = Command::new(env!("CARGO_BIN_EXE_cargo-arcanum"))
                .args(args)
                .arg(source)
                .arg("-o")
                .arg(dir.join(format!("{name}.html")))
                .output()
                .unwrap();
            assert!(
                result.status.success(),
                "{name} failed\n{}",
                String::from_utf8_lossy(&result.stderr)
            );
        };
        let sample = |name: &str, code: &str| {
            let source = dir.join(format!("{name}.rs"));
            fs::write(&source, code).unwrap();
            source
        };
        let clock = Path::new("gallery/clock/clock.rs");
        let beacons = Path::new("gallery/beacons/beacons.rs");
        let orbits = Path::new("gallery/orbits/orbits.rs");
        let calls = &["--view", "calls"];
        draw("clock", clock, &[]);
        draw("clock-bands", clock, calls);
        draw("chart", clock, &["--item", "hands::hour"]);
        draw("dial", clock, &["--item", "dial"]);
        draw("hands", clock, &["--item", "hands"]);
        draw("orbits", orbits, &[]);
        draw(
            "orbit",
            orbits,
            &["--item", "Orbit", "--view", "constellation"],
        );
        draw("point", orbits, &["--item", "Point"]);
        draw(
            "snowflake",
            Path::new("gallery/snowflake/snowflake.rs"),
            &[],
        );
        draw("bands", beacons, calls);
        draw(
            "harbour",
            beacons,
            &["--view", "calls", "--item", "harbour"],
        );
        let single = sample(
            "euclid",
            "pub fn gcd(a: u64, b: u64) -> u64 { if b == 0 { a } else { gcd(b, a % b) } }",
        );
        draw("single", &single, &[]);
        draw("recursive", &single, &["--item", "gcd", "--view", "calls"]);

        let mut brushes = "struct Brush; impl Brush { fn stroke(&self) {} }
            struct Ink; struct Paper; fn mix(a: &Ink) -> Paper { Paper }"
            .to_owned();
        for i in 0..51 {
            brushes.push_str(&format!("fn paint{i:02}(b: &Brush) {{}}"));
        }
        draw("brushes", &sample("brushes", &brushes), &[]);

        let mut crowded = String::from("mod inks {");
        for i in 0..12 {
            crowded.push_str(&format!(
                "mod long_module_name_{i:02} {{ pub fn mix() {{
                super::long_module_name_{:02}::mix(); }} }}",
                (i + 5) % 12
            ));
        }
        crowded.push('}');
        draw("crowded", &sample("crowded", &crowded), calls);

        let mut types = String::from("mod lens {");
        for i in 0..55 {
            types.push_str(&format!("struct Sample{i:02};"));
        }
        types.push_str(
            "impl LensMaker for Sample00 {} }
            mod outside { impl super::lens::Sample54 {} }
            mod shape { pub struct Lens; }
            mod controls { pub trait Adjust { fn focus(&mut self) -> f64; } }
            mod optics {
                use super::shape::Lens;
                use super::controls::Adjust;
                struct Data;
                mod empty { pub struct Filter; }
                mod filters { mod colour { fn red() {} fn blue() {} } }
                impl Lens { fn polish(&self) {} }
                impl Adjust for Lens { fn focus(&mut self) -> f64 { self.polish(); 0.5 } }
            }",
        );
        draw("types", &sample("types", &types), &[]);

        let mut dense = String::from("mod receiver { pub fn collect() {} } mod sender {");
        for i in 0..320 {
            dense.push_str(&format!(
                "fn run{i:03}() {{ run{:03}(); crate::receiver::collect(); }}",
                (i + 1) % 320
            ));
        }
        dense.push('}');
        draw(
            "dense",
            &sample("dense", &dense),
            &["--view", "calls", "--theme", "latte", "--background"],
        );

        let stars: String = (0..50).map(|i| format!("fn star_{i}() {{}}")).collect();
        let nested = sample(
            "nested",
            &[
                "mod sky { pub mod north {
                pub mod clock { pub fn tick() { reset(); super::bell::ring(); } fn reset() {}",
                &stars,
                "} pub mod bell { pub fn ring() { crate::listen(); } } } }
             fn listen() {} fn main() { sky::north::clock::tick(); sky::north::clock::tick(); }",
            ]
            .concat(),
        );
        draw("nested", &nested, &[]);
        draw("nested-bands", &nested, calls);
        let deep = format!(
            "fn main() {{}}{}pub struct Clock; impl Clock {{ pub fn tick(&self) {{}} }}{}",
            "mod deeper { fn other() {} ".repeat(18),
            "}".repeat(18)
        );
        draw("deep", &sample("deep", &deep), &[]);

        let mixed = sample(
            "mixed",
            &[
                "mod sky { pub mod chart {
                pub struct Point; struct Brush; pub(crate) trait Ink {}
                impl Brush { fn paint() { pen::stroke(); } fn dab() { Self::paint(); } }
                pub fn draw() { pen::stroke(); draw(); draw(); }
                fn mark_newly_hidden_entities_invisible(previously_visible: &[u32],
                    newly_hidden: &[u32], visibility: &mut [bool]) {}
                mod pen { pub fn stroke() {}",
                &stars,
                "} } pub mod light { pub fn shine() { super::chart::draw(); } } }",
            ]
            .concat(),
        );
        draw("mixed", &mixed, &[]);

        let mut bands = fs::read_to_string(beacons).unwrap();
        bands.push_str(
            "mod users { mod child { fn call() {} } struct Key; impl Key { fn unlock(&self) {} }",
        );
        for i in 0..52 {
            bands.push_str(&format!("fn read{i}() {{}}"));
        }
        bands.push_str("} mod data { pub struct Point; pub fn make() -> Point { Point } }");
        let bands = sample("mixed_bands", &bands);
        draw("mixed-bands", &bands, calls);
        draw("no-bands", &bands, &["--view", "calls", "--item", "data"]);

        let root = dir.join("observatory");
        fs::create_dir_all(root.join("src")).unwrap();
        fs::create_dir_all(root.join("glass/src")).unwrap();
        let manifest = root.join("Cargo.toml");
        fs::write(
            &manifest,
            "[package]
            name = 'observatory'
            version = '0.1.0'
            edition = '2024'
            [workspace]
            members = ['glass']
            [dependencies]
            glass = { path = 'glass' }",
        )
        .unwrap();
        fs::write(
            root.join("src/main.rs"),
            "fn main() { observatory::observe(); }",
        )
        .unwrap();
        fs::write(
            root.join("src/lib.rs"),
            "pub fn observe() { glass::lens::focus(); }
            pub mod preview { pub fn point() { super::observe(); } }",
        )
        .unwrap();
        fs::write(
            root.join("glass/Cargo.toml"),
            "[package]\nname='glass'\nversion='0.1.0'\nedition='2024'",
        )
        .unwrap();
        fs::write(
            root.join("glass/src/lib.rs"),
            "pub mod lens { pub fn focus() {} }",
        )
        .unwrap();
        draw("workspace", &manifest, &["--workspace", "--manifest-path"]);
        Self(output)
    }
}

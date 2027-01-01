//! Stream one PNG per timestamp to render.py, without a directory of 4K stills.
#[path = "../../tests/browser/driver.rs"]
mod driver;

use anyhow::{Context, Result, ensure};
use base64::{Engine, prelude::BASE64_STANDARD};
use clap::Parser;
use driver::Page;
use serde_json::json;
use std::{
    fs,
    io::{self, BufRead, Write},
    path::PathBuf,
};

#[derive(Parser)]
struct Options {
    #[arg(long)]
    width: u32,
    #[arg(long)]
    portrait: bool,
    #[arg(long)]
    preview: bool,
    #[arg(long, default_value = "target/film")]
    build: PathBuf,
}

const SHOTS: [(u32, &str); 4] = [
    (0, "bevy"),
    (16, "cargo-semver-checks"),
    (24, "beacons"),
    (34, "orbits"),
];

fn render(page: &Page, opts: Options) -> Result<()> {
    let inputs = opts.build.join("inputs");
    let brand = fs::read_to_string(inputs.join("arcanum.html"))
        .context("Run gallery/film/prepare.py first")?;
    let sigil = brand
        .split_once("id=\"drawing\">")
        .and_then(|(_, s)| s.split_once("</script>"))
        .context("Missing Arcanum sigil")?
        .0;
    let (w, h) = if opts.portrait {
        (720, 1280)
    } else {
        (1280, 720)
    };
    page.scale(w, h, opts.width as f64 / 1280.);
    let src = PathBuf::from("gallery/film/src");
    let mut stage = String::from("async options => {\n");
    for script in [
        "stage",
        "motion",
        "art",
        "tour",
        "workspace",
        "thread",
        "harbour",
        "poster",
        "teaser",
    ] {
        stage.push_str(&fs::read_to_string(src.join(format!("{script}.js")))?);
        stage.push('\n');
    }
    stage.push_str(
        "await document.fonts.ready;
        const scene = stageFilm(options);
        window.frameAt = await tour(scene, lettering(scene), options);
    }",
    );
    let mut playing = "";
    let mut output = io::stdout().lock();
    for line in io::stdin().lock().lines() {
        let time: f64 = line?.parse()?;
        ensure!(time.is_finite() && time >= 0., "Invalid timestamp {time}");
        let project = SHOTS
            .iter()
            .rev()
            .find(|(cut, _)| time >= f64::from(*cut))
            .unwrap()
            .1;
        if playing != project {
            // A cut releases the previous workspace before drawing the next.
            let path = inputs.join(format!("{project}.html"));
            ensure!(
                path.is_file(),
                "Missing {}. Run gallery/film/prepare.py first.",
                path.display()
            );
            page.file(&path, "");
            page.settled();
            let mut options = json!({
                "project":project, "width":w, "height":h, "sigil":sigil,
                "preview":opts.preview, "cuts":SHOTS.map(|(t,_)|t)[1..]
            });
            if project == "orbits" {
                options["room"] = BASE64_STANDARD
                    .encode(fs::read(src.join("room.webp"))?)
                    .into();
            }
            page.call(&stage, options);
            if opts.preview && project == "orbits" {
                let ink = page.js("inkProof");
                fs::write(
                    opts.build.join("orrery-ink.svg"),
                    ink.as_str().context("Missing print proof")?,
                )?;
            }
            playing = project;
        }
        // The film canvas already returns a newline-free base64 PNG.
        let frame = page.call("frameAt", json!(time));
        writeln!(output, "{}", frame.as_str().context("Missing frame")?)?;
        output.flush()?;
    }
    Ok(())
}

fn main() -> Result<()> {
    let opts = Options::parse();
    let page = Page::launch(&["--disable-gpu", "--font-render-hinting=none"])?;
    page.verify(|| render(&page, opts))
}

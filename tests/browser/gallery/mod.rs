//! Build the public gallery from the same offline drawings that readers get.
//! This is the only test that fetches public projects or writes site assets.
mod capture;
mod check;

use crate::Page;
use anyhow::{Context, Result, ensure};
use pulldown_cmark::{Options, Parser, html};
use serde::Deserialize;
use serde_json::json;
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

const REPO: &str = "https://github.com/Uncarnate/cargo-arcanum";
const BASE: &str = "https://uncarnate.github.io/cargo-arcanum/";

#[derive(Deserialize)]
struct Drawing {
    name: String,
    title: String,
    hint: String,
    project: Option<Project>,
}

#[derive(Deserialize)]
struct Project {
    owner: String,
    revision: String,
    module: String,
    #[serde(default)]
    package: bool,
}

impl Drawing {
    fn example(&self) -> bool {
        self.project.is_none() && self.name != "arcanum"
    }

    fn preview(&self) -> String {
        let Some(project) = &self.project else {
            return self.name.clone();
        };
        let member = &project.module;
        let suffix = if *member == self.name.replace('-', "_") {
            "lib"
        } else {
            member.rsplit("::").next().unwrap().trim_end_matches(".rs")
        };
        format!("{}-{suffix}", self.name)
    }
}

impl Project {
    fn checkout(&self, projects: &Path, name: &str) -> Result<PathBuf> {
        let path = projects.join(name);
        let git = |args: &[&str]| -> Result<String> {
            let out = Command::new("git").args(args).current_dir(&path).output()?;
            ensure!(
                out.status.success(),
                "git {} failed in {}: {}",
                args[0],
                path.display(),
                String::from_utf8_lossy(&out.stderr)
            );
            Ok(String::from_utf8(out.stdout)?.trim().to_string())
        };
        if !path.exists() {
            fs::create_dir_all(&path)?;
            git(&["init", "-q"])?;
            let remote = format!("https://github.com/{}/{name}.git", self.owner);
            git(&["fetch", "--depth=1", "--no-tags", &remote, &self.revision])?;
            git(&["checkout", "-q", "--detach", "FETCH_HEAD"])?;
        }
        ensure!(
            git(&["rev-parse", "HEAD"])? == self.revision
                && git(&["status", "--porcelain"])?.is_empty(),
            "Expected a clean {name} checkout at {}",
            self.revision
        );
        Ok(path.join("Cargo.toml"))
    }
}

fn draw(output: &Path, manifest: Option<&Path>, flags: &[&str]) -> Result<()> {
    // Keep the working directory in Arcanum, outside the downloaded projects.
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_cargo-arcanum"));
    if let Some(path) = manifest {
        cmd.arg("--manifest-path").arg(path);
    }
    let status = cmd.args(flags).arg("-o").arg(output).status()?;
    ensure!(status.success(), "Could not draw {}", output.display());
    Ok(())
}

fn navigation(path: &Path, name: &str) -> Result<()> {
    // Only hosted copies link back to the gallery. Give slow connections
    // feedback while the browser parses the embedded map.
    let map = fs::read_to_string(path)?;
    ensure!(
        map.matches("<header>").count() == 1 && map.matches("<main ").count() == 1,
        "Expected one viewer and header in {name}"
    );
    let back = fs::read_to_string("gallery/pages/back.html")?.replace("MAP_ID", name);
    let loading = r#"<p id="loading-map" role="status" style="position:fixed;inset:45% 0 auto;text-align:center">Loading map…</p>"#;
    fs::write(
        path,
        map.replacen("<main ", &format!("{loading}\n<main "), 1)
            .replacen("<header>", &format!("<header>\n{back}"), 1),
    )?;
    Ok(())
}

fn maps(drawings: &[Drawing], site: &Path, work: &Path) -> Result<()> {
    let projects = env::var_os("ARCANUM_PROJECTS")
        .map(PathBuf::from)
        .unwrap_or_else(|| work.join("projects"));
    for drawing in drawings {
        let name = &drawing.name;
        let path = site.join(format!("{name}.html"));
        if let Some(project) = &drawing.project {
            let manifest = project.checkout(&projects, name)?;
            let flags: &[&str] = if project.package {
                &[]
            } else {
                &["--workspace"]
            };
            draw(&path, Some(&manifest), flags)?;
            if name == "bevy" {
                let tests = site.join("bevy-with-tests.html");
                draw(&tests, Some(&manifest), &["--workspace", "--tests"])?;
                navigation(&tests, name)?;
            }
            if name == "cargo-semver-checks" {
                draw(
                    &work.join("images/cargo-semver-checks-all-queries.html"),
                    Some(&manifest),
                    &["--view", "calls", "--item", "SemverQuery::all_queries"],
                )?;
            }
        } else if drawing.example() {
            fs::copy(format!("gallery/{name}/arcanum.html"), &path)?;
        } else {
            draw(&path, None, &[])?;
        }
        navigation(&path, name)?;
    }
    Ok(())
}

fn size(site: &Path, name: &str) -> Result<String> {
    let n = site.join(format!("{name}.html")).metadata()?.len() as f64;
    Ok(if n >= 1_000_000. {
        format!("{:.1} MB", n / 1_000_000.)
    } else {
        format!("{:.0} KB", n / 1000.)
    })
}

fn gallery(drawings: &[Drawing], site: &Path) -> Result<()> {
    let mut cards = String::new();
    let template = fs::read_to_string("gallery/pages/card.html")?;
    let tests = size(site, "bevy-with-tests")?;
    for drawing in drawings {
        let name = &drawing.name;
        let source = if let Some(p) = &drawing.project {
            format!("https://github.com/{}/{name}/tree/{}", p.owner, p.revision)
        } else if drawing.example() {
            format!("{REPO}/blob/main/gallery/{name}/{name}.rs")
        } else {
            format!("{REPO}/tree/main/src")
        };
        let download = if name == "arcanum" {
            "arcanum.html".to_owned()
        } else {
            format!("arcanum-{name}.html")
        };
        cards.push_str(
            &template
                .replace("{name}", name)
                .replace("{title}", &drawing.title)
                .replace(
                    "{kind}",
                    if drawing.example() {
                        "example"
                    } else {
                        "project"
                    },
                )
                .replace("{hint}", &drawing.hint)
                .replace("{tests_size}", &tests)
                .replace("{preview}", &drawing.preview())
                .replace("{source}", &source)
                .replace("{download}", &download)
                .replace("{size}", &size(site, name)?),
        );
    }
    for asset in [
        "gallery/pages/style.css",
        "gallery/pages/guide.css",
        "gallery/pages/sigil.svg",
        "gallery/pages/sky.svg",
        "assets/Almendra-Italic.ttf",
        "assets/OFL.txt",
        "gallery/rose/window.svg",
        "gallery/film/arcanum-tour.mp4",
        "gallery/film/arcanum-tour-still.webp",
        "gallery/film/arcanum-tour-portrait.mp4",
        "gallery/film/arcanum-tour-portrait-still.webp",
        "gallery/film/arcanum-tour.en.vtt",
        "gallery/film/arcanum-tour.fr-CA.vtt",
    ] {
        fs::copy(asset, site.join(Path::new(asset).file_name().unwrap()))?;
    }
    let index =
        fs::read_to_string("gallery/pages/index.html")?.replace("<!-- drawings -->", &cards);
    fs::write(site.join("index.html"), index)?;
    Ok(())
}

fn guide(page: &Page, site: &Path, images: &Path) -> Result<()> {
    let source = fs::read_to_string("GUIDE.md")?;
    // Skip the manual contents list used on GitHub.
    let start = source.find("## ").context("GUIDE.md has no sections")?;
    let mut article = String::new();
    html::push_html(
        &mut article,
        Parser::new_ext(&source[start..], Options::ENABLE_TABLES),
    );
    page.open("about:blank");
    let result = page.call(
        &fs::read_to_string("gallery/pages/guide.js")?,
        json!({"html":article,"repo":REPO,"base":BASE}),
    );
    let assets = site.join("illustrations");
    fs::create_dir_all(&assets)?;
    for link in result["files"].as_array().unwrap() {
        let path = Path::new(link.as_str().unwrap());
        match path.extension().and_then(|ext| ext.to_str()) {
            Some("webp" | "svg") => {
                let src = if path.starts_with("gallery")
                    && path.extension().unwrap() == "webp"
                    && !path.starts_with("gallery/film")
                {
                    images.join(path.strip_prefix("gallery")?)
                } else {
                    path.to_owned()
                };
                fs::copy(&src, assets.join(path.file_name().unwrap()))
                    .with_context(|| format!("Copying {}", src.display()))?;
            }
            _ => ensure!(path.is_file(), "Missing GUIDE.md link {}", path.display()),
        }
    }
    fs::copy(
        images.join("previews/hour-angle.webp"),
        assets.join("hour-angle.webp"),
    )?;
    let output = fs::read_to_string("gallery/pages/guide.html")?
        .replace("<!-- contents -->", result["contents"].as_str().unwrap())
        .replace("<!-- guide -->", result["article"].as_str().unwrap());
    fs::write(site.join("guide.html"), output)?;
    Ok(())
}

pub fn pages() -> Result<()> {
    let drawings: Vec<Drawing> = serde_json::from_slice(&fs::read("gallery/pages/drawings.json")?)?;
    let site = env::var_os("ARCANUM_PAGES_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| "target/pages".into());
    fs::create_dir_all(&site)?;
    let temp = tempfile::tempdir()?;
    let work = temp.path();
    let images = work.join("images");
    fs::create_dir(&images)?;
    maps(&drawings, &site, work)?;
    gallery(&drawings, &site)?;
    let page = Page::launch(&[])?;
    page.verify(|| {
        capture::images(&page, &drawings, &site, &images)?;
        guide(&page, &site, &images)?;
        check::gallery(&page, &drawings, &site)
    })?;
    // Only replace tracked artwork on explicit request, after checking the site.
    if let Some(dir) = env::var_os("ARCANUM_IMAGES") {
        for group in ["projects", "previews"] {
            let dest = Path::new(&dir).join(group);
            fs::create_dir_all(&dest)?;
            for entry in fs::read_dir(images.join(group))? {
                let entry = entry?;
                fs::copy(entry.path(), dest.join(entry.file_name()))?;
            }
        }
    }
    Ok(())
}

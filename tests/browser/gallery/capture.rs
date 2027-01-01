//! Take the same shots for the website, the guide and the repository.
//! Use the viewer's canvas for WebP encoding and thumbnail scaling.
use super::Drawing;
use crate::Page;
use anyhow::{Context, Result};
use base64::{Engine, prelude::BASE64_STANDARD};
use serde_json::Value;
use std::{fs, path::Path};
use thirtyfour::Key;

fn save(dir: &Path, name: &str, image: Value) -> Result<()> {
    let bytes = image
        .as_str()
        .and_then(|s| s.strip_prefix("data:image/webp;base64,"))
        .context("The browser must support WebP canvas export")?;
    fs::write(
        dir.join(format!("{name}.webp")),
        BASE64_STANDARD.decode(bytes)?,
    )?;
    Ok(())
}

fn open(page: &Page, site: &Path, name: &str, fragment: &str) {
    page.file(&site.join(format!("{name}.html")), fragment);
    page.settled();
}

fn find(page: &Page, query: &str) {
    page.el("#find").click();
    page.search().fill(query);
    page.key(Key::Enter);
    page.el(".toggle").focused();
}

// The detail canvas includes extra space for panning. Use just the visible
// rectangle and any pinned trace, without the viewer controls.
fn visible(page: &Page) -> Value {
    page.settled();
    page.js(r#"(() => {
        const canvas = document.createElement('canvas'), view = camera();
        render(canvas, view, innerWidth, innerHeight, view.cx, view.cy);
        if (!overlay.hidden) {
            const ctx = canvas.getContext('2d');
            ctx.resetTransform();
            ctx.drawImage(overlay, 0, 0);
        }
        return canvas.toDataURL('image/webp', .94);
    })()"#)
}

fn projects(page: &Page, drawings: &[Drawing], site: &Path, dir: &Path) -> Result<()> {
    page.viewport(2160, 2160);
    for drawing in drawings {
        let Some(project) = &drawing.project else {
            continue;
        };
        let name = &drawing.name;
        open(page, site, name, "");
        let root = page.js("regions[0].heading");
        // Restore the printed key on the whole sheet.
        page.run(
            r#"const key = art.querySelector('.map-key');
            if (key) {
                key.parentElement.omit = false;
                snapshot = null;
                draw();
                key.parentElement.omit = true;
            }"#,
        );
        save(dir, name, page.js("sheet.toDataURL('image/webp', .94)"))?;
        open(page, site, name, &format!("module={}", project.module));
        page.el("h1 em")
            .text(&format!("{}::{}", root.as_str().unwrap(), project.module));
        let image = visible(page);
        let preview = drawing.preview();
        // The smaller card uses the exact crop of the full-size project image.
        let thumb = page.call(
            r#"async src => {
            const img = new Image(), canvas = document.createElement('canvas');
            img.src = src;
            await img.decode();
            canvas.width = canvas.height = 840;
            const ctx = canvas.getContext('2d');
            ctx.imageSmoothingQuality = 'high';
            ctx.drawImage(img, 0, 0, 840, 840);
            return canvas.toDataURL('image/webp', .88);
        }"#,
            image.clone(),
        );
        save(dir, &preview, image)?;
        save(site, &preview, thumb)?;
    }

    // Trace highlights are sized in screen pixels. Keep them legible at README
    // width while saving the same 2160 px as the other project images.
    page.scale(900, 900, 2.4);
    for suffix in ["", "-with-tests"] {
        open(page, site, &format!("bevy{suffix}"), "");
        find(page, "bevy_ecs::world::World::new");
        page.run("showSelections(currentPin.item.calls, {traces: true})");
        save(dir, &format!("bevy-world-new{suffix}"), visible(page))?;
    }
    Ok(())
}

fn guide(page: &Page, site: &Path, dir: &Path) -> Result<()> {
    page.scale(640, 640, 1.75);
    for (project, fragment, name) in [
        ("zola", "module=imageproc::processor", "processor"),
        ("zola", "module=imageproc::format", "format"),
        ("orbits", "type=orrery::Orbit", "orbit"),
        ("orbits", "type=orrery::Point", "point"),
        ("arcanum", "module=art", "art"),
        ("clock", "module=dial", "dial"),
    ] {
        open(page, site, project, fragment);
        assert!(
            page.el("h1 em")
                .content()
                .to_lowercase()
                .ends_with(&format!("::{name}"))
        );
        save(dir, name, visible(page))?;
    }
    page.run("const pair = [ids.get('dial::hands::hour'), ids.get('dial::angle')]; pin(linesByPair.get(pair.join(' ')))");
    page.el(".selection").contains("hour");
    save(dir, "hour-angle", visible(page))?;

    // Compare a signature with an implementation without moving the camera.
    open(page, site, "beacons", "module=harbour");
    find(page, "lights()");
    page.run(
        "const fn = currentPin.item;
        const peers = [...signatureTypes.get(fn.nodeId).peers.keys()];
        showSelections([fn, ...peers, 'harbour::Beacon'], {signature: peers})",
    );
    page.wait("signatureRoutes?.length === 2");
    save(dir, "lights", visible(page))?;
    page.run("pin('harbour::Beacon')");
    page.el(".impl-summary")
        .contains("Implemented by Buoy, Lighthouse");
    save(dir, "beacon", visible(page))
}

pub(super) fn images(page: &Page, drawings: &[Drawing], site: &Path, images: &Path) -> Result<()> {
    let previews = images.join("previews");
    let public = images.join("projects");
    fs::create_dir_all(&previews)?;
    fs::create_dir_all(&public)?;
    page.viewport(1440, 1440);
    for drawing in drawings.iter().filter(|d| d.project.is_none()) {
        let name = drawing.name.as_str();
        open(page, site, name, "");
        // Redraw the fit canvas after all the nested circles have loaded.
        page.run("snapshot = null; draw()");
        save(site, name, page.js("sheet.toDataURL('image/webp', .96)"))?;
        if matches!(name, "clock" | "arcanum" | "rover" | "snowflake") {
            let file = format!("{name}.webp");
            fs::copy(site.join(&file), previews.join(&file))?;
        }
    }
    open(page, site, "arcanum", "module=art");
    page.el("h1 em").text("cargo_arcanum::art");
    save(site, "art", page.js("detail.toDataURL('image/webp', .96)"))?;
    guide(page, site, &previews)?;
    page.viewport(2160, 2160);
    let chart = "cargo-semver-checks-all-queries";
    open(page, images, chart, "");
    save(
        &public,
        chart,
        page.js("sheet.toDataURL('image/webp', .94)"),
    )?;
    projects(page, drawings, site, &public)
}

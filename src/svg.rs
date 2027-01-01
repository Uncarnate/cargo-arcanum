//! Small SVG writer. Coordinates use the centre of the plate as the origin,
//! with angles measured clockwise in degrees from twelve o'clock.
mod lettering;

pub(crate) use lettering::{ALMENDRA, embed_font};

use std::fmt::{self, Write};

use clap::ValueEnum;

pub const SILVER: &str = "#cdd6f4";
pub const DIM: &str = "#9399b2";
pub const BLUE: &str = "#89b4fa";
pub const GOLD: &str = "#f9e2af";
pub const MAUVE: &str = "#cba6f7";
pub const PEACH: &str = "#fab387";
pub const ROSE: &str = "#eba0ac";
pub const SKY: &str = "#89dceb";
pub const TEAL: &str = "#94e2d5";
pub const BASE: &str = "#1e1e2e";
pub const INSCRIPTION_LIMIT: usize = 36;

// Pair the same Catppuccin swatches across the two palettes. Share this
// table with the viewer so a downloaded drawing matches the CLI export.
pub const LATTE: [(&str, &str); 10] = [
    (SILVER, "#4c4f69"), // Text
    (DIM, "#7c7f93"),    // Overlay 2
    (BLUE, "#1e66f5"),
    (GOLD, "#df8e1d"), // Yellow
    (MAUVE, "#8839ef"),
    (PEACH, "#fe640b"),
    (ROSE, "#e64553"), // Maroon
    (SKY, "#04a5e5"),
    (TEAL, "#179299"),
    (BASE, "#eff1f5"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Theme {
    Mocha,
    Latte,
    Ink,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Canvas {
    Square,
    Poster,
    Wallpaper,
}

impl Canvas {
    pub fn dimensions(self) -> (f64, f64) {
        match self {
            Self::Square => (1000., 1000.),
            Self::Poster => (1000., 1000. * std::f64::consts::SQRT_2),
            Self::Wallpaper => (1000. * 16. / 9., 1000.),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Point(pub f64, pub f64);
pub const O: Point = Point(0., 0.);

pub fn polar(r: f64, angle: f64) -> Point {
    let (sin, cos) = angle.to_radians().sin_cos();
    Point(r * sin, -r * cos)
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:.3} {:.3}", self.0, self.1)
    }
}

/// XML text content, also safe when inlined into the HTML viewer.
pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '\t' | '\n' | '\r' => out.push(ch),
            '\0'..='\x1f' | '\u{fffe}' | '\u{ffff}' => out.push('\u{fffd}'),
            _ => out.push(ch),
        }
    }
    out
}

pub struct Svg {
    body: String,
    defs: String,
    symbols: usize,
    pub sector_prefix: &'static str,
    font: lettering::Font,
    theme: Theme,
    scale: f64,
    /// Smallest selectable circle or function badge in the current coordinates.
    pub smallest: f64,
}

impl Svg {
    pub fn new(theme: Theme) -> Self {
        Self {
            body: String::new(),
            defs: String::new(),
            symbols: 0,
            sector_prefix: "sector",
            font: lettering::Font::new(),
            theme,
            scale: 1.,
            smallest: f64::INFINITY,
        }
    }

    pub fn finish(self, title: &str, canvas: Canvas, background: bool) -> String {
        let (w, h) = canvas.dimensions();
        let origin = Point(-w / 2., -h / 2.);
        let size = Point(w, h);
        let mut doc = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="{:.0}" height="{:.0}" viewBox="{origin} {size}" fill="none" stroke-linecap="round" stroke-linejoin="round" font-family="Almendra, serif" font-style="italic" text-anchor="middle" role="img">
<title>{} · Arcanum</title>
<defs>{}</defs>
"#,
            w * 2.16,
            h * 2.16,
            escape(title),
            self.defs
        );
        if background {
            let color = self.pigment(BASE);
            writeln!(
                doc,
                r#"<rect x="{:.3}" y="{:.3}" width="{w:.3}" height="{h:.3}" fill="{color}"/>"#,
                origin.0, origin.1
            )
            .unwrap();
        }
        doc.push_str(&self.body);
        doc.push_str("</svg>\n");
        doc
    }

    fn pigment<'a>(&self, color: &'a str) -> &'a str {
        match self.theme {
            Theme::Mocha => color,
            Theme::Latte => LATTE
                .iter()
                .find(|(mocha, _)| *mocha == color)
                .map_or(color, |&(_, latte)| latte),
            Theme::Ink if color == BASE => "white",
            Theme::Ink => "#000",
        }
    }

    // Keep fine lines in the miniatures visible on a normal print.
    fn weight(&self, width: f64) -> f64 {
        if self.scale < 1. {
            width.max(0.36 / self.scale)
        } else {
            width
        }
    }

    /// Within small sigils, a minimum stroke would close the counters.
    /// Keep their fine detail intact for zooming and large prints.
    pub fn fine(&mut self, draw: impl FnOnce(&mut Self)) {
        let scale = self.scale;
        self.scale = self.scale.max(1.);
        draw(self);
        self.scale = scale;
    }

    pub fn circle(&mut self, p: Point, r: f64, color: &str, width: f64) {
        let color = self.pigment(color);
        let width = self.weight(width);
        writeln!(self.body, r#"<circle cx="{:.3}" cy="{:.3}" r="{r:.3}" stroke="{color}" stroke-width="{width:.3}"/>"#, p.0, p.1).unwrap();
    }

    pub fn ring(&mut self, r: f64, color: &str, width: f64) {
        self.circle(O, r, color, width);
    }

    pub fn dot(&mut self, p: Point, r: f64, color: &str) {
        let color = self.pigment(color);
        writeln!(
            self.body,
            r#"<circle cx="{:.3}" cy="{:.3}" r="{r:.3}" fill="{color}"/>"#,
            p.0, p.1
        )
        .unwrap();
    }

    pub fn path(&mut self, d: impl fmt::Display, color: &str, width: f64) {
        let color = self.pigment(color);
        let width = self.weight(width);
        writeln!(
            self.body,
            r#"<path d="{d}" stroke="{color}" stroke-width="{width:.3}"/>"#
        )
        .unwrap();
    }

    pub fn fill(&mut self, d: impl fmt::Display, color: &str) {
        let color = self.pigment(color);
        writeln!(self.body, r#"<path d="{d}" fill="{color}"/>"#).unwrap();
    }

    pub fn line(&mut self, a: Point, b: Point, color: &str, width: f64) {
        self.path(format_args!("M{a}L{b}"), color, width);
    }

    pub fn arc(&mut self, r: f64, from: f64, to: f64, color: &str, width: f64) {
        debug_assert!(to > from && to - from < 360.);
        let (a, b) = (polar(r, from), polar(r, to));
        let large = u8::from(to - from > 180.);
        self.path(
            format_args!("M{a}A{r:.3} {r:.3} 0 {large} 1 {b}"),
            color,
            width,
        );
    }

    pub fn group(&mut self, class: &str, draw: impl FnOnce(&mut Self)) {
        writeln!(self.body, r#"<g class="{class}">"#).unwrap();
        draw(self);
        self.body.push_str("</g>\n");
    }

    /// Preserve full paths even when the visible inscription is abbreviated.
    /// The viewer uses the radius to build circular hit areas.
    pub fn subject<T>(
        &mut self,
        title: &str,
        kind: &str,
        radius: f64,
        draw: impl FnOnce(&mut Self) -> T,
    ) -> T {
        writeln!(
            self.body,
            r#"<g data-kind="{kind}" data-radius="{radius}"><title>{}</title>"#,
            escape(title)
        )
        .unwrap();
        let value = draw(self);
        self.body.push_str("</g>\n");
        value
    }

    pub fn module(
        &mut self,
        name: &str,
        kind: &str,
        radius: f64,
        functions: usize,
        internal: usize,
        draw: impl FnOnce(&mut Self),
    ) {
        self.smallest = self.smallest.min(2. * radius);
        writeln!(
            self.body,
            r#"<g data-functions="{functions}" data-internal="{internal}">"#
        )
        .unwrap();
        self.subject(name, kind, radius, draw);
        self.body.push_str("</g>\n");
    }

    pub fn description(&mut self, text: impl fmt::Display) {
        writeln!(self.body, "<desc>{}</desc>", escape(&text.to_string())).unwrap();
    }

    pub fn miniature(&mut self, title: &str, draw: impl FnOnce(&mut Self)) {
        writeln!(
            self.body,
            r#"<g data-mini=""><title>{}</title>"#,
            escape(title)
        )
        .unwrap();
        draw(self);
        self.body.push_str("</g>\n");
    }

    /// A faint continuation from the parent rim to the child circle.
    pub fn lead(&mut self, (a, b): (usize, usize), opacity: f64, draw: impl FnOnce(&mut Self)) {
        writeln!(
            self.body,
            r#"<g data-lead="{a} {b}" stroke-opacity="{opacity:.3}" fill-opacity="{opacity:.3}">"#
        )
        .unwrap();
        draw(self);
        self.body.push_str("</g>\n");
    }

    pub fn ray(&mut self, id: usize, name: &str, a: Point, b: Point, color: &str, width: f64) {
        let color = self.pigment(color);
        writeln!(
            self.body,
            r#"<path data-ray="{id}" d="M{a}L{b}" stroke="{color}" stroke-width="{width:.3}"><title>{}</title></path>"#,
            escape(name)
        )
        .unwrap();
    }

    /// Several curves can share one dot or arrow. Draw it only once and let
    /// the viewer light it with any of the curves that meet there.
    pub fn port(&mut self, end: &str, i: usize, draw: impl FnOnce(&mut Self)) {
        writeln!(
            self.body,
            r#"<g data-port="{end} {i}" pointer-events="none">"#
        )
        .unwrap();
        draw(self);
        self.body.push_str("</g>\n");
    }

    pub fn guide(&mut self, d: impl fmt::Display, color: &str, width: f64) {
        self.body.push_str(r#"<g stroke-opacity=".26">"#);
        self.path(d, color, width);
        self.body.push_str("</g>\n");
    }

    /// A call between two functions. Use stable node ids on every sheet
    /// and include the full paths for readers of the standalone SVG.
    pub fn trace(
        &mut self,
        endpoints: (usize, usize),
        names: (&str, &str),
        count: usize,
        draw: impl FnOnce(&mut Self),
    ) {
        let (a, b) = endpoints;
        let (from, to) = names;
        writeln!(
            self.body,
            r#"<g data-trace="{a} {b}" data-count="{count}"><title>{} → {} × {count}</title>"#,
            escape(from),
            escape(to)
        )
        .unwrap();
        draw(self);
        self.body.push_str("</g>\n");
    }

    // Include the ends of both lines of a long name but leave the
    // calls beside and below the sigil available to click.
    pub fn hit_function(&mut self, Point(x, y): Point, radius: f64, label: f64, width: f64) {
        let r = radius * 1.08;
        let half = r.max(width / 2. + radius * 0.04);
        let (top, bottom) = (label - 0.4 * radius, label + 0.4 * radius);
        writeln!(
            self.body,
            r#"<path class="region" pointer-events="all" d="M{}A{r:.3} {r:.3} 0 0 0 {}L{} {} {} {}Z"/>"#,
            Point(x - r, y),
            Point(x + r, y),
            Point(x + half, bottom),
            Point(x + half, top),
            Point(x - half, top),
            Point(x - half, bottom)
        )
        .unwrap();
    }

    /// A transparent sector gives even a very fine inscription a hit area.
    pub fn sector(&mut self, inner: f64, outer: f64, start: f64, end: f64) {
        let large = u8::from(end - start > 180.);
        writeln!(self.body, r#"<path class="region" pointer-events="all" d="M{}A{outer:.3} {outer:.3} 0 {large} 1 {}L{}A{inner:.3} {inner:.3} 0 {large} 0 {}Z"/>"#,
            polar(outer, start), polar(outer, end), polar(inner, end), polar(inner, start)).unwrap();
    }

    pub fn connection(&mut self, from: &str, to: &str, count: usize, draw: impl FnOnce(&mut Self)) {
        let from = escape(from).replace('"', "&quot;");
        let to = escape(to).replace('"', "&quot;");
        writeln!(self.body, r#"<g data-from="{from}" data-to="{to}" data-count="{count}"><title>{from} → {to} × {count}</title>"#).unwrap();
        draw(self);
        self.body.push_str("</g>\n");
    }

    /// The offline viewer can load the fine work on demand. Standalone
    /// SVG readers see the complete drawing at every magnification.
    pub fn spoke(&mut self, draw: impl FnOnce(&mut Self)) {
        self.body.push_str("<!--spoke-->");
        draw(self);
        self.body.push_str("<!--/spoke-->");
    }

    pub fn wave(&mut self, a: Point, b: Point, color: &str, pen: f64, em: f64, badge: f64) {
        self.smallest = self.smallest.min(badge);
        let color = self.pigment(color);
        writeln!(self.body, r#"<path data-wave="{em:.4}" data-badge="{badge:.4}" d="M{a}L{b}" stroke="{color}" stroke-width="{pen:.3}" display="none"/>"#).unwrap();
    }

    pub fn at(&mut self, p: Point, angle: f64, scale: f64, draw: impl FnOnce(&mut Self)) {
        writeln!(
            self.body,
            r#"<g transform="translate({p}) rotate({angle:.4}) scale({scale:.6})">"#
        )
        .unwrap();
        let old = self.scale;
        self.scale *= scale;
        // fine() adjusts the pen scale independently of the geometry.
        let outer = std::mem::replace(&mut self.smallest, f64::INFINITY);
        draw(self);
        self.smallest = outer.min(self.smallest * scale);
        self.scale = old;
        self.body.push_str("</g>\n");
    }

    pub fn reflect(&mut self, x: f64, y: f64, draw: impl FnOnce(&mut Self)) {
        writeln!(self.body, r#"<g transform="scale({x} {y})">"#).unwrap();
        draw(self);
        self.body.push_str("</g>\n");
    }

    /// Define a shape once for every place it appears on this sheet.
    pub fn define(&mut self, draw: impl FnOnce(&mut Self)) -> String {
        let id = format!("{}{}", self.sector_prefix, self.symbols);
        self.symbols += 1;
        let start = self.body.len();
        draw(self);
        writeln!(self.defs, r#"<g id="{id}">{}</g>"#, &self.body[start..]).unwrap();
        self.body.truncate(start);
        id
    }

    pub fn stamp(&mut self, id: &str) {
        writeln!(self.body, r##"<use xlink:href="#{id}"/>"##).unwrap();
    }

    /// Engrave a sector once, then rotate copies around its centre.
    pub fn repeat(&mut self, n: usize, phase: f64, draw: impl FnOnce(&mut Self)) {
        self.repeat_at((0..n).map(|i| phase + i as f64 * 360. / n as f64), draw);
    }

    pub fn repeat_at(&mut self, angles: impl Iterator<Item = f64>, draw: impl FnOnce(&mut Self)) {
        let mut angles = angles.peekable();
        if angles.peek().is_none() {
            return;
        }
        let id = self.define(draw);
        for a in angles {
            writeln!(
                self.body,
                r##"<use xlink:href="#{id}" transform="rotate({a:.4})"/>"##
            )
            .unwrap();
        }
    }
}

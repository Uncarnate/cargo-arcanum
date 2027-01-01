//! Measure with the same font that the browser uses. A straight inscription
//! is one text run, and a curved inscription follows a circular baseline.
use std::fmt::Write;

use base64::{Engine, engine::general_purpose::STANDARD};
use rustybuzz::{Face, UnicodeBuffer, shape};

use super::{Point, SILVER, Svg, escape, polar};

pub(crate) const ALMENDRA: &[u8] = include_bytes!("../../assets/Almendra-Italic.ttf");

// Distance in em from the optical centre of the letters to the baseline.
const BASELINE: f64 = 0.255;

pub fn embed_font(svg: &mut String) {
    let font = format!(
        r#"<g id="lettering"><style>@font-face{{font-family:Almendra;font-style:italic;src:url(data:font/ttf;base64,{}) format('truetype')}}</style><metadata>{}</metadata></g>"#,
        STANDARD.encode(ALMENDRA),
        escape(include_str!("../../assets/OFL.txt")),
    );
    let start = svg.find("<defs>").expect("SVG definitions") + "<defs>".len();
    svg.insert_str(start, &font);
}

pub(super) struct Font(Face<'static>);

impl Font {
    pub fn new() -> Self {
        Self(Face::from_slice(ALMENDRA, 0).expect("bundled Almendra"))
    }

    fn advance(&self, text: &str) -> f64 {
        let mut buf = UnicodeBuffer::new();
        buf.push_str(text);
        let run = shape(&self.0, &[], buf);
        // Leave room for a local fallback when a script is outside Almendra.
        if run.glyph_infos().iter().any(|g| g.glyph_id == 0) {
            return text.chars().count() as f64;
        }
        run.glyph_positions()
            .iter()
            .map(|p| f64::from(p.x_advance))
            .sum::<f64>()
            / f64::from(self.0.units_per_em())
    }
}

impl Svg {
    /// Keep a column of short labels aligned beside its symbols.
    pub fn left_label(&mut self, Point(x, y): Point, label: &str, size: f64, color: &str) {
        let centre = x + self.font.advance(label) * size / 2.;
        self.at(Point(centre, y), 0., 1., |s| {
            s.text_run(label, 0., size, color)
        });
    }

    /// Keep a short, printable label on tight arcs. The viewer can switch
    /// to the full engraving once there are enough pixels to read it.
    pub fn arc_label(&mut self, name: &str, short: &str, r: f64, width: f64, size: f64) {
        if short == name {
            self.letter(name, r, width, size, super::SILVER);
            return;
        }
        self.body.push_str(r#"<g class="prefix">"#);
        self.letter(short, r, width, size, super::SILVER);
        self.body
            .push_str(r#"</g><g data-detail="" display="none">"#);
        self.identifier(name, r, width, size, SILVER);
        self.body.push_str("</g>\n");
    }

    /// Keep long type names legible on narrow arcs. The 44-unit band
    /// has room for three curved lines, all part of the same hit area.
    pub fn type_label(&mut self, name: &str, r: f64, width: f64, color: &str) {
        const ROW_SIZE: f64 = 7.;
        let text = shorten(name, 120);
        let mut lines = vec![(text.as_str(), self.font.advance(&text))];
        let size = loop {
            let (i, &(line, advance)) = lines
                .iter()
                .enumerate()
                .max_by(|(_, a), (_, b)| a.1.total_cmp(&b.1))
                .unwrap();
            let em = width / advance;
            // At two pixels per unit the viewer shows an 11px label at full opacity.
            if lines.len() == 1 && em >= 5.5 {
                break em.min(36.);
            }
            if em >= ROW_SIZE || lines.len() == 3 {
                break em.min(ROW_SIZE);
            }
            let Some((a, b)) = split_type(line) else {
                break em;
            };
            lines[i] = (a, self.font.advance(a));
            lines.insert(i + 1, (b, self.font.advance(b)));
        };
        let middle = (lines.len() - 1) as f64 / 2.;
        let leading = size * 1.1;
        // Keep tiny inscriptions close to their stroke, with room for every row.
        let depth = (width * 0.75).max(3. + (middle + 0.5) * leading);
        let r = r + r.signum() * (22. - depth).max(0.);
        for (i, (part, _)) in lines.into_iter().enumerate() {
            self.text_run(part, r + (middle - i as f64) * leading, size, color);
        }
    }

    /// A long snake_case name can use the space on either side of its
    /// spoke. Keep the underscore so the two lines still spell the name.
    /// Return the type size and measured width of the longest line.
    pub fn spoke_label(
        &mut self,
        name: &str,
        width: f64,
        height: f64,
        scale: f64,
        color: &str,
    ) -> (f64, f64) {
        let text = shorten(name, 120);
        let advance = self.font.advance(&text);
        let single = (width / advance).min(height).min(29. * scale);
        if single < 15. * scale
            && text == name
            && let Some((i, _)) = name
                .match_indices('_')
                .filter(|(i, _)| *i + 1 < name.len())
                .min_by_key(|(i, _)| i.abs_diff(name.len() / 2))
        {
            let (a, b) = name.split_at(i + 1);
            let longest = self.font.advance(a).max(self.font.advance(b));
            let pair = (width / longest).min(height / 2.4).min(24. * scale);
            if pair > single * 1.2 {
                for (line, y) in [(a, -0.55), (b, 0.55)] {
                    self.at(Point(0., y * pair), 0., 1., |s| {
                        s.text_run(line, 0., pair, color);
                    });
                }
                return (pair, pair * longest);
            }
        }
        self.text_run(&text, 0., single, color);
        (single, single * advance)
    }

    /// Centre the name and its upright, one-em sigil on the same arc.
    pub fn inscription(
        &mut self,
        label: &str,
        r: f64,
        size: f64,
        color: &str,
        sigil: impl FnOnce(&mut Self),
    ) {
        let text = shorten(label, super::INSCRIPTION_LIMIT);
        let advance = self.font.advance(&text);
        let span = 153_f64.to_radians();
        let gap = 0.25;
        // Fit both on the baseline, which sits slightly inside the ring.
        let size = size.min(r * span / (advance + 1. + gap + BASELINE * span));
        let half_em = (size / (r - BASELINE * size)).to_degrees() / 2.;
        self.group("inscription", |s| {
            s.at(super::O, (1. + gap) * half_em, 1., |s| {
                s.text_run(&text, r, size, color)
            });
            let p = polar(r, -(advance + gap) * half_em);
            s.at(p, 0., size / 20., |s| s.fine(|s| s.group("sigil", sigil)));
        });
    }

    /// A signed radius selects the outside or inside of a circular baseline.
    /// Zero is a straight line, used for the spokes of the call graph.
    pub fn letter(&mut self, label: &str, r: f64, max_width: f64, size: f64, color: &str) {
        let text = shorten(label, super::INSCRIPTION_LIMIT);
        self.heading(&text, r, max_width, size, color);
    }

    /// Long identifiers also appear at high zoom. Return the actual
    /// advance so a neighbouring ornament clears either end of the run.
    pub fn identifier(
        &mut self,
        label: &str,
        r: f64,
        max_width: f64,
        size: f64,
        color: &str,
    ) -> f64 {
        self.heading(&shorten(label, 120), r, max_width, size, color)
    }

    /// Fit the full Rust path in a heading without shortening it.
    pub fn heading(&mut self, label: &str, r: f64, max_width: f64, size: f64, color: &str) -> f64 {
        let advance = self.font.advance(label);
        if advance <= 0. {
            return 0.;
        }
        let size = size.min(max_width / advance);
        self.text_run(label, r, size, color);
        advance * size
    }

    fn text_run(&mut self, text: &str, r: f64, size: f64, color: &str) {
        let color = self.pigment(color);
        let text = escape(text);
        let baseline = size * BASELINE;
        if r == 0. {
            writeln!(
                self.body,
                r#"<text y="{baseline:.4}" font-size="{size:.4}" fill="{color}">{text}</text>"#
            )
            .unwrap();
        } else {
            // Both arcs read left to right. A negative radius puts the
            // baseline below the centre, with the sweep reversed.
            let id = self.symbols;
            self.symbols += 1;
            let radius = (r - baseline).abs();
            let from = polar(r - baseline, -165. * r.signum());
            let to = Point(-from.0, from.1);
            let sweep = u8::from(r > 0.);
            writeln!(
                self.defs,
                r#"<path id="arc{id}" d="M{from}A{radius:.4} {radius:.4} 0 1 {sweep} {to}"/>"#
            )
            .unwrap();
            writeln!(self.body, r##"<text font-size="{size:.4}" fill="{color}"><textPath xlink:href="#arc{id}" startOffset="50%">{text}</textPath></text>"##).unwrap();
        }
    }
}

// Prefer a module prefix on its own line. Keep separators with the word
// before them so the rows still spell the original Rust path.
fn split_type(text: &str) -> Option<(&str, &str)> {
    let (cut, _) = text
        .char_indices()
        .skip(1)
        .filter(|&(i, c)| {
            text[..i].ends_with("::")
                || text[..i].ends_with('_')
                || c.is_uppercase() && text[..i].ends_with(char::is_lowercase)
        })
        .min_by_key(|&(i, _)| (!text[..i].ends_with("::"), i.abs_diff(text.len() / 2)))?;
    Some(text.split_at(cut))
}

fn shorten(label: &str, limit: usize) -> String {
    let mut text: String = label.chars().take(limit).collect();
    if text.len() < label.len() {
        text.push('…');
    }
    text
}

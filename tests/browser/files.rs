//! Inspect the actual downloaded files independently of the viewer preview.
use crate::Page;
use base64::{Engine, prelude::BASE64_STANDARD};
use miniz_oxide::inflate::decompress_to_vec_zlib;
use regex::bytes::Regex;
use serde_json::json;
use std::{
    fs,
    time::{Duration, Instant},
};
use thirtyfour::common::print::{PrintPage, PrintParameters};

impl Page {
    /// Firefox creates a zero-byte placeholder next to the partial download.
    /// Chrome renames its temporary file when the download is complete.
    pub fn download(&self, extension: &str) -> Vec<u8> {
        let start = Instant::now();
        loop {
            let files = fs::read_dir(self.downloads.path())
                .unwrap()
                .map(|f| f.unwrap().path())
                .collect::<Vec<_>>();
            if let [path] = files.as_slice()
                && path.extension().is_some_and(|ext| ext == extension)
                && path.metadata().is_ok_and(|meta| meta.len() > 0)
            {
                let data = fs::read(path).unwrap();
                fs::remove_file(path).unwrap();
                return data;
            }
            assert!(
                start.elapsed() < Duration::from_secs(30),
                "Waiting for .{extension} download, found {files:?}"
            );
            self.poll_delay();
        }
    }
}

pub fn save(page: &Page, extension: &str) -> Vec<u8> {
    page.button(&format!("Download {}", extension.to_uppercase()))
        .click();
    page.el("#output").hidden();
    page.download(extension)
}

/// Keep the standalone document detached, so its elements cannot satisfy a
/// selector intended for the live viewer, or vice versa.
pub fn read_svg(page: &Page) {
    let svg = String::from_utf8(save(page, "svg")).unwrap();
    page.rt.block_on(page.driver.execute(
        "window.exported = new DOMParser().parseFromString(arguments[0], 'image/svg+xml').documentElement;",
        vec![json!(svg)]
    )).unwrap();
    page.check("exported.localName === 'svg' && !exported.querySelector('parsererror')");
}

fn one_page(pdf: &[u8]) {
    assert!(pdf.starts_with(b"%PDF-") && pdf.trim_ascii_end().ends_with(b"%%EOF"));
    assert_eq!(
        Regex::new(r"(?-u)/Type\s*/Page\b")
            .unwrap()
            .find_iter(pdf)
            .count(),
        1
    );
}

/// Exercise the browser's printing path as well as Arcanum's built-in PDF writer.
pub fn print_page(page: &Page, width: f64, height: f64) {
    if page.chrome {
        // The Chrome command also honours the viewer's CSS @page dimensions.
        let data = page.cdp(
            "Page.printToPDF",
            json!({
                "paperWidth":width, "paperHeight":height, "preferCSSPageSize":true
            }),
        );
        one_page(
            &BASE64_STANDARD
                .decode(data["data"].as_str().unwrap())
                .unwrap(),
        );
    } else {
        // WebDriver uses centimetres, whereas Chrome uses inches.
        let parameters = PrintParameters {
            page: PrintPage {
                width: width * 2.54,
                height: height * 2.54,
            },
            ..Default::default()
        };
        one_page(
            &page
                .rt
                .block_on(page.driver.print_page(parameters))
                .unwrap(),
        );
    }
}

/// Direct PDFs must use points, embedded type and a valid object table.
pub fn pdf(data: &[u8], width: f64, height: f64) -> Vec<u8> {
    one_page(data);
    let text = String::from_utf8_lossy(data);
    let media = text
        .split_once("/MediaBox")
        .unwrap()
        .1
        .split_once('[')
        .unwrap()
        .1
        .split_once(']')
        .unwrap()
        .0;
    let [x, y, w, h]: [f64; 4] = media
        .split_whitespace()
        .map(|s| s.parse().unwrap())
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();
    assert_eq!((x, y), (0., 0.));
    assert!(
        (w - width).abs() < 0.001 && (h - height).abs() < 0.001,
        "Expected {width} × {height}, got {w} × {h}"
    );
    let start: usize = text
        .rsplit_once("startxref")
        .unwrap()
        .1
        .split_whitespace()
        .next()
        .unwrap()
        .parse()
        .unwrap();
    let mut table = std::str::from_utf8(&data[start..]).unwrap().lines();
    assert_eq!(table.next(), Some("xref"));
    let count: usize = table
        .next()
        .unwrap()
        .split_whitespace()
        .nth(1)
        .unwrap()
        .parse()
        .unwrap();
    table.next();
    for i in 1..count {
        let offset: usize = table
            .next()
            .unwrap()
            .split_whitespace()
            .next()
            .unwrap()
            .parse()
            .unwrap();
        assert!(data[offset..].starts_with(format!("{i} 0 obj").as_bytes()));
    }
    assert!(text.contains("/FontFile2") && text.contains("/ToUnicode"));
    let mut commands = Vec::new();
    for stream in Regex::new(r"/FlateDecode /Length (\d+) >>\nstream\n")
        .unwrap()
        .captures_iter(data)
    {
        let length: usize = std::str::from_utf8(&stream[1]).unwrap().parse().unwrap();
        let start = stream.get(0).unwrap().end();
        assert!(data[start + length..].starts_with(b"\nendstream"));
        commands.extend(decompress_to_vec_zlib(&data[start..start + length]).unwrap());
    }
    let ops = String::from_utf8_lossy(&commands);
    assert!(ops.contains(" Tm ") && ops.contains(" c "));
    assert!(!ops.contains("NaN") && !ops.contains("Infinity"));
    commands
}

/// Validate every PNG chunk's checksum and check the actual, unfiltered rows.
pub fn png(data: &[u8], width: u32, height: u32, resolution: Option<u32>) -> Vec<u8> {
    let mut chunks = data.strip_prefix(b"\x89PNG\r\n\x1a\n").unwrap();
    let mut pixels = Vec::new();
    let mut dimensions = None;
    let mut density = None;
    let number = |b: &[u8]| u32::from_be_bytes(b[..4].try_into().unwrap());
    loop {
        let length = number(chunks) as usize;
        let (chunk, rest) = chunks[4..].split_at(length + 4);
        assert_eq!(crc32fast::hash(chunk), number(rest));
        chunks = &rest[4..];
        let body = &chunk[4..];
        match &chunk[..4] {
            b"IHDR" => dimensions = Some((number(body), number(&body[4..]))),
            b"pHYs" => density = Some((number(body), number(&body[4..]), body[8])),
            b"IDAT" => pixels.extend_from_slice(body),
            b"IEND" => break,
            _ => {}
        }
    }
    assert!(chunks.is_empty());
    assert_eq!(dimensions, Some((width, height)));
    assert_eq!(density, resolution.map(|r| (r, r, 1)));
    let rows = decompress_to_vec_zlib(&pixels).unwrap();
    let stride = width as usize * 4 + 1;
    assert_eq!(rows.len(), stride * height as usize);
    assert!(rows.chunks_exact(stride).all(|row| row[0] == 0));
    rows
}

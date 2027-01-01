//! Headless browser tests. `cargo test --test browser -- --list` lists cases
//! without launching a browser or generating drawings.
mod calls;
mod controls;
mod driver;
mod export;
mod files;
mod fixtures;
mod gallery;
mod input;
mod maps;
mod navigation;
mod traces;
mod types;

use driver::Page;
use fixtures::Drawings;
use libtest_mimic::{Arguments, Trial};
use std::{
    process::ExitCode,
    sync::{Arc, LazyLock},
};

fn main() -> ExitCode {
    let mut args = Arguments::from_args();
    // Each worker launches a real, isolated browser session.
    args.test_threads.get_or_insert(2);
    let drawings = Arc::new(LazyLock::new(Drawings::new));
    let viewer = |name: &str, test: fn(&Page, &Drawings)| {
        let drawings = Arc::clone(&drawings);
        Trial::test(format!("viewer::{name}"), move || {
            let page = Page::launch(&[])?;
            page.verify(|| {
                test(&page, &drawings);
                Ok(())
            })?;
            Ok(())
        })
    };
    let trials = vec![
        viewer("clock", navigation::clock),
        viewer("scoped_maps", navigation::scoped_maps),
        viewer("clock_traces", traces::clock_traces),
        viewer("selection", traces::selection),
        viewer("signatures", types::signatures),
        viewer("bands", types::bands),
        viewer("types", types::types),
        viewer("downloads", export::downloads),
        viewer("posters", export::posters),
        viewer("calls", calls::calls),
        viewer("crowded", calls::crowded),
        viewer("functions", calls::functions),
        viewer("dense_map", maps::dense_map),
        viewer("zoom_limit", maps::zoom_limit),
        viewer("module_chain", maps::module_chain),
        viewer("nested_map", maps::nested_map),
        viewer("module_links", maps::module_links),
        viewer("workspace", maps::workspace),
        Trial::test("gallery::pages", || Ok(gallery::pages()?)).with_ignored_flag(true),
    ];
    libtest_mimic::run(&args, trials).exit_code()
}

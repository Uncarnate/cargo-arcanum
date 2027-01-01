# Cargo projects

Each hexagon encloses one workspace member. Zoom in on a member with several targets to see its libraries and binaries in separate hexagons. With `--tests`, integration test targets get hexagons too. Circles show modules. A thread joins a caller to a callee, even when the path goes through another crate’s re-export.

Open a map in the [gallery](https://uncarnate.github.io/cargo-arcanum/#gallery) or [make the interactive files](#make-the-interactive-files) yourself. Start small with [hyperfine](#hyperfine), compare borrowed and owned values in [simd-json](#simd-json) or follow a call across crates in [uemulator](#uemulator).

Press `/`, enter the path below a picture and press Enter. For a function, press Enter again to open its calls. Choose **Trace** to see the connection or a name to visit the other function. Select a name in the heading to go back up.

## cargo-semver-checks

| [Binary and library](https://uncarnate.github.io/cargo-arcanum/cargo-semver-checks.html) | [Inside the library](https://uncarnate.github.io/cargo-arcanum/cargo-semver-checks.html#module=cargo_semver_checks) |
| --- | --- |
| [![The smaller binary hexagon calls into the larger library hexagon](cargo-semver-checks.webp)](cargo-semver-checks.webp) | [![The library modules and threads from the binary below](cargo-semver-checks-lib.webp)](cargo-semver-checks-lib.webp) |

[cargo-semver-checks](https://github.com/obi1kenobi/cargo-semver-checks/tree/f7714a1c3ebfc1ba3e72af7515158df2fcaa8eff) has a library and a binary. Arcanum found 298 functions and 373 call sites in those targets, including 41 sites where the binary calls the library. Arcanum adds `_bin` to the binary’s name to distinguish the two targets.

Find `cargo_semver_checks_bin::main`, expand **Calls (13)** and choose **Trace** beside `all_queries ×2`. The [two branches in `main`](https://github.com/obi1kenobi/cargo-semver-checks/blob/f7714a1c3ebfc1ba3e72af7515158df2fcaa8eff/src/main.rs#L94-L131) share a thread in the [four-function close-up](cargo-semver-checks-all-queries.webp). Follow it one step further to see how [`all_queries` parses each lint with `from_ron_str`](https://github.com/obi1kenobi/cargo-semver-checks/blob/f7714a1c3ebfc1ba3e72af7515158df2fcaa8eff/src/query.rs#L160-L191).

## simd-json

| [Library](https://uncarnate.github.io/cargo-arcanum/simd-json.html) | [`lib.rs`](https://uncarnate.github.io/cargo-arcanum/simd-json.html#module=lib.rs) |
| --- | --- |
| [![The simd-json library with its value, serde and parser modules](simd-json.webp)](simd-json.webp) | [![Functions and types declared in lib.rs, including Deserializer](simd-json-lib.webp)](simd-json-lib.webp) |

In [simd-json 0.19.0](https://github.com/simd-lite/simd-json/tree/00a71f6a931f7f365c23d7fc8d1f84ad693304d3), find [`Deserializer::from_slice`](https://github.com/simd-lite/simd-json/blob/00a71f6a931f7f365c23d7fc8d1f84ad693304d3/src/lib.rs#L960-L965) and open **Called by**. Both [`borrowed::to_value`](https://github.com/simd-lite/simd-json/blob/00a71f6a931f7f365c23d7fc8d1f84ad693304d3/src/value/borrowed.rs#L49-L54) and [`owned::to_value`](https://github.com/simd-lite/simd-json/blob/00a71f6a931f7f365c23d7fc8d1f84ad693304d3/src/value/owned.rs#L46-L51) start with the same parser. Compare their return types to see which value can borrow from the input.

## hyperfine

| [Command-line tool](https://uncarnate.github.io/cargo-arcanum/hyperfine.html) | [`benchmark`](https://uncarnate.github.io/cargo-arcanum/hyperfine.html#module=benchmark) |
| --- | --- |
| [![The hyperfine command and its modules](hyperfine.webp)](hyperfine.webp) | [![The benchmark module with its methods grouped by type](hyperfine-benchmark.webp)](hyperfine-benchmark.webp) |

In [hyperfine](https://github.com/sharkdp/hyperfine/tree/c5161524980522320c7d3425e714cc0965a869a5), find `validate_measurement`. One thread leads back to `Benchmark::run ×2`. The [first call](https://github.com/sharkdp/hyperfine/blob/c5161524980522320c7d3425e714cc0965a869a5/src/benchmark/mod.rs#L275-L285) checks the initial measurement. The [second](https://github.com/sharkdp/hyperfine/blob/c5161524980522320c7d3425e714cc0965a869a5/src/benchmark/mod.rs#L344-L352) runs inside a loop. The count stays at two however many times you run the benchmark.

## resvg

| [Library and command-line tool](https://uncarnate.github.io/cargo-arcanum/resvg.html) | [`resvg::path`](https://uncarnate.github.io/cargo-arcanum/resvg.html#module=resvg::path) |
| --- | --- |
| [![The resvg library and its command-line tool in two hexagons](resvg.webp)](resvg.webp) | [![The render function calls fill_path and stroke_path inside the path module](resvg-path.webp)](resvg-path.webp) |

In [resvg 0.51.0](https://github.com/linebender/resvg/tree/b923c756ac3fbbbac9d456a1485bdd8158438b7f), find `path::render`. Both `fill_path` and `stroke_path` show **×2**. The [two branches](https://github.com/linebender/resvg/blob/b923c756ac3fbbbac9d456a1485bdd8158438b7f/crates/resvg/src/path.rs#L17-L23) paint the fill and outline in opposite orders. Only one branch runs for a given path.

Compare the [Rose window](https://uncarnate.github.io/cargo-arcanum/rose.html). The [loop](../rose/rose.rs) calls `petal` twelve times from one place in the source, so Arcanum counts one call site.

## Workspaces

| Workspace at the linked revision | Members | Functions | Resolved call sites | Sites across members |
| --- | ---: | ---: | ---: | ---: |
| [Bevy](https://github.com/bevyengine/bevy/tree/257d66e43afe776153eedb680bbf9171cd712f27) | 101 | 19,933 | 12,791 | 2,892 |
| [rust-analyzer](https://github.com/rust-lang/rust-analyzer/tree/28ea28964d5e8630bceedf6edb1bc86b325add4a) | 47 | 14,866 | 23,238 | 5,136 |
| [ripgrep](https://github.com/BurntSushi/ripgrep/tree/496a9db8afade4e21334133af92fabff15f7cf4e) | 10 | 2,225 | 1,629 | 278 |
| [uemulator](https://github.com/edera-dev/uemulator/tree/d1840f72abce301aa1b34b6997b2e9e5e6a106cd) | 11 | 8,572 | 20,947 | 264 |
| [fish](https://github.com/fish-shell/fish-shell/tree/f3a384229114c3802675fef4cdfe99013ddece04) | 22 | 3,195 | 5,885 | 807 |
| [Atuin](https://github.com/atuinsh/atuin/tree/633f54663d3b5ad2484b43b9b51c3bab2a7f568a) | 16 | 12,103 | 16,447 | 1,623 |
| [Zola](https://github.com/getzola/zola/tree/9e243b4e303ef706175d7a9bb1310710d7eca2d3) | 13 | 426 | 523 | 145 |

The gallery uses the default [source-level estimates](../../GUIDE.md#what-arcanum-reads), which leave out tests. Each pair of functions shares one curve, even if the caller uses the same function at several places in the source. The last column counts those places and is included in the preceding total.

## Bevy

| [Workspace](https://uncarnate.github.io/cargo-arcanum/bevy.html) | [`bevy::bevy_ecs`](https://uncarnate.github.io/cargo-arcanum/bevy.html#module=bevy_ecs) |
| --- | --- |
| [![All 101 Bevy packages with the ECS crate near the centre](bevy.webp)](bevy.webp) | [![The ECS modules and their connections to other crates](bevy-bevy_ecs.webp)](bevy-bevy_ecs.webp) |

Find `bevy_window::system::send_typed_window_events`. The [event dispatcher](https://github.com/bevyengine/bevy/blob/257d66e43afe776153eedb680bbf9171cd712f27/crates/bevy_window/src/system.rs#L20-L141) has 27 sites calling [`World::write_message`](https://github.com/bevyengine/bevy/blob/257d66e43afe776153eedb680bbf9171cd712f27/crates/bevy_ecs/src/world/mod.rs#L3086) in `bevy_ecs`. Select the thread and choose **Zoom to trace** to see both ends across the workspace.

Find `bevy_ecs::world::World::new` and choose **Zoom to traces**. Many of Bevy’s tests create a world. Open [Bevy with tests](https://uncarnate.github.io/cargo-arcanum/bevy-with-tests.html) or add `--tests` to see the same callers as in the [tour](../film/). [The constructor itself](https://github.com/bevyengine/bevy/blob/257d66e43afe776153eedb680bbf9171cd712f27/crates/bevy_ecs/src/world/mod.rs#L194-L196) makes just one call to `World::default()`.

| Default · 6 callers in 4 crates | With `--tests` · 748 callers in 17 crates |
| --- | --- |
| [![A few threads lead to World::new](bevy-world-new.webp)](bevy-world-new.webp) | [![Hundreds of threads converge on the same function](bevy-world-new-with-tests.webp)](bevy-world-new-with-tests.webp) |

## rust-analyzer

| [Workspace](https://uncarnate.github.io/cargo-arcanum/rust-analyzer.html) | [`rust-analyzer::syntax`](https://uncarnate.github.io/cargo-arcanum/rust-analyzer.html#module=syntax) |
| --- | --- |
| [![The rust-analyzer workspace with one hexagon per package](rust-analyzer.webp)](rust-analyzer.webp) | [![The syntax crate and its AST modules](rust-analyzer-syntax.webp)](rust-analyzer-syntax.webp) |

Start at `rust-analyzer::syntax`, the crate Arcanum uses to read Rust. For a cross-crate example, find `hir_def::builtin_type::BuiltinType::all_builtin_types`. The [list of 19 built-in types](https://github.com/rust-lang/rust-analyzer/blob/28ea28964d5e8630bceedf6edb1bc86b325add4a/crates/hir-def/src/builtin_type.rs#L52-L77) calls [`Name::new_symbol_root`](https://github.com/rust-lang/rust-analyzer/blob/28ea28964d5e8630bceedf6edb1bc86b325add4a/crates/hir-expand/src/name.rs#L126-L128) in `hir_expand` once for each name.

## ripgrep

| [Workspace](https://uncarnate.github.io/cargo-arcanum/ripgrep.html) | [`ripgrep::rg`](https://uncarnate.github.io/cargo-arcanum/ripgrep.html#module=rg) |
| --- | --- |
| [![The ripgrep binary and its sibling crates](ripgrep.webp)](ripgrep.webp) | [![The modules of rg and their calls to neighbouring crates](ripgrep-rg.webp)](ripgrep-rg.webp) |

Why is the `grep` hexagon on its own? [It re-exports other crates](https://github.com/BurntSushi/ripgrep/blob/496a9db8afade4e21334133af92fabff15f7cf4e/crates/grep/src/lib.rs#L15-L21) and defines no functions. Find `rg::flags::hiargs::HiArgs::matcher_rust`. The [caller](https://github.com/BurntSushi/ripgrep/blob/496a9db8afade4e21334133af92fabff15f7cf4e/crates/core/flags/hiargs.rs#L479-L480) spells the path `grep::regex::RegexMatcherBuilder::new`. Follow the thread straight to the [constructor in `grep_regex`](https://github.com/BurntSushi/ripgrep/blob/496a9db8afade4e21334133af92fabff15f7cf4e/crates/regex/src/matcher.rs#L36).

## uemulator

| [Workspace](https://uncarnate.github.io/cargo-arcanum/uemulator.html) | [`uemulator_cli`](https://uncarnate.github.io/cargo-arcanum/uemulator.html#module=uemulator_cli) |
| --- | --- |
| [![Eleven uemulator packages around the emulator library](uemulator.webp)](uemulator.webp) | [![The CLI and the threads crossing its boundary into other crates](uemulator-uemulator_cli.webp)](uemulator-uemulator_cli.webp) |

Find `Presenter::poll`. When there’s a new frame, [the CLI asks for it](https://github.com/edera-dev/uemulator/blob/d1840f72abce301aa1b34b6997b2e9e5e6a106cd/crates/uemulator-cli/src/gpu/present.rs#L95-L102) and [`Renderer::present`](https://github.com/edera-dev/uemulator/blob/d1840f72abce301aa1b34b6997b2e9e5e6a106cd/crates/uemulator-virgl/src/renderer/mod.rs#L547-L557) looks up the texture in `uemulator_virgl`. The CLI binary and the emulator library are both named `uemulator`. Arcanum uses the CLI’s package name, `uemulator_cli`, so calls into the library still lead to `uemulator`.

## fish

| [Workspace](https://uncarnate.github.io/cargo-arcanum/fish-shell.html) | [`fish::fish::complete`](https://uncarnate.github.io/cargo-arcanum/fish-shell.html#module=fish::fish::complete) |
| --- | --- |
| [![The fish shell and its supporting crates](fish-shell.webp)](fish-shell.webp) | [![The completion module and its calls to string utilities](fish-shell-complete.webp)](fish-shell-complete.webp) |

Type `complete_variable` in **Find**. When you start a variable name with `$`, [the completer](https://github.com/fish-shell/fish-shell/blob/f3a384229114c3802675fef4cdfe99013ddece04/src/complete.rs#L1851-L1863) compares what you’ve typed with each variable name. Trace [`string_fuzzy_match_string`](https://github.com/fish-shell/fish-shell/blob/f3a384229114c3802675fef4cdfe99013ddece04/crates/wcstringutil/src/lib.rs#L330-L345) to `fish_wcstringutil` to see where the matching happens.

## Atuin

| [Workspace](https://uncarnate.github.io/cargo-arcanum/atuin.html) | [`atuin_client`](https://uncarnate.github.io/cargo-arcanum/atuin.html#module=atuin_client) |
| --- | --- |
| [![Atuin’s client, daemon and other workspace members](atuin.webp)](atuin.webp) | [![The client’s modules and their connections to the other crates](atuin-atuin_client.webp)](atuin-atuin_client.webp) |

Open `SearchState::recent` and trace `Sqlite::search_rows`. An [empty query](https://github.com/atuinsh/atuin/blob/633f54663d3b5ad2484b43b9b51c3bab2a7f568a/crates/atuin/src/command/client/search/engines.rs#L43-L60) still makes a [database request](https://github.com/atuinsh/atuin/blob/633f54663d3b5ad2484b43b9b51c3bab2a7f568a/crates/atuin-client/src/database.rs#L980-L995). Atuin asks for up to [200 recent commands](https://github.com/atuinsh/atuin/blob/633f54663d3b5ad2484b43b9b51c3bab2a7f568a/crates/atuin/src/command/client/search/engines.rs#L32).

## Zola

| [Workspace](https://uncarnate.github.io/cargo-arcanum/zola.html) | [`markdown::markdown`](https://uncarnate.github.io/cargo-arcanum/zola.html#module=markdown::markdown) |
| --- | --- |
| [![Zola’s site generator and its component crates](zola.webp)](zola.webp) | [![Heading and anchor functions in the Markdown renderer](zola-markdown.webp)](zola-markdown.webp) |

What if two headings have the same text? Find [`State::end_heading`](https://github.com/getzola/zola/blob/9e243b4e303ef706175d7a9bb1310710d7eca2d3/components/markdown/src/markdown.rs#L333-L348) and follow its two calls for headings without an explicit ID. [`slugify_anchors`](https://github.com/getzola/zola/blob/9e243b4e303ef706175d7a9bb1310710d7eca2d3/components/utils/src/slugs.rs#L38-L45) makes a candidate ID. [`find_anchor`](https://github.com/getzola/zola/blob/9e243b4e303ef706175d7a9bb1310710d7eca2d3/components/markdown/src/markdown.rs#L88-L103) adds a number if a previous heading already has that ID.

## Make the interactive files

[Install Arcanum](../../README.md#draw-your-project) and check out the linked revisions in directories named after the repositories. From their parent directory, run any of these commands.

```sh
cargo arcanum --manifest-path cargo-semver-checks/Cargo.toml -o cargo-semver-checks.html
cargo arcanum --manifest-path cargo-semver-checks/Cargo.toml --view calls --item SemverQuery::all_queries -o cargo-semver-checks-all-queries.html
cargo arcanum --workspace --manifest-path bevy/Cargo.toml -o bevy.html
cargo arcanum --workspace --tests --manifest-path bevy/Cargo.toml -o bevy-with-tests.html
cargo arcanum --workspace --manifest-path rust-analyzer/Cargo.toml -o rust-analyzer.html
cargo arcanum --workspace --manifest-path ripgrep/Cargo.toml -o ripgrep.html
cargo arcanum --workspace --manifest-path uemulator/Cargo.toml -o uemulator.html
cargo arcanum --workspace --manifest-path simd-json/Cargo.toml -o simd-json.html
cargo arcanum --workspace --manifest-path hyperfine/Cargo.toml -o hyperfine.html
cargo arcanum --manifest-path resvg/Cargo.toml -o resvg.html
cargo arcanum --workspace --manifest-path atuin/Cargo.toml -o atuin.html
cargo arcanum --workspace --manifest-path zola/Cargo.toml -o zola.html
cargo arcanum --workspace --manifest-path fish-shell/Cargo.toml -o fish-shell.html
```

Each file works offline. To refresh all the pictures from the [pinned projects](../pages/drawings.json), run the [Pages test](../../README.md#development) from the Arcanum checkout with `ARCANUM_IMAGES=gallery`. Set `ARCANUM_PROJECTS` to the parent of your checkouts to reuse them.

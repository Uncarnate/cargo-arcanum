# Cargo projects

Each hexagon encloses one workspace member. Zoom in on a member with several targets to see its libraries and binaries in separate hexagons. With `--tests`, integration test targets get hexagons too. Circles show modules. A thread joins a caller to a callee, even when the path goes through another crate’s re-export.

Open an image at full size or [make the interactive files](#make-the-interactive-files). In the viewer, press `/`, enter the path below a picture and press Enter. For a function, press Enter again to open its calls. Choose **Trace** to see the connection or a name to visit the other function. Select a name in the heading to go back up.

## cargo-semver-checks

| [Binary and library](cargo-semver-checks.webp) | [Inside the library](cargo-semver-checks-lib.webp) |
| --- | --- |
| [![The smaller binary hexagon calls into the larger library hexagon](cargo-semver-checks.webp)](cargo-semver-checks.webp) | [![The library modules and threads from the binary below](cargo-semver-checks-lib.webp)](cargo-semver-checks-lib.webp) |

[cargo-semver-checks](https://github.com/obi1kenobi/cargo-semver-checks/tree/f7714a1c3ebfc1ba3e72af7515158df2fcaa8eff) has a library and a binary. Arcanum found 298 functions and 373 call sites in those targets, including 41 sites where the binary calls the library. Arcanum adds `_bin` to the binary’s name to distinguish the two targets.

Find `cargo_semver_checks_bin::main`, expand **Calls (13)** and choose **Trace** beside `all_queries ×2`. The [two branches in `main`](https://github.com/obi1kenobi/cargo-semver-checks/blob/f7714a1c3ebfc1ba3e72af7515158df2fcaa8eff/src/main.rs#L94-L131) share a thread in the [four-function close-up](cargo-semver-checks-all-queries.webp). Follow it one step further to see how [`all_queries` parses each lint with `from_ron_str`](https://github.com/obi1kenobi/cargo-semver-checks/blob/f7714a1c3ebfc1ba3e72af7515158df2fcaa8eff/src/query.rs#L160-L191).

## Workspaces

| Workspace at the linked revision | Members | Functions | Resolved call sites | Sites across members |
| --- | ---: | ---: | ---: | ---: |
| [Bevy](https://github.com/bevyengine/bevy/tree/257d66e43afe776153eedb680bbf9171cd712f27) | 101 | 19,933 | 12,791 | 2,894 |
| [rust-analyzer](https://github.com/rust-lang/rust-analyzer/tree/28ea28964d5e8630bceedf6edb1bc86b325add4a) | 47 | 14,866 | 23,098 | 5,111 |
| [ripgrep](https://github.com/BurntSushi/ripgrep/tree/496a9db8afade4e21334133af92fabff15f7cf4e) | 10 | 2,225 | 1,622 | 278 |

The gallery uses the default [source-level estimates](../../README.md#what-the-reader-sees), which leave out tests. Each pair of functions shares one curve, even if the caller uses the same function at several places in the source. The last column counts those places and is included in the preceding total.

## Bevy

| [Workspace](bevy.webp) | [`bevy::bevy_ecs`](bevy-bevy_ecs.webp) |
| --- | --- |
| [![All 101 Bevy packages with the ECS crate near the centre](bevy.webp)](bevy.webp) | [![The ECS modules and their connections to other crates](bevy-bevy_ecs.webp)](bevy-bevy_ecs.webp) |

Find `bevy_window::system::send_typed_window_events`. The [event dispatcher](https://github.com/bevyengine/bevy/blob/257d66e43afe776153eedb680bbf9171cd712f27/crates/bevy_window/src/system.rs#L20-L141) has 27 sites calling [`World::write_message`](https://github.com/bevyengine/bevy/blob/257d66e43afe776153eedb680bbf9171cd712f27/crates/bevy_ecs/src/world/mod.rs#L3086) in `bevy_ecs`. Select the thread and choose **Show trace** to see both ends across the workspace.

Find `bevy_ecs::world::World::new` and choose **Show traces**. Many of Bevy’s tests create a world. Add `--tests` to see the same callers as in the [tour](../film/). [The constructor itself](https://github.com/bevyengine/bevy/blob/257d66e43afe776153eedb680bbf9171cd712f27/crates/bevy_ecs/src/world/mod.rs#L194-L196) makes just one call to `World::default()`.

| Default · 6 callers in 4 crates | With `--tests` · 748 callers in 17 crates |
| --- | --- |
| [![A few threads lead to World::new](bevy-world-new.webp)](bevy-world-new.webp) | [![Hundreds of threads converge on the same function](bevy-world-new-with-tests.webp)](bevy-world-new-with-tests.webp) |

## rust-analyzer

| [Workspace](rust-analyzer.webp) | [`rust-analyzer::syntax`](rust-analyzer-syntax.webp) |
| --- | --- |
| [![The rust-analyzer workspace with one hexagon per package](rust-analyzer.webp)](rust-analyzer.webp) | [![The syntax crate and its AST modules](rust-analyzer-syntax.webp)](rust-analyzer-syntax.webp) |

Start at `rust-analyzer::syntax`, the crate Arcanum uses to read Rust. For a cross-crate example, find `hir_def::builtin_type::BuiltinType::all_builtin_types`. The [list of 19 built-in types](https://github.com/rust-lang/rust-analyzer/blob/28ea28964d5e8630bceedf6edb1bc86b325add4a/crates/hir-def/src/builtin_type.rs#L52-L77) calls [`Name::new_symbol_root`](https://github.com/rust-lang/rust-analyzer/blob/28ea28964d5e8630bceedf6edb1bc86b325add4a/crates/hir-expand/src/name.rs#L126-L128) in `hir_expand` once for each name.

## ripgrep

| [Workspace](ripgrep.webp) | [`ripgrep::rg`](ripgrep-rg.webp) |
| --- | --- |
| [![The ripgrep binary and its sibling crates](ripgrep.webp)](ripgrep.webp) | [![The modules of rg and their calls to neighbouring crates](ripgrep-rg.webp)](ripgrep-rg.webp) |

Why is the `grep` hexagon on its own? [It re-exports other crates](https://github.com/BurntSushi/ripgrep/blob/496a9db8afade4e21334133af92fabff15f7cf4e/crates/grep/src/lib.rs#L15-L21) and defines no functions. Find `rg::flags::hiargs::HiArgs::matcher_rust`. The [caller](https://github.com/BurntSushi/ripgrep/blob/496a9db8afade4e21334133af92fabff15f7cf4e/crates/core/flags/hiargs.rs#L479-L480) spells the path `grep::regex::RegexMatcherBuilder::new`. Follow the thread straight to the [constructor in `grep_regex`](https://github.com/BurntSushi/ripgrep/blob/496a9db8afade4e21334133af92fabff15f7cf4e/crates/regex/src/matcher.rs#L36).

## Make the interactive files

[Install Arcanum](../../README.md#try-it) and check out the linked revisions in directories named after the repositories. From their parent directory, run any of these commands.

```sh
cargo arcanum --manifest-path cargo-semver-checks/Cargo.toml -o cargo-semver-checks.html
cargo arcanum --manifest-path cargo-semver-checks/Cargo.toml --view calls --item SemverQuery::all_queries -o cargo-semver-checks-all-queries.html
cargo arcanum --workspace --manifest-path bevy/Cargo.toml -o bevy.html
cargo arcanum --workspace --tests --manifest-path bevy/Cargo.toml -o bevy-with-tests.html
cargo arcanum --workspace --manifest-path rust-analyzer/Cargo.toml -o rust-analyzer.html
cargo arcanum --workspace --manifest-path ripgrep/Cargo.toml -o ripgrep.html
```

Each file works offline. To regenerate the pictures from those files, run `python3 gallery/projects/capture.py /path/to/html-folder` from the Arcanum checkout with [Playwright and Chromium](https://playwright.dev/python/docs/intro) installed.

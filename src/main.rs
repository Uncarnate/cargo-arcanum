mod art;
mod source;
mod svg;
mod viewer;

use std::{
    env, fs,
    io::{self, Write},
    path::PathBuf,
};

use anyhow::{Context, Result, bail, ensure};
use clap::{Parser, ValueEnum};
use svg::{Canvas, Theme};

#[derive(Clone, Copy, ValueEnum, PartialEq, Eq)]
pub(crate) enum View {
    /// Map a project or module as a constellation, or draw a single item's seal
    Auto,
    /// Focus on --item and its direct callers and callees. Whole projects use a constellation
    Calls,
    /// Illustrate the selected item's syntax
    Seal,
    /// Group calls into module circles that reveal their contents as you zoom in HTML
    Constellation,
}

#[derive(Parser)]
#[command(
    name = "cargo arcanum",
    bin_name = "cargo arcanum",
    version,
    about,
    after_help = "Examples:\n  cargo arcanum\n  cargo arcanum --list\n  cargo arcanum --item gcd -o gcd.html\n  cargo arcanum src/lib.rs --canvas poster --theme ink -o print.svg"
)]
struct Args {
    /// Draw a Rust source file without consulting Cargo
    #[arg(value_name = "FILE.rs", conflicts_with_all = ["package", "workspace", "manifest_path"])]
    file: Option<PathBuf>,

    /// Choose a Cargo workspace member
    #[arg(short, long, conflicts_with = "workspace")]
    package: Option<String>,

    /// Combine all workspace members
    #[arg(long)]
    workspace: bool,

    /// Include test functions, test-only code and Cargo integration tests
    #[arg(long)]
    tests: bool,

    /// Path to the Cargo.toml to read
    #[arg(long)]
    manifest_path: Option<PathBuf>,

    /// Draw an item by name or by a unique path suffix (e.g. maths::gcd)
    #[arg(short, long)]
    item: Option<String>,

    /// Choose how to draw the selected item
    #[arg(long, value_enum, default_value = "auto")]
    view: View,

    /// List available item paths and exit
    #[arg(long, conflicts_with_all = ["item", "output"])]
    list: bool,

    /// Show the license of the embedded Almendra Italic font
    #[arg(long, exclusive = true)]
    font_license: bool,

    /// Set the starting palette for HTML or the fixed colours for SVG
    #[arg(long, value_enum, default_value = "mocha")]
    theme: Theme,

    /// Square, A-series portrait, or 16:9 landscape
    #[arg(long, value_enum, default_value = "square")]
    canvas: Canvas,

    /// Fill the page with the theme's background instead of leaving it transparent
    #[arg(long)]
    background: bool,

    /// Write a self-contained .html viewer or a .svg drawing. Use - for SVG on stdout
    #[arg(short, long, default_value = "arcanum.html")]
    output: PathBuf,
}

fn main() -> Result<()> {
    let mut args = env::args_os().peekable();
    let program = args.next().unwrap_or_default();
    // Cargo inserts the name of the subcommand as the first argument.
    args.next_if(|arg| arg == "arcanum");
    let args = Args::parse_from(std::iter::once(program).chain(args));

    if args.font_license {
        return streamed(
            io::stdout()
                .lock()
                .write_all(include_bytes!("../assets/OFL.txt")),
        );
    }

    let root = if let Some(file) = &args.file {
        source::standalone(file, args.tests)?
    } else {
        source::cargo(
            args.manifest_path.as_deref(),
            args.package.as_deref(),
            args.workspace,
            args.tests,
        )?
    };

    if args.list {
        let mut stdout = io::stdout().lock();
        return streamed(
            root.paths()
                .into_iter()
                .try_for_each(|(path, _)| writeln!(stdout, "{path}")),
        );
    }
    let (title, target) = match &args.item {
        Some(name) => root.select(name)?,
        None => (root.name.clone(), &root),
    };
    let stdout = args.output.as_os_str() == "-";
    let html = match args.output.extension().and_then(|ext| ext.to_str()) {
        _ if stdout => false,
        Some(ext) if ext.eq_ignore_ascii_case("svg") => false,
        Some(ext) if ext.eq_ignore_ascii_case("html") => true,
        _ => bail!("use a .svg or .html output path, or - to write to stdout"),
    };
    // A project has one map, regardless of size. A file containing just a
    // function or type is already a selection, even without --item.
    let module = target.role == source::Role::Module;
    let whole_project = module && std::ptr::eq(target, &root);
    let view = match args.view {
        View::Seal if whole_project => {
            bail!("choose an item with --item for a seal, or omit --view to map the project")
        }
        View::Auto if module => View::Constellation,
        View::Auto => View::Seal,
        View::Calls if whole_project => View::Constellation,
        view => view,
    };
    let graph =
        (view != View::Seal).then(|| source::Graph::new(&root, &title, view == View::Calls));
    ensure!(
        graph.as_ref().is_none_or(|g| !g.nodes.is_empty()),
        "no functions to draw here. Try --view seal"
    );
    let theme = if html { Theme::Mocha } else { args.theme };
    let overview = graph
        .as_ref()
        .filter(|_| view == View::Constellation)
        .map(source::Atlas::new);
    let mut layers = art::Layers::new();
    let mut drawing = if let Some(graph) = &graph {
        art::calls(
            graph,
            &title,
            overview.as_ref(),
            html.then_some(&mut layers),
            args.canvas,
            theme,
            args.background,
        )
    } else {
        let path = title.strip_prefix(&root.root_prefix()).unwrap_or(&title);
        art::portrait(target, &title, path, args.canvas, theme, args.background)
    };
    // The viewer and its vector exports share the font in the root drawing.
    svg::embed_font(&mut drawing);
    if stdout {
        return streamed(io::stdout().lock().write_all(drawing.as_bytes()));
    }
    if html {
        drawing = viewer::render(
            &root,
            &title,
            &args,
            &drawing,
            graph.as_ref(),
            overview.as_ref(),
            &layers,
        );
    }
    fs::write(&args.output, drawing)
        .with_context(|| format!("cannot write {}", args.output.display()))?;
    eprintln!("Drew {} in {}", target.name, args.output.display());
    Ok(())
}

// A downstream command like head may finish before we do.
fn streamed(result: io::Result<()>) -> Result<()> {
    match result {
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        other => other.map_err(Into::into),
    }
}

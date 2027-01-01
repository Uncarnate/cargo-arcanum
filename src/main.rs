mod art;
mod source;
mod svg;
mod viewer;

use std::{
    env, fs,
    io::{self, Write},
    path::{self, PathBuf},
    process::ExitCode,
};

use anstream::{ColorChoice, eprintln};
use anyhow::{Context, Result, bail, ensure};
use clap::{Parser, ValueEnum};
use clap_cargo::style::{CLAP_STYLING, ERROR, GOOD, HEADER, LITERAL};
use svg::{Canvas, Theme};

#[derive(Clone, Copy, ValueEnum)]
pub(crate) enum View {
    /// Map modules and show direct calls for functions and types
    Auto,
    /// Show an item with its direct callers and callees
    Calls,
    /// Group calls into module circles you can explore in HTML
    Constellation,
}

fn after_help() -> String {
    use std::fmt::Write;

    let mut help = format!("{HEADER}Views:{HEADER:#}\n");
    for view in View::value_variants() {
        let value = view.to_possible_value().unwrap();
        let name = value.get_name();
        let description = value.get_help().unwrap();
        writeln!(help, "  {LITERAL}{name:14}{LITERAL:#} {description}").unwrap();
    }
    writeln!(help, "\n{HEADER}Examples:{HEADER:#}").unwrap();
    for command in [
        "cargo arcanum",
        "cargo arcanum --list",
        "cargo arcanum --item main -o main.html",
        "cargo arcanum src/lib.rs --canvas poster --theme ink -o print.svg",
    ] {
        writeln!(help, "  {LITERAL}{command}{LITERAL:#}").unwrap();
    }
    help
}

#[derive(Parser)]
#[command(
    name = "cargo arcanum",
    bin_name = "cargo arcanum",
    version,
    about,
    styles = CLAP_STYLING,
    after_help = after_help(),
)]
struct Args {
    #[command(flatten)]
    drawing: Drawing,

    /// Show the license of the embedded Almendra Italic font
    #[arg(long, conflicts_with = "Drawing")]
    font_license: bool,

    /// Control terminal colors
    #[arg(long, value_enum, value_name = "WHEN")]
    color: Option<clap::ColorChoice>,
}

#[derive(clap::Args)]
struct Drawing {
    /// Draw a Rust source file without consulting Cargo
    #[arg(value_name = "FILE.rs", conflicts_with_all = ["package", "workspace", "manifest_path"])]
    file: Option<PathBuf>,

    /// Draw one workspace member
    #[arg(short, long, value_name = "NAME", conflicts_with = "workspace")]
    package: Option<String>,

    /// Draw all workspace members, including non-default members
    #[arg(long)]
    workspace: bool,

    /// Include test functions, test-only code and Cargo integration tests
    #[arg(long)]
    tests: bool,

    /// Path to the Cargo.toml to read
    #[arg(long, value_name = "PATH")]
    manifest_path: Option<PathBuf>,

    /// Draw an item by name or by a unique path suffix (e.g. Rover::advance)
    #[arg(short, long)]
    item: Option<String>,

    /// Choose how to draw the selected item
    #[arg(long, value_enum, default_value = "auto", hide_possible_values = true)]
    view: View,

    /// List module, type and function paths and exit
    #[arg(long, conflicts_with_all = ["item", "output", "open"])]
    list: bool,

    /// Set the starting HTML palette or the colours for SVG
    #[arg(long, value_enum, default_value = "mocha")]
    theme: Theme,

    /// Choose square, A-series portrait or 16:9 landscape
    #[arg(long, value_enum, default_value = "square")]
    canvas: Canvas,

    /// Fill the page with the theme's background
    #[arg(long)]
    background: bool,

    /// Write HTML or SVG. Use - for SVG on stdout
    #[arg(short, long, value_name = "FILE", default_value = "arcanum.html")]
    output: PathBuf,

    /// Open the saved drawing in your browser
    #[arg(long)]
    open: bool,
}

// Clap prints help and usage errors before returning the parsed arguments.
// Set the same color policy for those messages and our own diagnostics.
fn configure_color() {
    let mut args = env::args_os().skip(1).take_while(|arg| arg != "--");
    let mut color = env::var_os("CARGO_TERM_COLOR");
    while let Some(arg) = args.next() {
        if arg == "--color" {
            color = args.next();
            break;
        }
        if let Some(value) = arg.to_str().and_then(|s| s.strip_prefix("--color=")) {
            color = Some(value.into());
            break;
        }
    }
    match color.as_ref().and_then(|s| s.to_str()) {
        Some("always") => ColorChoice::Always.write_global(),
        Some("never") => ColorChoice::Never.write_global(),
        _ => (),
    }
}

fn main() -> ExitCode {
    configure_color();
    let mut args = env::args_os().peekable();
    let program = args.next().unwrap_or_default();
    // Cargo inserts the name of the subcommand as the first argument.
    args.next_if(|arg| arg == "arcanum");
    let args = Args::parse_from(std::iter::once(program).chain(args));

    match run(args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{ERROR}error:{ERROR:#} {error:#}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: Args) -> Result<()> {
    if args.font_license {
        return streamed(
            io::stdout()
                .lock()
                .write_all(include_bytes!("../assets/OFL.txt")),
        );
    }

    let args = args.drawing;
    let stdout = args.output.as_os_str() == "-";
    ensure!(
        !(args.open && stdout),
        "--open needs a file. Omit -o - to open arcanum.html"
    );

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
    let html = match args.output.extension().and_then(|ext| ext.to_str()) {
        _ if stdout => false,
        Some(ext) if ext.eq_ignore_ascii_case("svg") => false,
        Some(ext) if ext.eq_ignore_ascii_case("html") => true,
        _ => bail!("use a .svg or .html output path, or - to write to stdout"),
    };
    // Explicitly focusing a function or type includes its direct neighbours.
    // A whole project already contains every neighbour.
    let neighbours = match args.view {
        View::Auto => !target.is_module(),
        View::Calls => !std::ptr::eq(target, &root),
        View::Constellation => false,
    };
    let graph = source::Graph::new(&root, &title, neighbours);
    // A methodless type can stand on its own as a map, with no call nodes.
    let focused = neighbours && !graph.nodes.is_empty();
    ensure!(
        !graph.nodes.is_empty()
            || (!matches!(args.view, View::Calls)
                && graph.type_declaration(&graph.scope).is_some()),
        "no functions to draw for '{title}'. Try its enclosing module"
    );
    let theme = if html { Theme::Mocha } else { args.theme };
    // A static sheet can't open the inner circles. Keep the method spokes
    // and internal calls on its face, as on the focused call chart.
    let expand_modules = html && !matches!(args.view, View::Calls);
    let overview = (!focused).then(|| source::Atlas::new(&graph, expand_modules));
    let mut layers = art::Layers::default();
    let mut drawing = art::calls(
        &graph,
        &title,
        overview.as_ref(),
        html.then_some(&mut layers),
        args.canvas,
        theme,
        args.background,
    );
    // The viewer and its vector exports share the font in the root drawing.
    svg::embed_font(&mut drawing);
    if stdout {
        return streamed(io::stdout().lock().write_all(drawing.as_bytes()));
    }
    if html {
        drawing = viewer::render(
            &root,
            &title,
            args.theme,
            &drawing,
            &graph,
            overview.as_ref(),
            &layers,
        );
    }
    fs::write(&args.output, drawing)
        .with_context(|| format!("cannot write {}", args.output.display()))?;
    let output = args.output.display();
    eprintln!("{GOOD}{:>12}{GOOD:#} {} in {output}", "Drew", target.name);
    if args.open {
        let file = path::absolute(&args.output)?;
        eprintln!("{GOOD}{:>12}{GOOD:#} {output}", "Opening");
        opener::open_browser(file)
            .with_context(|| format!("could not open {output} in your browser"))?;
    }
    Ok(())
}

// A downstream command like head may finish before we do.
fn streamed(result: io::Result<()>) -> Result<()> {
    match result {
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        other => other.map_err(Into::into),
    }
}

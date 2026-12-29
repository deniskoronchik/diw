mod cli;
mod config;
mod history;
mod plan;
mod storage;
mod web;

use clap::Parser;
use config::Selection;
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::ExitCode,
};
use storage::Store;

const AGENT_GUIDE: &str = include_str!("../docs/agent.md");
const CUSTOMIZE_GUIDE: &str = include_str!("../docs/customize.md");
const DEFAULT_PORT: u16 = 8787;

#[derive(Parser)]
#[command(
    version = env!("DIW_VERSION"),
    about,
    after_help = "Getting started
  diw init               Create a starter roadmap
  diw customize          See dashboard settings and artwork sizes
  diw agent              Read the workflow for coding agents
  diw list --ready       Find tasks you can start
  diw serve              Start the dashboard in the standalone build
  diw serve --port 0     Use any free port

To enable Docs, set docs = \"docs\" under [project] in diw.toml or .diw/config.toml.
Run diw help <COMMAND> for details, e.g. diw help init."
)]
struct Options {
    /// Override the roadmap path from the current directory.
    #[arg(long, global = true)]
    plan: Option<PathBuf>,
    /// Use a specific TOML file instead of ./diw.toml.
    #[arg(long, global = true)]
    config: Option<PathBuf>,
    /// Use the directory project at PATH/.diw.
    #[arg(long, global=true, conflicts_with_all=["config","plan"])]
    project: Option<PathBuf>,
    /// Directory task owner for next and start.
    #[arg(long, global = true)]
    actor: Option<String>,
    /// Pin the dashboard port or use 0 for a free port. By default try 8787, then a free port.
    #[arg(long, global = true)]
    port: Option<u16>,
    /// Emit one JSON document for a task command or project check.
    #[arg(long, global = true)]
    json: bool,
    #[command(subcommand)]
    mode: Option<Mode>,
}

#[derive(clap::Subcommand)]
enum Mode {
    /// Validate the selected project and its references without writing files.
    Check,
    /// Create a starter roadmap and optional agent instructions. Keep existing files.
    Init {
        #[arg(long, value_enum)]
        format: Option<Format>,
        /// Install the bundled workflow without replacing existing instructions.
        #[arg(long, value_enum)]
        agent: Option<Agent>,
    },
    /// Print the bundled agent workflow without reading or changing a project.
    Agent,
    /// Print dashboard customization examples, image sizes and paths.
    Customize,
    /// Import a single-file roadmap into .diw without changing the source.
    Import {
        source: PathBuf,
        #[arg(long)]
        dry_run: bool,
    },
    /// Resume an interrupted installation using the reported backup directory.
    Recover { backup: PathBuf },
    /// Start the local dashboard and print the URL to open.
    ///
    /// To browse and edit Markdown, set docs = "docs" under [project] in
    /// diw.toml or .diw/config.toml. The folder is relative to the project root.
    Serve,
    #[command(hide = true)]
    Cli {
        #[command(subcommand)]
        command: Option<cli::Command>,
    },
    #[command(flatten)]
    Task(cli::Command),
}

#[derive(Clone, clap::ValueEnum)]
enum Format {
    File,
    Directory,
}

#[derive(Clone, clap::ValueEnum)]
enum Agent {
    Codex,
    #[value(alias = "claude-code")]
    Claude,
    Generic,
}

#[test]
fn cli_arguments_are_consistent() {
    use clap::CommandFactory;
    Options::command().debug_assert();
}

fn main() -> ExitCode {
    let mut args: Vec<_> = std::env::args_os().collect();
    if args.len() == 1 {
        args.push("--help".into());
    }
    match run(Options::parse_from(args)) {
        Ok(code) => code,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn run(options: Options) -> io::Result<ExitCode> {
    let guide = match options.mode {
        Some(Mode::Agent) => Some(AGENT_GUIDE),
        Some(Mode::Customize) => Some(CUSTOMIZE_GUIDE),
        _ => None,
    };
    if let Some(text) = guide {
        io::stdout().write_all(text.as_bytes())?;
        return Ok(ExitCode::SUCCESS);
    }
    let mut root = std::env::current_dir()?;
    let directory = options.project.is_some();
    if let Some(path) = options.project {
        root = root.join(path).components().collect();
    }
    let explicit_config = options.config.is_some();
    let selection = Selection {
        explicit: options.config.is_some() && !matches!(options.mode, Some(Mode::Init { .. })),
        config: root.join(options.config.unwrap_or_else(|| "diw.toml".into())),
        plan: options.plan.map(|path| root.join(path)),
    };
    if selection.config.file_name().is_none() {
        return Err(io::Error::other("Expected a file path for --config."));
    }
    if let Some(Mode::Import { source, dry_run }) = options.mode {
        if selection.plan.is_some() {
            return Err(io::Error::other(
                "Pass the source roadmap once, without --plan.",
            ));
        }
        storage::import(
            &selection,
            &std::env::current_dir()?.join(source),
            dry_run,
            options.json,
        )
        .map_err(io::Error::other)?;
        return Ok(ExitCode::SUCCESS);
    }
    if let Some(Mode::Recover { backup }) = options.mode {
        if selection.plan.is_some() || explicit_config {
            return Err(io::Error::other(
                "Use --project PATH to select a recovery target.",
            ));
        }
        storage::recover(&root, &backup).map_err(io::Error::other)?;
        return Ok(ExitCode::SUCCESS);
    }
    if let Some(Mode::Init { agent, format }) = options.mode {
        let legacy = selection.plan.is_some() || explicit_config;
        let use_directory = matches!(format, Some(Format::Directory))
            || (format.is_none() && (directory || (!legacy && storage::has_directory(&root)?)));
        if use_directory {
            if legacy {
                return Err(io::Error::other(
                    "Use --project PATH for directory initialization.",
                ));
            }
            storage::initialize(&root).map_err(io::Error::other)?;
        } else {
            if directory || (!legacy && storage::has_directory(&root)?) {
                return Err(io::Error::other(
                    "Use --plan PATH for a separate single-file project.",
                ));
            }
            let settings = selection.load()?;
            create(
                &settings.project.roadmap,
                include_str!("../examples/starter.md"),
            )?;
            if selection.plan.is_none() {
                create(&selection.config, include_str!("../examples/diw.toml"))?;
            }
        }
        let guide = agent.map(|agent| match agent {
            Agent::Codex => ".agents/skills/diw/SKILL.md",
            Agent::Claude => ".claude/skills/diw/SKILL.md",
            Agent::Generic => ".diw/AGENT.md",
        });
        if let Some(path) = guide {
            create(&selection.root().join(path), AGENT_GUIDE)?;
        }
        if !options.json {
            next_steps(use_directory, guide, directory || legacy, &selection.config);
        }
        return Ok(ExitCode::SUCCESS);
    }
    let store = Store::select(selection, directory);
    if matches!(options.mode, Some(Mode::Check)) {
        return Ok(cli::check(storage::check(store), options.json));
    }
    let store = store?;
    let command = match options.mode {
        Some(Mode::Serve) => return serve(store, options.port).map(|()| ExitCode::SUCCESS),
        Some(Mode::Task(command)) => Some(command),
        Some(Mode::Cli { command }) => command,
        _ => None,
    };
    Ok(cli::Options {
        actor: options.actor,
        command,
        json: options.json,
    }
    .run(store))
}

fn next_steps(directory: bool, guide: Option<&str>, custom_selection: bool, config: &Path) {
    println!();
    if custom_selection {
        println!("Keep the same --project, --plan or --config options on project commands.");
    }
    if directory {
        println!("Create a task with a new ID, e.g. diw create TASK-001 \"Describe the project\"");
    } else {
        println!("Find available tasks with diw list --ready");
    }
    if cfg!(feature = "dashboard") {
        println!("Start the dashboard with diw serve (optional: --port 9000 or --port 0).");
        println!("Select Customize to preview your title, colors, logo, banner and mascot.");
        println!("For documentation, set docs = \"docs\" under [project] in the settings file and open Docs.");
    }
    let config = if directory {
        Path::new(".diw/config.toml")
    } else {
        config
    };
    println!(
        "Edit {} or run diw customize for examples and image sizes.",
        config.display()
    );
    println!("Run diw help for all commands or diw help <COMMAND> for details.");
    println!("Tell your agent:");
    match guide {
        Some(path) => println!("  Read {path} and follow its workflow for diw tasks."),
        None => {
            println!("  Run diw agent and follow its workflow for diw tasks.");
            println!("Optional: run diw init --agent codex (also available: claude, generic).");
        }
    }
}

fn create(path: &Path, contents: &str) -> io::Result<()> {
    let save = || -> io::Result<()> {
        fs::create_dir_all(path.parent().unwrap())?;
        let mut file = fs::File::create_new(path)?;
        file.write_all(contents.as_bytes())
    };
    match save() {
        Ok(()) => println!("Created {}", path.display()),
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists && path.is_file() => {
            println!("Kept {}", path.display());
        }
        Err(e) => return Err(io::Error::new(e.kind(), format!("{}: {e}", path.display()))),
    }
    Ok(())
}

async fn dashboard_listener(
    port: Option<u16>,
    preferred: u16,
) -> io::Result<tokio::net::TcpListener> {
    let bind = |port| tokio::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, port));
    match bind(port.unwrap_or(preferred)).await {
        Err(error) if error.kind() == io::ErrorKind::AddrInUse => {
            if let Some(port) = port {
                return Err(io::Error::new(
                    error.kind(),
                    format!("Port {port} is busy. Run diw serve --port 0 to choose a free port."),
                ));
            }
            let listener = bind(0).await?;
            eprintln!("Port {preferred} is busy. Using a free port.");
            Ok(listener)
        }
        result => result,
    }
}

#[tokio::main]
async fn serve(store: Store, port: Option<u16>) -> io::Result<()> {
    let settings = store.read().map_err(io::Error::other)?.settings;
    let plan = &settings.project.roadmap;
    if !cfg!(feature = "dashboard") {
        return Err(io::Error::other(
            "This CLI-only build has no dashboard. Rebuild with cargo build --release to include it.",
        ));
    }
    let listener = dashboard_listener(port, DEFAULT_PORT).await?;
    let host = listener.local_addr()?.to_string();
    println!("Open http://{host} in your browser.");
    println!("Tracking {}. Press Ctrl+C to stop.", plan.display());
    axum::serve(listener, web::router(store, host)).await
}

#[tokio::test]
async fn only_an_implicit_port_can_fall_back_when_busy() {
    let first = dashboard_listener(Some(0), DEFAULT_PORT).await.unwrap();
    let addr = first.local_addr().unwrap();
    assert!(addr.ip().is_loopback());
    assert_ne!(addr.port(), 0);

    let other = dashboard_listener(None, addr.port()).await.unwrap();
    let other_addr = other.local_addr().unwrap();
    assert_eq!(other_addr.ip(), addr.ip());
    assert_ne!(other_addr.port(), addr.port());

    let error = dashboard_listener(Some(addr.port()), DEFAULT_PORT)
        .await
        .unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::AddrInUse);
    assert!(error.to_string().contains("diw serve --port 0"));
}

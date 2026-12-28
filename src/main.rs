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

#[derive(Parser)]
#[command(version, about)]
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
    /// Dashboard port on 127.0.0.1. Use 0 to choose a free port.
    #[arg(long, global = true, default_value_t = 8787)]
    port: u16,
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
        #[arg(long, value_enum)]
        agent: Option<Agent>,
    },
    /// Import a single-file roadmap into .diw without changing the source.
    Import {
        source: PathBuf,
        #[arg(long)]
        dry_run: bool,
    },
    /// Resume an interrupted installation using the reported backup directory.
    Recover { backup: PathBuf },
    /// Open the local dashboard server.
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
    match run(Options::parse()) {
        Ok(code) => code,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn run(options: Options) -> io::Result<ExitCode> {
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
        if let Some(agent) = agent {
            let path = match agent {
                Agent::Codex => ".agents/skills/diw/SKILL.md",
                Agent::Claude => ".claude/skills/diw/SKILL.md",
                Agent::Generic => ".diw/AGENT.md",
            };
            create(
                &selection.root().join(path),
                include_str!("../docs/agent.md"),
            )?;
        }
        return Ok(ExitCode::SUCCESS);
    }
    let store = Store::select(selection, directory);
    if matches!(options.mode, Some(Mode::Check)) {
        return Ok(cli::check(storage::check(store), options.json));
    }
    let store = store?;
    let command = match options.mode {
        None if !cfg!(feature = "dashboard") || options.json => None,
        Some(Mode::Task(command)) => Some(command),
        Some(Mode::Cli { command }) => command,
        _ => return serve(store, options.port).map(|()| ExitCode::SUCCESS),
    };
    Ok(cli::Options {
        actor: options.actor,
        command,
        json: options.json,
    }
    .run(store))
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

#[tokio::main]
async fn serve(store: Store, port: u16) -> io::Result<()> {
    let settings = store.read().map_err(io::Error::other)?.settings;
    let plan = &settings.project.roadmap;
    if !cfg!(feature = "dashboard") {
        return Err(io::Error::other(
            "This CLI-only build has no dashboard. Rebuild with cargo build --release to include it.",
        ));
    }
    let listener = tokio::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, port))
        .await
        .map_err(|error| {
            if error.kind() == io::ErrorKind::AddrInUse {
                io::Error::new(
                    error.kind(),
                    format!("Port {port} is busy. Use --port 0 to choose a free port."),
                )
            } else {
                error
            }
        })?;
    let host = listener.local_addr()?.to_string();
    println!("diw at http://{} using {}", host, plan.display());
    axum::serve(listener, web::router(store, host)).await
}

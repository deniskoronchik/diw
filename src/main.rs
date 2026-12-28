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
    /// Dashboard port on 127.0.0.1. Use 0 to choose a free port.
    #[arg(long, global = true, default_value_t = 8787)]
    port: u16,
    /// Emit one JSON document for a task command.
    #[arg(long, global = true)]
    json: bool,
    #[command(subcommand)]
    mode: Option<Mode>,
}

#[derive(clap::Subcommand)]
enum Mode {
    /// Create a starter roadmap and optional agent instructions. Keep existing files.
    Init {
        #[arg(long, value_enum)]
        agent: Option<Agent>,
    },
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
enum Agent {
    Codex,
    #[value(alias = "claude-code")]
    Claude,
    Generic,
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
    let root = std::env::current_dir()?;
    let selection = Selection {
        explicit: options.config.is_some() && !matches!(options.mode, Some(Mode::Init { .. })),
        config: root.join(options.config.unwrap_or_else(|| "diw.toml".into())),
        plan: options.plan.map(|path| root.join(path)),
    };
    if selection.config.file_name().is_none() {
        return Err(io::Error::other("Expected a file path for --config."));
    }
    if let Some(Mode::Init { agent }) = options.mode {
        let settings = selection.load()?;
        create(
            &settings.project.roadmap,
            include_str!("../examples/starter.md"),
        )?;
        if selection.plan.is_none() {
            create(&selection.config, include_str!("../examples/diw.toml"))?;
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
    let store = Store::new(selection);
    let command = match options.mode {
        None if !cfg!(feature = "dashboard") || options.json => None,
        Some(Mode::Task(command)) => Some(command),
        Some(Mode::Cli { command }) => command,
        _ => return serve(store, options.port).map(|()| ExitCode::SUCCESS),
    };
    Ok(cli::Options {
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
    let settings = store.selection.load()?;
    let plan = &settings.project.roadmap;
    if !plan.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!(
                "Roadmap not found at {}. Run diw init or pass --plan PATH.",
                plan.display()
            ),
        ));
    }
    if !cfg!(feature = "dashboard") {
        return Err(io::Error::other(
            "This CLI-only build has no dashboard. Run npm run package to bundle it.",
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

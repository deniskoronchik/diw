use std::{env, fs, path::Path, process::Command};

pub fn configure() -> String {
    let mut version = env!("CARGO_PKG_VERSION").to_owned();
    if env::var("PROFILE").unwrap() == "debug" {
        let suffix = if env!("CARGO_PKG_VERSION_PRE").is_empty() {
            "-dev"
        } else {
            ".dev"
        };
        version.insert_str(version.find('+').unwrap_or(version.len()), suffix);
        if let Some(commit) = git_commit() {
            version.push(if version.contains('+') { '.' } else { '+' });
            version.push_str(&commit);
        }
    }
    println!("cargo:rustc-env=DIW_VERSION={version}");
    if env::var("CARGO_CFG_TARGET_OS").unwrap() == "windows" {
        windows_resource(&version);
    }
    version
}

fn git(args: &[&str]) -> Option<String> {
    let output = Command::new("git").args(args).output().ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

fn git_commit() -> Option<String> {
    // A source archive may be unpacked inside an unrelated checkout.
    if !Path::new(".git").exists() {
        return None;
    }
    let head = git(&["rev-parse", "--git-path", "HEAD"])?;
    println!("cargo:rerun-if-changed={head}");
    if let Some(branch) = git(&["symbolic-ref", "-q", "HEAD"]) {
        let path = git(&["rev-parse", "--git-path", &branch])?;
        if Path::new(&path).is_file() {
            println!("cargo:rerun-if-changed={path}");
        } else {
            // After git gc the next commit creates a loose ref again.
            for name in ["refs/heads", "packed-refs"] {
                let path = git(&["rev-parse", "--git-path", name])?;
                if Path::new(&path).exists() {
                    println!("cargo:rerun-if-changed={path}");
                }
            }
        }
    }
    git(&["rev-parse", "--short=7", "--verify", "HEAD"])
}

fn windows_resource(version: &str) {
    let parts = [
        env!("CARGO_PKG_VERSION_MAJOR"),
        env!("CARGO_PKG_VERSION_MINOR"),
        env!("CARGO_PKG_VERSION_PATCH"),
        "0",
    ];
    let resource = include_str!("diw.rc")
        .replace("@NUMBERS@", &parts.join(","))
        .replace("@FILE_VERSION@", &parts.join("."))
        .replace("@PRODUCT_VERSION@", version);
    let path = Path::new(&env::var_os("OUT_DIR").unwrap()).join("diw.rc");
    fs::write(&path, resource).unwrap();
    embed_resource::compile_for(path, ["diw"], embed_resource::NONE)
        .manifest_required()
        .expect("Could not compile the Windows version resource");
}

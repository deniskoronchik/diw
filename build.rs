use std::{env, path::Path, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if env::var_os("CARGO_FEATURE_DASHBOARD").is_none() {
        return;
    }

    for input in [
        "index.html",
        "src",
        "public",
        "tsconfig.json",
        "vite.config.ts",
        "package.json",
        "package-lock.json",
    ] {
        println!("cargo:rerun-if-changed=frontend/{input}");
    }

    if !Path::new("frontend/node_modules/.package-lock.json").is_file() {
        npm(&["ci", "--include=dev", "--no-audit", "--no-fund"]);
    }
    let out = format!("{}/dashboard", env::var("OUT_DIR").unwrap());
    npm(&["run", "build", "--", "--outDir", &out, "--emptyOutDir"]);
}

fn npm(args: &[&str]) {
    let npm = if cfg!(windows) { "npm.cmd" } else { "npm" };
    let status = Command::new(npm)
        .current_dir("frontend")
        .args(args)
        .status()
        .expect("Install Node.js and npm or build the CLI with --no-default-features");
    assert!(
        status.success(),
        "npm {} failed in frontend",
        args.join(" ")
    );
}

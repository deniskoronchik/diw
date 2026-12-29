mod document;
mod edit;
mod import;
mod install;
pub(super) use edit::{lock, update};
pub use edit::{Action, Change, Fields};
pub use import::import;
pub use install::{initialize, recover};
mod links;
mod parse;
mod scan;
use super::check::Issue;
pub use scan::load;
use scan::load_installed;
pub(super) use scan::{check, settings};
#[cfg(test)]
mod tests;
#[cfg(test)]
use std::fs;

use super::Error;
use crate::{history::History, plan::Plan};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, io, path::Path};

pub type Files = BTreeMap<String, String>;
pub const COLLECTIONS: [&str; 3] = ["tasks", "groups", "releases"];

pub(super) fn linked(meta: &std::fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
        meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
    }
    #[cfg(not(windows))]
    meta.is_symlink()
}

pub fn check_path(path: &Path) -> io::Result<bool> {
    match path.symlink_metadata() {
        Ok(meta) if linked(&meta) => Err(io::Error::other(format!(
            "Refusing linked project path {}",
            path.display()
        ))),
        Ok(_) => Ok(true),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e),
    }
}

pub fn present(root: &Path) -> io::Result<bool> {
    let dir = root.join(".diw");
    if !check_path(&dir)? {
        return Ok(false);
    }
    for entry in [
        "metadata.toml",
        "config.toml",
        "tasks",
        "groups",
        "releases",
        ".installing",
    ] {
        if check_path(&dir.join(entry))? {
            return Ok(true);
        }
    }
    Ok(false)
}

fn invalid(path: &str, reason: impl std::fmt::Display) -> Issue {
    Issue::new(format!(".diw/{path}"), reason)
}

pub fn revision(root: &Path, files: &Files) -> String {
    let mut hash = Sha256::new();
    hash.update(root.as_os_str().as_encoded_bytes());
    for (name, data) in files {
        for bytes in [name, data] {
            hash.update((bytes.len() as u64).to_le_bytes());
            hash.update(bytes.as_bytes());
        }
    }
    format!("{:x}", hash.finalize())
}

pub fn read(root: &Path) -> Result<Plan, Error> {
    let files = load(root)?;
    let plan = parse::project(root, &files)?;
    Ok(History::read(root).attach(plan))
}

pub(super) fn validate_config(root: &Path, config: &str) -> Result<(), Error> {
    let mut files = load(root)?;
    files.insert("config.toml".into(), config.into());
    parse::project(root, &files)?;
    Ok(())
}

use super::{directory, legacy, Store};
use serde::Serialize;
use std::{fmt, io};

#[derive(Debug, Serialize, Eq, PartialEq, Ord, PartialOrd)]
pub struct Issue {
    pub path: String,
    pub message: String,
}

impl Issue {
    pub fn new(path: impl Into<String>, reason: impl fmt::Display) -> Self {
        Self {
            path: path.into(),
            message: reason.to_string(),
        }
    }
}

impl fmt::Display for Issue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.path, self.message)
    }
}

#[derive(Default, Serialize)]
pub struct Counts {
    pub tasks: usize,
    pub groups: usize,
    pub releases: usize,
    pub tags: usize,
    pub templates: usize,
}

#[derive(Serialize)]
pub struct Report {
    pub valid: bool,
    pub format: &'static str,
    pub counts: Option<Counts>,
    pub errors: Vec<Issue>,
}

pub fn check(selection: io::Result<Store>) -> Report {
    let mut errors = Vec::new();
    let mut counts = Counts::default();
    let mut format = "directory";
    match selection {
        Err(err) => errors.push(Issue::new(".diw", err)),
        Ok(store) if store.directory => {
            directory::check(store.selection.root(), &mut counts, &mut errors);
        }
        Ok(store) => {
            format = "single-file";
            match store.selection.load() {
                Err(err) => errors.push(Issue::new(
                    store.selection.config.display().to_string(),
                    err,
                )),
                Ok(settings) => match legacy::check(&settings) {
                    Err(err) => errors.push(Issue::new(
                        settings.project.roadmap.display().to_string(),
                        err,
                    )),
                    Ok(total) => counts.tasks = total,
                },
            }
        }
    }
    errors.sort();
    errors.dedup();
    let valid = errors.is_empty();
    Report {
        valid,
        format,
        counts: valid.then_some(counts),
        errors,
    }
}

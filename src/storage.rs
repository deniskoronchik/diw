mod appearance;
pub use appearance::Customization;
mod check;
pub use check::{check, Report};
mod directory;
mod docs;
pub use directory::{import, initialize, recover};
pub use directory::{Action, Change, Fields};
pub use docs::{Document, DocumentEdit};
mod legacy;
use crate::{
    config::Selection,
    plan::{Plan, Update},
};
pub use directory::present as has_directory;
use std::io;
#[derive(Debug)]
pub enum Error {
    Invalid(String),
    Conflict,
    Missing,
    Io(std::io::Error),
}

impl From<std::io::Error> for Error {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value)
    }
}

pub struct Store {
    pub selection: Selection,
    pub directory: bool,
    automatic: bool,
}

impl Store {
    pub fn change(&self, id: &str, change: Change) -> Result<Plan, Error> {
        self.verify_selection()?;
        if !self.directory {
            return Err(Error::Invalid(
                "This action requires a directory project.".into(),
            ));
        }
        directory::update(self.selection.root(), id, change)
    }
    pub fn new(selection: Selection) -> Self {
        Self {
            selection,
            directory: false,
            automatic: false,
        }
    }
    pub fn select(selection: Selection, force_directory: bool) -> io::Result<Self> {
        if selection.plan.is_some() || selection.explicit {
            return Ok(Self::new(selection));
        }
        let directory = force_directory || has_directory(selection.root())?;
        if directory && (selection.root().join("ROADMAP.md").exists() || selection.config.exists())
        {
            eprintln!(
                "Using {}. Pass --plan or --config to select a single-file project.",
                selection.root().join(".diw").display()
            );
        }
        Ok(Self {
            selection,
            directory,
            automatic: !force_directory,
        })
    }
    fn verify_selection(&self) -> Result<(), Error> {
        if self.automatic && self.directory != has_directory(self.selection.root())? {
            return Err(Error::Conflict);
        }
        Ok(())
    }
    pub fn settings(&self) -> Result<crate::config::Settings, Error> {
        self.verify_selection()?;
        if self.directory {
            directory::settings(self.selection.root())
        } else {
            Ok(self.selection.load()?)
        }
    }
    pub fn read(&self) -> Result<Plan, Error> {
        self.verify_selection()?;
        if self.directory {
            return directory::read(self.selection.root());
        }
        legacy::read(&self.selection)
    }
    pub fn update(&self, id: &str, change: Update) -> Result<Plan, Error> {
        self.verify_selection()?;
        if self.directory {
            return Err(Error::Invalid("Use a directory task action.".into()));
        }
        legacy::update(self, id, change)
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Invalid(s) => f.write_str(s),
            Self::Conflict => f.write_str("Project changed or busy. Refresh and retry."),
            Self::Missing => f.write_str("Task not found."),
            Self::Io(e) => e.fmt(f),
        }
    }
}
impl std::error::Error for Error {}

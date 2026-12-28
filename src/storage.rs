use crate::{
    config::{Selection, Settings},
    history::History,
    plan::{Plan, Status, Update},
};
use std::io::Write;
use std::path::Path;
use tempfile::Builder;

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
}

fn source_at(path: &Path) -> Result<String, Error> {
    std::fs::read_to_string(path).map_err(|e| {
        Error::Io(std::io::Error::new(
            e.kind(),
            format!("Cannot read {}: {e}", path.display()),
        ))
    })
}

fn parse(source: &str, settings: &Settings) -> Result<Plan, Error> {
    Plan::configured(source, settings)
        .map_err(|e| Error::Invalid(format!("{}: {e}", settings.project.roadmap.display())))
}

impl Store {
    pub fn new(selection: Selection) -> Self {
        Self { selection }
    }

    pub fn read(&self) -> Result<Plan, Error> {
        let settings = self.selection.load()?;
        let path = &settings.project.roadmap;
        let plan = parse(&source_at(path)?, &settings)?;
        Ok(History::read(path.parent().unwrap()).attach(plan))
    }

    pub fn update(&self, id: &str, mut change: Update) -> Result<Plan, Error> {
        if change.evidence.contains(['\n', '\r']) {
            return Err(Error::Invalid("Keep evidence on one line".into()));
        }
        let settings = self.selection.load()?;
        let path = &settings.project.roadmap;
        let history = History::read(path.parent().unwrap());
        // The pending file doubles as an exclusive writer lock across CLI and web processes.
        let mut lock = std::ffi::OsString::from(".");
        lock.push(path.file_name().unwrap());
        lock.push(".lock");
        let mut temp = Builder::new()
            .prefix(&lock)
            .rand_bytes(0)
            .tempfile_in(path.parent().unwrap())
            .map_err(|error| match error.kind() {
                std::io::ErrorKind::AlreadyExists => Error::Conflict,
                _ => Error::Io(error),
            })?;
        let source = source_at(path)?;
        let current = parse(&source, &settings)?;
        if change.version != current.version {
            return Err(Error::Conflict);
        }
        let task = current.task(id).ok_or(Error::Missing)?;
        if change.status != task.status
            && matches!(change.status, Status::InProgress | Status::Done)
        {
            for dep in &task.depends_on {
                if current.task(dep).is_some_and(|t| t.status != Status::Done) {
                    return Err(Error::Invalid(format!("{id} still depends on {dep}.")));
                }
            }
        }
        if let Some(steps) = &change.steps {
            for step in steps {
                step.validate().map_err(Error::Invalid)?;
            }
        }
        if let Some(result) = &change.result {
            result.validate().map_err(Error::Invalid)?;
        } else if change.status == Status::Done && task.status != Status::Done {
            return Err(Error::Invalid(
                "Include what changed, review notes and open questions to complete a task.".into(),
            ));
        }
        if let Some(hashes) = &change.commits {
            change.commits = Some(history.resolve(task, hashes).map_err(Error::Invalid)?);
        }
        let updated = current.edit(&source, id, &change).ok_or(Error::Missing)?;
        let plan = parse(&updated, &settings)?;
        temp.write_all(updated.as_bytes())?;
        temp.as_file()
            .set_permissions(std::fs::metadata(path)?.permissions())?;
        temp.as_file().sync_all()?;
        if self.selection.load()? != settings || source_at(path)? != source {
            return Err(Error::Conflict);
        }
        temp.persist(path).map_err(|error| error.error)?;
        Ok(history.attach(plan))
    }
}

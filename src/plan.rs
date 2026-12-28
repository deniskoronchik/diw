pub mod directory;
mod steps;

pub use steps::{Step, StepProgress, StepStatus};

use crate::config::Settings;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Todo,
    InProgress,
    Blocked,
    Review,
    Cancelled,
    Done,
}

impl Status {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Todo => "todo",
            Self::InProgress => "in_progress",
            Self::Blocked => "blocked",
            Self::Done => "done",
            Self::Review => "review",
            Self::Cancelled => "cancelled",
        }
    }

    pub(crate) fn needs_evidence(self) -> bool {
        matches!(self, Self::Blocked | Self::Done)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Update {
    pub version: String,
    pub status: Status,
    pub evidence: String,
    pub commits: Option<Vec<String>>,
    pub result: Option<TaskResult>,
    pub steps: Option<Vec<Step>>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskResult {
    pub changes: String,
    pub review: String,
    pub questions: String,
}

impl TaskResult {
    pub fn validate(&self) -> Result<(), String> {
        for (label, text) in [
            ("What changed", &self.changes),
            ("Review notes", &self.review),
            ("Open questions", &self.questions),
        ] {
            if matches!(text.trim(), "" | "—") || text.contains(['\n', '\r']) {
                return Err(format!("Provide one line for {label}."));
            }
        }
        Ok(())
    }
}

#[derive(Serialize, Default)]
pub struct Commit {
    pub hash: String,
    pub subject: Option<String>,
    pub url: Option<String>,
    pub automatic: bool,
}

#[derive(Serialize)]
pub struct Task {
    pub id: String,
    pub title: String,
    pub status: Status,
    pub priority: String,
    #[serde(rename = "dependsOn")]
    pub depends_on: Vec<String>,
    pub acceptance: String,
    pub evidence: String,
    pub result: Option<TaskResult>,
    pub commits: Vec<Commit>,
    pub steps: Vec<Step>,
    pub progress: Option<StepProgress>,
    pub available: bool,
    pub blocker: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<directory::Details>,
}

#[derive(Serialize)]
pub struct Phase {
    pub id: String,
    pub title: String,
    pub release: bool,
    pub tasks: Vec<Task>,
}

#[derive(Default, Serialize)]
pub struct Summary {
    pub total: usize,
    pub done: usize,
    pub todo: usize,
    #[serde(rename = "inProgress")]
    pub in_progress: usize,
    pub blocked: usize,
    pub blockers: usize,
    pub available: usize,
}

#[derive(Serialize)]
pub struct Plan {
    #[serde(flatten)]
    pub settings: Settings,
    pub version: String,
    pub phases: Vec<Phase>,
    pub summary: Summary,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub directory: Option<directory::Directory>,
}

impl Plan {
    pub fn task(&self, id: &str) -> Option<&Task> {
        self.phases
            .iter()
            .flat_map(|p| &p.tasks)
            .find(|task| task.id == id)
    }
}

pub(crate) fn validate_dependencies(phases: &[Phase]) -> Result<(), String> {
    let mut tasks = HashMap::new();
    for task in phases.iter().flat_map(|p| &p.tasks) {
        if tasks.insert(&task.id, task).is_some() {
            return Err(format!("Duplicate task {}", task.id));
        }
    }
    let mut resolved = HashSet::new();
    while resolved.len() < tasks.len() {
        let before = resolved.len();
        for task in tasks.values() {
            if task.depends_on.iter().all(|dep| resolved.contains(dep)) {
                resolved.insert(task.id.clone());
            }
        }
        if before == resolved.len() {
            let unresolved = tasks.values().find(|t| !resolved.contains(&t.id)).unwrap();
            return Err(format!(
                "Missing or circular dependency for {}",
                unresolved.id
            ));
        }
    }
    Ok(())
}

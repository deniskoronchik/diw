mod markdown;
mod steps;

pub use steps::{Step, StepProgress, StepStatus};

use crate::config::Settings;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashSet;

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Todo,
    InProgress,
    Blocked,
    Done,
}

impl Status {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Todo => "todo",
            Self::InProgress => "in_progress",
            Self::Blocked => "blocked",
            Self::Done => "done",
        }
    }

    fn needs_evidence(self) -> bool {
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
    #[serde(skip)]
    status_line: usize,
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
}

impl Plan {
    #[cfg(test)]
    pub fn parse(source: &str) -> Result<Self, String> {
        Self::configured(source, &Settings::default())
    }

    pub fn configured(source: &str, settings: &Settings) -> Result<Self, String> {
        let mut phases = markdown::parse(source)?;
        let mut summary = Summary::default();
        let done: HashSet<_> = phases
            .iter()
            .flat_map(|p| &p.tasks)
            .filter(|t| t.status == Status::Done)
            .map(|t| t.id.clone())
            .collect();
        for phase in &mut phases {
            phase.release = !settings.release.exclude_phases.contains(&phase.id);
            for task in &mut phase.tasks {
                task.available = task.status == Status::Todo
                    && task.depends_on.iter().all(|id| done.contains(id));
                if !phase.release {
                    continue;
                }
                summary.total += 1;
                summary.available += usize::from(task.available);
                task.blocker = task.status != Status::Done
                    && settings
                        .release
                        .blocking_priorities
                        .contains(&task.priority);
                summary.blockers += usize::from(task.blocker);
                match task.status {
                    Status::Todo => summary.todo += 1,
                    Status::InProgress => summary.in_progress += 1,
                    Status::Blocked => summary.blocked += 1,
                    Status::Done => summary.done += 1,
                }
            }
        }
        Ok(Self {
            settings: settings.clone(),
            version: format!(
                "{:x}",
                Sha256::new()
                    .chain_update(serde_json::to_vec(settings).map_err(|e| e.to_string())?)
                    .chain_update([0])
                    .chain_update(source)
                    .finalize()
            ),
            phases,
            summary,
        })
    }

    pub fn task(&self, id: &str) -> Option<&Task> {
        self.phases
            .iter()
            .flat_map(|p| &p.tasks)
            .find(|task| task.id == id)
    }

    pub fn edit(&self, source: &str, id: &str, update: &Update) -> Option<String> {
        let task = self.task(id)?;
        let evidence = update.evidence.trim();
        let evidence_line = task.status_line + 4;
        let has_links = task.commits.iter().any(|c| !c.automatic);
        let newline = if source.contains("\r\n") {
            "\r\n"
        } else {
            "\n"
        };
        let mut lines: Vec<_> = source.split_inclusive('\n').collect();
        let status = format!("- Status: {}{newline}", update.status.as_str());
        if task.status != update.status {
            lines[task.status_line] = &status;
        }
        let value = if evidence.is_empty() { "—" } else { evidence };
        let mut fields = if value == task.evidence {
            lines[evidence_line]
                .trim_end_matches(['\r', '\n'])
                .to_owned()
        } else {
            format!("- Evidence: {value}")
        };
        let mut last = evidence_line;
        if let Some(hashes) = &update.commits {
            last += usize::from(has_links);
            if !hashes.is_empty() {
                fields.push_str(newline);
                fields.push_str("- Commits: ");
                fields.push_str(&hashes.join(", "));
            }
        } else if (update.result.is_some() || update.steps.is_some()) && has_links {
            last += 1;
            fields.push_str(newline);
            fields.push_str(lines[last].trim_end_matches(['\r', '\n']));
        }
        if let Some(result) = &update.result {
            if task.result.is_some() {
                last += 3;
            }
            fields.push_str(&format!(
                "{newline}- What changed: {}{newline}- Review notes: {}{newline}- Open questions: {}",
                result.changes.trim(),
                result.review.trim(),
                result.questions.trim()
            ));
        } else if update.steps.is_some() && task.result.is_some() {
            for line in &lines[last + 1..=last + 3] {
                fields.push_str(newline);
                fields.push_str(line.trim_end_matches(['\r', '\n']));
            }
            last += 3;
        }
        if let Some(steps) = &update.steps {
            last += task.steps.len();
            for step in steps {
                fields.push_str(&format!(
                    "{newline}- Step: {} — {}",
                    step.status.as_str(),
                    step.title.trim()
                ));
            }
        }
        let final_line = lines[last];
        fields.push_str(&final_line[final_line.trim_end_matches(['\r', '\n']).len()..]);
        lines.splice(evidence_line..=last, [fields.as_str()]);
        Some(lines.concat())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROADMAP: &str = include_str!("../tests/fixtures/legacy.md");

    #[test]
    fn optional_commits_round_trip_at_end_of_file() {
        let source = "## 00 — Audit\n### ID-001 — Example\n- Status: todo\n- Priority: P0\n- Depends on: none\n- Acceptance: Test\n- Evidence: —";
        for original in [
            source.to_string(),
            source.replace('\n', "\r\n"),
            format!("{source}\n"),
        ] {
            let plan = Plan::parse(&original).unwrap();
            let mut change = Update {
                version: plan.version.clone(),
                status: Status::Todo,
                evidence: String::new(),
                commits: Some(vec!["a".repeat(40)]),
                steps: None,
                result: None,
            };
            let edited = plan.edit(&original, "ID-001", &change).unwrap();
            let linked = Plan::parse(&edited).unwrap();
            assert_eq!(linked.task("ID-001").unwrap().commits.len(), 1);
            change.commits = Some(vec![]);
            assert_eq!(linked.edit(&edited, "ID-001", &change).unwrap(), original);
        }
    }

    #[test]
    fn results_follow_manual_links_and_require_all_three_fields_in_order() {
        let source = format!(
            "## 00 — Audit\n### ID-001 — Example\n- Status: todo\n- Priority: P0\n- Depends on: none\n- Acceptance: Test\n- Evidence: —\n- Commits: {}",
            "a".repeat(40)
        );
        let plan = Plan::parse(&source).unwrap();
        let change = Update {
            version: plan.version.clone(),
            status: Status::Done,
            evidence: "Passed".into(),
            commits: None,
            steps: None,
            result: Some(TaskResult {
                changes: "Added retries.".into(),
                review: "Check limits.".into(),
                questions: "None".into(),
            }),
        };
        let edited = plan.edit(&source, "ID-001", &change).unwrap();
        assert!(edited.ends_with("- Open questions: None"));
        let updated = Plan::parse(&edited).unwrap();
        assert_eq!(updated.task("ID-001").unwrap().commits.len(), 1);
        assert_eq!(updated.edit(&edited, "ID-001", &change).unwrap(), edited);
        for invalid in [
            edited.replace("- Review notes: Check limits.\n", ""),
            edited.replace("- What changed: Added retries.\n", ""),
            format!("{edited}\n- Open questions: None"),
        ] {
            assert!(Plan::parse(&invalid).is_err());
        }
    }

    #[test]
    fn legacy_release_scope_and_history_are_preserved() {
        let mut settings = Settings::default();
        settings.release.exclude_phases = vec!["12".into(), "Backlog".into()];
        let plan = Plan::configured(ROADMAP, &settings).unwrap();
        assert_eq!(plan.summary.total, 2);
        assert_eq!(plan.summary.done, 1);
        assert_eq!(plan.summary.blockers, 1);
        assert_eq!(plan.summary.available, 1);
        assert!(!plan.phases[2].release);
        assert!(!plan.phases[3].release);
        let done = plan.task("OLD-001").unwrap();
        assert_eq!(done.evidence, "Opened a new project.");
        assert_eq!(
            done.result.as_ref().unwrap().review,
            "Check the empty state."
        );
        assert_eq!(done.commits[0].hash, "a".repeat(40));
        let next = plan.task("OLD-002").unwrap();
        assert_eq!(next.depends_on, ["OLD-001"]);
        assert!(next.available);
        assert_eq!(next.progress.as_ref().unwrap().percent, 50);
    }
}

mod markdown;
use super::{Error, Selection};
use crate::{
    config::Settings,
    history::History,
    plan::{Plan, Status, Summary, Update},
};
use sha2::{Digest, Sha256};
use std::{
    collections::{HashMap, HashSet},
    io::Write,
    path::Path,
};
use tempfile::Builder;
#[cfg(test)]
impl Plan {
    pub(crate) fn parse(source: &str) -> Result<Self, String> {
        Document::parse(source).map(|d| d.plan)
    }
}

struct Document {
    plan: Plan,
    positions: HashMap<String, usize>,
}
impl Document {
    #[cfg(test)]
    pub fn parse(source: &str) -> Result<Self, String> {
        Self::configured(source, &Settings::default())
    }

    pub fn configured(source: &str, settings: &Settings) -> Result<Self, String> {
        let mut positions = HashMap::new();
        let mut phases = markdown::parse(source, &mut positions)?;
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
                    Status::Review | Status::Cancelled => unreachable!("legacy status parser"),
                }
            }
        }
        Ok(Self {
            positions,
            plan: Plan {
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
                directory: None,
            },
        })
    }

    pub fn edit(&self, source: &str, id: &str, update: &Update) -> Option<String> {
        let task = self.plan.task(id)?;
        let status_line = *self.positions.get(id)?;
        let evidence = update.evidence.trim();
        let evidence_line = status_line + 4;
        let has_links = task.commits.iter().any(|c| !c.automatic);
        let newline = if source.contains("\r\n") {
            "\r\n"
        } else {
            "\n"
        };
        let mut lines: Vec<_> = source.split_inclusive('\n').collect();
        let status = format!("- Status: {}{newline}", update.status.as_str());
        if task.status != update.status {
            lines[status_line] = &status;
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

fn source_at(path: &Path) -> Result<String, Error> {
    std::fs::read_to_string(path).map_err(|e| {
        Error::Io(std::io::Error::new(
            e.kind(),
            format!("Cannot read {}: {e}", path.display()),
        ))
    })
}

pub(super) fn import_plan(source: &str, settings: &Settings) -> Result<(Plan, String), Error> {
    let doc = parse(source, settings)?;
    let mut preamble = String::new();
    let mut in_plan = false;
    let mut covered = std::collections::HashSet::new();
    for (id, start) in &doc.positions {
        let task = doc.plan.task(id).unwrap();
        let size = 5
            + task.steps.len()
            + usize::from(!task.commits.is_empty())
            + 3 * usize::from(task.result.is_some());
        covered.extend(*start..start + size);
    }
    for (i, line) in source.lines().enumerate() {
        if line.starts_with("## ") {
            in_plan = true;
        }
        if !in_plan {
            preamble.push_str(line);
            preamble.push('\n');
        } else if !line.trim().is_empty()
            && !line.starts_with("### ")
            && !(line.starts_with("## ") && line != "## How to maintain the plan")
            && !covered.contains(&i)
        {
            return Err(Error::Invalid(format!("Unmapped Markdown at line {}: {line}. Preserve this text explicitly before importing.",i+1)));
        }
    }
    Ok((doc.plan, preamble))
}
fn parse(source: &str, settings: &Settings) -> Result<Document, Error> {
    Document::configured(source, settings)
        .map_err(|e| Error::Invalid(format!("{}: {e}", settings.project.roadmap.display())))
}

pub(super) fn check(settings: &Settings) -> Result<usize, Error> {
    let source = std::fs::read_to_string(&settings.project.roadmap)?;
    let doc = Document::configured(&source, settings).map_err(Error::Invalid)?;
    Ok(doc.positions.len())
}

pub(super) fn read(selection: &Selection) -> Result<Plan, Error> {
    let settings = selection.load()?;
    let path = &settings.project.roadmap;
    let plan = parse(&source_at(path)?, &settings)?;
    Ok(History::read(path.parent().unwrap()).attach(plan.plan))
}

pub(super) fn lock_source(path: &Path) -> Result<tempfile::NamedTempFile, Error> {
    // The pending file doubles as an exclusive writer lock across CLI and web processes.
    let mut lock = std::ffi::OsString::from(".");
    lock.push(path.file_name().unwrap());
    lock.push(".lock");
    Builder::new()
        .prefix(&lock)
        .rand_bytes(0)
        .tempfile_in(path.parent().unwrap())
        .map_err(|error| match error.kind() {
            std::io::ErrorKind::AlreadyExists => Error::Conflict,
            _ => Error::Io(error),
        })
}

pub(super) fn update(store: &super::Store, id: &str, mut change: Update) -> Result<Plan, Error> {
    let selection = &store.selection;
    if matches!(change.status, Status::Review | Status::Cancelled) {
        return Err(Error::Invalid(
            "This status requires a directory project.".into(),
        ));
    }
    if change.evidence.contains(['\n', '\r']) {
        return Err(Error::Invalid("Keep evidence on one line".into()));
    }
    let settings = selection.load()?;
    let path = &settings.project.roadmap;
    let history = History::read(path.parent().unwrap());
    let mut temp = lock_source(path)?;
    let source = source_at(path)?;
    let current = parse(&source, &settings)?;
    if change.version != current.plan.version {
        return Err(Error::Conflict);
    }
    let task = current.plan.task(id).ok_or(Error::Missing)?;
    if change.status != task.status && matches!(change.status, Status::InProgress | Status::Done) {
        for dep in &task.depends_on {
            if current
                .plan
                .task(dep)
                .is_some_and(|t| t.status != Status::Done)
            {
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
    if selection.load()? != settings || source_at(path)? != source {
        return Err(Error::Conflict);
    }
    store.verify_selection()?;
    temp.persist(path).map_err(|error| error.error)?;
    Ok(history.attach(plan.plan))
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan::TaskResult;

    const ROADMAP: &str = include_str!("../../tests/fixtures/legacy.md");

    #[test]
    fn optional_commits_round_trip_at_end_of_file() {
        let source = "## 00 — Audit\n### ID-001 — Example\n- Status: todo\n- Priority: P0\n- Depends on: none\n- Acceptance: Test\n- Evidence: —";
        for original in [
            source.to_string(),
            source.replace('\n', "\r\n"),
            format!("{source}\n"),
        ] {
            let plan = Document::parse(&original).unwrap();
            let mut change = Update {
                version: plan.plan.version.clone(),
                status: Status::Todo,
                evidence: String::new(),
                commits: Some(vec!["a".repeat(40)]),
                steps: None,
                result: None,
            };
            let edited = plan.edit(&original, "ID-001", &change).unwrap();
            let linked = Document::parse(&edited).unwrap();
            assert_eq!(linked.plan.task("ID-001").unwrap().commits.len(), 1);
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
        let plan = Document::parse(&source).unwrap();
        let change = Update {
            version: plan.plan.version.clone(),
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
        let updated = Document::parse(&edited).unwrap();
        assert_eq!(updated.plan.task("ID-001").unwrap().commits.len(), 1);
        assert_eq!(updated.edit(&edited, "ID-001", &change).unwrap(), edited);
        for invalid in [
            edited.replace("- Review notes: Check limits.\n", ""),
            edited.replace("- What changed: Added retries.\n", ""),
            format!("{edited}\n- Open questions: None"),
        ] {
            assert!(Document::parse(&invalid).is_err());
        }
    }

    #[test]
    fn legacy_release_scope_and_history_are_preserved() {
        let mut settings = Settings::default();
        settings.release.exclude_phases = vec!["12".into(), "Backlog".into()];
        let plan = Document::configured(ROADMAP, &settings).unwrap().plan;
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

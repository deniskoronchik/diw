use super::{Commit, Phase, Status, Step, StepProgress, StepStatus, Task, TaskResult};
use std::collections::{HashMap, HashSet};

pub(super) fn parse(source: &str) -> Result<Vec<Phase>, String> {
    let mut phases: Vec<Phase> = Vec::new();
    let lines: Vec<_> = source.lines().collect();
    let mut task_end = 0;
    for (index, line) in lines.iter().enumerate() {
        if index < task_end {
            continue;
        }
        if line.trim_start().starts_with("- Step:") {
            return Err(format!(
                "Misplaced step on line {}. Keep steps together at the end of a task.",
                index + 1
            ));
        }
        if let Some(header) = line.strip_prefix("## ") {
            if header == "How to maintain the plan" {
                continue;
            }
            let (id, title) = heading(header, index)?;
            if phases.iter().any(|p| p.id == id) {
                return Err(format!("Duplicate phase {id}"));
            }
            phases.push(Phase {
                id: id.into(),
                title: title.into(),
                release: true,
                tasks: Vec::new(),
            });
        } else if let Some(header) = line.strip_prefix("### ") {
            let (id, title) = heading(header, index)?;
            let phase = phases
                .last_mut()
                .ok_or_else(|| format!("{id} needs a phase"))?;
            let start = index + 1 + usize::from(lines.get(index + 1) == Some(&""));
            let field = |offset: usize, prefix: &str| {
                lines
                    .get(start + offset)
                    .and_then(|line| line.strip_prefix(prefix))
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .ok_or_else(|| format!("{id} needs {prefix}on line {}", start + offset + 1))
            };
            let status = match field(0, "- Status: ")? {
                "todo" => Status::Todo,
                "in_progress" => Status::InProgress,
                "blocked" => Status::Blocked,
                "done" => Status::Done,
                _ => return Err(format!("Unknown status for {id}")),
            };
            let priority = field(1, "- Priority: ")?;
            if !matches!(priority, "P0" | "P1" | "P2") {
                return Err(format!("Invalid priority for {id}"));
            }
            let dependencies = field(2, "- Depends on: ")?;
            let evidence = field(4, "- Evidence: ")?;
            if status.needs_evidence() && evidence == "—" {
                return Err(format!("Provide evidence or a blocker for {id}"));
            }
            let commits = parse_commits(&lines[start + 5..], id)?;
            let offset = 5 + usize::from(!commits.is_empty());
            let result = if lines
                .get(start + offset)
                .is_some_and(|line| line.starts_with("- What changed:"))
            {
                let result = TaskResult {
                    changes: field(offset, "- What changed: ")?.into(),
                    review: field(offset + 1, "- Review notes: ")?.into(),
                    questions: field(offset + 2, "- Open questions: ")?.into(),
                };
                result
                    .validate()
                    .map_err(|error| format!("{id}: {error}"))?;
                Some(result)
            } else {
                None
            };
            let next = start + offset + if result.is_some() { 3 } else { 0 };
            let steps = parse_steps(&lines[next..], id)?;
            let progress = StepProgress::from_steps(&steps);
            if status == Status::Done && progress.as_ref().is_some_and(|p| p.done < p.total) {
                return Err(format!("Finish all steps before completing {id}."));
            }
            task_end = next + steps.len();
            if lines.get(task_end).is_some_and(|line| {
                [
                    "- Commits:",
                    "- What changed:",
                    "- Review notes:",
                    "- Open questions:",
                ]
                .iter()
                .any(|prefix| line.starts_with(prefix))
            }) {
                return Err(format!("Duplicate or misplaced task field for {id}"));
            }
            phase.tasks.push(Task {
                id: id.into(),
                title: title.into(),
                status,
                priority: priority.into(),
                depends_on: if dependencies == "none" {
                    vec![]
                } else {
                    dependencies
                        .split(',')
                        .map(|s| s.trim().to_owned())
                        .collect()
                },
                acceptance: field(3, "- Acceptance: ")?.into(),
                evidence: evidence.into(),
                commits,
                result,
                steps,
                progress,
                available: false,
                blocker: false,
                status_line: start,
            });
        }
    }
    if phases.is_empty() || phases.iter().any(|p| p.tasks.is_empty()) {
        return Err("Expected phases with tasks".into());
    }
    validate_dependencies(&phases)?;
    Ok(phases)
}

fn parse_steps(lines: &[&str], id: &str) -> Result<Vec<Step>, String> {
    let mut steps = Vec::new();
    for line in lines.iter().take_while(|line| line.starts_with("- Step:")) {
        let (status, title) = line
            .strip_prefix("- Step: ")
            .and_then(|value| value.split_once(" — "))
            .ok_or_else(|| format!("Expected '- Step: status — title' for {id}"))?;
        let step = Step {
            status: StepStatus::parse(status).map_err(|error| format!("{error} for {id}"))?,
            title: title.trim().into(),
        };
        step.validate().map_err(|error| format!("{id}: {error}"))?;
        steps.push(step);
    }
    Ok(steps)
}

fn parse_commits(lines: &[&str], id: &str) -> Result<Vec<Commit>, String> {
    let Some(value) = lines
        .first()
        .and_then(|line| line.strip_prefix("- Commits:"))
    else {
        return Ok(Vec::new());
    };
    let mut seen = HashSet::new();
    value
        .split(',')
        .map(|hash| {
            let hash = hash.trim().to_ascii_lowercase();
            if hash.len() != 40
                || !hash.bytes().all(|b| b.is_ascii_hexdigit())
                || !seen.insert(hash.clone())
            {
                return Err(format!("Expected distinct full commit hashes for {id}"));
            }
            Ok(Commit {
                hash,
                ..Commit::default()
            })
        })
        .collect()
}

fn heading(header: &str, index: usize) -> Result<(&str, &str), String> {
    header
        .split_once(" — ")
        .filter(|(id, title)| {
            !id.is_empty()
                && !title.trim().is_empty()
                && id.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
        })
        .ok_or_else(|| format!("Invalid heading on line {}", index + 1))
}

fn validate_dependencies(phases: &[Phase]) -> Result<(), String> {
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

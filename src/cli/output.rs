use super::Filter;
use crate::{
    plan::{Plan, StepStatus},
    storage::Error,
};
use serde_json::json;

pub(super) fn summary(plan: &Plan, json: bool) -> Result<(), Error> {
    let s = &plan.summary;
    if json {
        println!(
            "{}",
            json!({
                "version": plan.version,
                "summary": s,
                "project": plan.settings.project,
                "release": plan.settings.release,
            })
        );
    } else {
        println!(
            "{}/{} done, {} to do, {} in progress, {} blocked, {} ready, {} release blocker{}",
            s.done,
            s.total,
            s.todo,
            s.in_progress,
            s.blocked,
            s.available,
            s.blockers,
            if s.blockers == 1 { "" } else { "s" }
        );
    }
    Ok(())
}

pub(super) fn list(plan: &Plan, filter: Filter, json: bool) -> Result<(), Error> {
    if let Some(id) = &filter.phase {
        if !plan.phases.iter().any(|phase| &phase.id == id) {
            return Err(Error::Invalid(format!("Unknown phase {id}.")));
        }
    }
    let query = filter.search.unwrap_or_default().to_lowercase();
    let mut tasks = Vec::new();
    for phase in &plan.phases {
        let include = match &filter.phase {
            Some(id) => &phase.id == id,
            None => filter.all || phase.release,
        };
        if !include {
            continue;
        }
        for task in &phase.tasks {
            if (filter.blockers && !task.blocker)
                || (filter.ready && !task.available)
                || filter
                    .status
                    .as_ref()
                    .is_some_and(|s| s != task.status.as_str())
                || filter
                    .priority
                    .as_ref()
                    .is_some_and(|p| p != &task.priority)
                || !(task.id.to_lowercase().contains(&query)
                    || task.title.to_lowercase().contains(&query)
                    || task
                        .steps
                        .iter()
                        .any(|step| step.title.to_lowercase().contains(&query))
                    || task.commits.iter().any(|c| c.hash.starts_with(&query)))
            {
                continue;
            }
            if json {
                tasks.push(json!({
                    "phase": phase.id, "id": task.id, "title": task.title,
                    "priority": task.priority, "status": task.status,
                    "available": task.available, "blocker": task.blocker,
                    "release": phase.release, "dependsOn": task.depends_on,
                    "commits": task.commits, "progress": task.progress,
                }));
            } else {
                println!(
                    "{:<8} {:<9} {} {:<11} {}{}",
                    phase.id,
                    task.id,
                    task.priority,
                    task.status.as_str(),
                    task.title,
                    task.progress
                        .as_ref()
                        .map(|p| format!("  [{p}]"))
                        .unwrap_or_default()
                );
            }
        }
    }
    if json {
        println!("{}", json!({"version": plan.version, "tasks": tasks}));
    }
    Ok(())
}

pub(super) fn show(plan: &Plan, id: &str, json: bool) -> Result<(), Error> {
    let task = plan.task(id).ok_or(Error::Missing)?;
    let dependencies: Vec<_> = task
        .depends_on
        .iter()
        .filter_map(|id| plan.task(id))
        .collect();
    if json {
        println!(
            "{}",
            json!({"version": plan.version, "task": task, "dependencies": dependencies})
        );
    } else {
        println!(
            "{}  {}  {}  {}",
            task.id,
            task.priority,
            task.status.as_str(),
            task.title
        );
        println!("Acceptance: {}", task.acceptance);
        if let Some(progress) = &task.progress {
            println!("Progress: {progress}");
            for (index, step) in task.steps.iter().enumerate() {
                let mark = if step.status == StepStatus::Done {
                    "x"
                } else {
                    " "
                };
                println!("  {}. [{mark}] {}", index + 1, step.title);
            }
        }
        println!("Evidence: {}", task.evidence);
        if let Some(result) = &task.result {
            println!("What changed: {}", result.changes);
            println!("Review notes: {}", result.review);
            println!("Open questions: {}", result.questions);
        }
        for commit in &task.commits {
            let source = if commit.automatic {
                "subject"
            } else {
                "manual"
            };
            println!(
                "Commit ({source}): {}  {}",
                commit.hash,
                commit.subject.as_deref().unwrap_or("")
            );
            if let Some(url) = &commit.url {
                println!("  {url}");
            }
        }
        for dep in dependencies {
            println!(
                "Depends on: {}  {}  {}",
                dep.id,
                dep.status.as_str(),
                dep.title
            );
        }
    }
    Ok(())
}

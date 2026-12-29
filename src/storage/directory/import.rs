use super::{
    install::{initial_files, install},
    parse, present, Error, Files,
};
use crate::{
    config::Selection,
    plan::{Plan, Status, StepStatus, Task},
    storage::legacy,
};
use serde_json::json;
use std::{fs, io, path::Path};
use toml_edit::{value, DocumentMut};

fn task_file(task: &Task, group: &str, order: usize, release: bool) -> String {
    let mut doc = DocumentMut::new();
    doc["id"] = value(&task.id);
    doc["title"] = value(&task.title);
    doc["priority"] = value(&task.priority);
    doc["group"] = value(group);
    doc["order"] = value(order as i64);
    if release {
        doc["release"] = value("imported")
    }
    if task.status == Status::Blocked {
        doc["status"] = value("todo");
        doc["blocked"] = value(true);
        doc["blocked_reason"] = value(&task.evidence);
    } else {
        doc["status"] = value(task.status.as_str())
    }
    if !task.depends_on.is_empty() {
        doc["depends_on"] = value(super::edit::array(task.depends_on.clone()))
    }
    if !task.commits.is_empty() {
        doc["commits"] = value(super::edit::array(
            task.commits.iter().map(|c| c.hash.clone()).collect(),
        ))
    }
    let mark = if task.status == Status::Done {
        "x"
    } else {
        " "
    };
    let mut text = format!(
        "+++\n{doc}+++\n\n## Acceptance criteria\n\n- [{mark}] {}\n",
        task.acceptance
    );
    if !task.steps.is_empty() {
        text.push_str("\n## Steps\n\n");
        for s in &task.steps {
            let mark = if s.status == StepStatus::Done {
                "x"
            } else {
                " "
            };
            text.push_str(&format!("- [{mark}] {}\n", s.title));
        }
    }
    if let Some(result) = &task.result {
        text.push_str(&format!(
            "\n## Result\n\n{}\n\n## Review notes\n\n{}\n\n## Open questions\n\n{}\n",
            result.changes, result.review, result.questions
        ));
    }
    if task.evidence != "—" {
        text.push_str(&format!("\n## Verification\n\n{}\n", task.evidence))
    }
    text
}

fn convert(root: &Path, plan: &Plan, preamble: String) -> Result<Files, Error> {
    let mut files = initial_files(root);
    let mut config =
        toml::Table::try_from(&plan.settings).map_err(|e| Error::Invalid(e.to_string()))?;
    let project = config.get_mut("project").unwrap().as_table_mut().unwrap();
    project.remove("roadmap");
    if !preamble.trim().is_empty() {
        project.insert("description".into(), preamble.into());
    }
    config
        .get_mut("release")
        .unwrap()
        .as_table_mut()
        .unwrap()
        .remove("exclude_phases");
    files.insert(
        "config.toml".into(),
        toml::to_string_pretty(&config).map_err(|e| Error::Invalid(e.to_string()))?,
    );
    files.insert(
        "releases/imported.md".into(),
        "+++\nid = \"imported\"\ntitle = \"Imported release\"\nstatus = \"planned\"\n+++\n".into(),
    );
    for (i, p) in plan.phases.iter().enumerate() {
        let mut group = DocumentMut::new();
        group["id"] = value(&p.id);
        group["title"] = value(&p.title);
        group["order"] = value(i as i64);
        group["status"] = value("active");
        files.insert(format!("groups/{}.md", p.id), format!("+++\n{group}+++\n"));
        for (n, t) in p.tasks.iter().enumerate() {
            files.insert(
                format!("tasks/{}.md", t.id),
                task_file(t, &p.id, n, p.release),
            );
        }
    }
    let after = parse::project(root, &files)?;
    compare(plan, &after)?;
    Ok(files)
}

fn compare(before: &Plan, after: &Plan) -> Result<(), Error> {
    if before.phases.len() != after.phases.len()
        || before.settings.project.docs != after.settings.project.docs
        || before.settings.appearance != after.settings.appearance
        || before.settings.release.blocking_priorities != after.settings.release.blocking_priorities
    {
        return Err(Error::Invalid(
            "Project configuration or group count changed during import.".into(),
        ));
    }
    for (a, b) in before.phases.iter().zip(&after.phases) {
        if a.id != b.id || a.title != b.title || a.tasks.len() != b.tasks.len() {
            return Err(Error::Invalid(format!(
                "Phase {} failed import verification",
                a.id
            )));
        }
        for (x, y) in a.tasks.iter().zip(&b.tasks) {
            let d = y.details.as_ref().unwrap();
            let status = if d.blocked { Status::Blocked } else { y.status };
            if x.id != y.id
                || x.title != y.title
                || x.priority != y.priority
                || x.status != status
                || x.depends_on != y.depends_on
                || x.blocker != y.blocker
                || x.available != y.available
                || d.release.is_some() != a.release
                || d.criteria.len() != 1
                || d.criteria[0].title != x.acceptance
                || x.evidence
                    != (if y.evidence.is_empty() {
                        "—"
                    } else {
                        &y.evidence
                    })
                || json!([x.result, x.steps, x.commits]) != json!([y.result, y.steps, y.commits])
            {
                return Err(Error::Invalid(format!(
                    "Task {} failed import verification. Check its Markdown and status.",
                    x.id
                )));
            }
        }
    }
    Ok(())
}

fn config(path: &Path) -> Result<Option<String>, Error> {
    match fs::read_to_string(path) {
        Ok(s) => Ok(Some(s)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
    }
}

pub fn import(
    selection: &Selection,
    source: &Path,
    dry_run: bool,
    json: bool,
) -> Result<(), Error> {
    let root = selection.root();
    if present(root)? {
        return Err(Error::Invalid(format!(
            "{} already contains project data. Import into an empty destination.",
            root.join(".diw").display()
        )));
    }
    let input = Selection {
        config: selection.config.clone(),
        explicit: selection.explicit,
        plan: Some(source.to_owned()),
    };
    let original_config = config(&input.config)?;
    let settings = input.load()?;
    let _writer_lock = if dry_run {
        None
    } else {
        Some(legacy::lock_source(&settings.project.roadmap)?)
    };
    let raw = fs::read_to_string(source)
        .map_err(|e| Error::Invalid(format!("{}: {e}", source.display())))?;
    let (plan, preamble) = legacy::import_plan(&raw, &settings)?;
    let files = convert(root, &plan, preamble)?;
    let blocked: Vec<_> = plan
        .phases
        .iter()
        .flat_map(|p| &p.tasks)
        .filter(|t| t.status == Status::Blocked)
        .map(|t| &t.id)
        .collect();
    let groups: Vec<_> = plan.phases.iter().map(|p| &p.id).collect();
    let tasks = plan.phases.iter().map(|p| p.tasks.len()).sum::<usize>();
    let check = || {
        if fs::read_to_string(source)? != raw || config(&input.config)? != original_config {
            return Err(Error::Conflict);
        }
        Ok(())
    };
    let backup = if dry_run {
        check()?;
        None
    } else {
        install(
            root,
            &files,
            Some((&raw, original_config.as_deref())),
            check,
        )?
    };
    let message="Phases become groups. Included tasks target the imported release. Blocked tasks become manually blocked todo tasks because the previous status is unknown.";
    if json {
        println!(
            "{}",
            json!({"dryRun":dry_run,"source":source,"destination":root.join(".diw"),"groups":groups,"tasks":tasks,"blocked":blocked,"mapping":message,"releaseSummary":plan.summary,"files":files.keys().collect::<Vec<_>>(),"backup":backup})
        );
    } else {
        println!(
            "{} -> {}\n{tasks} tasks, {} groups, {} release blockers\n{message}\nBlocked tasks: {}",
            source.display(),
            root.join(".diw").display(),
            groups.len(),
            plan.summary.blockers,
            blocked
                .iter()
                .map(|id| id.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        );
        for name in files.keys() {
            println!("  {name}")
        }
        if let Some(path) = backup {
            println!("Import complete. Backup: {}", path.display())
        } else {
            println!("Preview complete. No files written.")
        }
    }
    Ok(())
}

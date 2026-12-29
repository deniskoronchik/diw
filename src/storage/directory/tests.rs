use super::*;
use crate::{config::Selection, storage::Store};
use tempfile::tempdir;
fn fixture() -> Files {
    load(Path::new("tests/fixtures/schema1")).unwrap()
}
fn model(files: &Files) -> Result<Plan, Error> {
    parse::project(Path::new("."), files)
}
fn file(id: &str, fields: &str) -> String {
    format!("+++\nid = '{id}'\ntitle = 'Work'\nstatus = 'todo'\n{fields}\n+++\n")
}
fn select(path: &Path) -> Store {
    Store::select(
        Selection {
            plan: None,
            config: path.join("diw.toml"),
            explicit: false,
        },
        false,
    )
    .unwrap()
}

#[test]
fn discovery_checks_schema_before_entities_and_pins_source() {
    let tmp = tempdir().unwrap();
    let dir = tmp.path().join(".diw");
    fs::create_dir(&dir).unwrap();
    fs::write(dir.join("AGENT.md"), "Instructions").unwrap();
    fs::write(dir.join("logo.svg"), "image").unwrap();
    let single = select(tmp.path());
    assert!(!single.directory);
    fs::create_dir(dir.join("tasks")).unwrap();
    assert!(matches!(single.read(), Err(Error::Conflict)));
    let store = select(tmp.path());
    assert!(store.directory);
    assert!(store.read().err().unwrap().to_string().contains("Missing"));
    fs::write(dir.join("tasks/test.md"), "bad data").unwrap();
    fs::write(dir.join("metadata.toml"), "schema_version=444").unwrap();
    assert!(store.read().err().unwrap().to_string().contains("444"));
    fs::write(dir.join(".installing"), "backup").unwrap();
    assert!(store
        .read()
        .err()
        .unwrap()
        .to_string()
        .contains("Interrupted"));
    assert!(read(Path::new("tests/fixtures/future"))
        .err()
        .unwrap()
        .to_string()
        .contains("999"));
    let e = read(Path::new("tests/fixtures/damaged"))
        .err()
        .unwrap()
        .to_string();
    assert!(e.contains("BAD.md") && e.contains("missing"), "{e}");
}

#[test]
fn reads_notebook_without_touching_files() {
    let files = fixture();
    let root = Path::new("tests/fixtures/schema1");
    let times = || {
        files
            .keys()
            .map(|name| {
                root.join(".diw")
                    .join(name)
                    .metadata()
                    .unwrap()
                    .modified()
                    .unwrap()
            })
            .collect::<Vec<_>>()
    };
    let before = times();
    let plan = select(root).read().unwrap();
    assert_eq!(times(), before);
    assert_eq!(load(root).unwrap(), files);
    assert_eq!(plan.summary.total, 3);
    assert_eq!(plan.summary.done, 1);
    assert_eq!(plan.summary.blockers, 1);
    assert_eq!(plan.summary.available, 1);
    assert_eq!(plan.task("NOTE-002").unwrap().steps.len(), 2);
    assert_eq!(plan.queue("alex", |_| true)[0].id, "NOTE-002");
    assert_eq!(plan.queue("other", |_| true)[0].id, "NOTE-003");
}

#[test]
fn reject_invalid_references_and_cycles() {
    for fields in [
        "parent='A'",
        "depends_on=['B']",
        "tags=['missing']",
        "group='missing'",
        "release='missing'",
        "blocked=true",
        "priority='P9'",
        "tags=['markdown','markdown']",
    ] {
        let mut files = fixture();
        files.insert("tasks/A.md".into(), file("A", fields));
        assert!(model(&files).is_err(), "{fields}");
    }
    for id in ["CON", "COM1", "../foo", "a.b", "foo/bar", ""] {
        assert!(!parse::valid_id(id, false))
    }
    let mut files = fixture();
    files.insert("tasks/note-001.md".into(), file("note-001", ""));
    assert!(model(&files).is_err());
    for (a, b) in [
        ("parent='B'", "parent='A'"),
        ("depends_on=['B']", "depends_on=['A']"),
    ] {
        let mut files = fixture();
        files.insert("tasks/A.md".into(), file("A", a));
        files.insert("tasks/B.md".into(), file("B", b));
        assert!(model(&files).is_err());
    }
}

#[test]
fn queue_uses_priority_group_and_actor() {
    let mut files = fixture();
    files.retain(|p, _| !p.contains('/'));
    for (id, order) in [("auth", 2), ("dashboard", 1)] {
        files.insert(
            format!("groups/{id}.md"),
            file(id, &format!("order={order}")).replace("'todo'", "'active'"),
        );
    }
    for (id, opts) in [
        ("DIW-012", "priority='P0'\ngroup='auth'"),
        ("DIW-008", "priority='P1'\ngroup='dashboard'"),
        ("DIW-019", "priority='P1'"),
        ("DIW-023", ""),
    ] {
        files.insert(format!("tasks/{id}.md"), file(id, opts));
    }
    let first = |f: &Files| model(f).unwrap().queue("sam", |_| true)[0].id.clone();
    assert_eq!(first(&files), "DIW-012");
    files.insert(
        "tasks/DIW-012.md".into(),
        file(
            "DIW-012",
            "priority='P0'\nblocked=true\nblocked_reason='Access'",
        ),
    );
    assert_eq!(first(&files), "DIW-008");
    files.insert(
        "tasks/DIW-019.md".into(),
        file("DIW-019", "priority='P1'\nassignee='sam'").replace("'todo'", "'in_progress'"),
    );
    assert_eq!(first(&files), "DIW-019");
}

fn materialize(files: &Files) -> tempfile::TempDir {
    let tmp = tempdir().unwrap();
    for (path, raw) in files {
        let f = tmp.path().join(".diw").join(path);
        fs::create_dir_all(f.parent().unwrap()).unwrap();
        fs::write(f, raw).unwrap();
    }
    tmp
}

#[test]
fn queue_skips_archived_and_waits_for_reopened_or_cancelled_dependencies() {
    let mut files = fixture();
    files.insert(
        "tasks/NOTE-002.md".into(),
        file(
            "NOTE-002",
            "group='export'\ndepends_on=['NOTE-001']\npriority='P0'",
        ),
    );
    for status in ["todo", "cancelled"] {
        files.insert(
            "tasks/NOTE-001.md".into(),
            file("NOTE-001", "assignee='alex'").replace("'todo'", &format!("'{status}'")),
        );
        let p = model(&files).unwrap();
        assert!(
            p.task("NOTE-002")
                .unwrap()
                .details
                .as_ref()
                .unwrap()
                .waiting
        );
        assert_eq!(p.queue("sam", |_| true)[0].id, "NOTE-003");
    }
    let mut files = fixture();

    files.insert(
        "groups/export.md".into(),
        files["groups/export.md"].replace("active", "archived"),
    );
    assert_eq!(
        model(&files).unwrap().queue("alex", |_| true)[0].id,
        "NOTE-003"
    );
}

fn change(p: &Plan, operation: Action) -> Change {
    Change {
        version: p.version.clone(),
        actor: Some("alex".into()),
        operation,
    }
}

#[test]
fn create_saves_initial_sections_together_or_leaves_no_file() {
    let files = fixture();
    let tmp = materialize(&files);
    let root = tmp.path();
    let before = parse::project(root, &files).unwrap();
    let create = |content: serde_json::Value| {
        let operation = serde_json::from_value(serde_json::json!({
            "action": "create", "title": "Check the output",
            "fields": {"group": "export", "depends_on": ["NOTE-001"]},
            "content": content
        }))
        .unwrap();
        update(root, "NOTE-004", change(&before, operation))
    };
    for bad in [
        serde_json::json!({"description": "First line\n## Result\nUnexpected section"}),
        serde_json::json!({"notes": "~~~\nUnclosed"}),
        serde_json::json!({"steps": [{"title": " ", "status": "todo"}]}),
    ] {
        assert!(create(bad).is_err());
        assert_eq!(load(root).unwrap(), files);
    }
    let text = "Check exports.\n\n~~~\n## Steps\n~~~";
    create(serde_json::json!({
        "description": text,
        "criteria": [{"title": "No data loss", "status": "todo"}],
        "steps": [{"title": "Collect input", "status": "done"},
                  {"title": "Compare files", "status": "todo"}],
        "notes": "Use the fixture."
    }))
    .unwrap();
    let plan = select(root).read().unwrap();
    let task = plan.task("NOTE-004").unwrap();
    let d = task.details.as_ref().unwrap();
    assert_eq!(d.description, text);
    assert_eq!(d.criteria[0].title, "No data loss");
    assert_eq!(d.notes, "Use the fixture.");
    assert_eq!(task.steps[0].status.as_str(), "done");
    assert_eq!(task.steps[1].title, "Compare files");
    assert_eq!(task.depends_on, ["NOTE-001"]);
    let mut after = load(root).unwrap();
    after.remove("tasks/NOTE-004.md");
    assert_eq!(after, files);
}

#[test]
fn preserves_unknown_fields_and_fences_and_only_changes_one_file() {
    let mut files = fixture();
    let path = "tasks/NOTE-002.md";
    let raw = files[path].replace("status =", "extra = 12 # custom\nstatus =")
        + "~~~\n## Steps\n- [ ] ignored\n~~~\n";
    files.insert(path.into(), raw.replace('\n', "\r\n"));
    let tmp = materialize(&files);
    let root = tmp.path();
    let before = parse::project(root, &files).unwrap();
    let after = update(
        root,
        "NOTE-002",
        change(
            &before,
            Action::Step {
                number: 2,
                done: true,
                criterion: false,
            },
        ),
    )
    .unwrap();
    assert_eq!(after.task("NOTE-002").unwrap().steps.len(), 2);
    let mut saved = load(root).unwrap();
    let raw = saved.remove(path).unwrap();
    assert!(raw.contains("extra = 12 # custom\r\n"));
    assert!(raw.ends_with("~~~\r\n## Steps\r\n- [ ] ignored\r\n~~~\r\n"));
    assert!(raw.contains("- [x] Fix the exporter"));
    assert!(!raw.replace("\r\n", "").contains('\n'));
    files.remove(path);
    assert_eq!(files, saved);
}

#[test]
fn stale_config_dependency_or_metadata_never_overwrites_task() {
    let files = fixture();
    let root = materialize(&files);
    let path = root.path().join(".diw");
    let plan = parse::project(root.path(), &files).unwrap();
    for key in ["config.toml", "tasks/NOTE-001.md", "metadata.toml"] {
        fs::write(path.join(key), format!("{}\n# external edit", files[key])).unwrap();
        assert!(matches!(
            update(root.path(), "NOTE-003", change(&plan, Action::Start)),
            Err(Error::Conflict)
        ));
        fs::write(path.join(key), &files[key]).unwrap();
        assert_eq!(load(root.path()).unwrap(), files);
    }
}

#[test]
fn only_one_directory_writer_can_claim_a_task() {
    let files = fixture();
    let tmp = materialize(&files);
    let root = tmp.path();
    let plan = parse::project(root, &files).unwrap();
    std::thread::scope(|s| {
        let claim = || update(root, "NOTE-003", change(&plan, Action::Start));
        let a = s.spawn(claim);
        let b = claim();
        let a = a.join().unwrap();
        assert_ne!(a.is_ok(), b.is_ok());
        assert!(matches!(a, Err(Error::Conflict)) || matches!(b, Err(Error::Conflict)));
    });
    assert_eq!(
        read(root)
            .unwrap()
            .task("NOTE-003")
            .unwrap()
            .details
            .as_ref()
            .unwrap()
            .assignee
            .as_deref(),
        Some("alex")
    );
}

#[test]
fn interrupted_install_resumes_only_matching_snapshot_and_preserves_edits() {
    use std::cell::Cell;
    let tmp = tempdir().unwrap();
    let root = tmp.path();
    let files = fixture();
    let pass = Cell::new(0);
    let fail_before_metadata = || {
        pass.set(pass.get() + 1);
        if pass.get() > 1 {
            return Err(Error::Conflict);
        }
        Ok(())
    };
    fs::create_dir(root.join(".diw")).unwrap();
    fs::write(root.join(".diw/AGENT.md"), "original").unwrap();
    let result = install::install(
        root,
        &files,
        Some(("legacy", Some("config"))),
        fail_before_metadata,
    );
    assert!(result.is_err());
    let record = fs::read_to_string(root.join(".diw/.installing")).unwrap();
    let backup = Path::new(record.lines().nth(1).unwrap());
    assert_eq!(backup.parent(), Some(std::env::temp_dir().as_path()));
    assert_eq!(
        fs::read_to_string(backup.join("ROADMAP.md")).unwrap(),
        "legacy"
    );
    assert_eq!(
        fs::read_to_string(backup.join("diw.toml")).unwrap(),
        "config"
    );
    assert!(!root.join(".diw/metadata.toml").exists());
    assert!(read(root).is_err());
    let conflict = root.join(".diw/tasks/NOTE-001.md");
    fs::write(&conflict, "user edit").unwrap();
    assert!(recover(root, backup).is_err());
    assert_eq!(fs::read_to_string(&conflict).unwrap(), "user edit");
    fs::write(&conflict, &files["tasks/NOTE-001.md"]).unwrap();
    recover(root, backup).unwrap();
    assert_eq!(load(root).unwrap(), files);
    assert_eq!(
        fs::read_to_string(root.join(".diw/AGENT.md")).unwrap(),
        "original"
    );
    assert!(!root.join(".diw/.installing").exists());
    fs::remove_dir_all(backup).unwrap();
}

#[test]
fn rejects_future_schema_writes_and_unknown_tags_without_damage() {
    let files = fixture();
    let tmp = materialize(&files);
    let root = tmp.path();
    let dir = root.join(".diw");
    let original = read(root).unwrap();
    fs::write(dir.join("metadata.toml"), "schema_version=2").unwrap();
    assert!(update(root, "NOTE-003", change(&original, Action::Start)).is_err());
    assert_eq!(
        fs::read_to_string(dir.join("metadata.toml")).unwrap(),
        "schema_version=2"
    );
    fs::write(dir.join("metadata.toml"), &files["metadata.toml"]).unwrap();
    fs::write(dir.join("config.toml"), "").unwrap();
    assert!(read(root).err().unwrap().to_string().contains("markdown"));
    assert_eq!(
        fs::read_to_string(dir.join("tasks/NOTE-003.md")).unwrap(),
        files["tasks/NOTE-003.md"]
    );
}

#[test]
fn dashboard_saves_the_entire_task_or_nothing() {
    let path = "tasks/NOTE-002.md";
    let mut files = fixture();
    let text = files[path]
        .replace("- [ ] Two", "Check the sample.\n\n- [ ] Two")
        .replace("- [ ] Fix", "Keep this paragraph.\n\n  - [ ] Fix")
        .replace("## Notes", "~~~\n- [ ] example\n~~~\n\n## Notes");
    files.insert(path.into(), text.replace('\n', "\r\n"));
    let tmp = materialize(&files);
    let root = tmp.path();
    let before = read(root).unwrap();
    let details = before.task("NOTE-002").unwrap().details.as_ref().unwrap();
    assert_eq!(details.criteria_text, "Check the sample.");
    assert!(details.steps_text.contains("Keep this paragraph."));
    assert!(details.steps_text.contains("- [ ] example"));

    let save = |checked: bool, dependency: &str| {
        let operation = serde_json::from_value(serde_json::json!({
            "action": "save",
            "fields": {"priority": "P1", "depends_on": [dependency]},
            "criteria": [checked],
            "steps": [null, {"title":"Fix the exporter.", "status":"done"},
                {"title":"Check both files.", "status":"done"}],
            "transition": {"action":"done", "changes":"Fixed the exporter.",
                "evidence":"Both files passed.", "review":"Check CRLF.", "questions":"None"}
        }))
        .unwrap();
        update(root, "NOTE-002", change(&before, operation))
    };
    assert!(save(false, "NOTE-001").is_err());
    assert!(save(true, "NOTE-003").is_err());
    assert_eq!(load(root).unwrap(), files);

    let after = save(true, "NOTE-001").unwrap();
    let task = after.task("NOTE-002").unwrap();
    assert_eq!(task.status.as_str(), "done");
    assert_eq!(task.priority, "P1");
    assert_eq!(task.progress.as_ref().unwrap().percent, 100);
    assert_eq!(task.result.as_ref().unwrap().review, "Check CRLF.");
    assert_eq!(task.steps.len(), 2);
    let saved = load(root).unwrap();
    assert!(saved[path].contains("Keep this paragraph.\r\n\r\n  - [x] Fix the exporter."));
    assert!(saved[path].contains("~~~\r\n- [ ] example\r\n~~~"));
    assert!(!saved[path].replace("\r\n", "").contains('\n'));
    assert!(matches!(save(true, "NOTE-001"), Err(Error::Conflict)));
    assert_eq!(load(root).unwrap(), saved);
}

#[test]
fn criteria_and_waits_gate_completion_independently() {
    let files = fixture();
    let tmp = materialize(&files);
    let root = tmp.path();
    let before = read(root).unwrap();
    let finish = || Action::Done {
        changes: "Fixed".into(),
        evidence: "Passed".into(),
        review: None,
        questions: None,
    };
    let checked = update(
        root,
        "NOTE-002",
        change(
            &before,
            Action::Step {
                number: 2,
                done: true,
                criterion: false,
            },
        ),
    )
    .unwrap();
    assert!(update(root, "NOTE-002", change(&checked, finish())).is_err());
    let ready = update(
        root,
        "NOTE-002",
        change(
            &checked,
            Action::Step {
                number: 1,
                done: true,
                criterion: true,
            },
        ),
    )
    .unwrap();
    let blocked = update(
        root,
        "NOTE-002",
        change(
            &ready,
            Action::Block {
                reason: "Waiting".into(),
            },
        ),
    )
    .unwrap();
    let reopened = update(root, "NOTE-001", change(&blocked, Action::Reopen)).unwrap();
    let unblocked = update(root, "NOTE-002", change(&reopened, Action::Unblock)).unwrap();
    assert!(update(root, "NOTE-002", change(&unblocked, finish())).is_err());
    assert!(
        unblocked
            .task("NOTE-002")
            .unwrap()
            .details
            .as_ref()
            .unwrap()
            .waiting
    );
}

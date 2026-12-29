use serde_json::Value;
use std::{
    fs,
    path::Path,
    process::{Command, Output},
};
use tempfile::{tempdir, TempDir};

fn run(root: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_diw"))
        .current_dir(root)
        .args(args)
        .env("PATH", "")
        .output()
        .unwrap()
}
fn ok(root: &Path, args: &[&str]) -> String {
    let output = run(root, args);
    assert!(
        output.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}
fn get(root: &Path, args: &[&str]) -> Value {
    let s = ok(root, &[args, &["--json"]].concat());
    serde_json::from_str(&s).unwrap()
}
fn reject(root: &Path, args: &[&str]) {
    let out = run(root, args);
    assert!(
        matches!(out.status.code(), Some(1 | 2)),
        "{args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(!out.stderr.is_empty());
}
fn new_project() -> TempDir {
    let tmp = tempdir().unwrap();
    ok(tmp.path(), &["init", "--format", "directory"]);
    tmp
}

#[test]
fn version_matches_the_build_and_new_project_metadata() {
    let tmp = tempdir().unwrap();
    let root = tmp.path();
    let version = env!("DIW_VERSION");
    for flag in ["--version", "-V"] {
        assert_eq!(ok(root, &[flag]).trim(), format!("diw {version}"));
    }
    assert_eq!(fs::read_dir(root).unwrap().count(), 0);
    ok(root, &["init", "--format", "directory"]);
    let metadata = fs::read_to_string(root.join(".diw/metadata.toml")).unwrap();
    let fields = toml::from_str::<toml::Table>(&metadata).unwrap();
    assert_eq!(fields["created_with"].as_str(), Some(version));
    assert_eq!(fields["schema_version"].as_integer(), Some(1));
}

#[test]
fn bare_invocation_prints_help_without_a_project() {
    let tmp = tempdir().unwrap();
    let root = tmp.path();
    assert_eq!(ok(root, &[]), ok(root, &["help"]));
    assert_eq!(fs::read_dir(root).unwrap().count(), 0);
}

#[test]
fn customization_help_and_init_point_to_the_right_settings() {
    let tmp = tempdir().unwrap();
    let root = tmp.path();
    for args in [
        &["help"][..],
        &["help", "serve"],
        &["agent"],
        &["customize"],
    ] {
        assert!(ok(root, args).contains("docs = \"docs\""));
    }
    assert_eq!(
        ok(root, &["customize"]),
        include_str!("../docs/customize.md")
    );
    assert_eq!(fs::read_dir(root).unwrap().count(), 0);
    let hints = ok(root, &["init", "--format", "directory"]);
    assert!(hints.contains(".diw/config.toml"));
    assert!(hints.contains("diw customize"));
    let hints = ok(root, &["init", "--config", "my-tools.toml"]);
    assert!(hints.contains("my-tools.toml"));
    assert!(hints.contains("diw customize"));
}

#[test]
fn agent_guide_is_available_before_init_and_matches_optional_install() {
    let tmp = tempdir().unwrap();
    let root = tmp.path();
    let guide = ok(root, &["agent"]);
    assert_eq!(guide, include_str!("../docs/agent.md"));
    assert_eq!(fs::read_dir(root).unwrap().count(), 0);

    let hints = ok(root, &["init", "--format", "directory"]);
    assert!(hints.contains("diw create"));
    assert!(hints.contains("Run diw agent"));
    assert_eq!(hints.contains("diw serve"), cfg!(feature = "dashboard"));
    assert!(!root.join(".diw/AGENT.md").exists());
    let hints = ok(root, &["init", "--agent", "generic"]);
    assert!(hints.contains("Read .diw/AGENT.md"));
    assert_eq!(
        fs::read_to_string(root.join(".diw/AGENT.md")).unwrap(),
        guide
    );
    assert_eq!(get(root, &["check"])["counts"]["tasks"], 0);
}

fn failed_check(root: &Path) -> Vec<Value> {
    let result = run(root, &["check", "--json"]);
    assert_eq!(result.status.code(), Some(1));
    let report: Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(report["valid"], false);
    assert!(report["counts"].is_null());
    report["errors"].as_array().unwrap().clone()
}

#[test]
fn check_is_read_only_and_respects_the_selected_format() {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/schema1");
    let tmp = new_project();
    let root = tmp.path();
    let dir = root.join(".diw");
    fs::create_dir(dir.join("templates")).unwrap();
    fs::write(
        dir.join("templates/bug.md"),
        "+++\ntype='bug'\n+++\n## Steps\n",
    )
    .unwrap();
    fs::create_dir(dir.join(".cache")).unwrap();
    fs::write(dir.join(".cache/old"), [255]).unwrap();
    fs::write(dir.join(".write.lock"), "busy").unwrap();
    let snapshot = || {
        let mut files = std::collections::BTreeMap::new();
        let mut dirs = vec![dir.clone()];
        while let Some(dir) = dirs.pop() {
            for entry in fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    dirs.push(path);
                } else {
                    let modified = path.metadata().unwrap().modified().unwrap();
                    files.insert(path.clone(), (modified, fs::read(path).unwrap()));
                }
            }
        }
        files
    };
    let before = snapshot();
    let local = get(root, &["check"]);
    assert_eq!(local["valid"], true);
    assert_eq!(local["counts"]["templates"], 1);
    assert_eq!(local["counts"]["tasks"], 0);
    let report = get(root, &["check", "--project", fixture.to_str().unwrap()]);
    assert_eq!(report["format"], "directory");
    assert_eq!(
        report["counts"],
        serde_json::json!({"groups":1,"releases":1,"tags":3,"tasks":3,"templates":0})
    );
    assert_eq!(report["errors"], serde_json::json!([]));
    assert_eq!(snapshot(), before);
    fs::write(
        root.join("ROADMAP.md"),
        include_str!("../examples/starter.md"),
    )
    .unwrap();
    fs::write(dir.join("tasks"), "not a directory").unwrap();
    assert_eq!(failed_check(root)[0]["path"], ".diw/tasks");
    let single = get(root, &["--plan", "ROADMAP.md", "check"]);
    assert_eq!(single["format"], "single-file");
    assert_eq!(single["counts"]["tasks"], 2);
}

#[test]
fn check_collects_independent_errors_and_checks_links_in_both_graphs() {
    let tmp = new_project();
    let root = tmp.path();
    let dir = root.join(".diw");
    for collection in ["groups", "releases", "tasks", "templates"] {
        fs::create_dir_all(dir.join(collection)).unwrap();
    }
    let task = |id: &str, fields: &str| {
        fs::write(
            dir.join(format!("tasks/{id}.md")),
            format!("+++\nid='{id}'\ntitle='Title'\nstatus='todo'\n{fields}\n+++\n"),
        )
        .unwrap();
    };
    task(
        "A",
        "depends_on=['B','absent']\nparent='B'\ntags=['unknown']\ngroup='ghost'\nrelease='gone'",
    );
    task("B", "depends_on=['A']\nparent='A'");
    task("C", "priority='P9'");
    task("D", "parent='missing'");
    task("E", "\"schema_version\"=1");
    fs::write(dir.join("tasks/F.md"), [255]).unwrap();
    fs::write(dir.join("tasks/note.txt"), "oops").unwrap();
    fs::write(dir.join("groups/g.md"), "+++\nid='g'\n").unwrap();
    fs::write(
        dir.join("releases/v.md"),
        "+++\nid='v'\ntitle='V'\nstatus='released'\n+++",
    )
    .unwrap();
    fs::write(dir.join("templates/T.md"), "+++\nx =\n+++").unwrap();
    fs::write(dir.join("AGENT.md"), [255]).unwrap();
    fs::write(
        dir.join("config.toml"),
        "[appearance]\nlogo='.diw/missing.svg'",
    )
    .unwrap();
    fs::write(
        dir.join("metadata.toml"),
        "schema_version=1\ncreated_at=2027-01-01",
    )
    .unwrap();
    let errors = failed_check(root);
    assert_eq!(errors, failed_check(root));
    let paths: Vec<_> = errors.iter().map(|e| e["path"].as_str().unwrap()).collect();
    assert!(paths.is_sorted());
    for (path, reason) in [
        ("metadata.toml", "created_at"),
        ("config.toml", "appearance.logo"),
        ("AGENT.md", ""),
        ("templates/T.md", ""),
        ("groups/g.md", "closing"),
        ("releases/v.md", "released"),
        ("tasks/note.txt", ".md"),
        ("tasks/F.md", ""),
        ("tasks/A.md", "absent"),
        ("tasks/A.md", "ghost"),
        ("tasks/A.md", "gone"),
        ("tasks/A.md", "unknown"),
        ("tasks/B.md", "Circular depends_on"),
        ("tasks/B.md", "Circular parent"),
        ("tasks/C.md", "P9"),
        ("tasks/D.md", "missing"),
        ("tasks/E.md", "schema_version"),
    ] {
        assert!(
            errors.iter().any(|e| e["path"] == format!(".diw/{path}")
                && e["message"].as_str().unwrap().contains(reason)),
            "{path} {reason}: {errors:?}"
        );
    }
    let human = run(root, &["check"]);
    assert_eq!(human.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&human.stderr).contains(".diw/tasks/C.md"));
    assert_eq!(fs::read(dir.join("tasks/F.md")).unwrap(), [255]);
}

#[test]
fn check_stops_at_schema_and_installation_boundaries() {
    let tmp = new_project();
    let dir = tmp.path().join(".diw");
    fs::write(dir.join("config.toml"), "[broken").unwrap();
    for value in ["schema_version=999", "schema_version='1'", "invalid"] {
        fs::write(dir.join("metadata.toml"), value).unwrap();
        let errors = failed_check(tmp.path());
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0]["path"], ".diw/metadata.toml");
    }
    fs::remove_file(dir.join("metadata.toml")).unwrap();
    assert_eq!(failed_check(tmp.path())[0]["path"], ".diw/metadata.toml");
    fs::write(dir.join(".installing"), "pending").unwrap();
    assert_eq!(failed_check(tmp.path())[0]["path"], ".diw/.installing");
}

#[test]
fn init_selects_one_format_without_overwriting_data() {
    let tmp = tempdir().unwrap();
    let r = tmp.path();
    ok(r, &["init", "--agent", "generic"]);
    let old = fs::read(r.join("ROADMAP.md")).unwrap();
    let instructions = fs::read(r.join(".diw/AGENT.md")).unwrap();
    fs::write(r.join(".diw/logo.svg"), "original").unwrap();
    assert_eq!(get(r, &["summary"])["summary"]["total"], 2);
    ok(r, &["init", "--format", "directory"]);
    let meta = fs::read(r.join(".diw/metadata.toml")).unwrap();
    ok(r, &["create", "T-1", "Test"]);
    ok(r, &["init"]);
    ok(r, &["init", "--format", "directory"]);
    assert_eq!(get(r, &["summary"])["summary"]["total"], 1);
    assert_eq!(
        get(r, &["--project", ".", "summary"])["directory"]["schemaVersion"],
        1
    );
    assert_eq!(
        get(r, &["--plan", "ROADMAP.md", "summary"])["summary"]["total"],
        2
    );
    assert_eq!(
        get(r, &["--config", "diw.toml", "summary"])["summary"]["total"],
        2
    );
    reject(r, &["--project", ".", "--plan", "ROADMAP.md", "summary"]);
    assert_eq!(fs::read(r.join("ROADMAP.md")).unwrap(), old);
    assert_eq!(fs::read(r.join(".diw/metadata.toml")).unwrap(), meta);
    assert_eq!(fs::read(r.join(".diw/AGENT.md")).unwrap(), instructions);
    assert_eq!(
        fs::read_to_string(r.join(".diw/logo.svg")).unwrap(),
        "original"
    );
}

#[test]
fn task_lifecycle_validates_claims_reviews_and_filters() {
    let tmp = new_project();
    let r = tmp.path();
    fs::write(
        r.join(".diw/config.toml"),
        "[tags.api]\nname='API'\n[tags.test]\nname='Test'",
    )
    .unwrap();
    let id = "T-1";
    ok(
        r,
        &[
            "create",
            id,
            "Test endpoint",
            "--tag",
            "api",
            "--tag",
            "test",
            "--priority",
            "P3",
        ],
    );
    reject(r, &["create", id, "Duplicate"]);
    let bad_tag = run(r, &["edit", id, "--tag", "unknown"]);
    assert_eq!(bad_tag.status.code(), Some(1));
    let error = String::from_utf8_lossy(&bad_tag.stderr);
    assert!(
        error.contains("T-1.md") && error.contains("unknown"),
        "{error}"
    );
    ok(
        r,
        &[
            "create",
            "T-2",
            "Write docs",
            "--tag",
            "api",
            "--depends-on",
            id,
        ],
    );
    assert_eq!(
        get(
            r,
            &["list", "--tag", "api", "--tag", "test", "--search", "endpoint"]
        )["tasks"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    reject(r, &["start", "T-2", "--actor", "sam"]);
    reject(r, &["start", id]);
    let first = get(r, &["next", "--actor", "sam"]);
    assert_eq!(first["task"]["id"], id);
    ok(
        r,
        &[
            "start",
            id,
            "--actor",
            "sam",
            "--if-version",
            first["version"].as_str().unwrap(),
        ],
    );
    reject(r, &["start", id, "--actor", "lee"]);
    assert!(get(r, &["next", "--actor", "lee"])["task"].is_null());
    ok(r, &["add-step", id, "Check endpoint"]);
    ok(r, &["block", id, "Missing credentials"]);
    assert_eq!(get(r, &["unblock", id])["task"]["status"], "in_progress");
    ok(r, &["review", id, "Checked", "--changes", "Tested"]);
    reject(r, &["accept", id]);
    ok(r, &["return", id, "Check status"]);
    ok(r, &["step", id, "1", "done"]);
    ok(r, &["review", id, "Passed", "--changes", "Fixed"]);
    let done = get(r, &["accept", id]);
    assert_eq!(done["task"]["status"], "done");
    assert!(done["task"]["result"]["review"]
        .as_str()
        .unwrap()
        .contains("Check status"));
    ok(r, &["start", "T-2", "--actor", "lee"]);
    ok(
        r,
        &[
            "done",
            "T-2",
            "Passed",
            "--changes",
            "Done",
            "--questions",
            "None",
            "--review",
            "None",
        ],
    );
    let reopened = get(r, &["reopen", id]);
    assert_eq!(reopened["task"]["evidence"], done["task"]["evidence"]);
    ok(r, &["cancel", id, "No longer needed"]);
    assert_eq!(get(r, &["reopen", id])["task"]["status"], "todo");
}

#[test]
fn import_preview_and_publication_keep_legacy_source() {
    let tmp = tempdir().unwrap();
    let root = tmp.path();
    let src = include_str!("../examples/ROADMAP.md");
    fs::write(root.join("ROADMAP.md"), src).unwrap();
    fs::write(
        root.join("diw.toml"),
        "[project]\ndocs='guides'\n[release]\nexclude_phases=['Backlog']",
    )
    .unwrap();
    let old = get(root, &["summary"]);
    assert_eq!(old["project"]["docs"], "guides");
    let report = get(root, &["import", "ROADMAP.md", "--dry-run"]);
    assert_eq!(report["releaseSummary"], old["summary"]);
    assert_eq!(report["blocked"][0], "DOC-002");
    assert!(!root.join(".diw").exists());
    let saved = get(root, &["import", "ROADMAP.md"]);
    assert_eq!(get(root, &["summary"])["project"]["docs"], "guides");
    let backup = Path::new(saved["backup"].as_str().unwrap());
    assert_eq!(fs::read_to_string(backup.join("ROADMAP.md")).unwrap(), src);
    let list = get(root, &["list", "--release", "imported"]);
    assert_eq!(list["tasks"].as_array().unwrap().len(), 5);
    assert_eq!(
        get(root, &["show", "DOC-002"])["task"]["details"]["blocked"],
        true
    );
    assert_eq!(get(root, &["--plan", "ROADMAP.md", "summary"]), old);
    assert_eq!(fs::read_to_string(root.join("ROADMAP.md")).unwrap(), src);
    reject(root, &["import", "ROADMAP.md"]);
    assert!(backup
        .file_name()
        .unwrap()
        .to_string_lossy()
        .starts_with("diw-recovery-"));
    assert_eq!(backup.parent(), Some(std::env::temp_dir().as_path()));
    fs::remove_dir_all(backup).unwrap();
}

#[test]
fn import_legacy_preserves_manual_links_order_history_and_steps() {
    let tmp = tempdir().unwrap();
    let root = tmp.path();
    let source=include_str!("fixtures/legacy.md").replace("\r\n","\n").replace("- What changed: Added the project wizard.\n- Review notes: Check the empty state.\n- Open questions: None\n","").replace('\n',"\r\n");
    fs::write(root.join("archive.md"), &source).unwrap();
    let saved = get(root, &["import", "archive.md"]);
    let old = get(root, &["--plan", "archive.md", "show", "OLD-001"]);
    let imported = get(root, &["show", "OLD-001"]);
    for key in [
        "commits",
        "evidence",
        "steps",
        "result",
        "dependsOn",
        "status",
    ] {
        assert_eq!(old["task"][key], imported["task"][key], "{key}");
    }
    assert_eq!(get(root, &["list"])["tasks"][1]["id"], "OLD-002");
    let backup = Path::new(saved["backup"].as_str().unwrap());
    assert_eq!(backup.parent(), Some(std::env::temp_dir().as_path()));
    fs::remove_dir_all(backup).unwrap();
}

#[test]
fn unsafe_import_never_publishes_anything() {
    for suffix in ["\nUnexpected note\n","\n## Group — Extras\n### CON — Reserved\n- Status: todo\n- Priority: P0\n- Depends on: none\n- Acceptance: Test\n- Evidence: —"]{
        let tmp=tempdir().unwrap();let r=tmp.path();
        let data=format!("{}{suffix}",include_str!("../examples/starter.md"));
        fs::write(r.join("source.md"),&data).unwrap();
        reject(r,&["import","source.md","--dry-run"]);
        reject(r,&["import","source.md"]);
        assert_eq!(fs::read_to_string(r.join("source.md")).unwrap(),data);
        assert!(!r.join(".diw").exists());
    }
}

#[test]
fn directory_discovers_git_history_from_root() {
    let tmp = new_project();
    let r = tmp.path();
    ok(r, &["create", "GIT-42", "First task"]);
    let git = |args: &[&str]| {
        let result = Command::new("git")
            .current_dir(r)
            .args([
                "-c",
                "user.name=diw Test",
                "-c",
                "user.email=diw@example.invalid",
                "-c",
                "commit.gpgsign=false",
            ])
            .args(args)
            .output()
            .unwrap();
        assert!(result.status.success());
    };
    git(&["init", "-q"]);
    git(&["commit", "--allow-empty", "-m", "Fix task (GIT-42)"]);
    let output = Command::new(env!("CARGO_BIN_EXE_diw"))
        .current_dir(r)
        .args(["show", "GIT-42", "--json"])
        .output()
        .unwrap();
    let data: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(data["task"]["commits"][0]["automatic"], true);
    assert!(!fs::read_to_string(r.join(".diw/tasks/GIT-42.md"))
        .unwrap()
        .contains("commits"));
}

#[test]
fn import_respects_pending_legacy_writes_and_dry_run_never_claims_lock() {
    let tmp = tempdir().unwrap();
    let r = tmp.path();
    let source = include_str!("../examples/starter.md");
    fs::write(r.join("ROADMAP.md"), source).unwrap();
    let lock = r.join(".ROADMAP.md.lock");
    fs::write(&lock, "pending edit").unwrap();
    ok(r, &["import", "ROADMAP.md", "--dry-run"]);
    reject(r, &["import", "ROADMAP.md"]);
    assert!(!r.join(".diw").exists());
    assert_eq!(fs::read_to_string(lock).unwrap(), "pending edit");
    assert_eq!(fs::read_to_string(r.join("ROADMAP.md")).unwrap(), source);
}

#[test]
fn directory_minimal_edits_and_mixed_schemas() {
    let tmp = new_project();
    let r = tmp.path();
    ok(r, &["create", "T-1", "Test"]);
    let path = r.join(".diw/tasks/T-1.md");
    let source = fs::read_to_string(&path).unwrap();
    let stale = get(r, &["--project", ".", "summary"]);
    let version = stale["version"].as_str().unwrap();
    ok(
        r,
        &["edit", "T-1", "--priority", "P3", "--if-version", version],
    );
    reject(
        r,
        &["edit", "T-1", "--priority", "P0", "--if-version", version],
    );
    assert_eq!(
        get(r, &["list", "--priority", "P3"])["tasks"][0]["id"],
        "T-1"
    );
    let mixed = source.replacen("+++\n", "+++\nschema_version = 999\n", 1);
    fs::write(&path, &mixed).unwrap();
    reject(r, &["start", "T-1", "--actor", "sam"]);
    assert_eq!(fs::read_to_string(&path).unwrap(), mixed);
}

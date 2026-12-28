use serde_json::Value;
use std::fs;
use std::process::{Command, Output};
use tempfile::TempDir;

#[test]
fn legacy_contract_keeps_custom_crlf_project_and_opaque_version() {
    let f = Fixture::new();
    let root = f.root.path();
    let custom = root.join("custom");
    fs::create_dir(&custom).unwrap();
    let path = custom.join("board.md");
    let source = include_str!("fixtures/legacy.md").replace("\r\n","\n")
        .replace("- What changed: Added the project wizard.\n- Review notes: Check the empty state.\n- Open questions: None\n","")
        .replace('\n',"\r\n");
    fs::write(&path, &source).unwrap();
    let config = "[project]\nname='Frozen'\nroadmap='board.md'\n[release]\nexclude_phases=['12','Backlog']\n[appearance]\nlogo='logo.svg'";
    fs::write(custom.join("settings.toml"), config).unwrap();
    for _ in 0..2 {
        assert!(Command::new(env!("CARGO_BIN_EXE_diw"))
            .current_dir(root)
            .args(["init", "--config", "custom/settings.toml"])
            .output()
            .unwrap()
            .status
            .success());
    }
    let args = ["--config", "custom/settings.toml"];
    let read = |tail: &[&str]| f.read(&[args.as_slice(), tail].concat());
    let summary = read(&["summary"]);
    assert_eq!(
        summary["summary"],
        serde_json::json!({"total":2,"done":1,"todo":1,"blocked":0,"blockers":1,"inProgress":0,"available":1})
    );
    let version = summary["version"].as_str().unwrap();
    assert!(!version.is_empty());
    let list = read(&["list", "--ready"]);
    assert_eq!(
        list,
        serde_json::json!({"version":version,"tasks":[{
            "id":"OLD-002","phase":"11","title":"Publish the project","available":true,
            "priority":"P0","release":true,"blocker":true,"commits":[],"dependsOn":["OLD-001"],
            "status":"todo","progress":{"done":1,"total":2,"percent":50}
        }]})
    );
    let show = read(&["show", "OLD-002"]);
    assert_eq!(show["version"], version);
    assert!(show["dependencies"][0]["result"].is_null());
    assert_eq!(
        show["dependencies"][0]["commits"][0]["hash"],
        "a".repeat(40)
    );
    assert_eq!(
        read(&["--plan", "ROADMAP.md", "show", "TEST-001"])["task"]["id"],
        "TEST-001"
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), source);
    let changed = read(&["start", "OLD-002", "--if-version", version]);
    assert_ne!(changed["version"], version);
    f.reject(&[
        "--config",
        "custom/settings.toml",
        "reopen",
        "OLD-002",
        "--if-version",
        version,
    ]);
    assert_eq!(
        fs::read_to_string(path).unwrap(),
        source.replacen("Status: todo", "Status: in_progress", 1)
    );
    assert_eq!(
        fs::read_to_string(custom.join("settings.toml")).unwrap(),
        config
    );
}

struct Fixture {
    root: TempDir,
}

impl Fixture {
    fn git(&self, args: &[&str]) -> String {
        let output = Command::new("git")
            .current_dir(self.root.path())
            .args([
                "-c",
                "user.name=Tracker Test",
                "-c",
                "user.email=tracker@example.invalid",
                "-c",
                "commit.gpgsign=false",
            ])
            .args(args)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).unwrap().trim().to_owned()
    }

    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        fs::write(
            root.path().join("ROADMAP.md"),
            "# Test

## 00 — Release

### TEST-001 — First

- Status: todo
- Priority: P0
- Depends on: none
- Acceptance: Test it.
- Evidence: —

### TEST-002 — Second

- Status: todo
- Priority: P1
- Depends on: TEST-001
- Acceptance: Test it.
- Evidence: —

## 12 — Follow-up

### TEST-003 — Later

- Status: todo
- Priority: P1
- Depends on: none
- Acceptance: Review.
- Evidence: —
",
        )
        .unwrap();
        Self { root }
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_diw"));
        command
            .current_dir(self.root.path())
            .arg("cli")
            .args(args)
            .arg("--json");
        command
    }

    fn read(&self, args: &[&str]) -> Value {
        let result = self.command(args).output().unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        serde_json::from_slice(&result.stdout).unwrap()
    }

    fn reject(&self, args: &[&str]) {
        let Output {
            status,
            stdout,
            stderr,
        } = self.command(args).output().unwrap();
        assert!(!status.success());
        assert!(stdout.is_empty());
        assert!(!stderr.is_empty());
    }

    fn complete(&self, evidence: &str) -> Value {
        self.read(&[
            "done",
            "TEST-001",
            evidence,
            "--changes",
            "Restored retries.",
            "--review",
            "Check duplicate requests.",
            "--questions",
            "None",
        ])
    }
}

#[test]
fn links_multiple_commits_and_preserves_task_progress() {
    let f = Fixture::new();
    f.git(&["init", "-q"]);
    f.git(&[
        "remote",
        "add",
        "origin",
        "git@bitbucket.org:test-space/test-project.git",
    ]);
    f.git(&["commit", "--allow-empty", "-m", "First change"]);
    let first = f.git(&["rev-parse", "HEAD"]);
    f.git(&["commit", "--allow-empty", "-m", "Second change"]);
    let second = f.git(&["rev-parse", "HEAD"]);
    let before = f.complete("Checks passed");
    let linked = f.read(&["link", "TEST-001", &first[..8], &second, &first]);
    let commits = linked["task"]["commits"].as_array().unwrap();
    assert_eq!(commits.len(), 2);
    assert_eq!(commits[0]["hash"], first);
    assert_eq!(commits[0]["subject"], "First change");
    assert_eq!(
        commits[0]["url"],
        format!("https://bitbucket.org/test-space/test-project/commits/{first}")
    );
    assert_eq!(linked["task"]["status"], "done");
    assert_eq!(linked["task"]["evidence"], "Checks passed");
    f.reject(&[
        "unlink",
        "TEST-001",
        &first,
        "--if-version",
        before["version"].as_str().unwrap(),
    ]);
    f.reject(&["link", "TEST-001", "123"]);
    f.reject(&[
        "link",
        "TEST-001",
        "0000000000000000000000000000000000000000",
    ]);
    assert_eq!(f.read(&["show", "TEST-001"]), linked);
    let reopened = f.read(&["reopen", "TEST-001"]);
    assert_eq!(reopened["task"]["commits"], linked["task"]["commits"]);
    let found = f.read(&["list", "--search", &second[..7]]);
    assert_eq!(found["tasks"][0]["id"], "TEST-001");
    let removed = f.read(&["unlink", "TEST-001", &second[..7]]);
    assert_eq!(removed["task"]["commits"].as_array().unwrap().len(), 1);
    let empty = f.read(&["unlink", "TEST-001", &first]);
    assert_eq!(empty["task"]["commits"], serde_json::json!([]));
    assert_eq!(empty["task"]["result"], before["task"]["result"]);
    assert!(!fs::read_to_string(f.root.path().join("ROADMAP.md"))
        .unwrap()
        .contains("- Commits:"));
}

#[test]
fn git_subjects_link_exact_ids_without_a_second_roadmap_edit() {
    let f = Fixture::new();
    f.git(&["init", "-q"]);
    let before = f.read(&["summary"]);
    f.git(&["commit", "--allow-empty", "-m", "Fix (TEST-001) [TEST-002]"]);
    f.git(&[
        "commit",
        "--allow-empty",
        "-m",
        "Verify (TEST-001) (TEST-001) (TEST-0030)",
    ]);
    let hash = f.git(&["rev-parse", "HEAD"]);
    let result = f.read(&["show", "TEST-001"]);
    let commits = result["task"]["commits"].as_array().unwrap();
    assert_eq!(commits.len(), 2);
    assert_eq!(commits[0]["hash"], hash);
    assert_eq!(commits[0]["automatic"], true);
    assert!(commits[0]["url"].is_null());
    assert_eq!(
        f.read(&["show", "TEST-002"])["task"]["commits"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        f.read(&["show", "TEST-003"])["task"]["commits"],
        serde_json::json!([])
    );
    f.reject(&["unlink", "TEST-001", &hash]);
    assert_eq!(f.read(&["link", "TEST-001", &hash]), result);
    assert_eq!(f.read(&["summary"]), before);
}

#[test]
fn filters_and_inspects_without_ui_or_server() {
    let f = Fixture::new();
    assert_eq!(f.read(&[])["summary"]["total"], 3);
    let list = f.read(&["list", "--ready", "--priority", "P0", "--search", "FIRST"]);
    assert_eq!(list["tasks"].as_array().unwrap().len(), 1);
    assert_eq!(list["tasks"][0]["id"], "TEST-001");
    assert_eq!(
        f.read(&["list", "--all"])["tasks"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
    assert_eq!(
        f.read(&["list", "--phase", "12", "--status", "todo"])["tasks"][0]["id"],
        "TEST-003"
    );
    let detail = f.read(&["show", "TEST-002"]);
    assert_eq!(detail["dependencies"][0]["status"], "todo");
    assert_eq!(detail["task"]["acceptance"], "Test it.");
}

#[test]
fn transitions_preserve_evidence_and_reject_invalid_or_stale_edits() {
    let f = Fixture::new();
    let initial = f.read(&["summary"]);
    let version = initial["version"].as_str().unwrap();
    f.reject(&["start", "TEST-002"]);
    f.reject(&["show", "UNKNOWN"]);
    f.reject(&[
        "done",
        "TEST-001",
        " ",
        "--changes",
        "Fixed",
        "--review",
        "None",
        "--questions",
        "None",
    ]);
    f.reject(&["block", "TEST-001", "multiple\nlines"]);
    f.reject(&["list", "--phase", "99"]);
    assert_eq!(f.read(&[]), initial);
    f.read(&["start", "TEST-001", "--if-version", version]);
    f.reject(&["start", "TEST-001"]);
    f.reject(&["block", "TEST-001", "Old", "--if-version", version]);
    f.read(&["block", "TEST-001", "Waiting"]);
    f.read(&["start", "TEST-001"]);
    let done = f.complete("Tests passed");
    assert_eq!(done["task"]["evidence"], "Waiting | Tests passed");
    assert_eq!(f.read(&["list", "--ready"])["tasks"][0]["id"], "TEST-002");
    let reopened = f.read(&["reopen", "TEST-001"]);
    assert_eq!(reopened["task"]["status"], "todo");
    assert_eq!(reopened["task"]["evidence"], done["task"]["evidence"]);
    assert_eq!(reopened["task"]["result"], done["task"]["result"]);
}

#[test]
fn completion_requires_a_current_result_and_keeps_verification_history() {
    let f = Fixture::new();
    let initial = f.read(&["show", "TEST-001"]);
    f.reject(&["done", "TEST-001", "Passed"]);
    for bad in [" ", "—", "Invalid\n- Status: done"] {
        f.reject(&[
            "done",
            "TEST-001",
            "Passed",
            "--changes",
            bad,
            "--review",
            "None",
            "--questions",
            "None",
        ]);
    }
    assert_eq!(f.read(&["show", "TEST-001"]), initial);
    let done = f.complete("Passed");
    assert_eq!(done["task"]["result"]["changes"], "Restored retries.");
    assert_eq!(
        done["task"]["result"]["review"],
        "Check duplicate requests."
    );
    assert_eq!(done["task"]["result"]["questions"], "None");
    f.read(&["reopen", "TEST-001"]);
    f.read(&[
        "done",
        "TEST-001",
        "Retested",
        "--changes",
        "Capped retries.",
        "--review",
        "None",
        "--questions",
        "What timeout should we use?",
    ]);
    let updated = f.read(&["show", "TEST-001"]);
    assert_eq!(updated["task"]["result"]["changes"], "Capped retries.");
    assert_eq!(updated["task"]["evidence"], "Passed | Retested");
    let source = fs::read_to_string(f.root.path().join("ROADMAP.md")).unwrap();
    assert_eq!(source.matches("- What changed:").count(), 1);
    assert!(!source.contains("Restored retries."));
}

#[test]
fn steps_track_progress_without_closing_the_parent_or_counting_as_tasks() {
    let f = Fixture::new();
    let original = f.read(&["show", "TEST-001"]);
    assert!(original["task"]["progress"].is_null());
    let planned = f.read(&[
        "add-step",
        "TEST-001",
        "Check traffic",
        "Review tree scale",
        "Test parallax",
    ]);
    assert_eq!(planned["task"]["steps"][0]["status"], "todo");
    assert_eq!(planned["task"]["progress"]["percent"], 0);
    f.reject(&[
        "step",
        "TEST-001",
        "1",
        "done",
        "--if-version",
        original["version"].as_str().unwrap(),
    ]);
    f.reject(&["step", "TEST-001", "0", "done"]);
    f.reject(&["step", "TEST-001", "4", "done"]);
    f.reject(&["step", "TEST-001", "2", "unknown"]);
    f.reject(&["add-step", "TEST-001", " "]);
    f.reject(&["add-step", "TEST-001", "Line\n- Step: done — Extra"]);
    assert_eq!(f.read(&["show", "TEST-001"]), planned);
    f.read(&["start", "TEST-001"]);
    let summary = f.read(&["summary"])["summary"].clone();
    f.reject(&["step", "TEST-001", "2", "blocked"]);
    f.reject(&["step", "TEST-001", "3", "in_progress"]);
    let partial = f.read(&["step", "TEST-001", "1", "done"]);
    let progress = serde_json::json!({"done":1, "total":3, "percent":33});
    assert_eq!(partial["task"]["progress"], progress);
    assert_eq!(
        f.read(&["list", "--search", "TREE SCALE"])["tasks"][0]["progress"],
        progress
    );
    f.reject(&[
        "done",
        "TEST-001",
        "Verified",
        "--changes",
        "Reviewed",
        "--review",
        "None",
        "--questions",
        "None",
    ]);
    assert_eq!(f.read(&["show", "TEST-001"]), partial);
    f.read(&["step", "TEST-001", "2", "done"]);
    let ready = f.read(&["step", "TEST-001", "3", "done"]);
    assert_eq!(ready["task"]["progress"]["percent"], 100);
    assert_eq!(ready["task"]["status"], "in_progress");
    assert_eq!(f.read(&["summary"])["summary"], summary);
    let done = f.complete("Verified");
    assert_eq!(done["task"]["steps"], ready["task"]["steps"]);
    f.reject(&["step", "TEST-001", "1", "todo"]);
    f.read(&["reopen", "TEST-001"]);
    let revised = f.read(&["step", "TEST-001", "1", "todo"]);
    assert_eq!(revised["task"]["progress"]["done"], 2);
    assert_eq!(revised["task"]["result"], done["task"]["result"]);
    assert_eq!(revised["task"]["evidence"], "Verified");
}

#[test]
fn concurrent_agents_cannot_both_claim_one_task() {
    let f = Fixture::new();
    let args = ["start", "TEST-001"];
    let mut a = f
        .command(&args)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let b = f.command(&args).output().unwrap();
    assert_ne!(a.wait().unwrap().success(), b.status.success());
    assert_eq!(f.read(&[])["summary"]["inProgress"], 1);
    assert!(!f.root.path().join(".ROADMAP.md.lock").exists());
}

#[test]
fn example_works_on_a_separate_path_and_respects_its_own_lock() {
    let f = Fixture::new();
    let path = f.root.path().join("my notes.md");
    let example = include_str!("../examples/ROADMAP.md");
    fs::write(&path, example).unwrap();
    let default = f.read(&["summary"]);
    let ready = f.read(&["list", "--ready", "--plan", "my notes.md"]);
    assert_eq!(ready["tasks"].as_array().unwrap().len(), 2);
    assert_eq!(ready["tasks"][1]["id"], "EXP-004");
    assert_eq!(ready["tasks"][0]["id"], "EXP-002");
    let lock = f.root.path().join(".my notes.md.lock");
    fs::write(&lock, "busy").unwrap();
    let start = [
        "--plan",
        "my notes.md",
        "start",
        "EXP-002",
        "--if-version",
        ready["version"].as_str().unwrap(),
    ];
    f.reject(&start);
    assert_eq!(fs::read_to_string(&path).unwrap(), example);
    fs::remove_file(&lock).unwrap();
    let started = f.read(&start);
    assert_eq!(started["task"]["status"], "in_progress");
    assert!(!lock.exists());
    assert_eq!(f.read(&["summary"]), default);
    let summary = f.read(&["--plan", "my notes.md", "summary"]);
    assert_eq!(summary["version"], started["version"]);
    assert_eq!(summary["summary"]["total"], 6);
    assert_eq!(summary["summary"]["done"], 1);
}

#[test]
fn settings_control_scope_paths_and_conditional_writes() {
    let f = Fixture::new();
    let dir = f.root.path().join("nested");
    fs::create_dir(&dir).unwrap();
    let config = dir.join("custom.toml");
    let path = dir.join("tasks.md");
    let source = include_str!("fixtures/legacy.md")
        .replace("Priority: P2", "Priority: P0")
        .replacen("Priority: P0", "Priority: P2", 1);
    fs::write(&path, &source).unwrap();
    let project = "[project]\nname='Sample'\nroadmap='tasks.md'\n";
    fs::write(&config, project).unwrap();
    let original = f.read(&["summary", "--config", "nested/custom.toml"]);
    assert_eq!(original["summary"]["total"], 4);
    assert_eq!(original["summary"]["blockers"], 2);
    assert_eq!(original["project"]["name"], "Sample");
    fs::write(
        &config,
        format!("{project}[release]\nexclude_phases=['11','Backlog']\nblocking_priorities=['P1']"),
    )
    .unwrap();
    let args = ["--config", "nested/custom.toml"];
    let result = f.read(&[args[0], args[1], "summary"]);
    assert_eq!(result["summary"]["total"], 2);
    assert_eq!(result["summary"]["blockers"], 1);
    assert_ne!(original["version"], result["version"]);
    f.reject(&[
        args[0],
        args[1],
        "start",
        "OLD-002",
        "--if-version",
        original["version"].as_str().unwrap(),
    ]);
    assert_eq!(fs::read_to_string(path).unwrap(), source);
    let list = f.read(&[args[0], args[1], "list", "--blockers"]);
    assert_eq!(list["tasks"][0]["id"], "OLD-003");
    assert_eq!(list["tasks"][0]["available"], false);
    assert_eq!(
        f.read(&[args[0], args[1], "list", "--all"])["tasks"]
            .as_array()
            .unwrap()
            .len(),
        4
    );
    assert_eq!(
        f.read(&[args[0], args[1], "summary", "--plan", "ROADMAP.md"])["summary"]["total"],
        3
    );
}

#[test]
fn invalid_settings_do_not_touch_the_roadmap() {
    let f = Fixture::new();
    let plan = f.root.path().join("ROADMAP.md");
    let before = fs::read(&plan).unwrap();
    for invalid in [
        "[release]\nblocking_priorities=['urgent']",
        "[appearance]\naccent='red'",
        "[appearance]\nlogo='../outside.svg'",
        "[project]\nroamap='typo.md'",
        "[project",
    ] {
        fs::write(f.root.path().join("diw.toml"), invalid).unwrap();
        f.reject(&["start", "TEST-001"]);
        assert_eq!(before, fs::read(&plan).unwrap());
    }
}

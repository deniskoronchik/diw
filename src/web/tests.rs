use super::*;
use crate::config::Selection;
use axum::body::{to_bytes, Body};
use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::{json, Value};
use std::{fs, path::PathBuf};
use tempfile::TempDir;
use tower::ServiceExt;

const HOST: &str = "127.0.0.1:9876";

#[tokio::test]
async fn legacy_http_contract_preserves_bytes_after_rejected_patch() {
    let f = Fixture::new(SOURCE);
    let response = f.read().await;
    let version = &response["version"];
    assert!(version.as_str().is_some_and(|s| !s.is_empty()));
    assert_eq!(
        response["phases"][0]["tasks"][0],
        json!({
            "id":"WEB-001","title":"First","status":"todo","priority":"P0",
            "dependsOn":[],"acceptance":"A check.","evidence":"—","result":null,
            "commits":[],"steps":[],"progress":null,"available":true,"blocker":true
        })
    );
    assert_eq!(
        f.send(json!({"status":"done","evidence":"Incomplete","version":version}))
            .await,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert_eq!(fs::read_to_string(&f.file).unwrap(), SOURCE);
    assert_eq!(f.patch(version, "in_progress", "—").await, StatusCode::OK);
    assert_eq!(f.patch(version, "todo", "—").await, StatusCode::CONFLICT);
    assert_eq!(
        fs::read_to_string(&f.file).unwrap(),
        SOURCE.replacen("Status: todo", "Status: in_progress", 1)
    );
}

const SOURCE: &str = "# Sample plan

Keep this comment.

## 00 — Release

### WEB-001 — First

- Status: todo
- Priority: P0
- Depends on: none
- Acceptance: A check.
- Evidence: —

### WEB-002 — Second

- Status: todo
- Priority: P1
- Depends on: WEB-001
- Acceptance: Another check.
- Evidence: —

## 12 — Later

### WEB-003 — Third

- Status: todo
- Priority: P1
- Depends on: WEB-002
- Acceptance: Observe.
- Evidence: —";

struct Fixture {
    _dir: TempDir,
    file: PathBuf,
    app: Router,
}

fn test_router(file: &std::path::Path) -> Router {
    router(
        Store::new(Selection {
            config: file.parent().unwrap().join("diw.toml"),
            plan: Some(file.to_owned()),
            explicit: false,
        }),
        HOST.into(),
    )
}

impl Fixture {
    async fn get(&self, uri: &str) -> Response {
        let request = Request::get(uri)
            .header(header::HOST, HOST)
            .body(Body::empty())
            .unwrap();
        self.app.clone().oneshot(request).await.unwrap()
    }

    fn new(source: &str) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("plan.md");
        fs::write(&file, source).unwrap();
        let app = test_router(&file);
        Self {
            _dir: dir,
            file,
            app,
        }
    }

    async fn read(&self) -> Value {
        self.json("/api/plan").await
    }

    async fn json(&self, uri: &str) -> Value {
        let response = self.get(uri).await;
        assert_eq!(response.status(), StatusCode::OK);
        serde_json::from_slice(&to_bytes(response.into_body(), 10000).await.unwrap()).unwrap()
    }

    async fn patch(&self, version: &Value, status: &str, evidence: &str) -> StatusCode {
        let mut body = json!({"status":status,"evidence":evidence,"version":version});
        if status == "done" {
            body["result"] =
                json!({"changes":"Added retries.","review":"Check limits.","questions":"None"});
        }
        self.send(body).await
    }

    async fn send(&self, body: Value) -> StatusCode {
        self.request(Request::patch("/api/tasks/WEB-001"), body)
            .await
    }

    async fn customize(&self, body: Value) -> StatusCode {
        self.request(Request::patch("/api/appearance"), body).await
    }

    async fn request(&self, request: axum::http::request::Builder, body: Value) -> StatusCode {
        let request = request
            .header(header::HOST, HOST)
            .header(header::ORIGIN, format!("http://{HOST}"))
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .unwrap();
        self.app.clone().oneshot(request).await.unwrap().status()
    }
}

#[tokio::test]
async fn documentation_is_opt_in_and_saves_only_the_selected_revision() {
    let f = Fixture::new(SOURCE);
    let root = f._dir.path();
    let path = root.join("manual/intro/Getting started.MD");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, "# Title\r\nOriginal\r\n").unwrap();
    fs::write(root.join("manual/.hidden.md"), "private").unwrap();
    fs::write(root.join("manual/cover.svg"), "<svg/>").unwrap();
    fs::write(root.join("manual/secret.txt"), "private").unwrap();
    assert!(f.get("/api/docs").await.status().is_client_error());
    fs::write(root.join("diw.toml"), "[project]\ndocs = './manual'").unwrap();
    let plan = f.read().await;
    assert_eq!(plan["project"]["docs"], "./manual");
    assert_eq!(
        f.json("/api/docs").await,
        json!(["intro/Getting started.MD"])
    );
    let image = f.get("/api/docs/image?path=cover.svg").await;
    assert_eq!(image.headers()[header::CONTENT_TYPE], "image/svg+xml");
    assert!(image.headers()[header::CONTENT_SECURITY_POLICY]
        .to_str()
        .unwrap()
        .contains("sandbox"));
    let uri = "/api/docs/file?path=intro%2FGetting%20started.MD";
    let page = f.json(uri).await;
    assert_eq!(page["content"], "# Title\r\nOriginal\r\n");
    let edit = json!({"version":page["version"],"content":"# Title\nNew\n"});
    let lock = path.with_file_name(".Getting started.MD.lock");
    fs::write(&lock, "busy").unwrap();
    assert_eq!(
        f.request(Request::patch(uri), edit.clone()).await,
        StatusCode::CONFLICT
    );
    fs::remove_file(lock).unwrap();
    assert_eq!(
        f.request(Request::patch(uri), edit.clone()).await,
        StatusCode::OK
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), "# Title\r\nNew\r\n");
    assert_eq!(
        f.request(Request::patch(uri), edit).await,
        StatusCode::CONFLICT
    );
    assert_eq!(f.read().await["version"], plan["version"]);
    assert_eq!(fs::read_to_string(&f.file).unwrap(), SOURCE);
}

#[tokio::test]
async fn documentation_rejects_escape_paths_and_protects_the_selected_roadmap() {
    let f = Fixture::new(SOURCE);
    let root = f._dir.path();
    let config = root.join("diw.toml");
    fs::create_dir(root.join("docs")).unwrap();
    fs::write(root.join("docs/private.txt"), "private").unwrap();
    fs::write(root.join("docs/.hidden.md"), "private").unwrap();
    fs::write(root.join("docs/plan.md"), SOURCE).unwrap();
    fs::write(root.join("outside.png"), "private").unwrap();
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(root, root.join("docs/link")).unwrap();
        std::os::unix::fs::symlink(root.join("plan.md"), root.join("docs/linked.md")).unwrap();
    }
    for folder in ["..", ".", ".diw", "docs/.."] {
        fs::write(&config, format!("[project]\ndocs = '{folder}'")).unwrap();
        assert!(f.get("/api/docs").await.status().is_client_error());
    }
    fs::write(&config, "[project]\ndocs = 'docs'").unwrap();
    let f = Fixture {
        app: router(
            Store::new(Selection {
                config,
                plan: Some(root.join("docs/plan.md")),
                explicit: false,
            }),
            HOST.into(),
        ),
        ..f
    };
    assert_eq!(f.json("/api/docs").await, json!([]));
    for name in [
        "plan.md",
        "%2e%2e%2fplan.md",
        "..%5Cplan.md",
        "link/plan.md",
        "linked.md",
        "private.txt/plan.md",
        ".hidden.md",
        "private.txt",
    ] {
        let uri = format!("/api/docs/file?path={name}");
        assert_eq!(
            f.get(&uri).await.status(),
            StatusCode::UNPROCESSABLE_ENTITY,
            "GET {uri}"
        );
        let edit = json!({"version":"stale","content":"replacement"});
        assert_eq!(
            f.request(Request::patch(&uri), edit).await,
            StatusCode::UNPROCESSABLE_ENTITY,
            "PATCH {uri}"
        );
    }
    for name in [
        "../outside.png",
        "private.txt",
        "plan.md",
        "link/outside.png",
    ] {
        assert_eq!(
            f.get(&format!("/api/docs/image?path={name}"))
                .await
                .status(),
            StatusCode::NOT_FOUND
        );
    }
}

#[tokio::test]
async fn appearance_edits_are_conditional_and_preserve_unrelated_settings() {
    let f = Fixture::new(SOURCE);
    let root = f._dir.path();
    let path = root.join("diw.toml");
    let original = "# Keep\r\n[project]\r\nname='Old' # project\r\ndocs='manual'\r\n[appearance]\r\ntitle = 'Before' # heading\r\n[release]\r\nblocking_priorities=['P1']";
    fs::write(&path, original).unwrap();
    let before = f.read().await;
    let change = json!({"version":before["version"],"name":"New","appearance":{"title":"After"}});
    fs::write(root.join(".plan.md.lock"), "busy").unwrap();
    assert_eq!(f.customize(change.clone()).await, StatusCode::CONFLICT);
    fs::remove_file(root.join(".plan.md.lock")).unwrap();
    assert_eq!(f.customize(change.clone()).await, StatusCode::OK);
    let expected = original
        .replace("'Old'", "\"New\"")
        .replace("'Before'", "\"After\"");
    assert_eq!(fs::read_to_string(&path).unwrap(), expected);
    assert_eq!(f.customize(change).await, StatusCode::CONFLICT);
    assert_eq!(
        f.patch(&before["version"], "in_progress", "").await,
        StatusCode::CONFLICT
    );
    let after = f.read().await;
    assert_eq!(after["project"]["name"], "New");
    assert_eq!(after["appearance"]["title"], "After");
    assert_eq!(before["summary"], after["summary"]);
    assert_eq!(fs::read_to_string(&f.file).unwrap(), SOURCE);
}

#[tokio::test]
async fn artwork_preview_and_validation_never_write_files() {
    let f = Fixture::new(SOURCE);
    let root = f._dir.path();
    let plan = f.read().await;
    let preview = |path| {
        f.request(
            Request::post("/api/appearance/preview"),
            json!({"path":path}),
        )
    };
    fs::write(root.join("cover.svg"), "<svg/>").unwrap();
    assert_eq!(preview("cover.svg").await, StatusCode::OK);
    for path in ["../cover.svg", "plan.md", "unknown.png"] {
        assert_eq!(preview(path).await, StatusCode::NOT_FOUND);
        assert_eq!(
            f.customize(
                json!({"version":plan["version"],"name":"Demo","appearance":{"banner":path}})
            )
            .await,
            StatusCode::UNPROCESSABLE_ENTITY
        );
    }
    let mut change = json!({"version":plan["version"],"name":"Demo","appearance":{"accent":"red"}});
    assert_eq!(
        f.customize(change.clone()).await,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert!(!root.join("diw.toml").exists());
    change["appearance"] = json!({"accent":"#ff0022","banner":"cover.svg"});
    assert_eq!(f.customize(change).await, StatusCode::OK);
    let updated = f.read().await;
    assert_eq!(updated["appearance"]["banner"], "cover.svg");
    assert_eq!(
        f.customize(json!({"version":updated["version"],"name":"","appearance":{}}))
            .await,
        StatusCode::OK
    );
    assert_eq!(f.read().await, plan);
    assert_eq!(
        fs::read_to_string(root.join("cover.svg")).unwrap(),
        "<svg/>"
    );
}

#[tokio::test]
async fn artwork_copies_are_conditional_and_never_replace_existing_files() {
    let f = Fixture::new(SOURCE);
    let root = f._dir.path();
    let folder = root.join(".diw/artwork");
    let image = include_bytes!("../../examples/artwork/banner.svg");
    let mut change = json!({
        "version": f.read().await["version"],
        "name": "Demo",
        "appearance": {},
        "uploads": {"banner": STANDARD.encode(image)}
    });
    assert_eq!(f.customize(change.clone()).await, StatusCode::OK);
    let first = f.read().await;
    let path = first["appearance"]["banner"].as_str().unwrap();
    assert!(path.starts_with(".diw/artwork/banner-") && path.ends_with(".svg"));
    assert_eq!(fs::read(root.join(path)).unwrap(), image);
    assert!(!crate::storage::has_directory(root).unwrap());
    assert_eq!(f.customize(change.clone()).await, StatusCode::CONFLICT);
    assert_eq!(fs::read_dir(&folder).unwrap().count(), 1);

    change["version"] = first["version"].clone();
    change["uploads"]["banner"] = json!(STANDARD.encode("<svg/>"));
    assert_eq!(f.customize(change).await, StatusCode::OK);
    let second = f.read().await;
    let replacement = second["appearance"]["banner"].as_str().unwrap();
    assert_ne!(replacement, path);
    assert_eq!(fs::read(root.join(replacement)).unwrap(), b"<svg/>");
    assert_eq!(fs::read(root.join(path)).unwrap(), image);
    assert_eq!(fs::read_to_string(&f.file).unwrap(), SOURCE);
}

#[tokio::test]
async fn rejected_artwork_batch_leaves_no_new_files() {
    let f = Fixture::new(SOURCE);
    let root = f._dir.path();
    let folder = root.join(".diw/artwork");
    fs::create_dir_all(&folder).unwrap();
    let before = f.read().await;
    let mut change = json!({
        "version": before["version"],
        "name": "Demo",
        "appearance": {},
        "uploads": {"logo": STANDARD.encode("<svg/>")}
    });
    for bad in [
        "!".into(),
        STANDARD.encode("<html/>"),
        STANDARD.encode("<svg>"),
    ] {
        change["uploads"]["mascot"] = json!(bad);
        assert_eq!(
            f.customize(change.clone()).await,
            StatusCode::UNPROCESSABLE_ENTITY
        );
        assert_eq!(fs::read_dir(&folder).unwrap().count(), 0);
    }
    change["uploads"]["mascot"] = Value::Null;
    change["appearance"]["banner"] = json!("../outside.svg");
    assert_eq!(f.customize(change).await, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(fs::read_dir(&folder).unwrap().count(), 0);
    assert!(!root.join("diw.toml").exists());
    assert_eq!(f.read().await, before);
}

#[tokio::test]
async fn directory_customization_preserves_metadata_and_obeys_the_writer_lock() {
    let mut f = Fixture::new(SOURCE);
    let root = f._dir.path();
    crate::storage::initialize(root).unwrap();
    let dir = root.join(".diw");
    let config = dir.join("config.toml");
    let metadata = fs::read(dir.join("metadata.toml")).unwrap();
    let original = "[project]\nprefix = 'WEB'\ndocs = 'manual'\n[future]\nkey = 42 # keep\n";
    fs::create_dir(root.join("manual")).unwrap();
    fs::write(root.join("manual/intro.md"), "Hello").unwrap();
    fs::write(&config, original).unwrap();
    f.app = router(
        Store::select(
            Selection {
                plan: None,
                config: root.join("diw.toml"),
                explicit: false,
            },
            true,
        )
        .unwrap(),
        HOST.into(),
    );
    let before = f.read().await;
    let mut change = json!({"version":before["version"],"name":"New","appearance":{"title":"Release","subtitle":"Demo","accent":"#00aa33"}});
    change["uploads"] = json!({"logo": STANDARD.encode("<svg/>")});
    fs::write(dir.join(".write.lock"), "").unwrap();
    assert_eq!(f.customize(change.clone()).await, StatusCode::CONFLICT);
    assert!(!dir.join("artwork").exists());
    fs::remove_file(dir.join(".write.lock")).unwrap();
    assert_eq!(f.customize(change.clone()).await, StatusCode::OK);
    let after = f.read().await;
    assert_eq!(after["appearance"]["accent"], "#00aa33");
    let logo = after["appearance"]["logo"].as_str().unwrap();
    assert_eq!(fs::read(root.join(logo)).unwrap(), b"<svg/>");
    assert_eq!(after["project"]["name"], "New");
    assert_eq!(fs::read(dir.join("metadata.toml")).unwrap(), metadata);
    assert!(!root.join("diw.toml").exists());
    let edited = fs::read_to_string(&config).unwrap();
    assert!(edited.contains("prefix = 'WEB'"));
    assert_eq!(after["project"]["docs"], "manual");
    assert_eq!(f.json("/api/docs").await, json!(["intro.md"]));
    assert!(edited.contains("[future]\nkey = 42 # keep\n"));
    assert_eq!(f.customize(change.clone()).await, StatusCode::CONFLICT);
    change["version"] = after["version"].clone();
    fs::write(dir.join("metadata.toml"), "schema_version = 999").unwrap();
    assert_eq!(
        f.get("/api/docs").await.status(),
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert_eq!(f.customize(change).await, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(fs::read_dir(dir.join("artwork")).unwrap().count(), 1);
    assert_eq!(fs::read_to_string(&config).unwrap(), edited);
}

#[tokio::test]
async fn updates_preserve_format_and_recompute_dependencies_after_restart() {
    for source in [SOURCE.into(), SOURCE.replace('\n', "\r\n")] {
        let mut f = Fixture::new(&source);
        let before = f.read().await;
        assert_eq!(before["summary"]["total"], 3);
        assert_eq!(before["summary"]["blockers"], 1);
        assert_eq!(before["phases"][0]["tasks"][1]["available"], false);
        assert_eq!(
            f.patch(&before["version"], "done", "Checks passed").await,
            StatusCode::OK
        );
        let result = "Evidence: Checks passed\n- What changed: Added retries.\n- Review notes: Check limits.\n- Open questions: None";
        let newline = if source.contains("\r\n") {
            "\r\n"
        } else {
            "\n"
        };
        let expected = source.replacen("Status: todo", "Status: done", 1).replacen(
            "Evidence: —",
            &result.replace('\n', newline),
            1,
        );
        assert_eq!(fs::read_to_string(&f.file).unwrap(), expected);
        f.app = test_router(&f.file);
        let after = f.read().await;
        assert_eq!(
            after["phases"][0]["tasks"][0]["result"]["review"],
            "Check limits."
        );
        assert_eq!(after["summary"]["done"], 1);
        assert_eq!(after["summary"]["blockers"], 0);
        assert_eq!(after["phases"][0]["tasks"][1]["available"], true);
    }
}

#[tokio::test]
async fn requires_results_on_completion_but_allows_edits_to_legacy_tasks() {
    let f = Fixture::new(SOURCE);
    let body = json!({"status":"done","evidence":"Passed","version":f.read().await["version"]});
    assert_eq!(f.send(body.clone()).await, StatusCode::UNPROCESSABLE_ENTITY);
    for bad in ["", "  ", "—", "None\n- Commits: invalid"] {
        let mut invalid = body.clone();
        invalid["result"] = json!({"changes":"Fixed","review":"None","questions":bad});
        assert_eq!(f.send(invalid).await, StatusCode::UNPROCESSABLE_ENTITY);
    }
    assert_eq!(fs::read_to_string(&f.file).unwrap(), SOURCE);
    let legacy = SOURCE.replacen("Status: todo", "Status: done", 1).replacen(
        "Evidence: —",
        "Evidence: Passed",
        1,
    );
    let f = Fixture::new(&legacy);
    let mut edit = body;
    edit["version"] = f.read().await["version"].clone();
    assert_eq!(f.send(edit).await, StatusCode::OK);
    assert_eq!(fs::read_to_string(&f.file).unwrap(), legacy);
}

#[tokio::test]
async fn steps_can_be_edited_and_removed_without_losing_other_fields() {
    let source = SOURCE.replacen("Evidence: —", &format!("Evidence: Verified\n- Commits: {}\n- What changed: Tested\n- Review notes: None\n- Open questions: None", "a".repeat(40)), 1).replace('\n', "\r\n");
    let f = Fixture::new(&source);
    let before = f.read().await;
    let mut body = json!({
        "version": before["version"], "status": "todo", "evidence": "Verified",
        "steps":[{"title":"Test road — narrow screens", "status":"todo"}]
    });
    assert_eq!(f.send(body.clone()).await, StatusCode::OK);
    let added = f.read().await;
    assert_eq!(added["phases"][0]["tasks"][0]["steps"], body["steps"]);
    assert_eq!(f.send(body.clone()).await, StatusCode::CONFLICT);
    body["version"] = added["version"].clone();
    body["steps"][0]["title"] = json!("Road\n- Status: done");
    assert_eq!(f.send(body.clone()).await, StatusCode::UNPROCESSABLE_ENTITY);
    for invalid in ["blocked", "in_progress"] {
        body["steps"] = json!([{"status":invalid,"title":"Verify parallax"}]);
        assert_eq!(f.send(body.clone()).await, StatusCode::UNPROCESSABLE_ENTITY);
    }
    body["steps"] = json!([{"status":"todo","title":"Verify parallax"}]);
    body["status"] = json!("done");
    body["result"] = before["phases"][0]["tasks"][0]["result"].clone();
    assert_eq!(f.send(body.clone()).await, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(f.read().await, added);
    body["status"] = json!("todo");
    assert_eq!(f.send(body.clone()).await, StatusCode::OK);
    let edited = f.read().await;
    assert_eq!(edited["phases"][0]["tasks"][0]["steps"], body["steps"]);
    assert_eq!(
        f.patch(&edited["version"], "in_progress", "Verified").await,
        StatusCode::OK
    );
    let updated = f.read().await;
    assert_eq!(updated["phases"][0]["tasks"][0]["steps"], body["steps"]);
    body["version"] = updated["version"].clone();
    body["steps"] = json!([]);
    assert_eq!(f.send(body).await, StatusCode::OK);
    assert_eq!(fs::read_to_string(f.file).unwrap(), source);
}

#[tokio::test]
async fn patch_preserves_existing_links_until_explicitly_removed() {
    let hash = "b".repeat(40);
    let f = Fixture::new(&format!("{SOURCE}\n- Commits: {hash}"));
    let before = f.read().await;
    let request = |version: &Value, commits: Option<Vec<&str>>| {
        let mut body = json!({"status":"todo","evidence":"", "version": version});
        if let Some(hashes) = commits {
            body["commits"] = json!(hashes);
        }
        Request::patch("/api/tasks/WEB-003")
            .header(header::HOST, HOST)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .unwrap()
    };
    let response = f
        .app
        .clone()
        .oneshot(request(&before["version"], None))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let current = f.read().await;
    assert_eq!(current["phases"][1]["tasks"][0]["commits"][0]["hash"], hash);
    let invalid = f
        .app
        .clone()
        .oneshot(request(&current["version"], Some(vec!["not-a-hash"])))
        .await
        .unwrap();
    assert_eq!(invalid.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(current, f.read().await);
    let removed = f
        .app
        .clone()
        .oneshot(request(&current["version"], Some(vec![])))
        .await
        .unwrap();
    assert_eq!(removed.status(), StatusCode::OK);
    assert_eq!(
        f.read().await["phases"][1]["tasks"][0]["commits"],
        json!([])
    );
}

#[tokio::test]
async fn rejects_stale_edits_and_serializes_simultaneous_writes() {
    let f = Fixture::new(SOURCE);
    let version = &f.read().await["version"];
    fs::write(&f.file, format!("{SOURCE}\nNew note")).unwrap();
    assert_eq!(
        f.patch(version, "in_progress", "").await,
        StatusCode::CONFLICT
    );
    let version = &f.read().await["version"];
    let (a, b) = tokio::join!(
        f.patch(version, "done", "Verified"),
        f.patch(version, "blocked", "Needs review")
    );
    assert!([a, b].contains(&StatusCode::OK));
    assert!([a, b].contains(&StatusCode::CONFLICT));
    assert!(fs::read_to_string(&f.file).unwrap().ends_with("New note"));
}

#[tokio::test]
async fn invalid_edits_and_foreign_origins_never_write() {
    let f = Fixture::new(SOURCE);
    let version = &f.read().await["version"];
    for (status, evidence) in [
        ("done", ""),
        ("blocked", "—"),
        ("todo", "a\nb"),
        ("bad", "test"),
    ] {
        assert_eq!(
            f.patch(version, status, evidence).await,
            StatusCode::UNPROCESSABLE_ENTITY
        );
    }
    for (host, origin) in [
        (HOST, "https://example.org"),
        (HOST, "http://127.0.0.1:8787"),
        ("127.0.0.1:8787", "http://127.0.0.1:8787"),
        ("example.org", "http://127.0.0.1:8787"),
    ] {
        let request = Request::patch("/api/tasks/WEB-001")
            .header(header::HOST, host)
            .header(header::ORIGIN, origin)
            .body(Body::empty())
            .unwrap();
        assert_eq!(
            f.app.clone().oneshot(request).await.unwrap().status(),
            StatusCode::FORBIDDEN
        );
    }
    assert_eq!(fs::read_to_string(f.file).unwrap(), SOURCE);
}

#[test]
fn rejects_malformed_or_detached_steps_in_the_plan() {
    for line in [
        "- Step: in_progress — Check the road",
        "- Step: blocked — Check trees",
        "- Step: done — ",
        "- Step: todo",
        "\n- Step: todo — Detached",
        "- Step: done — First\n\n- Step: todo — Second",
    ] {
        assert!(Plan::parse(&format!("{SOURCE}\n{line}")).is_err());
    }
}

#[test]
fn rejects_broken_dependency_graphs() {
    for bad in [
        SOURCE.replace("WEB-002", "WEB-001"),
        SOURCE.replace("Depends on: none", "Depends on: WEB-002"),
        SOURCE.replace("Depends on: none", "Depends on: UNKNOWN"),
    ] {
        assert!(Plan::parse(&bad).is_err());
    }
}

#[tokio::test]
async fn dashboard_reloads_scope_and_refuses_a_stale_edit() {
    let f = Fixture::new(include_str!("../../examples/ROADMAP.md"));
    let before = f.read().await;
    assert_eq!(before["summary"]["total"], 6);
    let config = f._dir.path().join("diw.toml");
    fs::write(
        config,
        "[project]\nname='Demo'\n[release]\nexclude_phases=['Backlog']\nblocking_priorities=['P1']",
    )
    .unwrap();
    let current = f.read().await;
    assert_eq!(current["project"]["name"], "Demo");
    assert_eq!(current["summary"]["total"], 5);
    assert_eq!(current["summary"]["blockers"], 3);
    assert_eq!(current["phases"][2]["release"], false);
    assert_eq!(current["phases"][0]["tasks"][1]["blocker"], false);
    assert_eq!(current["phases"][0]["tasks"][2]["blocker"], true);
    let request = Request::patch("/api/tasks/EXP-002")
        .header(header::HOST, HOST)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({"version":before["version"],"status":"in_progress","evidence":""}).to_string(),
        ))
        .unwrap();
    assert_eq!(
        f.app.clone().oneshot(request).await.unwrap().status(),
        StatusCode::CONFLICT
    );
    assert_eq!(f.read().await, current);
}

#[tokio::test]
async fn only_named_project_images_are_served() {
    let f = Fixture::new(SOURCE);
    fs::write(
        f._dir.path().join("diw.toml"),
        "[appearance]\nlogo='logo.svg'\nmascot='plan.md'",
    )
    .unwrap();
    fs::write(f._dir.path().join("logo.svg"), "<svg/>").unwrap();
    for (uri, status) in [
        ("/artwork/logo", StatusCode::OK),
        ("/artwork/mascot", StatusCode::NOT_FOUND),
        ("/artwork/banner", StatusCode::NOT_FOUND),
        ("/artwork/plan.md", StatusCode::NOT_FOUND),
        ("/logo.svg", StatusCode::NOT_FOUND),
        ("/plan.md", StatusCode::NOT_FOUND),
        ("/diw.toml", StatusCode::NOT_FOUND),
    ] {
        let request = Request::get(uri)
            .header(header::HOST, HOST)
            .body(Body::empty())
            .unwrap();
        let response = f.app.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), status, "{uri}");
        if status == StatusCode::OK {
            assert_eq!(response.headers()[header::CONTENT_TYPE], "image/svg+xml");
            assert!(response
                .headers()
                .contains_key(header::CONTENT_SECURITY_POLICY));
        }
    }
}

#[tokio::test]
async fn directory_rechecks_metadata_and_revision_before_writing() {
    let mut f = Fixture::new(SOURCE);
    let root = f._dir.path();
    crate::storage::initialize(root).unwrap();
    let dir = root.join(".diw");
    fs::write(
        dir.join("config.toml"),
        "[appearance]\nlogo='.diw/logo.svg'",
    )
    .unwrap();
    fs::write(dir.join("logo.svg"), "<svg/>").unwrap();
    let store = Store::select(
        Selection {
            plan: None,
            config: root.join("diw.toml"),
            explicit: false,
        },
        false,
    )
    .unwrap();
    f.app = router(store, HOST.into());
    let before = f.read().await;
    assert_eq!(before["directory"]["schemaVersion"], 1);
    let create =
        json!({"version":before["version"],"operation":{"action":"create","title":"Ship it"}});
    assert_eq!(f.send(create.clone()).await, StatusCode::OK);
    assert_eq!(f.send(create).await, StatusCode::CONFLICT);
    let plan = f.read().await;
    let version = &plan["version"];
    assert_eq!(
        f.patch(version, "done", "Cannot use a legacy request")
            .await,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    let start = json!({"version":version,"actor":"sam","operation":{"action":"start"}});
    let artwork = Request::get("/artwork/logo")
        .header(header::HOST, HOST)
        .body(Body::empty())
        .unwrap();
    assert_eq!(
        f.app.clone().oneshot(artwork).await.unwrap().status(),
        StatusCode::OK
    );
    fs::write(dir.join("config.toml"), "# updated").unwrap();
    assert_eq!(f.send(start.clone()).await, StatusCode::CONFLICT);
    fs::write(dir.join("metadata.toml"), "schema_version=99").unwrap();
    assert_eq!(f.send(start).await, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(fs::read_to_string(&f.file).unwrap(), SOURCE);
    assert!(fs::read_to_string(dir.join("tasks/WEB-001.md"))
        .unwrap()
        .contains("status = \"todo\""));
}

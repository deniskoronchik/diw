use super::{document::Document, invalid, Error, Files, Issue};
use crate::{
    config::{Appearance, Project, Release as Rules, Settings},
    plan::{
        directory::{Details, Directory, Group, Release, Tag},
        Commit, Phase, Plan, Status, StepProgress, Task, TaskResult,
    },
};
use serde::{de::DeserializeOwned, Deserialize};
use std::{
    collections::{BTreeMap, HashSet},
    path::Path,
};
use toml::value::Datetime;

#[derive(Default, Deserialize)]
struct Config {
    estimation: Option<Estimation>,
    #[serde(default)]
    project: ProjectInfo,
    #[serde(default)]
    appearance: Appearance,
    #[serde(default)]
    release: Rules,
    #[serde(default)]
    tags: BTreeMap<String, Tag>,
}

#[derive(Deserialize)]
struct Estimation {
    #[serde(rename = "enabled")]
    _enabled: Option<bool>,
    unit: Option<String>,
}

#[derive(Default, Deserialize)]
struct ProjectInfo {
    name: Option<String>,
    prefix: Option<String>,
    docs: Option<std::path::PathBuf>,
}

#[derive(Deserialize)]
struct Header {
    id: String,
    title: String,
    status: Status,
    #[serde(default)]
    priority: Option<String>,
    #[serde(rename = "type")]
    kind: Option<String>,
    group: Option<String>,
    release: Option<String>,
    order: Option<i64>,
    parent: Option<String>,
    assignee: Option<String>,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    depends_on: Vec<String>,
    #[serde(default)]
    commits: Vec<String>,
    #[serde(default)]
    blocked: bool,
    blocked_reason: Option<String>,
    estimate: Option<f64>,
    created: Option<Datetime>,
    updated: Option<Datetime>,
}

fn decode<T: DeserializeOwned>(path: &str, s: &str) -> Result<T, Issue> {
    let table = toml::from_str::<toml::Table>(s).map_err(|e| invalid(path, e))?;
    if table.contains_key("schema_version") {
        return Err(invalid(
            path,
            "schema_version belongs only in metadata.toml",
        ));
    }
    table.try_into().map_err(|e| invalid(path, e))
}

pub(crate) fn valid_id(id: &str, release: bool) -> bool {
    let base = id
        .split('.')
        .next()
        .unwrap_or_default()
        .to_ascii_uppercase();
    !id.is_empty()
        && !id.starts_with('.')
        && !id.ends_with('.')
        && id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'-' || release && c == b'.')
        && !matches!(base.as_str(), "CON" | "AUX" | "NUL" | "PRN")
        && !(base.len() == 4
            && (base.starts_with("COM") || base.starts_with("LPT"))
            && base.as_bytes()[3].is_ascii_digit())
}

fn color_ok(color: Option<&str>) -> bool {
    color.is_none_or(|s| {
        s.len() == 7 && s.starts_with('#') && s[1..].bytes().all(|b| b.is_ascii_hexdigit())
    })
}

fn distinct(values: &[String]) -> bool {
    values.iter().collect::<HashSet<_>>().len() == values.len()
}

fn priority_ok(p: &str) -> bool {
    matches!(p, "P0" | "P1" | "P2" | "P3")
}

fn date_ok(d: &Datetime) -> bool {
    d.date.is_some() && d.time.is_none()
}

fn task(path: &str, doc: &Document) -> Result<Task, Issue> {
    let h: Header = decode(path, doc.header)?;
    let bad = |field: &str, value: &str| invalid(path, format!("Invalid {field}: {value:?}"));
    let priority = h.priority.unwrap_or_else(|| "P2".into());
    let kind = h.kind.unwrap_or_else(|| "task".into());
    if !priority_ok(&priority) {
        return Err(bad("priority", &priority));
    }
    if !matches!(
        kind.as_str(),
        "task" | "feature" | "bug" | "refactor" | "research" | "docs" | "chore"
    ) {
        return Err(bad("type", &kind));
    }
    if h.status == Status::Blocked {
        return Err(bad("status", "blocked (use blocked = true instead)"));
    }
    if h.blocked
        && (matches!(h.status, Status::Done | Status::Cancelled)
            || h.blocked_reason
                .as_deref()
                .is_none_or(|r| r.trim().is_empty()))
    {
        return Err(bad(
            "blocked_reason",
            "open tasks require a reason when blocked",
        ));
    }
    if h.assignee.as_ref().is_some_and(|s| s.trim().is_empty()) {
        return Err(bad("assignee", ""));
    }
    for (field, values) in [
        ("tags", &h.tags),
        ("depends_on", &h.depends_on),
        ("commits", &h.commits),
    ] {
        if !distinct(values) {
            return Err(bad(field, &format!("duplicates in {values:?}")));
        }
    }
    for hash in &h.commits {
        if hash.len() != 40 || !hash.bytes().all(|c| c.is_ascii_hexdigit()) {
            return Err(bad("commits", hash));
        }
    }
    if let Some(value) = h.estimate {
        if value < 0. || !value.is_finite() {
            return Err(bad("estimate", &value.to_string()));
        }
    }
    for d in [h.created, h.updated].into_iter().flatten() {
        if !date_ok(&d) {
            return Err(bad("date", &d.to_string()));
        }
    }
    let steps = doc.steps("Steps");
    let criteria = doc.steps("Acceptance criteria");
    if h.status == Status::Done
        && steps
            .iter()
            .chain(&criteria)
            .any(|s| s.status != crate::plan::StepStatus::Done)
    {
        return Err(bad("status", "done with unfinished checklist items"));
    }
    let changes = doc.section("Result");
    Ok(Task {
        id: h.id,
        title: h.title,
        status: h.status,
        priority,
        depends_on: h.depends_on,
        acceptance: doc.section("Acceptance criteria").into(),
        evidence: doc.section("Verification").into(),
        result: (!changes.is_empty()).then(|| TaskResult {
            changes: changes.into(),
            review: doc.section("Review notes").into(),
            questions: doc.section("Open questions").into(),
        }),
        commits: h
            .commits
            .into_iter()
            .map(|hash| Commit {
                hash,
                ..Default::default()
            })
            .collect(),
        progress: StepProgress::from_steps(&steps),
        steps,
        available: false,
        blocker: false,
        details: Some(Details {
            group: h.group,
            release: h.release,
            order: h.order,
            parent: h.parent,
            assignee: h.assignee,
            tags: h.tags,
            blocked: h.blocked,
            blocked_reason: h.blocked_reason,
            waiting: false,
            criteria,
            criteria_text: doc.prose("Acceptance criteria"),
            steps_text: doc.prose("Steps"),
            description: doc.section("Description").into(),
            notes: doc.section("Notes").into(),
            body: doc.body.into(),
            kind,
            estimate: h.estimate,
            created: h.created.map(|d| d.to_string()),
            updated: h.updated.map(|d| d.to_string()),
        }),
    })
}

fn config(raw: &str) -> Result<Config, Issue> {
    let config = "config.toml";
    let mut cfg: Config = decode(config, raw)?;
    cfg.appearance.validate().map_err(|e| invalid(config, e))?;
    if cfg
        .estimation
        .as_ref()
        .and_then(|e| e.unit.as_ref())
        .is_some_and(|s| s.trim().is_empty())
    {
        return Err(invalid(config, "Empty estimation.unit"));
    }
    if let Some(p) = &cfg.project.prefix {
        if !valid_id(p, false) {
            return Err(invalid(config, format!("Invalid project.prefix {p}")));
        }
    }
    if !cfg.release.exclude_phases.is_empty() {
        return Err(invalid(
            config,
            "Use task release IDs instead of exclude_phases",
        ));
    }
    for p in &cfg.release.blocking_priorities {
        if !priority_ok(p) {
            return Err(invalid(config, format!("Invalid blocking_priorities: {p}")));
        }
    }
    for (id, tag) in &cfg.tags {
        if id.trim().is_empty() || tag.name.trim().is_empty() || !color_ok(tag.color.as_deref()) {
            return Err(invalid(
                config,
                format!("Invalid tags.{id} name or color {:?}", tag.color),
            ));
        }
    }
    Ok(cfg)
}

pub(super) struct Parsed {
    pub settings: Settings,
    pub dir: Directory,
    pub tasks: Vec<Task>,
}

fn identity(path: &str, id: &str, title: &str, seen: &mut HashSet<String>) -> Result<(), Issue> {
    if !valid_id(id, path.starts_with("releases/"))
        || path.rsplit_once('/').unwrap().1 != format!("{id}.md")
        || !seen.insert(path.to_ascii_lowercase())
    {
        return Err(invalid(path, format!("Invalid or colliding id: {id}")));
    }
    if title.trim().is_empty() {
        return Err(invalid(path, "Empty title"));
    }
    Ok(())
}

impl Parsed {
    fn entity(&mut self, path: &str, raw: &str, seen: &mut HashSet<String>) -> Result<(), Issue> {
        let Some((collection, _)) = path.split_once('/') else {
            return Ok(());
        };
        let doc = Document::parse(raw).map_err(|e| invalid(path, e))?;
        match collection {
            "groups" => {
                let g: Group = decode(path, doc.header)?;
                if !matches!(g.status.as_str(), "active" | "archived")
                    || !color_ok(g.color.as_deref())
                {
                    return Err(invalid(
                        path,
                        format!("Invalid group status {} or color {:?}", g.status, g.color),
                    ));
                }
                identity(path, &g.id, &g.title, seen)?;
                self.dir.groups.push(g);
            }
            "releases" => {
                let r: Release = decode(path, doc.header)?;
                if !matches!(r.status.as_str(), "planned" | "released" | "cancelled")
                    || r.status == "released" && r.released_at.is_none()
                    || r.released_at.is_some_and(|x| !date_ok(&x))
                    || r.target_date.is_some_and(|x| !date_ok(&x))
                {
                    return Err(invalid(
                        path,
                        format!("Invalid release status {} or dates", r.status),
                    ));
                }
                identity(path, &r.id, &r.title, seen)?;
                self.dir.releases.push(r);
            }
            "tasks" => {
                let t = task(path, &doc)?;
                identity(path, &t.id, &t.title, seen)?;
                self.tasks.push(t);
            }
            _ => return Err(invalid(path, "Unknown collection")),
        };
        Ok(())
    }
}

pub(super) fn settings(root: &Path, raw: &str) -> Result<Settings, Issue> {
    config(raw).map(|cfg| cfg.settings(root))
}

impl Config {
    fn settings(self, root: &Path) -> Settings {
        Settings {
            project: Project {
                name: self.project.name.unwrap_or_else(|| {
                    root.file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into()
                }),
                roadmap: root.join(".diw"),
                docs: self.project.docs,
            },
            release: self.release,
            appearance: self.appearance,
        }
    }
}

pub(super) fn inspect(root: &Path, files: &Files, errors: &mut Vec<Issue>) -> Parsed {
    let mut cfg = config(files.get("config.toml").map_or("", String::as_str)).unwrap_or_else(|e| {
        errors.push(e);
        Config::default()
    });
    let tags = std::mem::take(&mut cfg.tags);
    let settings = cfg.settings(root);
    let dir = Directory {
        schema_version: 1,
        tags,
        groups: vec![],
        releases: vec![],
        review: 0,
        cancelled: 0,
        capabilities: vec!["read", "create", "edit", "review", "tags", "queue"],
    };
    let mut parsed = Parsed {
        settings,
        dir,
        tasks: vec![],
    };
    let mut seen = HashSet::new();
    for (path, raw) in files {
        if let Err(e) = parsed.entity(path, raw, &mut seen) {
            errors.push(e);
        }
    }
    super::links::validate(&parsed, files, errors);
    parsed
}

pub(super) fn project(root: &Path, files: &Files) -> Result<Plan, Error> {
    let mut errors = Vec::new();
    let Parsed {
        settings,
        mut dir,
        mut tasks,
    } = inspect(root, files, &mut errors);
    if let Some(first) = errors.first() {
        return Err(Error::Invalid(first.to_string()));
    }
    dir.groups.sort_by_key(|g| (g.order.is_none(), g.order));
    tasks.sort_by_key(|t| {
        let order = t.details.as_ref().unwrap().order;
        (order.is_none(), order)
    });
    let mut phases: Vec<_> = dir
        .groups
        .iter()
        .map(|g| Phase {
            id: g.id.clone(),
            title: g.title.clone(),
            release: true,
            tasks: vec![],
        })
        .collect();
    if tasks
        .iter()
        .any(|t| t.details.as_ref().unwrap().group.is_none())
    {
        phases.push(Phase {
            id: "_ungrouped".into(),
            title: "Ungrouped".into(),
            release: true,
            tasks: vec![],
        });
    }
    for t in tasks {
        let group = t
            .details
            .as_ref()
            .unwrap()
            .group
            .as_deref()
            .unwrap_or("_ungrouped");
        phases
            .iter_mut()
            .find(|p| p.id == group)
            .unwrap()
            .tasks
            .push(t);
    }
    let summary = dir.summarize(&mut phases, &settings.release.blocking_priorities);
    Ok(Plan {
        directory: Some(dir),
        settings,
        summary,
        phases,
        version: super::revision(root, files),
    })
}

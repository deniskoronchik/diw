use super::{document::Document, load, parse, revision, Error, History, Path, Plan};
use crate::plan::{Status, Step, StepStatus, Task};
use serde::Deserialize;
use std::{fs, io::Write};
use tempfile::Builder;
use toml_edit::{Document as TomlDocument, Value};

#[derive(Default, Deserialize, clap::Args)]
#[serde(deny_unknown_fields)]
pub struct Fields {
    #[arg(long)]
    pub priority: Option<String>,
    #[arg(long)]
    pub group: Option<String>,
    #[arg(long)]
    pub release: Option<String>,
    #[arg(long)]
    pub assignee: Option<String>,
    #[arg(long)]
    pub parent: Option<String>,
    #[arg(long = "type")]
    pub kind: Option<String>,
    #[arg(long = "tag", value_delimiter = ',')]
    pub tags: Option<Vec<String>>,
    #[arg(long, value_delimiter = ',')]
    pub depends_on: Option<Vec<String>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Change {
    pub version: String,
    pub actor: Option<String>,
    pub operation: Action,
}

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct InitialContent {
    description: String,
    criteria: Vec<Step>,
    steps: Vec<Step>,
    notes: String,
}

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub enum Action {
    Create {
        title: String,
        #[serde(default)]
        fields: Fields,
        #[serde(default)]
        content: Box<InitialContent>,
    },
    Edit {
        fields: Fields,
    },
    Save {
        fields: Option<Fields>,
        criteria: Option<Vec<bool>>,
        steps: Option<Vec<Option<Step>>>,
        commits: Option<Vec<String>>,
        transition: Option<Box<Action>>,
    },
    Start,
    Block {
        reason: String,
    },
    Unblock,
    Review {
        changes: String,
        evidence: String,
    },
    Return {
        reason: String,
    },
    Done {
        changes: String,
        evidence: String,
        review: Option<String>,
        questions: Option<String>,
    },
    Accept,
    Cancel {
        reason: String,
    },
    Reopen,
    Step {
        number: usize,
        done: bool,
        #[serde(default)]
        criterion: bool,
    },
    AddStep {
        titles: Vec<String>,
    },
    Commits {
        hashes: Vec<String>,
    },
}

fn invalid(s: impl ToString) -> Error {
    Error::Invalid(s.to_string())
}
fn line(text: &str) -> Result<&str, Error> {
    if text.trim().is_empty()
        || text.trim() == "—"
        || text.contains(['\n', '\r'])
        || text.trim_start().starts_with("## ")
    {
        return Err(invalid("Supply a nonempty line of text."));
    }
    Ok(text.trim())
}

pub(super) fn array(values: Vec<String>) -> Value {
    Value::Array(values.into_iter().collect::<toml_edit::Array>())
}

// Splice only the requested value, preserving comments, other keys and original line endings.
struct Editor {
    header: String,
    body: String,
    newline: &'static str,
}

impl Editor {
    fn new(raw: &str) -> Result<Self, Error> {
        let doc = Document::parse(raw).map_err(invalid)?;
        Ok(Self {
            header: doc.header.into(),
            body: doc.body.into(),
            newline: if raw.starts_with("+++\r\n") {
                "\r\n"
            } else {
                "\n"
            },
        })
    }
    fn set(&mut self, key: &str, value: Option<Value>) -> Result<(), Error> {
        let doc = TomlDocument::parse(self.header.as_str()).map_err(invalid)?;
        if let Some(item) = doc.get(key) {
            let span = item
                .span()
                .ok_or_else(|| invalid(format!("Cannot safely edit {key}")))?;
            if let Some(v) = value {
                self.header.replace_range(span, &v.to_string());
            } else {
                let start = doc
                    .as_table()
                    .key(key)
                    .and_then(|k| k.span())
                    .ok_or_else(|| invalid("Missing key span"))?
                    .start;
                self.header.replace_range(start..span.end, "");
            }
        } else if let Some(v) = value {
            self.header
                .insert_str(0, &format!("{key} = {v}{}", self.newline));
        }
        Ok(())
    }
    fn fields(&mut self, f: Fields) -> Result<(), Error> {
        for (key, value) in [
            ("priority", f.priority),
            ("type", f.kind),
            ("assignee", f.assignee),
            ("release", f.release),
            ("group", f.group),
            ("parent", f.parent),
        ] {
            if let Some(value) = value {
                let value = if value.is_empty() {
                    None
                } else {
                    Some(Value::from(line(&value)?))
                };
                self.set(key, value)?;
            }
        }
        for (key, values) in [("tags", f.tags), ("depends_on", f.depends_on)] {
            if let Some(mut values) = values {
                if values == [""] {
                    values.clear()
                }
                self.set(key, Some(array(values)))?;
            }
        }
        Ok(())
    }
    // Keep original positions so removing a step never moves others across Markdown.
    // A null slot removes that line. Additional slots append new steps.
    fn checklist(&mut self, key: &str, slots: Vec<Option<Step>>) -> Result<(), Error> {
        let doc = Document::from_parts(&self.header, &self.body).map_err(invalid)?;
        let checks = doc.checks.get(key).map(Vec::as_slice).unwrap_or_default();
        let mut body = self.body.clone();
        let mut additions = Vec::new();
        if slots.len() < checks.len() {
            return Err(invalid("Missing checklist entries."));
        }
        for (i, slot) in slots.into_iter().enumerate().rev() {
            let Some(step) = slot else {
                let check = checks.get(i).ok_or_else(|| invalid("Missing step."))?;
                body.replace_range(check.line.clone(), "");
                continue;
            };
            step.validate().map_err(invalid)?;
            let mark = if step.status == StepStatus::Done {
                "x"
            } else {
                " "
            };
            if let Some(check) = checks.get(i) {
                if step.title != check.step.title {
                    let end = check.line.end;
                    let title = &self.body[check.mark + 3..end];
                    let start = end - title.trim_start().len();
                    body.replace_range(start..start + title.trim().len(), step.title.trim());
                }
                if step.status != check.step.status {
                    body.replace_range(check.mark..check.mark + 1, mark);
                }
            } else {
                additions.push(format!("- [{mark}] {}", step.title.trim()));
            }
        }
        self.body = body;
        if !additions.is_empty() {
            additions.reverse();
            self.append(key, &additions.join(self.newline))?;
        }
        Ok(())
    }

    fn finish(self) -> String {
        let nl = self.newline;
        format!("+++{nl}{}+++{nl}{}", self.header, self.body)
    }
    fn append(&mut self, key: &str, text: &str) -> Result<(), Error> {
        self.body = Document::from_parts(&self.header, &self.body)
            .map_err(invalid)?
            .append(key, text, self.newline);
        Ok(())
    }
    fn initial_text(&mut self, key: &str, text: &str) -> Result<(), Error> {
        let text = text.trim();
        if !text.is_empty() {
            self.append(key, text)?;
            let doc = Document::from_parts(&self.header, &self.body).map_err(invalid)?;
            if doc.section(key) != text {
                return Err(invalid(format!("Use ### or deeper headings inside {key}.")));
            }
        }
        Ok(())
    }
    fn result(&mut self, changes: &str, evidence: &str) -> Result<(), Error> {
        self.append("Result", line(changes)?)?;
        self.append("Verification", line(evidence)?)
    }
    fn unblock(&mut self) -> Result<(), Error> {
        self.set("blocked", Some(false.into()))?;
        self.set("blocked_reason", None)
    }

    fn apply(
        &mut self,
        t: &Task,
        actor: Option<&str>,
        action: Action,
        history: &History,
    ) -> Result<(), Error> {
        let d = t.details.as_ref().unwrap();
        let open = !matches!(t.status, Status::Done | Status::Cancelled);
        let require_free = || {
            if d.waiting || d.blocked {
                Err(invalid("Resolve dependencies and blockers first."))
            } else {
                Ok(())
            }
        };
        let verified = || {
            require_free()?;
            if t.steps
                .iter()
                .chain(&d.criteria)
                .any(|s| s.status != StepStatus::Done)
            {
                return Err(invalid("Complete all acceptance criteria and steps first."));
            }
            Ok(())
        };
        let status = match action {
            Action::Edit { fields } => return self.fields(fields),
            Action::Start if t.available => {
                let actor =
                    line(actor.ok_or_else(|| invalid("Supply --actor ID to claim a task."))?)?;
                if d.assignee.as_ref().is_some_and(|a| a != actor) {
                    return Err(invalid("Task assigned to another participant."));
                }
                self.set("assignee", Some(actor.into()))?;
                Status::InProgress
            }
            Action::Block { reason } if open => {
                self.set("blocked", Some(true.into()))?;
                return self.set("blocked_reason", Some(line(&reason)?.into()));
            }
            Action::Unblock if d.blocked => return self.unblock(),
            Action::Review { changes, evidence } if t.status == Status::InProgress => {
                require_free()?;
                self.result(&changes, &evidence)?;
                Status::Review
            }
            Action::Return { reason } if t.status == Status::Review => {
                self.append("Review notes", line(&reason)?)?;
                Status::InProgress
            }
            Action::Done {
                changes,
                evidence,
                review,
                questions,
            } if t.status == Status::InProgress => {
                verified()?;
                self.result(&changes, &evidence)?;
                if let Some(r) = review {
                    self.append("Review notes", line(&r)?)?
                }
                if let Some(q) = questions {
                    self.append("Open questions", line(&q)?)?
                }
                Status::Done
            }
            Action::Accept if t.status == Status::Review => {
                verified()?;
                if t.result.is_none() || t.evidence.trim().is_empty() {
                    return Err(invalid(
                        "Record a result and verification before acceptance.",
                    ));
                }
                Status::Done
            }
            Action::Cancel { reason } if open => {
                if d.blocked {
                    self.unblock()?
                }
                self.append("History", &format!("- Cancelled: {}", line(&reason)?))?;
                Status::Cancelled
            }
            Action::Reopen if !open => Status::Todo,
            Action::Step {
                number,
                done,
                criterion,
            } if open => {
                self.body = Document::from_parts(&self.header, &self.body)
                    .map_err(invalid)?
                    .toggle(
                        if criterion {
                            "Acceptance criteria"
                        } else {
                            "Steps"
                        },
                        number,
                        done,
                    )
                    .map_err(invalid)?;
                return Ok(());
            }
            Action::AddStep { titles } if open => {
                for title in titles {
                    self.append("Steps", &format!("- [ ] {}", line(&title)?))?
                }
                return Ok(());
            }
            Action::Commits { hashes } => {
                let manual = history.resolve(t, &hashes).map_err(invalid)?;
                return self.set("commits", Some(array(manual)));
            }
            _ => {
                return Err(invalid(format!(
                    "Action unavailable for {} in {}.",
                    t.id,
                    t.status.as_str()
                )))
            }
        };
        self.set("status", Some(status.as_str().into()))
    }
}

pub(crate) fn lock(root: &Path) -> Result<tempfile::NamedTempFile, Error> {
    let dir = root.join(".diw");
    super::check_path(&dir)?;
    Builder::new()
        .prefix(".write.lock")
        .rand_bytes(0)
        .tempfile_in(&dir)
        .map_err(|e| {
            if e.kind() == std::io::ErrorKind::AlreadyExists {
                Error::Conflict
            } else {
                Error::Io(e)
            }
        })
}

pub(crate) fn update(root: &Path, id: &str, change: Change) -> Result<Plan, Error> {
    if !parse::valid_id(id, false) {
        return Err(invalid(format!("Invalid task ID: {id}")));
    }
    let dir = root.join(".diw");
    let history = History::read(root);
    let mut temp = lock(root)?;
    let mut files = load(root)?;
    if revision(root, &files) != change.version {
        return Err(Error::Conflict);
    }
    let current = parse::project(root, &files)?;
    let path = format!("tasks/{id}.md");
    let target = dir.join(&path);
    let create = matches!(change.operation, Action::Create { .. });
    let mut editor = match change.operation {
        Action::Create {
            title,
            fields,
            content,
        } => {
            if files.contains_key(&path) {
                return Err(invalid("Task already exists."));
            }
            let mut editor = Editor::new(&format!(
                "+++\nid = {}\ntitle = {}\nstatus = \"todo\"\n+++\n",
                Value::from(id),
                Value::from(line(&title)?)
            ))?;
            editor.fields(fields)?;
            editor.initial_text("Description", &content.description)?;
            editor.checklist(
                "Acceptance criteria",
                content.criteria.into_iter().map(Some).collect(),
            )?;
            editor.checklist("Steps", content.steps.into_iter().map(Some).collect())?;
            editor.initial_text("Notes", &content.notes)?;
            editor
        }
        Action::Save {
            fields,
            criteria,
            steps,
            commits,
            transition,
        } => {
            let t = current.task(id).ok_or(Error::Missing)?;
            let mut editor = Editor::new(&files[&path])?;
            if matches!(t.status, Status::Done | Status::Cancelled)
                && (criteria.is_some() || steps.is_some())
            {
                return Err(invalid("Reopen the task before editing its checklist."));
            }
            if matches!(transition.as_deref(), Some(Action::Start))
                && t.details
                    .as_ref()
                    .unwrap()
                    .assignee
                    .as_deref()
                    .is_some_and(|owner| Some(owner) != change.actor.as_deref().map(str::trim))
            {
                return Err(invalid("Task assigned to another participant."));
            }
            if let Some(fields) = fields {
                editor.fields(fields)?;
            }
            if let Some(done) = criteria {
                let items = &t.details.as_ref().unwrap().criteria;
                if done.len() != items.len() {
                    return Err(invalid("Unexpected acceptance criteria count."));
                }
                let slots = items
                    .iter()
                    .cloned()
                    .zip(done)
                    .map(|(mut item, checked)| {
                        item.status = if checked {
                            StepStatus::Done
                        } else {
                            StepStatus::Todo
                        };
                        Some(item)
                    })
                    .collect();
                editor.checklist("Acceptance criteria", slots)?;
            }
            if let Some(slots) = steps {
                editor.checklist("Steps", slots)?;
            }
            if let Some(hashes) = commits {
                editor.apply(t, None, Action::Commits { hashes }, &history)?;
            }
            if let Some(action) = transition {
                if matches!(
                    *action,
                    Action::Create { .. }
                        | Action::Save { .. }
                        | Action::Edit { .. }
                        | Action::Commits { .. }
                        | Action::Step { .. }
                        | Action::AddStep { .. }
                ) {
                    return Err(invalid("Expected a task transition."));
                }
                // Validate the transition against the edited dependencies and checklists
                // while the entire change is still in memory under the same lock.
                files.insert(path.clone(), editor.finish());
                let draft = parse::project(root, &files)?;
                editor = Editor::new(&files[&path])?;
                editor.apply(
                    draft.task(id).ok_or(Error::Missing)?,
                    change.actor.as_deref(),
                    *action,
                    &history,
                )?;
            }
            editor
        }
        action => {
            let t = current.task(id).ok_or(Error::Missing)?;
            let mut editor = Editor::new(&files[&path])?;
            editor.apply(t, change.actor.as_deref(), action, &history)?;
            editor
        }
    };
    let today = chrono::DateTime::<chrono::Utc>::from(std::time::SystemTime::now())
        .date_naive()
        .to_string();
    let date = Value::from(today.parse::<toml_edit::Datetime>().map_err(invalid)?);
    if create {
        editor.set("created", Some(date.clone()))?
    }
    editor.set("updated", Some(date))?;
    files.insert(path.clone(), editor.finish());
    let result = parse::project(root, &files)?;
    temp.write_all(files[&path].as_bytes())?;
    if !create {
        temp.as_file()
            .set_permissions(fs::metadata(&target)?.permissions())?
    }
    temp.as_file().sync_all()?;
    if revision(root, &load(root)?) != change.version {
        return Err(Error::Conflict);
    }
    if create {
        fs::create_dir_all(dir.join("tasks"))?;
        temp.persist_noclobber(target)
            .map_err(|e| Error::Io(e.error))?;
    } else {
        temp.persist(target).map_err(|e| Error::Io(e.error))?;
    }
    Ok(history.attach(result))
}

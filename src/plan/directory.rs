use super::{Phase, Plan, Status, Step, Summary, Task};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

#[derive(Serialize, Deserialize)]
pub struct Tag {
    pub name: String,
    pub color: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct Group {
    pub id: String,
    pub title: String,
    pub status: String,
    pub color: Option<String>,
    pub order: Option<i64>,
}

#[derive(Serialize, Deserialize)]
pub struct Release {
    pub id: String,
    pub title: String,
    pub status: String,
    #[serde(serialize_with = "date_string")]
    pub target_date: Option<toml::value::Datetime>,
    #[serde(serialize_with = "date_string")]
    pub released_at: Option<toml::value::Datetime>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Directory {
    pub schema_version: u32,
    pub tags: BTreeMap<String, Tag>,
    pub groups: Vec<Group>,
    pub releases: Vec<Release>,
    pub review: usize,
    pub cancelled: usize,
    pub capabilities: Vec<&'static str>,
}

#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Details {
    pub group: Option<String>,
    pub release: Option<String>,
    pub order: Option<i64>,
    pub parent: Option<String>,
    pub assignee: Option<String>,
    pub tags: Vec<String>,
    pub blocked: bool,
    pub blocked_reason: Option<String>,
    pub waiting: bool,
    pub criteria: Vec<Step>,
    pub criteria_text: String,
    pub steps_text: String,
    pub description: String,
    pub notes: String,
    pub body: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub estimate: Option<f64>,
    pub created: Option<String>,
    pub updated: Option<String>,
}

impl Directory {
    pub fn summarize(&mut self, phases: &mut [Phase], priorities: &[String]) -> Summary {
        let done: HashSet<_> = phases
            .iter()
            .flat_map(|p| &p.tasks)
            .filter(|t| t.status == Status::Done)
            .map(|t| t.id.clone())
            .collect();
        let mut summary = Summary::default();
        for t in phases.iter_mut().flat_map(|p| &mut p.tasks) {
            let d = t.details.as_mut().expect("directory task");
            let open = !matches!(t.status, Status::Done | Status::Cancelled);
            d.waiting = open && t.depends_on.iter().any(|id| !done.contains(id));
            t.available = t.status == Status::Todo && !d.blocked && !d.waiting;
            t.blocker = open && d.release.is_some() && priorities.contains(&t.priority);
            summary.total += 1;
            summary.blockers += usize::from(t.blocker);
            summary.available += usize::from(t.available);
            summary.blocked += usize::from(d.blocked);
            match t.status {
                Status::Todo => summary.todo += 1,
                Status::Done => summary.done += 1,
                Status::InProgress => summary.in_progress += 1,
                Status::Review => self.review += 1,
                Status::Cancelled => self.cancelled += 1,
                Status::Blocked => unreachable!("legacy status"),
            }
        }
        summary
    }
}

impl Plan {
    pub fn queue<'a>(&'a self, actor: &str, accept: impl Fn(&Task) -> bool) -> Vec<&'a Task> {
        let mut items = Vec::new();
        if let Some(dir) = &self.directory {
            for phase in &self.phases {
                let group = dir.groups.iter().find(|g| g.id == phase.id);
                if group.is_some_and(|g| g.status == "archived") {
                    continue;
                }
                let order = group.and_then(|g| g.order);
                for task in &phase.tasks {
                    let d = task.details.as_ref().expect("directory task");
                    let own = d.assignee.as_deref() == Some(actor);
                    let resume =
                        own && task.status == Status::InProgress && !d.blocked && !d.waiting;
                    if (resume || task.available && (own || d.assignee.is_none())) && accept(task) {
                        items.push((
                            (!resume, &task.priority, order.is_none(), order, &task.id),
                            task,
                        ));
                    }
                }
            }
        }
        items.sort_by(|a, b| a.0.cmp(&b.0));
        items.into_iter().map(|(_, task)| task).collect()
    }
}

fn date_string<S: serde::Serializer>(
    d: &Option<toml::value::Datetime>,
    s: S,
) -> Result<S::Ok, S::Error> {
    d.map(|v| v.to_string()).serialize(s)
}

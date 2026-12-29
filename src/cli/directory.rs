use super::{output, Command, Error, Filter, Options, Plan, Store};
use crate::{
    plan::Task,
    storage::{Action, Change},
};
use serde_json::json;

pub(super) fn show(plan: &Plan, id: &str, json: bool) -> Result<(), Error> {
    let t = plan.task(id).ok_or(Error::Missing)?;
    if json {
        let dependencies: Vec<_> = t.depends_on.iter().filter_map(|id| plan.task(id)).collect();
        println!(
            "{}",
            json!({"version":plan.version,"directory":plan.directory,"task":t,"dependencies":dependencies})
        );
    } else {
        output::show(plan, id, false)?;
        let d = t.details.as_ref().unwrap();
        println!(
            "Group: {}  Release: {}  Assignee: {}  Tags: {}",
            d.group.as_deref().unwrap_or("-"),
            d.release.as_deref().unwrap_or("-"),
            d.assignee.as_deref().unwrap_or("-"),
            d.tags.join(", ")
        );
        if d.blocked {
            println!(
                "Blocked: {}",
                d.blocked_reason.as_deref().unwrap_or_default()
            )
        }
        println!("{}", d.body);
    }
    Ok(())
}

fn list(plan: &Plan, filter: Filter, json: bool, actor: Option<&str>) -> Result<(), Error> {
    let dir = plan.directory.as_ref().unwrap();
    if filter.phase.is_some() {
        return Err(Error::Invalid("Use --group for directory projects.".into()));
    }
    for tag in &filter.tags {
        if !dir.tags.contains_key(tag) {
            return Err(Error::Invalid(format!("Unknown tag {tag}")));
        }
    }
    let query = filter.search.as_deref().unwrap_or_default().to_lowercase();
    let matches = |t: &Task| {
        let d = t.details.as_ref().unwrap();
        (!filter.ready || t.available)
            && (!filter.blockers || t.blocker)
            && filter.status.as_ref().is_none_or(|s| {
                if s == "blocked" {
                    d.blocked
                } else {
                    t.status.as_str() == s
                }
            })
            && filter.priority.as_ref().is_none_or(|p| t.priority == *p)
            && filter
                .group
                .as_ref()
                .is_none_or(|id| d.group.as_ref() == Some(id))
            && filter
                .release
                .as_ref()
                .is_none_or(|id| d.release.as_ref() == Some(id))
            && filter.tags.iter().all(|tag| d.tags.contains(tag))
            && (t.id.to_lowercase().contains(&query)
                || t.title.to_lowercase().contains(&query)
                || d.body.to_lowercase().contains(&query)
                || t.commits.iter().any(|c| c.hash.starts_with(&query))
                || d.tags.iter().any(|tag| {
                    tag.to_lowercase().contains(&query)
                        || dir.tags[tag].name.to_lowercase().contains(&query)
                }))
    };
    if let Some(actor) = actor {
        if let Some(t) = plan.queue(actor, matches).first() {
            return show(plan, &t.id, json);
        }
        if json {
            println!(
                "{}",
                json!({"version":plan.version,"directory":dir,"task":null})
            )
        } else {
            println!("No eligible work. Check filters, assignments, blockers, dependencies and pending reviews.")
        }
        return Ok(());
    }
    let tasks: Vec<_> = plan
        .phases
        .iter()
        .flat_map(|p| &p.tasks)
        .filter(|t| matches(t))
        .collect();
    if json {
        println!(
            "{}",
            json!({"version":plan.version,"directory":dir,"tasks":tasks})
        )
    } else {
        for t in tasks {
            let d = t.details.as_ref().unwrap();
            println!(
                "{}  {}  {}  {}  {}  {}{}",
                t.id,
                t.priority,
                t.status.as_str(),
                d.group.as_deref().unwrap_or("-"),
                t.title,
                d.tags.join(", "),
                if d.blocked {
                    " [blocked]"
                } else if d.waiting {
                    " [waiting]"
                } else {
                    ""
                }
            );
        }
    }
    Ok(())
}

pub(super) fn execute(options: Options, store: &Store, plan: &Plan) -> Result<(), Error> {
    let Options {
        json,
        actor,
        command,
    } = options;
    let (edit, operation) = match command.unwrap_or(Command::Summary) {
        Command::Summary => {
            if json {
                println!(
                    "{}",
                    json!({"version":plan.version,"summary":plan.summary,"directory":plan.directory,"project":plan.settings.project,"release":plan.settings.release})
                )
            } else {
                output::summary(plan, false)?;
                let d = plan.directory.as_ref().unwrap();
                println!("{} in review, {} cancelled", d.review, d.cancelled)
            }
            return Ok(());
        }
        Command::List(f) => return list(plan, f, json, None),
        Command::Next(f) => {
            return list(
                plan,
                f,
                json,
                Some(
                    actor
                        .as_deref()
                        .filter(|a| !a.trim().is_empty())
                        .ok_or_else(|| Error::Invalid("Supply --actor ID for next.".into()))?,
                ),
            )
        }
        Command::Show { id } => return show(plan, &id, json),
        Command::Link(links) => return links.apply(store, plan, false, json),
        Command::Unlink(links) => return links.apply(store, plan, true, json),
        Command::Start(edit) => (edit, Action::Start),
        Command::Block { edit, reason } => (edit, Action::Block { reason }),
        Command::Unblock(edit) => (edit, Action::Unblock),
        Command::Reopen(edit) => (edit, Action::Reopen),
        Command::Accept(edit) => (edit, Action::Accept),
        Command::Review {
            edit,
            evidence,
            changes,
        } => (edit, Action::Review { changes, evidence }),
        Command::Return { edit, reason } => (edit, Action::Return { reason }),
        Command::Cancel { edit, reason } => (edit, Action::Cancel { reason }),
        Command::Create {
            edit,
            title,
            fields,
        } => (
            edit,
            Action::Create {
                title,
                fields,
                content: Default::default(),
            },
        ),
        Command::UpdateFields { edit, fields } => (edit, Action::Edit { fields }),
        Command::Done {
            edit,
            evidence,
            changes,
            review,
            questions,
        } => (
            edit,
            Action::Done {
                changes,
                evidence,
                review: Some(review),
                questions: Some(questions),
            },
        ),
        Command::AddStep { edit, titles } => (edit, Action::AddStep { titles }),
        Command::Step {
            edit,
            number,
            status,
        } => (
            edit,
            Action::Step {
                number: number.get(),
                done: status == "done",
                criterion: false,
            },
        ),
        Command::Criterion {
            edit,
            number,
            status,
        } => (
            edit,
            Action::Step {
                number: number.get(),
                done: status == "done",
                criterion: true,
            },
        ),
    };
    let change = Change {
        actor,
        version: edit.if_version.unwrap_or_else(|| plan.version.clone()),
        operation,
    };
    let updated = store.change(&edit.id, change)?;
    show(&updated, &edit.id, json)
}

mod output;

use crate::{
    plan::{Plan, Status, Step, StepStatus, TaskResult, Update},
    storage::{Error, Store},
};
use clap::{Args, Subcommand};
use std::process::ExitCode;

pub struct Options {
    pub json: bool,
    pub command: Option<Command>,
}

#[derive(Subcommand)]
pub enum Command {
    /// Show release counts.
    Summary,
    /// List matching release tasks in roadmap order.
    List(Filter),
    /// Show steps, progress, acceptance criteria, dependencies, evidence and the task result.
    Show { id: String },
    /// Append one or more to-do steps in order.
    AddStep {
        #[command(flatten)]
        edit: Edit,
        #[arg(required = true)]
        titles: Vec<String>,
    },
    /// Set a step status by its one-based number from show.
    Step {
        #[command(flatten)]
        edit: Edit,
        number: std::num::NonZeroUsize,
        #[arg(value_parser = ["todo", "done"])]
        status: String,
    },
    /// Begin a ready task or resume a blocked task.
    Start(Edit),
    /// Record a blocker and its reason.
    Block {
        #[command(flatten)]
        edit: Edit,
        reason: String,
    },
    /// Complete a task with verification evidence and a result for review.
    Done {
        #[command(flatten)]
        edit: Edit,
        evidence: String,
        /// Describe the change and its effect.
        #[arg(long)]
        changes: String,
        /// Point out risks or behavior worth checking. Use "None" if applicable.
        #[arg(long)]
        review: String,
        /// List unresolved questions or explicitly write "None".
        #[arg(long)]
        questions: String,
    },
    /// Return a task to the to-do list, keeping evidence.
    Reopen(Edit),
    /// Attach one or more local commit hashes without changing task status.
    Link(Links),
    /// Detach manually linked commits. Git history is unchanged.
    Unlink(Links),
}

#[derive(Args)]
pub struct Links {
    #[command(flatten)]
    edit: Edit,
    #[arg(required = true)]
    hashes: Vec<String>,
}

#[derive(Args)]
pub struct Edit {
    id: String,
    /// Require the plan version returned by an earlier JSON read.
    #[arg(long)]
    if_version: Option<String>,
}

#[derive(Args)]
pub struct Filter {
    /// Only tasks with all dependencies complete and status todo.
    #[arg(long, conflicts_with = "status")]
    ready: bool,
    #[arg(long, value_parser = ["todo", "in_progress", "blocked", "done"])]
    status: Option<String>,
    #[arg(long, value_parser = ["P0", "P1", "P2"])]
    priority: Option<String>,
    /// Select a phase by ID, even if excluded.
    #[arg(long)]
    phase: Option<String>,
    /// Include tasks outside the release.
    #[arg(long, conflicts_with = "phase")]
    all: bool,
    /// Only unfinished tasks that block the release.
    #[arg(long)]
    blockers: bool,
    /// Match an ID, task or step title, or commit hash prefix, ignoring case.
    #[arg(long)]
    search: Option<String>,
}

impl Options {
    pub fn run(self, store: Store) -> ExitCode {
        match self.execute(&store) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                match error {
                    Error::Invalid(message) => eprintln!("{message}"),
                    Error::Conflict => {
                        eprintln!("Plan changed or busy. Read it again before retrying.")
                    }
                    Error::Missing => eprintln!("Task not found."),
                    Error::Io(error) => {
                        eprintln!("{error}")
                    }
                }
                ExitCode::FAILURE
            }
        }
    }

    fn execute(self, store: &Store) -> Result<(), Error> {
        let plan = store.read()?;
        let apply = |edit: Edit, status, note: Option<&str>, result| {
            let update = edit.change(&plan, status, note, result)?;
            let updated = store.update(&edit.id, update)?;
            output::show(&updated, &edit.id, self.json)
        };
        match self.command.unwrap_or(Command::Summary) {
            Command::Summary => output::summary(&plan, self.json),
            Command::List(filter) => output::list(&plan, filter, self.json),
            Command::Show { id } => output::show(&plan, &id, self.json),
            Command::AddStep { edit, titles } => {
                let mut steps = plan.task(&edit.id).ok_or(Error::Missing)?.steps.clone();
                steps.extend(titles.into_iter().map(|title| Step {
                    title,
                    status: StepStatus::Todo,
                }));
                edit.save_steps(store, &plan, steps, self.json)
            }
            Command::Step {
                edit,
                number,
                status,
            } => {
                let mut steps = plan.task(&edit.id).ok_or(Error::Missing)?.steps.clone();
                let step = steps.get_mut(number.get() - 1).ok_or_else(|| {
                    Error::Invalid(format!("Step {number} not found for {}.", edit.id))
                })?;
                step.status = StepStatus::parse(&status).map_err(Error::Invalid)?;
                edit.save_steps(store, &plan, steps, self.json)
            }
            Command::Link(links) => links.apply(store, &plan, false, self.json),
            Command::Unlink(links) => links.apply(store, &plan, true, self.json),
            Command::Start(edit) => apply(edit, Status::InProgress, None, None),
            Command::Reopen(edit) => apply(edit, Status::Todo, None, None),
            Command::Block { edit, reason } => apply(edit, Status::Blocked, Some(&reason), None),
            Command::Done {
                edit,
                evidence,
                changes,
                review,
                questions,
            } => apply(
                edit,
                Status::Done,
                Some(&evidence),
                Some(TaskResult {
                    changes,
                    review,
                    questions,
                }),
            ),
        }
    }
}

impl Links {
    fn apply(self, store: &Store, plan: &Plan, remove: bool, json: bool) -> Result<(), Error> {
        let id = self.edit.id;
        let task = plan.task(&id).ok_or(Error::Missing)?;
        let mut commits: Vec<_> = task
            .commits
            .iter()
            .filter(|c| !c.automatic)
            .map(|c| c.hash.clone())
            .collect();
        if remove {
            for hash in self.hashes {
                let prefix = hash.to_ascii_lowercase();
                let mut matches = task.commits.iter().filter(|c| c.hash.starts_with(&prefix));
                let Some(commit) = matches.next() else {
                    return Err(Error::Invalid(format!("{hash} is not linked to {id}.")));
                };
                if prefix.len() < 7 || matches.next().is_some() {
                    return Err(Error::Invalid(
                        "Supply a unique hash of at least 7 characters.".into(),
                    ));
                }
                if commit.automatic {
                    return Err(Error::Invalid(format!(
                        "{hash} is linked by its Git subject."
                    )));
                }
                commits.retain(|value| value != &commit.hash);
            }
        } else {
            commits.extend(self.hashes);
        }
        let updated = store.update(
            &id,
            Update {
                version: self.edit.if_version.unwrap_or_else(|| plan.version.clone()),
                status: task.status,
                evidence: task.evidence.clone(),
                commits: Some(commits),
                result: None,
                steps: None,
            },
        )?;
        output::show(&updated, &id, json)
    }
}

impl Edit {
    fn save_steps(
        self,
        store: &Store,
        plan: &Plan,
        steps: Vec<Step>,
        json: bool,
    ) -> Result<(), Error> {
        let task = plan.task(&self.id).ok_or(Error::Missing)?;
        let updated = store.update(
            &self.id,
            Update {
                version: self.if_version.unwrap_or_else(|| plan.version.clone()),
                status: task.status,
                evidence: task.evidence.clone(),
                commits: None,
                result: None,
                steps: Some(steps),
            },
        )?;
        output::show(&updated, &self.id, json)
    }

    fn change(
        &self,
        plan: &Plan,
        status: Status,
        note: Option<&str>,
        result: Option<TaskResult>,
    ) -> Result<Update, Error> {
        if self.if_version.as_ref().is_some_and(|v| v != &plan.version) {
            return Err(Error::Conflict);
        }
        let task = plan.task(&self.id).ok_or(Error::Missing)?;
        if status == Status::InProgress && !matches!(task.status, Status::Todo | Status::Blocked) {
            return Err(Error::Invalid(format!(
                "{} is already {}.",
                task.id,
                task.status.as_str()
            )));
        }
        let evidence = match note.map(str::trim) {
            Some("" | "—") => {
                return Err(Error::Invalid(
                    "Supply a reason or verification result.".into(),
                ))
            }
            Some(text) if task.evidence == "—" => text.to_owned(),
            Some(text) => format!("{} | {text}", task.evidence),
            None => task.evidence.clone(),
        };
        Ok(Update {
            version: plan.version.clone(),
            status,
            evidence,
            result,
            commits: None,
            steps: None,
        })
    }
}

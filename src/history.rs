use crate::plan::{Commit, Plan, Task};
use std::collections::HashMap;
use std::path::Path;
use std::process::Command;

#[derive(Default)]
pub struct History {
    subjects: HashMap<String, String>,
    by_task: HashMap<String, Vec<String>>,
    commit_base: Option<String>,
}

fn git(directory: &Path, args: &[&str]) -> Option<String> {
    let output = Command::new("git")
        .current_dir(directory)
        .args(args)
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}

fn commit_base(remote: &str) -> Option<String> {
    let remote = remote.trim().trim_end_matches('/').trim_end_matches(".git");
    let (host, slug) = if let Some(scp) = remote.strip_prefix("git@") {
        scp.split_once(':')?
    } else {
        remote
            .strip_prefix("https://")
            .or_else(|| remote.strip_prefix("ssh://git@"))?
            .split_once('/')?
    };
    let suffix = match host {
        "github.com" => "commit",
        "gitlab.com" => "-/commit",
        "bitbucket.org" => "commits",
        _ => return None,
    };
    let count = slug.split('/').count();
    if count < 2
        || (count != 2 && host != "gitlab.com")
        || slug.split('/').any(|part| {
            matches!(part, "" | "." | "..")
                || !part
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b"-_.".contains(&c))
        })
    {
        return None;
    }
    Some(format!("https://{host}/{slug}/{suffix}"))
}

impl History {
    pub fn read(directory: &Path) -> Self {
        let mut history = Self::default();
        let log = git(
            directory,
            &["log", "--no-show-signature", "--format=%H%x09%s", "HEAD"],
        )
        .unwrap_or_default();
        history.commit_base =
            git(directory, &["remote", "get-url", "origin"]).and_then(|url| commit_base(&url));
        for line in log.lines() {
            let Some((hash, subject)) = line.split_once('\t') else {
                continue;
            };
            for token in subject.split_whitespace() {
                let tag = token
                    .strip_prefix('(')
                    .and_then(|s| s.strip_suffix(')'))
                    .or_else(|| token.strip_prefix('[').and_then(|s| s.strip_suffix(']')));
                if let Some(id) = tag {
                    history
                        .by_task
                        .entry(id.to_owned())
                        .or_default()
                        .push(hash.to_owned());
                }
            }
            history.subjects.insert(hash.to_owned(), subject.to_owned());
        }
        history
    }

    pub fn resolve(&self, task: &Task, values: &[String]) -> Result<Vec<String>, String> {
        let mut hashes = Vec::new();
        for value in values {
            let prefix = value.trim().to_ascii_lowercase();
            if !(7..=40).contains(&prefix.len()) || !prefix.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err("Enter a Git commit hash of 7 to 40 hexadecimal characters.".into());
            }
            let mut matches = self
                .subjects
                .keys()
                .filter(|hash| hash.starts_with(&prefix));
            let hash = if task.commits.iter().any(|c| c.hash == prefix) {
                prefix
            } else {
                let Some(hash) = matches.next() else {
                    return Err(format!(
                        "Commit {prefix} was not found in the current branch history."
                    ));
                };
                if matches.next().is_some() {
                    return Err(format!("Ambiguous commit {prefix}. Use a longer hash."));
                }
                hash.clone()
            };
            let automatic = self
                .by_task
                .get(&task.id)
                .is_some_and(|ids| ids.contains(&hash));
            if !hashes.contains(&hash)
                && (!automatic || task.commits.iter().any(|c| c.hash == hash))
            {
                hashes.push(hash);
            }
        }
        Ok(hashes)
    }

    pub fn attach(&self, mut plan: Plan) -> Plan {
        for task in plan.phases.iter_mut().flat_map(|phase| &mut phase.tasks) {
            if let Some(hashes) = self.by_task.get(&task.id) {
                for hash in hashes {
                    if !task.commits.iter().any(|c| c.hash == *hash) {
                        task.commits.push(Commit {
                            hash: hash.clone(),
                            automatic: true,
                            ..Commit::default()
                        });
                    }
                }
            }
            for commit in &mut task.commits {
                commit.subject = self.subjects.get(&commit.hash).cloned();
                commit.url = self
                    .commit_base
                    .as_ref()
                    .map(|base| format!("{base}/{}", commit.hash));
            }
        }
        plan
    }
}

#[test]
fn remote_urls_use_the_host_commit_format() {
    for (url, expected) in [
        (
            "git@github.com:org/project.git",
            "https://github.com/org/project/commit",
        ),
        (
            "https://gitlab.com/group/sub/repo.git",
            "https://gitlab.com/group/sub/repo/-/commit",
        ),
        (
            "ssh://git@bitbucket.org/team/repo.git",
            "https://bitbucket.org/team/repo/commits",
        ),
    ] {
        assert_eq!(commit_base(url).as_deref(), Some(expected));
    }
    for url in [
        "https://example.com/org/repo",
        "https://github.com/org/../repo",
        "https://gitlab.com/user/repo?x=1",
        "https://user@github.com/team/repo",
    ] {
        assert!(commit_base(url).is_none());
    }
}

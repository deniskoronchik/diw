use super::{invalid, parse::Parsed, Files, Issue};
use std::collections::{BTreeMap, HashSet};

pub(super) fn validate(parsed: &Parsed, files: &Files, errors: &mut Vec<Issue>) {
    let registry_valid = !errors.iter().any(|e| e.path == ".diw/config.toml");
    let mut dependencies = BTreeMap::new();
    let mut parents = BTreeMap::new();
    for task in &parsed.tasks {
        let path = format!("tasks/{}.md", task.id);
        let details = task.details.as_ref().unwrap();
        if registry_valid {
            for tag in &details.tags {
                if !parsed.dir.tags.contains_key(tag) {
                    errors.push(invalid(&path, format!("Unknown tags entry: {tag:?}")));
                }
            }
        }
        // A present file with an invalid header already has its own diagnostic.
        for (field, collection, ids) in [
            ("group", "groups", details.group.as_slice()),
            ("release", "releases", details.release.as_slice()),
            ("parent", "tasks", details.parent.as_slice()),
            ("depends_on", "tasks", task.depends_on.as_slice()),
        ] {
            for id in ids {
                if !files.contains_key(&format!("{collection}/{id}.md")) {
                    errors.push(invalid(&path, format!("Unknown {field}: {id:?}")));
                }
            }
        }
        dependencies.insert(task.id.as_str(), task.depends_on.as_slice());
        parents.insert(task.id.as_str(), details.parent.as_slice());
    }
    cycles("depends_on", dependencies, errors);
    cycles("parent", parents, errors);
}

// Walk each graph iteratively so a long chain cannot exhaust the call stack.
fn cycles(field: &str, graph: BTreeMap<&str, &[String]>, errors: &mut Vec<Issue>) {
    let mut visited = HashSet::new();
    let mut active = HashSet::new();
    for (&id, edges) in &graph {
        if !visited.insert(id) {
            continue;
        }
        active.insert(id);
        let mut stack = vec![(id, edges.iter())];
        while let Some((source, edges)) = stack.last_mut() {
            let Some(target) = edges.next().map(String::as_str) else {
                active.remove(*source);
                stack.pop();
                continue;
            };
            if active.contains(target) {
                errors.push(invalid(
                    &format!("tasks/{source}.md"),
                    format!("Circular {field}: {source} -> {target}"),
                ));
            } else if let Some(next) = graph.get(target) {
                if visited.insert(target) {
                    active.insert(target);
                    stack.push((target, next.iter()));
                }
            }
        }
    }
}

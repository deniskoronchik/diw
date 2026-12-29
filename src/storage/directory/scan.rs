use super::{check_path, document::Document, invalid, parse, Error, Files, Issue, COLLECTIONS};
use crate::storage::check::Counts;
use serde::Deserialize;
use std::{fs, path::Path};

#[derive(Deserialize)]
struct Header {
    schema_version: i64,
}

fn text(dir: &Path, name: &str) -> Result<Option<String>, Issue> {
    let path = dir.join(name);
    if !check_path(&path).map_err(|e| invalid(name, e))? {
        return Ok(None);
    }
    if !path.is_file() {
        return Err(invalid(name, "Expected a regular file"));
    }
    fs::read_to_string(path)
        .map(Some)
        .map_err(|e| invalid(name, e))
}

// An interrupted publication or an unknown schema makes entity diagnostics unreliable.
fn metadata(dir: &Path, publishing: bool) -> Result<String, Issue> {
    check_path(dir).map_err(|e| Issue::new(".diw", e))?;
    if !publishing && check_path(&dir.join(".installing")).map_err(|e| invalid(".installing", e))? {
        return Err(invalid(
            ".installing",
            "Interrupted installation in .diw. Check the recovery record before continuing.",
        ));
    }
    let raw = text(dir, "metadata.toml")?.ok_or_else(|| {
        invalid(
            "metadata.toml",
            "Missing metadata. Cannot infer a storage schema.",
        )
    })?;
    let header: Header = toml::from_str(&raw).map_err(|e| invalid("metadata.toml", e))?;
    if header.schema_version != 1 {
        return Err(invalid("metadata.toml", format!("Unsupported schema_version {}. This release supports schema 1. Check metadata or update diw.",header.schema_version)));
    }
    Ok(raw)
}

// Serving a document or image only needs the schema gate and project settings.
pub(crate) fn settings(root: &Path) -> Result<crate::config::Settings, Error> {
    let dir = root.join(".diw");
    let invalid = |e: Issue| Error::Invalid(e.to_string());
    metadata(&dir, false).map_err(invalid)?;
    let raw = text(&dir, "config.toml")
        .map_err(invalid)?
        .unwrap_or_default();
    parse::settings(root, &raw).map_err(invalid)
}

fn collection(
    dir: &Path,
    name: &str,
    errors: &mut Vec<Issue>,
    mut visit: impl FnMut(String, String) -> Result<(), Issue>,
) {
    let path = dir.join(name);
    let entries = match check_path(&path)
        .and_then(|exists| exists.then(|| fs::read_dir(&path)).transpose())
    {
        Ok(Some(entries)) => entries,
        Ok(None) => return,
        Err(e) => {
            errors.push(invalid(name, e));
            return;
        }
    };
    for entry in entries {
        let read = || {
            let item = entry.map_err(|e| invalid(name, e))?;
            let file = item
                .file_name()
                .into_string()
                .map_err(|_| invalid(name, "Invalid UTF-8 file name"))?;
            let relative = format!("{name}/{file}");
            if !file.ends_with(".md") {
                return Err(invalid(
                    &relative,
                    "Expected a Markdown file with the .md extension",
                ));
            }
            let raw = text(dir, &relative)?
                .ok_or_else(|| invalid(&relative, "File disappeared during validation"))?;
            visit(relative, raw)
        };
        if let Err(e) = read() {
            errors.push(e);
        }
    }
}

fn scan(dir: &Path, publishing: bool, errors: &mut Vec<Issue>) -> Result<Files, Issue> {
    let raw = metadata(dir, publishing)?;
    let mut files = Files::from([("metadata.toml".into(), raw)]);
    match text(dir, "config.toml") {
        Ok(Some(raw)) => {
            files.insert("config.toml".into(), raw);
        }
        Ok(None) => {}
        Err(e) => errors.push(e),
    }
    for name in COLLECTIONS {
        collection(dir, name, errors, |path, raw| {
            files.insert(path, raw);
            Ok(())
        });
    }
    Ok(files)
}

fn load_files(root: &Path, publishing: bool) -> Result<Files, Error> {
    let mut errors = Vec::new();
    let files = scan(&root.join(".diw"), publishing, &mut errors)
        .map_err(|e| Error::Invalid(e.to_string()))?;
    if let Some(first) = errors.first() {
        return Err(Error::Invalid(first.to_string()));
    }
    Ok(files)
}

pub fn load(root: &Path) -> Result<Files, Error> {
    load_files(root, false)
}

pub(super) fn load_installed(root: &Path) -> Result<Files, Error> {
    load_files(root, true)
}

fn check_metadata(raw: &str, errors: &mut Vec<Issue>) {
    // The schema gate has already parsed the TOML. These fields are optional.
    let Ok(values) = toml::from_str::<toml::Table>(raw) else {
        return;
    };
    for field in ["created_with", "migrated_with"] {
        if let Some(value) = values.get(field) {
            if value.as_str().is_none_or(|s| s.trim().is_empty()) {
                errors.push(invalid(
                    "metadata.toml",
                    format!("Expected a nonempty release string for {field}"),
                ));
            }
        }
    }
    for field in ["created_at", "migrated_at"] {
        if let Some(value) = values.get(field) {
            if !value.as_datetime().is_some_and(|d| {
                d.date.is_some()
                    && d.time.is_some()
                    && matches!(
                        d.offset,
                        Some(toml::value::Offset::Z | toml::value::Offset::Custom { minutes: 0 })
                    )
            }) {
                errors.push(invalid(
                    "metadata.toml",
                    format!("Expected a UTC timestamp for {field}"),
                ));
            }
        }
    }
}

pub(in crate::storage) fn check(root: &Path, counts: &mut Counts, errors: &mut Vec<Issue>) {
    let dir = root.join(".diw");
    let files = match scan(&dir, false, errors) {
        Ok(files) => files,
        Err(e) => {
            errors.push(e);
            return;
        }
    };
    check_metadata(&files["metadata.toml"], errors);
    let parsed = parse::inspect(root, &files, errors);
    counts.tasks = parsed.tasks.len();
    counts.groups = parsed.dir.groups.len();
    counts.releases = parsed.dir.releases.len();
    counts.tags = parsed.dir.tags.len();
    let appearance = &parsed.settings.appearance;
    for kind in ["logo", "favicon", "banner", "mascot"] {
        if let Some(path) = appearance.image(kind) {
            if appearance
                .resolve_image(root, kind)
                .is_none_or(|(file, _)| fs::File::open(file).is_err())
            {
                errors.push(invalid(
                    "config.toml",
                    format!(
                        "Missing, unreadable or unsupported appearance.{kind}: {}",
                        path.display()
                    ),
                ));
            }
        }
    }
    for name in ["AGENT.md", ".gitignore"] {
        if let Err(e) = text(&dir, name) {
            errors.push(e);
        }
    }
    collection(&dir, "templates", errors, |path, raw| {
        if raw.lines().next().is_some_and(|s| s.trim_end() == "+++") {
            let doc = Document::parse(&raw).map_err(|e| invalid(&path, e))?;
            toml::from_str::<toml::Table>(doc.header).map_err(|e| invalid(&path, e))?;
        }
        counts.templates += 1;
        Ok(())
    });
}

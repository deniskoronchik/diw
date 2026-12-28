use super::{directory, legacy, Error, Store};
use crate::{
    config::{Appearance, Settings},
    plan::Plan,
};
use serde::Deserialize;
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};
use toml_edit::{value, Document, Item, Table, Value};

mod uploads;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Customization {
    version: String,
    name: String,
    appearance: Appearance,
    #[serde(default)]
    uploads: uploads::Uploads,
}

fn invalid(reason: impl ToString) -> Error {
    Error::Invalid(reason.to_string())
}

fn source(path: &Path) -> Result<Option<String>, Error> {
    if directory::check_path(path)? {
        Ok(Some(fs::read_to_string(path)?))
    } else {
        Ok(None)
    }
}

fn set(raw: &mut String, section: &str, key: &str, text: Option<&str>) -> Result<(), Error> {
    let doc = Document::parse(raw.as_str()).map_err(invalid)?;
    if let Some(item) = doc.get(section).and_then(|table| table.get(key)) {
        let span = item
            .span()
            .ok_or_else(|| invalid(format!("Cannot safely edit {key}.")))?;
        if let Some(text) = text {
            raw.replace_range(span, &Value::from(text).to_string());
            return Ok(());
        }
        // Removing a TOML key through the table API also removes its leading
        // comments. Cut just the assignment, retaining any end-of-line note.
        if doc[section].is_table() {
            let start = raw[..span.start].rfind('\n').map_or(0, |i| i + 1);
            let tail = &raw[span.end..];
            let end = match tail.find(['#', '\n']) {
                Some(i) if tail.as_bytes()[i] == b'#' => span.end + i,
                Some(i) => span.end + i + 1,
                None => raw.len(),
            };
            raw.replace_range(start..end, "");
            return Ok(());
        }
    } else if text.is_none() {
        return Ok(());
    }

    // Let toml_edit insert new keys and handle commas in inline tables.
    let mut doc = doc.into_mut();
    if !doc.contains_key(section) {
        doc[section] = Item::Table(Table::new());
    }
    let table = doc[section]
        .as_table_like_mut()
        .ok_or_else(|| invalid(format!("Expected a {section} table.")))?;
    if let Some(text) = text {
        table.insert(key, value(text));
    } else {
        table.remove(key);
    }
    let mut output = doc.to_string();
    if raw.contains("\r\n") {
        output = output.replace("\r\n", "\n").replace('\n', "\r\n");
    }
    if !raw.is_empty() && !raw.ends_with('\n') {
        output.truncate(output.trim_end_matches(['\r', '\n']).len());
    }
    *raw = output;
    Ok(())
}

impl Customization {
    pub const MAX_IMAGE_BYTES: usize = 10 * 1024 * 1024;
    pub const MAX_ENCODED_IMAGE_BYTES: usize = Self::MAX_IMAGE_BYTES.div_ceil(3) * 4;

    fn edit(&mut self, root: &Path, raw: &str, current: &Settings) -> Result<String, Error> {
        let next = &mut self.appearance;
        next.validate().map_err(invalid)?;
        let mut doc = raw.to_owned();
        let name = self.name.trim();
        if name != current.project.name {
            set(
                &mut doc,
                "project",
                "name",
                (!name.is_empty()).then_some(name),
            )?;
        }
        let old = &current.appearance;
        if next.title != old.title {
            set(&mut doc, "appearance", "title", Some(&next.title))?;
        }
        if next.subtitle != old.subtitle {
            set(&mut doc, "appearance", "subtitle", Some(&next.subtitle))?;
        }
        if next.accent != old.accent {
            set(&mut doc, "appearance", "accent", next.accent.as_deref())?;
        }
        for kind in ["logo", "favicon", "banner", "mascot"] {
            if next.image(kind) == old.image(kind) {
                continue;
            }
            if next.image(kind).is_some()
                && next
                    .resolve_image(root, kind)
                    .is_none_or(|(file, _)| fs::File::open(file).is_err())
            {
                return Err(invalid(format!(
                    "Choose a readable {kind} image inside the project."
                )));
            }
            set(
                &mut doc,
                "appearance",
                kind,
                next.image(kind).and_then(Path::to_str),
            )?;
        }
        Ok(doc)
    }
}

#[test]
fn resetting_artwork_keeps_comments_and_other_keys() {
    let mut raw =
        "[appearance]\r\n# Artwork\r\nlogo = 'old.svg' # use SVG\r\n# Other\r\ntitle='Project'"
            .to_owned();
    set(&mut raw, "appearance", "logo", None).unwrap();
    assert_eq!(
        raw,
        "[appearance]\r\n# Artwork\r\n# use SVG\r\n# Other\r\ntitle='Project'"
    );
    let mut inline = "appearance = {logo='logo.svg', title='Title'}\n".to_owned();
    set(&mut inline, "appearance", "logo", None).unwrap();
    let settings = toml::from_str::<Settings>(&inline).unwrap();
    assert_eq!(settings.appearance.title, "Title");
    assert!(settings.appearance.logo.is_none());
}

impl Store {
    pub fn config_path(&self) -> PathBuf {
        if self.directory {
            self.selection.root().join(".diw/config.toml")
        } else {
            self.selection.config.clone()
        }
    }

    pub fn customize(&self, mut change: Customization) -> Result<Plan, Error> {
        self.verify_selection()?;
        let root = self.selection.root();
        let path = self.config_path();
        // Different --plan selections can share one configuration.
        let roadmap = if self.directory {
            None
        } else {
            Some(self.selection.load()?.project.roadmap)
        };
        let _roadmap_lock = roadmap.as_deref().map(legacy::lock_source).transpose()?;
        let mut pending = if self.directory {
            directory::lock(root)?
        } else {
            legacy::lock_source(&path)?
        };
        let current = self.read()?;
        if current.version != change.version
            || roadmap
                .as_ref()
                .is_some_and(|p| p != &current.settings.project.roadmap)
        {
            return Err(Error::Conflict);
        }
        let before = source(&path)?;
        let raw = before.as_deref().unwrap_or_default();
        let copies = change.uploads.copy_into(root, &mut change.appearance)?;
        let edited = change.edit(root, raw, &current.settings)?;
        if edited == raw {
            return Ok(current);
        }
        if self.directory {
            directory::validate_config(root, &edited)?;
        } else {
            toml::from_str::<Settings>(&edited).map_err(invalid)?;
        }
        pending.write_all(edited.as_bytes())?;
        if before.is_some() {
            pending
                .as_file()
                .set_permissions(fs::metadata(&path)?.permissions())?;
        }
        pending.as_file().sync_all()?;
        if self.read()?.version != change.version || source(&path)? != before {
            return Err(Error::Conflict);
        }
        if before.is_some() {
            pending.persist(&path).map_err(|e| e.error)?;
        } else {
            pending.persist_noclobber(&path).map_err(|e| e.error)?;
        }
        copies.commit();
        self.read()
    }
}

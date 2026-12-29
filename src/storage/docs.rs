use super::{directory, legacy, Error, Store};
use crate::config::Appearance;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{ErrorKind, Write},
    path::{Component, Path, PathBuf},
};

#[derive(Serialize)]
pub struct Document {
    version: String,
    content: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DocumentEdit {
    version: String,
    content: String,
}

impl Document {
    fn new(path: &Path, content: String) -> Self {
        let hash = Sha256::new()
            .chain_update(path.as_os_str().as_encoded_bytes())
            .chain_update([0])
            .chain_update(&content);
        Self {
            version: format!("{:x}", hash.finalize()),
            content,
        }
    }
}

struct Folder {
    root: PathBuf,
    roadmap: PathBuf,
}

fn visible(name: &str) -> bool {
    !name.is_empty() && !name.starts_with('.') && !name.contains(['\\', '/', ':', '\0'])
}

fn markdown(path: &Path) -> bool {
    path.extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("md"))
}

fn unavailable() -> Error {
    Error::Invalid("Choose an existing file in the documentation folder.".into())
}

// Check every component, including junctions on Windows. The index and direct
// requests must agree even if the directory contents change after listing.
fn descend(root: &Path, relative: &Path) -> Result<PathBuf, Error> {
    let mut path = root.to_owned();
    for component in relative.components() {
        if component == Component::CurDir {
            continue;
        }
        let Component::Normal(name) = component else {
            return Err(unavailable());
        };
        if !name.to_str().is_some_and(visible) {
            return Err(unavailable());
        }
        path.push(name);
        match path.symlink_metadata() {
            Ok(meta) if directory::linked(&meta) => return Err(unavailable()),
            Ok(_) => {}
            Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {
                return Err(unavailable());
            }
            Err(e) => return Err(e.into()),
        }
    }
    let file = path.canonicalize()?;
    if !file.starts_with(root) || file == root {
        return Err(unavailable());
    }
    Ok(file)
}

impl Folder {
    fn file(&self, name: &str) -> Result<PathBuf, Error> {
        if !name.split('/').all(visible) {
            return Err(unavailable());
        }
        let file = descend(&self.root, Path::new(name))?;
        if !file.is_file() || file == self.roadmap {
            return Err(unavailable());
        }
        Ok(file)
    }

    fn document(&self, name: &str) -> Result<PathBuf, Error> {
        let file = self.file(name)?;
        if !markdown(&file) {
            return Err(unavailable());
        }
        Ok(file)
    }

    fn list(&self) -> Result<Vec<String>, Error> {
        let mut files = Vec::new();
        let mut folders = vec![(self.root.clone(), String::new())];
        while let Some((dir, prefix)) = folders.pop() {
            for entry in fs::read_dir(dir)? {
                let entry = entry?;
                let Ok(name) = entry.file_name().into_string() else {
                    continue;
                };
                if !visible(&name) {
                    continue;
                }
                let meta = entry.metadata()?;
                if directory::linked(&meta) {
                    continue;
                }
                let path = entry.path();
                if meta.is_dir() {
                    folders.push((path, format!("{prefix}{name}/")));
                } else if meta.is_file() && markdown(&path) && path != self.roadmap {
                    files.push(format!("{prefix}{name}"));
                }
            }
        }
        files.sort();
        Ok(files)
    }
}

impl Store {
    fn documentation(&self) -> Result<Folder, Error> {
        let project = self.settings()?.project;
        let docs = project.docs.ok_or_else(|| {
            Error::Invalid(
                "Set project.docs in the project configuration to enable documentation.".into(),
            )
        })?;
        let root = descend(&self.selection.root().canonicalize()?, &docs)
            .ok()
            .filter(|dir| dir.is_dir())
            .ok_or_else(|| {
                Error::Invalid(format!(
                    "Check project.docs ({}) and choose an existing subfolder inside the project.",
                    docs.display()
                ))
            })?;
        Ok(Folder {
            root,
            roadmap: project.roadmap.canonicalize()?,
        })
    }

    pub fn documents(&self) -> Result<Vec<String>, Error> {
        self.documentation()?.list()
    }

    pub fn document_image(&self, name: &str) -> Option<(PathBuf, &'static str)> {
        let file = self.documentation().ok()?.file(name).ok()?;
        let mime = Appearance::image_type(&file)?;
        Some((file, mime))
    }

    pub fn document(&self, name: &str) -> Result<Document, Error> {
        let path = self.documentation()?.document(name)?;
        Ok(Document::new(&path, fs::read_to_string(&path)?))
    }

    pub fn edit_document(&self, name: &str, edit: DocumentEdit) -> Result<Document, Error> {
        let path = self.documentation()?.document(name)?;
        let mut pending = legacy::lock_source(&path)?;
        let current = Document::new(&path, fs::read_to_string(&path)?);
        if current.version != edit.version {
            return Err(Error::Conflict);
        }
        // Textareas normalize newlines to LF. Keep the file's line ending style.
        let mut content = edit.content.replace("\r\n", "\n");
        if current.content.contains("\r\n") {
            content = content.replace('\n', "\r\n");
        }
        pending.write_all(content.as_bytes())?;
        pending
            .as_file()
            .set_permissions(fs::metadata(&path)?.permissions())?;
        pending.as_file().sync_all()?;
        if self.documentation()?.document(name)? != path
            || fs::read_to_string(&path)? != current.content
        {
            return Err(Error::Conflict);
        }
        pending.persist(&path).map_err(|e| e.error)?;
        Ok(Document::new(&path, content))
    }
}

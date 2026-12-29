use super::{check_path, load, load_installed, parse, present, revision, Error, Files};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};
use tempfile::{Builder, NamedTempFile};

pub(super) fn initial_files(root: &Path) -> Files {
    let now = chrono::DateTime::<chrono::Utc>::from(std::time::SystemTime::now())
        .to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
    let name = root.file_name().and_then(|n| n.to_str()).unwrap_or("diw");
    Files::from([
        ("metadata.toml".into(),format!("schema_version = 1\ncreated_with = \"{}\"\ncreated_at = {now}\n",env!("DIW_VERSION"))),
        ("config.toml".into(),format!("[project]\nname = {}\nprefix = \"TASK\"\n# docs = \"docs\"  # Markdown folder relative to the project root\n\n[release]\nblocking_priorities = [\"P0\"]\n",toml_edit::Value::from(name)))
    ])
}

pub fn initialize(root: &Path) -> Result<(), Error> {
    fs::create_dir_all(root)?;
    if present(root)? {
        parse::project(root, &load(root)?)?;
        println!("Kept {}", root.join(".diw").display());
        return Ok(());
    }
    let files = initial_files(root);
    install(root, &files, None, || Ok(()))?;
    println!("Created {}", root.join(".diw").display());
    Ok(())
}

fn write_new(path: &Path, bytes: &[u8]) -> Result<(), Error> {
    let mut file = fs::File::create_new(path)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    Ok(())
}

fn publish_file(dir: &Path, path: &str, data: &str) -> Result<(), Error> {
    let dest = dir.join(path);
    let parent = dest.parent().unwrap();
    if !check_path(parent)? {
        fs::create_dir(parent)?
    }
    if check_path(&dest)? {
        if fs::read(&dest)? == data.as_bytes() {
            return Ok(());
        }
        return Err(Error::Conflict);
    }
    let mut temp = NamedTempFile::new_in(dir)?;
    temp.write_all(data.as_bytes())?;
    temp.as_file().sync_all()?;
    temp.persist_noclobber(dest)
        .map_err(|e| Error::Io(e.error))?;
    Ok(())
}

fn publish(
    root: &Path,
    files: &Files,
    check_source: impl Fn() -> Result<(), Error>,
) -> Result<(), Error> {
    let dir = root.join(".diw");
    check_path(&dir)?;
    for (name, data) in files {
        if name != "metadata.toml" {
            publish_file(&dir, name, data)?;
        }
    }
    if !check_path(&dir.join(".gitignore"))? {
        publish_file(
            &dir,
            ".gitignore",
            "/.cache/\n/.write.lock\n/.installing\n/.tmp*\n",
        )?;
    }
    check_source()?;
    publish_file(&dir, "metadata.toml", &files["metadata.toml"])?;
    let installed = load_installed(root)?;
    if &installed != files {
        return Err(Error::Conflict);
    }
    parse::project(root, &installed)?;
    fs::remove_file(dir.join(".installing"))?;
    Ok(())
}

pub(super) fn install(
    root: &Path,
    files: &Files,
    source: Option<(&str, Option<&str>)>,
    check_source: impl Fn() -> Result<(), Error>,
) -> Result<Option<PathBuf>, Error> {
    if present(root)? {
        return Err(Error::Invalid(
            "Refusing to overwrite an existing directory project.".into(),
        ));
    }
    parse::project(root, files)?;
    let backup = Builder::new().prefix("diw-recovery-").tempdir()?;
    if let Some((roadmap, config)) = source {
        write_new(&backup.path().join("ROADMAP.md"), roadmap.as_bytes())?;
        if let Some(raw) = config {
            write_new(&backup.path().join("diw.toml"), raw.as_bytes())?
        }
    }
    let stage = backup.path().join("stage");
    for (path, data) in files {
        let dest = stage.join(".diw").join(path);
        fs::create_dir_all(dest.parent().unwrap())?;
        write_new(&dest, data.as_bytes())?;
    }
    let staged = load(&stage)?;
    if staged != *files {
        return Err(Error::Conflict);
    }
    parse::project(root, &staged)?;
    check_source()?;
    if present(root)? {
        return Err(Error::Conflict);
    }
    let dir = root.join(".diw");
    fs::create_dir_all(&dir)?;
    let marker = dir.join(".installing");
    let record = format!("{}\n{}\n", revision(root, files), backup.path().display());
    let mut temp = NamedTempFile::new_in(&dir)?;
    temp.write_all(record.as_bytes())?;
    temp.as_file().sync_all()?;
    temp.persist_noclobber(&marker)
        .map_err(|e| Error::Io(e.error))?;
    if let Err(e) = publish(root, files, check_source) {
        let backup = backup.keep();
        return Err(Error::Invalid(format!(
            "{e}. Installation paused. Check the original files and run diw recover \"{}\".",
            backup.display()
        )));
    }
    Ok(source.map(|_| backup.keep()))
}

pub fn recover(root: &Path, backup: &Path) -> Result<(), Error> {
    let dir = root.join(".diw");
    check_path(&dir)?;
    check_path(&dir.join(".installing"))?;
    let record = fs::read_to_string(dir.join(".installing"))?;
    let files = load(&backup.join("stage"))?;
    parse::project(root, &files)?;
    if record.lines().next() != Some(revision(root, &files).as_str()) {
        return Err(Error::Invalid(
            "The recovery snapshot does not match this installation.".into(),
        ));
    }
    publish(root, &files, || Ok(()))?;
    println!("Recovered {}", dir.display());
    Ok(())
}

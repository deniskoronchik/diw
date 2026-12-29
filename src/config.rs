use serde::{Deserialize, Serialize};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

#[derive(Clone, Default, Deserialize, Serialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    pub project: Project,
    pub appearance: Appearance,
    pub release: Release,
}

#[derive(Clone, Default, Deserialize, Serialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Project {
    pub name: String,
    pub roadmap: PathBuf,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub docs: Option<PathBuf>,
}

#[derive(Clone, Default, Deserialize, Serialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Appearance {
    pub title: String,
    pub subtitle: String,
    pub accent: Option<String>,
    pub logo: Option<PathBuf>,
    pub favicon: Option<PathBuf>,
    pub banner: Option<PathBuf>,
    pub mascot: Option<PathBuf>,
}

impl Appearance {
    pub fn resolve_image(&self, project: &Path, kind: &str) -> Option<(PathBuf, &'static str)> {
        Self::resolve_path(project, self.image(kind)?)
    }

    pub fn resolve_path(project: &Path, path: &Path) -> Option<(PathBuf, &'static str)> {
        if !Self::relative(path) {
            return None;
        }
        let root = project.canonicalize().ok()?;
        let file = root.join(path).canonicalize().ok()?;
        if !file.starts_with(&root) || !file.is_file() {
            return None;
        }
        let mime = Self::image_type(&file)?;
        Some((file, mime))
    }

    pub fn image_type(file: &Path) -> Option<&'static str> {
        Some(
            match file.extension()?.to_str()?.to_ascii_lowercase().as_str() {
                "svg" => "image/svg+xml",
                "png" => "image/png",
                "jpg" | "jpeg" => "image/jpeg",
                "webp" => "image/webp",
                "gif" => "image/gif",
                "ico" => "image/x-icon",
                _ => return None,
            },
        )
    }

    fn relative(path: &Path) -> bool {
        !path.as_os_str().is_empty()
            && path.components().all(|c| {
                matches!(
                    c,
                    std::path::Component::Normal(_) | std::path::Component::CurDir
                )
            })
    }

    pub fn image(&self, name: &str) -> Option<&Path> {
        match name {
            "logo" => self.logo.as_deref(),
            "favicon" => self.favicon.as_deref(),
            "banner" => self.banner.as_deref(),
            "mascot" => self.mascot.as_deref(),
            _ => None,
        }
    }
}

#[derive(Clone, Deserialize, Serialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Release {
    pub exclude_phases: Vec<String>,
    pub blocking_priorities: Vec<String>,
}

impl Default for Release {
    fn default() -> Self {
        Self {
            exclude_phases: Vec::new(),
            blocking_priorities: vec!["P0".into()],
        }
    }
}

/// Keep the selection, not a cached configuration, for long-lived servers.
pub struct Selection {
    pub config: PathBuf,
    pub plan: Option<PathBuf>,
    pub explicit: bool,
}

impl Selection {
    pub fn root(&self) -> &Path {
        self.config.parent().expect("absolute configuration path")
    }

    pub fn load(&self) -> io::Result<Settings> {
        let invalid = |reason: &str| {
            io::Error::new(
                ErrorKind::InvalidData,
                format!("{}: {reason}", self.config.display()),
            )
        };
        let mut settings: Settings = match std::fs::read_to_string(&self.config) {
            Ok(raw) => toml::from_str(&raw).map_err(|e| invalid(&e.to_string()))?,
            Err(e) if !self.explicit && e.kind() == ErrorKind::NotFound => Settings::default(),
            Err(e) => {
                return Err(io::Error::new(
                    e.kind(),
                    format!("{}: {e}", self.config.display()),
                ))
            }
        };
        let root = self.root();
        let project = &mut settings.project;
        if project.name.trim().is_empty() {
            project.name = root
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            if project.name.is_empty() {
                project.name = "diw".into();
            }
        }
        project.roadmap = match &self.plan {
            Some(path) => path.clone(),
            None if project.roadmap.as_os_str().is_empty() => root.join("ROADMAP.md"),
            None => root.join(&project.roadmap),
        };
        // Normalize redundant separators and dot components before computing the version.
        project.roadmap = project.roadmap.components().collect();
        if project.roadmap.file_name().is_none() || project.roadmap == self.config {
            return Err(invalid(
                "Choose a roadmap file distinct from the configuration.",
            ));
        }
        settings.appearance.validate()?;
        if settings
            .release
            .blocking_priorities
            .iter()
            .any(|p| !matches!(p.as_str(), "P0" | "P1" | "P2"))
        {
            return Err(invalid(
                "release.blocking_priorities accepts P0, P1 and P2.",
            ));
        }
        Ok(settings)
    }
}
impl Appearance {
    pub fn validate(&mut self) -> io::Result<()> {
        let invalid = |reason: &str| io::Error::new(ErrorKind::InvalidData, reason.to_owned());
        let appearance = self;
        if appearance.title.trim().is_empty() {
            appearance.title = "Release tracker".into();
        }
        if let Some(color) = &appearance.accent {
            if color.len() != 7
                || !color.starts_with('#')
                || !color[1..].bytes().all(|b| b.is_ascii_hexdigit())
            {
                return Err(invalid("appearance.accent must be a #RRGGBB color."));
            }
        }
        for kind in ["logo", "favicon", "banner", "mascot"] {
            if let Some(path) = appearance.image(kind) {
                if !Self::relative(path) {
                    return Err(invalid(&format!(
                        "appearance.{kind} must be a relative file inside the project."
                    )));
                }
            }
        }
        Ok(())
    }
}

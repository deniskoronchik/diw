use super::{directory, invalid, Appearance, Customization, Error};
use base64::{engine::general_purpose::STANDARD, Engine};
use serde::Deserialize;
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Uploads {
    logo: Option<String>,
    favicon: Option<String>,
    banner: Option<String>,
    mascot: Option<String>,
}

fn extension(bytes: &[u8]) -> Option<&'static str> {
    match bytes {
        [0x89, b'P', b'N', b'G', 13, 10, 26, 10, ..] => Some("png"),
        [0xff, 0xd8, 0xff, ..] => Some("jpg"),
        [b'G', b'I', b'F', b'8', b'7' | b'9', b'a', ..] => Some("gif"),
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => Some("webp"),
        [0, 0, 1, 0, ..] => Some("ico"),
        _ => {
            let xml = std::str::from_utf8(bytes).ok()?;
            let options = roxmltree::ParsingOptions {
                nodes_limit: 100_000,
                ..Default::default()
            };
            let doc = roxmltree::Document::parse_with_options(xml, options).ok()?;
            doc.root_element().has_tag_name("svg").then_some("svg")
        }
    }
}

// Keep new images only once the configuration referring to them is published.
#[derive(Default)]
pub(super) struct Copies(Vec<PathBuf>);

impl Copies {
    pub(super) fn commit(mut self) {
        self.0.clear();
    }
}

impl Drop for Copies {
    fn drop(&mut self) {
        for path in &self.0 {
            let _ = fs::remove_file(path);
        }
    }
}

impl Uploads {
    pub(super) fn copy_into(
        &self,
        root: &Path,
        appearance: &mut Appearance,
    ) -> Result<Copies, Error> {
        let mut copies = Copies::default();
        let folder = root.join(".diw/artwork");
        for (kind, upload, target) in [
            ("logo", &self.logo, &mut appearance.logo),
            ("favicon", &self.favicon, &mut appearance.favicon),
            ("banner", &self.banner, &mut appearance.banner),
            ("mascot", &self.mascot, &mut appearance.mascot),
        ] {
            let Some(data) = upload else { continue };
            if data.len() > Customization::MAX_ENCODED_IMAGE_BYTES {
                return Err(invalid(format!("The {kind} image is too large.")));
            }
            let bytes = STANDARD
                .decode(data)
                .map_err(|_| invalid("Invalid image data."))?;
            if bytes.len() > Customization::MAX_IMAGE_BYTES {
                return Err(invalid(format!("The {kind} image is too large.")));
            }
            let ext =
                extension(&bytes).ok_or_else(|| invalid(format!("Unsupported {kind} image.")))?;
            if copies.0.is_empty() {
                for dir in [root.join(".diw"), folder.clone()] {
                    if !directory::check_path(&dir)? {
                        fs::create_dir(dir)?;
                    }
                }
            }
            // Generate a new name locally. Never accept a destination from the client.
            let mut file = tempfile::Builder::new()
                .prefix(&format!("{kind}-"))
                .suffix(&format!(".{ext}"))
                .tempfile_in(&folder)?;
            file.write_all(&bytes)?;
            file.as_file().sync_all()?;
            let name = file.path().file_name().unwrap().to_string_lossy();
            *target = Some(format!(".diw/artwork/{name}").into());
            copies.0.push(file.keep().map_err(|e| e.error)?.1);
        }
        Ok(copies)
    }
}

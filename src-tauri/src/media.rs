//! Copies of user-chosen images and manuals, kept under `media/`.

use crate::error::{AppError, AppResult};
use serde::Deserialize;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy)]
pub enum Kind {
    GroupImage,
    Boxart,
    Cart,
    Manual,
}

impl Kind {
    fn dir(self) -> &'static str {
        match self {
            Kind::GroupImage => "groups",
            Kind::Boxart => "boxart",
            Kind::Cart => "carts",
            Kind::Manual => "manuals",
        }
    }

    fn extensions(self) -> &'static [&'static str] {
        match self {
            Kind::Manual => &["pdf"],
            _ => &["png", "jpg", "jpeg", "webp", "gif"],
        }
    }
}

/// What to do with one media field when saving.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(tag = "action", rename_all = "lowercase")]
pub enum MediaInput {
    /// Leave the current file as it is.
    #[default]
    Keep,
    /// Remove the current file.
    Clear,
    /// Copy this file into `media/` and use it.
    Set { path: String },
}

/// Copies `src` into `<root>/<kind dir>/<owner_id>-<millis>.<ext>`.
fn import(root: &Path, kind: Kind, owner_id: i64, src: &str) -> AppResult<String> {
    let src = Path::new(src);
    let ext = src
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    if !kind.extensions().contains(&ext.as_str()) {
        return Err(AppError::Invalid(format!(
            "{} is not a supported file. Use one of: {}.",
            src.display(),
            kind.extensions().join(", ")
        )));
    }
    if !src.is_file() {
        return Err(AppError::NotFound(format!("File not found: {}", src.display())));
    }
    let dir = root.join(kind.dir());
    fs::create_dir_all(&dir)?;
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let mut dest = dir.join(format!("{owner_id}-{millis}.{ext}"));
    let mut n = 1;
    while dest.exists() {
        dest = dir.join(format!("{owner_id}-{millis}-{n}.{ext}"));
        n += 1;
    }
    fs::copy(src, &dest)?;
    Ok(dest.to_string_lossy().into_owned())
}

/// Deletes a file, but only if it lies inside the media folder.
fn remove(root: &Path, path: &str) {
    let path = PathBuf::from(path);
    if path.starts_with(root) {
        if let Err(e) = fs::remove_file(&path) {
            if e.kind() != std::io::ErrorKind::NotFound {
                eprintln!("kivotos: could not delete {}: {e}", path.display());
            }
        }
    }
}

/// Tracks media changes made during one database save.
///
/// Files copied in are deleted again if the save fails (the value is dropped
/// without `commit`). Files that were replaced or cleared are deleted only
/// after `commit`.
pub struct MediaTxn<'a> {
    root: &'a Path,
    created: Vec<String>,
    obsolete: Vec<String>,
    committed: bool,
}

impl<'a> MediaTxn<'a> {
    pub fn new(root: &'a Path) -> Self {
        MediaTxn { root, created: vec![], obsolete: vec![], committed: false }
    }

    /// Returns the path to store for the field.
    pub fn apply(
        &mut self,
        kind: Kind,
        owner_id: i64,
        current: Option<String>,
        input: &MediaInput,
    ) -> AppResult<Option<String>> {
        match input {
            MediaInput::Keep => Ok(current),
            MediaInput::Clear => {
                self.discard(current);
                Ok(None)
            }
            MediaInput::Set { path } => {
                let new = import(self.root, kind, owner_id, path)?;
                self.created.push(new.clone());
                self.discard(current);
                Ok(Some(new))
            }
        }
    }

    /// Delete this file once the save is committed.
    pub fn discard(&mut self, path: Option<String>) {
        self.obsolete.extend(path);
    }

    pub fn commit(mut self) {
        self.committed = true;
        for p in &self.obsolete {
            remove(self.root, p);
        }
    }
}

impl Drop for MediaTxn<'_> {
    fn drop(&mut self) {
        if !self.committed {
            for p in &self.created {
                remove(self.root, p);
            }
        }
    }
}

#[cfg(test)]
pub mod test_util {
    use std::path::PathBuf;

    /// A fresh, empty folder for one test.
    pub fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("kivotos-test-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// Writes a small file and returns its path.
    pub fn file(dir: &std::path::Path, name: &str) -> String {
        let p = dir.join(name);
        std::fs::write(&p, b"data").unwrap();
        p.to_string_lossy().into_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::test_util::*;
    use super::*;

    #[test]
    fn set_copies_and_commit_removes_old() {
        let tmp = temp_dir("media-commit");
        let root = tmp.join("media");
        let src = file(&tmp, "Box Art.PNG");

        let mut txn = MediaTxn::new(&root);
        let first = txn.apply(Kind::Boxart, 7, None, &MediaInput::Set { path: src.clone() }).unwrap().unwrap();
        txn.commit();
        assert!(first.starts_with(root.join("boxart").to_str().unwrap()));
        assert!(first.ends_with(".png"));
        assert!(Path::new(&first).is_file());
        assert!(Path::new(&src).is_file(), "original stays");

        let mut txn = MediaTxn::new(&root);
        let second = txn.apply(Kind::Boxart, 7, Some(first.clone()), &MediaInput::Set { path: src }).unwrap().unwrap();
        txn.commit();
        assert_ne!(first, second);
        assert!(!Path::new(&first).exists());
        assert!(Path::new(&second).is_file());
    }

    #[test]
    fn drop_without_commit_rolls_back() {
        let tmp = temp_dir("media-rollback");
        let root = tmp.join("media");
        let old = file(&tmp, "old.png"); // outside root: never deleted
        let src = file(&tmp, "new.pdf");

        let new = {
            let mut txn = MediaTxn::new(&root);
            txn.apply(Kind::Manual, 1, Some(old.clone()), &MediaInput::Set { path: src }).unwrap().unwrap()
        };
        assert!(!Path::new(&new).exists());
        assert!(Path::new(&old).exists());
    }

    #[test]
    fn rejects_wrong_type_and_missing_file() {
        let tmp = temp_dir("media-reject");
        let root = tmp.join("media");
        let pdf = file(&tmp, "manual.pdf");
        let mut txn = MediaTxn::new(&root);
        assert!(txn.apply(Kind::Boxart, 1, None, &MediaInput::Set { path: pdf }).is_err());
        assert!(txn.apply(Kind::Manual, 1, None, &MediaInput::Set { path: "/nope.pdf".into() }).is_err());
        assert_eq!(txn.apply(Kind::Cart, 1, Some("x".into()), &MediaInput::Keep).unwrap().as_deref(), Some("x"));
        assert_eq!(txn.apply(Kind::Cart, 1, Some("x".into()), &MediaInput::Clear).unwrap(), None);
    }
}

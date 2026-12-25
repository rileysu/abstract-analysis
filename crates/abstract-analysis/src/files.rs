//! Chooses the files to measure and reads them.

use std::{
    fs::{self, File},
    io::{BufRead, BufReader, Read},
    path::{Path, PathBuf},
};

use ignore::{
    WalkBuilder,
    gitignore::{Gitignore, GitignoreBuilder},
};

use crate::{Error, language::Language};

/// A file in a supported language.
pub(crate) struct SourceFile {
    /// Relative to the directory that is measured.
    pub(crate) path: PathBuf,
    pub(crate) language: Language,
    pub(crate) content: Vec<u8>,
}

/// Every file in a supported language under `root` that no `.gitignore`
/// or `exclude` pattern excludes, without following symlinks. They are in the
/// order of their paths.
pub(crate) fn select(
    root: &Path,
    repo: Option<&Path>,
    exclude: &[String],
) -> Result<Vec<SourceFile>, Error> {
    let exclude = matcher(root, exclude)?;
    let measured = root.to_owned();
    // In a git repo, the walk goes from its top down to `root`, so that the
    // `.gitignore` files on the way apply to `root` itself too, as in git.
    // Outside one, nothing above `root` applies.
    let walk = WalkBuilder::new(repo.unwrap_or(root))
        // Only `.gitignore` files decide, and hidden files count.
        .hidden(false)
        .ignore(false)
        .git_global(false)
        .git_exclude(false)
        .parents(false)
        .require_git(repo.is_some())
        // A sum of fractions depends on the order in its last digits.
        .sort_by_file_path(Path::cmp)
        .filter_entry(move |entry| {
            // Also when `root` is inside it. The walk never asks about its own top,
            // so a working tree that is itself inside a `.git` is measured.
            if entry.file_name() == ".git" {
                return false;
            }
            let path = entry.path();
            if measured.starts_with(path) {
                return true;
            }
            let is_dir = entry.file_type().is_some_and(|kind| kind.is_dir());
            path.starts_with(&measured) && !exclude.matched(path, is_dir).is_ignore()
        })
        .build();
    let mut files = Vec::new();
    for entry in walk {
        let entry = entry?;
        let Some(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_dir() {
            check_gitignore(entry.path())?;
        }
        if !kind.is_file() {
            continue;
        }
        let Some(language) = language(entry.path())? else {
            continue;
        };
        let content =
            fs::read(entry.path()).map_err(|source| Error::unreadable(entry.path(), source))?;
        files.push(SourceFile {
            path: entry
                .path()
                .strip_prefix(root)
                .expect("the walk stays under its root")
                .to_owned(),
            language,
            content,
        });
    }
    Ok(files)
}

/// The language of a file, from its extension, or from its `#!` line when it
/// has none.
fn language(path: &Path) -> Result<Option<Language>, Error> {
    if let Some(extension) = path.extension() {
        return Ok(Language::of_extension(extension));
    }
    // Longer than any `#!` line that a system runs.
    const LONGEST: u64 = 4096;
    let mut line = Vec::new();
    File::open(path)
        .and_then(|file| BufReader::new(file.take(LONGEST)).read_until(b'\n', &mut line))
        .map_err(|source| Error::unreadable(path, source))?;
    Ok(Language::of_shebang(&line))
}

/// The patterns as one `.gitignore` at `root` would hold them.
fn matcher(root: &Path, patterns: &[String]) -> Result<Gitignore, Error> {
    let mut builder = GitignoreBuilder::new(root);
    for pattern in patterns {
        builder.add_line(None, pattern).map_err(Error::Exclude)?;
    }
    builder.build().map_err(Error::Exclude)
}

/// The walk skips a `.gitignore` it cannot open without saying so, which would
/// change which files are measured.
fn check_gitignore(directory: &Path) -> Result<(), Error> {
    let path = directory.join(".gitignore");
    if path.is_file() {
        File::open(&path).map_err(|source| Error::unreadable(&path, source))?;
    }
    Ok(())
}

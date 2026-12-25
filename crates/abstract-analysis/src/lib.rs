//! Measures a repo with metrics that are defined the same way in every language.
//!
//! [`measure`] takes a directory and returns a [`Report`], in which each metric
//! is a value with evidence, no value, or withheld.

mod config;
mod files;
mod git;
mod language;
mod measures;
mod metrics;
mod parse;
mod report;

use std::{
    collections::BTreeMap,
    io,
    path::{Path, PathBuf},
};

pub use config::Config;
pub use language::Language;
pub use metrics::Metric;
pub use report::{
    Evidence, EvidenceKey, Figure, FigureKind, LanguageReport, LineRange, Measured, Metrics,
    NoValueReason, Outcome, ParseErrorLocation, Place, Places, Report, Revision,
};

use measures::{FileMeasures, LanguageMeasures};
use parse::ParsedFile;

/// Measures the supported files under `dir`.
pub fn measure(dir: &Path, config: &Config) -> Result<Report, Error> {
    // Finding the git repo above the directory needs its absolute path.
    let root = dir
        .canonicalize()
        .map_err(|source| Error::unreadable(dir, source))?;
    if !root.is_dir() {
        return Err(Error::NotADirectory(dir.to_owned()));
    }
    let repo = git::repo_root(&root);
    let revision = match repo {
        Some(repo) => git::revision(repo)?,
        None => Revision::default(),
    };
    let mut languages: BTreeMap<Language, LanguageMeasures> = BTreeMap::new();
    for source in files::select(&root, repo, &config.exclude)? {
        let measures = languages
            .entry(source.language)
            .or_insert_with(|| Ok(Vec::new()));
        match ParsedFile::check(source, config.known_exceptions) {
            Ok(file) => {
                if let Ok(files) = measures {
                    files.push(FileMeasures::of(&file));
                }
            }
            Err(found) => match measures {
                Ok(_) => *measures = Err(found),
                Err(errors) => errors.extend(found),
            },
        }
    }
    Ok(Report::new(revision, config.clone(), &languages))
}

/// Why a directory could not be measured.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("cannot read {}: {source}", path.display())]
    Unreadable { path: PathBuf, source: io::Error },
    /// Its message names the path.
    #[error("cannot read the files: {0}")]
    Walk(#[from] ignore::Error),
    #[error("{} is not a directory", .0.display())]
    NotADirectory(PathBuf),
    /// Its message names the pattern.
    #[error("invalid exclude: {0}")]
    Exclude(ignore::Error),
    #[error("git failed: {0}")]
    Git(String),
}

impl Error {
    fn unreadable(path: &Path, source: io::Error) -> Self {
        Self::Unreadable {
            path: path.to_owned(),
            source,
        }
    }
}

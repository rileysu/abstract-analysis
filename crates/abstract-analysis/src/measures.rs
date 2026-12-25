//! Numbers computed for one file or function, from which metrics are built.

pub(crate) mod sloc;

#[cfg(test)]
mod cases;

use std::path::PathBuf;

use crate::parse::ParsedFile;

/// The measures of one file.
pub(crate) struct FileMeasures {
    pub(crate) path: PathBuf,
    /// All lines of the file, whatever they hold.
    pub(crate) lines: usize,
    pub(crate) sloc: usize,
}

impl FileMeasures {
    pub(crate) fn of(file: &ParsedFile) -> Self {
        Self {
            path: file.path().to_owned(),
            lines: file.source().split_inclusive(|byte| *byte == b'\n').count(),
            sloc: sloc::source_lines(file).len(),
        }
    }
}

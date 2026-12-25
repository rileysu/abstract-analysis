//! Numbers computed for one file or function, from which metrics are built.

pub(crate) mod sloc;

#[cfg(test)]
mod cases;

use std::path::PathBuf;

use vec1::Vec1;

use crate::{parse::ParsedFile, report::ParseErrorLocation};

/// The measures of each file of one language, or the parse errors that stop
/// them.
pub(crate) type LanguageMeasures = Result<Vec<FileMeasures>, Vec1<ParseErrorLocation>>;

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

//! Numbers reported to the user, each one built from measures.

mod sloc;

use serde::Serialize;
use strum::EnumIter;

use crate::{measures::FileMeasures, report::Outcome};

/// A number reported for a repo or one language in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, EnumIter, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Metric {
    Sloc,
}

impl Metric {
    /// Rises when a change to the definition changes values already stored.
    pub(crate) fn definition_version(self) -> u32 {
        match self {
            Self::Sloc => sloc::DEFINITION_VERSION,
        }
    }

    /// The metric over some files, such as those of one language or all of them.
    pub(crate) fn compute(self, files: &[&FileMeasures]) -> Outcome {
        match self {
            Self::Sloc => sloc::compute(files),
        }
    }
}

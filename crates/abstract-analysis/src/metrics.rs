//! Numbers reported to the user, each one built from measures.

mod comment_ratio;
mod erosion;
mod long_function_share;
mod sloc;

use serde::Serialize;
use strum::EnumIter;

use crate::{
    measures::FileMeasures,
    report::{Evidence, Measured, NoValueReason, Outcome},
};

/// A number reported for a repo or one language in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, EnumIter, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Metric {
    Sloc,
    CommentRatio,
    Erosion,
    LongFunctionShare,
}

impl Metric {
    /// Rises when a change to the definition changes values already stored.
    pub(crate) fn definition_version(self) -> u32 {
        match self {
            Self::Sloc => sloc::DEFINITION_VERSION,
            Self::CommentRatio => comment_ratio::DEFINITION_VERSION,
            Self::Erosion => erosion::DEFINITION_VERSION,
            Self::LongFunctionShare => long_function_share::DEFINITION_VERSION,
        }
    }

    /// The metric over some files, such as those of one language or all of them.
    pub(crate) fn compute(self, files: &[&FileMeasures]) -> Outcome {
        match self {
            Self::Sloc => sloc::compute(files),
            Self::CommentRatio => comment_ratio::compute(files),
            Self::Erosion => erosion::compute(files),
            Self::LongFunctionShare => long_function_share::compute(files),
        }
    }
}

/// The outcome of a metric that is a ratio over some files, with their SLOC and
/// number of functions beside it.
fn ratio(
    files: &[&FileMeasures],
    numerator: usize,
    denominator: usize,
    evidence: Vec<Evidence>,
) -> Outcome {
    real_ratio(files, numerator as f64, denominator as f64, evidence)
}

/// As [`ratio`], for sums that are not whole numbers.
fn real_ratio(
    files: &[&FileMeasures],
    numerator: f64,
    denominator: f64,
    evidence: Vec<Evidence>,
) -> Outcome {
    if denominator == 0.0 {
        return Outcome::NoValue(NoValueReason::ZeroDenominator);
    }
    Outcome::Value(Measured {
        number: numerator / denominator,
        sloc: files.iter().map(|file| file.sloc).sum(),
        functions: Some(files.iter().map(|file| file.functions.len()).sum()),
        evidence,
    })
}

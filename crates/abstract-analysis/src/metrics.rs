//! Numbers reported to the user, each one built from measures.

mod cognitive_complexity_share;
mod comment_ratio;
mod erosion;
mod long_function_share;
mod sloc;

use std::cmp::Reverse;

use serde::Serialize;
use strum::EnumIter;
use vec1::vec1;

use crate::{
    measures::{FileMeasures, Function},
    report::{Evidence, EvidenceKey, Figure, Measured, NoValueReason, Outcome, Place},
};

/// A number reported for a repo or one language in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, EnumIter, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Metric {
    Sloc,
    CommentRatio,
    Erosion,
    LongFunctionShare,
    CognitiveComplexityShare,
}

impl Metric {
    /// Rises when a change to the definition changes values already stored.
    pub(crate) fn definition_version(self) -> u32 {
        match self {
            Self::Sloc => sloc::DEFINITION_VERSION,
            Self::CommentRatio => comment_ratio::DEFINITION_VERSION,
            Self::Erosion => erosion::DEFINITION_VERSION,
            Self::LongFunctionShare => long_function_share::DEFINITION_VERSION,
            Self::CognitiveComplexityShare => cognitive_complexity_share::DEFINITION_VERSION,
        }
    }

    /// The metric over some files, such as those of one language or all of them.
    pub(crate) fn compute(self, files: &[&FileMeasures]) -> Outcome {
        match self {
            Self::Sloc => sloc::compute(files),
            Self::CommentRatio => comment_ratio::compute(files),
            Self::Erosion => erosion::compute(files),
            Self::LongFunctionShare => long_function_share::compute(files),
            Self::CognitiveComplexityShare => cognitive_complexity_share::compute(files),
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

/// The share of function SLOC that is in functions whose measure is above the
/// limit, explained by those functions, highest first.
fn share_above(
    files: &[&FileMeasures],
    limit: usize,
    measure: fn(&Function) -> usize,
    figures: fn(&Function) -> Vec<Figure>,
) -> Outcome {
    let functions = files
        .iter()
        .flat_map(|file| file.functions.iter().map(move |function| (*file, function)));
    let all = functions.clone().map(|(_, function)| function.sloc).sum();
    let mut above: Vec<_> = functions
        .filter(|(_, function)| measure(function) > limit)
        .collect();
    above.sort_by_key(|(file, function)| {
        (Reverse(measure(function)), &file.path, function.lines.start)
    });
    let in_above = above.iter().map(|(_, function)| function.sloc).sum();
    let evidence = above
        .into_iter()
        .map(|(file, function)| function_evidence(file, function, figures(function)))
        .collect();
    ratio(files, in_above, all, evidence)
}

/// A function as evidence, with the figures that matter there.
fn function_evidence(file: &FileMeasures, function: &Function, figures: Vec<Figure>) -> Evidence {
    Evidence {
        key: EvidenceKey::Function {
            path: file.path.clone(),
            name: function.name.clone(),
        },
        places: vec1![Place {
            path: file.path.clone(),
            lines: function.lines,
            function: Some(function.name.clone()),
        }],
        figures,
    }
}

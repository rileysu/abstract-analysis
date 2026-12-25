//! What a measurement returns, and the shape of its JSON.

use std::{collections::BTreeMap, path::PathBuf};

use serde::Serialize;
use strum::IntoEnumIterator;
use vec1::Vec1;

use crate::{language::Language, measures::FileMeasures, metrics::Metric};

/// Rises when a field of the JSON is removed or changes meaning.
const SCHEMA_VERSION: u32 = 1;

/// The metrics of one directory. It holds no timestamp, so the same code and
/// config give the same report.
#[derive(Debug, Serialize)]
pub struct Report {
    pub schema_version: u32,
    pub tool_version: &'static str,
    pub definition_versions: BTreeMap<Metric, u32>,
    #[serde(flatten)]
    pub revision: Revision,
    /// Only the languages that have files.
    pub languages: BTreeMap<Language, LanguageReport>,
    /// All code of every language together.
    pub combined: Metrics,
}

impl Report {
    pub(crate) fn new(
        revision: Revision,
        languages: &BTreeMap<Language, Vec<FileMeasures>>,
    ) -> Self {
        let all: Vec<_> = languages.values().flatten().collect();
        Self {
            schema_version: SCHEMA_VERSION,
            tool_version: env!("CARGO_PKG_VERSION"),
            definition_versions: Metric::iter()
                .map(|metric| (metric, metric.definition_version()))
                .collect(),
            revision,
            languages: languages
                .iter()
                .map(|(language, files)| {
                    (*language, Metrics::of(&files.iter().collect::<Vec<_>>()))
                })
                .collect(),
            combined: Metrics::of(&all),
        }
    }
}

/// The version of the code that was measured. Both are `None` outside a git
/// repo.
#[derive(Debug, Default, Serialize)]
pub struct Revision {
    /// `None` also in a repo with no commit.
    pub commit: Option<String>,
    pub uncommitted_changes: Option<bool>,
}

/// An outcome for every metric.
#[derive(Debug, Serialize)]
pub struct Metrics(BTreeMap<Metric, Outcome>);

/// The part of a report about one language.
pub type LanguageReport = Metrics;

impl Metrics {
    fn of(files: &[&FileMeasures]) -> Self {
        Self(
            Metric::iter()
                .map(|metric| (metric, metric.compute(files)))
                .collect(),
        )
    }

    pub fn get(&self, metric: Metric) -> &Outcome {
        &self.0[&metric]
    }

    pub fn iter(&self) -> impl Iterator<Item = (Metric, &Outcome)> {
        self.0.iter().map(|(metric, outcome)| (*metric, outcome))
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Value(Measured),
    /// The metric is a ratio whose denominator is 0.
    NoValue(NoValueReason),
    /// Parse errors could change the value.
    Withheld(Vec<ParseErrorLocation>),
}

#[derive(Debug, Serialize)]
pub struct Measured {
    pub number: f64,
    pub sloc: usize,
    /// Given beside a ratio.
    pub functions: Option<usize>,
    /// What explains the number, in the metric's order.
    pub evidence: Vec<Evidence>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum NoValueReason {
    ZeroDenominator,
}

#[derive(Debug, Serialize)]
pub struct ParseErrorLocation {
    pub path: PathBuf,
    pub line: usize,
}

/// Places in the code, with the figures that matter there.
#[derive(Debug, Serialize)]
pub struct Evidence {
    /// Identifies the evidence across revisions.
    pub key: EvidenceKey,
    pub places: Places,
    pub figures: Vec<Figure>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceKey {
    File(PathBuf),
    /// The name is unique within its file.
    Function {
        path: PathBuf,
        name: String,
    },
}

/// Never empty.
pub type Places = Vec1<Place>;

#[derive(Debug, Serialize)]
pub struct Place {
    /// Relative to the directory that is measured.
    pub path: PathBuf,
    pub lines: LineRange,
    pub function: Option<String>,
}

/// Lines numbered from 1, including both ends.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct LineRange {
    pub start: usize,
    pub end: usize,
}

#[derive(Debug, Serialize)]
pub struct Figure {
    pub kind: FigureKind,
    pub value: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FigureKind {
    Sloc,
    CommentLines,
    Cc,
    CognitiveComplexity,
}

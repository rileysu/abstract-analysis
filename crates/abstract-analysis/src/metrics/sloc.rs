//! Source lines of code, explained by the files that hold them.

use std::cmp::Reverse;

use vec1::vec1;

use crate::{
    measures::FileMeasures,
    report::{Evidence, EvidenceKey, Figure, FigureKind, LineRange, Measured, Outcome, Place},
};

pub(super) const DEFINITION_VERSION: u32 = 1;

pub(super) fn compute(files: &[&FileMeasures]) -> Outcome {
    let sloc = files.iter().map(|file| file.sloc).sum::<usize>();
    // A file with no source line explains nothing.
    let mut explaining: Vec<_> = files.iter().filter(|file| file.sloc > 0).collect();
    explaining.sort_by_key(|file| (Reverse(file.sloc), &file.path));
    Outcome::Value(Measured {
        number: sloc as f64,
        sloc,
        functions: None,
        evidence: explaining.into_iter().map(|file| evidence(file)).collect(),
    })
}

fn evidence(file: &FileMeasures) -> Evidence {
    Evidence {
        key: EvidenceKey::File(file.path.clone()),
        places: vec1![Place {
            path: file.path.clone(),
            lines: LineRange {
                start: 1,
                end: file.lines,
            },
            function: None,
        }],
        figures: vec![Figure {
            kind: FigureKind::Sloc,
            value: file.sloc as f64,
        }],
    }
}

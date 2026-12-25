//! Comment lines over SLOC, explained by both figures of each file.

use std::cmp::Reverse;

use vec1::vec1;

use crate::{
    measures::FileMeasures,
    report::{Evidence, EvidenceKey, Figure, FigureKind, Outcome},
};

pub(super) const DEFINITION_VERSION: u32 = 1;

pub(super) fn compute(files: &[&FileMeasures]) -> Outcome {
    let comment_lines = files.iter().map(|file| file.comment_lines).sum();
    let sloc = files.iter().map(|file| file.sloc).sum();
    // A file with neither kind of line explains nothing.
    let mut explaining: Vec<_> = files
        .iter()
        .filter(|file| file.comment_lines > 0 || file.sloc > 0)
        .collect();
    explaining.sort_by_key(|file| (Reverse(file.comment_lines), &file.path));
    let evidence = explaining.into_iter().map(|file| evidence(file)).collect();
    super::ratio(files, comment_lines, sloc, evidence)
}

fn evidence(file: &FileMeasures) -> Evidence {
    Evidence {
        key: EvidenceKey::File(file.path.clone()),
        places: vec1![file.place()],
        figures: vec![
            Figure {
                kind: FigureKind::CommentLines,
                value: file.comment_lines as f64,
            },
            Figure {
                kind: FigureKind::Sloc,
                value: file.sloc as f64,
            },
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::report::{FigureKind, NoValueReason};

    fn file(path: &str, sloc: usize, comment_lines: usize) -> FileMeasures {
        FileMeasures {
            path: path.into(),
            lines: sloc + comment_lines,
            sloc,
            comment_lines,
            functions: Vec::new(),
        }
    }

    fn ratio(files: &[FileMeasures]) -> Outcome {
        compute(&files.iter().collect::<Vec<_>>())
    }

    #[test]
    fn is_the_comment_lines_of_all_files_over_their_sloc_and_can_go_above_1() {
        let Outcome::Value(measured) = ratio(&[file("a", 1, 5), file("b", 3, 1)]) else {
            panic!("no value");
        };

        assert_eq!(measured.number, 1.5);
        assert_eq!(measured.sloc, 4);
        assert_eq!(measured.functions, Some(0));
    }

    #[test]
    fn is_explained_by_every_file_with_a_line_that_counts_most_comment_lines_first() {
        let Outcome::Value(measured) = ratio(&[file("a", 2, 0), file("b", 0, 3), file("c", 0, 0)])
        else {
            panic!("no value");
        };

        let explained: Vec<_> = measured
            .evidence
            .iter()
            .map(|evidence| {
                let figures: Vec<_> = evidence
                    .figures
                    .iter()
                    .map(|figure| (figure.kind, figure.value))
                    .collect();
                (evidence.places[0].path.to_str().unwrap(), figures)
            })
            .collect();
        let figures = |comment_lines, sloc| {
            vec![
                (FigureKind::CommentLines, comment_lines),
                (FigureKind::Sloc, sloc),
            ]
        };
        assert_eq!(
            explained,
            [("b", figures(3.0, 0.0)), ("a", figures(0.0, 2.0))]
        );
    }

    #[test]
    fn has_no_value_without_source_lines() {
        assert!(matches!(
            ratio(&[file("a", 0, 2)]),
            Outcome::NoValue(NoValueReason::ZeroDenominator)
        ));
    }
}

//! The share of function SLOC that is in long functions, explained by those
//! functions.

use crate::{
    measures::FileMeasures,
    report::{Figure, FigureKind, Outcome},
};

pub(super) const DEFINITION_VERSION: u32 = 1;

/// A function is long above this many SLOC.
const LIMIT: usize = 60;

pub(super) fn compute(files: &[&FileMeasures]) -> Outcome {
    super::share_above(
        files,
        LIMIT,
        |function| function.sloc,
        |function| {
            vec![Figure {
                kind: FigureKind::Sloc,
                value: function.sloc as f64,
            }]
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        measures::Function,
        report::{LineRange, NoValueReason},
    };

    fn file(path: &str, functions: &[(&str, usize)]) -> FileMeasures {
        FileMeasures {
            path: path.into(),
            lines: 500,
            sloc: 500,
            comment_lines: 0,
            functions: functions
                .iter()
                .enumerate()
                .map(|(index, (name, sloc))| Function {
                    name: (*name).to_owned(),
                    lines: LineRange {
                        start: index + 1,
                        end: index + 1,
                    },
                    sloc: *sloc,
                    cc: 1,
                    is_lookup: false,
                    cognitive_complexity: 0,
                })
                .collect(),
        }
    }

    fn share(files: &[FileMeasures]) -> Outcome {
        compute(&files.iter().collect::<Vec<_>>())
    }

    #[test]
    fn is_the_sloc_of_functions_above_60_over_the_sloc_of_all_functions() {
        let files = [
            file("a", &[("at_limit", 60), ("above", 61)]),
            file("b", &[("short", 79)]),
        ];

        let Outcome::Value(measured) = share(&files) else {
            panic!("no value");
        };

        assert_eq!(measured.number, 0.7);
        assert_eq!(measured.sloc, 1000);
        assert_eq!(measured.functions, Some(3));
    }

    #[test]
    fn is_explained_by_the_long_functions_longest_first_then_in_file_order() {
        let files = [
            file("b", &[("tie_b", 70)]),
            file("a", &[("short", 3), ("tie_1", 70), ("tie_2", 70)]),
            file("c", &[("longest", 90)]),
        ];

        let Outcome::Value(measured) = share(&files) else {
            panic!("no value");
        };

        let explained: Vec<_> = measured
            .evidence
            .iter()
            .map(|evidence| evidence.places[0].function.as_deref().unwrap())
            .collect();
        assert_eq!(explained, ["longest", "tie_1", "tie_2", "tie_b"]);
    }

    #[test]
    fn has_no_value_without_source_lines_in_functions() {
        for functions in [&[][..], &[("empty", 0)]] {
            assert!(matches!(
                share(&[file("a", functions)]),
                Outcome::NoValue(NoValueReason::ZeroDenominator)
            ));
        }
    }
}

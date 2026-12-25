//! The share of function SLOC that is in functions with high Cognitive
//! Complexity, explained by those functions.

use crate::{
    measures::FileMeasures,
    report::{Figure, FigureKind, Outcome},
};

pub(super) const DEFINITION_VERSION: u32 = 1;

/// A function is too complex above this Cognitive Complexity.
const LIMIT: usize = 15;

pub(super) fn compute(files: &[&FileMeasures]) -> Outcome {
    super::share_above(
        files,
        LIMIT,
        |function| function.cognitive_complexity,
        |function| {
            vec![
                Figure {
                    kind: FigureKind::CognitiveComplexity,
                    value: function.cognitive_complexity as f64,
                },
                Figure {
                    kind: FigureKind::Sloc,
                    value: function.sloc as f64,
                },
            ]
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        measures::Function,
        report::{FigureKind, LineRange, NoValueReason},
    };

    /// Functions by name, Cognitive Complexity and SLOC.
    fn file(path: &str, functions: &[(&str, usize, usize)]) -> FileMeasures {
        FileMeasures {
            path: path.into(),
            lines: 500,
            sloc: 500,
            comment_lines: 0,
            functions: functions
                .iter()
                .enumerate()
                .map(|(index, (name, cognitive_complexity, sloc))| Function {
                    name: (*name).to_owned(),
                    lines: LineRange {
                        start: index + 1,
                        end: index + 1,
                    },
                    sloc: *sloc,
                    cc: 1,
                    is_lookup: false,
                    cognitive_complexity: *cognitive_complexity,
                })
                .collect(),
        }
    }

    fn share(files: &[FileMeasures]) -> Outcome {
        compute(&files.iter().collect::<Vec<_>>())
    }

    #[test]
    fn is_the_sloc_of_functions_above_15_over_the_sloc_of_all_functions() {
        let files = [
            file("a", &[("at_limit", 15, 60), ("above", 16, 30)]),
            file("b", &[("simple", 0, 30)]),
        ];

        let Outcome::Value(measured) = share(&files) else {
            panic!("no value");
        };

        assert_eq!(measured.number, 0.25);
        assert_eq!(measured.sloc, 1000);
        assert_eq!(measured.functions, Some(3));
    }

    #[test]
    fn is_explained_by_those_functions_highest_first_then_in_file_order() {
        let files = [
            file("b", &[("tie_b", 20, 1)]),
            file("a", &[("low", 3, 90), ("tie_1", 20, 9), ("tie_2", 20, 5)]),
            file("c", &[("highest", 30, 2)]),
        ];

        let Outcome::Value(measured) = share(&files) else {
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
                (evidence.places[0].function.as_deref().unwrap(), figures)
            })
            .collect();
        let figures = |cognitive_complexity, sloc| {
            vec![
                (FigureKind::CognitiveComplexity, cognitive_complexity),
                (FigureKind::Sloc, sloc),
            ]
        };
        assert_eq!(
            explained,
            [
                ("highest", figures(30.0, 2.0)),
                ("tie_1", figures(20.0, 9.0)),
                ("tie_2", figures(20.0, 5.0)),
                ("tie_b", figures(20.0, 1.0)),
            ]
        );
    }

    #[test]
    fn has_no_value_without_functions() {
        assert!(matches!(
            share(&[file("a", &[])]),
            Outcome::NoValue(NoValueReason::ZeroDenominator)
        ));
    }
}

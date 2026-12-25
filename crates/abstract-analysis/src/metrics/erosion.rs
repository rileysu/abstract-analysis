//! The share of the mass of functions that is in eroded ones, explained by those
//! functions.

use vec1::vec1;

use crate::{
    measures::{FileMeasures, Function},
    report::{Evidence, EvidenceKey, Figure, FigureKind, Outcome, Place},
};

pub(super) const DEFINITION_VERSION: u32 = 1;

/// A function can be eroded above this CC.
const LIMIT: usize = 10;

pub(super) fn compute(files: &[&FileMeasures]) -> Outcome {
    let functions = files
        .iter()
        .flat_map(|file| file.functions.iter().map(move |function| (*file, function)));
    let all = functions.clone().map(|(_, function)| mass(function)).sum();
    // A lookup is not eroded, since each of its arms can be read alone.
    let mut eroded: Vec<_> = functions
        .filter(|(_, function)| function.cc > LIMIT && !function.is_lookup)
        .collect();
    eroded.sort_by(|(file, function), (other_file, other)| {
        mass(other).total_cmp(&mass(function)).then_with(|| {
            (&file.path, function.lines.start).cmp(&(&other_file.path, other.lines.start))
        })
    });
    // `sum` of no numbers is -0.0, which would be printed.
    let in_eroded = eroded
        .iter()
        .fold(0.0, |total, (_, function)| total + mass(function));
    let evidence = eroded
        .into_iter()
        .map(|(file, function)| evidence(file, function))
        .collect();
    super::real_ratio(files, in_eroded, all, evidence)
}

fn mass(function: &Function) -> f64 {
    function.cc as f64 * (function.sloc as f64).sqrt()
}

fn evidence(file: &FileMeasures, function: &Function) -> Evidence {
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
        figures: vec![
            Figure {
                kind: FigureKind::Cc,
                value: function.cc as f64,
            },
            Figure {
                kind: FigureKind::Sloc,
                value: function.sloc as f64,
            },
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        measures::Function,
        report::{FigureKind, LineRange, NoValueReason},
    };

    /// A function as name, CC and SLOC.
    fn function(name: &str, cc: usize, sloc: usize) -> Function {
        Function {
            name: name.to_owned(),
            lines: LineRange { start: 1, end: 1 },
            sloc,
            cc,
            is_lookup: false,
            cognitive_complexity: 0,
        }
    }

    fn lookup(name: &str, cc: usize, sloc: usize) -> Function {
        Function {
            is_lookup: true,
            ..function(name, cc, sloc)
        }
    }

    fn file(path: &str, functions: Vec<Function>) -> FileMeasures {
        FileMeasures {
            path: path.into(),
            lines: 500,
            sloc: 500,
            comment_lines: 0,
            functions,
        }
    }

    fn erosion(files: &[FileMeasures]) -> Outcome {
        compute(&files.iter().collect::<Vec<_>>())
    }

    #[test]
    fn is_the_mass_of_functions_with_cc_above_10_over_the_mass_of_all() {
        // Masses of 11 * 3 = 33, 10 * 4 = 40 and 3 * 9 = 27.
        let files = [
            file(
                "a",
                vec![function("above", 11, 9), function("at_limit", 10, 16)],
            ),
            file("b", vec![function("simple", 3, 81)]),
        ];

        let Outcome::Value(measured) = erosion(&files) else {
            panic!("no value");
        };

        assert_eq!(measured.number, 0.33);
        assert_eq!(measured.sloc, 1000);
        assert_eq!(measured.functions, Some(3));
    }

    #[test]
    fn a_lookup_is_never_eroded_and_its_mass_stays_in_the_total() {
        // Masses of 20 * 3 = 60 and 20 * 2 = 40.
        let files = [file(
            "a",
            vec![lookup("table", 20, 9), function("other", 20, 4)],
        )];

        let Outcome::Value(measured) = erosion(&files) else {
            panic!("no value");
        };

        assert_eq!(measured.number, 0.4);
        assert_eq!(measured.evidence.len(), 1);
    }

    #[test]
    fn is_explained_by_the_eroded_functions_largest_mass_first_then_in_file_order() {
        let files = [
            file("b", vec![function("tie_b", 12, 4)]),
            file(
                "a",
                vec![
                    function("simple", 1, 100),
                    function("tie_a", 12, 4),
                    function("long", 11, 25),
                ],
            ),
            file("c", vec![function("largest", 40, 4)]),
        ];

        let Outcome::Value(measured) = erosion(&files) else {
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
        let figures = |cc, sloc| vec![(FigureKind::Cc, cc), (FigureKind::Sloc, sloc)];
        assert_eq!(
            explained,
            [
                ("largest", figures(40.0, 4.0)),
                ("long", figures(11.0, 25.0)),
                ("tie_a", figures(12.0, 4.0)),
                ("tie_b", figures(12.0, 4.0)),
            ]
        );
    }

    #[test]
    fn has_no_value_without_functions() {
        assert!(matches!(
            erosion(&[file("a", Vec::new())]),
            Outcome::NoValue(NoValueReason::ZeroDenominator)
        ));
    }
}

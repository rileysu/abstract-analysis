//! Decides which values differ, and which are not compared.

use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
    path::Path,
};

use strum::{EnumIter, IntoEnumIterator};

use crate::language::Difference;

/// A value that is compared.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, EnumIter)]
pub(super) enum Measure {
    /// SLOC of a file.
    Sloc,
    Cc,
    Cognitive,
    Length,
}

impl Measure {
    /// The tool that gives the value to compare with.
    fn reference(self) -> &'static str {
        match self {
            Self::Sloc | Self::Length => "scc",
            Self::Cc | Self::Cognitive => "cccc",
        }
    }

    /// Whether the tool gives another value for code with this difference.
    fn is_changed_by(self, difference: Difference) -> bool {
        use Difference as D;
        match difference {
            D::BlankLineInString | D::ShebangLine | D::HashLineInHeredoc => {
                matches!(self, Self::Sloc | Self::Length)
            }
            D::MisreadByScc | D::DocstringNotInTripleQuotes | D::TripleQuotedData => {
                matches!(self, Self::Sloc | Self::Length)
            }
            D::Guard | D::SharedCaseBody | D::OptionalChain | D::UncountedCatchAll => {
                self == Self::Cc
            }
            D::Recursion
            | D::Comprehension
            | D::LoopOrTryElse
            | D::NullishCoalescing
            | D::LoopHeader
            | D::RedirectInRun
            | D::RunsUnlikeTheTree => self == Self::Cognitive,
            D::LetElse
            | D::LogicalAssignment
            | D::TestConnective
            | D::UnnamedFunction
            | D::OperatorAfterHeredoc => matches!(self, Self::Cc | Self::Cognitive),
        }
    }
}

impl fmt::Display for Measure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Sloc => "SLOC",
            Self::Cc => "CC",
            Self::Cognitive => "Cognitive Complexity",
            Self::Length => "function length",
        })
    }
}

/// Our values of one file, and what stops some of them being compared.
pub(super) struct OurFile {
    pub(super) sloc: usize,
    /// Those of the whole file.
    pub(super) differences: BTreeSet<Difference>,
    /// The lines where an unnamed function or a signature with no body starts,
    /// which `cccc` can report as further functions.
    pub(super) other_lines: BTreeSet<usize>,
    pub(super) functions: Vec<Ours>,
}

/// Our values of one function.
pub(super) struct Ours {
    pub(super) name: String,
    /// Without the names around it.
    pub(super) own_name: String,
    pub(super) line: usize,
    pub(super) cc: usize,
    pub(super) cognitive: usize,
    pub(super) length: usize,
    pub(super) differences: BTreeSet<Difference>,
    /// Whether another function starts or ends on its first or last line, or a
    /// string is open where its first line starts.
    pub(super) cannot_be_saved_alone: bool,
}

/// The values of the tools for one file.
pub(super) struct Reference {
    /// None when `scc` does not read the file.
    pub(super) sloc: Option<usize>,
    /// None when `cccc` cannot read the file.
    pub(super) functions: Option<Vec<Theirs>>,
    /// The SLOC of each of our functions saved as its own file, in their order.
    pub(super) lengths: Vec<Option<usize>>,
}

/// A function as `cccc` reports it.
pub(super) struct Theirs {
    pub(super) name: String,
    pub(super) line: usize,
    pub(super) cc: usize,
    pub(super) cognitive: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Count {
    pub(super) compared: usize,
    pub(super) skipped: usize,
}

/// How many values of each measure were compared and skipped.
#[derive(Default)]
pub(super) struct Tally(BTreeMap<Measure, Count>);

impl Tally {
    pub(super) fn count(&self, measure: Measure) -> Count {
        self.0.get(&measure).copied().unwrap_or_default()
    }

    /// Counts one value, and says how it differs when it does.
    fn compare(
        &mut self,
        measure: Measure,
        differences: &BTreeSet<Difference>,
        ours: usize,
        theirs: Option<usize>,
    ) -> Option<String> {
        let count = self.0.entry(measure).or_default();
        let theirs = theirs.filter(|_| {
            !differences
                .iter()
                .any(|difference| measure.is_changed_by(*difference))
        });
        let Some(theirs) = theirs else {
            count.skipped += 1;
            return None;
        };
        count.compared += 1;
        (ours != theirs)
            .then(|| format!("{measure}: ours {ours}, {} {theirs}", measure.reference()))
    }
}

/// Every mismatch in one file.
pub(super) fn judge(
    path: &Path,
    ours: &OurFile,
    theirs: &Reference,
    tally: &mut Tally,
) -> Vec<String> {
    let path = path.display();
    let mut mismatches: Vec<String> = tally
        .compare(Measure::Sloc, &ours.differences, ours.sloc, theirs.sloc)
        .map(|differs| format!("{path}: {differs}"))
        .into_iter()
        .collect();
    let found = theirs.functions.as_deref();
    let pairs = pair(&ours.functions, found.unwrap_or_default());
    for ((function, matched), length) in ours.functions.iter().zip(pairs).zip(&theirs.lengths) {
        let place = format!("{path}:{} {}", function.line, function.name);
        let skips = |measure: Measure| {
            function
                .differences
                .iter()
                .any(|difference| measure.is_changed_by(*difference))
        };
        if found.is_some()
            && matches!(matched, Pair::None)
            && !(skips(Measure::Cc) && skips(Measure::Cognitive))
        {
            mismatches.push(format!("{place}: cccc finds no function here"));
        }
        let mut compare = |measure, ours, theirs| {
            let differs = tally.compare(measure, &function.differences, ours, theirs);
            mismatches.extend(differs.map(|differs| format!("{place}: {differs}")));
        };
        let matched = match matched {
            Pair::One(found) => Some(found),
            Pair::None | Pair::Unclear => None,
        };
        compare(Measure::Cc, function.cc, matched.map(|found| found.cc));
        compare(
            Measure::Cognitive,
            function.cognitive,
            matched.map(|found| found.cognitive),
        );
        let length = length.filter(|_| !function.cannot_be_saved_alone);
        compare(Measure::Length, function.length, length);
    }
    let lines: BTreeSet<usize> = ours.functions.iter().map(|ours| ours.line).collect();
    mismatches.extend(
        found
            .unwrap_or_default()
            .iter()
            .filter(|found| !lines.contains(&found.line) && !ours.other_lines.contains(&found.line))
            .map(|found| {
                format!(
                    "{path}:{} {}: only cccc finds this function",
                    found.line, found.name
                )
            }),
    );
    mismatches
}

/// Which of their functions one of ours is.
enum Pair<'theirs> {
    One(&'theirs Theirs),
    /// None starts on its line.
    None,
    /// Several start on its line, and no name tells which it is.
    Unclear,
}

/// Two are the same when they start on one line, and either have a name that no
/// other there has, or are the only functions there.
fn pair<'theirs>(ours: &[Ours], theirs: &'theirs [Theirs]) -> Vec<Pair<'theirs>> {
    ours.iter()
        .map(|function| {
            let there: Vec<_> = theirs.iter().filter(|t| t.line == function.line).collect();
            let named: Vec<_> = there
                .iter()
                .filter(|t| t.name == function.own_name)
                .collect();
            let ours_there = || ours.iter().filter(|o| o.line == function.line);
            let is_the_one_name = ours_there()
                .filter(|o| o.own_name == function.own_name)
                .count()
                == 1;
            match (there.as_slice(), named.as_slice()) {
                ([], _) => Pair::None,
                (_, [one]) if is_the_one_name => Pair::One(one),
                ([one], _) if ours_there().count() == 1 => Pair::One(one),
                _ => Pair::Unclear,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn function(name: &str, line: usize) -> Ours {
        Ours {
            name: format!("Cart.{name}"),
            own_name: name.to_owned(),
            line,
            cc: 2,
            cognitive: 1,
            length: 3,
            differences: BTreeSet::new(),
            cannot_be_saved_alone: false,
        }
    }

    fn found(name: &str, line: usize) -> Theirs {
        Theirs {
            name: name.to_owned(),
            line,
            cc: 2,
            cognitive: 1,
        }
    }

    fn file(functions: Vec<Ours>) -> OurFile {
        OurFile {
            sloc: 10,
            differences: BTreeSet::new(),
            other_lines: BTreeSet::new(),
            functions,
        }
    }

    fn reference(functions: Vec<Theirs>, lengths: &[usize]) -> Reference {
        Reference {
            sloc: Some(10),
            functions: Some(functions),
            lengths: lengths.iter().copied().map(Some).collect(),
        }
    }

    fn judged(ours: OurFile, theirs: Reference) -> (Vec<String>, Tally) {
        let mut tally = Tally::default();
        let mismatches = judge(Path::new("a.py"), &ours, &theirs, &mut tally);
        (mismatches, tally)
    }

    #[test]
    fn equal_values_are_compared() {
        let (mismatches, tally) = judged(
            file(vec![function("add", 4)]),
            reference(vec![found("add", 4)], &[3]),
        );

        assert_eq!(mismatches, Vec::<String>::new());
        for measure in Measure::iter() {
            assert_eq!(
                tally.count(measure),
                Count {
                    compared: 1,
                    skipped: 0
                }
            );
        }
    }

    #[test]
    fn a_mismatch_names_the_file_function_measure_and_both_values() {
        let mut theirs = reference(vec![found("add", 4)], &[5]);
        theirs.sloc = Some(11);
        theirs.functions.as_mut().unwrap()[0].cc = 7;
        theirs.functions.as_mut().unwrap()[0].cognitive = 8;

        let (mismatches, _) = judged(file(vec![function("add", 4)]), theirs);

        assert_eq!(
            mismatches,
            [
                "a.py: SLOC: ours 10, scc 11",
                "a.py:4 Cart.add: CC: ours 2, cccc 7",
                "a.py:4 Cart.add: Cognitive Complexity: ours 1, cccc 8",
                "a.py:4 Cart.add: function length: ours 3, scc 5",
            ]
        );
    }

    #[test]
    fn a_difference_skips_only_the_measures_it_changes() {
        let mut add = function("add", 4);
        add.differences.insert(Difference::Guard);
        let mut theirs = reference(vec![found("add", 4)], &[3]);
        theirs.functions.as_mut().unwrap()[0].cc = 7;

        let (mismatches, tally) = judged(file(vec![add]), theirs);

        assert_eq!(mismatches, Vec::<String>::new());
        assert_eq!(
            tally.count(Measure::Cc),
            Count {
                compared: 0,
                skipped: 1
            }
        );
        assert_eq!(
            tally.count(Measure::Cognitive),
            Count {
                compared: 1,
                skipped: 0
            }
        );
    }

    #[test]
    fn a_function_that_only_one_tool_finds_is_a_mismatch() {
        let (mismatches, _) = judged(
            file(vec![function("add", 4)]),
            reference(vec![found("remove", 9)], &[3]),
        );

        assert_eq!(
            mismatches,
            [
                "a.py:4 Cart.add: cccc finds no function here",
                "a.py:9 remove: only cccc finds this function",
            ]
        );
    }

    #[test]
    fn what_cccc_finds_where_we_have_an_unnamed_function_or_signature_is_no_mismatch() {
        let mut ours = file(vec![]);
        ours.other_lines.extend([2, 5]);

        let (mismatches, _) = judged(
            ours,
            reference(vec![found("add", 2), found("<closure>", 5)], &[]),
        );

        assert_eq!(mismatches, Vec::<String>::new());
    }

    #[test]
    fn functions_that_cannot_be_told_apart_are_skipped() {
        let mut other = found("n", 1);
        other.cc = 9;

        let (mismatches, tally) = judged(
            file(vec![function("n", 1)]),
            reference(vec![other, found("n", 1)], &[3]),
        );

        assert_eq!(mismatches, Vec::<String>::new());
        assert_eq!(
            tally.count(Measure::Cc),
            Count {
                compared: 0,
                skipped: 1
            }
        );
    }

    #[test]
    fn functions_on_one_line_are_told_apart_by_name() {
        let mut first = found("a", 1);
        first.cc = 5;
        let mut ours = function("a", 1);
        ours.cc = 5;

        let (mismatches, _) = judged(
            file(vec![function("b", 1), ours]),
            reference(vec![first, found("b", 1)], &[3, 3]),
        );

        assert_eq!(mismatches, Vec::<String>::new());
    }

    #[test]
    fn what_a_tool_cannot_read_is_skipped() {
        let mut theirs = reference(vec![], &[]);
        theirs.sloc = None;
        theirs.functions = None;
        theirs.lengths = vec![None];

        let (mismatches, tally) = judged(file(vec![function("add", 4)]), theirs);

        assert_eq!(mismatches, Vec::<String>::new());
        for measure in Measure::iter() {
            assert_eq!(
                tally.count(measure),
                Count {
                    compared: 0,
                    skipped: 1
                }
            );
        }
    }
}

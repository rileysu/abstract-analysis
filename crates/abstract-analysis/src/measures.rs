//! Numbers computed for one file or function, from which metrics are built.

pub(crate) mod cognitive;
pub(crate) mod comment_lines;
pub(crate) mod cyclomatic;
pub(crate) mod functions;
pub(crate) mod sloc;

#[cfg(test)]
mod cases;
#[cfg(test)]
mod compare;

use std::{iter, path::PathBuf};

use tree_sitter::Node;
use vec1::Vec1;

use crate::{
    parse::ParsedFile,
    report::{LineRange, ParseErrorLocation, Place},
};

/// The measures of each file of one language, or the parse errors that stop
/// them.
pub(crate) type LanguageMeasures = Result<Vec<FileMeasures>, Vec1<ParseErrorLocation>>;

/// The measures of one file.
pub(crate) struct FileMeasures {
    pub(crate) path: PathBuf,
    /// All lines of the file, whatever they hold.
    pub(crate) lines: usize,
    pub(crate) sloc: usize,
    pub(crate) comment_lines: usize,
    pub(crate) functions: Vec<Function>,
}

/// The measures of one function.
pub(crate) struct Function {
    pub(crate) name: String,
    pub(crate) lines: LineRange,
    pub(crate) sloc: usize,
    /// Cyclomatic complexity.
    pub(crate) cc: usize,
    /// Whether its only decision is one multi-way branch.
    pub(crate) is_lookup: bool,
    pub(crate) cognitive_complexity: usize,
}

impl FileMeasures {
    /// The whole file, as evidence shows it.
    pub(crate) fn place(&self) -> Place {
        Place {
            path: self.path.clone(),
            lines: LineRange {
                start: 1,
                end: self.lines,
            },
            function: None,
        }
    }

    pub(crate) fn of(file: &ParsedFile) -> Self {
        let source_lines = sloc::source_lines(file);
        let functions = functions::functions(file, &source_lines);
        let mut cognitive_complexity = vec![0; functions.len()];
        for increment in cognitive::increments(file, &functions) {
            cognitive_complexity[increment.function] += increment.amount;
        }
        let functions = functions
            .into_iter()
            .zip(cognitive_complexity)
            .map(|(function, cognitive_complexity)| Function {
                name: function.name,
                lines: function.lines,
                sloc: function.source_lines.len(),
                cc: cyclomatic::cc(&function.decisions),
                is_lookup: cyclomatic::is_lookup(&function.decisions),
                cognitive_complexity,
            })
            .collect();
        Self {
            path: file.path().to_owned(),
            lines: file.source().split_inclusive(|byte| *byte == b'\n').count(),
            sloc: source_lines.len(),
            comment_lines: comment_lines::comment_lines(file).len(),
            functions,
        }
    }
}

/// Every node of the file's tree, each before its children, in file order.
fn nodes(file: &ParsedFile) -> impl Iterator<Item = Node<'_>> {
    // A cursor, since recursion could overflow the stack on deeply nested code.
    let mut cursor = file.tree().walk();
    let mut next = Some(cursor.node());
    iter::from_fn(move || {
        let node = next?;
        next = 'next: {
            if cursor.goto_first_child() {
                break 'next Some(cursor.node());
            }
            while !cursor.goto_next_sibling() {
                if !cursor.goto_parent() {
                    break 'next None;
                }
            }
            Some(cursor.node())
        };
        Some(node)
    })
}

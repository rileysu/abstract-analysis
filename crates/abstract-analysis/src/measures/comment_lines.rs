use std::{collections::BTreeSet, ops::Range};

use super::nodes;
use crate::{language::Construct, parse::ParsedFile};

/// The numbers, from 1, of the lines that hold any part of a comment, docstring
/// or doc comment.
///
/// As for source lines, whitespace is no part of one, so a blank line inside a
/// block comment holds none.
pub(crate) fn comment_lines(file: &ParsedFile) -> BTreeSet<usize> {
    let source = file.source();
    let mut lines = BTreeSet::new();
    for comment in comments(file) {
        let before = &source[..comment.start];
        let first = 1 + before.iter().filter(|byte| **byte == b'\n').count();
        for (index, line) in source[comment].split(|byte| *byte == b'\n').enumerate() {
            if !line.trim_ascii().is_empty() {
                lines.insert(first + index);
            }
        }
    }
    lines
}

/// The byte ranges of the comments, in file order and without overlap.
pub(super) fn comments(file: &ParsedFile) -> impl Iterator<Item = Range<usize>> {
    nodes(file)
        .filter(|node| file.language().construct(*node, file.source()) == Some(Construct::Comment))
        .map(|node| node.byte_range())
}

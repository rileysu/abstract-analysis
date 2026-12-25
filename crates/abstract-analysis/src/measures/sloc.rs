use std::{collections::BTreeSet, ops::Range};

use crate::{language::Construct, parse::ParsedFile};

/// The numbers, from 1, of the lines that hold code.
///
/// A line holds code when it has a character that is neither whitespace nor part
/// of a comment. Blank lines inside strings therefore hold none.
pub(crate) fn source_lines(file: &ParsedFile) -> BTreeSet<usize> {
    let comments = comments(file);
    let mut comments = comments.iter().peekable();
    let mut lines = BTreeSet::new();
    let mut line = 1;
    for (offset, byte) in file.source().iter().enumerate() {
        while comments.next_if(|comment| comment.end <= offset).is_some() {}
        if *byte == b'\n' {
            line += 1;
        } else if !byte.is_ascii_whitespace()
            && !comments
                .peek()
                .is_some_and(|comment| comment.contains(&offset))
        {
            lines.insert(line);
        }
    }
    lines
}

/// The byte ranges of the comments, in file order and without overlap.
fn comments(file: &ParsedFile) -> Vec<Range<usize>> {
    let mut comments = Vec::new();
    let mut cursor = file.tree().walk();
    loop {
        let node = cursor.node();
        let is_comment = file.language().construct(node) == Some(Construct::Comment);
        if is_comment {
            comments.push(node.byte_range());
        }
        if !is_comment && cursor.goto_first_child() {
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return comments;
            }
        }
    }
}

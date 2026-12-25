use std::collections::BTreeSet;

use super::comment_lines::comments;
use crate::parse::ParsedFile;

/// The numbers, from 1, of the lines that hold code.
///
/// A line holds code when it has a character that is neither whitespace nor part
/// of a comment. Blank lines inside strings therefore hold none.
pub(crate) fn source_lines(file: &ParsedFile) -> BTreeSet<usize> {
    let mut comments = comments(file).peekable();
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

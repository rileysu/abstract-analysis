//! ADR 0002 as one rule per metric. The ADR asks each measure to state its rule
//! and none is decided yet, so these rules are this prototype's own.

use tree_sitter::{Node, Tree};

use crate::measures::{children, is_literal};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Metric {
    Sloc,
    CommentRatio,
    Erosion,
    CloneRatio,
    CognitiveShare,
    LongFunctionShare,
}

impl Metric {
    pub const ALL: [Metric; 6] = [
        Metric::Sloc,
        Metric::CommentRatio,
        Metric::Erosion,
        Metric::CloneRatio,
        Metric::CognitiveShare,
        Metric::LongFunctionShare,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Metric::Sloc => "SLOC",
            Metric::CommentRatio => "comment ratio",
            Metric::Erosion => "erosion",
            Metric::CloneRatio => "clone ratio",
            Metric::CognitiveShare => "cognitive share",
            Metric::LongFunctionShare => "long function share",
        }
    }

    pub fn withheld_by(self, error: &ErrorSite) -> bool {
        match self {
            Metric::Sloc | Metric::CommentRatio => error.lexical,
            Metric::Erosion | Metric::CloneRatio | Metric::CognitiveShare => true,
            Metric::LongFunctionShare => error.lexical || error.structural,
        }
    }
}

/// One `ERROR` or `MISSING` node.
#[derive(Clone, Debug)]
pub struct ErrorSite {
    pub line: usize,
    pub text: String,
    /// Could move the edge of a string or comment, and so change which bytes are code.
    pub lexical: bool,
    /// Could change which functions exist or where one ends.
    pub structural: bool,
}

pub fn errors(tree: &Tree, source: &str) -> Vec<ErrorSite> {
    let mut found = Vec::new();
    if tree.root_node().has_error() {
        collect(tree.root_node(), false, source, &mut found);
    }
    found
}

fn collect(node: Node, in_body: bool, source: &str, found: &mut Vec<ErrorSite>) {
    if node.is_missing() || node.is_error() {
        let bare = if node.is_missing() { node.kind().to_owned() } else { bare_text(node, source) };
        let words = bare.split(|c: char| !(c.is_alphanumeric() || c == '_'));
        found.push(ErrorSite {
            line: node.start_position().row + 1,
            text: if node.is_missing() { format!("MISSING {}", node.kind()) } else { source[node.byte_range()].to_owned() },
            lexical: ["\"", "'", "//", "/*", "*/"].iter().any(|mark| bare.contains(mark)),
            structural: !in_body || bare.contains(['{', '}']) || words.into_iter().any(|word| word == "fn"),
        });
        return;
    }
    let in_body = in_body || (node.kind() == "block" && node.parent().is_some_and(|parent| parent.kind() == "function_item"));
    for child in children(node) {
        if child.has_error() || child.is_missing() {
            collect(child, in_body, source, found);
        }
    }
}

/// The text of an error, leaving out each literal, comment and lifetime that was
/// read as a whole.
fn bare_text(node: Node, source: &str) -> String {
    fn whole(node: Node) -> bool {
        !node.has_error() && (is_literal(node) || matches!(node.kind(), "line_comment" | "block_comment" | "lifetime" | "label"))
    }
    fn cut(node: Node, source: &str, from: &mut usize, text: &mut String) {
        for child in children(node) {
            if whole(child) {
                text.push_str(&source[*from..child.start_byte()]);
                text.push(' ');
                *from = child.end_byte();
            } else {
                cut(child, source, from, text);
            }
        }
    }
    let (mut from, mut text) = (node.start_byte(), String::new());
    cut(node, source, &mut from, &mut text);
    text.push_str(&source[from..node.end_byte()]);
    text
}

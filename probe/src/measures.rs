//! Measures of one file, read from its tree by #17's rules.

use std::{collections::BTreeSet, ops::Range};

use tree_sitter::{Node, Tree};

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Function {
    /// First and last line, counted from 0.
    pub first_line: usize,
    pub last_line: usize,
    pub sloc: usize,
    pub cc: usize,
    /// The only decision is one `match`, so erosion never counts it.
    pub lookup: bool,
    pub cognitive: usize,
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Lines {
    pub sloc: BTreeSet<usize>,
    pub comment: BTreeSet<usize>,
}

pub struct Measures {
    pub functions: Vec<Function>,
    pub lines: Lines,
}

/// The decisions of one function, from which CC and the lookup exemption follow.
#[derive(Default)]
pub struct Decisions {
    pub matches: usize,
    pub extra_arms: usize,
    pub other: usize,
}

impl Decisions {
    pub fn add_match(&mut self, arms: usize) {
        if arms > 1 {
            self.matches += 1;
            self.extra_arms += arms - 1;
        }
    }
    pub fn cc(&self) -> usize {
        1 + self.extra_arms + self.other
    }
    pub fn lookup(&self) -> bool {
        self.matches == 1 && self.other == 0
    }
}

pub fn measure(tree: &Tree, source: &str) -> Measures {
    let lines = lines(tree, source);
    let mut functions = Vec::new();
    each(tree.root_node(), &mut |node| {
        if node.kind() == "function_item" {
            let (first_line, last_line) = (node.start_position().row, node.end_position().row);
            let mut decisions = Decisions::default();
            let mut cognitive = 0;
            for child in children(node) {
                decide(child, &mut decisions);
                cognitive += cognitive_of(child, 0);
            }
            functions.push(Function {
                first_line,
                last_line,
                sloc: lines.sloc.range(first_line..=last_line).count(),
                cc: decisions.cc(),
                lookup: decisions.lookup(),
                cognitive,
            });
        }
    });
    functions.sort_by_key(|f| (f.first_line, f.last_line));
    Measures { functions, lines }
}

pub fn children(node: Node<'_>) -> Vec<Node<'_>> {
    node.children(&mut node.walk()).collect()
}

/// Visits every node, parents first.
pub fn each<'t>(node: Node<'t>, visit: &mut impl FnMut(Node<'t>)) {
    visit(node);
    for child in children(node) {
        each(child, visit);
    }
}

fn is_comment(node: Node) -> bool {
    matches!(node.kind(), "line_comment" | "block_comment")
}

pub fn is_literal(node: Node) -> bool {
    matches!(node.kind(), "string_literal" | "raw_string_literal" | "char_literal")
}

/// SLOC is each line that holds a character of code or part of a literal. A
/// comment line is each line that holds part of a comment.
fn lines(tree: &Tree, source: &str) -> Lines {
    let mut comments: Vec<Range<usize>> = Vec::new();
    let mut lines = Lines::default();
    each(tree.root_node(), &mut |node| {
        let (first, last) = (node.start_position().row, node.end_position());
        // A doc comment node ends after its newline.
        let rows = first..=if last.column == 0 && last.row > first { last.row - 1 } else { last.row };
        if is_comment(node) {
            comments.push(node.byte_range());
            lines.comment.extend(rows);
        } else if is_literal(node) {
            lines.sloc.extend(rows);
        }
    });
    let mut comments = comments.into_iter().peekable();
    let mut row = 0;
    for (at, character) in source.char_indices() {
        if character == '\n' {
            row += 1;
        }
        while comments.peek().is_some_and(|comment| comment.end <= at) {
            comments.next();
        }
        let in_comment = comments.peek().is_some_and(|comment| comment.contains(&at));
        if !character.is_whitespace() && character != '\u{feff}' && !in_comment {
            lines.sloc.insert(row);
        }
    }
    lines
}

fn decide(node: Node, decisions: &mut Decisions) {
    match node.kind() {
        "function_item" => return,
        "if_expression" | "for_expression" | "while_expression" | "loop_expression" => decisions.other += 1,
        "let_declaration" if node.child_by_field_name("alternative").is_some() => decisions.other += 1,
        "match_pattern" if node.child_by_field_name("condition").is_some() => decisions.other += 1,
        "match_block" => decisions.add_match(children(node).iter().filter(|child| child.kind() == "match_arm").count()),
        "binary_expression" | "let_chain" => {
            decisions.other += children(node).iter().filter(|child| matches!(child.kind(), "&&" | "||")).count();
        }
        _ => {}
    }
    for child in children(node) {
        decide(child, decisions);
    }
}

/// Cognitive Complexity of a node at a nesting level. A closure raises nesting,
/// which #17 leaves to #18.
fn cognitive_of(node: Node, nesting: usize) -> usize {
    let field = |name| node.child_by_field_name(name);
    let within = |inner: &[Option<Node>]| -> usize {
        children(node)
            .into_iter()
            .map(|child| cognitive_of(child, nesting + usize::from(inner.contains(&Some(child)))))
            .sum()
    };
    match node.kind() {
        "function_item" => 0,
        "if_expression" => {
            let else_if = node.parent().is_some_and(|parent| parent.kind() == "else_clause");
            let own = if else_if { 1 } else { 1 + nesting };
            own + within(&[field("consequence")])
        }
        "else_clause" => {
            let children = children(node);
            if children.iter().any(|child| child.kind() == "if_expression") {
                children.into_iter().map(|child| cognitive_of(child, nesting)).sum()
            } else {
                1 + children.into_iter().map(|child| cognitive_of(child, nesting + 1)).sum::<usize>()
            }
        }
        "for_expression" | "while_expression" | "loop_expression" | "match_expression" => 1 + nesting + within(&[field("body")]),
        "let_declaration" if field("alternative").is_some() => 1 + within(&[field("alternative")]),
        "closure_expression" => within(&[field("body")]),
        "break_expression" | "continue_expression" => {
            usize::from(children(node).iter().any(|child| child.kind() == "label")) + within(&[])
        }
        "binary_expression" | "let_chain" if is_logical(node) => {
            let (mut operators, mut operands) = (Vec::new(), Vec::new());
            flatten(node, &mut operators, &mut operands);
            operators.dedup();
            operators.len() + operands.into_iter().map(|operand| cognitive_of(operand, nesting)).sum::<usize>()
        }
        _ => within(&[]),
    }
}

fn is_logical(node: Node) -> bool {
    matches!(node.kind(), "binary_expression" | "let_chain")
        && children(node).iter().any(|child| matches!(child.kind(), "&&" | "||"))
}

/// Reads a logical expression left to right, through parentheses.
fn flatten<'t>(node: Node<'t>, operators: &mut Vec<&'t str>, operands: &mut Vec<Node<'t>>) {
    for child in children(node) {
        match child.kind() {
            kind @ ("&&" | "||") if is_logical(node) => operators.push(kind),
            _ if is_logical(child) || (child.kind() == "parenthesized_expression" && children(child).into_iter().any(is_logical)) => {
                flatten(child, operators, operands);
            }
            _ => operands.push(child),
        }
    }
}

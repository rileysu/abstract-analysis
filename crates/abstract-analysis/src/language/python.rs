use std::ffi::OsStr;

use tree_sitter::{Language as Grammar, Node};

use super::{Construct, Name, Syntax};
#[cfg(test)]
use super::{Difference, holds_a_blank_line};

pub(super) struct Python;

impl Syntax for Python {
    fn extensions(&self) -> &'static [&'static str] {
        &["py", "pyi", "pyw"]
    }

    fn runs(&self, program: &str) -> bool {
        // With any version, such as `python3.12`.
        program.trim_end_matches(|end: char| end.is_ascii_digit() || end == '.') == "python"
    }

    fn grammar(&self, _extension: Option<&OsStr>) -> Grammar {
        tree_sitter_python::LANGUAGE.into()
    }

    fn node_names(&self, construct: Construct) -> &'static [&'static str] {
        match construct {
            Construct::Comment => &["comment", "string", "concatenated_string"],
            Construct::Function => &["function_definition"],
            Construct::Closure => &["lambda"],
            Construct::Namespace => &["class_definition"],
            Construct::Condition => &["if_statement", "conditional_expression"],
            Construct::Elif => &["elif_clause"],
            Construct::Else => &["else_clause"],
            Construct::Loop => &["for_statement", "while_statement"],
            Construct::MultiwayBranch => &["match_statement"],
            Construct::Arm => &["case_clause"],
            Construct::Guard => &["if_clause"],
            Construct::ErrorHandler => &["except_clause"],
            Construct::QuietDecision => &["for_in_clause", "if_clause"],
            Construct::BooleanOperator => &["and", "or"],
            Construct::BooleanGroup => &["boolean_operator", "parenthesized_expression"],
            Construct::StringLiteral => &["string", "concatenated_string"],
            Construct::ElseIf | Construct::LetElse | Construct::LabelledJump => &[],
        }
    }

    /// The one known exception is the word `lazy` of Python 3.15 before `import`
    /// or `from`.
    fn is_known_exception(&self, error: Node, tokens: &[Node], source: &[u8]) -> bool {
        let at = tokens.partition_point(|token| token.start_byte() < error.start_byte());
        &source[error.byte_range()] == b"lazy"
            && tokens
                .get(at + 1)
                .is_some_and(|next| matches!(&source[next.byte_range()], b"import" | b"from"))
    }

    fn fits(&self, node: Node, construct: Construct, source: &[u8]) -> bool {
        match construct {
            // The grammar reads a `#!` line as a comment, and it is source.
            Construct::Comment if node.kind() == "comment" => {
                node.start_byte() > 0 || !source.starts_with(b"#!")
            }
            Construct::Comment => is_docstring(node, source),
            // The keyword has the same name.
            Construct::Closure => node.is_named(),
            Construct::Arm => !is_catch_all(node),
            // An `if` clause guards an arm or filters a comprehension.
            Construct::Guard => is_in_case(node),
            Construct::QuietDecision => !is_in_case(node),
            _ => true,
        }
    }

    fn bodies<'tree>(&self, node: Node<'tree>) -> Vec<Node<'tree>> {
        let child = |index| {
            let mut cursor = node.walk();
            node.named_children(&mut cursor)
                .filter(|child| child.kind() != "comment")
                .nth(index)
        };
        let body = match node.kind() {
            // Its values, on each side of the condition.
            "conditional_expression" => return child(0).into_iter().chain(child(2)).collect(),
            "if_statement" | "elif_clause" => node.child_by_field_name("consequence"),
            "except_clause" => {
                let mut cursor = node.walk();
                node.named_children(&mut cursor)
                    .find(|child| child.kind() == "block")
            }
            _ => node.child_by_field_name("body"),
        };
        Vec::from_iter(body)
    }

    fn name(&self, node: Node, source: &[u8]) -> Option<Name> {
        // A lambda has no name.
        let name = node.child_by_field_name("name")?;
        Some(Name {
            text: String::from_utf8_lossy(&source[name.byte_range()]).into_owned(),
            separator: ".",
        })
    }

    #[cfg(test)]
    fn differences(&self, node: Node, source: &[u8]) -> Vec<Difference> {
        let parent_is = |kinds: &[&str]| {
            node.parent()
                .is_some_and(|parent| kinds.contains(&parent.kind()))
        };
        let difference = match node.kind() {
            "if_clause" if is_in_case(node) => Some(Difference::Guard),
            "for_in_clause" => Some(Difference::Comprehension),
            "else_clause" if parent_is(&["for_statement", "while_statement", "try_statement"]) => {
                Some(Difference::LoopOrTryElse)
            }
            _ => None,
        };
        let mut found = Vec::from_iter(difference);
        if node.kind() == "string" {
            found.extend(string_differences(node, source));
        }
        found
    }

    #[cfg(test)]
    fn called<'tree>(&self, node: Node<'tree>) -> Option<Node<'tree>> {
        if node.kind() != "call" {
            return None;
        }
        let function = node.child_by_field_name("function")?;
        match function.kind() {
            "attribute" => function.child_by_field_name("attribute"),
            _ => Some(function),
        }
    }

    #[cfg(test)]
    fn ignored_node_names(&self) -> &'static [&'static str] {
        IGNORED
    }
}

/// Whether a string is the first statement of a module, class or function. A
/// string with a `b`, `f` or `t` prefix is data, so is none.
fn is_docstring(string: Node, source: &[u8]) -> bool {
    let Some(statement) = string
        .parent()
        .filter(|parent| parent.kind() == "expression_statement" && parent.child_count() == 1)
    else {
        return false;
    };
    let Some(holder) = statement.parent() else {
        return false;
    };
    let documented = match holder.kind() {
        "module" => true,
        "block" => holder.parent().is_some_and(|parent| {
            matches!(parent.kind(), "function_definition" | "class_definition")
        }),
        _ => false,
    };
    let mut cursor = holder.walk();
    documented
        && holder
            .named_children(&mut cursor)
            .find(|child| child.kind() != "comment")
            == Some(statement)
        && is_text(string, source)
}

/// Whether every part of a string is plain or raw text.
fn is_text(string: Node, source: &[u8]) -> bool {
    let mut cursor = string.walk();
    match string.kind() {
        "concatenated_string" => string
            .named_children(&mut cursor)
            .all(|part| is_text(part, source)),
        // The first child is the prefix and the opening quotes.
        _ => string.child(0).is_some_and(|start| {
            !source[start.byte_range()]
                .iter()
                .any(|letter| matches!(letter.to_ascii_lowercase(), b'b' | b'f' | b't'))
        }),
    }
}

fn is_in_case(node: Node) -> bool {
    node.parent()
        .is_some_and(|parent| parent.kind() == "case_clause")
}

/// Whether an arm is an unguarded `case _` or `case name`.
fn is_catch_all(case: Node) -> bool {
    let mut cursor = case.walk();
    let mut patterns = 0;
    for child in case.children(&mut cursor) {
        // A comma makes the patterns a sequence.
        if matches!(child.kind(), "," | "if_clause") {
            return false;
        }
        if child.kind() == "case_pattern" {
            patterns += 1;
            let takes_all = child.child(0).is_some_and(|pattern| {
                pattern.kind() == "_"
                    || pattern.kind() == "dotted_name" && pattern.child_count() == 1
            });
            if !takes_all {
                return false;
            }
        }
    }
    patterns == 1
}

#[cfg(test)]
fn string_differences(string: Node, source: &[u8]) -> Vec<Difference> {
    let mut found = Vec::new();
    if holds_a_blank_line(string, source) {
        found.push(Difference::BlankLineInString);
    }
    let text = &source[string.byte_range()];
    // `scc` takes a backslash in a raw string for no escape.
    let is_raw = |quote: u8| {
        text.starts_with(&[b'r', quote]) && text.windows(2).any(|pair| pair == [b'\\', quote])
    };
    if is_raw(b'"') || is_raw(b'\'') {
        found.push(Difference::MisreadByScc);
    }
    let is_triple = text.ends_with(b"\"\"\"") || text.ends_with(b"'''");
    let before = &source[..string.start_byte()];
    let starts_its_line = before
        .rsplit(|byte| *byte == b'\n')
        .next()
        .is_some_and(|line| line.trim_ascii().is_empty());
    let rest = source[string.end_byte()..]
        .split(|byte| *byte == b'\n')
        .next()
        .unwrap_or_default();
    if is_docstring(string, source) {
        if !is_triple || !rest.trim_ascii().is_empty() {
            found.push(Difference::DocstringNotInTripleQuotes);
        }
    } else if is_triple && starts_its_line {
        found.push(Difference::TripleQuotedData);
    }
    found
}

#[cfg(test)]
const IGNORED: &[&str] = &[
    "!=",
    "%",
    "%=",
    "&",
    "&=",
    "(",
    ")",
    "*",
    "**",
    "**=",
    "*=",
    "+",
    "+=",
    ",",
    "-",
    "-=",
    "->",
    ".",
    "/",
    "//",
    "//=",
    "/=",
    ":",
    ":=",
    ";",
    "<",
    "<<",
    "<<=",
    "<=",
    "<>",
    "=",
    "==",
    ">",
    ">=",
    ">>",
    ">>=",
    "@",
    "@=",
    "[",
    "\\",
    "]",
    "^",
    "^=",
    "_",
    "__future__",
    "aliased_import",
    "argument_list",
    "as",
    "as_pattern",
    "as_pattern_target",
    "assert",
    "assert_statement",
    "assignment",
    "async",
    "attribute",
    "augmented_assignment",
    "await",
    "binary_operator",
    "block",
    "break",
    "break_statement",
    "call",
    "case",
    "case_pattern",
    "chevron",
    "class",
    "class_pattern",
    "comparison_operator",
    "complex_pattern",
    "constrained_type",
    "continue",
    "continue_statement",
    "decorated_definition",
    "decorator",
    "def",
    "default_parameter",
    "del",
    "delete_statement",
    "dict_pattern",
    "dictionary",
    "dictionary_comprehension",
    "dictionary_splat",
    "dictionary_splat_pattern",
    "dotted_name",
    "elif",
    "ellipsis",
    "else",
    "escape_interpolation",
    "escape_sequence",
    "except",
    "exec",
    "exec_statement",
    "expression_list",
    "expression_statement",
    "false",
    "finally",
    "finally_clause",
    "float",
    "for",
    "format_expression",
    "format_specifier",
    "from",
    "future_import_statement",
    "generator_expression",
    "generic_type",
    "global",
    "global_statement",
    "identifier",
    "if",
    "import",
    "import_from_statement",
    "import_prefix",
    "import_statement",
    "in",
    "integer",
    "interpolation",
    "is",
    "is not",
    "keyword_argument",
    "keyword_pattern",
    "keyword_separator",
    "lambda_parameters",
    "line_continuation",
    "list",
    "list_comprehension",
    "list_pattern",
    "list_splat",
    "list_splat_pattern",
    "match",
    "member_type",
    "module",
    "named_expression",
    "none",
    "nonlocal",
    "nonlocal_statement",
    "not",
    "not in",
    "not_operator",
    "pair",
    "parameters",
    "parenthesized_list_splat",
    "pass",
    "pass_statement",
    "pattern_list",
    "positional_separator",
    "print",
    "print_statement",
    "raise",
    "raise_statement",
    "relative_import",
    "return",
    "return_statement",
    "set",
    "set_comprehension",
    "slice",
    "splat_pattern",
    "splat_type",
    "string_content",
    "string_end",
    "string_start",
    "subscript",
    "true",
    "try",
    "try_statement",
    "tuple",
    "tuple_pattern",
    "type",
    "type_alias_statement",
    "type_conversion",
    "type_parameter",
    "typed_default_parameter",
    "typed_parameter",
    "unary_operator",
    "union_pattern",
    "union_type",
    "while",
    "wildcard_import",
    "with",
    "with_clause",
    "with_item",
    "with_statement",
    "yield",
    "{",
    "|",
    "|=",
    "}",
    "~",
];

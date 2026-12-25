use std::ffi::OsStr;
#[cfg(test)]
use std::iter;

use tree_sitter::{Language as Grammar, Node};

use super::{Construct, Name, Syntax};
#[cfg(test)]
use super::{Difference, holds_a_blank_line};

/// Bash and POSIX sh.
pub(super) struct Shell;

impl Syntax for Shell {
    fn extensions(&self) -> &'static [&'static str] {
        &["sh", "bash"]
    }

    fn runs(&self, program: &str) -> bool {
        matches!(program, "sh" | "bash" | "dash")
    }

    fn grammar(&self, _extension: Option<&OsStr>) -> Grammar {
        tree_sitter_bash::LANGUAGE.into()
    }

    fn node_names(&self, construct: Construct) -> &'static [&'static str] {
        match construct {
            Construct::Comment => &["comment"],
            Construct::Function => &["function_definition"],
            Construct::Condition => &["if_statement", "ternary_expression"],
            Construct::Elif => &["elif_clause"],
            Construct::Else => &["else_clause"],
            // `select` is a `for_statement`, and `until` a `while_statement`.
            Construct::Loop => &["for_statement", "c_style_for_statement", "while_statement"],
            Construct::MultiwayBranch => &["case_statement"],
            Construct::Arm => &["case_item"],
            // `-a` and `-o` are test operators, as `-eq` is.
            Construct::BooleanOperator => &["&&", "||", "test_operator"],
            // What joins commands, and what boolean operators make in `[ ]`, `[[ ]]`
            // and arithmetic. `heredoc_redirect` holds the `&&` after a `<<`,
            // `redirected_statement` every command before the redirect of the last,
            // and `pipeline` all of these when a `|` follows the redirect.
            Construct::BooleanGroup => &[
                "list",
                "heredoc_redirect",
                "redirected_statement",
                "pipeline",
                "binary_expression",
                "unary_expression",
                "parenthesized_expression",
            ],
            // `break` and `continue` are commands.
            Construct::LabelledJump => &["command"],
            Construct::StringLiteral => {
                &["string", "raw_string", "ansi_c_string", "translated_string"]
            }
            Construct::Closure
            | Construct::Namespace
            | Construct::ElseIf
            | Construct::LetElse
            | Construct::Guard
            | Construct::ErrorHandler
            | Construct::QuietDecision => &[],
        }
    }

    fn fits(&self, node: Node, construct: Construct, source: &[u8]) -> bool {
        match construct {
            // The grammar reads a `#!` line as a comment, and it is source.
            Construct::Comment => node.start_byte() > 0 || !source.starts_with(b"#!"),
            Construct::Arm => !is_catch_all(node, source) && !shares_next_body(node),
            // The other test operators, and a unary `-a` or `-o`, join nothing.
            Construct::BooleanOperator if node.kind() == "test_operator" => {
                matches!(&source[node.byte_range()], b"-a" | b"-o")
                    && node
                        .parent()
                        .is_some_and(|parent| parent.kind() == "binary_expression")
            }
            Construct::BooleanGroup => match node.kind() {
                "binary_expression" => is_boolean(node, source) || is_in_test(node),
                "unary_expression" => is_in_test(node) && !is_negated_group(node, source),
                _ => true,
            },
            Construct::LabelledJump => is_jump_outwards(node, source),
            _ => true,
        }
    }

    /// `-a` and `-o` are nodes of one kind, so only their text tells them apart.
    fn operator<'tree>(&self, node: Node<'tree>, source: &[u8]) -> &'tree str {
        match &source[node.byte_range()] {
            b"-a" => "-a",
            b"-o" => "-o",
            _ => node.kind(),
        }
    }

    fn bodies<'tree>(&self, node: Node<'tree>) -> Vec<Node<'tree>> {
        let mut cursor = node.walk();
        match node.kind() {
            // Its values, on each side of the condition.
            "ternary_expression" => {
                // The grammar reads `a ? b : c ? d : e` from the left, and shell
                // from the right. A ternary that is a condition here is in truth
                // around this one, so counting it as nested gives the same total.
                let condition = node
                    .child_by_field_name("condition")
                    .filter(|condition| condition.kind() == "ternary_expression");
                condition
                    .into_iter()
                    .chain(node.child_by_field_name("consequence"))
                    .chain(node.child_by_field_name("alternative"))
                    .collect()
            }
            // The commands after `then`, which no node holds together.
            "if_statement" | "elif_clause" => node
                .children(&mut cursor)
                .skip_while(|child| child.kind() != "then")
                .filter(|child| {
                    child.is_named() && !matches!(child.kind(), "elif_clause" | "else_clause")
                })
                .collect(),
            // Its commands or arms.
            "else_clause" => node.named_children(&mut cursor).collect(),
            "case_statement" => node
                .named_children(&mut cursor)
                .filter(|child| child.kind() == "case_item")
                .collect(),
            // The grammar calls the command that is redirected a body.
            "redirected_statement" => Vec::new(),
            _ => node.child_by_field_name("body").into_iter().collect(),
        }
    }

    fn name(&self, node: Node, source: &[u8]) -> Option<Name> {
        let name = node.child_by_field_name("name")?;
        Some(Name {
            text: String::from_utf8_lossy(&source[name.byte_range()]).into_owned(),
            separator: ".",
        })
    }

    #[cfg(test)]
    fn differences(&self, node: Node, source: &[u8]) -> Vec<Difference> {
        let text = &source[node.byte_range()];
        let is_quoted = || is_in_quoted_substitution(node);
        // `scc` takes a backslash before a quote for an escape in every string, and
        // pairs the quotes of a string without regard to a `$( )` inside it.
        let is_misread = match node.kind() {
            "raw_string" => {
                text.ends_with(b"\\'")
                    || (text.contains(&b'"') || text.contains(&b'#')) && is_quoted()
            }
            "string" => text.contains(&b'#') && is_quoted(),
            "comment" => is_quoted(),
            _ => false,
        };
        let is_after_heredoc = matches!(node.kind(), "&&" | "||")
            && node
                .parent()
                .is_some_and(|parent| parent.kind() == "heredoc_redirect");
        match node.kind() {
            _ if is_misread => vec![Difference::MisreadByScc],
            _ if is_after_heredoc => vec![Difference::OperatorAfterHeredoc],
            "test_operator" if self.fits(node, Construct::BooleanOperator, source) => {
                vec![Difference::TestConnective]
            }
            "case_item"
                if shares_next_body(node) || is_catch_all(node, source) && holds_a_bar(node) =>
            {
                vec![Difference::SharedCaseBody]
            }
            "string" | "raw_string" | "ansi_c_string" | "translated_string"
                if holds_a_blank_line(node, source) =>
            {
                vec![Difference::BlankLineInString]
            }
            "heredoc_redirect" => heredoc_differences(node, source),
            "redirected_statement" if is_in_run(node) => vec![Difference::RedirectInRun],
            _ => Vec::new(),
        }
    }

    #[cfg(test)]
    fn called<'tree>(&self, node: Node<'tree>) -> Option<Node<'tree>> {
        if node.kind() != "command" {
            return None;
        }
        node.child_by_field_name("name")
    }

    #[cfg(test)]
    fn ignored_node_names(&self) -> &'static [&'static str] {
        IGNORED
    }
}

fn is_boolean(expression: Node, source: &[u8]) -> bool {
    expression
        .child_by_field_name("operator")
        .is_some_and(|operator| {
            matches!(
                &source[operator.byte_range()],
                b"&&" | b"||" | b"-a" | b"-o"
            )
        })
}

/// Whether an expression is inside `[ ]` or `[[ ]]`. The grammar gives some
/// operators there the wrong precedence, such as `-a` below `-eq` and `||`
/// below `=~`, so every expression there is part of one sequence.
fn is_in_test(mut expression: Node) -> bool {
    while let Some(parent) = expression.parent() {
        match parent.kind() {
            "binary_expression" | "unary_expression" | "parenthesized_expression" => {
                expression = parent;
            }
            kind => return kind == "test_command",
        }
    }
    false
}

/// Whether an expression is a negation such as `! (a && b)`, which starts a
/// sequence of its own.
fn is_negated_group(expression: Node, source: &[u8]) -> bool {
    expression
        .child_by_field_name("operator")
        .is_some_and(|operator| &source[operator.byte_range()] == b"!")
        && expression
            .named_child(0)
            .is_some_and(|operand| operand.kind() == "parenthesized_expression")
}

/// Whether a command is `break N` or `continue N` with N above 1, which leaves
/// more than the loop around it.
fn is_jump_outwards(command: Node, source: &[u8]) -> bool {
    let text = |node: Node| &source[node.byte_range()];
    command
        .child_by_field_name("name")
        .is_some_and(|name| matches!(text(name), b"break" | b"continue"))
        && command
            .child_by_field_name("argument")
            .and_then(|argument| str::from_utf8(text(argument)).ok())
            .and_then(|argument| argument.trim_matches(['"', '\'']).parse::<u32>().ok())
            .is_some_and(|levels| levels > 1)
}

/// Whether one of the patterns of a `case` arm is `*`.
fn is_catch_all(arm: Node, source: &[u8]) -> bool {
    // What stands between two patterns or around them. The grammar splits a
    // pattern such as `*"a"` into `*` and `"a"`, so a `*` alone has one of
    // these on each side.
    let ends_a_pattern =
        |node: Option<Node>| node.is_none_or(|node| matches!(node.kind(), "(" | "|" | ")"));
    let mut cursor = arm.walk();
    arm.children_by_field_name("value", &mut cursor)
        .any(|pattern| {
            &source[pattern.byte_range()] == b"*"
                && ends_a_pattern(pattern.prev_sibling())
                && ends_a_pattern(pattern.next_sibling())
        })
}

/// Whether a `case` arm has no commands and falls through, so that its patterns
/// are further ones of the arm after it.
fn shares_next_body(arm: Node) -> bool {
    let Some(end) = arm.child_by_field_name("fallthrough") else {
        return false;
    };
    let mut cursor = arm.walk();
    let patterns: Vec<_> = arm.children_by_field_name("value", &mut cursor).collect();
    end.kind() == ";&"
        && arm
            .named_children(&mut cursor)
            .all(|child| child.is_extra() || patterns.contains(&child))
}

/// Whether the operator before a redirect is also the one after it, past any
/// pipeline that the redirected command is in.
#[cfg(test)]
fn is_in_run(redirected: Node) -> bool {
    let before = redirected.child_by_field_name("body").and_then(joiner);
    let after = iter::successors(redirected.parent(), Node::parent)
        .find(|around| !matches!(around.kind(), "pipeline" | "redirected_statement"))
        .and_then(joiner);
    before.is_some() && before == after
}

/// The operator that joins the last command of a list to those before it.
#[cfg(test)]
fn joiner<'tree>(list: Node<'tree>) -> Option<&'tree str> {
    let mut cursor = list.walk();
    list.children(&mut cursor)
        .map(|child| child.kind())
        .find(|kind| matches!(*kind, "&&" | "||"))
}

/// Whether a `case` arm has more than one pattern.
#[cfg(test)]
fn holds_a_bar(arm: Node) -> bool {
    let mut cursor = arm.walk();
    arm.children(&mut cursor).any(|child| child.kind() == "|")
}

/// Whether a node is inside a `$( )` that is inside a string.
#[cfg(test)]
fn is_in_quoted_substitution(node: Node) -> bool {
    let mut around = iter::successors(node.parent(), Node::parent);
    around.any(|around| around.kind() == "command_substitution")
        && around.any(|around| around.kind() == "string")
}

#[cfg(test)]
fn heredoc_differences(redirect: Node, source: &[u8]) -> Vec<Difference> {
    let mut cursor = redirect.walk();
    let Some(end) = redirect
        .children(&mut cursor)
        .find(|child| child.kind() == "heredoc_end")
    else {
        return Vec::new();
    };
    // The lines after that of `<<` and before the end word, since the body node
    // leaves out the blank lines that start it.
    let mut lines: Vec<&[u8]> = source[redirect.start_byte()..end.start_byte()]
        .split(|byte| *byte == b'\n')
        .skip(1)
        .collect();
    // What is before the end word on its line.
    lines.pop();
    let mut found = Vec::new();
    if lines.iter().any(|line| line.trim_ascii().is_empty()) {
        found.push(Difference::BlankLineInString);
    }
    if lines
        .iter()
        .any(|line| line.trim_ascii_start().starts_with(b"#"))
    {
        found.push(Difference::HashLineInHeredoc);
    }
    found
}

#[cfg(test)]
const IGNORED: &[&str] = &[
    "!",
    "!=",
    "\"",
    "#",
    "##",
    "$",
    "$(",
    "$((",
    "$[",
    "$`",
    "${",
    "%",
    "%%",
    "%=",
    "&",
    "&=",
    "&>",
    "&>>",
    "(",
    "((",
    ")",
    "))",
    "*",
    "**",
    "**=",
    "*=",
    "+",
    "++",
    "+=",
    ",",
    ",,",
    "-",
    "--",
    "-=",
    "-a",
    "-o",
    "..",
    "/",
    "/#",
    "/%",
    "//",
    "/=",
    ":",
    ":+",
    ":-",
    ":=",
    ":?",
    ";",
    ";&",
    ";;",
    ";;&",
    "<",
    "<&",
    "<&-",
    "<(",
    "<<",
    "<<-",
    "<<<",
    "<<=",
    "<=",
    "=",
    "==",
    "=~",
    ">",
    ">&",
    ">&-",
    ">(",
    ">=",
    ">>",
    ">>=",
    ">|",
    "?",
    "@",
    "A",
    "E",
    "K",
    "L",
    "P",
    "Q",
    "U",
    "[",
    "[[",
    "]",
    "]]",
    "^",
    "^=",
    "^^",
    "`",
    "``",
    "a",
    "arithmetic_expansion",
    "array",
    "brace_expression",
    "case",
    "command_name",
    "command_substitution",
    "compound_statement",
    "concatenation",
    "declaration_command",
    "declare",
    "do",
    "do_group",
    "done",
    "elif",
    "else",
    "esac",
    "expansion",
    "export",
    "extglob_pattern",
    "fi",
    "file_descriptor",
    "file_redirect",
    "for",
    "function",
    "heredoc_body",
    "heredoc_content",
    "heredoc_end",
    "heredoc_start",
    "herestring_redirect",
    "if",
    "in",
    "k",
    "local",
    "negated_command",
    "number",
    "postfix_expression",
    "process_substitution",
    "program",
    "readonly",
    "regex",
    "select",
    "simple_expansion",
    "special_variable_name",
    "string_content",
    "subscript",
    "subshell",
    "test_command",
    "then",
    "typeset",
    "u",
    "unset",
    "unset_command",
    "unsetenv",
    "until",
    "variable_assignment",
    "variable_assignments",
    "variable_name",
    "while",
    "word",
    "{",
    "|",
    "|&",
    "|=",
    "}",
    "~",
];

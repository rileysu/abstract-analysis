use std::ffi::OsStr;

use tree_sitter::{Language as Grammar, Node};

use super::{Construct, Name, Syntax, text_on_one_line};
#[cfg(test)]
use super::{Difference, holds_a_blank_line};

pub(super) struct Rust;

impl Syntax for Rust {
    fn extensions(&self) -> &'static [&'static str] {
        &["rs"]
    }

    fn runs(&self, _program: &str) -> bool {
        false
    }

    fn grammar(&self, _extension: Option<&OsStr>) -> Grammar {
        tree_sitter_rust::LANGUAGE.into()
    }

    fn node_names(&self, construct: Construct) -> &'static [&'static str] {
        match construct {
            Construct::Comment => &["line_comment", "block_comment"],
            Construct::Function => &["function_item"],
            Construct::Closure => &["closure_expression"],
            Construct::Namespace => &["impl_item", "mod_item", "trait_item"],
            Construct::Condition | Construct::ElseIf => &["if_expression"],
            Construct::Else => &["else_clause"],
            Construct::Loop => &["for_expression", "while_expression", "loop_expression"],
            Construct::MultiwayBranch => &["match_expression"],
            Construct::Arm => &["match_arm"],
            Construct::Guard => &["match_pattern"],
            Construct::BooleanOperator => &["&&", "||"],
            Construct::BooleanGroup => {
                &["binary_expression", "let_chain", "parenthesized_expression"]
            }
            Construct::LetElse => &["let_declaration"],
            Construct::Elif | Construct::ErrorHandler | Construct::QuietDecision => &[],
            Construct::LabelledJump => &["break_expression", "continue_expression"],
            Construct::StringLiteral => &["string_literal", "raw_string_literal"],
        }
    }

    /// The one known exception is a macro named after a primitive type, such as
    /// `str![...]`, whose brackets hold only string literals or nothing. The grammar
    /// puts either the name or the `!` in an `ERROR` node.
    fn is_known_exception(&self, error: Node, tokens: &[Node], source: &[u8]) -> bool {
        let text = |token: &Node| &source[token.byte_range()];
        let is_name = |token: &Node| PRIMITIVE_TYPES.contains(&text(token));
        let at = tokens.partition_point(|token| token.start_byte() < error.start_byte());
        let bang = match text(&error) {
            b"!" if at.checked_sub(1).is_some_and(|name| is_name(&tokens[name])) => at,
            _ if is_name(&error) => at + 1,
            _ => return false,
        };
        tokens.get(bang).is_some_and(|token| text(token) == b"!")
            && holds_only_strings(&tokens[bang + 1..], source)
    }

    fn fits(&self, node: Node, construct: Construct, _source: &[u8]) -> bool {
        let after_else = || {
            node.parent()
                .is_some_and(|parent| parent.kind() == "else_clause")
        };
        match construct {
            Construct::Condition => !after_else(),
            Construct::ElseIf => after_else(),
            Construct::Arm => node.parent().is_some_and(|block| !is_free(node, block)),
            Construct::Guard => node.child_by_field_name("condition").is_some(),
            // The same tokens also write references and closures.
            Construct::BooleanOperator => node
                .parent()
                .is_some_and(|parent| matches!(parent.kind(), "binary_expression" | "let_chain")),
            Construct::BooleanGroup => {
                node.kind() != "binary_expression"
                    || node
                        .child_by_field_name("operator")
                        .is_some_and(|operator| matches!(operator.kind(), "&&" | "||"))
            }
            Construct::LetElse => node.child_by_field_name("alternative").is_some(),
            Construct::LabelledJump => {
                let mut cursor = node.walk();
                node.named_children(&mut cursor)
                    .any(|child| child.kind() == "label")
            }
            _ => true,
        }
    }

    fn bodies<'tree>(&self, node: Node<'tree>) -> Vec<Node<'tree>> {
        let body = match node.kind() {
            "if_expression" => node.child_by_field_name("consequence"),
            "let_declaration" => node.child_by_field_name("alternative"),
            // The body of an `else if` belongs to its `if`.
            "else_clause" => {
                let mut cursor = node.walk();
                node.named_children(&mut cursor)
                    .find(|child| child.kind() == "block")
            }
            _ => node.child_by_field_name("body"),
        };
        Vec::from_iter(body)
    }

    /// An `impl` is named by its type, without generic arguments.
    fn name(&self, node: Node, source: &[u8]) -> Option<Name> {
        let named = if node.kind() == "impl_item" {
            node.child_by_field_name("type")
                .map(|implemented| match implemented.kind() {
                    "generic_type" => implemented
                        .child_by_field_name("type")
                        .unwrap_or(implemented),
                    _ => implemented,
                })
        } else {
            node.child_by_field_name("name")
        };
        // A closure has no name.
        Some(Name {
            text: text_on_one_line(named?, source),
            separator: "::",
        })
    }

    #[cfg(test)]
    fn differences(&self, node: Node, source: &[u8]) -> Vec<Difference> {
        let difference = match node.kind() {
            "let_declaration" if self.fits(node, Construct::LetElse, source) => {
                Some(Difference::LetElse)
            }
            "match_pattern" if self.fits(node, Construct::Guard, source) => Some(Difference::Guard),
            "string_literal" | "raw_string_literal" if holds_a_blank_line(node, source) => {
                Some(Difference::BlankLineInString)
            }
            "match_expression" if catch_alls(node) != 1 => Some(Difference::UncountedCatchAll),
            "char_literal" if source[node.byte_range()].ends_with(b"'\"'") => {
                Some(Difference::MisreadByScc)
            }
            _ => None,
        };
        Vec::from_iter(difference)
    }

    #[cfg(test)]
    fn called<'tree>(&self, node: Node<'tree>) -> Option<Node<'tree>> {
        if node.kind() != "call_expression" {
            return None;
        }
        let mut function = node.child_by_field_name("function")?;
        loop {
            function = match function.kind() {
                "generic_function" => function.child_by_field_name("function")?,
                "scoped_identifier" => function.child_by_field_name("name")?,
                "field_expression" => function.child_by_field_name("field")?,
                _ => return Some(function),
            };
        }
    }

    #[cfg(test)]
    fn ignored_node_names(&self) -> &'static [&'static str] {
        IGNORED
    }
}

const PRIMITIVE_TYPES: &[&[u8]] = &[
    b"bool", b"char", b"str", b"u8", b"u16", b"u32", b"u64", b"u128", b"usize", b"i8", b"i16",
    b"i32", b"i64", b"i128", b"isize", b"f32", b"f64",
];

/// Whether `tokens` start with brackets that hold only string literals, commas
/// and more square brackets, as in `[["a", "b"]]`. Braces do not match, since
/// the grammar reads those of `if a == str!{} {}` as the body of the `if`.
fn holds_only_strings(tokens: &[Node], source: &[u8]) -> bool {
    let mut closers: Vec<&[u8]> = Vec::new();
    for token in tokens {
        match &source[token.byte_range()] {
            b"[" => closers.push(b"]"),
            b"(" if closers.is_empty() => closers.push(b")"),
            _ if closers.is_empty() => return false,
            b"," => {}
            close if closers.last() == Some(&close) => {
                closers.pop();
                if closers.is_empty() {
                    return true;
                }
            }
            _ if Rust.construct(*token, source) == Some(Construct::StringLiteral) => {}
            _ => return false,
        }
    }
    false
}

/// Whether an arm is no decision. A `match` covers every value, so one of its
/// arms is what remains when the others are not taken, being its unguarded `_`,
/// or its first arm when it has none.
fn is_free(arm: Node, block: Node) -> bool {
    let is_wildcard = |arm: &Node| {
        arm.child_by_field_name("pattern").is_some_and(|pattern| {
            pattern.child_by_field_name("condition").is_none()
                && pattern.child(0).is_some_and(|only| only.kind() == "_")
        })
    };
    let mut cursor = block.walk();
    let mut arms = block
        .named_children(&mut cursor)
        .filter(|child| child.kind() == "match_arm");
    // Reads the other arms for few of them, since a `match` can have thousands.
    if is_wildcard(&arm) {
        arms.find(is_wildcard) == Some(arm)
    } else {
        arms.next() == Some(arm) && !arms.any(|other| is_wildcard(&other))
    }
}

/// How many arms of a `match` are an unguarded `_` or bare name.
#[cfg(test)]
fn catch_alls(branch: Node) -> usize {
    let Some(arms) = branch.child_by_field_name("body") else {
        return 0;
    };
    let mut cursor = arms.walk();
    arms.named_children(&mut cursor)
        .filter_map(|arm| arm.child_by_field_name("pattern"))
        .filter(|pattern| pattern.child_by_field_name("condition").is_none())
        .filter(|pattern| {
            pattern
                .child(0)
                .is_some_and(|only| matches!(only.kind(), "_" | "identifier"))
        })
        .count()
}

#[cfg(test)]
const IGNORED: &[&str] = &[
    "!",
    "!=",
    "\"",
    "#",
    "$",
    "%",
    "%=",
    "&",
    "&=",
    "'",
    "(",
    ")",
    "*",
    "*/",
    "*=",
    "+",
    "+=",
    ",",
    "-",
    "-=",
    "->",
    ".",
    "..",
    "...",
    "..=",
    "/",
    "/*",
    "//",
    "/=",
    ":",
    "::",
    ";",
    "<",
    "<<",
    "<<=",
    "<=",
    "=",
    "==",
    "=>",
    ">",
    ">=",
    ">>",
    ">>=",
    "?",
    "@",
    "[",
    "]",
    "^",
    "^=",
    "_",
    "abstract_type",
    "arguments",
    "array_expression",
    "array_type",
    "as",
    "assignment_expression",
    "associated_type",
    "async",
    "async_block",
    "attribute",
    "attribute_item",
    "await",
    "await_expression",
    "base_field_initializer",
    "block",
    "boolean_literal",
    "bounded_type",
    "bracketed_type",
    "break",
    "call_expression",
    "captured_pattern",
    "char_literal",
    "closure_parameters",
    "compound_assignment_expr",
    "const",
    "const_block",
    "const_item",
    "const_parameter",
    "continue",
    "crate",
    "declaration_list",
    "default",
    "doc_comment",
    "dyn",
    "dynamic_type",
    "else",
    "empty_statement",
    "enum",
    "enum_item",
    "enum_variant",
    "enum_variant_list",
    "escape_sequence",
    "expr",
    "expr_2021",
    "expression_statement",
    "extern",
    "extern_crate_declaration",
    "extern_modifier",
    "false",
    "field_declaration",
    "field_declaration_list",
    "field_expression",
    "field_identifier",
    "field_initializer",
    "field_initializer_list",
    "field_pattern",
    "float_literal",
    "fn",
    "for",
    "for_lifetimes",
    "foreign_mod_item",
    "fragment_specifier",
    "function_modifiers",
    "function_signature_item",
    "function_type",
    "gen",
    "gen_block",
    "generic_function",
    "generic_pattern",
    "generic_type",
    "generic_type_with_turbofish",
    "higher_ranked_trait_bound",
    "ident",
    "identifier",
    "if",
    "impl",
    "in",
    "index_expression",
    "inner_attribute_item",
    "inner_doc_comment_marker",
    "integer_literal",
    "item",
    "label",
    "let",
    "let_condition",
    "lifetime",
    "lifetime_parameter",
    "literal",
    "loop",
    "macro_definition",
    "macro_invocation",
    "macro_rule",
    "macro_rules!",
    "match",
    "match_block",
    "meta",
    "metavariable",
    "mod",
    "move",
    "mut_pattern",
    "mutable_specifier",
    "negative_literal",
    "never_type",
    "or_pattern",
    "ordered_field_declaration_list",
    "outer_doc_comment_marker",
    "parameter",
    "parameters",
    "pat",
    "pat_param",
    "path",
    "pointer_type",
    "primitive_type",
    "pub",
    "qualified_type",
    "range_expression",
    "range_pattern",
    "raw",
    "ref",
    "ref_pattern",
    "reference_expression",
    "reference_pattern",
    "reference_type",
    "remaining_field_pattern",
    "removed_trait_bound",
    "return",
    "return_expression",
    "scoped_identifier",
    "scoped_type_identifier",
    "scoped_use_list",
    "self",
    "self_parameter",
    "shebang",
    "shorthand_field_identifier",
    "shorthand_field_initializer",
    "slice_pattern",
    "source_file",
    "static",
    "static_item",
    "stmt",
    "string_content",
    "struct",
    "struct_expression",
    "struct_item",
    "struct_pattern",
    "super",
    "token_binding_pattern",
    "token_repetition",
    "token_repetition_pattern",
    "token_tree",
    "token_tree_pattern",
    "trait",
    "trait_bounds",
    "true",
    "try",
    "try_block",
    "try_expression",
    "tt",
    "tuple_expression",
    "tuple_pattern",
    "tuple_struct_pattern",
    "tuple_type",
    "ty",
    "type",
    "type_arguments",
    "type_binding",
    "type_cast_expression",
    "type_identifier",
    "type_item",
    "type_parameter",
    "type_parameters",
    "unary_expression",
    "union",
    "union_item",
    "unit_expression",
    "unit_type",
    "unsafe",
    "unsafe_block",
    "use",
    "use_as_clause",
    "use_bounds",
    "use_declaration",
    "use_list",
    "use_wildcard",
    "variadic_parameter",
    "vis",
    "visibility_modifier",
    "where",
    "where_clause",
    "where_predicate",
    "while",
    "yield",
    "yield_expression",
    "{",
    "|",
    "|=",
    "}",
];

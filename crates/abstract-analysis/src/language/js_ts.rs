//! JavaScript, JSX, TypeScript and TSX, which are one language read by three
//! grammars.

use std::{ffi::OsStr, iter};

use tree_sitter::{Language as Grammar, Node};

use super::{Construct, Name, Syntax, on_one_line, text_on_one_line};
#[cfg(test)]
use super::{Difference, holds_a_blank_line};

/// JavaScript and TypeScript, with or without JSX.
pub(super) struct JsTs;

impl Syntax for JsTs {
    fn extensions(&self) -> &'static [&'static str] {
        &["js", "jsx", "mjs", "cjs", "ts", "tsx", "mts", "cts"]
    }

    fn runs(&self, program: &str) -> bool {
        matches!(program, "node" | "deno" | "bun")
    }

    fn grammar(&self, extension: Option<&OsStr>) -> Grammar {
        match extension.and_then(OsStr::to_str) {
            Some("ts" | "mts" | "cts") => tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
            Some("tsx") => tree_sitter_typescript::LANGUAGE_TSX.into(),
            // It also reads JSX, and a script with no extension.
            _ => tree_sitter_javascript::LANGUAGE.into(),
        }
    }

    fn node_names(&self, construct: Construct) -> &'static [&'static str] {
        match construct {
            Construct::Comment => &["comment", "html_comment"],
            Construct::Function => &[
                "function_declaration",
                "generator_function_declaration",
                "method_definition",
                "arrow_function",
                "function_expression",
                "generator_function",
            ],
            Construct::Closure => &[
                "arrow_function",
                "function_expression",
                "generator_function",
            ],
            Construct::Namespace => &[
                "class_declaration",
                "abstract_class_declaration",
                "class",
                "internal_module",
                "module",
                "object",
            ],
            Construct::Condition => &["if_statement", "ternary_expression"],
            Construct::ElseIf => &["if_statement"],
            Construct::Else => &["else_clause"],
            Construct::Loop => &[
                "for_statement",
                "for_in_statement",
                "while_statement",
                "do_statement",
            ],
            Construct::MultiwayBranch => &["switch_statement"],
            Construct::Arm => &["switch_case"],
            Construct::ErrorHandler => &["catch_clause"],
            Construct::QuietDecision => &["??", "??="],
            Construct::BooleanOperator => &["&&", "||", "&&=", "||="],
            Construct::BooleanGroup => &[
                "binary_expression",
                "augmented_assignment_expression",
                "parenthesized_expression",
            ],
            Construct::LabelledJump => &["break_statement", "continue_statement"],
            Construct::StringLiteral => &["string", "template_string"],
            Construct::Elif | Construct::LetElse | Construct::Guard => &[],
        }
    }

    fn fits(&self, node: Node, construct: Construct, _source: &[u8]) -> bool {
        let after_else = || {
            node.parent()
                .is_some_and(|parent| parent.kind() == "else_clause")
        };
        match construct {
            Construct::Function => match node.kind() {
                "arrow_function" | "function_expression" | "generator_function" => {
                    assigned_to(node).is_some()
                }
                _ => true,
            },
            // Keywords share the names of some nodes, such as `class` and `string`.
            Construct::Closure | Construct::StringLiteral => node.is_named(),
            // An object names its functions only when it has a name itself.
            Construct::Namespace => {
                node.is_named() && (node.kind() != "object" || assigned_to(node).is_some())
            }
            Construct::Condition => node.kind() != "if_statement" || !after_else(),
            Construct::ElseIf => after_else(),
            Construct::Arm => is_arm(node),
            Construct::BooleanGroup => match node.kind() {
                "binary_expression" => is_boolean(node),
                "augmented_assignment_expression" => node
                    .child_by_field_name("operator")
                    .is_some_and(|operator| matches!(operator.kind(), "&&=" | "||=")),
                _ => true,
            },
            Construct::LabelledJump => node.child_by_field_name("label").is_some(),
            _ => true,
        }
    }

    /// The expression that a boolean one, its operator or parentheses are directly
    /// in, as the author wrote it. Types around them are no expression.
    ///
    /// The TypeScript grammars take what follows an operand with a type or `!` for a
    /// part of every operand before it too, so read `a && b!.c` as `(a && b)!.c`.
    fn expression_around<'tree>(&self, node: Node<'tree>) -> Option<Node<'tree>> {
        let mut read = node;
        if is_boolean(node) {
            while let Some(misread) = misread_around(read) {
                read = misread;
            }
        } else if node.kind() == "parenthesized_expression" {
            // In `a && (b || c)!.d`, the `.d` is around the parentheses alone.
            let ended = iter::successors(Some(node), |end| {
                let end = outside_types(*end);
                end.parent().filter(|around| {
                    is_boolean(*around) && around.child_by_field_name("right") == Some(end)
                })
            });
            if ended.skip(1).any(|ended| misread_around(ended).is_some()) {
                return None;
            }
        }
        outside_types(read).parent()
    }

    fn bodies<'tree>(&self, node: Node<'tree>) -> Vec<Node<'tree>> {
        let body = match node.kind() {
            "ternary_expression" => {
                return node
                    .child_by_field_name("consequence")
                    .into_iter()
                    .chain(node.child_by_field_name("alternative"))
                    .collect();
            }
            "if_statement" => node.child_by_field_name("consequence"),
            // The body of an `else if` belongs to its `if`.
            "else_clause" => {
                let mut cursor = node.walk();
                node.named_children(&mut cursor)
                    .find(|child| !child.is_extra() && child.kind() != "if_statement")
            }
            // An arm leaves nesting as it is, though the grammar calls what it holds
            // a body.
            "switch_case" => None,
            _ => node.child_by_field_name("body"),
        };
        Vec::from_iter(body)
    }

    /// The JavaScript grammar puts the decorators of a method inside it, and the
    /// TypeScript grammars put them before it.
    fn signature_start<'tree>(&self, function: Node<'tree>) -> Node<'tree> {
        let mut cursor = function.walk();
        function
            .children(&mut cursor)
            .find(|child| !child.is_extra() && child.kind() != "decorator")
            .unwrap_or(function)
    }

    /// A function or class is named by what it is declared as or assigned to, and an
    /// unnamed function by the call it is given to and that call's first string.
    fn name(&self, node: Node, source: &[u8]) -> Option<Name> {
        // The name of a function expression is its own business, so does not name it.
        let declared = match node.kind() {
            "function_expression" | "generator_function" => None,
            _ => node.child_by_field_name("name"),
        };
        let text = |node: Node| text_on_one_line(node, source);
        let dotted = |text| Name {
            text,
            separator: ".",
        };
        if let Some(declared) = declared {
            return Some(dotted(text(declared)));
        }
        if let Some(holder) = assigned_to(node) {
            let target = match holder.kind() {
                "variable_declarator" | "public_field_definition" => {
                    holder.child_by_field_name("name")
                }
                "pair" => holder.child_by_field_name("key"),
                "field_definition" => holder.child_by_field_name("property"),
                "assignment_expression" | "augmented_assignment_expression" => {
                    holder.child_by_field_name("left")
                }
                _ => None,
            };
            return Some(dotted(target.map_or_else(|| "default".to_owned(), text)));
        }
        let arguments = node
            .parent()
            .filter(|parent| parent.kind() == "arguments")?;
        let callee = arguments.parent()?.child_by_field_name("function")?;
        let mut cursor = arguments.walk();
        let title = arguments
            .named_children(&mut cursor)
            .find(|argument| matches!(argument.kind(), "string" | "template_string"))?;
        Some(Name {
            text: format!("{}({})", callee_text(callee, source), text(title)),
            separator: " > ",
        })
    }

    #[cfg(test)]
    fn differences(&self, node: Node, source: &[u8]) -> Vec<Difference> {
        let has_no_body = |case: Node| case.child_by_field_name("body").is_none();
        let difference = match node.kind() {
            "?." | "optional_chain" => Some(Difference::OptionalChain),
            "??" => Some(Difference::NullishCoalescing),
            "&&=" | "||=" | "??=" => Some(Difference::LogicalAssignment),
            "switch_case" | "switch_default"
                if has_no_body(node)
                    && neighbouring_label(node, Node::next_named_sibling).is_some() =>
            {
                Some(Difference::SharedCaseBody)
            }
            "string" | "template_string" if holds_a_blank_line(node, source) => {
                Some(Difference::BlankLineInString)
            }
            _ => None,
        };
        let mut found = Vec::from_iter(difference);
        let text = || &source[node.byte_range()];
        let holds = |marker: &[u8]| text().windows(marker.len()).any(|at| at == marker);
        let holds_a_quote = || [b"\"", b"'", b"`"].iter().any(|quote| holds(*quote));
        let is_in_template = || {
            iter::successors(node.parent(), Node::parent)
                .any(|around| around.kind() == "template_string")
        };
        let is_misread = match node.kind() {
            "regex" => holds_a_quote() || holds(b"/*"),
            "jsx_text" => holds_a_quote(),
            "template_string" => is_in_template(),
            "comment" => holds(b"<?xml"),
            _ => false,
        };
        if is_misread {
            found.push(Difference::MisreadByScc);
        }
        found
    }

    #[cfg(test)]
    fn called<'tree>(&self, node: Node<'tree>) -> Option<Node<'tree>> {
        if node.kind() != "call_expression" {
            return None;
        }
        let function = node.child_by_field_name("function")?;
        match function.kind() {
            "member_expression" => function.child_by_field_name("property"),
            _ => Some(function),
        }
    }

    #[cfg(test)]
    fn is_bodiless_signature(&self, node: Node) -> bool {
        matches!(
            node.kind(),
            "function_signature" | "method_signature" | "abstract_method_signature"
        )
    }

    #[cfg(test)]
    fn ignored_node_names(&self) -> &'static [&'static str] {
        IGNORED
    }
}

fn is_boolean(expression: Node) -> bool {
    expression.kind() == "binary_expression"
        && expression
            .child_by_field_name("operator")
            .is_some_and(|operator| matches!(operator.kind(), "&&" | "||"))
}

/// The expression that wrongly holds a whole boolean one as its first part. It
/// binds tighter than `&&`, so could do so only with parentheses.
fn misread_around(boolean: Node) -> Option<Node> {
    let boolean = outside_types(boolean);
    boolean.parent().filter(|around| {
        let binds_tighter = match around.kind() {
            "member_expression"
            | "subscript_expression"
            | "call_expression"
            | "update_expression" => true,
            "binary_expression" => {
                !is_boolean(*around)
                    && around
                        .child_by_field_name("operator")
                        .is_some_and(|operator| operator.kind() != "??")
            }
            _ => false,
        };
        binds_tighter && around.child(0) == Some(boolean)
    })
}

/// The expression with the types and `!` that are written on it.
fn outside_types(mut expression: Node) -> Node {
    while let Some(typed) = expression.parent().filter(only_gives_a_type) {
        expression = typed;
    }
    expression
}

fn only_gives_a_type(expression: &Node) -> bool {
    matches!(
        expression.kind(),
        "as_expression"
            | "satisfies_expression"
            | "non_null_expression"
            | "type_assertion"
            | "instantiation_expression"
    )
}

/// Whether a `case` is the last of the labels that share its body, and `default`
/// is not one of them.
fn is_arm(case: Node) -> bool {
    let has_body = |label: &Node| label.child_by_field_name("body").is_some();
    if !has_body(&case) && neighbouring_label(case, Node::next_named_sibling).is_some() {
        return false;
    }
    !iter::successors(previous_label(&case), previous_label)
        .take_while(|label| !has_body(label))
        .any(|label| label.kind() == "switch_default")
}

fn previous_label<'tree>(label: &Node<'tree>) -> Option<Node<'tree>> {
    neighbouring_label(*label, Node::prev_named_sibling)
}

/// The next `case` or `default` that way.
fn neighbouring_label<'tree>(
    label: Node<'tree>,
    step: fn(&Node<'tree>) -> Option<Node<'tree>>,
) -> Option<Node<'tree>> {
    iter::successors(step(&label), step)
        .find(|sibling| matches!(sibling.kind(), "switch_case" | "switch_default"))
}

/// The syntax that gives a value its name, when it is assigned to a variable,
/// property or field, or exported as default.
fn assigned_to(mut value: Node) -> Option<Node> {
    let mut parent = value.parent()?;
    // These only wrap a value.
    while parent.kind() == "parenthesized_expression" || only_gives_a_type(&parent) {
        value = parent;
        parent = value.parent()?;
    }
    let field = match parent.kind() {
        "variable_declarator" | "pair" | "field_definition" | "public_field_definition" => "value",
        "assignment_expression" | "augmented_assignment_expression" => "right",
        // Also `export =`, which has no field.
        "export_statement" => return Some(parent),
        _ => return None,
    };
    (parent.child_by_field_name(field) == Some(value)).then_some(parent)
}

/// The source of what is called, without the arguments of the calls and the bodies
/// of the functions in it. Those can hold any code, and a change to it must not
/// rename another function. Nor must a comment, or a chain split over lines.
fn callee_text(callee: Node, source: &[u8]) -> String {
    // Each range to leave out, with what stands for it.
    let mut left_out = Vec::new();
    let mut cursor = callee.walk();
    let mut unread = vec![callee];
    while let Some(node) = unread.pop() {
        let arguments = node.child_by_field_name("arguments");
        let body = node
            .child_by_field_name("body")
            .filter(|_| JsTs.node_names(Construct::Function).contains(&node.kind()));
        let mut end = node.start_byte();
        for part in node.children(&mut cursor).filter(|part| !part.is_extra()) {
            // Only whitespace and comments stand between two parts.
            let space = if joins_without_space(node) || Some(part) == arguments {
                ""
            } else {
                " "
            };
            if end < part.start_byte() {
                left_out.push((end..part.start_byte(), space));
            }
            end = part.end_byte();
            if Some(part) == arguments {
                left_out.push((part.byte_range(), "()"));
            } else if Some(part) == body {
                left_out.push((part.byte_range(), "{}"));
            } else {
                unread.push(part);
            }
        }
    }
    left_out.sort_by_key(|(range, _)| range.start);
    let mut text = Vec::new();
    let mut copied = callee.start_byte();
    for (range, stands_for_it) in left_out {
        text.extend(&source[copied..range.start]);
        text.extend(stands_for_it.as_bytes());
        copied = range.end;
    }
    text.extend(&source[copied..callee.end_byte()]);
    on_one_line(&text)
}

/// Whether the parts of an expression are usually written with no space between
/// them, as those of a chain are.
fn joins_without_space(expression: Node) -> bool {
    matches!(
        expression.kind(),
        "call_expression"
            | "member_expression"
            | "subscript_expression"
            | "non_null_expression"
            | "parenthesized_expression"
    )
}

#[cfg(test)]
const IGNORED: &[&str] = &[
    "!",
    "!=",
    "!==",
    "\"",
    "${",
    "%",
    "%=",
    "&",
    "&=",
    "'",
    "(",
    ")",
    "*",
    "**",
    "**=",
    "*=",
    "+",
    "++",
    "+=",
    "+?:",
    ",",
    "-",
    "--",
    "-=",
    "-?:",
    ".",
    "...",
    "/",
    "/=",
    "/>",
    ":",
    ";",
    "<",
    "</",
    "<<",
    "<<=",
    "<=",
    "=",
    "==",
    "===",
    "=>",
    ">",
    ">=",
    ">>",
    ">>=",
    ">>>",
    ">>>=",
    "?",
    "?.",
    "?:",
    "@",
    "[",
    "]",
    "^",
    "^=",
    "`",
    "abstract",
    "abstract_method_signature",
    "accessibility_modifier",
    "accessor",
    "adding_type_annotation",
    "ambient_declaration",
    "any",
    "arguments",
    "array",
    "array_pattern",
    "array_type",
    "as",
    "as_expression",
    "assert",
    "asserts",
    "asserts_annotation",
    "assignment_expression",
    "assignment_pattern",
    "async",
    "await",
    "await_expression",
    "boolean",
    "break",
    "call_expression",
    "call_signature",
    "case",
    "catch",
    "class_body",
    "class_heritage",
    "class_static_block",
    "computed_property_name",
    "conditional_type",
    "const",
    "constraint",
    "construct_signature",
    "constructor_type",
    "continue",
    "debugger",
    "debugger_statement",
    "declare",
    "decorator",
    "default",
    "default_type",
    "delete",
    "do",
    "else",
    "empty_statement",
    "enum",
    "enum_assignment",
    "enum_body",
    "enum_declaration",
    "escape_sequence",
    "existential_type",
    "export",
    "export_clause",
    "export_specifier",
    "export_statement",
    "expression_statement",
    "extends",
    "extends_clause",
    "extends_type_clause",
    "false",
    "field_definition",
    "finally",
    "finally_clause",
    "flow_maybe_type",
    "for",
    "formal_parameters",
    "from",
    "function",
    "function_signature",
    "function_type",
    "generic_type",
    "get",
    "global",
    "hash_bang_line",
    "html_character_reference",
    "identifier",
    "if",
    "implements",
    "implements_clause",
    "import",
    "import_alias",
    "import_attribute",
    "import_clause",
    "import_require_clause",
    "import_specifier",
    "import_statement",
    "in",
    "index_signature",
    "index_type_query",
    "infer",
    "infer_type",
    "instanceof",
    "instantiation_expression",
    "interface",
    "interface_body",
    "interface_declaration",
    "intersection_type",
    "is",
    "jsx_attribute",
    "jsx_closing_element",
    "jsx_element",
    "jsx_expression",
    "jsx_namespace_name",
    "jsx_opening_element",
    "jsx_self_closing_element",
    "jsx_text",
    "keyof",
    "labeled_statement",
    "let",
    "lexical_declaration",
    "literal_type",
    "lookup_type",
    "mapped_type_clause",
    "member_expression",
    "meta",
    "meta_property",
    "method_signature",
    "named_imports",
    "namespace",
    "namespace_export",
    "namespace_import",
    "nested_identifier",
    "nested_type_identifier",
    "never",
    "new",
    "new_expression",
    "non_null_expression",
    "null",
    "number",
    "object_assignment_pattern",
    "object_pattern",
    "object_type",
    "of",
    "omitting_type_annotation",
    "opting_type_annotation",
    "optional_chain",
    "optional_parameter",
    "optional_type",
    "override",
    "override_modifier",
    "pair",
    "pair_pattern",
    "parenthesized_type",
    "predefined_type",
    "private",
    "private_property_identifier",
    "program",
    "property_identifier",
    "property_signature",
    "protected",
    "public",
    "public_field_definition",
    "readonly",
    "readonly_type",
    "regex",
    "regex_flags",
    "regex_pattern",
    "require",
    "required_parameter",
    "rest_pattern",
    "rest_type",
    "return",
    "return_statement",
    "satisfies",
    "satisfies_expression",
    "sequence_expression",
    "set",
    "shorthand_property_identifier",
    "shorthand_property_identifier_pattern",
    "spread_element",
    "statement_block",
    "statement_identifier",
    "static",
    "static get",
    "string_fragment",
    "subscript_expression",
    "super",
    "switch",
    "switch_body",
    "switch_default",
    "symbol",
    "target",
    "template_literal_type",
    "template_substitution",
    "template_type",
    "this",
    "this_type",
    "throw",
    "throw_statement",
    "true",
    "try",
    "try_statement",
    "tuple_type",
    "type",
    "type_alias_declaration",
    "type_annotation",
    "type_arguments",
    "type_assertion",
    "type_identifier",
    "type_parameter",
    "type_parameters",
    "type_predicate",
    "type_predicate_annotation",
    "type_query",
    "typeof",
    "unary_expression",
    "undefined",
    "union_type",
    "unique symbol",
    "unknown",
    "update_expression",
    "using",
    "using_declaration",
    "var",
    "variable_declaration",
    "variable_declarator",
    "void",
    "while",
    "with",
    "with_statement",
    "yield",
    "yield_expression",
    "{",
    "{|",
    "|",
    "|=",
    "|}",
    "}",
    "~",
];

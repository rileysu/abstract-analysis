//! The languages that can be measured, and what their grammars have in common.

mod js_ts;
mod python;
mod rust;
mod shell;

use std::ffi::OsStr;

use serde::Serialize;
use strum::{EnumIter, IntoEnumIterator};
use tree_sitter::Node;

/// A kind of syntax with the same meaning in every language.
#[derive(Clone, Copy, Debug, PartialEq, Eq, EnumIter)]
pub(crate) enum Construct {
    Comment,
    /// A function with a name and a body.
    Function,
    /// A function with no name of its own.
    Closure,
    /// Syntax whose name is part of the name of every function inside it.
    Namespace,
    /// An `if` or ternary that is not an `else if`.
    Condition,
    /// An `if` that is all that an `else` holds.
    ElseIf,
    /// A further condition of an `if` that one word writes, such as `elif`.
    Elif,
    /// An `else`, including the one of an `else if`.
    Else,
    /// A binding with an `else` that runs when it does not match.
    LetElse,
    Loop,
    /// A branch with any number of arms, such as `match` or `switch`.
    MultiwayBranch,
    /// An arm of a multi-way branch that is a decision, so not a catch-all.
    Arm,
    /// A further condition on an arm.
    Guard,
    /// Syntax that handles an error, such as `except` or `catch`.
    ErrorHandler,
    /// A decision that adds nothing to Cognitive Complexity and is no arm or
    /// guard, such as `??` or the `for` or `if` of a comprehension.
    QuietDecision,
    /// An operator that joins two conditions, such as `&&` or `or`.
    BooleanOperator,
    /// Syntax whose boolean operators are read as one sequence with those around
    /// it, being an expression made with them, or parentheses.
    BooleanGroup,
    /// A `break` or `continue` that names how far it goes.
    LabelledJump,
    StringLiteral,
}

/// Code that makes `cccc` or `scc` give another value than our rules, which is
/// the skip list of #31.
#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Difference {
    LetElse,
    Guard,
    /// `case` labels that share a body.
    SharedCaseBody,
    OptionalChain,
    /// `&&=`, `||=` or `??=`.
    LogicalAssignment,
    NullishCoalescing,
    /// `-a` or `-o`.
    TestConnective,
    UnnamedFunction,
    Recursion,
    Comprehension,
    /// An `else` on a loop or `try`.
    LoopOrTryElse,
    /// A `match` in which the arms that `cccc` takes for a catch-all, being `_`
    /// or a bare name such as `None`, are not exactly one.
    UncountedCatchAll,
    /// Text that `scc`, which knows only pairs of quotes and comment markers,
    /// takes for the start or end of a string or comment.
    MisreadByScc,
    /// A docstring that `scc` counts as code.
    DocstringNotInTripleQuotes,
    /// A string that `scc` takes for a docstring.
    TripleQuotedData,
    /// `&&` or `||` after a `<<` on one line, which `cccc` does not count.
    OperatorAfterHeredoc,
    /// A run of `&&` or `||` that goes on after a redirect, which `cccc` counts
    /// as two.
    RedirectInRun,
    /// Syntax that adds its nesting level to Cognitive Complexity, in the
    /// header of a loop. `cccc` takes a header for inside the loop.
    LoopHeader,
    /// Runs of boolean operators, as they are written, that are not the groups
    /// of operators in the syntax tree, which `cccc` counts.
    RunsUnlikeTheTree,
    BlankLineInString,
    ShebangLine,
    /// A line of a heredoc that starts with `#`.
    HashLineInHeredoc,
}

/// What a function or namespace adds to the name of a function.
pub(crate) struct Name {
    pub(crate) text: String,
    /// What stands between it and the name of a function inside it.
    pub(crate) separator: &'static str,
}

/// A language that can be measured.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, EnumIter, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Language {
    Rust,
    Python,
    /// JavaScript and TypeScript, with or without JSX.
    JsTs,
    /// Bash and POSIX sh.
    Shell,
}

impl Language {
    /// The language of a file with this extension.
    pub(crate) fn of_extension(extension: &OsStr) -> Option<Self> {
        let extension = extension.to_str()?;
        Self::iter().find(|language| language.extensions().contains(&extension))
    }

    /// The language of a file with no extension, from its first line when that
    /// is a `#!` line.
    pub(crate) fn of_shebang(line: &[u8]) -> Option<Self> {
        let line = String::from_utf8_lossy(line.strip_prefix(b"#!")?);
        let mut words = line.split_ascii_whitespace();
        let name = |path: &'_ str| path.rsplit('/').next().map(str::to_owned);
        let mut program = name(words.next()?)?;
        if program == "env" {
            // Its options and variables come before the program.
            program = name(words.find(|word| !word.starts_with('-') && !word.contains('='))?)?;
        }
        Self::iter().find(|language| language.runs(&program))
    }

    /// Whether the program of a `#!` line runs this language.
    fn runs(self, program: &str) -> bool {
        match self {
            Self::Rust => false,
            // With any version, such as `python3.12`.
            Self::Python => {
                program.trim_end_matches(|end: char| end.is_ascii_digit() || end == '.') == "python"
            }
            Self::JsTs => matches!(program, "node" | "deno" | "bun"),
            Self::Shell => matches!(program, "sh" | "bash" | "dash"),
        }
    }

    fn extensions(self) -> &'static [&'static str] {
        match self {
            Self::Rust => &["rs"],
            Self::Python => &["py", "pyi", "pyw"],
            Self::JsTs => &["js", "jsx", "mjs", "cjs", "ts", "tsx", "mts", "cts"],
            Self::Shell => &["sh", "bash"],
        }
    }

    /// The grammar that reads a file with this extension, or with none.
    pub(crate) fn grammar(self, extension: Option<&OsStr>) -> tree_sitter::Language {
        match self {
            Self::Rust => tree_sitter_rust::LANGUAGE.into(),
            Self::Python => tree_sitter_python::LANGUAGE.into(),
            Self::JsTs => js_ts::grammar(extension),
            Self::Shell => tree_sitter_bash::LANGUAGE.into(),
        }
    }

    /// Whether an `ERROR` node is known to change no value. `tokens` are those
    /// of its file, in order and without comments.
    pub(crate) fn is_known_exception(self, error: Node, tokens: &[Node], source: &[u8]) -> bool {
        match self {
            Self::Rust => rust::is_known_exception(error, tokens, source),
            Self::Python => python::is_known_exception(error, tokens, source),
            Self::JsTs => false,
            Self::Shell => false,
        }
    }

    /// What this node makes `cccc` or `scc` count differently. Recursion and
    /// unnamed functions are not among them.
    #[cfg(test)]
    pub(crate) fn differences(self, node: Node, source: &[u8]) -> Vec<Difference> {
        match self {
            Self::Rust => rust::differences(node, source),
            Self::Python => python::differences(node, source),
            Self::JsTs => js_ts::differences(node, source),
            Self::Shell => shell::differences(node, source),
        }
    }

    /// The name that a call calls, without what is before it.
    #[cfg(test)]
    pub(crate) fn called_name<'source>(
        self,
        node: Node,
        source: &'source [u8],
    ) -> Option<&'source [u8]> {
        let called = match self {
            Self::Rust => rust::called(node),
            Self::Python => python::called(node),
            Self::JsTs => js_ts::called(node),
            Self::Shell => shell::called(node),
        }?;
        Some(&source[called.byte_range()])
    }

    /// Whether a node is a signature with no body, which `cccc` can read as a
    /// function.
    #[cfg(test)]
    pub(crate) fn is_bodiless_signature(self, node: Node) -> bool {
        self == Self::JsTs && js_ts::is_bodiless_signature(node)
    }

    /// The names of the grammar's nodes that no construct needs.
    #[cfg(test)]
    fn ignored_node_names(self) -> &'static [&'static str] {
        match self {
            Self::Rust => rust::IGNORED,
            Self::Python => python::IGNORED,
            Self::JsTs => js_ts::IGNORED,
            Self::Shell => shell::IGNORED,
        }
    }

    /// The names of the grammar's nodes that are this construct, empty when the
    /// language has none.
    fn node_names(self, construct: Construct) -> &'static [&'static str] {
        match self {
            Self::Rust => rust::node_names(construct),
            Self::Python => python::node_names(construct),
            Self::JsTs => js_ts::node_names(construct),
            Self::Shell => shell::node_names(construct),
        }
    }

    /// Where the signature of a function starts, which is after any decorators
    /// that its node holds.
    pub(crate) fn signature_start(self, function: Node) -> Node {
        match self {
            Self::Rust | Self::Python | Self::Shell => function,
            Self::JsTs => js_ts::signature_start(function),
        }
    }

    /// The name of a function, namespace or closure that is scored alone, when
    /// it has one. Without one, a function is numbered and adds nothing to the
    /// names inside it.
    pub(crate) fn name(self, node: Node, source: &[u8]) -> Option<Name> {
        match self {
            Self::Rust => rust::name(node, source),
            Self::Python => python::name(node, source),
            Self::JsTs => js_ts::name(node, source),
            Self::Shell => shell::name(node, source),
        }
    }

    pub(crate) fn construct(self, node: Node, source: &[u8]) -> Option<Construct> {
        Construct::iter().find(|construct| {
            self.node_names(*construct).contains(&node.kind())
                && self.fits(node, *construct, source)
        })
    }

    /// Whether a node with one of the construct's names is that construct where
    /// it stands.
    fn fits(self, node: Node, construct: Construct, source: &[u8]) -> bool {
        match self {
            Self::Rust => rust::fits(node, construct),
            Self::Python => python::fits(node, construct, source),
            Self::JsTs => js_ts::fits(node, construct),
            Self::Shell => shell::fits(node, construct, source),
        }
    }

    /// Which operator a boolean operator is, equal for two that continue one
    /// run.
    pub(crate) fn operator<'tree>(self, node: Node<'tree>, source: &[u8]) -> &'tree str {
        match self {
            Self::Rust | Self::Python | Self::JsTs => node.kind(),
            Self::Shell => shell::operator(node, source),
        }
    }

    /// The expression that a boolean group or operator is directly part of, which
    /// a grammar can put in another place than the author wrote it.
    pub(crate) fn expression_around(self, node: Node) -> Option<Node> {
        match self {
            Self::Rust | Self::Python | Self::Shell => node.parent(),
            Self::JsTs => js_ts::expression_around(node),
        }
    }

    /// The parts of a construct that are nested inside it.
    pub(crate) fn bodies(self, node: Node) -> Vec<Option<Node>> {
        match self {
            Self::Rust => vec![rust::body(node)],
            Self::Python => python::bodies(node).to_vec(),
            Self::JsTs => js_ts::bodies(node).to_vec(),
            Self::Shell => shell::bodies(node).into_iter().map(Some).collect(),
        }
    }
}

/// Whether a line of the node holds only whitespace.
#[cfg(test)]
fn holds_a_blank_line(node: Node, source: &[u8]) -> bool {
    let mut lines = source[node.byte_range()].split(|byte| *byte == b'\n');
    // The first and last parts hold the quotes, so are no lines of their own.
    lines.next();
    lines.next_back();
    lines.any(|line| line.trim_ascii().is_empty())
}

/// The source of a node, on one line.
fn text_on_one_line(node: Node, source: &[u8]) -> String {
    on_one_line(&source[node.byte_range()])
}

/// The source with each run of whitespace as one space.
fn on_one_line(source: &[u8]) -> String {
    let words: Vec<_> = String::from_utf8_lossy(source)
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    words.join(" ")
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    #[test]
    fn every_node_name_of_each_grammar_is_mapped_or_ignored() {
        for language in Language::iter() {
            let known: BTreeSet<&str> = Construct::iter()
                .flat_map(|construct| language.node_names(construct))
                .chain(language.ignored_node_names())
                .copied()
                .collect();
            let mut unknown = BTreeSet::new();
            // Its extensions reach every grammar it has.
            for extension in language.extensions() {
                let grammar = language.grammar(Some(OsStr::new(extension)));
                for id in 0..grammar.node_kind_count() {
                    let Ok(id) = u16::try_from(id) else { continue };
                    let name = grammar.node_kind_for_id(id);
                    if grammar.node_kind_is_visible(id)
                        && let Some(name) = name.filter(|name| !known.contains(name))
                    {
                        unknown.insert(name.to_owned());
                    }
                }
            }
            assert!(
                unknown.is_empty(),
                "{language:?} has node names that are neither mapped nor ignored: {unknown:#?}"
            );
        }
    }
}

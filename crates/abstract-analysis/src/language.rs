//! The languages that can be measured, and what their grammars have in common.

mod js_ts;
mod python;
mod rust;
mod shell;

use std::ffi::OsStr;

use serde::Serialize;
use strum::{EnumIter, IntoEnumIterator};
use tree_sitter::{Language as Grammar, Node};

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
    /// A run of `&&` or `||` that goes on after a redirect, or after the pipeline
    /// that a redirected command is in, which `cccc` counts as two.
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
    /// The module of each language, which holds all that is particular to it.
    pub(crate) fn syntax(self) -> &'static dyn Syntax {
        match self {
            Self::Rust => &rust::Rust,
            Self::Python => &python::Python,
            Self::JsTs => &js_ts::JsTs,
            Self::Shell => &shell::Shell,
        }
    }

    /// The language of a file with this extension.
    pub(crate) fn of_extension(extension: &OsStr) -> Option<Self> {
        let extension = extension.to_str()?;
        Self::iter().find(|language| language.syntax().extensions().contains(&extension))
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
        Self::iter().find(|language| language.syntax().runs(&program))
    }
}

/// What a language module says of its language. A method with a body holds for a
/// language whose module does not say otherwise.
pub(crate) trait Syntax {
    /// The extensions of its files, the most usual one first.
    fn extensions(&self) -> &'static [&'static str];

    /// Whether the program of a `#!` line runs this language.
    fn runs(&self, program: &str) -> bool;

    /// The grammar that reads a file with this extension, or with none.
    fn grammar(&self, extension: Option<&OsStr>) -> Grammar;

    /// The names of the grammar's nodes that are this construct, empty when the
    /// language has none.
    fn node_names(&self, construct: Construct) -> &'static [&'static str];

    /// The names of the grammar's nodes that no construct needs.
    #[cfg(test)]
    fn ignored_node_names(&self) -> &'static [&'static str];

    /// Whether a node with one of the construct's names is that construct where
    /// it stands.
    fn fits(&self, node: Node, construct: Construct, source: &[u8]) -> bool;

    fn construct(&self, node: Node, source: &[u8]) -> Option<Construct> {
        Construct::iter().find(|construct| {
            self.node_names(*construct).contains(&node.kind())
                && self.fits(node, *construct, source)
        })
    }

    /// Whether an `ERROR` node is known to change no value. `tokens` are those
    /// of its file, in order and without comments.
    fn is_known_exception(&self, _error: Node, _tokens: &[Node], _source: &[u8]) -> bool {
        false
    }

    /// The name of a function, namespace or closure that is scored alone, when
    /// it has one. Without one, a function is numbered and adds nothing to the
    /// names inside it.
    fn name(&self, node: Node, source: &[u8]) -> Option<Name>;

    /// Where the signature of a function starts, which is after any decorators
    /// that its node holds.
    fn signature_start<'tree>(&self, function: Node<'tree>) -> Node<'tree> {
        function
    }

    /// The parts of a construct that are nested inside it.
    fn bodies<'tree>(&self, node: Node<'tree>) -> Vec<Node<'tree>>;

    /// Which operator a boolean operator is, equal for two that continue one
    /// run.
    fn operator<'tree>(&self, node: Node<'tree>, _source: &[u8]) -> &'tree str {
        node.kind()
    }

    /// The expression that a boolean group or operator is directly part of, which
    /// a grammar can put in another place than the author wrote it.
    fn expression_around<'tree>(&self, node: Node<'tree>) -> Option<Node<'tree>> {
        node.parent()
    }

    /// What this node makes `cccc` or `scc` count differently, apart from what
    /// does so in every language.
    #[cfg(test)]
    fn differences(&self, node: Node, source: &[u8]) -> Vec<Difference>;

    /// The name that a call calls, without what is before it.
    #[cfg(test)]
    fn called<'tree>(&self, node: Node<'tree>) -> Option<Node<'tree>>;

    /// Whether a node is a signature with no body, which `cccc` can read as a
    /// function.
    #[cfg(test)]
    fn is_bodiless_signature(&self, _node: Node) -> bool {
        false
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
            let syntax = language.syntax();
            let known: BTreeSet<&str> = Construct::iter()
                .flat_map(|construct| syntax.node_names(construct))
                .chain(syntax.ignored_node_names())
                .copied()
                .collect();
            let mut unknown = BTreeSet::new();
            // Its extensions reach every grammar it has.
            for extension in syntax.extensions() {
                let grammar = syntax.grammar(Some(OsStr::new(extension)));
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

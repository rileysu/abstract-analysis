//! The languages that can be measured, and what their grammars have in common.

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
    /// guard, such as a `for` or `if` of a comprehension.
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
            Self::Shell => matches!(program, "sh" | "bash" | "dash"),
        }
    }

    fn extensions(self) -> &'static [&'static str] {
        match self {
            Self::Rust => &["rs"],
            Self::Python => &["py", "pyi", "pyw"],
            Self::Shell => &["sh", "bash"],
        }
    }

    pub(crate) fn grammar(self) -> tree_sitter::Language {
        match self {
            Self::Rust => tree_sitter_rust::LANGUAGE.into(),
            Self::Python => tree_sitter_python::LANGUAGE.into(),
            Self::Shell => tree_sitter_bash::LANGUAGE.into(),
        }
    }

    /// Whether an `ERROR` node is known to change no value. `tokens` are those
    /// of its file, in order and without comments.
    pub(crate) fn is_known_exception(self, error: Node, tokens: &[Node], source: &[u8]) -> bool {
        match self {
            Self::Rust => rust::is_known_exception(error, tokens, source),
            Self::Python => python::is_known_exception(error, tokens, source),
            Self::Shell => false,
        }
    }

    /// The names of the grammar's nodes that no construct needs.
    #[cfg(test)]
    fn ignored_node_names(self) -> &'static [&'static str] {
        match self {
            Self::Rust => rust::IGNORED,
            Self::Python => python::IGNORED,
            Self::Shell => shell::IGNORED,
        }
    }

    /// The names of the grammar's nodes that are this construct, empty when the
    /// language has none.
    fn node_names(self, construct: Construct) -> &'static [&'static str] {
        match self {
            Self::Rust => rust::node_names(construct),
            Self::Python => python::node_names(construct),
            Self::Shell => shell::node_names(construct),
        }
    }

    /// The name of a function, namespace or closure that is scored alone, when
    /// it has one. Without one, a function is numbered and adds nothing to the
    /// names inside it.
    pub(crate) fn name(self, node: Node, source: &[u8]) -> Option<Name> {
        match self {
            Self::Rust => rust::name(node, source),
            Self::Python => python::name(node, source),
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
            Self::Shell => shell::fits(node, construct, source),
        }
    }

    /// Which operator a boolean operator is, equal for two that continue one
    /// run.
    pub(crate) fn operator<'tree>(self, node: Node<'tree>, source: &[u8]) -> &'tree str {
        match self {
            Self::Rust | Self::Python => node.kind(),
            Self::Shell => shell::operator(node, source),
        }
    }

    /// The parts of a construct that are nested inside it.
    pub(crate) fn bodies(self, node: Node) -> Vec<Option<Node>> {
        match self {
            Self::Rust => vec![rust::body(node)],
            Self::Python => python::bodies(node).to_vec(),
            Self::Shell => shell::bodies(node).into_iter().map(Some).collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    #[test]
    fn every_node_name_of_each_grammar_is_mapped_or_ignored() {
        for language in Language::iter() {
            let grammar = language.grammar();
            let known: BTreeSet<&str> = Construct::iter()
                .flat_map(|construct| language.node_names(construct))
                .chain(language.ignored_node_names())
                .copied()
                .collect();
            let unknown: BTreeSet<&str> = (0..grammar.node_kind_count())
                .filter_map(|id| u16::try_from(id).ok())
                .filter(|id| grammar.node_kind_is_visible(*id))
                .filter_map(|id| grammar.node_kind_for_id(id))
                .filter(|name| !known.contains(name))
                .collect();
            assert!(
                unknown.is_empty(),
                "{language:?} has node names that are neither mapped nor ignored: {unknown:#?}"
            );
        }
    }
}

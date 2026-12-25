//! The languages that can be measured, and what their grammars have in common.

mod rust;

use std::path::Path;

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
    /// An operator that joins two conditions, such as `&&` or `or`.
    BooleanOperator,
    /// Syntax whose boolean operators are read as one sequence with those around
    /// it, being an expression made with them, or parentheses.
    BooleanGroup,
    /// A `break` or `continue` that names how far it goes.
    LabelledJump,
    StringLiteral,
}

/// A language that can be measured.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, EnumIter, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Language {
    Rust,
}

impl Language {
    /// The language of a file, from its extension.
    pub(crate) fn of(path: &Path) -> Option<Self> {
        let extension = path.extension()?.to_str()?;
        Self::iter().find(|language| language.extensions().contains(&extension))
    }

    fn extensions(self) -> &'static [&'static str] {
        match self {
            Self::Rust => &["rs"],
        }
    }

    pub(crate) fn grammar(self) -> tree_sitter::Language {
        match self {
            Self::Rust => tree_sitter_rust::LANGUAGE.into(),
        }
    }

    /// Whether an `ERROR` node is known to change no value. `tokens` are those
    /// of its file, in order and without comments.
    pub(crate) fn is_known_exception(self, error: Node, tokens: &[Node], source: &[u8]) -> bool {
        match self {
            Self::Rust => rust::is_known_exception(error, tokens, source),
        }
    }

    /// The names of the grammar's nodes that no construct needs.
    #[cfg(test)]
    fn ignored_node_names(self) -> &'static [&'static str] {
        match self {
            Self::Rust => rust::IGNORED,
        }
    }

    /// The names of the grammar's nodes that are this construct, empty when the
    /// language has none.
    fn node_names(self, construct: Construct) -> &'static [&'static str] {
        match self {
            Self::Rust => rust::node_names(construct),
        }
    }

    /// The name of a function or namespace.
    pub(crate) fn name(self, node: Node, source: &[u8]) -> String {
        match self {
            Self::Rust => rust::name(node, source),
        }
    }

    pub(crate) fn construct(self, node: Node) -> Option<Construct> {
        Construct::iter().find(|construct| {
            self.node_names(*construct).contains(&node.kind()) && self.fits(node, *construct)
        })
    }

    /// Whether a node with one of the construct's names is that construct where
    /// it stands.
    fn fits(self, node: Node, construct: Construct) -> bool {
        match self {
            Self::Rust => rust::fits(node, construct),
        }
    }

    /// The part of a construct that is nested inside it, if it has one.
    pub(crate) fn body(self, node: Node) -> Option<Node> {
        match self {
            Self::Rust => rust::body(node),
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

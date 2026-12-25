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
    /// A branch taken or not on a test.
    Condition,
    Loop,
    /// A branch with any number of arms, such as `match`.
    MultiwayBranch,
    /// An arm of a multi-way branch that is a decision, so not a catch-all.
    Arm,
    /// A further condition on an arm.
    Guard,
    /// An operator that can skip its right side.
    ShortCircuit,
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
            self.node_names(*construct).contains(&node.kind()) && self.is(*construct, node)
        })
    }

    /// Whether a node with a name of the construct is one, which can depend on
    /// what is around it.
    fn is(self, construct: Construct, node: Node) -> bool {
        match self {
            Self::Rust => rust::is(construct, node),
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

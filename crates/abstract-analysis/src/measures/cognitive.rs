//! What each line adds to Cognitive Complexity, as the SonarSource white paper
//! defines it, except that recursion adds nothing.
//!
//! Each function scored alone starts at nesting 0.

use std::collections::{HashMap, HashSet};

use tree_sitter::Node;

use super::{functions::FunctionLines, nodes};
use crate::{language::Construct, parse::ParsedFile};

/// What one line adds to the Cognitive Complexity of one function.
pub(crate) struct Increment {
    /// Its index among the file's functions.
    pub(crate) function: usize,
    #[cfg_attr(not(test), expect(dead_code, reason = "only the cases read it"))]
    pub(crate) line: usize,
    pub(crate) amount: usize,
}

/// Syntax around the node being read that changes what it adds.
enum Around {
    /// A function scored alone, by its index and where its signature starts.
    Function { index: usize, start_byte: usize },
    /// A body that raises the nesting of what is inside it.
    Body,
}

pub(crate) fn increments(file: &ParsedFile, functions: &[FunctionLines]) -> Vec<Increment> {
    let language = file.language();
    let scored_alone: HashMap<usize, usize> = functions
        .iter()
        .enumerate()
        .map(|(index, function)| (function.node, index))
        .collect();
    // The bodies found in constructs that the walk has yet to reach.
    let mut bodies = HashSet::new();
    // Each with the byte where it ends.
    let mut around: Vec<(usize, Around)> = Vec::new();
    let mut increments = Vec::new();
    let mut runs = Runs::default();
    for node in nodes(file) {
        while around
            .pop_if(|(end_byte, _)| *end_byte <= node.start_byte())
            .is_some()
        {}
        if bodies.remove(&node.id()) {
            around.push((node.end_byte(), Around::Body));
        }
        if let Some(index) = scored_alone.get(&node.id()) {
            around.push((
                node.end_byte(),
                Around::Function {
                    index: *index,
                    start_byte: functions[*index].start_byte,
                },
            ));
            continue;
        }
        let Some(construct) = language.construct(node, file.source()) else {
            continue;
        };
        // A function is not yet around what comes before its signature.
        let outward = || {
            around.iter().rev().filter(|(_, around)| match around {
                Around::Function { start_byte, .. } => *start_byte <= node.start_byte(),
                Around::Body => true,
            })
        };
        let nesting = outward()
            .take_while(|(_, around)| matches!(around, Around::Body))
            .count();
        let amount = match construct {
            Construct::Condition
            | Construct::Loop
            | Construct::MultiwayBranch
            | Construct::ErrorHandler => 1 + nesting,
            Construct::Elif | Construct::Else | Construct::LetElse | Construct::LabelledJump => 1,
            Construct::BooleanGroup => {
                runs.group(node, language.expression_around(node));
                0
            }
            Construct::BooleanOperator => usize::from(runs.starts(
                language.expression_around(node),
                language.operator(node, file.source()),
            )),
            // Arms, guards and quiet decisions add nothing. An `else if` adds through its `else`, so
            // its `if` adds nothing.
            Construct::ElseIf
            | Construct::Arm
            | Construct::Guard
            | Construct::QuietDecision
            | Construct::Comment
            | Construct::StringLiteral
            | Construct::Function
            | Construct::Closure
            | Construct::Namespace => 0,
        };
        // A namespace, such as a class, only names what it holds.
        if construct != Construct::Namespace {
            bodies.extend(language.bodies(node).iter().flatten().map(Node::id));
        }
        let function = outward().find_map(|(_, around)| match around {
            Around::Function { index, .. } => Some(*index),
            Around::Body => None,
        });
        // Code outside every function counts toward no function.
        if let Some(function) = function.filter(|_| amount > 0) {
            increments.push(Increment {
                function,
                line: node.start_position().row + 1,
                amount,
            });
        }
    }
    increments
}

/// The runs of boolean operators. The walk reads the operators of one expression
/// in the order they are written, so a run ends where the operator changes.
#[derive(Default)]
struct Runs<'tree> {
    /// The outermost group around each group, both by node id.
    outermost: HashMap<usize, usize>,
    /// The last operator read in each outermost group.
    last: HashMap<usize, &'tree str>,
}

impl<'tree> Runs<'tree> {
    /// Reads a group, given the expression it is directly part of.
    fn group(&mut self, node: Node, around: Option<Node>) {
        let outermost = self.outermost(around).unwrap_or(node.id());
        self.outermost.insert(node.id(), outermost);
    }

    /// Whether an operator starts a run, given the expression it is part of.
    fn starts(&mut self, around: Option<Node>, operator: &'tree str) -> bool {
        self.outermost(around)
            .is_some_and(|outermost| self.last.insert(outermost, operator) != Some(operator))
    }

    fn outermost(&self, group: Option<Node>) -> Option<usize> {
        self.outermost.get(&group?.id()).copied()
    }
}

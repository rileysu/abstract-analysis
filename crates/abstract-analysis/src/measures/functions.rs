use std::{
    cmp::Reverse,
    collections::{BTreeSet, HashMap},
};

use super::nodes;
use crate::{language::Construct, parse::ParsedFile, report::LineRange};

/// A function and the lines that count toward it.
pub(crate) struct FunctionLines {
    /// The id of its node in the file's tree.
    pub(crate) node: usize,
    /// The names around it and its own, numbered in file order when the file has
    /// equal ones. A closure is always numbered, since it has no name of its own.
    pub(crate) name: String,
    /// From the signature to the end of the body.
    pub(crate) lines: LineRange,
    /// Its source lines. Each source line belongs to one function at most.
    pub(crate) source_lines: BTreeSet<usize>,
    /// The decisions that count toward it, in file order.
    pub(crate) decisions: Vec<Decision>,
}

/// Syntax that metrics of complexity count.
#[derive(Clone, Copy)]
pub(crate) struct Decision {
    /// Read by the hand-worked cases.
    #[cfg_attr(not(test), expect(dead_code))]
    pub(crate) line: usize,
    pub(crate) construct: Construct,
}

/// The functions of a file, in file order. A closure inside a named function is
/// part of that function.
pub(crate) fn functions(file: &ParsedFile, source_lines: &BTreeSet<usize>) -> Vec<FunctionLines> {
    let found = find(file);

    // Inner functions take their lines first.
    let mut order: Vec<_> = (0..found.len()).collect();
    order.sort_by_key(|index| (Reverse(found[*index].depth), *index));
    let mut unclaimed = source_lines.clone();
    let mut claimed = vec![BTreeSet::new(); found.len()];
    for index in order {
        let lines = &found[index].lines;
        claimed[index] = unclaimed.range(lines.start..=lines.end).copied().collect();
        unclaimed.retain(|line| !claimed[index].contains(line));
    }

    let mut totals: HashMap<String, usize> = HashMap::new();
    for function in &found {
        *totals.entry(function.name.clone()).or_default() += 1;
    }
    let mut seen: HashMap<String, usize> = HashMap::new();
    found
        .into_iter()
        .zip(claimed)
        .map(|(function, source_lines)| {
            let number = seen.entry(function.name.clone()).or_default();
            *number += 1;
            let name = if function.is_closure || totals[&function.name] > 1 {
                format!("{}#{number}", function.name)
            } else {
                function.name
            };
            FunctionLines {
                node: function.node,
                name,
                lines: function.lines,
                source_lines,
                decisions: function.decisions,
            }
        })
        .collect()
}

/// A function that is scored alone, before its lines and number are known.
struct Found {
    node: usize,
    /// Without a number.
    name: String,
    lines: LineRange,
    /// How many functions scored alone are around it.
    depth: usize,
    is_closure: bool,
    decisions: Vec<Decision>,
}

/// Syntax around the node being read that says something about it.
struct Scope {
    end_byte: usize,
    construct: Construct,
    /// What it adds to the names inside it.
    name: Option<String>,
    /// Its place in the functions found, when it is scored alone.
    scored: Option<usize>,
}

fn find(file: &ParsedFile) -> Vec<Found> {
    let language = file.language();
    let mut scopes: Vec<Scope> = Vec::new();
    let mut found: Vec<Found> = Vec::new();
    for node in nodes(file) {
        while scopes
            .pop_if(|scope| scope.end_byte <= node.start_byte())
            .is_some()
        {}
        let Some(construct) = language.construct(node) else {
            continue;
        };
        let (name, scored) = match construct {
            Construct::Comment
            | Construct::StringLiteral
            | Construct::Else
            | Construct::BooleanGroup
            | Construct::LabelledJump => continue,
            Construct::Condition
            | Construct::ElseIf
            | Construct::LetElse
            | Construct::Loop
            | Construct::MultiwayBranch
            | Construct::Arm
            | Construct::Guard
            | Construct::BooleanOperator => {
                // Code outside every function counts toward none.
                if let Some(owner) = scopes.iter().rev().find_map(|scope| scope.scored) {
                    found[owner].decisions.push(Decision {
                        line: node.start_position().row + 1,
                        construct,
                    });
                }
                continue;
            }
            Construct::Namespace => (Some(language.name(node, file.source())), false),
            Construct::Function => (Some(language.name(node, file.source())), true),
            Construct::Closure => {
                let inside_named = scopes
                    .iter()
                    .any(|scope| scope.construct == Construct::Function);
                if inside_named {
                    continue;
                }
                (None, true)
            }
        };
        let scored = scored.then_some(found.len());
        if scored.is_some() {
            let names: Vec<_> = scopes
                .iter()
                .filter_map(|scope| scope.name.as_deref())
                .chain([name.as_deref().unwrap_or("{closure}")])
                .collect();
            found.push(Found {
                node: node.id(),
                name: names.join("::"),
                lines: LineRange {
                    start: node.start_position().row + 1,
                    end: node.end_position().row + 1,
                },
                depth: scopes
                    .iter()
                    .filter(|scope| scope.construct != Construct::Namespace)
                    .count(),
                is_closure: construct == Construct::Closure,
                decisions: Vec::new(),
            });
        }
        scopes.push(Scope {
            end_byte: node.end_byte(),
            construct,
            name,
            scored,
        });
    }
    found
}

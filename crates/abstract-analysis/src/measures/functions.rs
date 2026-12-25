use std::{
    cmp::Reverse,
    collections::{BTreeSet, HashMap},
};

use tree_sitter::Node;

use super::nodes;
use crate::{
    language::{Construct, Name},
    parse::ParsedFile,
    report::LineRange,
};

/// A function and the lines that count toward it.
pub(crate) struct FunctionLines {
    /// The id of its node in the file's tree.
    pub(crate) node: usize,
    /// Where its signature starts. What its node holds before that, being
    /// decorators, is no part of it.
    pub(crate) start_byte: usize,
    /// The names around it and its own. Equal names in one file are numbered in
    /// file order from the second one. A function with no name is always
    /// numbered.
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

    let mut numbers = Numbers::default();
    found
        .into_iter()
        .zip(claimed)
        .map(|(function, source_lines)| FunctionLines {
            node: function.node,
            start_byte: function.start_byte,
            name: numbers.number(function.name, function.is_named),
            lines: function.lines,
            source_lines,
            decisions: function.decisions,
        })
        .collect()
}

/// The names around a function and its own, before any number.
fn qualified<'a>(around: impl IntoIterator<Item = &'a Name>, own: Option<&Name>) -> String {
    let mut qualified = String::new();
    for name in around {
        qualified += &name.text;
        qualified += name.separator;
    }
    qualified += own.map_or("{closure}", |name| &name.text);
    qualified
}

/// How often each name of a file has been given.
#[derive(Default)]
struct Numbers(HashMap<String, usize>);

impl Numbers {
    /// The name of the next function in file order.
    fn number(&mut self, name: String, is_named: bool) -> String {
        let number = self.0.entry(name.clone()).or_default();
        *number += 1;
        if is_named && *number == 1 {
            name
        } else {
            format!("{name}#{number}")
        }
    }
}

/// A function that is scored alone, before its lines and number are known.
struct Found {
    node: usize,
    start_byte: usize,
    /// Without a number.
    name: String,
    lines: LineRange,
    /// How many functions scored alone are around it.
    depth: usize,
    /// Whether it has a name of its own.
    is_named: bool,
    decisions: Vec<Decision>,
}

/// The line where the code of a node ends. The grammar can put the comments
/// that follow a body inside it.
fn last_line(mut node: Node) -> usize {
    let mut cursor = node.walk();
    while let Some(last) = node
        .children(&mut cursor)
        .filter(|child| !child.is_extra())
        .last()
    {
        node = last;
    }
    node.end_position().row + 1
}

/// Syntax around the node being read that says something about it.
struct Scope {
    /// Where the signature of a function starts, or where other syntax does.
    start_byte: usize,
    end_byte: usize,
    construct: Construct,
    /// What it adds to the names inside it.
    name: Option<Name>,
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
        let Some(construct) = language.construct(node, file.source()) else {
            continue;
        };
        // A function is not yet around what comes before its signature.
        let around = scopes
            .iter()
            .filter(|scope| scope.start_byte <= node.start_byte());
        let (name, scored) = match construct {
            Construct::Comment
            | Construct::StringLiteral
            | Construct::Else
            | Construct::BooleanGroup
            | Construct::LabelledJump => continue,
            Construct::Condition
            | Construct::ElseIf
            | Construct::Elif
            | Construct::ErrorHandler
            | Construct::QuietDecision
            | Construct::LetElse
            | Construct::Loop
            | Construct::MultiwayBranch
            | Construct::Arm
            | Construct::Guard
            | Construct::BooleanOperator => {
                // Code outside every function counts toward none.
                if let Some(owner) = around.rev().find_map(|scope| scope.scored) {
                    found[owner].decisions.push(Decision {
                        line: node.start_position().row + 1,
                        construct,
                    });
                }
                continue;
            }
            Construct::Namespace => (language.name(node, file.source()), false),
            Construct::Function => (language.name(node, file.source()), true),
            Construct::Closure => {
                let inside_named = around
                    .clone()
                    .any(|scope| scope.construct == Construct::Function);
                if inside_named {
                    continue;
                }
                (language.name(node, file.source()), true)
            }
        };
        let mut start_byte = node.start_byte();
        let scored = scored.then_some(found.len());
        if scored.is_some() {
            let signature = language.signature_start(node);
            start_byte = signature.start_byte();
            let names = around.clone().filter_map(|scope| scope.name.as_ref());
            found.push(Found {
                node: node.id(),
                start_byte,
                name: qualified(names, name.as_ref()),
                lines: LineRange {
                    start: signature.start_position().row + 1,
                    end: last_line(node),
                },
                depth: around
                    .filter(|scope| scope.construct != Construct::Namespace)
                    .count(),
                is_named: name.is_some(),
                decisions: Vec::new(),
            });
        }
        scopes.push(Scope {
            start_byte,
            end_byte: node.end_byte(),
            construct,
            name,
            scored,
        });
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A name as a language could give it.
    fn name(text: &str, separator: &'static str) -> Name {
        Name {
            text: text.to_owned(),
            separator,
        }
    }

    #[test]
    fn each_name_around_a_function_says_what_follows_it() {
        let suite = name("describe(\"cart\")", " > ");
        let class = name("Cart", ".");
        let test = name("it(\"adds an item\")", " > ");
        let method = name("add", ".");

        assert_eq!(
            qualified([&suite], Some(&test)),
            "describe(\"cart\") > it(\"adds an item\")"
        );
        assert_eq!(
            qualified([&suite, &class], Some(&method)),
            "describe(\"cart\") > Cart.add"
        );
        assert_eq!(qualified([&suite], None), "describe(\"cart\") > {closure}");
    }

    #[test]
    fn equal_names_are_numbered_from_the_second_and_a_missing_name_always() {
        let mut numbers = Numbers::default();
        let mut number = |text: &str, named| numbers.number(text.to_owned(), named);

        assert_eq!(number("it(\"a\")", true), "it(\"a\")");
        assert_eq!(number("{closure}", false), "{closure}#1");
        assert_eq!(number("it(\"a\")", true), "it(\"a\")#2");
        assert_eq!(number("it(\"b\")", true), "it(\"b\")");
        assert_eq!(number("{closure}", false), "{closure}#2");
    }
}

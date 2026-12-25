//! Our values of one file, and the constructs of the skip list that it holds.

use std::collections::{BTreeMap, BTreeSet};

use tree_sitter::Node;

use super::judge::{OurFile, Ours};
use crate::{
    language::{Construct, Difference, Syntax},
    measures::{FileMeasures, functions, functions::FunctionLines, nodes, sloc},
    parse::ParsedFile,
    report::LineRange,
};

/// Our values of the file, and the text of each of its functions without the
/// functions that are scored alone inside it.
pub(super) fn read_file(file: &ParsedFile) -> (OurFile, Vec<String>) {
    let measures = FileMeasures::of(file);
    let found = functions::functions(file, &sloc::source_lines(file));
    let mut ours: Vec<Ours> = measures
        .functions
        .into_iter()
        .map(|function| Ours {
            name: function.name,
            own_name: String::new(),
            line: function.lines.start,
            cc: function.cc,
            cognitive: function.cognitive_complexity,
            length: function.sloc,
            differences: BTreeSet::new(),
            cannot_be_saved_alone: false,
        })
        .collect();
    let walked = walk(file, &found, &mut ours);
    let ranges: Vec<_> = found.iter().map(|function| function.lines).collect();
    let mut texts = Vec::new();
    for (index, function) in ours.iter_mut().enumerate() {
        let (text, cannot_be_saved_alone) = alone(file.source(), &ranges, index, &walked);
        function.cannot_be_saved_alone = cannot_be_saved_alone;
        texts.push(text);
    }
    let ours = OurFile {
        sloc: measures.sloc,
        differences: walked.differences,
        other_lines: walked.other_lines,
        functions: ours,
    };
    (ours, texts)
}

/// What one walk over the tree of a file finds.
#[derive(Default)]
struct Walked {
    /// Those of the whole file.
    differences: BTreeSet<Difference>,
    other_lines: BTreeSet<usize>,
    /// The lines that start inside a string.
    lines_in_strings: BTreeSet<usize>,
}

/// Also gives each of our functions its own name and differences.
fn walk(file: &ParsedFile, found: &[FunctionLines], ours: &mut [Ours]) -> Walked {
    let syntax = file.syntax();
    let source = file.source();
    let mut walked = Walked::default();
    if source.starts_with(b"#!") && !source.starts_with(b"#![") {
        walked.differences.insert(Difference::ShebangLine);
    }
    // The name that each function writes for itself, which `cccc` prefers.
    let mut written_names = vec![None; found.len()];
    // The functions around the node being read, each with where it ends.
    let mut around: Vec<(usize, usize)> = Vec::new();
    // The loops around it, each with its parts that are inside it.
    let mut loops: Vec<(Node, Vec<Node>)> = Vec::new();
    let mut runs = Runs::default();
    for node in nodes(file) {
        while around
            .pop_if(|(end_byte, _)| *end_byte <= node.start_byte())
            .is_some()
        {}
        while loops
            .pop_if(|(around, _)| around.end_byte() <= node.start_byte())
            .is_some()
        {}
        if let Some(index) = found.iter().position(|function| function.node == node.id()) {
            around.push((node.end_byte(), index));
            ours[index].own_name = syntax
                .name(node, source)
                .map_or_else(String::new, |name| name.text);
            written_names[index] = node
                .child_by_field_name("name")
                .map(|name| &source[name.byte_range()]);
        }
        let construct = syntax.construct(node, source);
        if construct == Some(Construct::StringLiteral) {
            walked
                .lines_in_strings
                .extend(node.start_position().row + 2..=node.end_position().row + 1);
        }
        if syntax.is_bodiless_signature(node) || construct == Some(Construct::Closure) {
            walked.other_lines.insert(node.start_position().row + 1);
        }
        let owner = around
            .iter()
            .rev()
            .map(|(_, index)| *index)
            .find(|index| found[*index].start_byte <= node.start_byte());
        let mut here = syntax.differences(node, source);
        match construct {
            Some(Construct::Closure) => here.push(Difference::UnnamedFunction),
            Some(Construct::Loop) => loops.push((node, syntax.bodies(node))),
            Some(Construct::BooleanOperator) => runs.read(syntax, node, source, owner),
            _ => {}
        }
        let is_else = |node: Node| syntax.construct(node, source) == Some(Construct::Else);
        let adds_its_nesting = matches!(
            construct,
            Some(
                Construct::Condition
                    | Construct::Loop
                    | Construct::MultiwayBranch
                    | Construct::ErrorHandler
            )
        );
        if adds_its_nesting && is_in_header(node, &loops, is_else) {
            here.push(Difference::LoopHeader);
        }
        walked.differences.extend(here.iter().copied());
        if let Some(owner) = owner {
            let name = written_names[owner].unwrap_or(ours[owner].own_name.as_bytes());
            let calls = syntax
                .called(node)
                .map(|called| &source[called.byte_range()]);
            if calls == Some(name) {
                here.push(Difference::Recursion);
            }
            ours[owner].differences.extend(here);
        }
    }
    for owner in runs.unlike_the_tree() {
        ours[owner]
            .differences
            .insert(Difference::RunsUnlikeTheTree);
    }
    walked
}

/// The text of one function without the functions inside it, and whether that
/// text cannot be read on its own.
fn alone(source: &[u8], ranges: &[LineRange], index: usize, walked: &Walked) -> (String, bool) {
    let range = ranges[index];
    let lines: Vec<&[u8]> = source.split_inclusive(|byte| *byte == b'\n').collect();
    let others = || {
        ranges
            .iter()
            .enumerate()
            .filter(move |(other, _)| *other != index)
            .map(|(_, other)| other)
    };
    let is_inside = |other: &&LineRange| other.start >= range.start && other.end <= range.end;
    let shares_a_line = others().any(|other| {
        [other.start, other.end]
            .iter()
            .any(|line| [range.start, range.end].contains(line))
    });
    let cuts_a_string = std::iter::once(&range)
        .chain(others().filter(is_inside))
        .any(|cut| walked.lines_in_strings.contains(&cut.start));
    let text: Vec<u8> = (range.start..=range.end)
        .filter(|line| {
            !others()
                .filter(is_inside)
                .any(|inner| (inner.start..=inner.end).contains(line))
        })
        .flat_map(|line| lines[line - 1].iter().copied())
        .collect();
    (
        String::from_utf8_lossy(&text).into_owned(),
        shares_a_line || cuts_a_string,
    )
}

/// Whether a node is in a loop, but in none of the parts inside it.
fn is_in_header(node: Node, loops: &[(Node, Vec<Node>)], is_else: impl Fn(Node) -> bool) -> bool {
    loops.iter().any(|(around, bodies)| {
        let mut cursor = around.walk();
        *around != node
            && !bodies.iter().any(|body| holds(*body, node))
            // The `else` of a loop is no part of its header.
            && !around
                .children(&mut cursor)
                .any(|child| is_else(child) && holds(child, node))
    })
}

fn holds(outer: Node, inner: Node) -> bool {
    outer.start_byte() <= inner.start_byte() && inner.end_byte() <= outer.end_byte()
}

/// The boolean operators of each group, in the order they are written.
#[derive(Default)]
struct Runs<'tree> {
    /// By the outermost group.
    groups: BTreeMap<usize, Group<'tree>>,
}

/// One outermost group of boolean operators.
#[derive(Default)]
struct Group<'tree> {
    /// The function it counts for.
    owner: Option<usize>,
    /// Each operator, with the largest expression that holds only it and its
    /// like.
    operators: Vec<(&'tree str, usize)>,
}

impl<'tree> Runs<'tree> {
    fn read(
        &mut self,
        syntax: &dyn Syntax,
        node: Node<'tree>,
        source: &[u8],
        owner: Option<usize>,
    ) {
        let is_group =
            |node: &Node| syntax.construct(*node, source) == Some(Construct::BooleanGroup);
        let operator_of = |expression: Node<'tree>| {
            let mut cursor = expression.walk();
            expression
                .children(&mut cursor)
                .find(|child| syntax.construct(*child, source) == Some(Construct::BooleanOperator))
                .map(|operator| syntax.operator(operator, source))
        };
        let operator = syntax.operator(node, source);
        let Some(mut tree) = node.parent() else {
            return;
        };
        let mut outermost = tree;
        let mut is_in_tree = true;
        while let Some(around) = syntax.expression_around(outermost).filter(is_group) {
            match operator_of(around) {
                Some(found) if found == operator && is_in_tree => tree = around,
                Some(_) => is_in_tree = false,
                // Parentheses keep a tree together.
                None => {}
            }
            outermost = around;
        }
        let group = self.groups.entry(outermost.id()).or_default();
        group.owner = owner;
        group.operators.push((operator, tree.id()));
    }

    /// The functions with a group that has more or fewer runs than trees.
    fn unlike_the_tree(&self) -> impl Iterator<Item = usize> {
        self.groups
            .values()
            .filter_map(|Group { owner, operators }| {
                let runs = operators.chunk_by(|(a, _), (b, _)| a == b).count();
                let trees: BTreeSet<usize> = operators.iter().map(|(_, tree)| *tree).collect();
                owner.filter(|_| runs != trees.len())
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{files::SourceFile, language::Language};
    use Difference as D;

    fn read(extension: &str, source: &str) -> (OurFile, Vec<String>) {
        let file = ParsedFile::check(
            SourceFile {
                path: format!("a.{extension}").into(),
                language: Language::of_extension(extension.as_ref()).unwrap(),
                content: source.as_bytes().to_vec(),
            },
            true,
        )
        .unwrap_or_else(|errors| panic!("parse errors: {errors:?}"));
        read_file(&file)
    }

    /// The differences of the first function of the source.
    fn of_function(extension: &str, source: &str) -> Vec<Difference> {
        let (file, _) = read(extension, source);
        file.functions[0].differences.iter().copied().collect()
    }

    fn of_file(extension: &str, source: &str) -> Vec<Difference> {
        let (file, _) = read(extension, source);
        file.differences.into_iter().collect()
    }

    #[test]
    fn rust() {
        let of = |body: &str| of_function("rs", &format!("fn new() {{ {body} }}"));

        assert_eq!(of("let Some(a) = b else { return };"), [D::LetElse]);
        assert_eq!(of("match a { b if c => 1, _ => 2 };"), [D::Guard]);
        assert_eq!(of("let a = |b| b;"), [D::UnnamedFunction]);
        for call in ["new()", "Vec::new()", "a.new()", "Vec::<u8>::new()"] {
            assert_eq!(of(call), [D::Recursion], "{call}");
        }
        assert_eq!(of("let a = b?; old(c)"), []);
        assert_eq!(of("for b in match a { _ => c } {}"), [D::LoopHeader]);
        assert_eq!(of("while if a { b } else { c } {}"), [D::LoopHeader]);
        assert_eq!(of("loop { if a {} }"), []);
        for arms in [
            "B => 1, C => 2",
            "B(c) => c, D(d) => d",
            "B => 1, c => 2, _ => 3",
        ] {
            let source = format!("match a {{ {arms} }};");
            assert_eq!(of(&source), [D::UncountedCatchAll], "{arms}");
        }
        assert_eq!(of("match a { B(c) => c, _ => 1 };"), []);
        assert_eq!(of("match a { Some(b) => b, None => 1 };"), []);
        assert_eq!(of("let a = ('\"', b'\"');"), [D::MisreadByScc]);
        assert_eq!(of("let a = ('b', '\\'');"), []);
    }

    #[test]
    fn python() {
        let of = |body: &str| of_function("py", &format!("def f(a):\n    {body}\n"));

        assert_eq!(of("match a:\n        case b if c: pass"), [D::Guard]);
        assert_eq!(of("return [b for b in a]"), [D::Comprehension]);
        for compound in ["for b in a", "while a", "try: pass\n    except E"] {
            let source = format!("{compound}: pass\n    else: pass");
            assert_eq!(of(&source), [D::LoopOrTryElse], "{compound}");
        }
        let in_else = "for b in a: pass\n    else:\n        if b: pass";
        assert_eq!(of(in_else), [D::LoopOrTryElse]);
        assert_eq!(of("return lambda: a"), [D::UnnamedFunction]);
        assert_eq!(of("return a.f()"), [D::Recursion]);
        assert_eq!(of("return \"\"\"\n\n\"\"\""), [D::BlankLineInString]);
        assert_eq!(of("\"\"\"Doc.\n\n    More.\"\"\""), [D::BlankLineInString]);
        assert_eq!(of("if a: pass\n    else: pass"), []);
        for docstring in ["'a'", "\"a\"", "\"\"\"a\"\"\"  # b"] {
            assert_eq!(
                of(docstring),
                [D::DocstringNotInTripleQuotes],
                "{docstring}"
            );
        }
        assert_eq!(of("\"\"\"a\"\"\""), []);
        assert_eq!(of("g(\n\"\"\"a\"\"\")"), [D::TripleQuotedData]);
        assert_eq!(of("x = 1\n    \"\"\"a\"\"\""), [D::TripleQuotedData]);
        assert_eq!(of("x = \"\"\"a\"\"\""), []);
        assert_eq!(of("x = r\"a\\\"b\""), [D::MisreadByScc]);
        assert_eq!(of("x = [r\"a'b\", \"a\\\"b\"]"), []);
        assert_eq!(of("for b in (c if a else d): pass"), [D::LoopHeader]);
    }

    #[test]
    fn js_and_ts() {
        for extension in ["js", "ts"] {
            let of = |body: &str| of_function(extension, &format!("function f(a) {{ {body} }}"));

            assert_eq!(of("a?.b"), [D::OptionalChain], "{extension}");
            assert_eq!(of("a?.()"), [D::OptionalChain], "{extension}");
            assert_eq!(of("a ?? 1"), [D::NullishCoalescing]);
            for assignment in ["a &&= 1", "a ||= 1", "a ??= 1"] {
                assert_eq!(of(assignment), [D::LogicalAssignment], "{assignment}");
            }
            assert_eq!(
                of("switch (a) { case 1: case 2: break }"),
                [D::SharedCaseBody]
            );
            assert_eq!(of("switch (a) { case 1: break; case 2: break }"), []);
            assert_eq!(
                of("switch (a) { default: case 1: break }"),
                [D::SharedCaseBody]
            );
            assert_eq!(of("a.map((b) => b)"), [D::UnnamedFunction]);
            assert_eq!(of("a.f()"), [D::Recursion]);
            // `cccc` takes the name that the function writes for itself.
            let source = "a.b = function c() { d.c() };";
            assert_eq!(
                of_function(extension, source),
                [D::Recursion],
                "{extension}"
            );
            assert_eq!(of("return `\n\n`"), [D::BlankLineInString]);
            for quote in ["/'/", "/\"/", "/`/", "`b ${`c`}`"] {
                assert_eq!(of(quote), [D::MisreadByScc], "{quote}");
            }
            assert_eq!(of("return [/b/, `c ${d}`, \"'\"]"), []);
            for marker in ["return /[/*]/", "// <?xml> or not"] {
                assert_eq!(of(&format!("{marker}\n")), [D::MisreadByScc], "{marker}");
            }
            assert_eq!(of("for (const a of b ? c : d) {}"), [D::LoopHeader]);
            assert_eq!(of("do {} while (a ? b : c)"), [D::LoopHeader]);
            assert_eq!(of("while (a) { b ? c : d }"), []);
        }
        let (file, _) = read(
            "ts",
            "declare function a(): void;\ninterface B {\n  c(): void;\n}\n\
             abstract class D {\n  abstract e(): void;\n  f(): void;\n}\n",
        );
        assert_eq!(file.other_lines, BTreeSet::from([1, 3, 6, 7]));
    }

    #[test]
    fn jsx_text_with_a_quote() {
        let of =
            |text: &str| of_function("tsx", &format!("function f() {{ return <p>{text}</p> }}"));

        assert_eq!(of("I'm"), [D::MisreadByScc]);
        assert_eq!(of("I am"), []);
    }

    #[test]
    fn shell() {
        let of = |body: &str| of_function("sh", &format!("f() {{\n{body}\n}}\n"));

        assert_eq!(of("[ -n \"$1\" -a -n \"$2\" ]"), [D::TestConnective]);
        assert_eq!(of("test a -o b"), []);
        assert_eq!(of("case $1 in a) ;& b) : ;; esac"), [D::SharedCaseBody]);
        assert_eq!(of("case $1 in a|*) ;; esac"), [D::SharedCaseBody]);
        assert_eq!(of("case $1 in a|b) ;; *) ;; esac"), []);
        assert_eq!(of("f x"), [D::Recursion]);
        assert_eq!(of("echo '\n\n'"), [D::BlankLineInString]);
        assert_eq!(of("cat <<E\n\nE"), [D::BlankLineInString]);
        assert_eq!(of("cat <<E\n # no\nE"), [D::HashLineInHeredoc]);
        assert_eq!(of("cat <<E\nyes\nE"), []);
        for misread in [
            "a='b\\'",
            "a=\"$(c\n# b\n)\"",
            "a=\"$(b -F '\"')\"",
            "a=\"$(b \"${1##*/}\")\"",
        ] {
            assert_eq!(of(misread), [D::MisreadByScc], "{misread}");
        }
        assert_eq!(of("a=\"$(b \"$1\" 'c')\""), []);
        assert_eq!(of("cat <<E || return\nE"), [D::OperatorAfterHeredoc]);
        for split in [
            "a && b >c && d",
            "a || b && c 2>&1 && d",
            "a && b >c | d && e",
            "a && b >c | d >e && g",
        ] {
            assert_eq!(of(split), [D::RedirectInRun], "{split}");
        }
        for whole in [
            "a && b >c || d",
            "a >b && c && d",
            "a && { b && c; } >d",
            "a && b >c | d || e",
            "a >b | c && d && e",
            "a && b <<E | c || d\nE",
        ] {
            assert_eq!(of(whole), [], "{whole}");
        }
        assert_eq!(of("a && b <<E | c && d\nE"), [D::RunsUnlikeTheTree]);
    }

    #[test]
    fn runs_of_operators_that_do_not_follow_the_syntax_tree() {
        let of = |condition: &str| of_function("js", &format!("function f() {{ {condition} }}"));

        // A run that is broken and taken up again, and two that are one.
        for unlike in [
            "a && (b || c) && d",
            "a || b && c || d",
            "a && (b || c) || d",
        ] {
            assert_eq!(of(unlike), [D::RunsUnlikeTheTree], "{unlike}");
        }
        for like in [
            "a && b && c",
            "a && b || c",
            "a || b && c",
            "a && (b && c) && d",
            "(a || b) && (c || d)",
            "g(a && b) && c && !(d || e)",
        ] {
            assert_eq!(of(like), [], "{like}");
        }
    }

    #[test]
    fn text_that_starts_inside_a_string_cannot_be_saved_alone() {
        let (file, _) = read("js", "g(`a\n`, function f() {\n});\n");

        assert!(file.functions[0].cannot_be_saved_alone);

        // The function inside cannot be cut out without the start of the string.
        let (file, _) = read(
            "js",
            "function f() {\n  g(`a\n`, { h: () => {\n  } });\n}\n",
        );

        assert!(file.functions[0].cannot_be_saved_alone);
    }

    #[test]
    fn a_shebang_line_is_a_difference_of_the_file() {
        assert_eq!(of_file("sh", "#!/bin/sh\necho\n"), [D::ShebangLine]);
        assert_eq!(of_file("rs", "#![allow(unused)]\n"), []);
    }

    #[test]
    fn a_construct_counts_for_the_innermost_function_around_it() {
        let (file, _) = read(
            "py",
            "def f(a):\n    def g():\n        return a.f() or [b for b in a]\n",
        );

        assert_eq!(file.functions[0].differences, BTreeSet::new());
        assert_eq!(
            file.functions[1].differences,
            BTreeSet::from([D::Comprehension])
        );
    }

    #[test]
    fn a_function_is_saved_without_the_functions_named_inside_it() {
        let (file, texts) = read(
            "py",
            "x = 1\ndef f():\n    a()\n    def g():\n        b()\n    c()\n",
        );

        assert_eq!(
            texts,
            [
                "def f():\n    a()\n    c()\n",
                "    def g():\n        b()\n"
            ]
        );
        assert!(!file.functions[0].cannot_be_saved_alone);
    }

    #[test]
    fn functions_that_share_a_first_or_last_line_cannot_be_saved_alone() {
        let (file, _) = read("rs", "fn a() {} fn b() {}\nfn c() {\n    fn d() {} }\n");

        let shares: Vec<_> = file
            .functions
            .iter()
            .map(|f| f.cannot_be_saved_alone)
            .collect();
        assert_eq!(shares, [true, true, true, true]);
    }
}

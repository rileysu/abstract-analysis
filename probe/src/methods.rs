//! The ways of parsing a file that are compared.

use std::{collections::BTreeSet, ops::Range, sync::LazyLock, time::{Duration, Instant}};

use regex::Regex;
use tree_sitter::{Language, Node, Parser, Tree};
use tree_sitter_language::LanguageFn;

unsafe extern "C" {
    fn patched_rust() -> *const ();
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Method {
    /// tree-sitter-rust 0.24.2, unchanged.
    Baseline,
    /// The grammar accepts primitive type names as macro names.
    Grammar,
    /// Replace the text `str!` in every file, with no check of what is around it.
    PlainText,
    /// Rename each match of the text rule in every file.
    RenameAll,
    /// Rename each match of the text rule, only in files that fail to parse.
    RenameOnError,
    /// As `RenameOnError`, then undo each rename that did not become a macro name.
    RenameChecked,
}

impl Method {
    pub const ALL: [Method; 6] =
        [Method::Baseline, Method::Grammar, Method::PlainText, Method::RenameAll, Method::RenameOnError, Method::RenameChecked];

    pub fn label(self) -> &'static str {
        match self {
            Method::Baseline => "baseline",
            Method::Grammar => "grammar",
            Method::PlainText => "plain-text",
            Method::RenameAll => "rename-all",
            Method::RenameOnError => "rename-on-error",
            Method::RenameChecked => "rename-checked",
        }
    }
}

pub struct Parsed {
    pub tree: Tree,
    pub time: Duration,
}

pub struct Parsers {
    official: Parser,
    patched: Parser,
}

impl Parsers {
    pub fn new() -> Self {
        let parser = |language: LanguageFn| {
            let mut parser = Parser::new();
            parser.set_language(&Language::from(language)).expect("grammar ABI is supported");
            parser
        };
        // SAFETY: build.rs links `patched_rust`, the entry point of a generated parser.
        let patched = unsafe { LanguageFn::from_raw(patched_rust) };
        Self { official: parser(tree_sitter_rust::LANGUAGE), patched: parser(patched) }
    }

    pub fn parse(&mut self, method: Method, source: &str) -> Parsed {
        let start = Instant::now();
        let tree = match method {
            Method::Baseline => self.official(source),
            Method::Grammar => self.patched.parse(source, None).expect("no timeout is set"),
            Method::PlainText => self.official(&source.replace("str!", "xtr!")),
            Method::RenameAll => self.official(&rename(source, &candidates(source))),
            Method::RenameOnError => self.on_error(source, false),
            Method::RenameChecked => self.on_error(source, true),
        };
        Parsed { tree, time: start.elapsed() }
    }

    pub fn official(&mut self, source: &str) -> Tree {
        self.official.parse(source, None).expect("no timeout is set")
    }

    fn on_error(&mut self, source: &str, checked: bool) -> Tree {
        let first = self.official(source);
        if !first.root_node().has_error() {
            return first;
        }
        let found = candidates(source);
        if found.is_empty() {
            return first;
        }
        let tree = self.official(&rename(source, &found));
        if !checked {
            return tree;
        }
        let names = macro_names(&tree);
        let kept: Vec<_> = found.iter().filter(|at| names.contains(&at.start)).cloned().collect();
        if kept.len() == found.len() { tree } else { self.official(&rename(source, &kept)) }
    }
}

/// The text rule. A primitive type name, then `!`, then an opening delimiter,
/// with white space allowed between them. The character before the name must not
/// continue an identifier, start a raw identifier or metavariable, or end a path.
pub fn candidates(source: &str) -> Vec<Range<usize>> {
    static CALL: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?:^|[^\p{XID_Continue}#$:])(str|bool|char|[iu](?:8|16|32|64|128|size)|f32|f64)\s*!\s*[(\[{]").expect("valid pattern")
    });
    CALL.captures_iter(source).filter_map(|found| found.get(1)).map(|name| name.range()).collect()
}

/// Puts `x` in place of the first byte of each name, so no offset moves. None of
/// the results, such as `xtr`, `x32` or `xool`, is a keyword.
pub fn rename(source: &str, names: &[Range<usize>]) -> String {
    let mut text = source.to_owned();
    for name in names {
        text.replace_range(name.start..name.start + 1, "x");
    }
    text
}

fn macro_names(tree: &Tree) -> BTreeSet<usize> {
    fn visit(node: Node, names: &mut BTreeSet<usize>) {
        if node.kind() == "macro_invocation"
            && let Some(name) = node.child_by_field_name("macro")
        {
            names.insert(name.start_byte());
        }
        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            visit(child, names);
        }
    }
    let mut names = BTreeSet::new();
    visit(tree.root_node(), &mut names);
    names
}

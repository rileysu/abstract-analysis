//! Throwaway answer to #24. Reads the Rust files of each repo under a directory
//! and compares the ways of parsing them. See README.md.

mod adr;
mod measures;
mod methods;
mod reference;
mod report;
mod snippets;

use std::{env, fs, path::{Path, PathBuf}};

use tree_sitter::{Node, Tree};
use walkdir::WalkDir;

use crate::{
    adr::{ErrorSite, errors},
    measures::{Function, Measures, measure},
    methods::{Method, Parsers, candidates},
    reference::reference,
};

pub const REPOS: [&str; 7] = ["bat", "cargo", "clap", "ripgrep", "ruff", "serde", "tokio"];

/// How many of the compared values differ from a reference.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct Differences {
    pub functions: bool,
    pub cc: bool,
    pub cognitive: bool,
    pub sloc: bool,
    pub comments: bool,
    pub tree: bool,
}

/// Where a method's tree differs from the baseline tree of a file with no error.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TreeChange {
    None,
    /// Only the kind of a renamed name inside another macro's arguments.
    NameKind,
    Other,
}

pub struct MethodResult {
    pub errors: Vec<ErrorSite>,
    pub functions: Vec<Function>,
    pub sloc: usize,
    pub comment_lines: usize,
    /// Set for a file with no error in the baseline.
    pub change: Option<TreeChange>,
    /// Against the file renamed by `syn` and parsed by the unchanged grammar.
    pub renamed: Option<Differences>,
    /// Against `syn` and rustc's lexer, with no tree-sitter.
    pub independent: Option<Differences>,
}

pub struct FileResult {
    pub repo: &'static str,
    pub path: String,
    /// Macros named after a primitive type, by `syn`. Nothing when it rejects the file.
    pub calls: Option<usize>,
    /// Whether the file renamed by `syn` still has a parse error.
    pub reference_error: bool,
    pub plain_matches: Vec<Place>,
    pub rule_matches: Vec<Place>,
    /// In the order of `Method::ALL`.
    pub methods: Vec<MethodResult>,
}

impl FileResult {
    pub fn of(&self, method: Method) -> &MethodResult {
        &self.methods[method as usize]
    }
}

/// What a text match lies in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Place {
    MacroName,
    MacroArgument,
    Literal,
    Comment,
    LongerIdentifier,
    Other,
}

#[derive(PartialEq, Eq)]
pub struct FlatNode<'t> {
    kind: &'t str,
    field: Option<&'t str>,
    named: bool,
    error: bool,
    missing: bool,
    start: usize,
    end: usize,
    children: u32,
}

pub fn flat(tree: &Tree) -> Vec<FlatNode<'_>> {
    let mut nodes = Vec::new();
    let mut cursor = tree.walk();
    loop {
        let node = cursor.node();
        nodes.push(FlatNode {
            kind: node.kind(),
            field: cursor.field_name(),
            named: node.is_named(),
            error: node.is_error(),
            missing: node.is_missing(),
            start: node.start_byte(),
            end: node.end_byte(),
            children: node.child_count(),
        });
        if cursor.goto_first_child() {
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return nodes;
            }
        }
    }
}

fn change(before: &[FlatNode], after: &[FlatNode]) -> TreeChange {
    if before == after {
        return TreeChange::None;
    }
    let only_names = before.len() == after.len()
        && before.iter().zip(after).all(|(a, b)| {
            a == b || (a.kind == "primitive_type" && b.kind == "identifier" && (a.start, a.end, a.field) == (b.start, b.end, b.field))
        });
    if only_names { TreeChange::NameKind } else { TreeChange::Other }
}

fn differences(found: &Measures, expected: &Measures) -> Differences {
    let ranges = |m: &Measures| m.functions.iter().map(|f| (f.first_line, f.last_line)).collect::<Vec<_>>();
    let by = |m: &Measures, value: fn(&Function) -> usize| m.functions.iter().map(value).collect::<Vec<_>>();
    Differences {
        functions: ranges(found) != ranges(expected),
        cc: by(found, |f| f.cc) != by(expected, |f| f.cc),
        cognitive: by(found, |f| f.cognitive) != by(expected, |f| f.cognitive),
        sloc: found.lines.sloc != expected.lines.sloc,
        comments: found.lines.comment != expected.lines.comment,
        tree: false,
    }
}

fn place(tree: &Tree, source: &str, at: usize) -> Place {
    let name_ends = source[at..].find('!').map_or(at, |length| at + length);
    let mut node = tree.root_node().descendant_for_byte_range(at, at + 1).expect("offset is in the file");
    let leaf: Node = node;
    loop {
        match node.kind() {
            "string_literal" | "raw_string_literal" | "char_literal" => return Place::Literal,
            "line_comment" | "block_comment" => return Place::Comment,
            _ if leaf.start_byte() < at => return Place::LongerIdentifier,
            "token_tree" | "token_repetition" => return Place::MacroArgument,
            "macro_invocation" if leaf.end_byte() <= name_ends => return Place::MacroName,
            _ => {}
        }
        match node.parent() {
            Some(parent) => node = parent,
            None => return Place::Other,
        }
    }
}

fn read(parsers: &mut Parsers, repo: &'static str, path: String, source: &str) -> FileResult {
    let reference = reference(source);
    let renamed = reference.as_ref().map(|r| parsers.official(&r.renamed));
    let renamed_measures = reference.as_ref().zip(renamed.as_ref()).map(|(r, tree)| measure(tree, &r.renamed));
    let renamed_flat = renamed.as_ref().map(flat);
    let trees = Method::ALL.map(|method| parsers.parse(method, source).tree);
    let baseline = flat(&trees[0]);
    let clean = !trees[0].root_node().has_error();
    let methods = trees
        .iter()
        .map(|tree| {
            // Same length, so the original text and the tree's offsets agree.
            let found = measure(tree, source);
            let nodes = flat(tree);
            MethodResult {
                errors: errors(tree, source),
                change: clean.then(|| change(&baseline, &nodes)),
                renamed: renamed_measures.as_ref().map(|expected| Differences {
                    tree: renamed_flat.as_ref() != Some(&nodes),
                    ..differences(&found, expected)
                }),
                independent: reference.as_ref().map(|r| Differences { cognitive: false, ..differences(&found, &r.measures) }),
                sloc: found.lines.sloc.len(),
                comment_lines: found.lines.comment.len(),
                functions: found.functions,
            }
        })
        .collect();
    let patched = &trees[Method::Grammar as usize];
    FileResult {
        repo,
        path,
        calls: reference.as_ref().map(|r| r.names.len()),
        reference_error: renamed.is_some_and(|tree| tree.root_node().has_error()),
        plain_matches: source.match_indices("str!").map(|(at, _)| place(patched, source, at)).collect(),
        rule_matches: candidates(source).iter().map(|name| place(patched, source, name.start)).collect(),
        methods,
    }
}

fn rust_files(repo: &Path) -> Vec<PathBuf> {
    let mut files: Vec<_> = WalkDir::new(repo)
        .into_iter()
        .map(|entry| entry.expect("the clone is readable").into_path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "rs") && path.is_file())
        .collect();
    files.sort();
    files
}

fn main() {
    let mut arguments = env::args_os().skip(1).map(PathBuf::from);
    let (Some(clones), Some(out)) = (arguments.next(), arguments.next()) else {
        panic!("usage: str-macro-probe <directory of clones> <directory for results>");
    };
    let mut parsers = Parsers::new();
    let mut results = Vec::new();
    let mut sources = Vec::new();
    for repo in REPOS {
        let root = clones.join(repo);
        for path in rust_files(&root) {
            let name = path.strip_prefix(&root).expect("found under the root").display().to_string();
            let bytes = fs::read(&path).expect("the clone is readable");
            if std::str::from_utf8(&bytes).is_err() {
                eprintln!("{repo}/{name} is not UTF-8, so each invalid byte is read as U+FFFD");
            }
            let source = String::from_utf8_lossy(&bytes).into_owned();
            results.push(read(&mut parsers, repo, name, &source));
            sources.push(source);
        }
    }
    fs::create_dir_all(&out).expect("the results directory can be made");
    let mut text = report::report(&results);
    text += &snippets::report(&mut parsers);
    text += &report::timing(&mut parsers, &sources);
    fs::write(out.join("results.md"), &text).expect("results are writable");
    fs::write(out.join("error-files.tsv"), report::error_files(&results)).expect("results are writable");
    print!("{text}");
}

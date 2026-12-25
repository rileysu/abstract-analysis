//! Runs the hand-worked cases in `cases/<language>/`.
//!
//! A line states what it adds after `//~`, such as `//~ sloc, comment`. A line
//! without the marker adds nothing. The marker is removed before parsing.
//!
//! `fn NAME` stands on the line where a function starts, and `in NAME` on each
//! source line that counts toward its length. `cc +N` is what a line adds to the
//! CC of a function, `cog +N` is what the line adds to Cognitive Complexity, and
//! `lookup NAME` stands on the line where a function starts whose only decision
//! is one multi-way branch.

use std::{fs, path::Path};

use super::{cognitive, comment_lines, cyclomatic, functions, sloc};
use crate::{files::SourceFile, language::Language, parse::ParsedFile};

const MARKER: &str = "//~";

/// The source without its markers, and what each line says it adds.
fn split(marked: &str) -> (String, Vec<Vec<String>>) {
    marked
        .split_inclusive('\n')
        .map(|line| {
            let text = line.trim_end_matches(['\r', '\n']);
            let ending = &line[text.len()..];
            match text.split_once(MARKER) {
                Some((code, adds)) => (
                    format!("{}{ending}", code.trim_end()),
                    adds.split(',').map(|add| add.trim().to_owned()).collect(),
                ),
                None => (line.to_owned(), Vec::new()),
            }
        })
        .unzip()
}

/// What each line of the source adds, by every measure.
fn measure(language: Language, path: &Path, source: &str, lines: usize) -> Vec<Vec<String>> {
    let file = ParsedFile::check(
        SourceFile {
            // Its extension can choose the grammar.
            path: path.to_owned(),
            language,
            content: source.as_bytes().to_vec(),
        },
        true,
    )
    .unwrap_or_else(|errors| panic!("the case has parse errors: {errors:?}"));
    let source_lines = sloc::source_lines(&file);
    let comment_lines = comment_lines::comment_lines(&file);
    let functions = functions::functions(&file, &source_lines);
    let increments = cognitive::increments(&file, &functions);
    (1..=lines)
        .map(|line| {
            let mut adds = Vec::new();
            if source_lines.contains(&line) {
                adds.push("sloc".to_owned());
            }
            if comment_lines.contains(&line) {
                adds.push("comment".to_owned());
            }
            for function in &functions {
                if function.lines.start == line {
                    adds.push(format!("fn {}", function.name));
                }
            }
            for function in &functions {
                if function.source_lines.contains(&line) {
                    adds.push(format!("in {}", function.name));
                }
            }
            for function in &functions {
                if function.lines.start == line && cyclomatic::is_lookup(&function.decisions) {
                    adds.push(format!("lookup {}", function.name));
                }
            }
            let cc: usize = functions
                .iter()
                .flat_map(|function| &function.decisions)
                .filter(|decision| decision.line == line)
                .map(|decision| cyclomatic::adds(decision.construct))
                .sum();
            if cc > 0 {
                adds.push(format!("cc +{cc}"));
            }
            let cognitive: usize = increments
                .iter()
                .filter(|increment| increment.line == line)
                .map(|increment| increment.amount)
                .sum();
            if cognitive > 0 {
                adds.push(format!("cog +{cognitive}"));
            }
            adds
        })
        .collect()
}

fn run(language: Language, directory: &str) {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("cases")
        .join(directory);
    let cases: Vec<_> = fs::read_dir(&directory)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    assert!(!cases.is_empty(), "no cases in {}", directory.display());

    let mut failures = Vec::new();
    for case in cases {
        let (source, expected) = split(&fs::read_to_string(&case).unwrap());
        let actual = measure(language, &case, &source, expected.len());
        for (index, (expected, actual)) in expected.iter().zip(&actual).enumerate() {
            if expected != actual {
                failures.push(format!(
                    "{}:{}: expected {expected:?}, got {actual:?}",
                    case.display(),
                    index + 1
                ));
            }
        }
    }
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}

#[test]
fn rust() {
    run(Language::Rust, "rust");
}

#[test]
fn python() {
    run(Language::Python, "python");
}

#[test]
fn js_ts() {
    run(Language::JsTs, "js_ts");
}

#[test]
fn shell() {
    run(Language::Shell, "shell");
}

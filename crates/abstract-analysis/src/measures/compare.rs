//! Compares the measures with `cccc` and `scc` on the real repos that `just
//! compare` clones. A function or file that holds a construct on the skip list
//! of #31 is not compared.

mod judge;
mod ours;
mod tools;

use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};

use strum::IntoEnumIterator;

use self::judge::{Measure, OurFile, Reference, Tally};
use crate::{files, language::Language, parse::ParsedFile};

/// What was compared in the files of one language.
#[derive(Default)]
struct Totals {
    /// Those with no parse error of ours.
    files: usize,
    failed_to_parse: usize,
    /// Those that `cccc` cannot read, though we can.
    unread_by_cccc: usize,
    tally: Tally,
}

/// A file that was read, and the texts of its functions.
struct Read {
    /// Under the directory of the repos.
    path: PathBuf,
    language: Language,
    /// Its name among the files that the tools read.
    name: String,
    source: Vec<u8>,
    ours: OurFile,
    texts: Vec<String>,
}

#[test]
#[ignore = "run it with `just compare`, which installs the tools and clones the repos"]
fn compare_with_cccc_and_scc() {
    let work = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/compare");
    let mut repos: Vec<PathBuf> = fs::read_dir(work.join("repos"))
        .expect("`just compare` clones the repos")
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.is_dir())
        .collect();
    repos.sort();
    assert!(!repos.is_empty(), "`just compare` clones the repos");

    let mut totals: BTreeMap<Language, Totals> = BTreeMap::new();
    let mut mismatches = Vec::new();
    // Files with a parse error on a line that writes `str![`.
    let mut withheld_by_str = Vec::new();
    for repo in repos {
        let name = PathBuf::from(repo.file_name().unwrap());
        let mut read = Vec::new();
        for source in files::select(&repo, Some(&repo), &[]).unwrap() {
            let language = source.language;
            let path = name.join(&source.path);
            let content = source.content.clone();
            let totals = totals.entry(language).or_default();
            match ParsedFile::check(source, true) {
                Ok(file) => {
                    totals.files += 1;
                    let (ours, texts) = ours::read_file(&file);
                    let extension = extension(language, &path);
                    read.push(Read {
                        name: format!("{}.{extension}", read.len()),
                        path,
                        language,
                        source: file.source().to_vec(),
                        ours,
                        texts,
                    });
                }
                Err(errors) => {
                    totals.failed_to_parse += 1;
                    let lines: Vec<&[u8]> = content.split(|byte| *byte == b'\n').collect();
                    let writes_str = |line: &[u8]| line.windows(5).any(|at| at == b"str![");
                    if let Some(error) = errors
                        .iter()
                        .find(|error| writes_str(lines[error.line - 1]))
                    {
                        withheld_by_str.push(format!("{}:{}", path.display(), error.line));
                    }
                }
            }
        }
        compare(&work, &read, &mut totals, &mut mismatches);
    }

    report(&totals, &withheld_by_str);
    let compared: BTreeSet<Language> = totals
        .iter()
        .filter(|(_, totals)| totals.tally.count(Measure::Cc).compared > 0)
        .map(|(language, _)| *language)
        .collect();
    assert_eq!(
        compared,
        Language::iter().collect(),
        "the repos cover every language"
    );
    assert!(
        mismatches.is_empty(),
        "{} mismatches\n{}",
        mismatches.len(),
        mismatches.join("\n")
    );
}

/// Its own extension, or that of its language for a file with a `#!` line.
fn extension(language: Language, path: &Path) -> String {
    let own = path.extension().and_then(|extension| extension.to_str());
    own.unwrap_or(match language {
        Language::Rust => "rs",
        Language::Python => "py",
        Language::JsTs => "js",
        Language::Shell => "sh",
    })
    .to_owned()
}

/// Judges the files of one repo against what the tools say of them.
fn compare(
    work: &Path,
    read: &[Read],
    totals: &mut BTreeMap<Language, Totals>,
    mismatches: &mut Vec<String>,
) {
    let tools = work.join("tools/bin");
    let files = work.join("work/files");
    let functions = work.join("work/functions");
    let texts: Vec<(String, &[u8])> = read
        .iter()
        .map(|file| (file.name.clone(), file.source.as_slice()))
        .collect();
    tools::save(&files, &texts);
    let texts: Vec<(String, &[u8])> = read
        .iter()
        .flat_map(|file| {
            file.texts
                .iter()
                .enumerate()
                .map(|(index, text)| (format!("{index}-{}", file.name), text.as_bytes()))
        })
        .collect();
    tools::save(&functions, &texts);

    let mut found = tools::cccc(&tools, &files);
    let sloc = tools::scc(&tools, &files);
    let lengths = tools::scc(&tools, &functions);
    for file in read {
        let totals = totals.entry(file.language).or_default();
        let theirs = Reference {
            sloc: sloc.get(&file.name).copied(),
            functions: found.remove(&file.name),
            lengths: (0..file.texts.len())
                .map(|index| lengths.get(&format!("{index}-{}", file.name)).copied())
                .collect(),
        };
        if theirs.functions.is_none() {
            totals.unread_by_cccc += 1;
        }
        mismatches.extend(judge::judge(
            &file.path,
            &file.ours,
            &theirs,
            &mut totals.tally,
        ));
    }
}

fn report(totals: &BTreeMap<Language, Totals>, withheld_by_str: &[String]) {
    for (language, totals) in totals {
        println!(
            "{language:?}: {} files parsed, {} failed to parse, {} unread by cccc",
            totals.files, totals.failed_to_parse, totals.unread_by_cccc
        );
        for measure in Measure::iter() {
            let count = totals.tally.count(measure);
            let of = if measure == Measure::Sloc {
                "files"
            } else {
                "functions"
            };
            println!(
                "  {measure}: {} {of} compared, {} skipped",
                count.compared, count.skipped
            );
        }
    }
    println!(
        "{} files withheld on a line with `str![`",
        withheld_by_str.len()
    );
    for place in withheld_by_str {
        println!("  {place}");
    }
}

//! Tables of the results.

use std::{fmt::Write, time::Duration};

use crate::{Differences, FileResult, Place, REPOS, TreeChange, adr::Metric, measures::Function, methods::{Method, Parsers}};

fn table(out: &mut String, title: &str, head: &[&str], rows: Vec<Vec<String>>) {
    writeln!(out, "\n## {title}\n\n| {} |\n| --- |{}", head.join(" | "), " ---: |".repeat(head.len() - 1)).unwrap();
    for row in rows {
        writeln!(out, "| {} |", row.join(" | ")).unwrap();
    }
}

fn count<'a>(files: impl IntoIterator<Item = &'a FileResult>, test: impl Fn(&FileResult) -> bool) -> String {
    files.into_iter().filter(|file| test(file)).count().to_string()
}

pub fn report(results: &[FileResult]) -> String {
    let mut out = String::from("# Results\n");
    let of = |repo: &'static str| results.iter().filter(move |file| file.repo == repo);
    let failing = |method: Method| move |file: &FileResult| !file.of(method).errors.is_empty();
    let labels = Method::ALL.map(Method::label);

    let mut head = vec!["Repo", "Files"];
    head.extend(labels);
    head.push("`syn` rename");
    table(&mut out, "Files with a parse error", &head, REPOS.iter().map(|&repo| {
        let mut row = vec![repo.to_owned(), of(repo).count().to_string()];
        row.extend(Method::ALL.map(|method| count(of(repo), failing(method))));
        row.push(count(of(repo), |file| file.reference_error));
        row
    }).collect());

    table(&mut out, "Causes of the errors in the baseline", &["Repo", "Files with an error", "Hold a call by `syn`", "Only cause", "Call and another cause", "Another cause only", "`syn` rejects"], REPOS.iter().map(|&repo| {
        let bad: Vec<_> = of(repo).filter(|file| failing(Method::Baseline)(file)).collect();
        let still = failing(Method::Grammar);
        let fewer = |file: &FileResult| file.of(Method::Grammar).errors.len() < file.of(Method::Baseline).errors.len();
        let bad = || bad.iter().copied();
        vec![
            repo.to_owned(),
            bad().count().to_string(),
            count(bad(), |file| file.calls.is_some_and(|calls| calls > 0)),
            count(bad(), |file| !still(file)),
            count(bad(), |file| still(file) && fewer(file)),
            count(bad(), |file| still(file) && !fewer(file)),
            count(bad(), |file| file.calls.is_none()),
        ]
    }).collect());

    let agreement = |out: &mut String, title: &str, files: &[&FileResult], pick: fn(&crate::MethodResult) -> Option<Differences>| {
        table(out, &format!("{title}, {} files", files.len()), &["Method", "Functions", "CC", "Cognitive", "SLOC", "Comment lines", "Tree"], Method::ALL.iter().map(|&method| {
            let differ = |test: fn(&Differences) -> bool| count(files.iter().copied(), |file| pick(file.of(method)).is_some_and(|d| test(&d)));
            vec![method.label().to_owned(), differ(|d| d.functions), differ(|d| d.cc), differ(|d| d.cognitive), differ(|d| d.sloc), differ(|d| d.comments), differ(|d| d.tree)]
        }).collect());
    };
    let called: Vec<_> = results.iter().filter(|file| file.calls.is_some_and(|calls| calls > 0)).collect();
    for repo in REPOS {
        let files: Vec<_> = called.iter().copied().filter(|file| file.repo == repo).collect();
        if !files.is_empty() {
            writeln!(out, "\n{repo}: {} files with {} calls, {} functions.", files.len(), files.iter().filter_map(|file| file.calls).sum::<usize>(), files.iter().map(|file| file.of(Method::Grammar).functions.len()).sum::<usize>()).unwrap();
        }
    }
    agreement(&mut out, "Files that differ from the `syn` rename", &called, |result| result.renamed);
    agreement(&mut out, "Files that differ from `syn` and rustc's lexer, among files with a call (cognitive and tree not compared)", &called, |result| result.independent);
    let clean: Vec<_> = results.iter().filter(|file| file.calls == Some(0) && !failing(Method::Baseline)(file)).collect();
    agreement(&mut out, "Files that differ from `syn` and rustc's lexer, among files with no call and no error (cognitive and tree not compared)", &clean, |result| result.independent);

    let clean = |repo| of(repo).filter(|file| !failing(Method::Baseline)(file));
    for (title, change) in [("Clean files whose tree changes in the kind of a name only", TreeChange::NameKind), ("Clean files whose tree changes in any other way", TreeChange::Other)] {
        let mut head = vec!["Repo", "Clean files"];
        head.extend(&labels[1..]);
        table(&mut out, title, &head, REPOS.iter().map(|&repo| {
            let mut row = vec![repo.to_owned(), clean(repo).count().to_string()];
            row.extend(Method::ALL[1..].iter().map(|&method| count(clean(repo), |file| file.of(method).change == Some(change))));
            row
        }).collect());
    }

    let places = [Place::MacroName, Place::MacroArgument, Place::Literal, Place::Comment, Place::LongerIdentifier, Place::Other];
    let sum = |test: &dyn Fn(&FileResult) -> usize| results.iter().map(test).sum::<usize>().to_string();
    table(&mut out, "What each text match lies in, 7 repos", &["Match", "Macro name", "Macro argument", "Literal", "Comment", "Longer identifier", "Other"], vec![
        [vec!["`str!` as plain text".to_owned()], places.map(|place| sum(&|file| file.plain_matches.iter().filter(|&&p| p == place).count())).to_vec()].concat(),
        [vec!["text rule".to_owned()], places.map(|place| sum(&|file| file.rule_matches.iter().filter(|&&p| p == place).count())).to_vec()].concat(),
    ]);

    let mut head = vec!["Repo", "Method"];
    head.extend(Metric::ALL.map(Metric::label));
    table(&mut out, "Files that withhold each metric", &head, REPOS.iter().flat_map(|&repo| Method::ALL.map(|method| {
        let mut row = vec![repo.to_owned(), method.label().to_owned()];
        row.extend(Metric::ALL.map(|metric| count(of(repo), |file| file.of(method).errors.iter().any(|error| metric.withheld_by(error)))));
        row
    })).collect());

    table(&mut out, "Metric values, whether withheld or not", &["Repo", "Method", "Functions", "SLOC", "Comment ratio", "Erosion", "Cognitive share", "Long function share"], REPOS.iter().flat_map(|&repo| Method::ALL.map(|method| {
        let files: Vec<_> = of(repo).map(|file| file.of(method)).collect();
        let functions: Vec<_> = files.iter().flat_map(|file| &file.functions).collect();
        let sloc: usize = files.iter().map(|file| file.sloc).sum();
        let comments: usize = files.iter().map(|file| file.comment_lines).sum();
        let length = |f: &Function| f.sloc as f64;
        let share = |value: fn(&Function) -> f64, test: fn(&Function) -> bool| {
            let part: f64 = functions.iter().filter(|f| test(f)).map(|f| value(f)).sum();
            format!("{:.5}", part / functions.iter().map(|f| value(f)).sum::<f64>())
        };
        vec![
            repo.to_owned(), method.label().to_owned(), functions.len().to_string(), sloc.to_string(), format!("{:.5}", comments as f64 / sloc as f64),
            share(mass, eroded), share(length, |f| f.cognitive > 15), share(length, |f| f.sloc > 60),
        ]
    })).collect());

    let functions: Vec<_> = results.iter().filter(|file| !failing(Method::Baseline)(file)).flat_map(|file| &file.of(Method::Baseline).functions).collect();
    let total: f64 = functions.iter().map(|f| mass(f)).sum();
    let part: f64 = functions.iter().filter(|f| eroded(f)).map(|f| mass(f)).sum();
    writeln!(out, "\nCheck against #17, over clean files: {} functions, {} eroded, erosion {:.3}.", functions.len(), functions.iter().filter(|f| eroded(f)).count(), part / total).unwrap();
    out
}

fn mass(function: &Function) -> f64 {
    function.cc as f64 * (function.sloc as f64).sqrt()
}

fn eroded(function: &Function) -> bool {
    function.cc > 10 && !function.lookup
}

/// Each file with an error, with the first error in the baseline and each error
/// that the changed grammar leaves.
pub fn error_files(results: &[FileResult]) -> String {
    let mut out = String::from("repo\tpath\tcalls\tbaseline_errors\tgrammar_errors\tfirst_baseline_error\tgrammar_error_sites\n");
    for file in results {
        let (before, after) = (&file.of(Method::Baseline).errors, &file.of(Method::Grammar).errors);
        let site = |error: &crate::ErrorSite| format!("{}:{:?}", error.line, error.text.chars().take(60).collect::<String>());
        if let Some(first) = before.first() {
            let calls = file.calls.map_or("rejected".to_owned(), |calls| calls.to_string());
            let left = after.iter().map(site).collect::<Vec<_>>().join(" ");
            writeln!(out, "{}\t{}\t{calls}\t{}\t{}\t{}\t{left}", file.repo, file.path, before.len(), after.len(), site(first)).unwrap();
        }
    }
    out
}

/// Total time over every file, best of 5 rounds.
pub fn timing(parsers: &mut Parsers, sources: &[String]) -> String {
    let mut out = String::new();
    let bytes: usize = sources.iter().map(String::len).sum();
    table(&mut out, &format!("Time to parse {:.1} MB, one thread, best of 5", bytes as f64 / 1e6), &["Method", "ms"], Method::ALL.iter().map(|&method| {
        let best = (0..5).map(|_| sources.iter().map(|source| parsers.parse(method, source).time).sum::<Duration>()).min().expect("5 rounds");
        vec![method.label().to_owned(), best.as_millis().to_string()]
    }).collect());
    out
}

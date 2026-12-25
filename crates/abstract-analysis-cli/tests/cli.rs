//! Runs the binary on a directory and checks what it prints and how it exits.

use std::{fs, path::Path, process::Output};

use assert_cmd::Command;
use serde_json::{Value, json};
use tempfile::TempDir;

/// A directory to measure.
struct Project(TempDir);

impl Project {
    fn new(files: &[(&str, &str)]) -> Self {
        let project = Self(tempfile::tempdir().unwrap());
        for (path, content) in files {
            project.write(path, content);
        }
        project
    }

    fn path(&self) -> &Path {
        self.0.path()
    }

    fn write(&self, path: &str, content: &str) {
        let path = self.path().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }

    fn command(&self) -> Command {
        let mut command = Command::cargo_bin("abstract-analysis").unwrap();
        command.current_dir(self.path()).arg("measure");
        command
    }

    fn json(&self) -> Value {
        parse(&self.command().args(["--format", "json"]).output().unwrap())
    }
}

fn parse(output: &Output) -> Value {
    assert!(output.status.success(), "{output:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

/// The files that explain the combined SLOC, in order.
fn files(report: &Value) -> Vec<&str> {
    report["combined"]["sloc"]["value"]["evidence"]
        .as_array()
        .unwrap()
        .iter()
        .map(|evidence| evidence["key"]["file"].as_str().unwrap())
        .collect()
}

fn sloc_evidence(path: &str, lines: u64, sloc: u64) -> Value {
    json!({
        "key": { "file": path },
        "places": [{ "path": path, "lines": { "start": 1, "end": lines }, "function": null }],
        "figures": [{ "kind": "sloc", "value": sloc as f64 }],
    })
}

#[test]
fn json_holds_the_sloc_of_rust_and_of_all_code_explained_by_files() {
    let project = Project::new(&[
        ("small.rs", "// one\nfn a() {}\n"),
        ("src/large.rs", "fn b() {\n    c();\n}\n"),
        ("notes.txt", "not code\n"),
    ]);

    let sloc = json!({ "value": {
        "number": 4.0,
        "sloc": 4,
        "functions": null,
        "evidence": [sloc_evidence("src/large.rs", 3, 3), sloc_evidence("small.rs", 2, 1)],
    }});
    let report = project.json();
    assert_eq!(report["languages"], json!({ "rust": report["combined"] }));
    assert_eq!(report["combined"]["sloc"], sloc);
    let mut header = report;
    header.as_object_mut().unwrap().remove("languages");
    header.as_object_mut().unwrap().remove("combined");
    assert_eq!(
        header,
        json!({
            "schema_version": 1,
            "tool_version": env!("CARGO_PKG_VERSION"),
            "definition_versions": {
                "sloc": 1,
                "comment_ratio": 1,
                "erosion": 1,
                "long_function_share": 1,
                "cognitive_complexity_share": 1,
            },
            "commit": null,
            "uncommitted_changes": null,
        })
    );
}

#[test]
fn json_holds_the_comment_ratio_explained_by_each_file() {
    let report = Project::new(&[
        ("a.rs", "// one\n// two\n// three\nfn a() {} // four\n"),
        ("b.rs", "fn b() {}\n"),
    ])
    .json();

    let evidence = |path: &str, lines: u64, comment_lines: f64| {
        json!({
            "key": { "file": path },
            "places": [{ "path": path, "lines": { "start": 1, "end": lines }, "function": null }],
            "figures": [
                { "kind": "comment_lines", "value": comment_lines },
                { "kind": "sloc", "value": 1.0 },
            ],
        })
    };
    assert_eq!(
        report["combined"]["comment_ratio"],
        json!({ "value": {
            "number": 2.0,
            "sloc": 2,
            "functions": 2,
            "evidence": [evidence("a.rs", 4, 4.0), evidence("b.rs", 1, 0.0)],
        }})
    );
}

/// A function of this many source lines.
fn function(signature: &str, sloc: usize) -> String {
    format!("{signature} {{\n{}}}\n", "    a();\n".repeat(sloc - 2))
}

#[test]
fn json_holds_the_long_function_share_explained_by_the_long_functions() {
    let source = [
        function("fn long()", 61),
        function("fn limit()", 60),
        format!("impl Cart {{\n{}}}\n", function("fn new()", 79)),
    ]
    .concat();
    let report = Project::new(&[("a.rs", &source)]).json();

    let evidence = |name: &str, start: u64, end: u64, sloc: f64| {
        json!({
            "key": { "function": { "path": "a.rs", "name": name } },
            "places": [{ "path": "a.rs", "lines": { "start": start, "end": end }, "function": name }],
            "figures": [{ "kind": "sloc", "value": sloc }],
        })
    };
    assert_eq!(
        report["combined"]["long_function_share"],
        json!({ "value": {
            "number": 0.7,
            "sloc": 202,
            "functions": 3,
            "evidence": [evidence("Cart::new", 123, 201, 79.0), evidence("long", 1, 61, 61.0)],
        }})
    );
}

/// A function of 7 source lines with a Cognitive Complexity of 21.
fn complex(signature: &str) -> String {
    let ifs = "if a { ".repeat(6) + &"}".repeat(6);
    format!("{signature} {{\n    {ifs}\n{}}}\n", "    a();\n".repeat(4))
}

#[test]
fn json_holds_the_cognitive_complexity_share_explained_by_the_complex_functions() {
    let source = [
        complex("fn tangled()"),
        // Its nested function takes its own lines and decisions.
        "fn simple() {\n    fn inner() {\n        if a {}\n    }\n}\n".to_owned(),
    ]
    .concat();
    let report = Project::new(&[("a.rs", &source)]).json();

    assert_eq!(
        report["combined"]["cognitive_complexity_share"],
        json!({ "value": {
            "number": 7.0 / 12.0,
            "sloc": 12,
            "functions": 3,
            "evidence": [{
                "key": { "function": { "path": "a.rs", "name": "tangled" } },
                "places": [{ "path": "a.rs", "lines": { "start": 1, "end": 7 }, "function": "tangled" }],
                "figures": [
                    { "kind": "cognitive_complexity", "value": 21.0 },
                    { "kind": "sloc", "value": 7.0 },
                ],
            }],
        }})
    );
}

#[test]
fn json_holds_the_erosion_explained_by_the_eroded_functions() {
    // CC 11 and 4 SLOC, then CC 1 and 49 SLOC, so masses of 22 and 7. The
    // lookup has CC 12 and 16 SLOC, so a mass of 48.
    let source = [
        format!(
            "fn eroded() {{\n{}\n    b();\n}}\n",
            "    ".to_owned() + &"if a {} ".repeat(10)
        ),
        function("fn simple()", 49),
        format!(
            "fn table() {{\n    match a {{\n{}    }}\n}}\n",
            (0..12)
                .map(|arm| format!("        {arm} => {{}}\n"))
                .collect::<String>()
        ),
    ]
    .concat();
    let report = Project::new(&[("a.rs", &source)]).json();

    let erosion = &report["combined"]["erosion"]["value"];
    assert_eq!(erosion["functions"], json!(3));
    assert_eq!(
        erosion["evidence"],
        json!([{
            "key": { "function": { "path": "a.rs", "name": "eroded" } },
            "places": [{ "path": "a.rs", "lines": { "start": 1, "end": 4 }, "function": "eroded" }],
            "figures": [{ "kind": "cc", "value": 11.0 }, { "kind": "sloc", "value": 4.0 }],
        }])
    );
    let number = erosion["number"].as_f64().unwrap();
    assert!(
        (number - 22.0 / (22.0 + 7.0 + 48.0)).abs() < 1e-12,
        "{number}"
    );
}

#[test]
fn a_ratio_with_a_denominator_of_0_has_no_value_and_gives_a_reason() {
    let report = Project::new(&[("a.rs", "// only a comment\n")]).json();

    let none = json!({ "no_value": "zero_denominator" });
    assert_eq!(report["combined"]["comment_ratio"], none);
    assert_eq!(report["combined"]["erosion"], none);
    assert_eq!(report["combined"]["long_function_share"], none);
    assert_eq!(report["combined"]["cognitive_complexity_share"], none);
}

#[test]
fn a_language_with_no_files_is_left_out() {
    let report = Project::new(&[("notes.txt", "not code\n")]).json();

    assert_eq!(report["languages"], json!({}));
    assert_eq!(report["combined"]["sloc"]["value"]["number"], json!(0.0));
}

const CODE: &str = "fn f() {}\n";

/// Runs git with no settings from the machine the tests run on.
fn git(directory: &Path, arguments: &[&str]) -> String {
    let output = std::process::Command::new("git")
        .current_dir(directory)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args(arguments)
        .output()
        .unwrap();
    assert!(output.status.success(), "git {arguments:?}: {output:?}");
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

#[test]
fn gitignore_files_apply_outside_a_git_repo() {
    let project = Project::new(&[
        (".gitignore", "generated/\n*.gen.rs\n"),
        ("generated/a.rs", CODE),
        ("b.gen.rs", CODE),
        ("src/.gitignore", "c.rs\n!keep.gen.rs\n"),
        ("src/c.rs", CODE),
        ("src/keep.gen.rs", CODE),
        ("kept.rs", CODE),
    ]);

    assert_eq!(files(&project.json()), ["kept.rs", "src/keep.gen.rs"]);
}

#[test]
fn global_git_ignores_ignore_files_and_info_exclude_do_not_apply() {
    let home = Project::new(&[
        (".gitconfig", "[core]\n\texcludesFile = ~/excludes\n"),
        ("excludes", "a.rs\n"),
        (".config/git/ignore", "b.rs\n"),
    ]);
    let project = Project::new(&[
        ("a.rs", CODE),
        ("b.rs", CODE),
        ("c.rs", CODE),
        ("d.rs", CODE),
        (".ignore", "c.rs\n"),
    ]);
    git(project.path(), &["init", "--quiet"]);
    project.write(".git/info/exclude", "d.rs\n");

    let output = project
        .command()
        .args(["--format", "json"])
        .env("HOME", home.path())
        .env("XDG_CONFIG_HOME", home.path().join(".config"))
        .output()
        .unwrap();

    assert_eq!(files(&parse(&output)), ["a.rs", "b.rs", "c.rs", "d.rs"]);
}

#[test]
fn hidden_files_count_and_the_git_directory_does_not() {
    let project = Project::new(&[
        (".hidden.rs", CODE),
        (".dir/a.rs", CODE),
        (".git/hooks/b.rs", CODE),
        ("nested/.git/c.rs", CODE),
    ]);

    assert_eq!(files(&project.json()), [".dir/a.rs", ".hidden.rs"]);
}

#[test]
fn symlinks_are_not_followed() {
    let elsewhere = Project::new(&[("outside.rs", CODE)]);
    let project = Project::new(&[("real.rs", CODE)]);
    let link = |target: &Path, name: &str| {
        std::os::unix::fs::symlink(target, project.path().join(name)).unwrap();
    };
    link(&elsewhere.path().join("outside.rs"), "file_link.rs");
    link(elsewhere.path(), "directory_link");
    link(Path::new("missing.rs"), "broken_link.rs");

    assert_eq!(files(&project.json()), ["real.rs"]);
}

#[test]
fn in_a_git_repo_gitignore_files_apply_from_the_repo_root_down() {
    let outside = Project::new(&[
        (".gitignore", "a.rs\n"),
        ("repo/.gitignore", "b.rs\n"),
        ("repo/sub/a.rs", CODE),
        ("repo/sub/b.rs", CODE),
    ]);
    git(&outside.path().join("repo"), &["init", "--quiet"]);

    let report = parse(
        &outside
            .command()
            .args(["repo/sub", "--format", "json"])
            .output()
            .unwrap(),
    );

    assert_eq!(files(&report), ["a.rs"]);
}

#[test]
fn outside_a_git_repo_a_gitignore_above_the_path_does_not_apply() {
    let outside = Project::new(&[(".gitignore", "a.rs\n"), ("sub/a.rs", CODE)]);

    let report = parse(
        &outside
            .command()
            .args(["sub", "--format", "json"])
            .output()
            .unwrap(),
    );

    assert_eq!(files(&report), ["a.rs"]);
}

fn revision(project: &Project) -> (Value, Value) {
    let report = project.json();
    (
        report["commit"].clone(),
        report["uncommitted_changes"].clone(),
    )
}

fn commit_all(project: &Project) -> String {
    git(project.path(), &["add", "--all"]);
    git(project.path(), &["commit", "--quiet", "-m", "c"]);
    git(project.path(), &["rev-parse", "HEAD"])
}

#[test]
fn json_holds_the_commit_and_whether_the_working_tree_has_uncommitted_changes() {
    let project = Project::new(&[("a.rs", CODE)]);
    git(project.path(), &["init", "--quiet"]);
    assert_eq!(revision(&project), (json!(null), json!(true)));

    let commit = commit_all(&project);
    assert_eq!(revision(&project), (json!(commit), json!(false)));

    project.write("a.rs", "fn g() {}\n");
    assert_eq!(revision(&project), (json!(commit), json!(true)));

    let commit = commit_all(&project);
    project.write("untracked.rs", CODE);
    assert_eq!(revision(&project), (json!(commit), json!(true)));
}

#[test]
fn a_file_that_only_global_git_settings_ignore_is_an_uncommitted_change() {
    let home = Project::new(&[
        (".gitconfig", "[core]\n\texcludesFile = ~/excludes\n"),
        ("excludes", "b.rs\n"),
    ]);
    let project = Project::new(&[("a.rs", CODE)]);
    git(project.path(), &["init", "--quiet"]);
    commit_all(&project);
    project.write("b.rs", CODE);

    let output = project
        .command()
        .args(["--format", "json"])
        .env("HOME", home.path())
        .output()
        .unwrap();

    assert_eq!(parse(&output)["uncommitted_changes"], json!(true));
}

#[test]
fn the_commit_is_of_the_repo_that_holds_the_path() {
    let other = Project::new(&[("a.rs", CODE)]);
    git(other.path(), &["init", "--quiet"]);
    commit_all(&other);
    let project = Project::new(&[("sub/b.rs", CODE)]);
    git(project.path(), &["init", "--quiet"]);
    let commit = commit_all(&project);

    // Git sets these variables inside hooks, where they name another repo.
    let output = project
        .command()
        .args(["sub", "--format", "json"])
        .env("GIT_DIR", other.path().join(".git"))
        .env("GIT_WORK_TREE", other.path())
        .output()
        .unwrap();

    assert_eq!(parse(&output)["commit"], json!(commit));
}

#[test]
fn two_runs_on_the_same_code_print_identical_json() {
    let project = Project::new(&[("a.rs", CODE), ("b/c.rs", CODE), ("d.rs", CODE)]);
    let run = || {
        project
            .command()
            .args(["--format", "json"])
            .output()
            .unwrap()
            .stdout
    };

    assert_eq!(run(), run());
}

#[test]
fn text_prints_the_first_10_pieces_of_evidence() {
    let project = Project::new(&[]);
    for number in 10..22 {
        project.write(&format!("f{number}.rs"), CODE);
    }

    for arguments in [&["--format", "text"][..], &[]] {
        let output = project.command().args(arguments).output().unwrap();
        let text = String::from_utf8(output.stdout).unwrap();

        // Once for Rust and once for all code.
        for shown in [
            "rust",
            "combined",
            "sloc 12",
            "comment_ratio 0 (sloc 12, functions 12)",
            "erosion 0 (sloc 12, functions 12)",
            "long_function_share 0 (sloc 12, functions 12)",
            "cognitive_complexity_share 0 (sloc 12, functions 12)",
        ] {
            assert!(text.contains(shown), "{shown} is not in:\n{text}");
        }
        // Once for each of SLOC and comment ratio.
        assert_eq!(text.matches("f19.rs").count(), 4, "{text}");
        assert_eq!(text.matches("f20.rs").count(), 0, "{text}");
    }
}

/// Removes all permissions, so that reading `path` fails.
fn lock(project: &Project, path: &str) {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(project.path().join(path), fs::Permissions::from_mode(0o000)).unwrap();
}

/// Lets the temporary directory be removed again.
fn unlock(project: &Project, path: &str) {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(project.path().join(path), fs::Permissions::from_mode(0o700)).unwrap();
}

fn assert_tool_error(output: &Output, named: &str) {
    let message = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert!(message.contains(named), "{named} is not in: {message}");
    assert!(output.stdout.is_empty(), "{output:?}");
}

#[test]
fn a_path_that_does_not_exist_is_a_tool_error() {
    let output = Project::new(&[]).command().arg("nowhere").output().unwrap();

    assert_tool_error(&output, "nowhere");
}

#[test]
fn a_path_that_is_not_a_directory_is_a_tool_error() {
    let project = Project::new(&[("a.rs", CODE)]);

    let output = project.command().arg("a.rs").output().unwrap();

    assert_tool_error(&output, "a.rs");
}

#[test]
fn what_cannot_be_read_is_a_tool_error_that_names_it() {
    for locked in ["sub/locked.rs", "sub/locked", "sub/.gitignore"] {
        let project = Project::new(&[
            ("sub/locked.rs", CODE),
            ("sub/locked/a.rs", CODE),
            ("sub/.gitignore", ""),
        ]);
        lock(&project, locked);

        let output = project.command().output().unwrap();
        unlock(&project, locked);

        assert_tool_error(&output, locked);
    }
}

#[test]
fn an_unreadable_gitignore_above_the_path_is_a_tool_error() {
    let project = Project::new(&[(".gitignore", ""), ("sub/a.rs", CODE)]);
    git(project.path(), &["init", "--quiet"]);
    lock(&project, ".gitignore");

    let output = project.command().arg("sub").output().unwrap();
    unlock(&project, ".gitignore");

    assert_tool_error(&output, ".gitignore");
}

#[test]
fn a_file_that_cannot_be_read_and_is_not_measured_is_not_an_error() {
    let project = Project::new(&[("a.rs", CODE), ("secret.txt", "")]);
    lock(&project, "secret.txt");

    assert_eq!(files(&project.json()), ["a.rs"]);
}

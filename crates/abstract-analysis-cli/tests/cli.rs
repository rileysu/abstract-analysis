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
            "exclude": [],
            "known_exceptions": true,
            "warning": null,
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
fn a_path_inside_the_git_directory_holds_no_files_to_measure() {
    let project = Project::new(&[("a.rs", CODE)]);
    git(project.path(), &["init", "--quiet"]);
    commit_all(&project);
    project.write(".git/hooks/b.rs", CODE);
    // The top of a working tree can be there, and is no part of what git keeps.
    let add = ["worktree", "add", "--quiet", ".git/trees/linked"];
    git(project.path(), &add);
    project.write(".git/trees/linked/src/c.rs", CODE);
    let measured = |path: &str| {
        let mut command = project.command();
        let output = command.args([path, "--format", "json"]).output().unwrap();
        files(&parse(&output)).join(" ")
    };

    for inside in [".git", ".git/hooks", ".git/trees"] {
        assert_eq!(measured(inside), "", "{inside}");
    }
    assert_eq!(measured(".git/trees/linked"), "a.rs src/c.rs");
    assert_eq!(measured(".git/trees/linked/src"), "c.rs");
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
fn a_path_that_git_ignores_holds_no_files_to_measure() {
    let project = Project::new(&[
        (".gitignore", "gen/\n/kept/*\n!/kept/sub/\n"),
        ("gen/a.rs", CODE),
        // Git reads no patterns inside a directory that it ignores.
        ("gen/.gitignore", "!*\n"),
        ("gen/sub/b.rs", CODE),
        ("kept/sub/c.rs", CODE),
        ("nested/.gitignore", "out/\n"),
        ("nested/out/d.rs", CODE),
    ]);
    git(project.path(), &["init", "--quiet"]);
    let measured = |path: &str| {
        let mut command = project.command();
        let output = command.args([path, "--format", "json"]).output().unwrap();
        files(&parse(&output)).join(" ")
    };

    for ignored in ["gen", "gen/sub", "nested/out"] {
        assert_eq!(measured(ignored), "", "{ignored}");
    }
    assert_eq!(measured("kept/sub"), "c.rs");
}

#[test]
fn an_exclude_pattern_applies_inside_the_path_only() {
    let project = Project::new(&[
        ("sub/abstract-analysis.toml", "exclude = [\"*\", \"!a.rs\"]"),
        ("sub/a.rs", CODE),
        ("sub/b.rs", CODE),
    ]);
    git(project.path(), &["init", "--quiet"]);

    let output = project
        .command()
        .args(["sub", "--format", "json"])
        .output()
        .unwrap();

    assert_eq!(files(&parse(&output)), ["a.rs"]);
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
fn a_file_that_only_info_exclude_hides_is_an_uncommitted_change() {
    let project = Project::new(&[
        (".gitignore", "ignored.rs\n"),
        ("a.rs", CODE),
        ("sub/a.rs", CODE),
    ]);
    git(project.path(), &["init", "--quiet"]);
    commit_all(&project);
    project.write(".git/info/exclude", "b.rs\n");
    project.write("ignored.rs", CODE);
    let of = |path: &str| {
        let mut command = project.command();
        let output = command.args([path, "--format", "json"]).output().unwrap();
        parse(&output)["uncommitted_changes"].clone()
    };
    assert_eq!(of("."), json!(false));

    project.write("b.rs", CODE);

    assert_eq!(of("."), json!(true));
    // It is about the whole working tree, whatever part of it is measured.
    assert_eq!(of("sub"), json!(true));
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
fn erosion_adds_up_the_files_in_the_order_of_their_paths() {
    // Its last digits depend on the order, which differs between file systems.
    let project = Project::new(&[]);
    let eroded = format!("fn eroded() {{\n{}\n}}\n", "if a {} ".repeat(10));
    project.write("a.rs", &eroded);
    let lengths = 2..40;
    for sloc in lengths.clone() {
        project.write(&format!("b{sloc:02}.rs"), &function("fn b()", sloc));
    }

    let report = project.json();

    let eroded = 11.0 * 3f64.sqrt();
    let all = lengths.fold(eroded, |all, sloc| all + (sloc as f64).sqrt());
    assert_eq!(
        report["combined"]["erosion"]["value"]["number"],
        json!(eroded / all)
    );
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

const CONFIG: &str = "abstract-analysis.toml";

#[test]
fn exclude_in_the_config_at_the_path_uses_gitignore_syntax() {
    let project = Project::new(&[
        (
            CONFIG,
            r#"exclude = ["*.min.rs", "vendor/", "gen/*.rs", "!gen/keep.rs", "/top.rs"]"#,
        ),
        ("a.min.rs", CODE),
        ("deep/er/b.min.rs", CODE),
        ("vendor/c.rs", CODE),
        ("src/vendor/d.rs", CODE),
        ("src/vendor.rs", CODE),
        ("gen/e.rs", CODE),
        ("gen/keep.rs", CODE),
        ("top.rs", CODE),
        ("src/top.rs", CODE),
    ]);

    let report = project.json();

    assert_eq!(
        files(&report),
        ["gen/keep.rs", "src/top.rs", "src/vendor.rs"]
    );
    assert_eq!(report["combined"]["sloc"]["value"]["number"], json!(3.0));
    assert_eq!(
        report["exclude"],
        json!(["*.min.rs", "vendor/", "gen/*.rs", "!gen/keep.rs", "/top.rs"])
    );
}

#[test]
fn a_config_above_the_path_is_not_picked_up() {
    let outside = Project::new(&[(CONFIG, r#"exclude = ["a.rs"]"#), ("sub/a.rs", CODE)]);
    git(outside.path(), &["init", "--quiet"]);

    let report = parse(
        &outside
            .command()
            .args(["sub", "--format", "json"])
            .output()
            .unwrap(),
    );

    assert_eq!(files(&report), ["a.rs"]);
    assert_eq!(report["exclude"], json!([]));
}

#[test]
fn the_config_option_replaces_the_config_at_the_path() {
    let project = Project::new(&[
        ("sub/abstract-analysis.toml", r#"exclude = ["a.rs"]"#),
        (
            "other.toml",
            "exclude = [\"b.rs\"]\nknown_exceptions = false\n",
        ),
        ("sub/a.rs", CODE),
        ("sub/b.rs", CODE),
    ]);

    let report = parse(
        &project
            .command()
            .args(["sub", "--config", "other.toml", "--format", "json"])
            .output()
            .unwrap(),
    );

    assert_eq!(files(&report), ["a.rs"]);
    assert_eq!(report["known_exceptions"], json!(false));
}

#[test]
fn an_unknown_key_or_an_invalid_config_is_a_tool_error_that_names_it() {
    for (config, named) in [
        ("excludes = []", "excludes"),
        ("base = \"main\"", "base"),
        ("exclude = \"vendor/\"", "exclude"),
        ("known_exceptions = 1", "known_exceptions"),
        ("exclude = [", CONFIG),
        ("exclude = [\"a{b\"]", "a{b"),
    ] {
        let project = Project::new(&[(CONFIG, config), ("a.rs", CODE)]);

        let output = project.command().output().unwrap();

        assert_tool_error(&output, named);
    }
}

#[test]
fn a_config_that_cannot_be_read_is_a_tool_error_that_names_it() {
    let project = Project::new(&[(CONFIG, "")]);
    lock(&project, CONFIG);
    let locked = project.command().output().unwrap();
    unlock(&project, CONFIG);
    let missing = project
        .command()
        .args(["--config", "missing.toml"])
        .output()
        .unwrap();

    assert_tool_error(&locked, CONFIG);
    assert_tool_error(&missing, "missing.toml");
}

/// The locations that the combined SLOC is withheld for.
fn withheld(report: &Value) -> Vec<(&str, u64)> {
    report["combined"]["sloc"]["withheld"]
        .as_array()
        .unwrap_or_else(|| panic!("not withheld: {report}"))
        .iter()
        .map(|error| {
            (
                error["path"].as_str().unwrap(),
                error["line"].as_u64().unwrap(),
            )
        })
        .collect()
}

/// Has an `ERROR` node on line 2.
const ERROR: &str = "fn f() {\n    let x = 1 1;\n}\n";
/// Has a `MISSING` node on line 3.
const MISSING: &str = "fn f() {\n    g(\n        1;\n}\n";

#[test]
fn an_error_or_missing_node_withholds_every_metric_with_each_file_and_line() {
    let project = Project::new(&[("b.rs", MISSING), ("a.rs", ERROR), ("good.rs", CODE)]);

    let report = project.json();

    assert_eq!(withheld(&report), [("a.rs", 2), ("b.rs", 3)]);
    for part in [&report["languages"]["rust"], &report["combined"]] {
        for (metric, outcome) in part.as_object().unwrap() {
            assert_eq!(outcome, &report["combined"]["sloc"], "{metric}");
        }
    }
    let output = project.command().output().unwrap();
    assert!(output.status.success(), "{output:?}");
    let text = String::from_utf8(output.stdout).unwrap();
    let metrics = [
        "sloc",
        "comment_ratio",
        "erosion",
        "long_function_share",
        "cognitive_complexity_share",
    ];
    for metric in metrics {
        // Once for the language and once for all code.
        let shown = format!("{metric} is withheld");
        assert_eq!(text.matches(&shown).count(), 2, "{shown}:\n{text}");
    }
    for place in ["a.rs:2", "b.rs:3"] {
        // Each of the five metrics, for the language and for all code.
        assert_eq!(
            text.matches(place).count(),
            2 * metrics.len(),
            "{place}:\n{text}"
        );
    }
}

#[test]
fn an_excluded_file_withholds_nothing() {
    let project = Project::new(&[
        (CONFIG, r#"exclude = ["a.rs"]"#),
        ("a.rs", ERROR),
        ("good.rs", CODE),
    ]);

    assert_eq!(files(&project.json()), ["good.rs"]);
}

#[test]
fn a_file_that_is_not_utf_8_withholds_at_the_first_such_line() {
    let project = Project::new(&[("good.rs", CODE)]);
    fs::write(project.path().join("latin1.rs"), b"fn f() {}\n// caf\xe9\n").unwrap();

    assert_eq!(withheld(&project.json()), [("latin1.rs", 2)]);
}

/// Uses of `str!` as tests of real repos write them.
const STR_MACROS: &str = r##"fn f() {
    a(str![]);
    let x = str![[""]];
    b.eq(str![[r#"
[..] text
"#]])
    .eq(str!["one", "two",]);
    c(str![
        // why
        "three" /* and */
    ]);
}
"##;

#[test]
fn str_macros_that_hold_only_strings_or_nothing_change_no_value() {
    let without = STR_MACROS.replace("str!", "s!");

    let report = Project::new(&[("a.rs", STR_MACROS)]).json();

    assert_eq!(report, Project::new(&[("a.rs", &without)]).json());
    assert!(report["combined"]["sloc"]["value"].is_object(), "{report}");
}

#[test]
fn other_content_or_braces_in_the_macro_withhold() {
    for code in [
        "fn f() { str![a && b]; }",
        "fn f() { str![[a]]; }",
        "fn f() { a(str![1]); }",
        "fn f() { a(str![\"a\" + \"b\"]); }",
        "fn f() { let x = str![[\"a\"] }",
        // The grammar can read these braces as the body of the `if`.
        "fn f() { if a && str!{} && b {} }",
        "fn f() { a(str!{\"a\"}); }",
    ] {
        let report = Project::new(&[("a.rs", code)]).json();

        assert_eq!(withheld(&report)[0], ("a.rs", 1), "{code}");
    }
}

#[test]
fn another_error_in_a_file_with_a_known_exception_still_withholds() {
    let code = "fn f() {\n    a(str![]);\n    let x = 1 1;\n    b(str![[\"\"]]);\n}\n";

    let report = Project::new(&[("a.rs", code)]).json();

    assert_eq!(withheld(&report), [("a.rs", 3)]);
}

#[test]
fn known_exceptions_can_be_turned_off() {
    let project = Project::new(&[
        (CONFIG, "known_exceptions = false"),
        ("a.rs", "fn f() {\n    a(str![]);\n    b(str![\"\"]);\n}\n"),
    ]);

    assert_eq!(withheld(&project.json()), [("a.rs", 2), ("a.rs", 3)]);
}

#[test]
fn files_with_the_python_extensions_and_shebang_lines_are_analysed() {
    let mut files_and_content = vec![
        ("a.py", CODE_PY),
        ("b.pyi", CODE_PY),
        ("c.pyw", CODE_PY),
        // A file with an extension is not read for its `#!` line.
        ("not.txt", "#!/usr/bin/env python3\nx = 1\n"),
        ("no_shebang", CODE_PY),
        ("perl", "#!/usr/bin/perl\nx = 1\n"),
        ("rust", "#!/usr/bin/env run-cargo-script\nfn main() {}\n"),
        ("other", "#!/usr/bin/env pythonic\nx = 1\n"),
        ("comment", "# python\nx = 1\n"),
    ];
    let programs = [
        ("bin/d", "#!/usr/bin/python\n"),
        ("bin/e", "#!/usr/bin/env python3\n"),
        ("bin/f", "#! /usr/local/bin/python3.12 -u\n"),
        ("bin/g", "#!/usr/bin/env -S python2.7 -u\n"),
        ("bin/h", "#!/usr/bin/env -S LANG=C python\r\n"),
        (".hidden", "#!/usr/bin/env python"),
    ];
    files_and_content.extend(programs);

    let report = Project::new(&files_and_content).json();

    let mut analysed = files(&report);
    analysed.sort_unstable();
    assert_eq!(
        analysed,
        [
            ".hidden", "a.py", "b.pyi", "bin/d", "bin/e", "bin/f", "bin/g", "bin/h", "c.pyw"
        ]
    );
    assert_eq!(report["languages"]["python"], report["combined"]);
}

#[test]
fn a_file_with_no_extension_that_cannot_be_read_is_a_tool_error() {
    // Its `#!` line could name a language that is measured.
    let project = Project::new(&[("script", "")]);
    lock(&project, "script");

    let output = project.command().output().unwrap();
    unlock(&project, "script");

    assert_tool_error(&output, "script");
}

const CODE_PY: &str = "x = 1\n";

const CODE_SH: &str = "x=1\n";

#[test]
fn files_with_the_shell_extensions_and_shebang_lines_are_analysed() {
    let report = Project::new(&[
        ("a.sh", CODE_SH),
        ("b.bash", CODE_SH),
        ("c.zsh", CODE_SH),
        ("d.ksh", CODE_SH),
        ("e.bats", CODE_SH),
        ("bin/f", "#!/bin/sh\n"),
        ("bin/g", "#!/bin/bash -eu\n"),
        ("bin/h", "#!/usr/bin/env dash\n"),
        ("bin/i", "#!/usr/bin/env zsh\n"),
        ("bin/j", "#!/bin/ksh\n"),
        ("bin/k", "#!/usr/bin/env bats\n"),
    ])
    .json();

    let mut analysed = files(&report);
    analysed.sort_unstable();
    assert_eq!(analysed, ["a.sh", "b.bash", "bin/f", "bin/g", "bin/h"]);
    assert_eq!(report["languages"], json!({ "shell": report["combined"] }));
}

#[test]
fn a_python_function_is_named_by_the_names_around_it_and_starts_below_its_decorators() {
    let body = "        a()\n".repeat(60);
    let source = format!("class Cart:\n    @cached\n    def add(self):\n{body}        # end\n");
    let report = Project::new(&[("shop.py", &source)]).json();

    assert_eq!(
        report["combined"]["long_function_share"]["value"]["evidence"],
        json!([{
            "key": { "function": { "path": "shop.py", "name": "Cart.add" } },
            "places": [{
                "path": "shop.py",
                "lines": { "start": 3, "end": 63 },
                "function": "Cart.add",
            }],
            "figures": [{ "kind": "sloc", "value": 61.0 }],
        }])
    );
}

#[test]
fn files_with_the_js_and_ts_extensions_and_shebang_lines_are_analysed_as_one_language() {
    let code = "export const a = 1\n";
    let mut files_and_content: Vec<(&str, &str)> = [
        "a.js", "b.jsx", "c.mjs", "d.cjs", "e.ts", "f.tsx", "g.mts", "h.cts", "i.d.ts",
    ]
    .map(|path| (path, code))
    .to_vec();
    files_and_content.extend([
        ("bin/node", "#!/usr/bin/env node\n"),
        ("bin/deno", "#!/usr/bin/env -S deno run --allow-net\n"),
        ("bin/bun", "#!/usr/local/bin/bun\n"),
        ("bin/other", "#!/usr/bin/env nodemon\n"),
    ]);

    let report = Project::new(&files_and_content).json();

    let mut analysed = files(&report);
    analysed.sort_unstable();
    assert_eq!(
        analysed,
        [
            "a.js", "b.jsx", "bin/bun", "bin/deno", "bin/node", "c.mjs", "d.cjs", "e.ts", "f.tsx",
            "g.mts", "h.cts", "i.d.ts"
        ]
    );
    assert_eq!(report["languages"], json!({ "js_ts": report["combined"] }));
}

/// The names of the functions that are longer than 60 SLOC, sorted.
fn long_functions(report: &Value) -> Vec<&str> {
    let mut names: Vec<_> = report["combined"]["long_function_share"]["value"]["evidence"]
        .as_array()
        .unwrap()
        .iter()
        .map(|evidence| evidence["key"]["function"]["name"].as_str().unwrap())
        .collect();
    names.sort_unstable();
    names
}

#[test]
fn a_test_added_at_the_top_of_a_file_leaves_the_names_of_the_others_unchanged() {
    let test = |title: &str| format!("  it({title}, () => {{\n{}  }})\n", "    a()\n".repeat(60));
    let suite = |tests: &[String]| format!("describe(\"cart\", () => {{\n{}}})\n", tests.concat());
    let old = [test("\"adds an item\""), test("\"removes an item\"")];
    let new = [test("\"starts empty\""), old[0].clone(), old[1].clone()];

    let before = Project::new(&[("cart.test.ts", &suite(&old))]).json();
    let after = Project::new(&[("cart.test.ts", &suite(&new))]).json();

    assert_eq!(
        long_functions(&before),
        [
            "describe(\"cart\") > it(\"adds an item\")",
            "describe(\"cart\") > it(\"removes an item\")",
        ]
    );
    assert_eq!(
        long_functions(&after),
        [
            "describe(\"cart\") > it(\"adds an item\")",
            "describe(\"cart\") > it(\"removes an item\")",
            "describe(\"cart\") > it(\"starts empty\")",
        ]
    );
}

#[test]
fn a_js_or_ts_parse_error_withholds_the_one_language() {
    let report = Project::new(&[("a.js", "const a = 1\n"), ("b.ts", "const b = )\n")]).json();

    assert_eq!(withheld(&report), [("b.ts", 1)]);
}

#[test]
fn shell_scripts_with_no_functions_have_no_value_for_the_function_metrics() {
    let report = Project::new(&[("a.sh", "#!/bin/sh\nif a; then b; fi\n")]).json();

    let shell = &report["languages"]["shell"];
    assert_eq!(shell["sloc"]["value"]["number"], 2.0);
    assert_eq!(shell["comment_ratio"]["value"]["number"], 0.0);
    for metric in [
        "erosion",
        "long_function_share",
        "cognitive_complexity_share",
    ] {
        assert_eq!(
            shell[metric],
            json!({ "no_value": "zero_denominator" }),
            "{metric}"
        );
    }
}

#[test]
fn a_script_that_the_grammar_cannot_parse_withholds_every_shell_metric() {
    // The grammar cannot read the `<>` redirect of a descriptor.
    let report = Project::new(&[
        ("a.sh", "f() { :; }\n"),
        ("b.sh", "g() {\n    :\n}\nexec 8<>file\n"),
    ])
    .json();

    assert_eq!(withheld(&report), [("b.sh", 4)]);
    let shell = report["languages"]["shell"].as_object().unwrap();
    assert_eq!(shell.len(), 5);
    for (metric, outcome) in shell {
        assert!(outcome.get("withheld").is_some(), "{metric}: {outcome}");
    }
}

/// Rust with a comment line and one function of 61 SLOC and CC 1, then Python
/// with a docstring, 8 SLOC outside functions and one function of 12 SLOC, CC 11
/// and Cognitive Complexity 55.
fn two_languages() -> [(&'static str, String); 2] {
    let ifs: String = (1..=10)
        .map(|depth| format!("{}if a:\n", "    ".repeat(depth)))
        .collect();
    let python = format!(
        "def tangled(a):\n    \"\"\"Docstring.\"\"\"\n{ifs}{}pass\n{}",
        "    ".repeat(11),
        "x = 1\n".repeat(8)
    );
    [
        ("a.rs", format!("// one\n{}", function("fn long()", 61))),
        ("b.py", python),
    ]
}

fn project(files: &[(&str, String)]) -> Project {
    let files: Vec<_> = files
        .iter()
        .map(|(path, content)| (*path, content.as_str()))
        .collect();
    Project::new(&files)
}

#[test]
fn a_combined_value_applies_the_formula_to_all_code_together() {
    let report = project(&two_languages()).json();

    let number = |part: &str, metric: &str| {
        let part = match part {
            "combined" => &report["combined"],
            language => &report["languages"][language],
        };
        part[metric]["value"]["number"]
            .as_f64()
            .unwrap_or_else(|| panic!("{metric}: {part}"))
    };
    let (rust, python) = (61f64.sqrt(), 11.0 * 12f64.sqrt());
    for (metric, of_rust, of_python, of_both) in [
        ("sloc", 61.0, 20.0, 81.0),
        ("comment_ratio", 1.0 / 61.0, 1.0 / 20.0, 2.0 / 81.0),
        ("erosion", 0.0, 1.0, python / (python + rust)),
        ("long_function_share", 1.0, 0.0, 61.0 / 73.0),
        ("cognitive_complexity_share", 0.0, 1.0, 12.0 / 73.0),
    ] {
        assert_eq!(number("rust", metric), of_rust, "{metric}");
        assert_eq!(number("python", metric), of_python, "{metric}");
        assert!(
            (number("combined", metric) - of_both).abs() < 1e-12,
            "{metric}"
        );
    }
}

#[test]
fn a_parse_error_withholds_its_language_and_the_combined_values_only() {
    let report = Project::new(&[("a.rs", CODE), ("b.py", "x = 1\ndef (:\n")]).json();

    assert_eq!(withheld(&report)[0].0, "b.py");
    for metric in report["combined"].as_object().unwrap().keys() {
        let outcome = |part: &Value| part[metric].as_object().unwrap().clone();
        assert!(outcome(&report["combined"]).contains_key("withheld"));
        assert!(outcome(&report["languages"]["python"]).contains_key("withheld"));
        assert!(!outcome(&report["languages"]["rust"]).contains_key("withheld"));
    }
}

const WARNING: &str = "Values of different languages can be compared only roughly";

#[test]
fn output_with_2_or_more_languages_carries_a_warning_on_comparing_them() {
    for (files, warned) in [
        (&[("a.rs", CODE), ("b.py", CODE_PY)][..], true),
        // A withheld language is present too.
        (&[("a.rs", CODE), ("b.py", "def (:\n")], true),
        (&[("a.rs", CODE), ("b.rs", CODE)], false),
        (&[("b.py", CODE_PY)], false),
        (&[], false),
    ] {
        let project = Project::new(files);

        let report = project.json();
        let output = project.command().output().unwrap();
        let text = String::from_utf8(output.stdout).unwrap();

        let expected = if warned { json!(WARNING) } else { json!(null) };
        assert_eq!(report["warning"], expected, "{files:?}");
        assert_eq!(text.contains(WARNING), warned, "{text}");
    }
}

/// Uses of `lazy` as Python 3.15 writes them.
const LAZY: &str = "\"\"\"Doc.\"\"\"
lazy import os
lazy from a.b import (
    c,  # why
)

if os:
    lazy import d
    lazy from e import f
else:
    pass


def g():
    return c
";

#[test]
fn lazy_before_an_import_changes_no_value() {
    let without = LAZY.replace("lazy ", "");

    let report = Project::new(&[("a.py", LAZY)]).json();

    assert_eq!(report, Project::new(&[("a.py", &without)]).json());
    assert!(report["combined"]["sloc"]["value"].is_object(), "{report}");
}

#[test]
fn another_python_error_or_turning_exceptions_off_withholds() {
    let other = "lazy import a\nlazy x = 1\nlazily import b\n";
    let report = Project::new(&[("a.py", other)]).json();
    let lines: Vec<_> = withheld(&report).iter().map(|(_, line)| *line).collect();
    assert_eq!(lines, [2, 3]);

    let off = Project::new(&[(CONFIG, "known_exceptions = false"), ("a.py", LAZY)]);
    assert_eq!(withheld(&off.json()).len(), 4);
}

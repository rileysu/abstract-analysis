//! Runs `cccc` and `scc`, which `just compare` installs.

use std::{
    collections::HashMap,
    ffi::OsStr,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

use serde::{Deserialize, de::DeserializeOwned};

use super::judge::Theirs;

/// The names of files, each with the text to save in it.
pub(super) type Texts<'a> = [(String, &'a [u8])];

/// The functions of each file that `cccc` can read, by the file's name.
pub(super) fn cccc(tools: &Path, directory: &Path) -> HashMap<String, Vec<Theirs>> {
    #[derive(Deserialize)]
    struct Report {
        files: Vec<File>,
    }
    #[derive(Deserialize)]
    struct File {
        path: PathBuf,
        functions: Vec<Function>,
        #[serde(default)]
        parse_errors: Vec<String>,
    }
    #[derive(Deserialize)]
    struct Function {
        name: String,
        line: usize,
        cyclomatic: usize,
        cognitive: usize,
        #[serde(default)]
        children: Vec<Function>,
    }

    let report: Report = run(
        &tools.join("cccc"),
        &["--no-config", "--no-ignore", "--format", "json"],
        directory,
    );
    report
        .files
        .into_iter()
        .filter(|file| file.parse_errors.is_empty())
        .map(|file| {
            let mut functions = Vec::new();
            // Each before the functions inside it.
            let mut left: Vec<Function> = file.functions.into_iter().rev().collect();
            while let Some(function) = left.pop() {
                functions.push(Theirs {
                    name: function.name,
                    line: function.line,
                    cc: function.cyclomatic,
                    cognitive: function.cognitive,
                });
                left.extend(function.children.into_iter().rev());
            }
            (file_name(&file.path), functions)
        })
        .collect()
}

/// The SLOC of each file that `scc` reads, by the file's name.
pub(super) fn scc(tools: &Path, directory: &Path) -> HashMap<String, usize> {
    #[derive(Deserialize)]
    #[serde(rename_all = "PascalCase")]
    struct Language {
        files: Vec<File>,
    }
    #[derive(Deserialize)]
    #[serde(rename_all = "PascalCase")]
    struct File {
        location: PathBuf,
        code: usize,
    }

    let languages: Vec<Language> = run(
        &tools.join("scc"),
        &[
            "--by-file",
            "--format",
            "json",
            "--binary",
            "--no-ignore",
            "--no-gitignore",
            "--no-scc-ignore",
        ],
        directory,
    );
    languages
        .into_iter()
        .flat_map(|language| language.files)
        .map(|file| (file_name(&file.location), file.code))
        .collect()
}

/// Saves each text in a new directory.
pub(super) fn save(directory: &Path, texts: &Texts) {
    if directory.exists() {
        fs::remove_dir_all(directory).unwrap();
    }
    fs::create_dir_all(directory).unwrap();
    for (name, text) in texts {
        fs::write(directory.join(name), text).unwrap();
    }
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .and_then(OsStr::to_str)
        .expect("the files are named by the comparison")
        .to_owned()
}

/// What a tool prints for a directory.
fn run<T: DeserializeOwned>(tool: &Path, arguments: &[&str], directory: &Path) -> T {
    let output = Command::new(tool)
        .args(arguments)
        .arg(directory)
        .output()
        .unwrap_or_else(|error| panic!("cannot run {}: {error}", tool.display()));
    serde_json::from_slice(&output.stdout).unwrap_or_else(|error| {
        panic!(
            "{} printed no report: {error}\n{}",
            tool.display(),
            String::from_utf8_lossy(&output.stderr)
        )
    })
}

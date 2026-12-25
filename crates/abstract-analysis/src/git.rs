//! Reads the version of the code from git.

use std::{path::Path, process::Command};

use crate::{Error, report::Revision};

/// The top of the git working tree that holds `directory`, an absolute path.
pub(crate) fn repo_root(directory: &Path) -> Option<&Path> {
    directory.ancestors().find(|directory| {
        let git = directory.join(".git");
        // A worktree or submodule has a `.git` file.
        git.is_file() || git.join("HEAD").is_file()
    })
}

/// The revision of the repo that holds `root`.
pub(crate) fn revision(root: &Path) -> Result<Revision, Error> {
    // `--verify --quiet` exits with 1 and no message when there is no commit.
    let commit = git(root, &["rev-parse", "--verify", "--quiet", "HEAD"], &[1])?;
    let changes = git(
        root,
        &[
            // A file that is measured but ignored by a global setting is still
            // not committed.
            "-c",
            "core.excludesFile=/dev/null",
            "status",
            "--porcelain",
            "--untracked-files=normal",
        ],
        &[],
    )?;
    Ok(Revision {
        commit: Some(commit).filter(|commit| !commit.is_empty()),
        uncommitted_changes: Some(!changes.is_empty()),
    })
}

/// The trimmed output of a git command, which may also exit with a code in
/// `accepted`.
fn git(root: &Path, arguments: &[&str], accepted: &[i32]) -> Result<String, Error> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        // Measuring must not write to the repo.
        .arg("--no-optional-locks")
        .args(arguments)
        // These would name another repo than the one that holds `root`.
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .output()
        .map_err(|error| Error::Git(error.to_string()))?;
    let code = output.status.code();
    if output.status.success() || code.is_some_and(|code| accepted.contains(&code)) {
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
    } else {
        Err(Error::Git(
            String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        ))
    }
}

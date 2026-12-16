//! The git layer: the branch a checkout is on, the tree's changes, a new branch, a commit and a head, each read or
//! made by git in a folder.

use std::io;
use std::path::Path;
use std::process::Command;

/// The branch a checkout is on, `HEAD` for a detached head.
pub fn current_branch(repo: &Path) -> io::Result<String> {
    Ok(git(repo, &["rev-parse", "--abbrev-ref", "HEAD"])?
        .trim_end()
        .to_string())
}

/// The files a working tree has changed and not committed: the tracked ones changed and the untracked ones not
/// ignored, files and never a folder, sorted together.
pub fn uncommitted(repo: &Path) -> io::Result<Vec<String>> {
    let changed = git(repo, &["diff", "HEAD", "--name-only", "-z"])?;
    let untracked = git(repo, &["ls-files", "--others", "--exclude-standard", "-z"])?;
    let mut files: Vec<String> = changed
        .split_terminator('\0')
        .chain(untracked.split_terminator('\0'))
        .map(String::from)
        .collect();
    files.sort();
    Ok(files)
}

/// Makes a new branch at the checkout's head and moves the checkout onto it, the uncommitted files coming along.
pub fn new_branch(repo: &Path, branch: &str) -> io::Result<()> {
    git(repo, &["switch", "-c", branch])?;
    Ok(())
}

/// Commits a file with a message and a body under the author git is configured with, returning the commit's hash.
pub fn commit(repo: &Path, file: &str, message: &str, body: &str) -> io::Result<String> {
    git(repo, &["add", file])?;
    commit_added(repo, &[], message, body)
}

/// Commits every changed file, tracked or not and not ignored, with a message and a body under the author git is
/// configured with, returning the commit's hash.
pub fn commit_all(repo: &Path, message: &str, body: &str) -> io::Result<String> {
    git(repo, &["add", "-A"])?;
    commit_added(repo, &[], message, body)
}

/// Commits every changed file as `commit_all` does, and a commit with no change when nothing changed, returning the
/// commit's hash.
pub fn commit_all_allowing_empty(repo: &Path, message: &str, body: &str) -> io::Result<String> {
    git(repo, &["add", "-A"])?;
    commit_added(repo, &["--allow-empty"], message, body)
}

/// Commits what is added, with git's options for the commit, a message and a body under the author git is configured
/// with, returning the commit's hash.
fn commit_added(repo: &Path, options: &[&str], message: &str, body: &str) -> io::Result<String> {
    let commit = [&["commit", "-q"], options, &["-m", message, "-m", body]].concat();
    git(repo, &commit)?;
    head(repo)
}

/// The head of a repository, its full hash.
pub fn head(repo: &Path) -> io::Result<String> {
    Ok(git(repo, &["rev-parse", "HEAD"])?.trim_end().to_string())
}

/// The subjects of the log, from the head back.
pub fn subjects(repo: &Path) -> io::Result<Vec<String>> {
    Ok(git(repo, &["log", "--format=%s"])?
        .lines()
        .map(String::from)
        .collect())
}

/// The last commit, from the head back, whose subject starts with a text: its hash and its subject; none when there
/// is none.
pub fn last_with_subject(repo: &Path, start: &str) -> io::Result<Option<(String, String)>> {
    let log = git(repo, &["log", "--format=%H %s"])?;
    let found = log
        .lines()
        .filter_map(|line| line.split_once(' '))
        .find(|(_, subject)| subject.starts_with(start));
    Ok(found.map(|(hash, subject)| (hash.to_string(), subject.to_string())))
}

/// A file's text as it was at a commit; none when git does not answer, as for a path that was not there or a
/// submodule's.
pub fn file_at(repo: &Path, commit: &str, path: &str) -> Option<String> {
    git(repo, &["show", &format!("{commit}:{path}")]).ok()
}

/// The files tracked at a commit.
pub fn files_at(repo: &Path, commit: &str) -> io::Result<Vec<String>> {
    let names = git(repo, &["ls-tree", "-r", "--name-only", "-z", commit])?;
    Ok(names.split_terminator('\0').map(String::from).collect())
}

/// The files in the checkout, tracked or untracked and not ignored, sorted together.
pub fn checkout_files(repo: &Path) -> io::Result<Vec<String>> {
    let names = git(
        repo,
        &[
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
        ],
    )?;
    let mut files: Vec<String> = names.split_terminator('\0').map(String::from).collect();
    files.sort();
    Ok(files)
}

/// Runs git in a folder: its standard output, or its standard error, trimmed, as the error when it fails.
fn git(folder: &Path, args: &[&str]) -> io::Result<String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(folder)
        .args(args)
        .output()?;
    if !out.status.success() {
        let error = String::from_utf8_lossy(&out.stderr).trim_end().to_string();
        return Err(io::Error::other(error));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::process::Command;
    use tempfile::TempDir;

    #[test]
    fn the_branch_a_checkout_is_on_is_read_head_for_a_detached_head() {
        let repo = Repo::new();
        repo.commit("the base", "a", "1\n");
        repo.git(&["switch", "-q", "-c", "side"]);
        let on_side = current_branch(repo.path()).unwrap();
        repo.git(&["switch", "-q", "--detach"]);
        let detached = current_branch(repo.path()).unwrap();
        assert_eq!([on_side, detached], ["side", "HEAD"]);
    }

    /// A temporary repository on `main`, git run in it under the environment's git, its own commits by the helper's
    /// identity, given by `-c`.
    struct Repo(TempDir);

    impl Repo {
        fn new() -> Repo {
            let repo = Repo(TempDir::new().unwrap());
            repo.git(&["init", "-q", "-b", "main"]);
            repo
        }

        fn path(&self) -> &Path {
            self.0.path()
        }

        /// Writes one file and commits it, returning the commit's hash.
        fn commit(&self, message: &str, path: &str, content: &str) -> String {
            let file = self.path().join(path);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, content).unwrap();
            self.git(&["add", path]);
            let identity = [
                "-c",
                "user.name=the human",
                "-c",
                "user.email=human@localhost",
            ];
            self.git(&[&identity[..], &["commit", "-q", "-m", message]].concat());
            self.git(&["rev-parse", "HEAD"])
        }

        /// Runs git in the repository under an empty global configuration, no system one and no identity from a
        /// variable, returning its output, trimmed.
        fn git(&self, args: &[&str]) -> String {
            let mut command = Command::new("git");
            command
                .current_dir(self.path())
                .args(args)
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .env("GIT_CONFIG_NOSYSTEM", "1");
            for variable in [
                "GIT_AUTHOR_NAME",
                "GIT_AUTHOR_EMAIL",
                "GIT_AUTHOR_DATE",
                "GIT_COMMITTER_NAME",
                "GIT_COMMITTER_EMAIL",
                "GIT_COMMITTER_DATE",
            ] {
                command.env_remove(variable);
            }
            let out = command.output().unwrap();
            assert!(
                out.status.success(),
                "git {args:?}: {}",
                String::from_utf8_lossy(&out.stderr)
            );
            String::from_utf8(out.stdout)
                .unwrap()
                .trim_end()
                .to_string()
        }
    }

    #[test]
    fn the_files_a_working_tree_has_changed_and_not_committed_are_listed() {
        let repo = Repo::new();
        repo.commit("the base", ".gitignore", "/target\n");
        repo.commit("more", "a", "1\n");
        fs::write(repo.path().join("a"), "changed\n").unwrap();
        for (path, content) in [
            ("budget/0001-words.md", "a brief\n"),
            ("target/built", "ignored\n"),
        ] {
            let file = repo.path().join(path);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, content).unwrap();
        }
        let listed = uncommitted(repo.path()).unwrap();
        assert_eq!(listed, ["a", "budget/0001-words.md"]);
    }

    #[test]
    fn a_new_branch_is_made_at_the_checkouts_head_and_the_checkout_moves_onto_it() {
        let repo = Repo::new();
        let head = repo.commit("the base", "a", "1\n");
        fs::write(repo.path().join("notes"), "uncommitted\n").unwrap();
        new_branch(repo.path(), "unit/0001-words").unwrap();
        let read = [
            repo.git(&["rev-parse", "--abbrev-ref", "HEAD"]),
            repo.git(&["rev-parse", "HEAD"]),
            repo.git(&["status", "--porcelain", "--untracked-files=all"]),
        ];
        assert_eq!(
            read,
            ["unit/0001-words".to_string(), head, "?? notes".to_string()]
        );
    }

    #[test]
    fn the_head_of_the_repository_at_harness_core_is_read() {
        let project = Repo::new();
        project.commit("the base", "a", "1\n");
        let core = project.path().join("harness/core");
        fs::create_dir_all(&core).unwrap();
        fs::write(core.join("method.md"), "the method\n").unwrap();
        let identity = [
            "-c",
            "user.name=the human",
            "-c",
            "user.email=human@localhost",
        ];
        let in_core: [&[&str]; 3] = [
            &["init", "-q", "-b", "main"],
            &["add", "method.md"],
            &[&identity[..], &["commit", "-q", "-m", "the core"]].concat(),
        ];
        for args in in_core {
            project.git(&[&["-C", "harness/core"][..], args].concat());
        }
        let read = head(&core).unwrap();
        assert_eq!(
            read,
            project.git(&["-C", "harness/core", "rev-parse", "HEAD"])
        );
    }

    #[test]
    fn the_last_commit_whose_subject_starts_with_a_given_text_is_found_none_when_there_is_none() {
        let repo = Repo::new();
        repo.commit("the base", "a", "1\n");
        let first = repo.commit(
            "test: cycle 1, the value is blue (red)",
            "tests/value.check",
            "blue\n",
        );
        repo.commit("feat: cycle 1, fake it (green)", "a", "blue\n");
        let second = repo.commit(
            "test: cycle 2, the value is grey (red)\n\ntest: its body",
            "tests/value.check",
            "grey\n",
        );
        repo.commit("feat: cycle 2, triangulate (green)", "a", "blue\ngrey\n");
        let found = [
            last_with_subject(repo.path(), "test:").unwrap(),
            last_with_subject(repo.path(), "test: cycle 1,").unwrap(),
            last_with_subject(repo.path(), "refactor: the brief of unit").unwrap(),
        ];
        let expected = [
            Some((second, "test: cycle 2, the value is grey (red)".to_string())),
            Some((first, "test: cycle 1, the value is blue (red)".to_string())),
            None,
        ];
        assert_eq!(found, expected);
    }

    #[test]
    fn a_files_text_as_it_was_at_a_commit_is_read_none_when_it_was_not_there() {
        let repo = Repo::new();
        let first = repo.commit("the base", "tests/value.check", "blue\n");
        repo.commit("more", "tests/value.check", "grey\n");
        repo.commit("added", "src/value", "grey\n");
        let read = [
            file_at(repo.path(), &first, "tests/value.check"),
            file_at(repo.path(), &first, "src/value"),
        ];
        assert_eq!(read, [Some("blue\n".to_string()), None]);
    }

    #[test]
    fn the_files_tracked_at_a_commit_and_the_files_in_the_checkout_tracked_or_untracked_and_not_ignored_are_listed()
     {
        let repo = Repo::new();
        repo.commit("the base", ".gitignore", "/target\n");
        let first = repo.commit("more", "tests/value.check", "blue\n");
        repo.commit("added", "src/value", "grey\n");
        for (path, content) in [
            ("src/value", "changed\n"),
            ("tests/new.check", "new\n"),
            ("notes", "untracked\n"),
            ("target/built", "ignored\n"),
        ] {
            let file = repo.path().join(path);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, content).unwrap();
        }
        let listed = [
            files_at(repo.path(), &first).unwrap(),
            checkout_files(repo.path()).unwrap(),
        ];
        let expected = [
            vec![".gitignore", "tests/value.check"],
            vec![
                ".gitignore",
                "notes",
                "src/value",
                "tests/new.check",
                "tests/value.check",
            ],
        ];
        assert_eq!(listed, expected);
    }

    #[test]
    fn one_file_every_changed_file_and_no_change_where_that_is_allowed_are_each_committed_with_the_message_and_the_body_under_the_author_git_is_configured_with_and_the_commits_hash_is_returned()
     {
        let repo = Repo::new();
        repo.commit("the base", "a", "1\n");
        repo.commit("more", "b", "2\n");
        repo.git(&["config", "user.name", "the repository"]);
        repo.git(&["config", "user.email", "repository@localhost"]);
        let read = |returned: String| {
            [
                returned,
                repo.git(&["log", "-1", "--format=%an <%ae>%n%B"]),
                repo.git(&["diff-tree", "--no-commit-id", "--name-only", "-r", "HEAD"]),
                repo.git(&["status", "--porcelain", "--untracked-files=all"]),
            ]
        };

        fs::create_dir_all(repo.path().join("budget")).unwrap();
        fs::write(repo.path().join("budget/0001-words.md"), "a brief\n").unwrap();
        let brief = "refactor: the brief of unit 0001-words (green)";
        let one = read(commit(repo.path(), "budget/0001-words.md", brief, "ext: none").unwrap());
        fs::write(repo.path().join("a"), "changed\n").unwrap();
        fs::remove_file(repo.path().join("b")).unwrap();
        fs::create_dir_all(repo.path().join("tests")).unwrap();
        fs::write(repo.path().join("tests/value.check"), "a test\n").unwrap();
        let red = "test: cycle 1, the value is blue (red)";
        let every = read(commit_all(repo.path(), red, "test value::is_blue ... FAILED").unwrap());
        let green = "feat: the feature test, the value is blue, green by the cycles (green)";
        let none = read(commit_all_allowing_empty(repo.path(), green, "").unwrap());

        let log = repo.git(&["log", "-3", "--format=%H"]);
        let [none_hash, every_hash, one_hash] =
            [0, 1, 2].map(|n| log.lines().nth(n).unwrap().to_string());
        let author = "the repository <repository@localhost>";
        let expected = [
            [
                one_hash,
                format!("{author}\n{brief}\n\next: none"),
                "budget/0001-words.md".to_string(),
                String::new(),
            ],
            [
                every_hash,
                format!("{author}\n{red}\n\ntest value::is_blue ... FAILED"),
                "a\nb\ntests/value.check".to_string(),
                String::new(),
            ],
            [
                none_hash,
                format!("{author}\n{green}"),
                String::new(),
                String::new(),
            ],
        ];
        assert_eq!([one, every, none], expected);
    }
}

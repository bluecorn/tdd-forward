//! The setup: the unit's branch made from the baseline, and the brief committed alone as its first commit.

use std::fs;
use std::io;
use std::path::Path;

use crate::git;

/// Sets a unit up from the project's root: the baseline, the document and the tree's changes refused in that order, the
/// refusal's words the report and nothing made; else the unit's branch made at the baseline's head, and the brief
/// committed alone on it under the author git is configured with, the report's four lines. A failure of git is the
/// error.
pub fn run(root: &Path, document: &str) -> io::Result<(Vec<String>, bool)> {
    if let Some(refusal) = not_a_baseline(&git::current_branch(root)?) {
        return Ok((vec![refusal], false));
    }
    let changes = git::uncommitted(root)?;
    if let Some(refusal) = not_a_document(document, &changes).or_else(|| faults(&changes, document))
    {
        return Ok((vec![refusal], false));
    }
    let baseline = git::head(root)?;
    let core = git::head(&root.join("harness/core"))?;
    let definition =
        |name: &str| fs::read_to_string(root.join(".claude/agents").join(name)).unwrap_or_default();
    let (tests, code) = (definition("test-writer.md"), definition("code-writer.md"));
    let body = body(
        &core,
        (value(&tests, "model"), value(&tests, "effort")),
        (value(&code, "model"), value(&code, "effort")),
        &items_in_force(&root.join("harness/core-ext")),
    );
    let branch = branch(document);
    let stem = branch.strip_prefix("unit/").unwrap_or(&branch);
    let message = format!("refactor: the brief of unit {stem} (green)");
    git::new_branch(root, &branch)?;
    let commit = git::commit(root, document, &message, &body)?;
    let report = vec![
        format!("branch: {branch}"),
        format!("baseline: {baseline}"),
        format!("document: {document}"),
        format!("commit: {commit}"),
    ];
    Ok((report, true))
}

/// The refusal of the branch a checkout is on as a baseline: a detached head, `HEAD`, or a unit's branch; none for
/// any other branch, which is one.
pub fn not_a_baseline(branch: &str) -> Option<String> {
    if branch == "HEAD" {
        Some("HEAD is detached, not a baseline".to_string())
    } else if branch.starts_with("unit/") {
        Some(format!("HEAD is on {branch}, not a baseline"))
    } else {
        None
    }
}

/// A unit's branch: `unit/` and its budget document's name without `.md`.
pub fn branch(document: &str) -> String {
    let name = Path::new(document).file_stem().unwrap_or_default();
    format!("unit/{}", name.to_string_lossy())
}

/// The refusal of a budget document that is not under `harness/project/budget/`, its path as given, or not among the
/// tree's changes; none for one that is both.
pub fn not_a_document(document: &str, changes: &[String]) -> Option<String> {
    let under = document.starts_with("harness/project/budget/");
    let changed = changes.iter().any(|change| change == document);
    (!under || !changed).then(|| {
        "the document is not under harness/project/budget/, or not among the tree's changes"
            .to_string()
    })
}

/// The refusal of a tree with changes besides the budget document, its faults, which it names; none when the document
/// is the tree's one change.
pub fn faults(changes: &[String], document: &str) -> Option<String> {
    let faults: Vec<&str> = changes
        .iter()
        .map(String::as_str)
        .filter(|change| *change != document)
        .collect();
    (!faults.is_empty()).then(|| {
        format!(
            "the tree has changes besides the document: {}",
            faults.join(", ")
        )
    })
}

/// A key's value in an agent definition's front matter, the lines between a first line `---` and the next `---`: the
/// text after `<key>:`, trimmed; none when the key is not there.
pub fn value<'a>(definition: &'a str, key: &str) -> Option<&'a str> {
    let mut lines = definition.lines();
    if lines.next() != Some("---") {
        return None;
    }
    lines
        .take_while(|line| *line != "---")
        .find_map(|line| line.strip_prefix(key)?.strip_prefix(':'))
        .map(str::trim)
}

/// The brief commit's body, four lines: the core's commit, the test writer's and the code writer's model and effort,
/// "not stated" for either missing, and the core-ext items in force, "none" when there are none.
pub fn body(
    core: &str,
    test_writer: (Option<&str>, Option<&str>),
    code_writer: (Option<&str>, Option<&str>),
    ext: &[String],
) -> String {
    let stated = |(model, effort): (Option<&str>, Option<&str>)| {
        let (model, effort) = (
            model.unwrap_or("not stated"),
            effort.unwrap_or("not stated"),
        );
        format!("{model}, {effort}")
    };
    let ext = if ext.is_empty() {
        "none".to_string()
    } else {
        ext.join(", ")
    };
    format!(
        "core: {core}\ntest writer: {}\ncode writer: {}\next: {ext}",
        stated(test_writer),
        stated(code_writer)
    )
}

/// The core-ext items in force: the names of the folder's entries other than `README.md` and `findings.md`, sorted;
/// none when there are none or the folder is absent.
pub fn items_in_force(folder: &Path) -> Vec<String> {
    let Ok(entries) = fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut items: Vec<String> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name != "README.md" && name != "findings.md")
        .collect();
    items.sort();
    items
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn a_detached_head_and_a_unit_branch_are_refused_as_a_baseline_any_other_branch_is_one() {
        let read = ["HEAD", "unit/0001-words", "main", "feature/unit"].map(not_a_baseline);
        let expected = [
            Some("HEAD is detached, not a baseline".to_string()),
            Some("HEAD is on unit/0001-words, not a baseline".to_string()),
            None,
            None,
        ];
        assert_eq!(read, expected);
    }

    #[test]
    fn a_units_branch_is_named_after_its_budget_document() {
        let named = [
            branch("harness/project/budget/0007-setup.md"),
            branch("harness/project/budget/0012.1-guard.md"),
        ];
        assert_eq!(named, ["unit/0007-setup", "unit/0012.1-guard"]);
    }

    #[test]
    fn a_document_outside_harness_project_budget_or_absent_from_the_trees_changes_is_refused() {
        let changes = [
            "harness/project/budget/0001-words.md",
            "notes/0001-words.md",
        ]
        .map(String::from);
        let read = [
            "harness/project/budget/0001-words.md",
            "notes/0001-words.md",
            "harness/project/budget/0002-absent.md",
            "./harness/project/budget/0001-words.md",
        ]
        .map(|document| not_a_document(document, &changes));
        let refused = Some(
            "the document is not under harness/project/budget/, or not among the tree's changes"
                .to_string(),
        );
        assert_eq!(read, [None, refused.clone(), refused.clone(), refused]);
    }

    #[test]
    fn the_trees_changes_besides_the_document_are_its_faults() {
        let document = "harness/project/budget/0001-words.md";
        let changes = |paths: &[&str]| {
            paths
                .iter()
                .map(|path| path.to_string())
                .collect::<Vec<_>>()
        };
        let read = [
            faults(&changes(&["harness/core", document, "src/value"]), document),
            faults(&changes(&[document]), document),
        ];
        let expected = [
            Some("the tree has changes besides the document: harness/core, src/value".to_string()),
            None,
        ];
        assert_eq!(read, expected);
    }

    #[test]
    fn a_keys_value_is_read_from_an_agent_definitions_front_matter_or_none() {
        let definition = "---\nname: test-writer\nmodel: opus\neffort: xhigh\n---\n\n\
                          tools: a line of the body, below the front matter\n";
        let read = [
            value(definition, "model"),
            value(definition, "effort"),
            value(definition, "tools"),
            value("model: opus\n", "model"),
        ];
        assert_eq!(read, [Some("opus"), Some("xhigh"), None, None]);
    }

    #[test]
    fn the_brief_commits_body_names_the_cores_commit_each_writers_model_and_effort_or_not_stated_and_the_core_ext_items_or_none()
     {
        let items = ["builder.md", "skills"].map(String::from);
        let bodies = [
            body(
                "1a2b3c4",
                (Some("opus"), Some("xhigh")),
                (Some("sonnet"), None),
                &items,
            ),
            body("5d6e7f8", (None, None), (None, Some("high")), &[]),
        ];
        let expected = [
            "core: 1a2b3c4\ntest writer: opus, xhigh\ncode writer: sonnet, not stated\next: builder.md, skills",
            "core: 5d6e7f8\ntest writer: not stated, not stated\ncode writer: not stated, high\next: none",
        ];
        assert_eq!(bodies, expected);
    }

    #[test]
    fn the_core_ext_items_in_force_are_the_folders_entries_besides_its_readme_and_findings_none_when_there_are_none()
     {
        let places = TempDir::new().unwrap();
        let (with, without) = (places.path().join("with"), places.path().join("without"));
        for folder in ["with/skills/dialogue", "with/agents", "without"] {
            fs::create_dir_all(places.path().join(folder)).unwrap();
        }
        for file in [
            "with/README.md",
            "with/findings.md",
            "with/builder.md",
            "without/README.md",
            "without/findings.md",
        ] {
            fs::write(places.path().join(file), "a line\n").unwrap();
        }
        let read = [
            items_in_force(&with),
            items_in_force(&without),
            items_in_force(&places.path().join("absent")),
        ];
        let none: Vec<String> = Vec::new();
        let expected = [
            ["agents", "builder.md", "skills"]
                .map(String::from)
                .to_vec(),
            none.clone(),
            none,
        ];
        assert_eq!(read, expected);
    }
}

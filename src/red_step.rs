//! The red step: a test written to fail committed as the cycle's red where it follows the state at the head and a
//! declared test changed, or refused with the words that say why.

use std::fs;
use std::io;
use std::path::Path;

use crate::state::{self, Step};
use crate::{configuration, git, green_step};

/// Takes a red step from the project's root: a writer's change under `harness/` or `.claude/` refused first, then a
/// red that does not follow the state at the head, then a red in which no declared test differs from the head, as
/// the green's comparison counts them, the refusal's words the report and nothing committed; else every changed file
/// committed as the cycle's red under the author git is configured with, the body the note alone, the report the
/// commit's hash. The file is not read and no line of the configuration is run. A failure of git or of the
/// configuration is the error.
pub fn run(root: &Path, _file: &str, options: &Options) -> io::Result<(Vec<String>, bool)> {
    if let Some(words) = writer_changed(&git::uncommitted(root)?) {
        return Ok((vec![words], false));
    }
    if let Some(words) = state::refusal(Step::Red(options.cycle), &git::subjects(root)?) {
        return Ok((vec![words], false));
    }
    let text = fs::read_to_string(root.join(configuration::PATH))?;
    let lines = configuration::lines(&text).map_err(io::Error::other)?;
    if green_step::declared_tests_changed(root, &lines, &git::head(root)?)?.is_none() {
        let words = "no declared test file or region changed".to_string();
        return Ok((vec![words], false));
    }
    let (subject, body) = message(options.cycle, options.sentence, options.note);
    Ok((vec![git::commit_all(root, &subject, &body)?], true))
}

/// The refusal of a change set that holds a path under `harness/` or `.claude/`, the paths named; none when it holds
/// none.
pub fn writer_changed(changes: &[String]) -> Option<String> {
    let guarded: Vec<&str> = changes
        .iter()
        .map(String::as_str)
        .filter(|path| path.starts_with("harness/") || path.starts_with(".claude/"))
        .collect();
    (!guarded.is_empty()).then(|| format!("a writer changed {}", guarded.join(", ")))
}

/// A cycle of the unit: its number, or the feature test.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cycle {
    Number(u32),
    Feature,
}

impl Cycle {
    /// A cycle read from an option's value: a positive number, or `feature`; none for any other value.
    pub fn read(value: &str) -> Option<Cycle> {
        match value {
            "feature" => Some(Cycle::Feature),
            number => Some(Cycle::Number(
                number.parse().ok().filter(|number| *number > 0)?,
            )),
        }
    }
}

/// The red commit's subject and body: the subject the cycle and the sentence with the tag; the body the note, empty
/// when there is none.
pub fn message(cycle: Cycle, sentence: &str, note: Option<&str>) -> (String, String) {
    let subject = match cycle {
        Cycle::Number(number) => format!("test: cycle {number}, {sentence} (red)"),
        Cycle::Feature => format!("test: the feature test, {sentence} (red)"),
    };
    (subject, note.unwrap_or_default().to_string())
}

/// The red step's options, read after the file: the cycle, the sentence, and the note when given.
#[derive(Debug, PartialEq, Eq)]
pub struct Options<'a> {
    pub cycle: Cycle,
    pub sentence: &'a str,
    pub note: Option<&'a str>,
}

/// The options read from the arguments after the file, in any order, each at most once and none empty, `--cycle` and
/// `--sentence` required and `--note` optional, the cycle a positive number or `feature`; none for any other
/// arguments, `--name` among them.
pub fn options<'a>(args: &[&'a str]) -> Option<Options<'a>> {
    let (mut cycle, mut sentence, mut note) = (None, None, None);
    for pair in args.chunks(2) {
        let slot = match pair[0] {
            "--cycle" => &mut cycle,
            "--sentence" => &mut sentence,
            "--note" => &mut note,
            _ => return None,
        };
        let value = pair.get(1).filter(|value| !value.is_empty())?;
        if slot.replace(*value).is_some() {
            return None;
        }
    }
    Some(Options {
        cycle: Cycle::read(cycle?)?,
        sentence: sentence?,
        note,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_change_set_with_a_path_under_harness_or_claude_is_refused_the_paths_named() {
        let changes = |paths: &[&str]| {
            paths
                .iter()
                .map(|path| path.to_string())
                .collect::<Vec<_>>()
        };
        let read = [
            writer_changed(&changes(&[
                ".claude/agents/test-writer.md",
                "harness/core",
                "harness/project/testing/configuration.md",
                "src/harness/value",
                "tests/.claude/notes",
                "tests/value.check",
            ])),
            writer_changed(&changes(&[
                "harness.md",
                "src/harness/value",
                "tests/value.check",
            ])),
        ];
        let expected = [
            Some(
                "a writer changed .claude/agents/test-writer.md, harness/core, \
                 harness/project/testing/configuration.md"
                    .to_string(),
            ),
            None,
        ];
        assert_eq!(read, expected);
    }

    #[test]
    fn the_red_commits_subject_names_the_cycle_and_the_sentence_with_the_tag_or_the_feature_test_and_its_body_is_the_note()
     {
        let read = [
            message(
                Cycle::Number(3),
                "the value is blue",
                Some("the skeleton answers grey"),
            ),
            message(Cycle::Feature, "the value is blue and grey", None),
        ];
        let expected = [
            (
                "test: cycle 3, the value is blue (red)",
                "the skeleton answers grey",
            ),
            (
                "test: the feature test, the value is blue and grey (red)",
                "",
            ),
        ]
        .map(|(subject, body)| (subject.to_string(), body.to_string()));
        assert_eq!(read, expected);
    }

    #[test]
    fn red_steps_options_are_the_cycle_the_sentence_and_the_note_in_any_order_each_once_and_none_empty_and_any_other_argument_a_name_among_them_is_none()
     {
        let read = [
            &["--cycle", "3", "--sentence", "the value is blue"][..],
            &[
                "--note",
                "a note",
                "--sentence",
                "the value is blue and grey",
                "--cycle",
                "feature",
            ],
            &[
                "--cycle",
                "3",
                "--sentence",
                "the value is blue",
                "--note",
                "a note",
                "--name",
                "value::is_blue",
            ],
            &[
                "--name",
                "value::is_blue",
                "--cycle",
                "3",
                "--sentence",
                "the value is blue",
            ],
            &["--cycle", "3"],
            &["--sentence", "s"],
            &["--cycle", "3", "--sentence", "s", "--colour", "blue"],
            &["--cycle", "3", "--cycle", "4", "--sentence", "s"],
            &["--cycle", "3", "--sentence", "s", "--sentence", "t"],
            &["--cycle", "3", "--sentence", "s", "--note"],
            &["--cycle", "3", "--sentence", ""],
            &["--cycle", "3", "--sentence", "s", "--note", ""],
            &["--cycle", "0", "--sentence", "s"],
            &["--cycle", "one", "--sentence", "s"],
            &[],
        ]
        .map(|args| options(args).map(|read| (read.cycle, read.sentence, read.note)));
        let expected = [
            Some((Cycle::Number(3), "the value is blue", None)),
            Some((Cycle::Feature, "the value is blue and grey", Some("a note"))),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
        ];
        assert_eq!(read, expected);
    }
}

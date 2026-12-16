//! The green step: the code that makes a test pass, or a refactor, committed as the cycle's green where it follows the
//! state at the head, or refused with the words that say why.

use std::fs;
use std::io;
use std::path::Path;

use crate::red_step::Cycle;
use crate::{configuration, git, red_step, state};

/// Takes a green step from the project's root: a writer's change under `harness/` or `.claude/` refused first; then a
/// green or a refactor that does not follow the state at the head; then the configuration's lines read and the
/// baseline found, the last `test:` commit, at a numbered cycle that cycle's; then the declared tests compared with
/// the baseline, a refusal's words the report and nothing committed; else every changed file committed as the cycle's
/// green under the author git is configured with, the report the commit's hash, at the feature test even with nothing
/// changed. The file is not read and no line of the configuration is run. A failure of
/// git or of the configuration, and a baseline missing or another cycle's, are the error.
pub fn run(root: &Path, _file: &str, options: &Options) -> io::Result<(Vec<String>, bool)> {
    if let Some(words) = red_step::writer_changed(&git::uncommitted(root)?) {
        return Ok((vec![words], false));
    }
    let step = match options.step {
        Step::Move(..) => state::Step::Green(options.cycle),
        Step::Refactor(_) => state::Step::Refactor(options.cycle),
    };
    if let Some(words) = state::refusal(step, &git::subjects(root)?) {
        return Ok((vec![words], false));
    }
    let text = fs::read_to_string(root.join(configuration::PATH))?;
    let lines = configuration::lines(&text).map_err(io::Error::other)?;
    let (baseline, subject) = git::last_with_subject(root, "test:")?
        .ok_or_else(|| io::Error::other("no test: commit to compare the tests with"))?;
    if let Cycle::Number(number) = options.cycle
        && !subject.starts_with(&format!("test: cycle {number},"))
    {
        let error = format!("the last test: commit is not cycle {number}'s: {subject}");
        return Err(io::Error::other(error));
    }
    if let Some(words) = declared_tests_changed(root, &lines, &baseline)? {
        return Ok((vec![words], false));
    }
    let (subject, body) = message(options.cycle, options.step, options.note);
    let commit = if options.cycle == Cycle::Feature {
        git::commit_all_allowing_empty(root, &subject, &body)?
    } else {
        git::commit_all(root, &subject, &body)?
    };
    Ok((vec![commit], true))
}

/// The refusal of declared tests in the checkout that differ from a commit, as `tests_changed` counts them, each
/// side's files read with their text; none when every one is as the commit left it.
pub fn declared_tests_changed(
    root: &Path,
    lines: &configuration::Lines,
    commit: &str,
) -> io::Result<Option<String>> {
    let before: Vec<(String, String)> = git::files_at(root, commit)?
        .into_iter()
        .filter_map(|path| {
            let text = git::file_at(root, commit, &path)?;
            Some((path, text))
        })
        .collect();
    let after: Vec<(String, String)> = git::checkout_files(root)?
        .into_iter()
        .filter_map(|path| {
            let bytes = fs::read(root.join(&path)).ok()?;
            Some((path, String::from_utf8_lossy(&bytes).into_owned()))
        })
        .collect();
    fn borrowed(files: &[(String, String)]) -> Vec<(&str, &str)> {
        files
            .iter()
            .map(|(path, text)| (path.as_str(), text.as_str()))
            .collect()
    }
    let (before, after) = (borrowed(&before), borrowed(&after));
    Ok(tests_changed(
        &lines.tests,
        lines.test_region,
        &before,
        &after,
    ))
}

/// The refusal of declared tests that differ from the baseline, each file given with its text at the baseline and
/// now: a test file, one whose path starts with a prefix, compared whole, and a code file on its region, from the
/// marker to its end; none when every one is as the baseline left it.
pub fn tests_changed(
    prefixes: &[&str],
    marker: Option<&str>,
    before: &[(&str, &str)],
    after: &[(&str, &str)],
) -> Option<String> {
    fn text<'a>(files: &[(&str, &'a str)], path: &str) -> Option<&'a str> {
        files
            .iter()
            .find(|(file, _)| *file == path)
            .map(|(_, text)| *text)
    }
    let mut paths: Vec<&str> = before.iter().chain(after).map(|(path, _)| *path).collect();
    paths.sort();
    paths.dedup();
    let mut words = vec![];
    for path in paths {
        let (was, is) = (text(before, path), text(after, path));
        let (what, was, is) = if prefixes.iter().any(|prefix| path.starts_with(prefix)) {
            (path.to_string(), was, is)
        } else {
            (
                format!("the region of {path}"),
                was.and_then(|text| region(text, marker?)),
                is.and_then(|text| region(text, marker?)),
            )
        };
        if was != is {
            let how = match (was, is) {
                (None, _) => "added",
                (_, None) => "deleted",
                _ => "changed",
            };
            words.push(format!("{what} {how}"));
            words.extend(difference(was.unwrap_or_default(), is.unwrap_or_default()));
        }
    }
    (!words.is_empty()).then(|| {
        format!(
            "the tests changed since the last test commit\n{}",
            words.join("\n")
        )
    })
}

/// A code file's region: its text from the first line equal to the marker once both are trimmed to its end; none
/// when no line is.
fn region<'a>(text: &'a str, marker: &str) -> Option<&'a str> {
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        if line.trim() == marker.trim() {
            return Some(&text[at..]);
        }
        at += line.len();
    }
    None
}

/// The lines that differ between two texts, the lines both begin and end with left out: the earlier's after `-`,
/// then the later's after `+`.
fn difference(was: &str, is: &str) -> Vec<String> {
    let (was, is): (Vec<&str>, Vec<&str>) = (was.lines().collect(), is.lines().collect());
    let head = was.iter().zip(&is).take_while(|(a, b)| a == b).count();
    let tail = was[head..]
        .iter()
        .rev()
        .zip(is[head..].iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    let removed = was[head..was.len() - tail]
        .iter()
        .map(|line| format!("-{line}"));
    let added = is[head..is.len() - tail]
        .iter()
        .map(|line| format!("+{line}"));
    removed.chain(added).collect()
}

/// What a green step commits: the code that passes a test, its sentence and its move; or a refactor, what changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step<'a> {
    Move(&'a str, &'a str),
    Refactor(&'a str),
}

/// The green commit's subject and body: the subject the step's prefix, the cycle and what the step carries, with the
/// tag; the body the note, empty when there is none.
pub fn message(cycle: Cycle, step: Step, note: Option<&str>) -> (String, String) {
    let cycle = match cycle {
        Cycle::Number(number) => format!("cycle {number}"),
        Cycle::Feature => "the feature test".to_string(),
    };
    let subject = match step {
        Step::Move(sentence, how) => format!("feat: {cycle}, {sentence}, {how} (green)"),
        Step::Refactor(what) => format!("refactor: {cycle}, {what} (green)"),
    };
    (subject, note.unwrap_or_default().to_string())
}

/// The green step's options, read after the file: the cycle, the step and the note when given.
#[derive(Debug, PartialEq, Eq)]
pub struct Options<'a> {
    pub cycle: Cycle,
    pub step: Step<'a>,
    pub note: Option<&'a str>,
}

/// The options read from the arguments after the file, in any order, each at most once and none empty: `--cycle`
/// required, a positive number or `feature`; `--sentence` with `--move`, or `--refactor`, one of the two; `--note`
/// optional; none for any other arguments, `--correction` among them.
pub fn options<'a>(args: &[&'a str]) -> Option<Options<'a>> {
    let (mut cycle, mut sentence, mut how, mut refactor, mut note) = (None, None, None, None, None);
    for pair in args.chunks(2) {
        let slot = match pair[0] {
            "--cycle" => &mut cycle,
            "--sentence" => &mut sentence,
            "--move" => &mut how,
            "--refactor" => &mut refactor,
            "--note" => &mut note,
            _ => return None,
        };
        let value = pair.get(1).filter(|value| !value.is_empty())?;
        if slot.replace(*value).is_some() {
            return None;
        }
    }
    let cycle = Cycle::read(cycle?)?;
    let step = match (sentence, how, refactor) {
        (Some(sentence), Some(how), None) => Step::Move(sentence, how),
        (None, None, Some(what)) => Step::Refactor(what),
        _ => return None,
    };
    Some(Options { cycle, step, note })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_declared_test_file_changed_added_or_deleted_since_the_baseline_or_a_code_files_region_from_the_marker_to_the_end_changed_or_new_is_refused_with_the_difference_shown_none_when_every_one_is_as_the_baseline_left_it()
     {
        let prefixes = ["checks/", "specs/"];
        let marker = Some("# tests");
        let before = [
            ("checks/value.check", "blue\ngrey\nred\n"),
            ("checks/old.check", "old\n"),
            ("specs/kept.spec", "kept\n"),
            ("src/value", "grey\n  # tests\na check\nanother check\n"),
            ("src/new", "code\n"),
            ("README", "words\n"),
        ];
        let after = [
            ("checks/value.check", "blue\ngreen\nred\n"),
            ("specs/kept.spec", "kept\n"),
            ("specs/new.spec", "new\n"),
            (
                "src/value",
                "grey\n  # tests\na check\nanother check, changed\n",
            ),
            ("src/new", "code\n# tests\na test\n"),
            ("README", "other words\n"),
        ];
        let unchanged = [
            ("checks/value.check", "blue\ngrey\nred\n"),
            ("checks/old.check", "old\n"),
            ("specs/kept.spec", "kept\n"),
            ("src/value", "blue\n  # tests\na check\nanother check\n"),
            ("src/new", "more code\n"),
            ("README", "other words\n"),
        ];
        let read = [
            tests_changed(&prefixes, marker, &before, &after),
            tests_changed(&prefixes, marker, &before, &unchanged),
        ];
        let expected = [
            Some(
                "the tests changed since the last test commit\n\
                 checks/old.check deleted\n\
                 -old\n\
                 checks/value.check changed\n\
                 -grey\n\
                 +green\n\
                 specs/new.spec added\n\
                 +new\n\
                 the region of src/new added\n\
                 +# tests\n\
                 +a test\n\
                 the region of src/value changed\n\
                 -another check\n\
                 +another check, changed"
                    .to_string(),
            ),
            None,
        ];
        assert_eq!(read, expected);
    }

    #[test]
    fn the_green_commits_subject_names_the_cycle_and_the_sentence_with_the_move_or_what_changed_for_a_refactor_or_the_feature_test_with_the_tag_and_its_body_the_note()
     {
        let read = [
            message(
                Cycle::Number(3),
                Step::Move("the value is blue", "fake it"),
                Some("the value a constant"),
            ),
            message(
                Cycle::Feature,
                Step::Move("the value is blue and grey", "green by the cycles"),
                None,
            ),
            message(Cycle::Number(3), Step::Refactor("the lines in order"), None),
        ];
        let expected = [
            (
                "feat: cycle 3, the value is blue, fake it (green)",
                "the value a constant",
            ),
            (
                "feat: the feature test, the value is blue and grey, green by the cycles (green)",
                "",
            ),
            ("refactor: cycle 3, the lines in order (green)", ""),
        ]
        .map(|(subject, body)| (subject.to_string(), body.to_string()));
        assert_eq!(read, expected);
    }

    #[test]
    fn green_steps_options_are_the_cycle_the_sentence_with_the_move_or_the_refactor_and_the_note_in_any_order_each_once_and_none_empty_and_any_other_argument_a_correction_among_them_is_none()
     {
        let read = [
            options(&[
                "--cycle",
                "3",
                "--sentence",
                "the value is blue",
                "--move",
                "fake it",
            ]),
            options(&[
                "--note",
                "a note",
                "--refactor",
                "the lines in order",
                "--cycle",
                "feature",
            ]),
            options(&[
                "--move",
                "green by the cycles",
                "--note",
                "a note",
                "--sentence",
                "the value is blue and grey",
                "--cycle",
                "feature",
            ]),
            options(&[
                "--correction",
                "the expected value was grey",
                "--cycle",
                "4",
            ]),
            options(&[
                "--cycle",
                "4",
                "--refactor",
                "the lines in order",
                "--correction",
                "the expected value was grey",
            ]),
            options(&[
                "--cycle",
                "3",
                "--sentence",
                "s",
                "--move",
                "m",
                "--correction",
                "c",
            ]),
            options(&["--cycle", "3", "--sentence", "s", "--refactor", "r"]),
            options(&["--cycle", "3", "--move", "m"]),
            options(&["--cycle", "3", "--sentence", "s"]),
            options(&["--cycle", "3", "--refactor", "r", "--note", ""]),
            options(&["--cycle", "3", "--sentence", "", "--move", "m"]),
            options(&["--cycle", "3", "--cycle", "4", "--refactor", "r"]),
            options(&["--cycle", "3", "--refactor", "r", "--colour", "blue"]),
            options(&["--cycle", "3", "--refactor"]),
            options(&["--cycle", "0", "--refactor", "r"]),
            options(&["--cycle", "one", "--refactor", "r"]),
            options(&["--refactor", "r"]),
            options(&[]),
        ];
        let expected = [
            Some(Options {
                cycle: Cycle::Number(3),
                step: Step::Move("the value is blue", "fake it"),
                note: None,
            }),
            Some(Options {
                cycle: Cycle::Feature,
                step: Step::Refactor("the lines in order"),
                note: Some("a note"),
            }),
            Some(Options {
                cycle: Cycle::Feature,
                step: Step::Move("the value is blue and grey", "green by the cycles"),
                note: Some("a note"),
            }),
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
            None,
            None,
        ];
        assert_eq!(read, expected);
    }
}

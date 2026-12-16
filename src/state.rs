//! The state at the head of a unit's branch, read from the log's subjects.

use crate::red_step::Cycle;

/// The state a step is taken in: the brief's commit, or a cycle's red or green.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Brief,
    Red(Cycle),
    Green(Cycle),
}

/// The state read from the subjects, given from the head back, with the subject it was read from; none where no
/// subject is the brief's or a step's.
pub fn read<'a>(subjects: &[&'a str]) -> Option<(State, &'a str)> {
    subjects
        .iter()
        .find_map(|subject| Some((state(subject)?, *subject)))
}

/// The state one subject is: the brief's, or a step's by its cycle and its tag; none for any other subject.
fn state(subject: &str) -> Option<State> {
    if subject.starts_with("refactor: the brief of unit ") {
        return Some(State::Brief);
    }
    let rest = ["test: ", "feat: ", "refactor: "]
        .iter()
        .find_map(|kind| subject.strip_prefix(kind))?;
    let cycle = if rest.starts_with("the feature test,") {
        Cycle::Feature
    } else {
        let (number, _) = rest.strip_prefix("cycle ")?.split_once(',')?;
        Cycle::Number(number.parse().ok()?)
    };
    if subject.ends_with(" (red)") {
        Some(State::Red(cycle))
    } else if subject.ends_with(" (green)") {
        Some(State::Green(cycle))
    } else {
        None
    }
}

/// A step the tool is asked to take: a cycle's red, green or refactor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Red(Cycle),
    Green(Cycle),
    Refactor(Cycle),
}

/// Whether a step follows the state at the head; no step follows where there is no state.
pub fn follows(step: Step, state: Option<State>) -> bool {
    use Cycle::{Feature, Number};
    let Some(state) = state else {
        return false;
    };
    match (step, state) {
        (Step::Red(cycle), State::Red(red)) if cycle == red => true,
        (Step::Red(Feature), state) => state == State::Brief,
        (Step::Red(Number(_)), state) => matches!(state, State::Red(Feature) | State::Green(_)),
        (Step::Green(cycle), State::Red(red)) => cycle == red,
        (Step::Green(Feature), State::Green(_)) => true,
        (Step::Green(cycle), State::Green(green)) => cycle == green,
        (Step::Refactor(cycle), State::Green(green)) => cycle == green,
        _ => false,
    }
}

/// The refusal of a step that does not follow the state read from the subjects, given from the head back, naming the
/// subject the state was read from, or that there is no brief's commit; none when the step follows.
pub fn refusal(step: Step, subjects: &[String]) -> Option<String> {
    let subjects: Vec<&str> = subjects.iter().map(String::as_str).collect();
    let read = read(&subjects);
    (!follows(step, read.map(|(state, _)| state))).then(|| {
        let subject = read.map_or("no brief's commit", |(_, subject)| subject);
        format!("the step does not follow the state at the head: {subject}")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_state_is_read_from_the_last_subject_from_the_head_back_that_is_the_briefs_or_a_steps_its_cycle_a_number_or_the_feature_test_and_red_or_green_by_its_tag_any_other_subject_passed_over_and_none_where_no_subject_is_one()
     {
        const BRIEF: &str = "refactor: the brief of unit 0001-value (green)";
        const FEATURE_RED: &str = "test: the feature test, the value is blue and grey (red)";
        const RED_1: &str = "test: cycle 1, the value is blue (red)";
        const GREEN_1: &str = "feat: cycle 1, the value is blue, obvious implementation (green)";
        const REFACTOR_1: &str = "refactor: cycle 1, the value's lines sorted (green)";
        const TEST_GREEN_2: &str = "test: cycle 2, the value is green, already green (green)";
        const FEATURE_GREEN: &str =
            "feat: the feature test, the value is blue and grey, green by the cycles (green)";
        const BY_HAND: &str = "a commit made by hand";
        const UNTAGGED: &str = "test: cycle 3, the value is red";
        let cases: [&[&str]; 11] = [
            &[],
            &["the base", "an earlier commit"],
            &[BRIEF, "the base"],
            &[FEATURE_RED, BRIEF],
            &[RED_1, FEATURE_RED, BRIEF],
            &[GREEN_1, RED_1, FEATURE_RED, BRIEF],
            &[REFACTOR_1, GREEN_1, RED_1],
            &[TEST_GREEN_2, GREEN_1],
            &[FEATURE_GREEN, GREEN_1],
            &[BY_HAND, RED_1, FEATURE_RED, BRIEF],
            &[UNTAGGED, BY_HAND, GREEN_1, RED_1],
        ];
        let states: Vec<Option<(State, &str)>> =
            cases.iter().map(|subjects| read(subjects)).collect();
        let expected = vec![
            None,
            None,
            Some((State::Brief, BRIEF)),
            Some((State::Red(Cycle::Feature), FEATURE_RED)),
            Some((State::Red(Cycle::Number(1)), RED_1)),
            Some((State::Green(Cycle::Number(1)), GREEN_1)),
            Some((State::Green(Cycle::Number(1)), REFACTOR_1)),
            Some((State::Green(Cycle::Number(2)), TEST_GREEN_2)),
            Some((State::Green(Cycle::Feature), FEATURE_GREEN)),
            Some((State::Red(Cycle::Number(1)), RED_1)),
            Some((State::Green(Cycle::Number(1)), GREEN_1)),
        ];
        assert_eq!(states, expected);
    }

    #[test]
    fn a_red_follows_its_own_red_the_feature_tests_red_the_brief_and_a_cycles_red_the_feature_tests_red_or_any_green_a_green_follows_its_own_red_or_its_own_green_and_the_feature_tests_green_any_green_a_refactor_follows_its_own_green_and_no_other_step_follows_none_where_there_is_no_state()
     {
        use Cycle::{Feature, Number};
        let cases: [(Step, Option<State>, bool); 32] = [
            (Step::Red(Feature), Some(State::Brief), true),
            (Step::Red(Feature), Some(State::Red(Feature)), true),
            (Step::Red(Feature), Some(State::Red(Number(1))), false),
            (Step::Red(Feature), Some(State::Green(Number(1))), false),
            (Step::Red(Feature), None, false),
            (Step::Red(Number(1)), Some(State::Brief), false),
            (Step::Red(Number(1)), Some(State::Red(Feature)), true),
            (Step::Red(Number(1)), Some(State::Red(Number(1))), true),
            (Step::Red(Number(2)), Some(State::Red(Number(1))), false),
            (Step::Red(Number(2)), Some(State::Green(Number(1))), true),
            (Step::Red(Number(1)), Some(State::Green(Number(3))), true),
            (Step::Red(Number(2)), Some(State::Green(Feature)), true),
            (Step::Red(Number(1)), None, false),
            (Step::Green(Number(1)), Some(State::Brief), false),
            (Step::Green(Number(1)), Some(State::Red(Number(1))), true),
            (Step::Green(Number(2)), Some(State::Red(Number(1))), false),
            (Step::Green(Number(1)), Some(State::Red(Feature)), false),
            (Step::Green(Number(1)), Some(State::Green(Number(1))), true),
            (Step::Green(Number(1)), Some(State::Green(Number(2))), false),
            (Step::Green(Number(1)), None, false),
            (Step::Green(Feature), Some(State::Brief), false),
            (Step::Green(Feature), Some(State::Red(Feature)), true),
            (Step::Green(Feature), Some(State::Red(Number(1))), false),
            (Step::Green(Feature), Some(State::Green(Number(2))), true),
            (Step::Green(Feature), Some(State::Green(Feature)), true),
            (Step::Green(Feature), None, false),
            (
                Step::Refactor(Number(1)),
                Some(State::Green(Number(1))),
                true,
            ),
            (
                Step::Refactor(Number(1)),
                Some(State::Green(Number(2))),
                false,
            ),
            (
                Step::Refactor(Number(1)),
                Some(State::Red(Number(1))),
                false,
            ),
            (Step::Refactor(Number(1)), Some(State::Brief), false),
            (Step::Refactor(Feature), Some(State::Green(Feature)), true),
            (Step::Refactor(Feature), None, false),
        ];
        let ruled: Vec<(Step, Option<State>, bool)> = cases
            .iter()
            .map(|&(step, state, _)| (step, state, follows(step, state)))
            .collect();
        assert_eq!(ruled, cases.to_vec());
    }
}

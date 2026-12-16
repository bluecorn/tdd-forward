//! The testing configuration's reader: the lines for the tool, in a fenced block of `key: value` lines.

/// The testing configuration, its path from the project's root.
pub const PATH: &str = "harness/project/testing/configuration.md";

/// The lines for the tool: the tests' path prefixes, and the test-region marker when there is one.
#[derive(Debug, PartialEq, Eq)]
pub struct Lines<'a> {
    pub tests: Vec<&'a str>,
    pub test_region: Option<&'a str>,
}

/// The lines for the tool, read from the configuration's fenced block: `tests` split on whitespace, `test-region`
/// none when it is absent or `none`; an error when no fenced line holds `tests`.
pub fn lines(configuration: &str) -> Result<Lines<'_>, String> {
    let value = |key| value(configuration, key);
    Ok(Lines {
        tests: value("tests")?.split_whitespace().collect(),
        test_region: value("test-region").ok().filter(|marker| *marker != "none"),
    })
}

/// A key's value in the configuration's fenced block of lines, the block found as the one holding the key, the value
/// trimmed; an error naming the key when no fenced line holds it.
fn value<'a>(configuration: &'a str, key: &str) -> Result<&'a str, String> {
    let mut fenced = false;
    for line in configuration.lines() {
        if line.starts_with("```") {
            fenced = !fenced;
        } else if fenced
            && let Some(value) = line
                .strip_prefix(key)
                .and_then(|rest| rest.strip_prefix(':'))
        {
            return Ok(value.trim());
        }
    }
    Err(format!(
        "the testing configuration has no {key} line in a fenced block"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tests_prefixes_and_the_test_region_marker_are_read_from_the_testing_configurations_fenced_block_and_a_configuration_with_no_tests_line_in_one_is_an_error()
     {
        let rust = "# How this project tests\n\n\
                    tests: the prefixes of the test files' paths\n\n\
                    ```sh\n\
                    cargo build\n\
                    ```\n\n\
                    The lines for the tool:\n\n\
                    ```\n\
                    tests: tests/\n\
                    test-region: #[cfg(test)]\n\
                    one-file: sh one-file.sh {file}\n\
                    suite: cargo test\n\
                    format: cargo fmt --check\n\
                    analyze: cargo clippy -- -D warnings\n\
                    ```\n";
        let shell = "# The lines\n\n\
                     ```\n\
                     tests:  checks/   specs/ \n\
                     test-region: none\n\
                     ```\n";
        let unmarked = "```\n\
                        tests: t/\n\
                        suite: sh t.sh t\n\
                        ```\n";
        let unfenced = "# The lines\n\ntests: checks/\ntest-region: # tests\n";
        let without = "# The lines\n\n\
                       tests: checks/\n\n\
                       ```\n\
                       test-region: # tests\n\
                       suite: sh check.sh checks\n\
                       ```\n";
        let read = [
            lines(rust),
            lines(shell),
            lines(unmarked),
            lines(unfenced),
            lines(without),
            lines(""),
        ];
        let error =
            || Err("the testing configuration has no tests line in a fenced block".to_string());
        let expected = [
            Ok(Lines {
                tests: vec!["tests/"],
                test_region: Some("#[cfg(test)]"),
            }),
            Ok(Lines {
                tests: vec!["checks/", "specs/"],
                test_region: None,
            }),
            Ok(Lines {
                tests: vec!["t/"],
                test_region: None,
            }),
            error(),
            error(),
            error(),
        ];
        assert_eq!(read, expected);
    }
}

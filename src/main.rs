//! tdd-forward: the keeper of the loop, its commands run by the session from the project's root.

use std::io;
use std::path::Path;
use std::process::ExitCode;

use tdd_forward::{green_step, red_step, setup};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["setup", document] => report("setup", |root| setup::run(root, document)),
        ["red-step", file, options @ ..] if let Some(given) = red_step::options(options) => {
            report("red-step", |root| red_step::run(root, file, &given))
        }
        ["green-step", file, options @ ..] if let Some(given) = green_step::options(options) => {
            report("green-step", |root| green_step::run(root, file, &given))
        }
        _ => {
            eprintln!(
                "usage: tdd-forward setup <budget-document>\n       \
                 tdd-forward red-step <file> --cycle <N|feature> --sentence \"<sentence>\" \
                 [--note \"<text>\"]\n       \
                 tdd-forward green-step <file> --cycle <N|feature> (--sentence \"<sentence>\" \
                 --move \"<move>\" | --refactor \"<what changed>\") \
                 [--note \"<text>\"]"
            );
            ExitCode::from(2)
        }
    }
}

/// A command run from the project's root, the current folder: its report's lines on standard output, exit 0 when it
/// holds and 1 when it does not; its error on standard error after the command's name, exit 2.
fn report(command: &str, run: impl FnOnce(&Path) -> io::Result<(Vec<String>, bool)>) -> ExitCode {
    match std::env::current_dir().and_then(|root| run(&root)) {
        Ok((lines, holds)) => {
            for line in lines {
                println!("{line}");
            }
            if holds {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        Err(error) => {
            eprintln!("tdd-forward {command}: {error}");
            ExitCode::from(2)
        }
    }
}

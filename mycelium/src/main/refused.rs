//! How the refusal a command ends on is said. Its one line,
//! `mycelium: ` and the sentence, is what the tests and every program
//! that runs the command read, so into a pipe, a file and the journal
//! it stays as it was. At a terminal a person reads it, and a sentence
//! that ran the width of the window twice over hid what was refused in
//! its opening words: there it is drawn as the terminal kit draws a
//! failure, what was refused under the failed mark and the rest of the
//! sentence under that, each wrapped under its own words. No word of
//! the sentence is changed or left out, but one wider than the
//! terminal, a long path, which the kit cuts in its middle as it does
//! in every failure. The cases are `tests/refused.rs`'s, which run the
//! command at a terminal and through a pipe.
//!
//! A refusal that ends by a code of the command's own, as a machine
//! that was asked nothing ends 69, is said the same way ([`ended`]):
//! in parts at a terminal, and anywhere else the one line it was. The
//! cases are those of each such command, run at a terminal.

use std::process::ExitCode;

use terminal_kit::{Environment, Exit, Failure};

/// What closes the opening of a refusal's sentence, what was refused,
/// off the rest of it: why, and what lists or mends it.
const GOES_ON: &str = "; ";

/// The refusal `sentence` as the kit draws one that ends `exit`, where
/// a person reads it: `environment`'s stderr is a terminal. What was
/// refused is the sentence as far as its first `; `, and the rest is
/// said under it whole; a sentence with none is what was refused,
/// whole. It is escaped first as the one line is, newlines too, since
/// a refusal often quotes a far node's answer. Where no terminal reads
/// it there is nothing to draw, and [`line`] is what is said.
pub(super) fn drawn(sentence: &str, exit: Exit, environment: &Environment) -> Option<Failure> {
    if !environment.stderr {
        return None;
    }
    let sentence = mycelium::declared::controls_escaped(sentence);
    Some(match sentence.split_once(GOES_ON) {
        Some((what, rest)) => Failure::new(exit, what).because(rest),
        None => Failure::new(exit, sentence),
    })
}

/// Says the refusal `sentence` of a command that ends by `exit`, a
/// code of its own rather than the 1 or 64 a failure of the work ends
/// with, and answers that code: at a terminal as [`drawn`] sets it,
/// and anywhere else as the one line it was, with no mark of an error
/// in the journal, where a unit that ends so by design reads its own
/// code.
pub(super) fn ended(sentence: &str, exit: Exit) -> ExitCode {
    let environment = Environment::here();
    if let Some(failure) = drawn(sentence, exit, &environment) {
        return super::ended(&failure, &environment);
    }
    tell!("mycelium: {sentence}");
    ExitCode::from(exit.code())
}

/// The one line a refusal is where no terminal reads it: the command's
/// name and `sentence`, marked an error only where stderr is the
/// journal's, which takes the mark off. The log's writer escapes it as
/// it is told.
pub(super) fn line(sentence: &str, environment: &Environment) -> String {
    let mark = if environment.journal { "<3>" } else { "" };
    format!("{mark}mycelium: {sentence}")
}

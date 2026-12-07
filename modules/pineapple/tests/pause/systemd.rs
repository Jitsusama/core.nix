//! What the fake machine's systemctl says of the names it is given, as
//! the real one would: which timers a list was asked of, and the name it
//! doesn't know that fails a stop, a freeze or a thaw.

use super::Machine;

/// Whether a list of timers asked with `words` after its options was
/// asked of `timer`: whether it is one of the patterns after the word
/// that ends them, each `*` in one standing for any run. A list sent no
/// such word, or no pattern, lists nothing here, where the real one
/// would list every timer running.
pub(super) fn asked_of(words: &[&str], timer: &str) -> bool {
    let patterns = words.iter().skip_while(|word| **word != "--").skip(1);
    patterns
        .into_iter()
        .any(|pattern| match pattern.split_once('*') {
            Some((starts, ends)) => timer.starts_with(starts) && timer.ends_with(ends),
            None => *pattern == timer,
        })
}

/// What systemctl says, having done the rest, of the first name it
/// doesn't know among those `words` ask it to stop, freeze or thaw: a
/// timer the machine says is gone, as one a switch took away, or a unit
/// that no longer runs, as a scope that ended. The whole call fails
/// with it, as systemctl's does once it has gone on past the name.
pub(super) fn lost(here: &Machine, words: &[&str]) -> Option<String> {
    let name = match words {
        ["--user", "stop", "--", names @ ..] => names.iter().find(|name| here.gone.contains(name)),
        ["--user", "freeze" | "thaw", "--", names @ ..] => names
            .iter()
            .find(|name| !here.units.iter().any(|unit| unit.id == **name)),
        _ => None,
    };
    name.map(|name| format!("Unit {name} not loaded. (exit status: 5)"))
}

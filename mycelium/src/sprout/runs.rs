//! The command a sprout runs: how it is made, the model it may end
//! with, the words it may set just before pi, what its first words
//! must read as, and how a command is told to be a sprout's own,
//! word for word.

use super::{FIRST_TEXT, LINGER, SEED_VARIABLE, guards};
use crate::wire::{Model, Sprout};

/// The command a sprout starts: pi, told its first words and given its
/// seed where there is one, behind a guard that ends it before it starts
/// where it would begin in home.
#[must_use]
pub fn command(first_words: &str, seed: Option<&str>) -> Vec<String> {
    let mut said = vec![
        "sh".to_owned(),
        "-c".to_owned(),
        guards::guard(LINGER),
        "sprout".to_owned(),
        "env".to_owned(),
        format!("{FIRST_TEXT}{first_words}"),
    ];
    said.extend(seed.map(|seed| format!("{SEED_VARIABLE}={seed}")));
    said.push("pi".to_owned());
    said
}

/// Whether `text`, given pi as its first words, reads as a prompt alone
/// once the spaces before it are let go, as the node judges a word of a
/// command that tells what it opens: not empty, and not a flag (`-`), a
/// file to read in (`@`), a shell command (`!`) or one of pi's own
/// commands (`/`).
#[must_use]
pub fn reads_as_a_prompt(text: &str) -> bool {
    let text = text.trim_start();
    !text.is_empty() && !text.starts_with(['-', '@', '!', '/'])
}

/// The flag that tells pi the model a sprout names, before that model,
/// as the last two words of its command.
const MODEL_FLAG: &str = "--model";

/// Has `command`, a sprout's, end with the `model` it names, as
/// [`is_a_sprouts`] reads one.
pub fn runs_on(command: &mut Vec<String>, model: &Model) {
    command.extend([MODEL_FLAG.to_owned(), model.as_str().to_owned()]);
}

/// `words` less the model they end with, where they end with one as
/// [`runs_on`] has a sprout's command name it: the flag, then what
/// names a model ([`Model`]). None where they end otherwise.
#[must_use]
pub fn less_its_model(words: &[String]) -> Option<&[String]> {
    match words {
        [rest @ .., flag, model] if flag == MODEL_FLAG && Model::names(model) => Some(rest),
        _ => None,
    }
}

/// What a sprout's command sets, just before pi, where its session
/// has no screen of pi's: pi's own variable and its one value, which
/// the harness there reads and draws nothing by.
const NO_SCREEN: &str = "PI_SCREEN=none";

/// Has `command`, a sprout's as [`command`] makes it, say what `asked`
/// says of how its session runs, as [`is_a_sprouts`] reads each: that
/// it has no screen of pi's, just before pi, and the model it names,
/// last.
pub(super) fn as_asked(command: &mut Vec<String>, asked: &Sprout) {
    if asked.screen.is_absent() {
        command.insert(command.len().saturating_sub(1), NO_SCREEN.to_owned());
    }
    if let Some(model) = &asked.model {
        runs_on(command, model);
    }
}

/// What a sprout's command may set last before pi: the harness's
/// variable and a sprout's one word for it, by which the session
/// started says in its presence that a sprout chose its realm.
/// A node says it of a sprout asked at its own socket by a session
/// whose presence says a starter chose its realm ([`says_chosen`]).
const CHOSEN: &str = "PI_REALM_CHOSEN_BY=sprout";

/// Has `command`, a sprout's own as [`is_a_sprouts`] reads one and
/// as the node asked for it makes it, say that a sprout chose its
/// session's realm ([`CHOSEN`]): the word set last before pi, after
/// the one that leaves it no screen and before any model. A command
/// that is no sprout's own is left as it is.
pub fn says_chosen(command: &mut Vec<String>) {
    if is_a_sprouts(command) {
        let words = less_its_model(command).map_or(command.len(), <[String]>::len);
        // Pi is the last of its words, any model aside.
        command.insert(words.saturating_sub(1), CHOSEN.to_owned());
    }
}

/// `words` less what a sprout's command may set just before pi, where
/// they end with it and then pi: the word that leaves a session no
/// screen of pi's, as [`as_asked`] has a sprout's command say it, then
/// the one that says a sprout chose its realm ([`CHOSEN`]), either or
/// both, each once and in that order. None where they end otherwise:
/// either word anywhere else, or with another value, is no sprout's.
fn less_what_it_sets(words: &[String]) -> Option<Vec<String>> {
    let [set @ .., pi] = words else {
        return None;
    };
    let mut rest = set;
    for word in [CHOSEN, NO_SCREEN] {
        rest = match rest {
            [fewer @ .., last] if last == word => fewer,
            _ => rest,
        };
    }
    (pi == "pi" && rest.len() < set.len()).then(|| rest.iter().chain([pi]).cloned().collect())
}

/// Whether `asked` is a sprout's own command, as [`command`] makes it,
/// word for word behind either guard one is known behind
/// ([`guards::known`]): the guard, then pi told first words that read
/// as a prompt, and its seed where there is one; just before pi, at
/// most the one word that leaves its session no screen of pi's and
/// the one that says a sprout chose its realm
/// ([`less_what_it_sets`]), which pi reads to draw nothing and to
/// say that of its realm, and for nothing else; and after pi, at
/// most the model a sprout names
/// ([`Model`]), which chooses nothing pi loads, reads or opens.
#[must_use]
pub fn is_a_sprouts(asked: &[String]) -> bool {
    let asked = less_its_model(asked).unwrap_or(asked);
    let unset = less_what_it_sets(asked);
    let asked = unset.as_deref().unwrap_or(asked);
    let (first, seed) = match asked {
        [.., first, last] if last == "pi" && !first.starts_with(SEED_VARIABLE) => (first, None),
        [.., first, seed, last] if last == "pi" => (first, Some(seed)),
        _ => return false,
    };
    let Some(words) = first.strip_prefix(FIRST_TEXT) else {
        return false;
    };
    let seed = match seed.map(|seed| seed.strip_prefix(SEED_VARIABLE)?.strip_prefix('=')) {
        Some(None) => return false,
        Some(Some(seed)) => Some(seed),
        None => None,
    };
    reads_as_a_prompt(words) && guards::known(asked, &command(words, seed), LINGER)
}

//! The command a sprout runs: how it is made, the model it may end
//! with, what its first words must read as, and how a command is
//! told to be a sprout's own, word for word.

use super::{FIRST_TEXT, LINGER, SEED_VARIABLE, guards};
use crate::wire::Model;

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

/// Whether `asked` is a sprout's own command, as [`command`] makes it,
/// word for word behind either guard one is known behind
/// ([`guards::known`]): the guard, then pi told first words that read
/// as a prompt, and its seed where there is one; and after pi, at most the
/// model a sprout names ([`Model`]), which chooses nothing pi loads,
/// reads or opens.
#[must_use]
pub fn is_a_sprouts(asked: &[String]) -> bool {
    let asked = less_its_model(asked).unwrap_or(asked);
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

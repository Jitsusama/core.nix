//! What a start that says nobody attends its session is told where
//! only that word kept it from a machine.

use crate::placement::{Because, Miss, Need};

/// Whether `miss` says only that its machine hasn't said its node
/// keeps a start as one nobody attends
/// ([`Need::KeepsUnattended`]), so it would have taken the start but
/// for that word.
fn kept_off_by_the_word_alone(miss: &Miss) -> bool {
    !miss.because.is_empty()
        && (miss.because.iter()).all(|because| *because == Because::Unknown(Need::KeepsUnattended))
}

/// `why`, the refusal of a start that `misses` say this node, on the
/// machine `here`, placed nowhere, as its asker is told it: where
/// only the word that nobody attends it kept it from a machine, it
/// goes on to name each such machine, what mends that and whose it
/// is, and ends on who is told ([`crate::acts::TELLS`]). A refusal
/// that ends so already, as a link's of a start nobody attends does,
/// is left as it is, so nobody is told whom to tell twice, and so
/// is one of a start no machine was kept from by that word alone.
pub(in crate::node) fn ended(why: String, misses: &[Miss], here: &str) -> String {
    let tells = crate::acts::TELLS;
    let only: Vec<&str> = (misses.iter())
        .filter(|miss| kept_off_by_the_word_alone(miss))
        .map(|miss| miss.machine.as_str())
        .collect();
    let Some((last, most)) = only.split_last() else {
        return why;
    };
    if why.ends_with(tells) {
        return why;
    }
    let (named, unsaid) = match most {
        [] => ((*last).to_owned(), format!("{last} hasn't said")),
        [first] => (format!("{first} and {last}"), "neither has said".to_owned()),
        _ => {
            let named = format!("{} and {last}", most.join(", "));
            let unsaid = format!("none of {named} has said");
            (named, unsaid)
        }
    };
    format!(
        "{why}. Only the word that nobody attends it kept this start from {named}: {unsaid} \
         its node keeps that word, and a node that doesn't would read the start without it \
         and start a session that asks as an attended one does, so none was asked. What mends \
         it is a node there that says it keeps the word, as a build of mycelium at {here}'s \
         or later does, which is for whoever keeps that machine to bring about. No call \
         starts it there until then: {tells}"
    )
}

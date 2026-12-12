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

#[cfg(test)]
mod tests {
    use super::*;

    /// A refusal as placement says one, before any ending.
    const NOWHERE: &str = "nowhere: skiff lacks reach basin; tern hasn't said its node keeps a \
        start as one nobody attends";

    /// Tern, passed over only for not having said the word.
    fn tern_for_the_word() -> Miss {
        Miss {
            machine: "tern".to_owned(),
            because: vec![Because::Unknown(Need::KeepsUnattended)],
        }
    }

    // A miss that gives no reason names no machine the word kept the
    // start from: every reason of none is the word, as every reason
    // of none is anything, and a node there that keeps the word
    // would mend nothing known. So a refusal whose only miss gives
    // none is left as it is. By hand: with a miss of no reason read
    // as kept off by the word alone, this fails.
    #[test]
    fn a_miss_that_gives_no_reason_is_no_machine_the_word_alone_kept_a_start_from() {
        let gull = Miss {
            machine: "gull".to_owned(),
            because: Vec::new(),
        };
        assert_eq!(
            ended(NOWHERE.to_owned(), &[gull], "skiff"),
            NOWHERE,
            "the refusal of a start whose one miss, gull's, gives no reason"
        );
    }

    // A refusal that already ends on who is told, as a link's of a
    // start nobody attends does, is left as it is though the word
    // alone kept the start from a machine: its asker reads whom to
    // tell once. By hand: with that return taken out, this fails.
    #[test]
    fn a_refusal_that_ends_on_who_is_told_gains_no_second_ending() {
        let told =
            format!("{NOWHERE}: a session that meets this tells its orchestrator, as a finding");
        assert_eq!(
            ended(told.clone(), &[tern_for_the_word()], "skiff"),
            told,
            "the refusal of a start the word alone kept from tern, ending already on who is told"
        );
    }
}

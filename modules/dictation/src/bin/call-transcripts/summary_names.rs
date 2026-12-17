//! Whether a quote names what it's about, told by its words alone, for
//! the quotes a summary stands first as what was decided or who is to
//! do what (`summary.rs`).
//!
//! Much of what a call settles is said as agreement to the line
//! before: then we'll just do that, I'll do it. Quoted alone it tells
//! a reader nothing, and the model can't be asked: read on four of
//! Joel's calls (2026-12-16), four of the 24 lines wrongly stood first
//! were such agreements, each passed by a verdict told to refuse a
//! that with nothing it points to; and asked nothing but whether the
//! words name their thing, Gemma 4 E4B said no to 52 of 53 quotes, the
//! plainest decisions among them. Looking words up is something code
//! does: such a quote is made of the words every sentence is made of,
//! so one with no word from outside them names nothing. One such word
//! is enough to pass, since a decision is often said with one (so
//! let's go with Postgres then) and what passes is still judged twice
//! by the model: every agreement known to have stood first wrongly had
//! none, and of 20 decisions and tasks written as calls are spoken
//! none was without one.

use super::plain_words;

/// The words that name nothing by themselves, as [`plain_words`] spells
/// them, a space between each. A word left out only lets a quote by to
/// the model's verdicts, so these are the words agreements are made of
/// and no more.
const UNNAMING: [&str; 4] = [WHO, CARRYING, JOINING, AGREEING];

/// Who and which.
const WHO: &str = "i you he she it we they me him her us them my your his its our their mine \
    yours ours this that these those a an the one ones some any all both each every either \
    other another such same thing things stuff something anything everything nothing someone \
    anyone everyone whatever what which who how why where when";

/// The verbs that only carry another word, and their short forms.
const CARRYING: &str = "am is are was were be been being do does did done doing have has had \
    having will would shall should can could may might must gonna wanna gotta going go goes \
    went get gets got getting take takes took make makes made put let want need try care \
    i'll you'll he'll she'll we'll they'll it'll that'll i'm you're he's she's it's we're \
    they're that's there's here's what's let's i've you've we've they've i'd you'd we'd \
    they'd he'd she'd don't doesn't didn't won't wouldn't can't couldn't shouldn't isn't \
    aren't wasn't weren't haven't hasn't";

/// What joins and places.
const JOINING: &str = "and or but so then than if while as because for of to in on at by with \
    from into onto about over up down out off back";

/// What agrees, hedges or fills.
const AGREEING: &str = "yeah yes yep no nope not okay ok sure right alright fine cool good \
    great well just now here there like um uh er ah oh hmm mean know think guess maybe \
    probably kind sort really actually basically also too very pretty way again still even \
    only";

/// Whether `words` hold a word that could name what they're about.
pub(super) fn its_thing(words: &str) -> bool {
    plain_words(words).iter().any(|word| !unnaming(word))
}

/// Whether `word` is one of those that name nothing.
fn unnaming(word: &str) -> bool {
    UNNAMING
        .iter()
        .any(|words| words.split(' ').any(|unnaming| unnaming == word))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_agreement_to_what_another_line_said_names_nothing() {
        for words in [
            "yeah, then we'll just do that",
            "Okay, I'll do it, that's fine with me",
            "sure, yeah, let's go with that one then",
            "right, so I'll take care of it and get back to you",
            "so that's what we should do for now I think",
            "and then what we would want to do with that is sort of",
            "I\u{2019}ll do it",
        ] {
            assert!(!its_thing(words), "read as naming what it's about: {words}");
        }
    }

    #[test]
    fn a_task_or_a_decision_said_in_its_own_words_names_its_thing() {
        for words in [
            "I'll send it to you",
            "so let's go with Postgres then",
            "I'll take care of the invoices",
            "can you take the notes and put them in the folder",
            "we're just gonna keep it simple and it'll just control the T_V",
            "I think we include mute, but apart from that ... we'll go for the simpleness",
            "you're gonna own the rollout and I'll handle the comms",
            "let's just cut the dashboard from this release",
            "I will tell the team that the review moves to Thursday morning",
        ] {
            assert!(its_thing(words), "read as naming nothing: {words}");
        }
    }

    #[test]
    fn no_word_that_names_nothing_is_listed_twice_or_spelt_as_no_line_is() {
        let mut seen = Vec::new();
        for word in UNNAMING.iter().flat_map(|words| words.split(' ')) {
            assert_eq!(plain_words(word), [word], "not one plain word: {word:?}");
            assert!(!seen.contains(&word), "listed twice: {word}");
            seen.push(word);
        }
    }
}

//! What a message Joel typed to pi says of how it's going, read from its
//! words in memory alone: whether it repeats his last, reads as a
//! correction, asks where things stand, only sets a session going again,
//! or wasn't typed by him at all.
//! Each answer is a flag; no word or length of the text leaves here.

mod brief;

#[cfg(test)]
pub use brief::written;
pub use brief::{Brief, brief};

/// How alike two messages must be, by their letter pairs, to be one said
/// again.
pub const ALIKE: f64 = 0.6;

/// Words a swear can sharpen into praise, as in "looks damn good".
pub const PRAISE: [&str; 10] = [
    "amazing",
    "awesome",
    "beautiful",
    "brilliant",
    "cool",
    "fantastic",
    "good",
    "great",
    "gorgeous",
    "nice",
];

/// Whether a message reads as a correction: the last reply didn't do it.
pub fn correcting(text: &str) -> bool {
    let low = lowered(text);
    let words: Vec<&str> = low
        .split(|c: char| !(c.is_alphanumeric() || c == '\''))
        .filter(|w| !w.is_empty())
        .collect();
    let said = |w: &str| words.contains(&w);
    words
        .first()
        .is_some_and(|w| ["no", "nope", "wrong"].contains(w))
        || ["again", "still", "keeps", "wtf", "ffs", "broken", "stuck"]
            .iter()
            .any(|w| said(w))
        || words.iter().enumerate().any(|(at, w)| {
            // A swear before a word of praise is delight, not a fault.
            ["fuck", "shit", "damn"].iter().any(|s| w.starts_with(s))
                && !words.get(at + 1).is_some_and(|next| PRAISE.contains(next))
        })
        || [
            "not that",
            "every time",
            "doesn't work",
            "not working",
            "that's not",
            "why did",
            "why didn't",
            "why is",
            "why isn't",
        ]
        .iter()
        .any(|phrase| low.contains(phrase))
}

/// Whether a message asks where things stand.
pub fn asking_status(text: &str) -> bool {
    let low = lowered(text);
    [
        "where are we",
        "where we at",
        "where are things",
        "status?",
        "status update",
        "where do things stand",
        "what's the latest",
        "what's the status",
        "what's happening",
        "what is happening",
        "what's left",
        "any progress",
        "how's it going",
        "how is it going",
    ]
    .iter()
    .any(|phrase| low.contains(phrase))
}

/// Whether a message only sets a session going again, as a "." or a
/// "carry on" typed into one that went quiet: what follows is work he
/// handed it, not a reply he waits on.
pub fn nudging(text: &str) -> bool {
    let low = lowered(text);
    let words: Vec<&str> = low
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    if words.is_empty() {
        // Only marks: a "." nudges, a "?" asks.
        return low.contains('.') && !low.contains('?');
    }
    [
        "continue",
        "carry on",
        "go on",
        "go ahead",
        "keep going",
        "keep at it",
        "proceed",
        "resume",
    ]
    .contains(&words.join(" ").as_str())
}

/// How alike two messages are, from 0 to 1: the share of letter pairs
/// they have in common (Dice's coefficient).
pub fn alike(a: &str, b: &str) -> f64 {
    let pairs = |s: &str| {
        let letters: Vec<char> = lowered(s).chars().filter(|c| !c.is_whitespace()).collect();
        let mut pairs: Vec<(char, char)> = letters.windows(2).map(|w| (w[0], w[1])).collect();
        pairs.sort_unstable();
        pairs
    };
    let (a, b) = (pairs(a), pairs(b));
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }
    let (mut i, mut j, mut shared) = (0, 0, 0_u32);
    while i < a.len() && j < b.len() {
        match a[i].cmp(&b[j]) {
            std::cmp::Ordering::Less => i += 1,
            std::cmp::Ordering::Greater => j += 1,
            std::cmp::Ordering::Equal => {
                shared += 1;
                i += 1;
                j += 1;
            }
        }
    }
    2.0 * f64::from(shared) / f64::from(u32::try_from(a.len() + b.len()).unwrap_or(u32::MAX))
}

/// Whether two pains say one thing: whether more than half their words
/// that carry meaning agree. Letter pairs can't tell: on 17 November any
/// two long messages of his shared about half theirs, so a page that read
/// worse and a call he couldn't share counted as one pain hit twice.
pub fn same(a: &str, b: &str) -> bool {
    let (a, b) = (meaning(a), meaning(b));
    if a.is_empty() || b.is_empty() {
        return false;
    }
    let shared = a.intersection(&b).count();
    #[expect(clippy::cast_precision_loss, reason = "a message has few words")]
    let agree = (2 * shared) as f64 / (a.len() + b.len()) as f64;
    agree > 0.5
}

/// How many words that carry meaning two pains share, which says how
/// much `same` had to go on: "where are we at?" and a curse are the same
/// as dozens of pains by one word or two.
pub fn shared(a: &str, b: &str) -> usize {
    meaning(a).intersection(&meaning(b)).count()
}

/// His own words that he has said a thing before. Each is of his saying
/// it, not of a fault happening again: "broken again" and "every time"
/// are said of a fault he may be naming for the first time. One counts
/// only where it is said of himself ([`his`]): "you keep asking" and
/// "the linter is shouting about" hold a mark and are another's saying.
const SAID_BEFORE: [&str; 12] = [
    "keep saying",
    "keep on saying",
    "keep telling",
    "keep on telling",
    "keep asking",
    "keep on asking",
    "said multiple times",
    "said many times",
    "how many times",
    "already said",
    "said this before",
    "shouting about",
];

/// The mark said as often of a count as of his saying, which his «i»
/// may follow: "how many times do i have to ask".
const HOW_MANY: &str = "how many times";

/// How he names himself as the one saying.
const HIS: [&str; 6] = ["i", "i've", "ive", "i'd", "i'm", "im"];

/// Who else a mark may be said of: the nearest of these or of [`HIS`]
/// to a mark is whose saying it is.
const ANOTHERS: [&str; 6] = ["you", "they", "we", "he", "she", "it"];

/// How many words from a mark the one saying may stand.
const NEAR: usize = 3;

/// A word without what stands around it: a comma, a quote, a stop.
fn bare(word: &str) -> &str {
    word.trim_matches(|c: char| !(c.is_ascii_alphanumeric() || c == '\''))
}

/// Whether the nearest of `words` to name who is saying names him: the
/// first, as given, that is one of [`HIS`] or of [`ANOTHERS`]. A word
/// that ends a sentence ends the look, so an «i» of the sentence before
/// a mark says nothing of it; `backwards` says the words run back from
/// the mark, where such a word stands before any of its sentence.
fn his<'a>(words: impl Iterator<Item = &'a str>, backwards: bool) -> bool {
    for word in words.take(NEAR) {
        let ends = word.ends_with(['.', '!', '?', ';', ':']);
        if backwards && ends {
            return false;
        }
        if HIS.contains(&bare(word)) {
            return true;
        }
        if ANOTHERS.contains(&bare(word)) || ends {
            return false;
        }
    }
    false
}

/// Whether a message says, in his own words, that he has said it before,
/// as on 14 December: "why do we keep running into this. i keep saying
/// we need to have cloud machines able to". A mark is read word by
/// word, so one broken over a line's end is still one, and it counts
/// only where the nearest word naming who says it, within [`NEAR`]
/// before it, is his own; [`HOW_MANY`] may have it after too. It is a
/// floor: "as i said before" and "i told you already" hold no mark.
pub fn said_before(text: &str) -> bool {
    let low = lowered(text);
    let words: Vec<&str> = low.split_whitespace().collect();
    SAID_BEFORE.iter().any(|whole| {
        let mark: Vec<&str> = whole.split(' ').collect();
        (0..words.len()).any(|at| {
            let said = words[at..].iter().map(|word| bare(word));
            said.take(mark.len()).eq(mark.iter().copied())
                && (his(words[..at].iter().rev().copied(), true)
                    || (*whole == HOW_MANY && his(words[at + mark.len()..].iter().copied(), false)))
        })
    })
}

/// Words too common to say what a pain is about, his frustration's among
/// them: "broken again" is said of anything, so it can't make two pains
/// one.
const NO_MEANING: &[&str] = &[
    "the", "and", "but", "for", "with", "are", "was", "this", "that", "not", "does", "have", "has",
    "just", "can", "how", "what", "when", "its", "it's", "i'm", "all", "any", "from", "then",
    "there", "their", "them", "they", "too", "very", "our", "you", "again", "still", "why",
    "doesn't", "don't", "didn't", "isn't", "can't", "won't", "work", "works", "working", "broken",
    "please", "now",
];

/// A message's words that carry meaning: lowered, past two letters, and
/// not among [`NO_MEANING`].
fn meaning(text: &str) -> std::collections::BTreeSet<String> {
    lowered(text)
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '\''))
        .map(|word| word.trim_matches('\''))
        .filter(|word| word.len() > 2 && !NO_MEANING.contains(word))
        .map(str::to_owned)
        .collect()
}

/// Whether a user message came from somewhere other than his keys: the
/// harness, a peer, the launcher's steering, a compaction's carry-on, a
/// sprouted session's brief, which quotes the ask it was sprouted from, or
/// the quest workflow's ask for an ending session's necromass, which on 2
/// December was heard as his hurt in WTF5K2's session.
/// Such a message opens no turn, so what answers it isn't timed as his
/// wait either. The sprout openings are the harness's two fixed briefs,
/// whole, so his own words opening the same way are still heard, and the
/// ending's ask is known by its opening and the fixed sentence after what
/// ended it, for the same reason. The node's own brief is a cell's when a
/// cell asked for it; one he started himself is his, as `heard` reads it.
pub fn automated(text: &str) -> bool {
    let text = text.trim_start();
    brief(text) == Some(Brief::Asked)
        || [
            "[",
            "<",
            "Mesh message",
            "Reloaded",
            "At a glance",
            "The conversation history",
            "Carry on",
            "Continue",
            "You are ",
            "Your ",
            "Woken by ",
            "This session was sprouted, and quest ",
            "This session was sprouted for quest ",
        ]
        .iter()
        .any(|opening| text.starts_with(opening))
        || text
            .strip_prefix("This session is being ended (")
            .and_then(|rest| rest.split_once("). "))
            .is_some_and(|(_, ask)| {
                ask.starts_with("Before it ends, leave your necromass for the next cell")
            })
}

/// His words in a user message, or none when someone else's: from a brief
/// the node opened a session with that he started, the words or link he
/// started it from.
pub fn heard(text: &str) -> Option<&str> {
    match brief(text) {
        Some(Brief::Typed(started)) => Some(started),
        Some(Brief::Asked) => None,
        None => (!automated(text)).then_some(text),
    }
}

fn lowered(text: &str) -> String {
    text.to_lowercase().replace('\u{2019}', "'")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corrections_and_status_questions_are_told_apart() {
        assert!(correcting("it's still slow"), "still");
        assert!(correcting("No, the other window"), "an opening no");
        assert!(correcting("wtf happened"), "a swear");
        assert!(!correcting("now do the backlight"), "a plain ask");
        assert!(!correcting("know this"), "no as part of a word");
        assert!(
            !correcting("make it look fucking awesome."),
            "a swear that praises"
        );
        assert!(!correcting("that's damn good"), "a swear before praise");
        assert!(
            correcting("this fucking thing"),
            "a swear before anything else"
        );
        assert!(asking_status("where are we at?"), "where are we");
        assert!(asking_status("What\u{2019}s left"), "a curly apostrophe");
        assert!(asking_status("status update"), "his most usual ask");
        assert!(
            asking_status("where do things stand?"),
            "where things stand"
        );
        assert!(asking_status("what's the latest"), "the latest");
        assert!(
            !asking_status("make the status line green"),
            "status as a thing"
        );
    }

    #[test]
    fn a_nudge_only_sets_a_session_going_again() {
        assert!(nudging("."), "a dot");
        assert!(nudging(" ... "), "dots and spaces");
        assert!(nudging("continue"), "continue");
        assert!(nudging("Carry on!"), "carry on");
        assert!(nudging("keep going"), "keep going");
        assert!(nudging("go ahead"), "go ahead");
        assert!(!nudging(""), "nothing typed is no nudge");
        assert!(!nudging("go on with the backlight"), "an ask of its own");
        assert!(!nudging("why?"), "a question");
    }

    #[test]
    fn pains_are_one_when_their_words_agree_not_their_letters() {
        // Pairs heard on 17 November that letter pairs scored above half.
        assert!(
            same("status update pleeease", "status update"),
            "the one he said twice"
        );
        assert!(
            !same(
                "i am not able to show launcher when screen sharing over tuple; \
                 it won't show up for others",
                "i'm at the state where I have no clue how to start new work, \
                 it's just a mess"
            ),
            "two long messages about different things"
        );
        assert!(
            !same(
                "FYI; this page is worse than never. now text takes over the whole \
                 thing",
                "readying this, it has the foundations of a good idea, but it \
                 doesn't work yet"
            ),
            "nor these"
        );
        assert!(
            same(
                "The launcher is slow to open",
                "launcher so slow to open again"
            ),
            "the same words, said differently"
        );
        assert!(!same("", "the launcher"), "nothing says nothing");
        assert!(
            !same("it is so", "it is so"),
            "nor do words too short to mean"
        );
        assert!(
            !same("the launcher is broken again", "the bar is broken again"),
            "his frustration is no meaning of its own"
        );
        assert!(
            !same("it still doesn't work", "why doesn't this work"),
            "nor is a complaint with nothing in it"
        );
    }

    #[test]
    fn a_wake_a_peer_sent_is_automated() {
        assert!(
            automated("Woken by 1JQPPC on WCJQSG's ruling da5a35fb (the quest ..."),
            "a peer's wake"
        );
        assert!(!automated("woken by the alarm again"), "his own words");
    }

    #[test]
    fn the_ask_for_an_ended_sessions_necromass_is_automated() {
        let ask = "This session is being ended (quest-workflow, its quest \
                   QEST-20261130-WTF5K2 being concluded). Before it ends, leave your \
                   necromass for the next cell on this quest: write this alone on one line \
                   of your reply's text, as one-line JSON, not in a tool call:\n\
                   necromass: {\"learnt\": [...], \"undone\": [...]}";
        assert!(
            automated(ask),
            "the harness's ask as a quest ends was heard as his"
        );
        assert!(
            !automated("This session is being ended too soon, stop it"),
            "his own words about an ending"
        );
        assert!(
            !automated("This session is being ended (again). Why does it keep ending?"),
            "his own words opening as the ask does"
        );
    }

    #[test]
    fn a_sprouted_sessions_brief_is_automated() {
        let brief = "This session was sprouted, and quest QEST-20261124-MBP857 is made \
                     and loaded for it from the words it was asked with: \"Joel's ask \
                     (18:12 Tue 24 Nov): 'let's have some agent cells do extensive \
                     comparative analysis. identify what opus 5.5 fable 5.2 and neon \
                     are good or bad at'\"";
        let ended = "This session was sprouted for quest QEST-20261124-MBP857, which has \
                     since ended, so its work is done. Take on nothing new; say so in a line.";
        for (case, text) in [("a sprout's brief", brief), ("an ended sprout's", ended)] {
            assert!(automated(text), "{case} was heard as his words");
        }
        for text in [
            "This session was sprouted wrong, fix it",
            "this session was sprouted, and quest names are wrong",
        ] {
            assert!(!automated(text), "his own words about a sprout: {text}");
        }
    }

    #[test]
    fn a_cells_sprout_is_no_ones_and_his_own_start_is_his_words() {
        // Copied whole from what mycelium's first_words wrote at 379d2bfc,
        // a cell's sprout quoting a swear of his, then the same unasked.
        let asked = "The person sprouted this session from their words: \"Joel said: \
            this damn plan broke again\". Make them a quest of its own now: call quest \
            create with kind quest, priority driving, a title of your own drawn from them, \
            and note set to their words as they said them. No quest is loaded here, so it \
            is made at the top of the tree and loaded. Once it exists, tie it on the map \
            to the cell it came from: mycelium web <its id> tie <its id> IKQ63G --how \
            sprouted-from. The whole quest is yours: plan it, build it, merge what passes \
            its checks, and tell the person what it needs from them as it comes, each line \
            saying the work, why it exists, where it stands and what you ask. Nobody else \
            loads it.";
        let typed = asked.replace(
            " Once it exists, tie it on the map to the cell it came from: mycelium web \
             <its id> tie <its id> IKQ63G --how sprouted-from.",
            "",
        );
        assert!(automated(asked), "a cell's sprout was heard as his");
        assert_eq!(heard(asked), None, "a cell's sprout was heard as his");
        assert!(!automated(&typed), "his own start was dropped");
        assert_eq!(
            heard(&typed),
            Some("Joel said: this damn plan broke again"),
            "his own start wasn't heard as the words he typed"
        );
        assert_eq!(
            heard("why is this slow"),
            Some("why is this slow"),
            "his words"
        );
        assert_eq!(heard("Mesh message [a] (fyi)"), None, "a peer's");
    }

    #[test]
    fn his_word_that_he_said_it_before_is_told_from_a_fault_come_again() {
        for text in [
            "why do we keep running into this. i keep saying we need cloud machines",
            "I Keep On Saying this",
            "i have said multiple times that the gate runs first",
            "how many times do i have to ask for this",
            "i\u{2019}ve already said no dates",
            "I have been shouting about this for weeks.",
            // Each mark the others don't try, and one over a line's end.
            "i keep telling you the gate runs first",
            "I keep on telling them",
            "i keep asking for this",
            "i keep on asking for the same thing",
            "i've said many times that it runs first",
            "i said this before, no dates",
            "i keep\nsaying it",
            "how many times must i say it",
            // His «i» ends the mark's own sentence and is still his.
            "how many times must i? this is the third",
        ] {
            assert!(said_before(text), "his word he said it before: {text}");
        }
        // A mark said of another's saying, or of a tool's, is no word
        // of his that he said it before, nor is one whose «i» ended
        // the sentence before it (round 000574).
        for text in [
            "why do you keep asking me to confirm",
            "you keep telling me it's merged",
            "wtf, you keep saying it's fixed",
            "no, you already said that",
            "how many times did the gate run before it passed",
            "the linter is shouting about unused imports",
            "they keep telling me the page is down",
            "that is not what i meant. you keep saying otherwise",
            "i think you keep saying it wrong",
            "how many times does it retry before i see it",
            "do as i said. keep asking them until it lands",
            // An «i» that ends the sentence before is not the mark's.
            "they said the same as i. keep asking them",
            "i was told to keep asking",
        ] {
            assert!(
                !said_before(text),
                "a mark said of another's saying was taken for his own: {text}"
            );
        }
        for text in [
            "it broke yet again",
            "this fails every time",
            "the build is still broken",
            "this has been slow for weeks",
            "keep the gate as it is, saying nothing new",
        ] {
            assert!(
                !said_before(text),
                "a fault come again, or no fault: {text}"
            );
        }
    }

    #[test]
    fn shared_counts_the_words_of_meaning_two_pains_agree_on() {
        assert_eq!(
            shared("where are we at?", "where are we at overall?"),
            1,
            "a status ask shares one word of meaning with another"
        );
        assert_eq!(
            shared(
                "the record page looks wrong on the wide screen",
                "Record page still looks wrong, wide screen btw"
            ),
            6,
            "each word of meaning both say, whatever its case, and none of frustration's"
        );
        assert_eq!(shared("", "the record page"), 0, "nothing shares nothing");
    }

    #[test]
    fn alike_messages_share_most_letter_pairs() {
        assert!(
            alike("fix the launcher", "fix the launcher!") > ALIKE,
            "nearly the same"
        );
        assert!(
            alike("fix the launcher", "look at the backlight") < ALIKE,
            "different asks"
        );
        assert!(
            alike("", "x").abs() < f64::EPSILON,
            "an empty message is like nothing"
        );
    }
}

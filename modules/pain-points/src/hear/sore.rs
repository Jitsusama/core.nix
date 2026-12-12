//! Which ways a message of Joel's says something hurt: he corrected an
//! agent or swore at it, asked where things stand (the system didn't tell
//! him first), only set a session going again, held it up, said a thing
//! again soon after, or said he was kept waiting. A message of none of
//! these, praise or a plain ask, hurt nothing.
//!
//! It is stricter than words.rs's `correcting`, which `read` counts as a
//! sign: what this hears goes to a cell as a finding, so a "still" that
//! only means "yet", or a swear, is no correction by itself, and a swear
//! is said as one.
//!
//! Long because each word list sits beside the test that says each of its
//! words as he'd say it, so a word dropped from a list fails here, and a
//! list's filler is read in one split of sentences, clauses and lines.

use crate::words::{ALIKE, PRAISE, alike, asking_status, nudging};

/// Phrases that say the last go didn't do it, each matched as whole words;
/// one ending in `*` takes any ending on its last word, so "still fail*"
/// hears "still failing" too. A bare "again" is no fault, since "can you
/// run it again?" is a plain ask, and "still looks" is one only when what
/// follows is.
const FAULTS: [&str; 31] = [
    "not that",
    "that's not",
    "doesn't work",
    "not working",
    "isn't working",
    "didn't work",
    "broken",
    "stuck",
    "yet again",
    "not again",
    "why did",
    "why didn't",
    "why isn't",
    "still look* like",
    "still look* off",
    "still look* wrong",
    "still look* bad",
    "still look* broken",
    "still not",
    "still nothing",
    "still none",
    "still fail*",
    "still doesn't",
    "still don't",
    "still can't",
    "still isn't",
    "still won't",
    "still broken",
    "still slow*",
    "went off the rails",
    "keeps *ing",
];

/// The words before a "slow" that make it a wait, as in "so slow" or "the
/// build is slow"; "can you slow the scroll" is a design ask.
const SLOW_AFTER: [&str; 11] = [
    "so",
    "too",
    "very",
    "is",
    "are",
    "was",
    "really",
    "still",
    "painfully",
    "it's",
    "that's",
];

/// The starts of words that are swears.
const SWEARS: [&str; 6] = ["fuck", "shit", "crap", "wtf", "ffs", "damn"];

/// The openings of a clause that plans the work ahead, as "we need to
/// make sure to cover services that do git shit" did on 3 December: a
/// "shit" in one, said as "stuff" of the work, swears at nothing done.
/// One may follow a word of `JOINS`, as "but let's stack on top" did.
const PLANS: [&[&str]; 5] = [
    &["we", "need"],
    &["we'll"],
    &["we", "will"],
    &["let's"],
    &["we", "should"],
];

/// The words opening a clause that goes on with the plan before it, when
/// "we" comes next, as "where we can formally verify shit" went on with
/// "we need to do this" on 1 December. A clause opening any other way, as
/// "you broke shit" or "and they ship crap" after "we need to ship
/// today", is no part of the plan.
const JOINS: [&str; 6] = ["where", "and", "or", "then", "which", "but"];

/// The words the work's stuff runs on into, as "verify shit as much as
/// possible", "commits and shit to happen" and "git shit in their" did.
/// A "shit" ending its clause, or running into anything else ("shit code",
/// "shit you broke"), may be said of a thing done, so it still swears.
const STUFF_ONTO: [&str; 8] = ["as", "to", "in", "for", "from", "into", "of", "with"];

/// The words the work's stuff may follow, as "verify shit", "commits and
/// shit" and "git shit" did: any other ("pushing shit", "claude's shit",
/// "writes crap") may be said of a thing done, so it still swears.
const STUFF_AFTER: [&str; 3] = ["verify", "and", "git"];

/// The doings that may read "some of our shit", as "the review bot
/// reviewed some of our shit in the thread" did on 4 December: any other
/// ("codex reverted some of our shit") may have harmed it, so it swears.
const READ_BY: [&str; 8] = [
    "reviewed", "read", "checked", "saw", "flagged", "found", "spotted", "scanned",
];

/// The words that say a thing was done badly: a sentence saying one, or
/// a word opening "you" but for "thank you", spares no swear, so "we need
/// to verify shit in it, it broke main" and "oh fuck, thanks for checking,
/// but you wiped it" still swear.
const DAMAGE: [&str; 21] = [
    "broke",
    "broken",
    "busted",
    "bad",
    "dumb",
    "stupid",
    "awful",
    "useless",
    "wrong",
    "buggy",
    "wrecked",
    "trashed",
    "deleted",
    "wiped",
    "nuked",
    "ruined",
    "destroyed",
    "killed",
    "lost",
    "screwed",
    "messed",
];

/// What "the shit out of" may sharpen a verb at, the work in hand, as
/// "validate the shit out of them" did on 3 December; out of a person
/// ("me", "us", "everyone") it swears.
const SHARPENED: [&str; 7] = ["them", "it", "this", "that", "these", "those", "everything"];

/// The words that point a "shit" at a thing at hand when said one or two
/// words before it, so "we need to fix this shit", "your broken shit" and
/// "this is crap" still swear in a clause that plans, while "verify
/// shit" and "commits and shit" name the work's stuff. A pain sent is
/// cheaper than one lost, so a doubtful word points.
const POINTING: [&str; 26] = [
    "this", "that", "these", "those", "the", "your", "you", "my", "our", "their", "his", "her",
    "its", "what", "such", "holy", "oh", "no", "is", "was", "are", "were", "it's", "that's",
    "like", "of",
];

/// The words that make a "pain in the ass" a thing that may be, said
/// right before "be a pain in the ass" after a doing of `DESIGNS` opening
/// its clause, of at most three words pointing at nothing, as "having
/// fixed targets can be a pain in the ass for many environments" weighed
/// a design on 4 December; "this is a pain in the ass", "having your
/// fixes can be a pain in the ass" or "working with claude can be a pain
/// in the ass" still hurts.
const MAY_BE: [&str; 4] = ["can", "could", "might", "may"];

/// The doings that weigh a design, as "having fixed targets" did.
const DESIGNS: [&str; 3] = ["having", "keeping", "holding"];

/// The words of thanks a swear opening a message may run into, as "oh
/// fuck, thanks for steering that message to the right place" did on 3
/// December, swearing at his own slip.
const THANKS: [&str; 2] = ["thanks", "thank"];

/// The doings thanks may be for, each done for him, as "thanks for
/// steering that message" was: thanks for any other ("thanks for
/// reverting my work") may be sarcasm, and "thanks for nothing", "thanks
/// a lot", "thanks to your rebase" and "thanks, you deleted it" spare
/// nothing either.
const THANKED_FOR: [&str; 12] = [
    "steering",
    "catching",
    "flagging",
    "spotting",
    "checking",
    "fixing",
    "noticing",
    "finding",
    "pointing",
    "sorting",
    "explaining",
    "handling",
];

/// Words a repeat may add or drop and still say the same thing, said in
/// impatience or politeness: "i asked you to", "can you please", "again",
/// "i've been waiting", "how many times". Words of `INTERJECTIONS` and of
/// two letters or fewer are left out too.
const SAID_AROUND: [&str; 39] = [
    "you",
    "the",
    "can",
    "could",
    "please",
    "just",
    "already",
    "said",
    "asked",
    "again",
    "told",
    "now",
    "still",
    "and",
    "for",
    "why",
    "did",
    "didn't",
    "not",
    "yet",
    "i've",
    "i'm",
    "been",
    "waiting",
    "times",
    "time",
    "how",
    "many",
    "hour",
    "hours",
    "minutes",
    "seriously",
    "come",
    "need",
    "asking",
    "ask",
    "third",
    "once",
    "more",
];

/// Phrases that tell an agent all is well, each matched as whole words: a
/// swear said with one is his ease, as on 24 November when he swore while
/// saying a hang "is bound to happen" and to carry on, not a hurt. One
/// asked, a swear asked, or either said beside giving up, eases nothing;
/// a fault said with ease is still heard as one.
const REASSURING: [&str; 10] = [
    "that's fine",
    "that is fine",
    "it's fine",
    "it is fine",
    "all good",
    "no worries",
    "don't worry",
    "no big deal",
    "bound to happen",
    "don't let that stop you",
];

/// Phrases that give up on the agent, which no ease beside them softens:
/// "it's fine, i'll do it myself" is no reassurance. Each is whole words,
/// so "i blame myself" gives up on nothing; "whatever" gives up only as
/// a sentence's last word, so "fine, whatever" gives up and "whatever
/// works for you" doesn't.
const GIVING_UP: [&str; 4] = ["do it myself", "do this myself", "forget it", "never mind"];

/// Words that hand the agent a choice before a closing "whatever": "use
/// whatever" leaves it to the agent rather than giving up on it. "do
/// whatever" and "try whatever" are as often resigned, so they still give
/// up, as a pain sent is cheaper than one lost.
const LEAVING_IT: [&str; 4] = ["use", "pick", "take", "choose"];

/// Whether a sentence's words give up with a closing "whatever".
fn whatever_then(words: &[&str]) -> bool {
    match words {
        [.., before, "whatever"] => !LEAVING_IT.contains(before),
        ["whatever"] => true,
        _ => false,
    }
}

/// How a clause opens that says he loves how a thing is, as "i also
/// love how the mode and the needs me shit looks way more like vim now"
/// did on 12 December: the swear there is his word for the stuff he
/// likes the look of.
const LIKING: [&[&str]; 2] = [&["i", "love", "how"], &["i", "also", "love", "how"]];

/// What the stuff he loves does, the word straight after its swear.
const LIKED_AS: [&str; 2] = ["looks", "look"];

/// What the look he loves runs on into, where its clause doesn't end
/// with it: his was "way more like vim now". A word of `PRAISE` does
/// too.
const LIKED_ONTO: [&str; 2] = ["way", "now"];

/// The marks that end a sentence, full-width question and exclamation
/// marks among them.
const ENDS: [char; 6] = ['.', '!', '?', '\u{ff1f}', ';', '\u{ff01}'];

/// The marks that exclaim.
const EXCLAIMS: [char; 2] = ['!', '\u{ff01}'];

/// The marks that ask.
const ASKS: [char; 2] = ['?', '\u{ff1f}'];

/// A message's words, lowered, as whole words with their apostrophes.
fn words_of(low: &str) -> Vec<&str> {
    low.split(|c: char| !(c.is_alphanumeric() || c == '\''))
        .filter(|w| !w.is_empty())
        .collect()
}

/// The swears that close a list as "and the rest", as in "consider the
/// tax brackets and shit": three of his asks heard as hurt were this,
/// each an ask for more, and no owner found a fault in them.
const FILLERS: [&str; 2] = ["shit", "crap"];

/// The words a clause asking for something opens with, as "consider the
/// tax brackets and shit" and "help me understand the take home" do. A
/// filler is spared only in a message that asks, by one of these or a
/// "?", since "text alignment and shit, constantly shifting around" asks
/// for nothing and is a hurt; a pain sent is cheaper than one lost.
const ASKING: [&str; 30] = [
    "consider", "add", "include", "cover", "help", "see", "show", "tell", "explain", "list",
    "update", "check", "look", "make", "give", "put", "use", "can", "could", "please", "track",
    "fix", "do", "build", "write", "find", "set", "try", "sort", "draft",
];

/// The words a filler swear follows, read back to the "and" or "or"
/// that joins it, so "and some shit" and "or other crap" are fillers too.
const FILLER_JOINS: [&str; 2] = ["and", "or"];

/// The words that may stand between a filler's join and its swear, two
/// at most, as in "and all that crap".
const FILLER_BETWEEN: [&str; 4] = ["some", "other", "all", "that"];

/// The words that may close a filler's clause after it, as in "and shit
/// like that"; each ends the clause, so "and shit like this keeps
/// breaking" still swears.
const FILLER_TAILS: [&[&str]; 5] = [
    &["like", "that"],
    &["like", "this"],
    &["too"],
    &["as", "well"],
    &["etc"],
];

/// The marks that close a clause without ending its sentence: a list runs
/// across them, bulleted or bracketed, but a filler before one ends there.
/// A dash closes one too, as does a hyphen with a space on each side.
const CLAUSE_ENDS: [char; 7] = [',', '\n', ':', '(', ')', '\u{2013}', '\u{2014}'];

/// The marks a line of a list may open with, so its first word goes on
/// with the list rather than opening a sentence.
const BULLETS: [char; 4] = ['-', '*', '+', '\u{2022}'];

/// Words shortened with a stop that ends no sentence.
const SHORTENED: [&str; 4] = ["etc", "e.g", "i.e", "vs"];

/// The words a filler may run on into, as "the costs and crap to the
/// page" does; any other word after it makes the swear a subject, as in
/// "the build failed and shit hit the fan". "on" isn't one, since "and
/// shit on everything i did" swears, and a pain sent is cheaper than one
/// lost.
const FILLER_ONTO: [&str; 7] = ["to", "in", "for", "from", "into", "of", "with"];

/// Words that list nothing, so "oh and shit, it wiped my branch" has no
/// list before its join.
const INTERJECTIONS: [&str; 24] = [
    "oh", "ah", "ugh", "well", "so", "yeah", "man", "god", "jeez", "ok", "okay", "hey", "hmm",
    "wow", "dude", "right", "wait", "huh", "oops", "uh", "um", "lol", "no", "yes",
];

/// A sentence of lowered text: its words, and for each word whether its
/// clause ends after it, whether it opens a line that opens a sentence,
/// whether the sentence exclaims it (its clause the last, before a run
/// of marks holding a "!"), and whether it's said in a sentence that
/// asks. Every reading of a message goes through one split into these,
/// so no two of them disagree on where a sentence ends or what it asks.
struct Sentence<'a> {
    words: Vec<&'a str>,
    closes: Vec<bool>,
    opens: Vec<bool>,
    /// For each word, whether a word that lists something stands before
    /// it since the line its sentence last opened, read once for every
    /// word rather than back from each swear.
    listed: Vec<bool>,
    exclaimed: Vec<bool>,
    asked: Vec<bool>,
    /// For each word, whether its clause warns of what might come.
    warned: Vec<bool>,
    /// For each word, whether its clause plans the work ahead: it opens
    /// with a plan (`plans_ahead`), or goes on with one (`goes_on`).
    planned: Vec<bool>,
    /// For each word, whether it is the stuff he says he loves the look
    /// of (`liked`), read once for the sentence rather than back from
    /// each swear.
    liked: Vec<bool>,
    /// Whether the sentence says a thing was done badly or says "you"
    /// (see `DAMAGE`), read once for the sentence rather than from each
    /// swear.
    blamed: bool,
}

/// The word that opens a warning of what might come: "make sure it is
/// accurate, if you fuck up my wife i will fuck you up" was said before
/// the work, of nothing that had happened, and its owner found no hurt in
/// it on 26 November.
const WARNS: &str = "if";

/// The words that say a warned thing has happened already, so "if you
/// fuck this up again" still hurts.
const ALREADY: [&str; 4] = ["again", "still", "another", "keep*"];

/// Whether a clause's words warn of what might come rather than swear at
/// what came.
fn warns(words: &[&str]) -> bool {
    words.first() == Some(&WARNS) && !ALREADY.iter().any(|already| said(words, already))
}

/// Whether the swear at `at` in a sentence closes a list rather than
/// swearing at it: a filler after a join that follows something listed
/// in the same sentence, ending its clause or running on into a place,
/// so "tax brackets, rates and shit" closes a list and "and shit, it
/// wiped my branch" swears.
fn filler(sentence: &Sentence, at: usize) -> bool {
    let words = &sentence.words;
    if !FILLERS.contains(&words[at]) {
        return false;
    }
    let between = words[..at]
        .iter()
        .rev()
        .take(2)
        .take_while(|w| FILLER_BETWEEN.contains(w))
        .count();
    let join = at.checked_sub(between + 1);
    let listed = join.is_some_and(|j| FILLER_JOINS.contains(&words[j]) && sentence.listed[j]);
    let tail = FILLER_TAILS.iter().any(|tail| {
        words.get(at + 1..=at + tail.len()) == Some(tail) && sentence.closes[at + tail.len()]
    });
    let ends =
        sentence.closes[at] || tail || words.get(at + 1).is_some_and(|n| FILLER_ONTO.contains(n));
    listed && ends
}

/// Whether the text before a stop ends in a word shortened, read back
/// over at most one letter more than the longest such word, so a long
/// run with no space in it is read in a bounded time.
fn shortened(before: &str) -> bool {
    let longest = SHORTENED.iter().map(|s| s.len()).max().unwrap_or(0);
    let mut word: Vec<char> = before
        .chars()
        .rev()
        .take_while(|c| c.is_alphanumeric() || *c == '.')
        .take(longest + 1)
        .collect();
    word.reverse();
    let word: String = word.into_iter().collect();
    SHORTENED.contains(&word.as_str())
}

/// The pieces of lowered text, each ending after a run of the marks that
/// end a sentence, spaces between them taken in, so "?!" and "? !" end
/// one sentence, not two. When `joined`, a stop that runs on into a
/// letter ("e.g", "core.nix"), one of several ("..."), or one after a
/// word shortened ("etc.") ends none, as a list runs across them; ease
/// and giving up are read without that join, since "shit, it's fine...
/// can you check the logs?" eases before it asks.
fn pieces(low: &str, joined: bool) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut run = None;
    for (at, c) in low.char_indices() {
        if !ENDS.contains(&c) {
            if !(c == ' ' && run.is_some()) {
                run = None;
            }
            continue;
        }
        let from = *run.get_or_insert(at);
        let end = at + c.len_utf8();
        let rest = &low[end..];
        if rest
            .trim_start_matches(' ')
            .starts_with(|n| ENDS.contains(&n))
        {
            continue;
        }
        let marks = low[from..end].replace(' ', "");
        let stops_only = marks.chars().all(|m| m == '.');
        let runs_on = rest.starts_with(char::is_alphanumeric);
        if joined && stops_only && (marks.len() > 1 || runs_on || shortened(&low[..from])) {
            run = None;
            continue;
        }
        out.push(&low[start..end]);
        start = end;
        run = None;
    }
    if start < low.len() {
        out.push(&low[start..]);
    }
    out
}

/// Whether a piece ends in a run of marks holding one of `these`.
fn ends_in(piece: &str, these: &[char]) -> bool {
    piece
        .trim_end()
        .chars()
        .rev()
        .take_while(|c| ENDS.contains(c) || *c == ' ')
        .any(|c| these.contains(&c))
}

/// A piece's clauses, each with whether the line after it opens a
/// sentence: it ends a line, and the next line opens with no bullet. A
/// stop a sentence runs across ("...", "etc.") closes the clause before
/// it, unless it runs on into a letter, as "core.nix" does, so "the
/// brackets and shit... see the page" ends its filler there.
fn clauses(piece: &str) -> Vec<(&str, bool)> {
    let bytes = piece.as_bytes();
    let mut out = Vec::new();
    let mut start = 0;
    for (at, c) in piece.char_indices() {
        let spaced =
            c == '-' && at > 0 && bytes[at - 1] == b' ' && bytes.get(at + 1) == Some(&b' ');
        let end = at + c.len_utf8();
        let stop = c == '.' && !piece[end..].starts_with(char::is_alphanumeric);
        if !(CLAUSE_ENDS.contains(&c) || spaced || stop) {
            continue;
        }
        let bulleted = piece[end..]
            .trim_start_matches([' ', '\t'])
            .starts_with(BULLETS);
        out.push((&piece[start..end], c == '\n' && !bulleted));
        start = end;
    }
    out.push((&piece[start..], false));
    out
}

/// A piece read as a sentence. Its words are asked by the sentence they
/// stand in when split at every run of ending marks, so "shit, it's
/// fine... can you check the logs?" asks only after its stops.
fn sentence(piece: &str) -> Sentence<'_> {
    let mut said = Sentence {
        words: Vec::new(),
        closes: Vec::new(),
        opens: Vec::new(),
        listed: Vec::new(),
        exclaimed: Vec::new(),
        asked: Vec::new(),
        warned: Vec::new(),
        planned: Vec::new(),
        liked: Vec::new(),
        blamed: false,
    };
    let mut clause_of = Vec::new();
    let mut opening = false;
    let mut plans = false;
    for (n, (clause, opens_next)) in clauses(piece).into_iter().enumerate() {
        let each = words_of(clause);
        let count = each.len();
        said.closes.extend((0..count).map(|k| k + 1 == count));
        said.opens.extend((0..count).map(|k| k == 0 && opening));
        clause_of.extend(std::iter::repeat_n(n, count));
        said.warned.extend(std::iter::repeat_n(warns(&each), count));
        let here = plans_ahead(&each) || (plans && goes_on(&each));
        plans = here || (plans && carries_on(&each));
        said.planned.extend(std::iter::repeat_n(here, count));
        said.words.extend(each);
        if clause.ends_with('\n') {
            opening = opens_next;
        } else if count > 0 {
            opening = false;
        }
    }
    let mut lists = false;
    for (word, opens) in said.words.iter().zip(&said.opens) {
        lists &= !opens;
        said.listed.push(lists);
        lists |= !INTERJECTIONS.contains(word);
    }
    for part in pieces(piece, false) {
        let asks = ends_in(part, &ASKS);
        said.asked
            .extend(std::iter::repeat_n(asks, words_of(part).len()));
    }
    said.blamed = said.words.iter().enumerate().any(|(k, w)| {
        DAMAGE.contains(w) || (w.starts_with("you") && (k == 0 || said.words[k - 1] != "thank"))
    });
    let exclaims = ends_in(piece, &EXCLAIMS);
    let last = clause_of.last().copied();
    said.exclaimed = clause_of
        .iter()
        .map(|&n| exclaims && Some(n) == last)
        .collect();
    said.liked = liked(&said);
    said
}

/// For each word of a sentence, whether it is the stuff he says he loves
/// the look of, every word of the shape allowed rather than any denied.
/// The sentence says "how" once and "but" never. A liking (`LIKING`)
/// ends at that "how" and opens its clause, after interjections alone.
/// The first "shit" or "crap" after it stands in the same clause, with
/// no word of `POINTING` one or two words before it, and runs straight
/// on, in that clause still, into a word of `LIKED_AS`. The look ends
/// its clause there, or runs on into a word of `LIKED_ONTO` or of
/// `PRAISE`.
fn liked(said: &Sentence) -> Vec<bool> {
    let words = &said.words;
    let mut loved = vec![false; words.len()];
    let mut hows = words.iter().enumerate().filter(|(_, w)| **w == "how");
    let (Some((how, _)), None) = (hows.next(), hows.next()) else {
        return loved;
    };
    let opening = LIKING.iter().find_map(|liking| {
        let from = (how + 1).checked_sub(liking.len())?;
        (words[from..=how] == **liking).then_some(from)
    });
    let Some(mut from) = opening.filter(|_| !words.contains(&"but")) else {
        return loved;
    };
    while from > 0 && !said.closes[from - 1] && INTERJECTIONS.contains(&words[from - 1]) {
        from -= 1;
    }
    if from > 0 && !said.closes[from - 1] {
        return loved;
    }
    let stuff = (how + 1..words.len())
        .take_while(|&at| !said.closes[at])
        .find(|&at| FILLERS.contains(&words[at]));
    if let Some(at) = stuff {
        let onto = |next: &&str| LIKED_ONTO.contains(next) || PRAISE.contains(next);
        loved[at] = !words[at.saturating_sub(2)..at]
            .iter()
            .any(|before| POINTING.contains(before))
            && LIKED_AS.contains(&words[at + 1])
            && (said.closes[at + 1] || words.get(at + 2).is_some_and(onto));
    }
    loved
}

/// The sentences of lowered text, split after stops; no mark of
/// `CLAUSE_ENDS` ends one, since a list runs across them, but each closes
/// the clause before it.
fn sentences(low: &str) -> Vec<Sentence<'_>> {
    pieces(low, true).into_iter().map(sentence).collect()
}

/// Whether a message asks for something: a sentence of it asks, or a
/// clause of it opens with a word of `ASKING`.
fn asking(said: &[Sentence]) -> bool {
    said.iter().any(|sentence| {
        sentence.asked.contains(&true)
            || sentence
                .words
                .iter()
                .enumerate()
                .any(|(at, w)| (at == 0 || sentence.closes[at - 1]) && ASKING.contains(w))
    })
}

/// Whether a clause's words open with a plan (`PLANS`), alone or after a
/// word of `JOINS`.
fn plans_ahead(words: &[&str]) -> bool {
    let rest = match words.first() {
        Some(first) if JOINS.contains(first) => &words[1..],
        _ => words,
    };
    PLANS.iter().any(|plan| rest.starts_with(plan))
}

/// Whether a clause's words go on with the plan before them: it opens with
/// a word of `JOINS` and then "we", so "where we can verify" goes on and
/// "and you broke", "but codex wrote" and "and shit" don't.
fn goes_on(words: &[&str]) -> bool {
    words.first().is_some_and(|first| JOINS.contains(first)) && words.get(1) == Some(&"we")
}

/// Whether a clause carries the plan before it on to the next, though it
/// plans nothing itself: it opens with a word of `JOINS` whose next word
/// points at nothing, as "where security is insanely good" carried "we
/// need to do this" on to "where we can formally verify shit" on 1
/// December, while "and you broke" or "and they ship" ends the plan.
fn carries_on(words: &[&str]) -> bool {
    words.first().is_some_and(|first| JOINS.contains(first))
        && words
            .get(1)
            .is_none_or(|next| !POINTING.contains(next) && !["it", "they"].contains(next))
}

/// Whether the swear at `at` names no fault of anything done, read from
/// what he said on 1, 3 and 4 December, each closed as no hurt by its
/// owner. Each spare is the shape of his own words, with every word of it
/// allowed rather than any word denied, and none spares in a sentence
/// that blames (`DAMAGE`). In a clause that plans, "the shit out of"
/// sharpens a verb at the work ("validate the shit out of them"), and a
/// "shit" or "crap" after a word of `STUFF_AFTER`, running on into a word
/// of `STUFF_ONTO`, with no word of `POINTING` two words before, is the
/// work's stuff ("formally verify shit as", "commits and shit to", "git
/// shit in"). "Some of our shit in" after a word of `READ_BY` is our own
/// work read ("the review bot reviewed some of our shit in"). A "pain in
/// the ass" a design may be (`DESIGNS`) weighs it. A swear opening the
/// message, after interjections alone, and running into thanks for a
/// doing of `THANKED_FOR` swears at his own slip. A "shit" or "crap" he
/// says he loves the look of (`liked`) is the stuff he likes. Each is
/// narrow, as a pain sent is cheaper than one lost.
fn at_nothing(sentence: &Sentence, at: usize, opens: bool) -> bool {
    let words = &sentence.words;
    let w = words[at];
    let before = at.checked_sub(1).map(|k| words[k]);
    let planned = sentence.planned[at];
    let onto = !sentence.closes[at] && words.get(at + 1).is_some_and(|n| STUFF_ONTO.contains(n));
    let sharpening = planned
        && w.starts_with("shit")
        && before == Some("the")
        && words.get(at + 1..at + 3) == Some(&["out", "of"][..])
        && words.get(at + 3).is_some_and(|o| SHARPENED.contains(o));
    let stuff = planned
        && FILLERS.contains(&w)
        && onto
        && before.is_some_and(|b| STUFF_AFTER.contains(&b))
        && !words[at.saturating_sub(2)..at]
            .iter()
            .any(|b| POINTING.contains(b));
    let owned = FILLERS.contains(&w)
        && onto
        && at >= 4
        && words[at - 3..at] == ["some", "of", "our"]
        && READ_BY.contains(&words[at - 4]);
    let may_be = w == "ass"
        && at >= 7
        && words[at - 5..at] == ["be", "a", "pain", "in", "the"]
        && MAY_BE.contains(&words[at - 6])
        && (at.saturating_sub(9)..at - 6).any(|k| {
            DESIGNS.contains(&words[k])
                && (k == 0 || sentence.closes[k - 1])
                && !sentence.closes[k..at].contains(&true)
                && !words[k..at - 6].iter().any(|d| POINTING.contains(d))
        });
    let thanked = opens && words.get(at + 1).is_some_and(|n| THANKS.contains(n)) && {
        let skip = if words.get(at + 1..at + 3) == Some(&["thank", "you"][..]) {
            3
        } else {
            2
        };
        words.get(at + skip) == Some(&"for")
            && words
                .get(at + skip + 1)
                .is_some_and(|d| THANKED_FOR.contains(d))
    };
    let liked = sentence.liked[at];
    !sentence.blamed && (sharpening || stuff || owned || may_be || thanked || liked)
}

/// Each swear a message says at what it's about, as whether it's said in
/// a sentence that asks: a swear not in a clause warning of what might
/// come, not one naming no fault (`at_nothing`), not before praise, the
/// next sentence's first word for one ending its own, nor one closing a list
/// in a message that asks for something unless it's exclaimed in its own
/// clause, since "it broke and shit!" is said in anger and "add the costs
/// and shit, thanks!" isn't.
fn swearing(said: &[Sentence]) -> Vec<bool> {
    let asks = asking(said);
    let mut asked = Vec::new();
    for (n, sentence) in said.iter().enumerate() {
        let words = &sentence.words;
        let mut opening = n == 0;
        for (at, w) in words.iter().enumerate() {
            let next = words
                .get(at + 1)
                .or_else(|| said[n + 1..].iter().find_map(|later| later.words.first()));
            let opens = opening;
            opening &= INTERJECTIONS.contains(w);
            if (SWEARS.iter().any(|s| w.starts_with(s)) || *w == "ass")
                && !sentence.warned[at]
                && !at_nothing(sentence, at, opens)
                && !next.is_some_and(|next| PRAISE.contains(next))
                && (sentence.exclaimed[at] || !asks || !filler(sentence, at))
            {
                asked.push(sentence.asked[at]);
            }
        }
    }
    asked
}

/// Whether a message swears at what it's about: a swear outside a clause
/// warning of what might come, in a message
/// that doesn't put the agent at ease by a sentence not asked, nor asks
/// with a swear, nor gives up on the agent. Each is read from the one
/// split of its sentences, so an asked swear is judged with the praise
/// after it as every swear is.
fn swears(low: &str) -> bool {
    let swearing = swearing(&sentences(low));
    if swearing.is_empty() {
        return false;
    }
    let told: Vec<(bool, Vec<&str>)> = pieces(low, false)
        .into_iter()
        .map(|part| (ends_in(part, &ASKS), words_of(part)))
        .collect();
    let eased = told
        .iter()
        .any(|(asks, words)| !asks && REASSURING.iter().any(|ease| said(words, ease)));
    let asked_swearing = swearing.contains(&true);
    let each = words_of(low);
    let gave_up = GIVING_UP.iter().any(|up| said(&each, up))
        || told.iter().any(|(_, words)| whatever_then(words));
    !eased || asked_swearing || gave_up
}

/// How soon a message alike to an earlier one is that one said again.
pub const AGAIN_MS: i64 = 30 * 60_000;

/// A message shorter than this is too short to be heard as said again.
const AGAIN_LEAST: usize = 20;

/// How much of a message's own words an earlier one must hold for it to
/// be that one said again. Letter pairs alone call any two long messages
/// alike: on 4 December his 00:32 rulings on a page were heard as his
/// 00:24 questions on it said again, as on 3 December a deploy question
/// asked again with a new ask, for every change since the last deploy,
/// was heard as a hurt. A repeat said in impatience ("i asked you to
/// deploy it"), with an ending changed or a late typo, holds all its own.
const AGAIN_HELD: f64 = 0.7;

/// How many letters of a word must match an earlier word's for it to be
/// held, so "deploying" holds "deploy" and "stagign" holds "staging".
const HELD_STEM: usize = 4;

/// The share of `said`'s distinct words that `earlier` holds too, each
/// held when an earlier word opens with its first `HELD_STEM` letters or
/// it opens with the earlier word's, so "fix" holds "fixing" and
/// "fixing" holds "fix", leaving out words of `SAID_AROUND`, of
/// `INTERJECTIONS` and of two letters or fewer. A word holding a digit is
/// kept however short and held only whole, and one `earlier` lacks holds
/// nothing at all, since "merge pr 12" after "merge pr 11" is another ask.
/// A message of none of its own words holds all of them, so "can you
/// please just do it already" said twice is a repeat.
fn held_in(earlier: &str, said: &str) -> f64 {
    let numbered = |w: &str| w.chars().any(|c| c.is_ascii_digit());
    let words = |text: &str| -> std::collections::BTreeSet<String> {
        let low = text.to_lowercase().replace('\u{2019}', "'");
        words_of(&low)
            .into_iter()
            .filter(|w| {
                numbered(w)
                    || (w.chars().count() > 2
                        && !SAID_AROUND.contains(w)
                        && !INTERJECTIONS.contains(w))
            })
            .map(str::to_owned)
            .collect()
    };
    let stem = |w: &str| w.chars().take(HELD_STEM).collect::<String>();
    let before = words(earlier);
    let now = words(said);
    if now.iter().any(|w| numbered(w) && !before.contains(w)) {
        return 0.0;
    }
    let then: std::collections::BTreeSet<String> = before.iter().map(|w| stem(w)).collect();
    if now.is_empty() {
        return 1.0;
    }
    let shortest = |w: &str| w.chars().take(3).collect::<String>();
    let held = now
        .iter()
        .filter(|w| {
            let s = stem(w);
            then.range(s.clone()..)
                .next()
                .is_some_and(|t| t.starts_with(&s))
                || then.contains(&shortest(w))
        })
        .count();
    f64::from(u32::try_from(held).unwrap_or(u32::MAX))
        / f64::from(u32::try_from(now.len()).unwrap_or(u32::MAX))
}

/// Whether `fault` is said among a message's words, as whole words, so
/// "against" holds no "again". A word of it ending in `*` takes any
/// ending, and one starting with `*` any start, so "keeps *ing" hears
/// "keeps closing" but not "keeps its place".
fn said(each: &[&str], fault: &str) -> bool {
    let words: Vec<&str> = fault.split(' ').collect();
    each.windows(words.len()).any(|run| {
        run.iter().zip(&words).all(|(w, f)| {
            if let Some(stem) = f.strip_suffix('*') {
                w.starts_with(stem)
            } else if let Some(ending) = f.strip_prefix('*') {
                w.len() > ending.len() && w.ends_with(ending)
            } else {
                w == f
            }
        })
    })
}

/// The ways a message says something hurt, each a word for the finding,
/// or none.
pub fn kinds(words: &str, at: i64, earlier: &[(i64, String)]) -> Vec<&'static str> {
    let low = words.to_lowercase().replace('\u{2019}', "'");
    let each = words_of(&low);
    let mut kinds = Vec::new();
    // A "no" or "wrong" set off by a comma or stop turns down what came
    // before; "no stone unturned" or "nope, i think we just do it" don't.
    let opening_no = ["no,", "no.", "no!", "wrong,", "wrong.", "wrong!"]
        .iter()
        .any(|opening| low.trim_start().starts_with(opening));
    let spaced = format!(" {} ", each.join(" "));
    if opening_no || FAULTS.iter().any(|fault| said(&each, fault)) {
        kinds.push("corrected");
    }
    if swears(&low) {
        kinds.push("swore");
    }
    if asking_status(words) {
        kinds.push("asked how it stands");
    }
    if nudging(words) {
        kinds.push("nudged");
    }
    // A "wait" or "stop" holds him up set off as the opening "no" is, or
    // said alone; "wait for the build" is an instruction.
    let opening_hold = ["wait", "stop"].iter().any(|word| {
        let start = low.trim_start();
        start.trim_end_matches(['.', '!', ' ']) == *word
            || [",", ".", "!"]
                .iter()
                .any(|mark| start.starts_with(&format!("{word}{mark}")))
    });
    if opening_hold
        || ["hold up", "hold on"]
            .iter()
            .any(|opening| low.trim_start().starts_with(opening))
    {
        kinds.push("held up");
    }
    if words.len() >= AGAIN_LEAST
        && earlier.iter().any(|(then, said)| {
            at - then < AGAIN_MS && alike(said, words) > ALIKE && held_in(said, words) >= AGAIN_HELD
        })
    {
        kinds.push("said again");
    }
    // Waits are words too, so "changing" holds no "hanging". A "slow"
    // after a word that says how it is, or "slowly", is a wait; "make it
    // slower" or "slow the scroll down" is a design ask.
    if each.iter().enumerate().any(|(at, w)| {
        (*w == "slow" && at > 0 && SLOW_AFTER.contains(&each[at - 1]))
            || ["slowly", "forever", "hanging", "frozen", "hung"].contains(w)
    }) || [" so long ", " still waiting "]
        .iter()
        .any(|phrase| spaced.contains(phrase))
    {
        kinds.push("waited");
    }
    kinds
}

#[cfg(test)]
mod tests {
    use super::*;

    const AT: i64 = 1_800_000_000_000;

    #[test]
    fn a_correction_a_swear_and_a_status_ask_each_hurt() {
        assert_eq!(kinds("no, the other window", AT, &[]), vec!["corrected"]);
        assert_eq!(
            kinds("no stone unturned, find it", AT, &[]),
            Vec::<&str>::new()
        );
        assert_eq!(
            kinds("nope, i think we just do it", AT, &[]),
            Vec::<&str>::new()
        );
        assert_eq!(kinds("this fucking thing", AT, &[]), vec!["swore"]);
        assert_eq!(
            kinds("quest backup failed yet again.", AT, &[]),
            vec!["corrected"]
        );
        assert_eq!(kinds("it broke yet again", AT, &[]), vec!["corrected"]);
        for ask in [
            "run the tests again",
            "can you run the tests again?",
            "do it again!",
            "make the fade slower",
            "slow the scroll down",
            "can you slow the scroll down",
            "wait for the build to finish, then merge",
            "stop the old timer first",
            "make sure the drawer keeps its place",
        ] {
            assert_eq!(kinds(ask, AT, &[]), Vec::<&str>::new(), "{ask}");
        }
        assert_eq!(
            kinds("why does it still look like ass?", AT, &[]),
            vec!["corrected", "swore"]
        );
        assert_eq!(
            kinds("status update?", AT, &[]),
            vec!["asked how it stands"]
        );
        assert_eq!(
            kinds("where are we at?", AT, &[]),
            vec!["asked how it stands"]
        );
        assert_eq!(kinds("continue", AT, &[]), vec!["nudged"]);
    }

    #[test]
    fn holding_up_and_waiting_hurt() {
        assert_eq!(
            kinds("hold up, that's not it", AT, &[]),
            vec!["corrected", "held up"]
        );
        assert_eq!(kinds("wait. what are you doing", AT, &[]), vec!["held up"]);
        assert_eq!(kinds("stop!", AT, &[]), vec!["held up"]);
        assert_eq!(kinds("wait", AT, &[]), vec!["held up"]);
        assert_eq!(kinds("the build is slow", AT, &[]), vec!["waited"]);
        assert_eq!(
            kinds("why is the launcher so slow", AT, &[]),
            vec!["waited"]
        );
        assert_eq!(kinds("it takes forever to open", AT, &[]), vec!["waited"]);
    }

    #[test]
    fn a_thing_said_again_soon_hurts_and_said_again_later_does_not() {
        let earlier = vec![(AT - 60_000, "open the notices from the bar".to_string())];
        assert_eq!(
            kinds("open the notices from the bar!", AT, &earlier),
            vec!["said again"]
        );
        assert!(
            kinds("open the notices from the bar!", AT + AGAIN_MS, &earlier).is_empty(),
            "half an hour on, it is a new ask"
        );
        let short = vec![(AT - 60_000, "yes".to_string())];
        assert!(
            kinds("yes", AT, &short).is_empty(),
            "a yes twice is no pain"
        );
    }

    #[test]
    fn praise_and_plain_asks_hurt_nothing() {
        let none: Vec<&str> = Vec::new();
        assert_eq!(kinds("I love this page!", AT, &[]), none);
        assert_eq!(kinds("make it look fucking awesome", AT, &[]), none);
        assert_eq!(
            kinds("holy shit! amazing work", AT, &[]),
            none,
            "a swear before praise across a stop"
        );
        assert_eq!(
            kinds(
                "shit, that hang is bound to happen. that is fine, don't let that stop you",
                AT,
                &[]
            ),
            none,
            "a swear said to put him at ease"
        );
        assert_eq!(
            kinds("it's fine but this fucking bar is broken", AT, &[]),
            vec!["corrected"],
            "ease spares the swear, not the fault said with it"
        );
        assert_eq!(kinds("now do the backlight", AT, &[]), none);
        for filler in [
            "consider canadian tax brackets and shit. help me understand the take home",
            "track the work, sizes or some shit, so people can use it",
            "add the costs and crap to the page",
        ] {
            assert_eq!(
                kinds(filler, AT, &[]),
                none,
                "a swear closing a list: {filler}"
            );
        }
        // Said with an ask, so the filler is spared; asking nothing, it is
        // a hurt like his own "text alignment and shit".
        assert_eq!(
            kinds("see the bar and shit, all broken", AT, &[]),
            vec!["corrected"],
            "a filler spares the swear, not the fault said with it"
        );
        assert_eq!(
            kinds("the bar and shit, all broken", AT, &[]),
            vec!["corrected", "swore"],
            "a filler in a fault that asks nothing went unheard"
        );
        assert_eq!(
            kinds("the page and fucking bar", AT, &[]),
            vec!["swore"],
            "a swear not of the fillers' words was taken for one"
        );
        assert_eq!(
            kinds("the page and shit bar", AT, &[]),
            vec!["swore"],
            "only a list's closing noun is a filler"
        );
        assert_eq!(kinds("waiting room design looks good", AT, &[]), none);
        assert!(
            kinds(
                "don't worry about breaking sandboxes, this is still beta",
                AT,
                &[]
            )
            .is_empty(),
            "still alone says nothing went wrong"
        );
        assert_eq!(
            kinds("I want it shorter, but still stated well", AT, &[]),
            none
        );
        assert_eq!(
            kinds("lean it against the wall", AT, &[]),
            none,
            "a fault is a word"
        );
        assert_eq!(kinds("keep the keepsake", AT, &[]), none, "keeps is a word");
        assert_eq!(kinds("it still looks great", AT, &[]), none, "still praise");
        assert_eq!(
            kinds("why do we use toml here?", AT, &[]),
            none,
            "a plain why"
        );
        assert_eq!(
            kinds("we are changing the theme", AT, &[]),
            none,
            "a wait is a word"
        );
        assert_eq!(kinds("make it snowy", AT, &[]), none);
    }

    #[test]
    fn a_wait_or_a_fault_said_still_hurts() {
        assert_eq!(kinds("it opens slowly", AT, &[]), vec!["waited"]);
        for waited in [
            "the tab is hanging",
            "the window hung",
            "the bar is frozen",
            "it took so long",
            "i'm still waiting",
        ] {
            assert_eq!(kinds(waited, AT, &[]), vec!["waited"], "{waited}");
        }
        for failed in [
            "the build is still failing",
            "it still looks off",
            "it still isn't showing",
            "i still can't see it",
            "still nothing",
            "it still won't open",
            "it keeps closing",
        ] {
            assert_eq!(kinds(failed, AT, &[]), vec!["corrected"], "{failed}");
        }
    }

    #[test]
    fn a_filler_closes_only_a_list_said_before_it_and_never_an_exclaimed_one() {
        let none: Vec<&str> = Vec::new();
        for filler in [
            "add the costs and other crap",
            "add the costs or crap",
            "consider the brackets, deductions, and shit",
            "consider:\n- brackets\n- deductions\n- and shit",
            "great! add the costs and shit",
            "great\u{ff01} add the costs and shit",
            // A line end, a colon or a bracket closes the filler's clause.
            "consider:\n- tax brackets and shit\n- take home pay",
            "consider the tax brackets and shit\nhelp me understand the take home",
            "the costs (brackets and shit) see them",
            "the brackets and shit (see the page)",
            "the brackets and shit: see the page",
            // A dash, or a hyphen set off by spaces, closes it too.
            "the brackets and shit \u{2014} see the page",
            "the brackets and shit \u{2013} see the page",
            "the brackets and shit - see the page",
            // An asked filler is a filler.
            "can you add the costs and shit?",
            // A "!" after a later clause doesn't exclaim the filler's.
            "add the costs and shit, thanks!",
            "consider:\n- brackets and shit\n- take home, thanks!",
            "add the costs and shit to the page, it'll look great!",
            // A tail closing the clause, or two words between.
            "add the costs and shit like that",
            "add brackets and shit too",
            "add the brackets and crap as well",
            "add the deductions and all that crap",
            // A stop that ends no sentence.
            "see the brackets, rates... and shit",
            "see the brackets, rates. . . and shit",
            "consider tax brackets, deductions, etc. and shit",
            "consider tax brackets (etc.) and shit",
            "consider tax brackets, rates/etc. and shit",
            "update core.nix and shit",
        ] {
            assert_eq!(
                kinds(filler, AT, &[]),
                none,
                "a list's filler swore: {filler}"
            );
        }
        // Each tail as he'd say it, so one dropped from its list is caught.
        for tail in ["like that", "like this", "too", "as well", "etc"] {
            let filler = format!("add the costs and shit {tail}");
            assert_eq!(
                kinds(&filler, AT, &[]),
                none,
                "a filler's tail swore: {filler}"
            );
        }
        // Each hurt below is said after an ask, so it is the filler's own
        // rules that hear it, not the ask's.
        for hurt in [
            "And shit, it wiped my branch",
            "and shit",
            "the costs some shit",
            "the costs.\nand shit",
            "it wiped my branch and shit!",
            "add the costs and shit, this fucking page",
            "oh and shit, it wiped my branch",
            "the build failed and shit hit the fan",
            "it wiped my branch and shit?!",
            "it wiped my branch and shit\u{ff01}",
            "it wiped my branch and shit? !",
            "it wiped my notes and wtf",
            "the costs and shit like this hit the page",
            "add the costs and damn",
            "the costs and shit on everything i did",
            // A join opening a line that opens no list opens a sentence.
            "pushed the fix\nAnd shit, it wiped my branch",
            "i rebased it\nand shit, it's gone",
            "i rebased it\n\noh and shit, it's gone",
        ] {
            let hurt = format!("consider this. {hurt}");
            assert!(
                kinds(&hurt, AT, &[]).contains(&"swore"),
                "heard as a list's filler, though it has no list before its join, no join, \
                 is exclaimed in its own clause, is no filler's word, or stands beside one: \
                 {hurt}"
            );
        }
        // Each word as he'd say it, so one dropped from its list is caught.
        for onto in ["to", "in", "for", "from", "into", "of", "with"] {
            let filler = format!("add the costs and crap {onto} the page");
            assert_eq!(
                kinds(&filler, AT, &[]),
                none,
                "a filler run on swore: {filler}"
            );
        }
    }

    #[test]
    fn a_word_that_lists_nothing_opens_no_list() {
        for word in [
            "oh", "ah", "ugh", "well", "so", "yeah", "man", "god", "jeez", "ok", "okay", "hey",
            "hmm", "wow", "dude", "right", "wait", "huh", "oops", "uh", "um", "lol", "no", "yes",
        ] {
            let hurt = format!("consider this. {word} and shit, it wiped my branch");
            assert!(
                kinds(&hurt, AT, &[]).contains(&"swore"),
                "a word that lists nothing was taken for a list: {hurt}"
            );
        }
    }

    #[test]
    fn a_filler_is_spared_only_in_a_message_that_asks() {
        let none: Vec<&str> = Vec::new();
        // A filler in a message asking for nothing is a hurt, his own
        // words of 25 October among them, with a comma or without.
        for hurt in [
            "text alignment and shit constantly shifting around",
            "text alignment and shit, constantly shifting around",
            "i lost my notes and shit in the rebase",
            "it wiped my branch and shit",
            "i merged it and shit, it wiped my branch",
            "the brackets and shit",
        ] {
            assert!(
                kinds(hurt, AT, &[]).contains(&"swore"),
                "a filler in a message asking for nothing went unheard: {hurt}"
            );
        }
        // Each word as he'd say it, so one dropped from its list is caught.
        for word in [
            "consider", "add", "include", "cover", "help", "see", "show", "tell", "explain",
            "list", "update", "check", "look", "make", "give", "put", "use", "can", "could",
            "please", "track", "fix", "do", "build", "write", "find", "set", "try", "sort",
            "draft",
        ] {
            let filler = format!("the brackets and shit\n{word} them");
            assert_eq!(
                kinds(&filler, AT, &[]),
                none,
                "a filler in a message asking by its word swore: {filler}"
            );
        }
        // A hurt opening on a word that asks nothing stays one, so "keep"
        // is no ask: he says it of a fault that won't stop.
        assert!(
            kinds("keep losing my notes and shit", AT, &[]).contains(&"swore"),
            "a hurt opening on keep was taken for an ask"
        );
    }

    #[test]
    fn a_long_run_of_stops_with_no_space_is_read_in_bounded_time() {
        // Each stop here is read back to its word; read back to the last
        // space, as before, the run took time growing with its square.
        let run = "a.,".repeat(40_000);
        let started = std::time::Instant::now();
        assert!(
            kinds(&run, AT, &[]).is_empty(),
            "a run of stops and commas was heard as a pain"
        );
        assert!(
            started.elapsed() < std::time::Duration::from_secs(5),
            "a run of 120,000 marks took {:?} to read",
            started.elapsed()
        );
    }

    #[test]
    fn a_stop_a_sentence_runs_across_closes_a_filler_s_clause() {
        let none: Vec<&str> = Vec::new();
        for filler in [
            "consider tax brackets and shit... help me understand the take home",
            "consider tax brackets and shit. . . help me understand the take home",
            "add the costs and shit etc. see the page",
        ] {
            assert_eq!(
                kinds(filler, AT, &[]),
                none,
                "a filler before a run of stops swore: {filler}"
            );
        }
        assert!(
            kinds("add the costs... and shit!", AT, &[]).contains(&"swore"),
            "a filler exclaimed in its own clause after a run of stops went unheard"
        );
    }

    #[test]
    fn a_long_message_of_swears_is_read_in_bounded_time() {
        // Each swear read back to its sentence's opening, as before, took
        // time growing with the square of a long pasted message.
        for long in [
            "yes ".repeat(15_000) + &"and shit ".repeat(7_000),
            "damn, ".repeat(20_000),
            "the costs and shit ".repeat(8_000),
        ] {
            let started = std::time::Instant::now();
            assert!(
                kinds(&long, AT, &[]).contains(&"swore"),
                "a long run of swears wasn't heard"
            );
            assert!(
                started.elapsed() < std::time::Duration::from_secs(5),
                "a message of {} bytes took {:?} to read",
                long.len(),
                started.elapsed()
            );
        }
    }

    #[test]
    fn a_swear_warning_of_what_might_come_hurts_nothing() {
        let none: Vec<&str> = Vec::new();
        for warned in [
            "make sure it is insanely accurate, if you fuck up my wife i will fuck you up.",
            "if this shit breaks, tell me first",
        ] {
            assert_eq!(
                kinds(warned, AT, &[]),
                none,
                "a warning before the work was heard as hurt: {warned}"
            );
        }
        for hurt in [
            "if you fuck this up again i will scream",
            "if it keeps fucking up, stop",
            "if it breaks, fuck it",
            "fuck, if it breaks tell me",
            "if it breaks tell me. it wiped my branch and shit?!",
        ] {
            assert!(
                kinds(hurt, AT, &[]).contains(&"swore"),
                "a swear at what came, or outside the warning, was spared: {hurt}"
            );
        }
    }

    #[test]
    fn a_swear_naming_no_fault_hurts_nothing_and_one_pointed_at_a_thing_still_does() {
        let none: Vec<&str> = Vec::new();
        // His words as heard on 1, 3 and 4 December, each closed as no
        // hurt by the session it was sent to, with the names of people,
        // pages, channels and tools changed.
        for said in [
            "reading \"the guest filesystem, weighed\"; we need to do this where performance \
             is as close to  disk as possible, where security is insanely good, where we can \
             formally verify shit as much as possible, and where we can have extreme \
             confidence in it. I am very much worried about the VMM barrier being tight. we \
             need to make sure we have a clean solution to allow the repository's git shim to work \
             on top and allow commits and shit to happen.",
            "sent the slightly modified messsage, and also forwarded it to the team's channel. \
             we'll have to wait on the founder for the constitution change, but let's stack on top \
             those other performance savings and validate the shit out of them and get them \
             ready for review.",
            "we need to mmmake sure to cover services that do git shit in their.",
            "oh fuck, thanks for steering that message to the right place. what are you \
             waiting on me for?",
            "i am tempted to only support --api-url, though it is longer. i don't know, having \
             fixed targets can be a pain in the ass for many environments, so i don't think we \
             should only match fixed ones.",
            "looks like the review bot reviewed some of our shit in the thread. derify if any \
             of that is legit.",
        ] {
            assert_eq!(kinds(said, AT, &[]), none, "heard a hurt in: {said}");
        }
        for hurt in [
            "we need to fix your awful shit in main",
            "you wrecked shit, we need to fix it",
            "we need to ship today, they ship crap to users",
            "we need to ship today, and they ship crap to users",
            "we need to ship today, but codex wrote shit to main",
            "we need to fix the tests, and shit, it wiped my branch",
            "we should merge today, but shit failed on ci",
            "we need to ship today, and you broke main, where we verify shit in it",
            "let's ship shit, for real",
            "let's admit it is crap for now",
            "we need to undo all trashed shit in main",
            "we need to stop writing shit code",
            "we need to fix shit you broke",
            "let's stop doing dumb shit again",
            "let's say it fucking broke",
            "we need to stop fucking with it",
            "the shit hit the fan",
            "let's see how it scared the shit out of me",
            "you scared the shit out of them",
            "we need to stop it scaring the shit out of us",
            "you wrecked some of our shit in main",
            "claude broke some of our shit in main",
            "this is a pain in the ass",
            "this can be a pain in the ass",
            "something can be a pain in the ass",
            "agent code can be a pain in the ass",
            "your fixes can be a pain in the ass",
            "working with you can be a pain in the ass",
            "can be a pain in the ass",
            "fuck. thanks for nothing",
            "fuck, thanks for nothing",
            "this output is shit, thanks for checking",
            "wtf, thanks a lot",
            "fuck, thanks to your rebase",
            "fuck, thanks for that",
            "fuck, thanks anyway, saving it",
            "fuck, thanks, you deleted my branch",
            "wtf, thank you very much",
            "fuck, thank you for nothing",
        ] {
            assert_eq!(
                kinds(hurt, AT, &[]),
                vec!["swore"],
                "a swear at a thing at hand was spared: {hurt}"
            );
        }
    }

    #[test]
    fn a_swear_at_an_agent_s_work_that_denying_words_let_through_hurts() {
        // Swears at an agent's work that each spare let through while it
        // guarded by denying words rather than allowing them.
        for hurt in [
            "we need to fix this because you keep pushing shit to main",
            "we need to stop breaking shit in main",
            "we need to stop pushing shit to main",
            "we need to fix claude's shit in main",
            "let's face it claude writes crap for us",
            "we need to verify shit in what you wrote",
            "we need to ship today, and claude broke main, where we verify shit in it",
            "we need to ship today, and they ship it, where we verify shit in it",
            "we need to ship today, and it ships, where we verify shit in it",
            "codex overwrote some of our shit in main",
            "your rebase read some of our shit in main",
            "dealing with codex can be a pain in the ass",
            "working with claude can be a pain in the ass",
            "having those targets can be a pain in the ass",
            "claude says having fixed targets can be a pain in the ass",
            "having, codex can be a pain in the ass",
            "you broke it, having fixed targets can be a pain in the ass",
            "fuck, thanks for reverting my work",
            "oh fuck, thanks for checking, but you broke main",
            "you broke main. oh fuck, thanks for checking",
            "it scared the shit out of them",
            "looks like the bot read some of that shit in main",
            "having fixed targets will be a pain in the ass",
            "fuck, thanks, still checking that",
            "we need to verify shit claude wrote",
            "we need to verify shit, for claude writes it",
        ] {
            assert!(
                kinds(hurt, AT, &[]).contains(&"swore"),
                "a swear at an agent's work was spared: {hurt}"
            );
        }
    }

    #[test]
    fn each_word_of_the_spares_lists_is_said() {
        let none: Vec<&str> = Vec::new();
        let swore = vec!["swore"];
        for plan in PLANS {
            let said = format!("{} verify shit as needed", plan.join(" "));
            assert_eq!(kinds(&said, AT, &[]), none, "a plan spared nothing: {said}");
        }
        for join in JOINS {
            let said = format!("we need to do this, {join} we verify shit as needed");
            assert_eq!(kinds(&said, AT, &[]), none, "a clause didn't go on: {said}");
            let said = format!("{join} let's verify shit as needed");
            assert_eq!(
                kinds(&said, AT, &[]),
                none,
                "a joined plan spared nothing: {said}"
            );
        }
        for onto in STUFF_ONTO {
            let said = format!("we need to verify shit {onto} it");
            assert_eq!(
                kinds(&said, AT, &[]),
                none,
                "stuff ran on into nothing: {said}"
            );
            let said = format!("looks like the bot read some of our shit {onto} it");
            assert_eq!(
                kinds(&said, AT, &[]),
                none,
                "our stuff ran on into nothing: {said}"
            );
        }
        for after in STUFF_AFTER {
            let said = format!("we need commits {after} shit in it");
            assert_eq!(
                kinds(&said, AT, &[]),
                none,
                "stuff followed nothing: {said}"
            );
        }
        for read in READ_BY {
            let said = format!("looks like the bot {read} some of our shit in main");
            assert_eq!(
                kinds(&said, AT, &[]),
                none,
                "nothing read our stuff: {said}"
            );
        }
        for word in POINTING {
            let hurt = format!("we need to fix {word} git shit in it");
            assert_eq!(
                kinds(&hurt, AT, &[]),
                swore,
                "a word pointed at nothing: {hurt}"
            );
        }
        for damage in DAMAGE {
            // "broken" is a fault said too, so each asks only for the swear.
            let hurt = format!("we need to verify shit in it, it {damage} main");
            assert!(
                kinds(&hurt, AT, &[]).contains(&"swore"),
                "damage was stuff: {hurt}"
            );
            let hurt = format!("the bot read some of our shit in main, {damage} it");
            assert!(
                kinds(&hurt, AT, &[]).contains(&"swore"),
                "damage was our stuff: {hurt}"
            );
        }
    }

    #[test]
    fn each_word_of_the_spares_lists_beyond_stuff_is_said() {
        let none: Vec<&str> = Vec::new();
        let swore = vec!["swore"];
        for sharpened in SHARPENED {
            let said = format!("let's validate the shit out of {sharpened}");
            assert_eq!(kinds(&said, AT, &[]), none, "sharpened nothing: {said}");
        }
        for may in MAY_BE {
            let said = format!("having fixed targets {may} be a pain in the ass");
            assert_eq!(
                kinds(&said, AT, &[]),
                none,
                "a may-word spared nothing: {said}"
            );
        }
        for design in DESIGNS {
            let said = format!("i don't know, {design} fixed targets can be a pain in the ass");
            assert_eq!(kinds(&said, AT, &[]), none, "a design weighed: {said}");
        }
        for thanks in ["thanks", "thank", "thank you"] {
            let said = format!("oh fuck, {thanks} for steering that");
            assert_eq!(kinds(&said, AT, &[]), none, "thanks spared nothing: {said}");
        }
        for doing in THANKED_FOR {
            let said = format!("oh fuck, thanks for {doing} that");
            assert_eq!(
                kinds(&said, AT, &[]),
                none,
                "a doing went unthanked: {said}"
            );
        }
        for doing in [
            "breaking",
            "reverting",
            "rewriting",
            "clobbering",
            "pushing",
            "trying",
        ] {
            let hurt = format!("oh fuck, thanks for {doing} it");
            assert_eq!(kinds(&hurt, AT, &[]), swore, "thanks thanked: {hurt}");
        }
        let earlier = vec![(AT - 60_000, "deploy to staging".to_owned())];
        for around in SAID_AROUND {
            let again = format!("{around} deploy to staging");
            assert!(
                kinds(&again, AT, &earlier).contains(&"said again"),
                "a word said around a repeat made it new: {again}"
            );
        }
    }

    // His message of 15:37Z on 12 December, whole, closed as no hurt by
    // the session it was sent to: said of a bar after a restart, the
    // swear his ordinary word for a thing he likes.
    #[test]
    fn a_filler_for_what_he_loves_the_look_of_hurts_nothing() {
        let none: Vec<&str> = Vec::new();
        let his = "I also love how the mode and the needs me shit looks way more like vim now";
        assert_eq!(kinds(his, AT, &[]), none, "heard a hurt in: {his}");
        // Each word of the lists, said, so one dropped fails here.
        for opening in LIKING {
            for looks in LIKED_AS {
                for filler in FILLERS {
                    let said = format!("{} the tabs and {filler} {looks} now", opening.join(" "));
                    assert_eq!(kinds(&said, AT, &[]), none, "heard a hurt in: {said}");
                }
            }
        }
        let tabs = "i love how the tabs and shit looks";
        for onto in LIKED_ONTO.iter().chain(&PRAISE) {
            let said = format!("{tabs} {onto}");
            assert_eq!(kinds(&said, AT, &[]), none, "heard a hurt in: {said}");
        }
        // The liking may open any clause, after interjections alone.
        let heard: Vec<String> = [
            tabs.to_owned(),
            format!("{tabs}, nice work"),
            format!("nice work. {tabs} now"),
            format!("looks great\n{tabs} now"),
            format!("nice work, {tabs} now"),
            format!("oh {tabs} now"),
        ]
        .into_iter()
        .filter(|said| kinds(said, AT, &[]) != none)
        .collect();
        assert!(heard.is_empty(), "heard a hurt in each of: {heard:#?}");
    }

    // The spare is the shape of those words and no wider, every word of
    // it allowed: a swear that isn't the stuff looked at, a clause that
    // doesn't open with his liking, a sentence that turns with a "but",
    // a second "how" or into another clause, a thing pointed at, a look
    // that runs on into anything but the words his did, or blame.
    #[test]
    fn a_swear_beside_liking_that_isn_t_its_shape_still_hurts() {
        let spared: Vec<&str> = [
            "i love how this shit breaks every time",
            "i love how fucking slow it looks",
            "i love how the shitshow looks now",
            "i hate how the needs me shit looks",
            "the needs me shit looks way more like vim now",
            "we all know i love how the tabs and shit looks now",
            "i love how it was but the new shit looks worse",
            "i love how it was, the new shit looks worse",
            "i also love how you made the shit look",
            "i love how the shit looks broken",
            "i love the shit that looks way more like vim",
            "do i love how the shit looks",
            // The clause may close at the swear itself.
            "i love how it dumps all my crap, look at the log",
            "i love how it ate all my shit, looks like i'm redoing it",
            "i love how it rewrote all my shit\nlooks nothing like before",
            "i love how it handles all my shit - look at it",
            "i love how it chews through shit, looks now",
            // A "but" after the look turns it as one before does.
            "i love how the tabs and shit looks but the keys do nothing",
            "i love how the tabs and shit looks now but the keys do nothing",
            // A second "how" says how something else is.
            "i love how the old bar worked and hate how the new shit looks",
            "i love how the old bar worked and hate how tabs and shit looks",
            // What the look runs on into is his words' or it hurts.
            "i love how none of this crap looks like what i asked for",
            "i love how the tabs and shit looks nothing like vim",
            "i love how the tabs and shit looks worse",
            "i love how the new shit looks worse",
            "i love how this shit looks worse every time",
            // A word that points, one or two before the swear.
            "i love how all this shit looks now",
            "i love how this old shit looks now",
        ]
        .into_iter()
        .filter(|hurt| !kinds(hurt, AT, &[]).contains(&"swore"))
        .collect();
        assert!(
            spared.is_empty(),
            "swears outside the shape of his liking were spared: {spared:#?}"
        );
    }

    #[test]
    fn a_message_adding_its_own_words_to_an_alike_one_is_no_repeat() {
        // At 00:32 on 4 December he ruled on a page he'd asked questions
        // of at 00:24, and was heard as saying them again: their letter
        // pairs are alike past `ALIKE`, though the rulings share under
        // half their words with the questions. The tool's name is changed.
        let questions = "reading the cli page; is there a reason for the tool to have an auth \
            command since mint is involved? help me understand what value it provides. i'm \
            fine if it does provide value, but i want to ensure it does. is --no-input a \
            standard opt arg for not asking a question? I'm wondering if --target is the best \
            option, not saying it isn't, but is there a better option? also, why have target \
            and api-url, it seems we should just have one or the other. --config, what config \
            does a user have? does --network allow it to be specified more than once? is a \
            network name enough for permutations we may encounter? we will want to \
            disambiguate and only have --mount as soon as --world is replicated into it, but \
            we will want to coordinate with christian and his agents on deleting the old one \
            first. --no-wait will have to rely on provisional responses, right? how would we \
            signal that. also, is default for a closure wise? shouldn't we \"default\" to a \
            better qualified closure? is it common for shell/exec/run to not all require -i \
            or -t or make them optional in some way? why pass --run to delete? that does not \
            make sense. how would we know the more specific name? is this even useful? are we \
            using a lot of standard exit codes, and for custom ones, using ones accepted from \
            a custom range? our json objects should be a .v2, right?";
        let rulings = "i only want auth login or logout commands if they functionally do \
            something of worth that would not already happen. status seems valuable just for \
            someone who wants to ensure mint integration is working correctly. i am tempted to \
            only support --api-url, though it is longer. i don't know, having fixed targets \
            can be a pain in the ass for many environments, so i don't think we should only \
            match fixed ones. --config seems redundant, but i can accept it if you can provide \
            a good use case for having config. --network feels very weak in design, \
            particularly with how refined --mount is. i'm worried it will be too restrictive. \
            i think --run on delete is complicated and confusing. i would rather not have it. \
            if we need to disambiguate we should handle it like docker and accept the short \
            name or fully qualified UUID.";
        assert!(
            alike(questions, rulings) > ALIKE,
            "the case no longer reads as alike, so it tests nothing"
        );
        let earlier = vec![(AT - 8 * 60_000, questions.to_owned())];
        assert!(
            !kinds(rulings, AT, &earlier).contains(&"said again"),
            "rulings on the page's questions were heard as the questions said again"
        );
        let asked = vec![(AT - 60_000, "deploy the latest to staging".to_owned())];
        let more = "deploy the latest to staging and list the changes";
        assert!(
            alike("deploy the latest to staging", more) > ALIKE,
            "the new ask no longer reads as alike, so it tests nothing"
        );
        assert_eq!(
            kinds(more, AT, &asked),
            Vec::<&str>::new(),
            "a repeat adding a new ask was heard as said again"
        );
        for again in [
            "deploy the latest to staging now",
            "i asked you to deploy the latest to staging",
            "can you please deploy the latest to staging",
            "deploying the latest to staging",
            "deploy teh latest to stagign",
            "deploy the latest to staging, i've been waiting",
            "come on, i need you to deploy the latest to staging",
            "deploy the latest to staging, how many times",
            "dude, seriously, deploy the latest to staging",
            "hey dude, deploy the latest to staging",
        ] {
            assert!(
                alike("deploy the latest to staging", again) > ALIKE,
                "the repeat no longer reads as alike, so it tests nothing: {again}"
            );
            assert_eq!(
                kinds(again, AT, &asked),
                vec!["said again"],
                "a repeat said in impatience or with a typo wasn't heard as said again: {again}"
            );
        }
        for (then, again) in [
            ("fixing the lint on staging", "fix the lint on staging"),
            ("fix the lint on staging", "fixing the lint on staging"),
            (
                "can you please just do it already",
                "can you please just do it already",
            ),
            ("merge pr 12 into main", "merge pr 12 into main now"),
        ] {
            assert!(alike(then, again) > ALIKE, "no longer alike: {again}");
            let asked = vec![(AT - 60_000, then.to_owned())];
            assert_eq!(
                kinds(again, AT, &asked),
                vec!["said again"],
                "a short word, or a repeat of none of its own words, made it new: {again}"
            );
        }
    }

    /// An impatient word said around a short ask is no word of its own,
    /// so the ask is still heard said again.
    #[test]
    fn an_impatient_word_around_a_short_ask_leaves_it_said_again() {
        let asked = vec![(AT - 60_000, "deploy to staging".to_owned())];
        let again = "i've been asking, deploy to staging";
        assert!(
            alike("deploy to staging", again) > ALIKE,
            "the repeat no longer reads as alike, so it tests nothing: {again}"
        );
        assert_eq!(
            kinds(again, AT, &asked),
            vec!["said again"],
            "an impatient word made a short repeat new: {again}"
        );
    }

    #[test]
    fn an_ask_naming_another_number_is_no_repeat() {
        let merged = vec![(AT - 60_000, "merge pr 11 into main".to_owned())];
        let next = "merge pr 12 into main";
        assert!(
            alike("merge pr 11 into main", next) > ALIKE,
            "the next ask no longer reads as alike, so it tests nothing"
        );
        assert_eq!(
            kinds(next, AT, &merged),
            Vec::<&str>::new(),
            "an ask naming another number was heard as the first said again"
        );
    }

    #[test]
    fn ease_spares_a_swear_unless_asked_or_given_up() {
        let none: Vec<&str> = Vec::new();
        for ease in REASSURING {
            let eased = format!("shit, {ease}");
            assert_eq!(kinds(&eased, AT, &[]), none, "{eased}");
        }
        for hurt in [
            "shit, that's fine?",
            "shit. that's fine?",
            "shit, that's fine\u{ff1f}",
            "that's fine. why the fuck is it slow?",
            "it's fine. how'd it wipe my branch and shit?!",
            "it's fine. how'd it wipe my branch and shit!?",
            "it's fine. how'd it wipe my branch and shit\u{ff1f}\u{ff01}",
            "it's fine, i'll do it myself, fuck this",
            "shit, it's fine. whatever.",
            "shit, it's fine, whatever",
            "shit, it's fine whatever",
            "shit, it's fine\nwhatever",
            "shit, no worries, do whatever",
            "shit, it's fine, try whatever",
            "shit, it's fine, whatever... do what you want",
        ] {
            assert!(
                kinds(hurt, AT, &[]).contains(&"swore"),
                "ease elsewhere, asked or beside giving up spared a swear: {hurt}"
            );
        }
        // Each phrase as he'd say it, so one dropped from the list is caught.
        for up in ["do it myself", "do this myself", "forget it", "never mind"] {
            let hurt = format!("shit, it's fine, {up}");
            assert!(
                kinds(&hurt, AT, &[]).contains(&"swore"),
                "ease beside giving up spared a swear: {hurt}"
            );
        }
        // Each word that leaves the choice, so one dropped from the list is caught.
        for word in ["use", "pick", "take", "choose"] {
            let eased = format!("shit, it's fine, {word} whatever");
            assert_eq!(kinds(&eased, AT, &[]), none, "leaving it undid: {eased}");
        }
        for eased in [
            "shit, it's fine. can you check the logs?",
            "shit, it's fine... can you check the logs?",
            "shit, it's fine, i blame myself",
            "shit, that's fine, whatever works for you",
            "shit, no worries, i'll take whatever",
            "shit, it's fine, you choose whatever",
            // An asked swear before praise is read with it, as any is.
            "damn, it's fine. what the fuck? amazing work",
        ] {
            assert_eq!(
                kinds(eased, AT, &[]),
                none,
                "a plain ask, self-blame, or a whatever passing or leaving it to the agent \
                 undid ease: {eased}"
            );
        }
    }
}

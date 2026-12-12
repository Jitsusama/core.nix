//! Messages on the mesh that say Joel ruled or wants something with no
//! word of his behind it. On 26 November two cells told the mesh they had
//! broken Joel's rule by reaching a test machine, while the rule was an
//! orchestrator's own pivot, and the work it held back was his. A claim
//! with no word of his binds no one, so each is asked of its sender: his
//! dated words, or the claim dropped.
//!
//! A claim is backed when its sentence, or the one before or after it,
//! says when he said it: a date, as "26 Nov" or "2026-11-26" or "Thu
//! 26", or a clock time, tied to his saying. It follows his name, he,
//! his or him, with only words of saying between; he, his or him stand
//! for Joel only in the claim's sentence, one naming him, or the one just
//! after opening with them, since elsewhere they may be anyone. It's tied
//! to his saying by nothing but a stop between, as "Joel, 11:30", unless
//! the cell said it to him, as "I told Joel 10:08", by a word of
//! his saying between or just after, as "he said on 22 Nov" or "Joel at
//! 10:05 said", or by the rule it dates, as "Joel's rule of 22 Nov"; or
//! it leads his name or he with a word of his saying next, as "On 22 Nov,
//! Joel ruled it". A date anywhere else dates something else, as a
//! deadline, the hour a rule was broken, or when a cell told him, and a
//! quote with no date may be the claimer's own words for the rule. A claim
//! inside quotes, guillemets or backticks, in a fenced block or on a line
//! quoted with `>`, is words about a claim, not one. Each claim in a
//! message is judged, so one backed claim hides no other. A claim is read
//! as its reader sees it, so neither a line break inside its sentence nor
//! spacing of another width, as two spaces or a no-break one, hides it.
//!
//! A question, as "Is this Joel's rule?", or a sentence opening on a
//! supposition, as "If Joel wants it shut, ...", claims nothing. A stop
//! after a month's short name, as "Nov. 22", ends no sentence.
//!
//! A denial, as "not Joel's rule", claims nothing, and nor does his name
//! as who something goes to, as "the note to Joel says", though his
//! possessive there still claims, as "we keep to Joel's rule". Nor do
//! words about claims, as "it reads each message for claims of Joel's
//! rule", which name what a reader looks for and say nothing he ruled;
//! a sentence that leans on the claim it names, as "we stopped on a
//! claim of Joel's rule", still claims.
//! Nor does a line of cadence's own card passed on: a measure's line,
//! every line set in deeper beneath it, as `    [0000000a] ... · T6E7X6`,
//! or beneath the list of his misses, or what a measure says it counts,
//! as `pains Joel said ...`, wherever the card puts it. Wherever
//! else cadence repeats a claim, in its ask and in its ledger, it quotes
//! it whole, so passing those on claims nothing either.
//!
//! Cadence's own messages are left out, and so is the first reply to its
//! ask from the cell asked, and its first reply re the claim after the
//! ask, before any re the ask, sent within [`ANSWERED_WITHIN`] of the
//! ask: the ask tells it to say the claim is dropped, and the words
//! it drops it in name the claim. The first of them answers, and takes
//! off the count every claim its sender sent before it, whatever it says,
//! so a cell is asked once about its day's backlog: cadence can't judge
//! whether the words given are his, so the ask has the answer sent where
//! the claim went, to be read by those it bound. Every later reply, re
//! the ask or the claim, is judged as any message and settles nothing, so
//! a thread of its own hides no fresh claim, and so is a reply sent
//! later than that after the ask, re either, since its ask and every
//! reply before it are then no longer sure to be among those read. A
//! claim its sender replaces, as the mesh lets it, is off the count too.
//! A message whose id isn't well formed, or names another
//! sender, is read as no one's, since its asks would go astray.
//!
//! The mesh is a shared folder with nothing signed, so this counts the
//! cells that write through the harness as it is meant to be used: a
//! cell writing files by hand can send as cadence or as another cell.
//!
//! Long because a claim is read in plain words: each way of naming him,
//! dating his saying, denying, quoting and passing the card on is a rule
//! of its own, and they hold together only read side by side.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::cells::short_id;
use super::cited::sentences;
use super::{Class, DAY, Measure, count, pains, short_from};
use crate::mesh::{Mesh, Message, stamped_at};

/// The key the count of claims with no word of his behind them takes.
pub const KEY: &str = "rulings-unsourced";

/// The file home.nix writes in the account's config folder when its
/// `askRulings` is false, to stop asking senders about their claims while
/// the card still counts them, so the asks can be switched off without a
/// revert: those open close by their age within the day. A file rather
/// than the unit's environment, so a run by hand reads the same switch as
/// the timer's.
pub const SWITCHED_OFF: &str = "cadence/rulings-asks-off";

/// What the card adds to the measure's words while the asks are off, so
/// it doesn't read as a count whose senders are asked.
const UNASKED: &str = " (asks switched off: no sender is asked)";

/// Whether the hour asks senders about their claims, as `config_home`
/// says: unless [`SWITCHED_OFF`] is there, it does. A folder that can't be
/// read asks no one, since a switch unseen would ask senders it was set
/// to spare, and a claim unasked still leaves the count within the day.
#[must_use]
pub fn asking(config_home: &Path) -> bool {
    config_home
        .join(SWITCHED_OFF)
        .try_exists()
        .is_ok_and(|off| !off)
}

/// Marks the count of claims among `measures` as asked of no one, unless
/// `asking`, so the card says so where it shows the count.
pub fn unasked(measures: &mut [Measure], asking: bool) {
    if asking {
        return;
    }
    for m in measures.iter_mut().filter(|m| m.key == KEY) {
        m.says.push_str(UNASKED);
    }
}

/// Who answers for the measure when none is unsourced, or the mesh
/// can't be read: cadence's keeper, who keeps his rulings since 1JQPPC's
/// session ended (#7498's round, F122, F136, F157).
const KEEPER: &str = crate::KEEPER;

/// The sender cadence's own messages go by, the one its asks are sent
/// as, so the asks read back here are the ones sent.
const CADENCE: &str = crate::FROM;

/// What the measure counts, as the card says it.
const SAYS: &str = "messages in the last day saying Joel ruled or wants something, with no \
                    word of when he said it, unanswered";

/// The words that claim a rule or wish of Joel's, lower case, each read
/// only where a word starts.
///
/// "Joel's call" isn't among them: in this repository it names his phone
/// and video calls far more often than his decisions.
const CLAIMS: [&str; 16] = [
    "joel's rule",
    "joel's standing rule",
    "joel's wish",
    "joel's will",
    "joel ruled",
    "joel rules",
    "joel wants",
    "joel wanted",
    "joel asked for",
    "joel asks for",
    "joel said",
    "joel says",
    "joel has said",
    "joel insists",
    "joel's orders",
    "per joel",
];

/// The words that claim one of his by "he" or "his", which count only in
/// a sentence naming Joel, since a message speaks of other people's rules
/// too. "He said" isn't among them: it tells what he said as often as it
/// claims a rule, as when a pain is told by what he said.
const HIS: [&str; 6] = [
    "his rule",
    "his ruling",
    "his wish",
    "he ruled",
    "he wants",
    "he asked for",
];

/// The months, each by its names, lower case: a word must be one whole,
/// so "declined" or "marked" never reads as a month.
const MONTHS: [&[&str]; 12] = [
    &["jan", "january"],
    &["feb", "february"],
    &["mar", "march"],
    &["apr", "april"],
    &["may"],
    &["jun", "june"],
    &["jul", "july"],
    &["aug", "august"],
    &["sep", "sept", "september"],
    &["oct", "october"],
    &["nov", "november"],
    &["dec", "december"],
];

/// The days of the week, each by its names, lower case.
const WEEKDAYS: [&[&str]; 7] = [
    &["mon", "monday"],
    &["tue", "tues", "tuesday"],
    &["wed", "wednesday"],
    &["thu", "thurs", "thursday"],
    &["fri", "friday"],
    &["sat", "saturday"],
    &["sun", "sunday"],
];

/// How many words of saying may stand between his name and a date or
/// clock time for it to be when he said it: four, so "Joel said this
/// morning at 09:12" reaches its hour.
const BESIDE: usize = 4;

/// The words of saying that may stand between his name and when he said
/// it, as "Joel said on 22 Nov", "his own words of 10:05", "Joel told me
/// at 10:05" or "Joel said yesterday at 15:49", lower case: whom he said
/// it to and which day, named beside the hour, still say when he said it.
const SAYING: [&str; 30] = [
    "said",
    "says",
    "wrote",
    "asked",
    "ruled",
    "told",
    "on",
    "at",
    "in",
    "of",
    "from",
    "his",
    "own",
    "words",
    "message",
    "verbatim",
    "it",
    "so",
    "me",
    "us",
    "yesterday",
    "today",
    "tonight",
    "earlier",
    "this",
    "last",
    "morning",
    "afternoon",
    "evening",
    "night",
];

/// The words of his saying, lower case: a date by he, his or him, or one
/// leading his name, is when he said it only beside one of these, since
/// "I told him at 10:08" or "At 10:08 he saw it" is someone else's hour.
const SAID: [&str; 9] = [
    "said", "says", "wrote", "asked", "ruled", "told", "words", "message", "verbatim",
];

/// The names of a rule, which stand between his name and its date only
/// as "Joel's rule of 22 Nov": "Joel's rule at 10:08" dates its breaking.
const RULES: [&str; 4] = ["rule", "ruling", "wish", "orders"];

/// The words that deny a claim they come just before, lower case.
const DENIALS: [&str; 10] = [
    "not", "isn't", "wasn't", "aren't", "weren't", "isnt", "wasnt", "never", "no", "nor",
];

/// The words that, before an "of" just ahead of a claim, name the kind
/// of claim rather than make one, lower case: "a claim of his rule".
const CLAIM_OF: [&str; 2] = ["claim", "claims"];

/// The word that, before one of [`CLAIM_OF`] and after one of
/// [`LOOKING`], makes what follows what is looked for, lower case: "it
/// reads for claims of".
const LOOKED_FOR: &str = "for";

/// The words of looking, lower case. A "for" with none before it in its
/// clause leans on the claim, as "we held the gate for a claim of".
const LOOKING: [&str; 27] = [
    "reads",
    "read",
    "reading",
    "looks",
    "look",
    "looked",
    "looking",
    "searches",
    "search",
    "searched",
    "searching",
    "checks",
    "check",
    "checked",
    "checking",
    "scans",
    "scan",
    "scanned",
    "scanning",
    "watches",
    "watch",
    "watched",
    "watching",
    "listens",
    "listening",
    "greps",
    "grep",
];

/// The words one of [`CLAIM_OF`] may take before it, lower case.
const ARTICLES: [&str; 4] = ["a", "any", "each", "the"];

/// How cadence's own ask goes on from the claim it names, lower case:
/// "a claim of his rule with no word of his, yours".
const UNWORDED: &str = "with no word of his, yours";

/// The words making him who something goes to when just before his name,
/// lower case: in "the note to Joel says it" the note says it, not he.
const TO_WHOM: [&str; 2] = ["to", "for"];

/// The claims of [`CLAIMS`] a note can make of itself, as "the note to
/// Joel says" or "the message to Joel asked for": any other, as "Joel
/// wants", is his alone.
const NOTE_SAYS: [&str; 5] = [
    "joel says",
    "joel said",
    "joel has said",
    "joel asks for",
    "joel asked for",
];

/// The marks [`unquoted`] leaves on both sides of three dots for a quoted
/// name, as "`a.md`" is read: a curly quote and a guillemet close on
/// their right-hand mark.
const QUOTES_CLOSED: [char; 4] = ['"', '`', '\u{201d}', '»'];

/// The words naming him, lower case, with his name's possessive.
const HIM: [&str; 5] = ["joel", "joel's", "he", "his", "him"];

/// The words of a cell's telling him, lower case, just before his name:
/// a time straight after it, as "I told Joel 10:08", is the cell's.
const TO_HIM: [&str; 12] = [
    "told", "tell", "asked", "ask", "pinged", "ping", "messaged", "reminded", "remind", "showed",
    "sent", "send",
];

/// How far back, in seconds, the messages that may claim or answer are
/// read: the day judged, and [`ANSWERED_WITHIN`] before it, so every ask
/// a reply in the day may answer, and every reply to it before, is read.
const CLAIMS_READ: i64 = DAY + ANSWERED_WITHIN;

/// How long after an ask, in seconds, a reply may answer it: a day, as
/// the ask stays open. A reply in the day judged then answers only an ask
/// within the messages read, so whether it's the first is known from
/// them, and doesn't turn as the hours pass; a later one, re the ask or
/// the claim, is judged as any message, so an ask whose answer has left
/// the read opens no lasting way to clear what its sender sends. A cell
/// asleep past it answers a fresh ask, if its answer reads as a claim.
const ANSWERED_WITHIN: i64 = DAY;

/// How many claims of his rule each sender is asked about at once, and
/// the card names. A day of the mesh on 26 November held some 180
/// messages using the words of a claim, from a few dozen senders, so the
/// first hour would otherwise wake some cells many times over.
const EACH: usize = 1;

/// The lines of `lines`, as the measure gives them, of the claims each
/// sender is asked about: its first [`EACH`], in the order given. The card
/// names those of its first senders and the asks go for these, so the two
/// never part, though the hour asks only so many senders, and each once a
/// day, so a sender named may be asked in an hour to come.
#[must_use]
pub fn asked_of_each<'a>(lines: impl IntoIterator<Item = &'a String>) -> Vec<&'a String> {
    let mut asked: BTreeMap<&str, usize> = BTreeMap::new();
    lines
        .into_iter()
        .filter(|line| {
            let owner = line.rsplit_once(" · ").map_or("", |(_, owner)| owner);
            let each = asked.entry(owner).or_default();
            *each += 1;
            *each <= EACH
        })
        .collect()
}

/// The most characters of a claim the card and the ask give: words are
/// capped too, but a sentence with no space in it, or with marks that
/// look like none, would otherwise be given whole.
const CLAIM_LONGEST: usize = 160;

/// How many words before a claim's own the card and the ask open on, so
/// a claim is shown in its own words however far into its sentence it
/// stands, as "... and it breaks Joel's rule." closing a long report.
const CLAIM_LEAD: usize = 3;

/// How far past now, in seconds, a message's stamp may stand and still be
/// read: a clock a little ahead of cadence's is a message, and one stamped
/// further is a file that would otherwise be named as torn every hour.
const AHEAD: i64 = 300;

/// How many torn files the card names by id, the rest counted.
const TORN_NAMED: usize = 3;

/// The most characters of a torn file's name the card gives: the
/// harness's own names are some forty long.
const TORN_LONGEST: usize = 48;

/// The measure, from the mesh's messages of the last [`CLAIMS_READ`]
/// under `state_home`'s harness folder. Only the last day's messages are
/// judged, but an answer judged as a claim would ask its sender about
/// its own answer, so the asks and replies before are read too. Only
/// cadence's asks, replies, and those naming him are kept, since nothing
/// else can claim, ask or answer, and
/// two days of the mesh held whole would weigh on the hour. With no
/// messages folder there, or one that can't be listed or read, it's left
/// unjudged, rather than reading the messages it missed as none unsourced
/// and closing their asks. A file that isn't a message is named in what
/// it says and read past.
#[must_use]
pub fn read(state_home: &Path, now: i64) -> Measure {
    let mesh = Mesh {
        root: state_home.join("pi/agentic-harness.pi"),
    };
    if !mesh.root.join("mesh-workflow/messages").is_dir() {
        return unread("no mesh messages folder here");
    }
    let ask = |m: &Message| m.from == CADENCE && about(&m.text).is_some();
    let used = |m: &Message| {
        // Every claim names him, and `plain` brings no letters together
        // that marks kept apart: it takes marks out, sets marks in, or
        // puts a quote by three dots. So a message's ASCII letters and
        // digits alone hold his name whenever its plain words do, whatever
        // marks are set inside it, as a zero-width space or a `*`, and no
        // claim is dropped before it's judged.
        let named = || {
            let letters: String = m.text.chars().filter(char::is_ascii_alphanumeric).collect();
            letters.to_ascii_lowercase().contains("joel")
        };
        ask(m) || m.re.is_some() || m.supersedes.is_some() || named()
    };
    let read = mesh.sent_as_named((now - CLAIMS_READ) * 1000, (now + AHEAD) * 1000, used);
    match read {
        Ok((sent, torn)) if torn.is_empty() => unsourced(&sent, now),
        Ok((sent, torn)) => {
            let mut named: Vec<String> = torn
                .iter()
                .take(TORN_NAMED)
                .map(|t| clean(t).chars().take(TORN_LONGEST).collect())
                .collect();
            if torn.len() > TORN_NAMED {
                named.push(format!("and {} more", torn.len() - TORN_NAMED));
            }
            let mut m = unsourced(&sent, now);
            m.says = format!("{} (read past, not messages: {})", m.says, named.join(", "));
            m
        }
        Err(why) => unread(&why),
    }
}

/// The measure unjudged, saying `why` it can't be read.
#[must_use]
pub fn unread(why: &str) -> Measure {
    Measure {
        says: format!("{SAYS} (unread: {})", clean(why)),
        target: None,
        ..unsourced(&[], 0)
    }
}

/// `text` with no control character in it, nor any mark that turns text
/// round, breaks a line or draws as nothing, so a file's name or a
/// sender's words can't write a line of the card that reads as cadence's,
/// seem to name another sender, or carry words no reader of the card
/// sees, as the Unicode tags and the variation selectors do. The
/// fan-out signal holds its lines to the same, since they carry what
/// records kept by others say.
#[must_use]
pub(crate) fn clean(text: &str) -> String {
    text.replace(
        |c: char| {
            c.is_control()
                || FILLERS.contains(&c)
                || unseen(c)
                || matches!(c, '\u{2028}' | '\u{2029}')
        },
        " ",
    )
}

/// Whether `c` is a mark that draws as nothing or turns text round, as a
/// soft hyphen, a zero-width space, a combining grapheme joiner, a filler
/// of no width, a variation selector or a tag. The card is kept clean of
/// them, and a claim is read with them taken out, as its reader sees it,
/// so one set inside "Joel" hides nothing.
const fn unseen(c: char) -> bool {
    matches!(
        c,
        '\u{00ad}'
            | '\u{034f}'
            | '\u{061c}'
            | '\u{115f}'..='\u{1160}'
            | '\u{17b4}'..='\u{17b5}'
            | '\u{180b}'..='\u{180f}'
            | '\u{200b}'..='\u{200f}'
            | '\u{202a}'..='\u{202e}'
            | '\u{2060}'..='\u{206f}'
            | '\u{fe00}'..='\u{fe0f}'
            | '\u{feff}'
            | '\u{fff9}'..='\u{fffb}'
            | '\u{e0000}'..='\u{e007f}'
            | '\u{e0100}'..='\u{e01ef}'
    )
}

/// A claim as cadence repeats it, in double quotes, with every quote mark
/// in it made an apostrophe, so whoever passes the repeat on quotes the
/// claim whole rather than claiming it, as [`unquoted`] reads it.
#[must_use]
pub fn quoted(said: &str) -> String {
    format!(
        "\"{}\"",
        said.replace(['"', '`', '\u{201c}', '\u{201d}', '«', '»'], "'")
    )
}

/// The ask to the sender of message `id` claiming his rule in `said`.
/// [`about`] reads the claim's id back from its opening words, so the two
/// are kept here together. Its own words claim nothing, as
/// [`unbacked`] reads them, so a cell passing it on isn't asked in turn.
/// It asks for the answer re itself, which is never judged, and sent
/// where the claim went: no peer goes by cadence's name, and the cells
/// the claim bound are the ones to read whether it stands.
#[must_use]
pub fn ask(id: &str, said: &str) -> String {
    format!(
        "{ASKS}{id} {ASKED}, with no word of when he said it: {}. \
         Only his own words bind a cell. Please answer on the mesh re this ask, with his \
         words and when he said them, or say the claim is dropped and whose caution it was. \
         Send it where the claim went, so whoever read the claim reads the answer; cadence \
         reads it from what you send. Your answer closes this ask, and any claim like it you \
         sent before; unanswered, it closes a day after the message.",
        quoted(said)
    )
}

/// The words an ask opens with, before the claim's id.
const ASKS: &str = "cadence hour: your message ";

/// The words that follow the claim's id in an ask.
const ASKED: &str = "claims a rule or wish of Joel's";

/// The messages in `sent` from the day before `now` that claim a rule or
/// wish of Joel's with nothing behind it, sent after their sender last
/// answered an ask and not since replaced by it, oldest first, each
/// once, named by its short id, the sentence claiming it and its sender,
/// who is asked for his words. The oldest one's sender answers for the
/// measure. A sender's answer settles each claim it sent before, not the
/// one asked about alone, so a cell is asked once about its day's
/// backlog rather than claim by claim.
#[must_use]
pub fn unsourced(sent: &[Message], now: i64) -> Measure {
    let sent: Vec<&Message> = sent.iter().filter(|m| well_named(m)).collect();
    let Answers { replies, through } = answers(&sent);
    let settled = |m: &Message| {
        through
            .get(m.from.as_str())
            .is_some_and(|&last| stamped_at(&m.id).is_none_or(|at| at < last))
    };
    // Only its sender replaces a message, as its id names whoever sent
    // it, so a claim another cell names as replaced still counts.
    let replaced: BTreeSet<(&str, &str)> = sent
        .iter()
        .filter_map(|m| {
            let old = m.supersedes.as_deref()?;
            (old.split('-').nth(1) == Some(m.from.as_str()))
                .then(|| (m.from.as_str(), short_id(old)))
        })
        .collect();
    let mut seen = BTreeSet::new();
    let mut found: Vec<(i64, &Message, String)> = sent
        .iter()
        .copied()
        .filter(|m| m.from != CADENCE && !replies.contains(m.id.as_str()) && !settled(m))
        .filter(|m| !replaced.contains(&(m.from.as_str(), short_id(&m.id))))
        .filter(|m| seen.insert(m.id.as_str()))
        .filter_map(|m| Some((stamp(m)?, m)))
        .filter(|&(at, _)| at > now - DAY && at <= now)
        .filter_map(|(at, m)| Some((at, m, unbacked(&m.text)?)))
        .collect();
    // By the millisecond, and by id within one, so two claims sent in the
    // same second keep their order however the folders list them, and a
    // sender's oldest, the one it's asked about, never changes hands.
    found.sort_by(|(_, a, _), (_, b, _)| {
        (stamped_at(&a.id), &a.id).cmp(&(stamped_at(&b.id), &b.id))
    });
    Measure {
        key: KEY.to_owned(),
        class: Class::Cells,
        says: SAYS.to_owned(),
        now: count(found.len()),
        target: Some(0.0),
        owner: found
            .first()
            .map_or_else(|| KEEPER.to_owned(), |(_, m, _)| m.from.clone()),
        behind: found
            .iter()
            .map(|(_, m, claim)| {
                let (id, from) = (short_id(&m.id), &m.from);
                let claim = clean(claim);
                let opens = claimed(&claim).unwrap_or(0).saturating_sub(CLAIM_LEAD);
                let mut shown: String = short_from(&claim, opens);
                if shown.chars().count() > CLAIM_LONGEST {
                    shown = shown.chars().take(CLAIM_LONGEST).collect::<String>() + "...";
                }
                format!("[{id}] {shown} · {from}")
            })
            .collect(),
    }
}

/// Whether `m`'s id is one the harness gives, of letters and digits as
/// `<ms>-<from>-<pid>-<short>`, naming its own sender: any other would
/// key its ask wrongly, or send it to someone who never sent it.
fn well_named(m: &Message) -> bool {
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
    let plain = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_alphanumeric());
    let parts: Vec<&str> = m.id.split('-').collect();
    matches!(parts.as_slice(), [ms, from, pid, id]
        if digits(ms) && plain(from) && *from == m.from && digits(pid) && plain(id))
}

/// When `m` was sent, in seconds, by the stamp its id and file name both
/// carry. A message's own `at` is left aside: its sender writes it, and
/// one set a day back would slip its claim out of the count.
fn stamp(m: &Message) -> Option<i64> {
    stamped_at(&m.id).map(|ms| ms / 1000)
}

/// What the answers to this measure's asks settle: the replies left
/// unjudged, by id, and when each sender that answered last did, in
/// milliseconds, before which its claims are settled.
struct Answers<'a> {
    replies: BTreeSet<&'a str>,
    through: BTreeMap<&'a str, i64>,
}

/// The answers in `sent` to an ask about a claim of his rule, by `now`.
/// Only a claim this measure asked about has an answer: a reply, after
/// the ask, from the cell it asked, re its ask or re the claim the ask
/// names, within [`ANSWERED_WITHIN`] of the ask. The first reply re the
/// ask is left unjudged, since it answers cadence and a cell dropping the
/// claim names it; so is the first re the claim, when it comes before
/// that. Each later reply, re either, is the cell's thread going on and
/// is judged, so one ask never opens a lasting way to clear what it
/// sends. The ask, not the claim, says who may answer, so an answer
/// counts after its claim has left the day. A reply before the ask, or
/// past its time, one re a message never asked about, or one re any
/// other of cadence's, is judged as any other.
fn answers<'a>(sent: &[&'a Message]) -> Answers<'a> {
    let asks: Vec<(&str, &str, &Message)> = sent
        .iter()
        .copied()
        .filter(|m| m.from == CADENCE)
        .filter_map(|m| Some((short_id(&m.id), about(&m.text)?, m)))
        .collect();
    let claim_of: BTreeMap<&str, &str> = asks.iter().map(|&(ask, claim, _)| (ask, claim)).collect();
    // A reply answers only an ask sent within its time before it, so the
    // ask and every reply to it before are among the messages read, and
    // an earlier first reply never goes unseen to leave a later one taken
    // first.
    let asked_before = |claim: &str, of: &str, at: i64| {
        asks.iter().any(|&(_, about, ask)| {
            about == claim
                && ask.to.iter().any(|to| to == &format!("@{of}"))
                && stamped_at(&ask.id)
                    .is_some_and(|sent| sent < at && at - sent <= ANSWERED_WITHIN * 1000)
        })
    };
    let mut by_claim: BTreeMap<(&str, &str), (i64, &str)> = BTreeMap::new();
    let mut by_ask: BTreeMap<(&str, &str), (i64, &str)> = BTreeMap::new();
    for &m in sent {
        let Some(re) = m.re.as_deref().map(short_id) else {
            continue;
        };
        let via_ask = claim_of.get(re).copied();
        let claim = via_ask.unwrap_or(re);
        let Some(at) = stamped_at(&m.id) else {
            continue;
        };
        if !asked_before(claim, &m.from, at) {
            continue;
        }
        let of = if via_ask.is_some() {
            &mut by_ask
        } else {
            &mut by_claim
        };
        let earliest = of
            .entry((m.from.as_str(), claim))
            .or_insert((at, m.id.as_str()));
        *earliest = (*earliest).min((at, m.id.as_str()));
    }
    // Each ask's answer is the first reply to it, or the first re its
    // claim when that comes sooner, and settles what its sender sent
    // before then: a reply judged as any other leaves its sender's claims
    // as they stood, so claims made after an answer wait for their own.
    // The first re the ask still answers cadence, so it's left unjudged
    // when the first re the claim came sooner, but that one is the answer.
    let mut replies = BTreeSet::new();
    let mut answered: Vec<(&str, i64)> = Vec::new();
    for (&(from, claim), &(at, id)) in &by_ask {
        replies.insert(id);
        let sooner = by_claim
            .get(&(from, claim))
            .filter(|claimed| claimed.0 < at);
        answered.push((from, sooner.map_or(at, |claimed| claimed.0)));
    }
    for (&(from, claim), &(at, id)) in &by_claim {
        let asked = by_ask.get(&(from, claim));
        if asked.is_none_or(|asked| at < asked.0) {
            replies.insert(id);
        }
        if asked.is_none() {
            answered.push((from, at));
        }
    }
    let mut through: BTreeMap<&str, i64> = BTreeMap::new();
    for (from, at) in answered {
        let last = through.entry(from).or_insert(at);
        *last = (*last).max(at);
    }
    Answers { replies, through }
}

/// The short id of the message one of this measure's asks is about, as
/// [`ask`] writes it. Any other of cadence's messages is about no claim.
fn about(ask: &str) -> Option<&str> {
    let (id, rest) = ask.strip_prefix(ASKS)?.split_once(' ')?;
    rest.starts_with(ASKED).then_some(id)
}

/// The first sentence of `text` claiming a rule or wish of Joel's that
/// nothing beside it backs: neither it nor the sentence before or after
/// it says when he said it. Every claim is judged, so a backed one hides
/// no other.
///
/// A sentence a line break cuts, as a hard-wrapped one, is judged across
/// the break too, rather than its lines joined before they're split into
/// sentences: every rule here reads a line as ending a sentence, and a
/// list's items, a label or a fence's marks each stand on a line of their
/// own, so joined they would claim, deny or date across lines what they
/// never did. A claim the break cuts in two is found in the two halves
/// joined, and a claim beside a break is backed by the sentence the two
/// halves make as well as by its neighbours. In that sentence he stands
/// for Joel only once he's named, since the half before may be another
/// line's words about anyone, as "Sam asked, and he said so on 25 Nov".
#[must_use]
pub fn unbacked(text: &str) -> Option<String> {
    let plain = plain(text);
    let (said, cut) = wrapped(&plain);
    let names_him = |sentence: &str| words(&sentence.to_lowercase()).iter().any(|w| w == "joel");
    let opens_on_him = |sentence: &str| {
        let first = sentence.split_whitespace().next().map(bare);
        matches!(first.as_deref(), Some("he" | "his"))
    };
    // He, his or him stand for Joel in the claim's sentence, in one
    // naming him, or in the one after opening with them, as "He said so
    // on 22 Nov."; anywhere else they may be anyone, as "Sam agreed; on
    // 25 Nov he said so."
    let backs = |at: usize, by: usize| {
        let sentence = said[by];
        let he = by == at || names_him(sentence) || (by == at + 1 && opens_on_him(sentence));
        dated_by_him(sentence, he)
    };
    // The sentence `at` makes with the next, when a line break cut them.
    let joined = |at: usize| cut[at].then(|| format!("{} {}", said[at], said[at + 1]));
    let backed = |at: usize| {
        (at.saturating_sub(1)..(at + 2).min(said.len())).any(|by| backs(at, by))
            || [at.checked_sub(1), Some(at)]
                .into_iter()
                .flatten()
                .filter_map(joined)
                .any(|whole| {
                    dated_by_him(&whole, false)
                        || from_his_name(&whole).is_some_and(|his| dated_by_him(&his, true))
                })
    };
    (0..said.len()).find_map(|at| {
        if claims(said[at]) {
            // A denial ending the line before, as "That is not" over
            // "Joel's rule.", denies the claim the break parted from it,
            // and "The note to" over "Joel says it." makes him who the
            // note goes to. The two joined still hold this claim's words,
            // so they claim nothing only where that line's end reaches it.
            let over = at.checked_sub(1).and_then(joined);
            let denied = over.is_some_and(|whole| !claims(&whole));
            return (!denied && !backed(at)).then(|| said[at].to_owned());
        }
        let whole = joined(at)?;
        let split = claims(&whole) && !claims(said[at + 1]);
        (split && !backed(at) && !backed(at + 1)).then_some(whole)
    })
}

/// The sentences of `text`, as [`sentences`] splits them, each with
/// whether a line break cut it: whether it ends a line that ends in no
/// stop and heads nothing, with a line of words just after that opens no
/// piece of its own. A label such as "Files:" heads the lines under it,
/// and a list's item or a heading stands alone, so neither runs on into
/// the line beside it.
fn wrapped(text: &str) -> (Vec<&str>, Vec<bool>) {
    let lines: Vec<&str> = text.lines().collect();
    let mut said = Vec::new();
    let mut cut = Vec::new();
    for (at, &line) in lines.iter().enumerate() {
        let these = sentences(line);
        let ends = line.trim_end().trim_end_matches(['*', '_']);
        let goes_on = !ends.ends_with(['.', '?', '!', ':'])
            && lines
                .get(at + 1)
                .is_some_and(|next| !next.trim().is_empty() && !opens_alone(next));
        cut.extend((1..=these.len()).map(|n| goes_on && n == these.len()));
        said.extend(these);
    }
    (said, cut)
}

/// Whether `line` opens a piece of its own, which no sentence runs on
/// into: a list's item, bulleted or numbered, a heading, a quote or a
/// table's row.
fn opens_alone(line: &str) -> bool {
    let first = line.split_whitespace().next().unwrap_or_default();
    let numbered = first
        .strip_suffix(['.', ')'])
        .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()));
    numbered || ["-", "*", "+", "\u{2022}"].contains(&first) || first.starts_with(['#', '>', '|'])
}

/// `sentence` from the first word naming Joel on, where a he after it
/// may stand for him; none when it names him nowhere. His name is read
/// whole, or as its possessive, as [`HIM`] reads it, so a name that only
/// opens as his, as "Joelle", isn't his.
fn from_his_name(sentence: &str) -> Option<String> {
    let words: Vec<&str> = sentence.split_whitespace().collect();
    let at = words
        .iter()
        .position(|word| matches!(bare(word).as_str(), "joel" | "joel's"))?;
    Some(words[at..].join(" "))
}

/// `text` with its curly apostrophes made straight, its quoted blocks put
/// by stand-ins, as [`unfenced`] does, the lines of cadence's card it
/// passes on taken out, as [`uncarded`] does, its quotes put by
/// stand-ins, as [`unquoted`] does, and each run of blanks within a line
/// made one space.
fn plain(text: &str) -> String {
    let text = undotted(
        &text
            .replace(unseen, "")
            .replace(['\u{2018}', '\u{2019}'], "'")
            .replace(FILLERS, " "),
    );
    let kept = unquoted(&uncarded(&unfenced(&text)));
    // A claim is matched as words with one space between, so two spaces,
    // or a no-break or thin space, would otherwise hide one its reader
    // sees. The blanks are evened out last, since the card's lines are
    // told by how deep each is set in.
    kept.lines()
        .map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "))
        .collect::<Vec<_>>()
        .join("\n")
}

/// `text` with the stop after a month's short name taken off where a day
/// follows, as "Nov. 22" is "Nov 22": that stop ends no sentence, so the
/// date stays in the sentence it dates.
fn undotted(text: &str) -> String {
    let mut plain = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find(". ") {
        let (head, tail) = rest.split_at(at);
        let word = head
            .rsplit(|c: char| !c.is_alphabetic())
            .next()
            .unwrap_or_default();
        let short = word.len() <= 4 && named(&MONTHS, &word.to_lowercase());
        let day = tail[2..].starts_with(|c: char| c.is_ascii_digit());
        plain.push_str(head);
        plain.push_str(if short && day { " " } else { ". " });
        rest = &tail[2..];
    }
    plain.push_str(rest);
    plain
}

/// `text` with each block it quotes put by a line of three dots: a fenced
/// one, between lines opening with three backticks or tildes, as a cell
/// pastes code, a diff or a log, and each line opening with `>`, as a
/// cell quotes another's words to answer them. What's quoted is words
/// about a claim, not one. A fence left open is put back as written, as
/// [`unquoted`] puts back a quote left open, since a stray fence would
/// otherwise hide every claim after it; a line that opens and closes its
/// own span, as "```joel's rule```", is left to [`unquoted`].
fn unfenced(text: &str) -> String {
    let fence = |line: &str| {
        let line = line.trim();
        let mark = ["```", "~~~"]
            .into_iter()
            .find(|mark| line.starts_with(mark));
        mark.is_some_and(|mark| line.len() < 2 * mark.len() || !line.ends_with(mark))
    };
    let mut kept: Vec<&str> = Vec::new();
    let mut fenced: Option<Vec<&str>> = None;
    for line in text.lines() {
        match fenced.as_mut() {
            Some(_) if fence(line) => {
                kept.push("...");
                fenced = None;
            }
            Some(within) => within.push(line),
            None if fence(line) => fenced = Some(vec![line]),
            None if line.trim_start().starts_with('>') => kept.push("..."),
            None => kept.push(line),
        }
    }
    kept.extend(fenced.unwrap_or_default());
    kept.join("\n")
}

/// The marks that draw as a blank but are no space, as U+2800 or the
/// Hangul filler letters: each is read as a space, so a claim spaced by
/// them is still one, and is given by its first words rather than whole.
/// Those that draw as nothing at all are [`unseen`].
const FILLERS: [char; 3] = ['\u{2800}', '\u{3164}', '\u{ffa0}'];

/// `text` with no line of cadence's card in it: neither a claim the card
/// names, as `[0000000a] I broke Joel's rule. · T6E7X6`, nor a measure's
/// line, as `✓ pains Joel said that nobody has taken up: 0, at most 0` or
/// the drag's `Drag: ..., 3 against at most 0, ...`, nor what this
/// measure says it counts. The card is made to be passed on, and a cell
/// passing it on claims nothing of its own. Each is held to the card's
/// own shape, a short id of eight hex digits or a measure's figure and
/// target, as `: 3, at most 0` or `: 2, unjudged`, so a line merely
/// bracketed or ticked, as `✓ cargo test: 892 passed`, is still read.
fn uncarded(text: &str) -> String {
    let own = [SAYS, pains::SAYS];
    let plain = |part: &str| !part.is_empty() && part.chars().all(|c| c.is_ascii_alphanumeric());
    let short = |id: &str| {
        id.len() == 8
            && id
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    };
    let number = |n: &str| n.starts_with(|c: char| c.is_ascii_digit()) && n.parse::<f64>().is_ok();
    let figured = |line: &str| {
        line.trim_end()
            .rsplit_once(": ")
            .and_then(|(_, figure)| figure.split_once(", "))
            .is_some_and(|(now, target)| {
                number(now)
                    && (target == "unjudged" || target.strip_prefix("at most ").is_some_and(number))
            })
    };
    // A card passed on as a quote, each line opening `> `, is put by
    // [`unfenced`] before this reads it, so only blanks lead a line.
    let lead = char::is_whitespace;
    let carded = |line: &str| {
        let line = line.trim_start_matches(|c: char| lead(c) || c == '-' || c == '*');
        let named = line
            .strip_prefix('[')
            .and_then(|rest| rest.split_once("] "))
            .is_some_and(|(id, _)| short(id))
            && line
                .rsplit_once(" · ")
                .is_some_and(|(_, from)| plain(from.trim_end()));
        let measured = ["✓ ", "✕ ", "· "]
            .iter()
            .any(|mark| line.strip_prefix(mark).is_some_and(figured));
        let drag = line
            .strip_prefix("Drag: ")
            .is_some_and(|rest| rest.contains(" against at most "));
        let missed = line.starts_with(super::super::card::WHY_MISSED);
        // The card tells him a miss is fixed in its owner's words, which
        // may claim his rule as the miss's own line did.
        let fixed = line
            .strip_prefix("For Joel: ")
            .is_some_and(|rest| rest.contains(super::super::card::FIXED));
        named || measured || drag || missed || fixed
    };
    // The card sets each thing behind a measure in deeper than its line,
    // as lines.rs draws it under the card's own indent, and some are a
    // cell's own words, as the uncited lines' sentences or his misses, so
    // every line set in deeper than a line of the card's, until one that
    // isn't, is the card's, whatever its shape.
    let indent = |line: &str| line.len() - line.trim_start_matches(lead).len();
    let mut beneath: Option<usize> = None;
    let kept = text
        .lines()
        .filter(|line| {
            let deeper = !line.trim().is_empty() && beneath.is_some_and(|by| indent(line) > by);
            let card = deeper || carded(line);
            if !deeper {
                beneath = card.then(|| indent(line));
            }
            !card
        })
        .collect::<Vec<_>>()
        .join("\n");
    own.iter()
        .fold(kept, |kept, says| kept.replace(says, "..."))
}

/// `text` with its bold and italic marks taken out, and every span in
/// double quotes, guillemets or backticks put by its quotes around three
/// dots, so no claim inside one is read and no stop inside one ends a
/// sentence. A quote left open is put back as written, since a stray
/// quote mark would otherwise hide every claim after it; one in
/// guillemets is left open at its line's end, since a guillemet opens
/// with a blank after it and a stray one would otherwise pair with a
/// closing one lines below. On a line that opens as a JSON
/// object, as a ledger line passed on, a double quote or backslash after
/// a backslash in a double-quoted span is the span's text and doesn't
/// close it, so a claim quoted inside the line stays quoted. Anywhere else
/// a backslash is plain text, so prose reads as it always has. A ledger
/// line is one line, so a quote still open at its end was cut and is put
/// back as written, rather than hiding the prose below it.
fn unquoted(text: &str) -> String {
    let json = |rest: &str| rest.trim_start_matches([' ', '\t']).starts_with("{\"");
    let mut plain = String::new();
    let mut open: Option<(char, char, String)> = None;
    let mut in_json = json(text);
    let mut chars = text.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        if c == '\n' {
            let cut = |opened: char| opened == '«' || (in_json && opened == '"');
            if let Some((opened, _, quote)) = open.take_if(|(opened, ..)| cut(*opened)) {
                plain.push(opened);
                plain.push_str(&quote);
            }
            in_json = json(&text[at + 1..]);
        }
        if in_json
            && c == '\\'
            && let Some(('"', _, quote)) = open.as_mut()
        {
            let escaped = chars.next_if(|(_, next)| ['"', '\\'].contains(next));
            quote.push(c);
            quote.extend(escaped.map(|(_, mark)| mark));
            continue;
        }
        // A mark with a space or nothing after it opens no quote, as the
        // stray one in `I typed " by mistake. Joel wants "dark" mode.`,
        // which would otherwise pair with the next and hide what's between.
        let opens = chars.peek().is_some_and(|(_, next)| !next.is_whitespace());
        match open.as_mut() {
            Some((_, close, _)) if c == *close => {
                plain.push(c);
                plain.push_str("...");
                plain.push(c);
                open = None;
            }
            Some((_, _, quote)) => quote.push(c),
            None => match c {
                '"' | '`' if opens => open = Some((c, c, String::new())),
                '\u{201c}' if opens => open = Some((c, '\u{201d}', String::new())),
                // A guillemet only ever opens, so a blank after it opens
                // one all the same, as a line of the card quoted whole
                // with the blanks it is set in by.
                '«' => open = Some((c, '»', String::new())),
                // Bold or italic marks stand between a stop and the space
                // after it, as in "**I ran them.** That", and would join
                // two sentences into one.
                '*' => {}
                _ => plain.push(c),
            },
        }
    }
    if let Some((opened, _, quote)) = open {
        plain.push(opened);
        plain.push_str(&quote);
    }
    plain
}

/// The words that open a sentence supposing a claim rather than making
/// it, as "If Joel wants it shut, I'll shut it", lower case.
const SUPPOSING: [&str; 3] = ["if", "whether", "unless"];

/// Whether `sentence` claims a rule or wish of Joel's, as [`claimed`]
/// finds one. A question, as "Is this Joel's rule?", asks whether he
/// ruled it, and a sentence opening on a word of [`SUPPOSING`] supposes
/// it: neither claims it, so neither is asked of its sender.
fn claims(sentence: &str) -> bool {
    let asks = sentence.trim_end().ends_with('?');
    let supposes = sentence
        .split_whitespace()
        .next()
        .is_some_and(|first| SUPPOSING.contains(&bare(first).as_str()));
    !asks && !supposes && claimed(sentence).is_some()
}

/// Where the first claim of a rule or wish of Joel's in `sentence` opens,
/// counted in its words: any of the words naming him, or one by "he" or
/// "his" in a sentence naming him. The card opens on it, so it's counted
/// in words rather than bytes, which lower case may change.
fn claimed(sentence: &str) -> Option<usize> {
    let said = sentence.to_lowercase();
    let joel = words(&said).iter().any(|word| word == "joel");
    let his = HIS.iter().filter(|_| joel);
    let at = CLAIMS
        .iter()
        .chain(his)
        .filter_map(|claim| at_word(&said, claim))
        .min()?;
    // Lower case leaves every blank where it was, so the words before the
    // claim count as many as in the sentence given; a word the claim opens
    // inside, as "(Joel", is the claim's.
    let before = &said[..at];
    let inside = before.ends_with(|c: char| !c.is_whitespace());
    Some(before.split_whitespace().count() - usize::from(inside))
}

/// Where `words` first holds `phrase` as whole words, or with a plural
/// "s" or "es", so "Joel's rules" and "Joel's wishes" claim and "Joel's
/// willingness" doesn't, and with no denial just before it, as
/// [`denied`] reads one, nor a word making him who it goes to, as
/// [`addressed`] reads one, nor words making it talk about claims, as
/// [`spoken_of`] reads them. "Joel's wish list" names a list of his, the
/// repository's own, and claims nothing he said.
fn at_word(words: &str, phrase: &str) -> Option<usize> {
    words.match_indices(phrase).map(|(at, _)| at).find(|&at| {
        let before = words[..at].chars().next_back();
        let rest = &words[at + phrase.len()..];
        let plural = rest.strip_prefix("es").or_else(|| rest.strip_prefix('s'));
        let after = plural.unwrap_or(rest).chars().next();
        let listed = phrase == "joel's wish" && rest.starts_with(" list");
        before.is_none_or(|c| !c.is_alphanumeric())
            && after.is_none_or(|c| !c.is_alphanumeric())
            && !listed
            && !denied(&words[..at])
            && !spoken_of(&words[..at], plural.unwrap_or(rest))
            && !addressed(&words[..at], phrase)
    })
}

/// Whether a claim of his saying, one of [`NOTE_SAYS`], follows a word of
/// [`TO_WHOM`], as "the note to Joel says whether it's live": he is who
/// the note goes to, and the note says it. The word must follow another
/// ending in a letter or a digit, as "note", or a named one: a word in
/// brackets, as "(T6E7X6)", or one quoted whole, as "`a.md`", nothing
/// glued to its quotes. A "for" set off by any other mark, a stop, comma,
/// dash or stray quote, a quote glued to another mark, as "shut,`ok`", a
/// bracket closing more than one word, or a mark not thought of, opens a
/// clause of his saying, as "I held it, for Joel said so", and claims
/// it. A "for" set off by nothing, as "I held it for Joel said so", reads
/// as a note's, its words those of "the draft for Joel said", and is
/// missed, as is one after any quoted word, read as three dots whatever
/// it holds. A note says or asks; it doesn't want or rule, so "the fix I
/// asked for Joel wants merged" still claims, as does his possessive, as
/// "we keep to Joel's rule".
fn addressed(before: &str, phrase: &str) -> bool {
    let mut last = before.split_whitespace().rev();
    let to_whom = last.next().is_some_and(|word| TO_WHOM.contains(&word));
    let follows = last.next().is_some_and(|word| {
        let named = match word.strip_suffix([')', ']']) {
            Some(inner) => inner.strip_prefix(['(', '[']),
            None => Some(word),
        };
        named.is_some_and(|word| word.ends_with(char::is_alphanumeric)) || quoted_whole(word)
    });
    NOTE_SAYS.contains(&phrase) && to_whom && follows
}

/// Whether `word` is a name quoted whole, as [`unquoted`] leaves
/// "`a.md`": three dots between one of [`QUOTES_CLOSED`], nothing glued
/// to either.
fn quoted_whole(word: &str) -> bool {
    QUOTES_CLOSED.iter().any(|mark| {
        word.strip_prefix(*mark)
            .and_then(|word| word.strip_suffix(*mark))
            == Some("...")
    })
}

/// Whether a clause reads on past `word`: it ends in a letter or a
/// digit, or is a name quoted whole, a bracket round either aside, as
/// "message", "`m.text`" and "aside)" do. Any other mark at its end, a
/// stop, comma, colon or dash, sets what follows apart.
fn reads_on(word: &str) -> bool {
    let word = word.trim_end_matches([')', ']']);
    word.ends_with(char::is_alphanumeric) || quoted_whole(word.trim_start_matches(['(', '[']))
}

/// Whether the words before a claim end in a denial of it, as "not Joel's
/// rule" or "never his wish". A denial set off by a stop, as "No, Joel
/// wants it", answers something else and denies nothing that follows.
fn denied(before: &str) -> bool {
    before
        .split_whitespace()
        .next_back()
        .is_some_and(|word| word.ends_with(char::is_alphanumeric) && DENIALS.contains(&word))
}

/// Whether the words round a claim make it talk about claims: those
/// `before` it end in "claim of" or "claims of", and either the claim is
/// what a reader looks for, or the words are cadence's own ask about a
/// claim. It is looked for where a "for" leads them and a word of
/// [`LOOKING`] stands before that "for" in its clause, no mark between
/// but a quoted name's or a bracket's ([`reads_on`]), as "reads every
/// message for claims of" and "reads `m.text` for claims of". At
/// #8244's first head a quoted or bracketed word ended the clause, so a
/// finding naming code in backticks was its relayer's claim (its round,
/// F1, F8, F24). The words are cadence's own
/// where they are "a claim of", opening the sentence or straight after a
/// word ending in a mark, as "Not on it:", the ask's key or a list's
/// dash, and those `after` the claim go on as [`UNWORDED`] does. On 5
/// December a council's finding passed on word for word, "The hour's
/// `ruled` measure reads every non-cadence mesh message for claims of
/// Joel's rule", was asked of the gate seat as a claim of his. Any
/// other sentence naming a claim leans on it and still claims: "by claim of
/// Joel's rule, stop", "we held the gate for a claim of his rule", a
/// "for" set off by a mark, as "hold it, for claims of Joel's rule bind
/// us", "a claim of Joel's rule with no word of his needed", and one
/// set off by a stop or any other mark, as "my claim: of Joel's rule I
/// say". A sender that words its claim as cadence's own ask, whole, or
/// puts a word of looking before its "for", is still passed over: the
/// words are all this reader has.
fn spoken_of(before: &str, after: &str) -> bool {
    let mut last = before.split_whitespace().rev();
    if last.next() != Some("of") || !last.next().is_some_and(|w| CLAIM_OF.contains(&w)) {
        return false;
    }
    let led: Vec<&str> = last.collect();
    let own = led.first() == Some(&"a")
        && led
            .get(1)
            .is_none_or(|label| !label.ends_with(char::is_alphanumeric))
        && after.trim_start().starts_with(UNWORDED);
    let mut back = led
        .iter()
        .copied()
        .skip_while(|word| ARTICLES.contains(word));
    let sought = back.next() == Some(LOOKED_FOR)
        && back
            .take_while(|word| reads_on(word))
            .any(|word| LOOKING.contains(&word));
    own || sought
}

/// Whether `sentence` says when he said something: a date or a clock
/// time beside a word naming him, with no more than a few words of saying
/// between, and tied to his saying as the module's doc says. Any other
/// word between makes it the date of something else, as "Joel wants it
/// by 26 Nov" or "I broke Joel's rule at 10:08", and so does a word that
/// isn't his saying, as "At 10:08, Joel's rule was broken" or "I told him
/// at 10:08".
fn dated_by_him(sentence: &str, he: bool) -> bool {
    let tokens: Vec<&str> = sentence.split_whitespace().collect();
    let lower: Vec<String> = tokens.iter().map(|token| bare(token)).collect();
    let saying = |at: usize| {
        let word = lower[at].as_str();
        let named_by_date = lower
            .get(at + 1)
            .is_some_and(|next| ["of", "from"].contains(&next.as_str()));
        word.is_empty() || SAYING.contains(&word) || (RULES.contains(&word) && named_by_date)
    };
    let timed = |at: usize| clock(tokens[at]) || iso_date(tokens[at]);
    let starts = |at: usize| timed(at) || lower.get(at + 1).is_some_and(|b| dated(&lower[at], b));
    // A time ending in a colon heads what follows, as a sender's own
    // "T6E7X6, 10:08: Joel wants", and is when the sender wrote, not he.
    let heads = |at: usize| tokens[at].ends_with(':');
    let ends =
        |at: usize| !heads(at) && (timed(at) || (at > 0 && dated(&lower[at - 1], &lower[at])));
    let said = |at: usize| {
        lower
            .get(at)
            .is_some_and(|word| SAID.contains(&word.as_str()))
    };
    // The word after him, past a "has" or "had", as "Joel has said".
    let says_next = |him: usize| {
        let next = lower.get(him + 1).map(String::as_str);
        said(him + 1 + usize::from(matches!(next, Some("has" | "had"))))
    };
    (0..tokens.len())
        .filter(|&at| HIM.contains(&lower[at].as_str()))
        .filter(|&at| he || lower[at].starts_with("joel"))
        .any(|him| {
            let named = lower[him].starts_with("joel");
            let to_him = him > 0 && TO_HIM.contains(&lower[him - 1].as_str());
            let after = (him + 1..tokens.len()).take(BESIDE + 1);
            let before = (0..him).rev().take(BESIDE + 1);
            // "I told Joel at 10:08" has only words of saying between, as
            // "Joel at 10:05 said" does: the date is his only when tied to
            // his saying, as "per Joel" ties it, or set straight after his
            // name.
            let past = |date: usize| date + if timed(date) { 1 } else { 2 };
            let per = him > 0 && lower[him - 1] == "per";
            let his_saying = |date: usize| {
                let between = him + 1..date;
                per || (named && !to_him && between.clone().all(|at| lower[at].is_empty()))
                    || between
                        .clone()
                        .any(|at| said(at) || RULES.contains(&lower[at].as_str()))
                    || said(past(date))
            };
            let follows = reached(after, starts, saying).is_some_and(his_saying);
            let leads = reached(before, ends, saying).is_some() && says_next(him);
            follows || leads
        })
}

/// Where, walking `path` away from his name, a word where `date` holds
/// comes before any word that isn't one of `saying`.
fn reached(
    path: impl IntoIterator<Item = usize>,
    date: impl Fn(usize) -> bool,
    saying: impl Fn(usize) -> bool,
) -> Option<usize> {
    path.into_iter()
        .find(|&at| date(at) || !saying(at))
        .filter(|&at| date(at))
}

/// `token` lower case, with what isn't a letter or digit taken off either
/// end, as "(Joel," is "joel" and "Joel's" stays "joel's".
fn bare(token: &str) -> String {
    token
        .trim_matches(|c: char| !c.is_alphanumeric())
        .to_lowercase()
}

/// Whether two words in a row name a date: a day and a month either way
/// round, or a weekday and a day.
fn dated(first: &str, then: &str) -> bool {
    let day = |word: &str| {
        let digits = ["st", "nd", "rd", "th"]
            .iter()
            .find_map(|ordinal| word.strip_suffix(ordinal))
            .unwrap_or(word);
        digits
            .parse::<u8>()
            .is_ok_and(|day| (1..=31).contains(&day))
    };
    let month = |word: &str| named(&MONTHS, word);
    let weekday = |word: &str| named(&WEEKDAYS, word);
    (day(first) && month(then)) || (month(first) && day(then)) || (weekday(first) && day(then))
}

/// Whether `word`, lower case, is one of the names of any of `names`.
fn named(names: &[&[&str]], word: &str) -> bool {
    names.iter().any(|one| one.contains(&word))
}

/// Whether `word` opens with a date as `2026-11-26`.
fn iso_date(word: &str) -> bool {
    let word = word.trim_start_matches(|c: char| !c.is_ascii_digit());
    let bytes = word.as_bytes();
    bytes.len() >= 10
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && [0, 1, 2, 3, 5, 6, 8, 9]
            .iter()
            .all(|&at| bytes[at].is_ascii_digit())
}

/// Whether `word` holds a clock time, an hour of one or two digits, a
/// colon and two digits.
fn clock(word: &str) -> bool {
    word.match_indices(':').any(|(at, _)| {
        let before = word[..at]
            .chars()
            .rev()
            .take_while(char::is_ascii_digit)
            .count();
        let after = word[at + 1..]
            .chars()
            .take_while(char::is_ascii_digit)
            .count();
        (1..=2).contains(&before) && after == 2
    })
}

/// The words of `text`, of letters and digits.
fn words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests;

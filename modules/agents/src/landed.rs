//! What pi's sessions landed, as Agents' Landed lists it, worked out here
//! rather than in the launcher, which only shows what it's given (Joel,
//! 2026-11-10: "the daemons need to be the data layer"): each landing
//! worth Joel's reading, newest first, by the session that landed it, and
//! whether he has read it. What Landed.js worked out of the node's
//! records at each change is worked out once here.
//!
//! - A landing outlives its session: the harness keeps each 30 days,
//!   which the realm's node serves as its `landing` kind. A session still
//!   running may carry landings from before the harness kept them, each
//!   taken once.
//! - One is worth reading when it's a change merged, or says what Joel
//!   should try; a plan item ticked is its own progress, 27 of the 77
//!   landings on 2026-11-07, so it's left out unless it says what to try.
//! - A review a session approved for him is a landing too, with one
//!   field more (approval.rs): worth reading whatever its ref, never
//!   waiting in To Try, its record carrying the one ask that takes the
//!   review back, and the saying that answers that ask held in place of
//!   any earlier one.
//! - A post a session made in his name is a landing too, with one field
//!   more (posted.rs): worth reading whatever its ref, never waiting in
//!   To Try, and one for all its session posted on a change, the saying
//!   said last held in place of any earlier and read anew, its key that
//!   saying's own.
//! - Each is kept by a key of its session's, its ref and when it landed,
//!   so the same change landed again reads anew, and which is how Joel's
//!   reading is kept, by the daemon, in a file of its own (`Reading`).
//! - One its own session withdrew says when (`withdrawn`), beside when
//!   he read it and never as that, and waits in To Try no more
//!   (withdrawn.rs).
//! - One whose session said it is of kind none, or said no kind since
//!   the daemon first knew to read that as none, asks him nothing
//!   whatever its line says: it says so (`quiet`) and waits in To Try
//!   no more, so To Try holds only what a session meant for it.
//! - Its order is its time, newest first, so a landing coming moves no
//!   other's record: two thousand of them were the realm's on 2026-11-11.
//! - How many landed each day, by Joel's own clock, is served beside them,
//!   so Landed's row says today's without the shell counting them all,
//!   and the days before today, newest first, which Landed lists a row
//!   for each of.
//! - Only those that landed within the last day are in Agents' place;
//!   each before is in its day's, `landed:2026-11-17:<key>`, told only to
//!   a watch naming that day, so the shell holds a day's landings, and
//!   makes their rows, only while Joel is in it (`landing_place`).
//! - Each landing's drawer is a record of its own (`DRAWER`), the landing
//!   naming it by its key, told only to a watch naming it, as the shell
//!   does for the drawers it's about to draw. The drawers were 1.3 MB of
//!   the shell's 3.1 MB of landings, held for 2,290 rows of which Joel
//!   reads a few (BXNMUC's heap study, 2026-11-13).
//! - Those waiting in For You's To Try, and those read since, for its
//!   History, are served as `TRY` records naming their landings, so For
//!   You reads the few rather than sifting all of them at each change.
//!
//! - They are made apart by who landed them, and made again only for
//!   those whose own sayings moved (`apart.rs`), each record shared by
//!   count with whoever holds the last set.
//!
//! Times go out as the harness wrote them, and the shell words them
//! (clock.rs).
//!
//! Long because its cases are most of it: each of what a landing, its
//! drawer and its try say is held to one, and the making is one pass
//! over the landings that splitting would make two files reading alike.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::hash::BuildHasher;
use std::io;
use std::path::Path;
use std::sync::{Mutex, PoisonError};

use serde_json::{Value, json};

use crate::approval;
use crate::back_to_try::Returns;
use crate::carried::{Carried, Lacks};
use crate::clock;
use crate::posted;
use crate::row::Words;
use crate::served::PLACE;
use crate::session::Session;

mod apart;

pub use apart::{Apart, From};

/// The kind of a landing's drawer, served apart from it.
pub const DRAWER: &str = "landed-drawer";

/// The kind of a landing For You holds, in To Try or in its History.
pub const TRY: &str = "try";

/// The key of the record saying how many landed each day.
pub fn days_key() -> String {
    format!("landed-days:{PLACE}")
}

/// The landings Joel has read, by key, and when, in milliseconds; none
/// where he read it before the shell kept when. Beside them, and never
/// among them, those the sessions that landed them withdrew, by key,
/// and when (withdrawn.rs): what he read says only what he did.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Reading {
    pub at: BTreeMap<String, Option<i64>>,
    pub withdrawn: BTreeMap<String, i64>,
    /// Since when, in milliseconds, a landing that says no kind of
    /// notice asks him nothing, as the harness reads one: when the
    /// daemon first started knowing it, so no landing said before then
    /// leaves To Try for it. None where it never has.
    pub quiet_from: Option<i64>,
}

/// What the daemon's file keeps the turn by ([`Reading::quiet_from`]).
const QUIET_FROM: &str = "quietFrom";

/// The keys the landings are served by, and the keys what's kept of
/// them stays kept by ([`landed`]'s second answer).
pub type Standing<'a> = (&'a HashSet<&'a str>, &'a HashSet<String>);

impl Reading {
    /// What `path` keeps, or nothing read when it isn't there or can't be
    /// read whole.
    pub fn read(path: &Path) -> Option<Self> {
        let said = fs::read(path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())?;
        let at = said["read"]
            .as_object()?
            .iter()
            .map(|(key, when)| (key.clone(), when.as_i64()))
            .collect();
        // None where the file is from before any was kept.
        let withdrawn = said["withdrawn"]
            .as_object()
            .into_iter()
            .flatten()
            .filter_map(|(key, when)| Some((key.clone(), when.as_i64()?)))
            .collect();
        Some(Self {
            at,
            withdrawn,
            quiet_from: said[QUIET_FROM].as_i64(),
        })
    }

    /// What a daemon starting at `now`, the clock's milliseconds as it
    /// gives them, takes up: what `path` keeps, else what the launcher
    /// kept under `shells`. The
    /// first start to find no turn kept turns at `now` and keeps that,
    /// so a landing of no kind said before this daemon knew to read it
    /// as asking nothing stays where it rose, and no later start moves
    /// the turn. One it can't keep is journalled and turns again at the
    /// next start, which leaves in To Try what was said between. What
    /// the daemon holds off To Try is kept beside `path` from here on
    /// (`back_to_try.rs`).
    pub fn starting(path: &Path, shells: &Path, now: u128) -> Self {
        Returns::keep_beside(path);
        Self::turned(path, shells, now)
    }

    /// That reading, with its turn kept: the start's own, apart from
    /// where the daemon keeps what it holds off.
    fn turned(path: &Path, shells: &Path, now: u128) -> Self {
        let mut kept = Self::read(path).unwrap_or_else(|| Self::from_shell(shells));
        if kept.quiet_from.is_none() {
            kept.quiet_from = Some(i64::try_from(now).unwrap_or(i64::MAX));
            if let Err(why) = kept.write(path) {
                eprintln!("agents: can't keep {}: {why}", path.display());
            }
        }
        kept
    }

    /// What the launcher kept of Joel's reading before the daemon did, in
    /// any of the shell's own folders under `shells`: its landings-read.json,
    /// `{keys, at}`. Read once, when the daemon has kept nothing yet, so
    /// no landing he had read comes back to For You.
    pub fn from_shell(shells: &Path) -> Self {
        let mut at = BTreeMap::new();
        for folder in fs::read_dir(shells).into_iter().flatten().flatten() {
            let Some(said) = fs::read(folder.path().join("landings-read.json"))
                .ok()
                .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
            else {
                continue;
            };
            for key in said["keys"].as_array().into_iter().flatten() {
                if let Some(key) = key.as_str() {
                    let when = said["at"][key].as_i64();
                    let kept: &mut Option<i64> = at.entry(key.to_owned()).or_default();
                    *kept = (*kept).max(when);
                }
            }
        }
        Self {
            at,
            withdrawn: BTreeMap::new(),
            quiet_from: None,
        }
    }

    /// Writes what's read to `path` whole, renamed into place, so a daemon
    /// started again reads it as it was.
    pub fn write(&self, path: &Path) -> io::Result<()> {
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        let writing = path.with_extension("json.new");
        let mut kept = json!({"read": self.at, "withdrawn": self.withdrawn});
        if let Some(from) = self.quiet_from {
            kept[QUIET_FROM] = json!(from);
        }
        fs::write(&writing, kept.to_string())?;
        fs::rename(&writing, path)
    }

    /// Joel reads at `now` those of `keys` a landing served has, and
    /// whether any is read that wasn't: one read before keeps its first
    /// time, and a key no landing has is no reading of his, so it is
    /// kept nowhere. Only as one is newly read is what's no longer
    /// `held` let go ([`Self::keep_only`]), so a key of nothing drops
    /// nothing either.
    pub fn mark(&mut self, keys: &[String], now: i64, (served, held): Standing) -> bool {
        let anew: Vec<&String> = keys
            .iter()
            .filter(|key| served.contains(key.as_str()) && !self.at.contains_key(*key))
            .collect();
        if anew.is_empty() {
            return false;
        }
        self.keep_only(held);
        for key in anew {
            self.at.insert(key.clone(), Some(now));
        }
        true
    }

    /// The sessions that landed those of `said` withdrew them, each by
    /// its landing's key and when, and whether any is kept that wasn't:
    /// only one of a landing `held`, listed or not, the first said of
    /// it standing, and none of it among what he read.
    pub fn withdraw(&mut self, said: &[(String, i64)], held: &HashSet<String>) -> bool {
        let anew: Vec<&(String, i64)> = said
            .iter()
            .filter(|(key, _)| held.contains(key) && !self.withdrawn.contains_key(key))
            .collect();
        if anew.is_empty() {
            return false;
        }
        self.keep_only(held);
        for (key, at) in anew {
            self.withdrawn.insert(key.clone(), *at);
        }
        true
    }

    /// Keeps of what he read, and of what was withdrawn, only what's
    /// still `held`, so what's kept never grows past what's there.
    fn keep_only(&mut self, held: &HashSet<String>) {
        self.at.retain(|key, _| held.contains(key));
        self.withdrawn.retain(|key, _| held.contains(key));
    }
}

/// The key of each landing among `records`, as it is served and read by.
pub fn served<'a>(records: impl IntoIterator<Item = &'a Value>) -> HashSet<&'a str> {
    records
        .into_iter()
        .filter(|one| one["kind"] == "landed")
        .filter_map(|one| one["landed"]["key"].as_str())
        .collect()
}

/// The key a landing `one` of the session going `by` is kept and read
/// by: who landed it, its ref and when it landed, as it said them.
pub(crate) fn key_by(by: &str, one: &Value) -> String {
    format!("{by} {} {}", text(one, "ref"), text(one, "at"))
}

/// A change as a landing names it, `repo#number`, never a quest
/// document's item, `PLAN-20261106-2ZPAI5#14`.
fn is_change(reference: &str) -> bool {
    let Some((repo, number)) = reference.rsplit_once('#') else {
        return false;
    };
    let named = !repo.is_empty()
        && repo
            .chars()
            .all(|one| one.is_ascii_alphanumeric() || matches!(one, '_' | '.' | '-'));
    let numbered = !number.is_empty() && number.bytes().all(|one| one.is_ascii_digit());
    named && numbered && !is_document(repo)
}

/// A quest document's id, `PLAN-20261106-2ZPAI5`.
fn is_document(name: &str) -> bool {
    let mut parts = name.split('-');
    let (Some(kind), Some(date), Some(id), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return false;
    };
    !kind.is_empty()
        && kind.bytes().all(|one| one.is_ascii_uppercase())
        && date.len() == 8
        && date.bytes().all(|one| one.is_ascii_digit())
        && id.len() == 6
        && id
            .bytes()
            .all(|one| one.is_ascii_digit() || one.is_ascii_uppercase())
}

fn text(one: &Value, field: &str) -> String {
    match &one[field] {
        Value::String(said) => said.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

/// Whether a landing is worth Joel's reading: a change merged, one that
/// says something to him, a review approved for him (approval.rs), or a
/// post made in his name (posted.rs).
fn worth_reading(one: &Value) -> bool {
    is_change(&text(one, "ref"))
        || !text(one, "person").is_empty()
        || approval::of(one).is_some()
        || post_of(one).is_some()
}

/// The post a landing says (posted.rs), none where it says an approval,
/// which is what it is served as then.
fn post_of(one: &Value) -> Option<Value> {
    posted::of(one).filter(|_| approval::of(one).is_none())
}

/// How far ahead of the clock a kept saying of a post may be dated and
/// still be ordered by its time: more than two machines' clocks part by.
const AHEAD_MS: i64 = 5 * 60 * 1000;

/// Where a saying of a landing was heard: kept of its session by the
/// node or the daemon's own file, or said by that session now, in its
/// presence.
#[derive(Clone, Copy, PartialEq)]
enum Heard {
    Kept,
    Now,
}

/// How far a saying of a landing stands among sayings of the same: an
/// approval's by how his taking it back went (approval.rs). A post's
/// first by whether its session says it now, since it says one landing
/// for all it posted on a change, anew at each post, and a presence
/// holds one saying a ref, so what it says now is the last whatever any
/// clock says; and what is kept of it by when it was said. A kept one
/// dated further ahead of `now` than a clock runs stands as one that
/// says no time until the clock nears its date,
/// so a date far ahead hides nothing meanwhile, and where its session
/// no longer says the landing one dated a little ahead holds its place
/// from then until a later one is.
fn stood(one: &Value, now: i64, heard: Heard) -> (u8, i64) {
    match post_of(one) {
        Some(_) => {
            let at = clock::ms_of(&one["at"]).unwrap_or(0);
            (
                u8::from(heard == Heard::Now),
                if at > now + AHEAD_MS { 0 } else { at },
            )
        }
        None => approval::stands(one),
    }
}

/// Whether a landing's line for Joel asks him to try something, so it
/// waits in For You's To Try and is named by it: one naming something
/// for him to do (`acts`), but not one with a part opening with
/// "Nothing", as "Nothing to try", "Nothing changes on screen" and "Core
/// refuses it now; nothing to try" do (VKCF3Z, 2026-11-11), 648 lines
/// opening so and 132 more saying it after what landed, of 1,529 on
/// 2026-11-11. A part saying "but" or "else" still asks, as "nothing
/// looks different, but Return pastes at once" does, the one line of
/// them asking him anything. Read from the words until the harness says
/// it of a landing itself.
fn tries(line: &str) -> bool {
    let says_nothing = |part: &str| {
        let mut words = part
            .split(|letter: char| !letter.is_alphabetic())
            .filter(|word| !word.is_empty());
        words
            .next()
            .is_some_and(|first| first.eq_ignore_ascii_case("nothing"))
            && !words
                .any(|word| word.eq_ignore_ascii_case("but") || word.eq_ignore_ascii_case("else"))
    };
    !line.trim().is_empty()
        && !line.split(['.', ';', ':', '?', '!']).any(says_nothing)
        && acts(line)
}

/// The verbs a part of a line opens with when it asks Joel to do
/// something, as "Open Machine › Heat", "After the next switch, open
/// Agents" or "Try clock-follows in a terminal" do. Of the 122 lines
/// landed on 2026-11-13 (UTC) that asked something before this was read,
/// 70 named nothing for him to do, as "Terminal sessions held by mycelium
/// now let go about 25 ms after their program ends" doesn't, and To Try
/// was those to sift
/// (Joel, 2026-11-13: "hard to see what matters most"); they stay in
/// Landed. A line written to the rule of 2026-11-13 (WCJQSG, ecd3b7c2)
/// opens with one.
const ACTS: [&str; 40] = [
    "ask", "call", "change", "check", "choose", "click", "close", "copy", "dictate", "drag",
    "find", "give", "go", "hold", "join", "launch", "listen", "look", "move", "open", "paste",
    "pick", "play", "plug", "press", "put", "read", "reboot", "reopen", "run", "say", "scroll",
    "select", "send", "speak", "start", "step", "talk", "try", "type",
];

/// What a statement puts between an act's name and the verb said of it, as
/// "Reopen Them All no longer puts a window back" does.
const ADVERBS: [&str; 6] = ["also", "always", "never", "no", "now", "still"];

/// What a statement says straight after an act's name, as "Put It Off is
/// on d in every list" does.
const HELPERS: [&str; 8] = [
    "can", "doesn't", "has", "is", "isn't", "was", "will", "won't",
];

/// The acts that take a whole clause as what they ask, as "Check Agents
/// still lists a session" does, so what follows a name there is the order.
const CLAUSED: [&str; 7] = ["ask", "check", "find", "look", "read", "say", "try"];

/// Whether `line` names something for Joel to do: a part of it, between
/// its stops and commas or after an "and" or "then", asks (`asks`), and
/// a part inside its sentence is no list's item and no aside's end
/// (`beside`).
fn acts(line: &str) -> bool {
    line.split(['.', ';', ':', '?', '!']).any(|sentence| {
        sentence
            .split(',')
            .flat_map(|part| part.split(" and ").flat_map(|part| part.split(" then ")))
            .enumerate()
            .any(|(at, part)| asks(part, at == 0) && (at == 0 || !beside(part)))
    })
}

/// Whether a part inside a sentence is one of a list or the end of an
/// aside, which ask nothing: its second word is "or", or a bracket closes
/// after its first word. Two of the sixteen lines in his To Try at 11:45
/// UTC on 2026-12-12 were these: "A merge, close or comment a session
/// holds for your word now shows as a row" and "the same call asked again
/// while another ask of its kind stands (a look under it, say) rings".
fn beside(part: &str) -> bool {
    let listed = worded(part)
        .nth(1)
        .is_some_and(|next| next.eq_ignore_ascii_case("or"));
    let aside = part
        .find(')')
        .is_some_and(|close| worded(&part[..close]).count() < 2);
    listed || aside
}

/// The words of a part of a line, an apostrophe kept inside one.
fn worded(part: &str) -> impl Iterator<Item = &str> {
    part.split(|letter: char| !letter.is_alphabetic() && letter != '\'')
        .filter(|word| !word.is_empty())
}

/// Whether `word` is one of `list`, in either case.
fn among(word: &str, list: &[&str]) -> bool {
    list.iter().any(|one| word.eq_ignore_ascii_case(one))
}

/// Whether `words` open with an act's name and go on to say what the act
/// does: after its capitals comes one of `HELPERS`, or one of `ADVERBS`
/// and then a verb said of the act, which ends in an s, as "Reopen Them
/// All no longer puts a window back" does, the third of the lines that
/// asked nothing that day. An order goes on otherwise, as "Open Agents
/// now to see the row" and "Press Ctrl+V across two cells" do; and one
/// opening with an act of `CLAUSED` asks whatever its clause says.
fn says_of_an_act(words: &[&str]) -> bool {
    let mut after = words
        .iter()
        .skip_while(|word| word.starts_with(char::is_uppercase));
    let (Some(first), Some(next)) = (words.first(), after.next()) else {
        return false;
    };
    if among(first, &CLAUSED) {
        return false;
    }
    among(next, &HELPERS)
        || (among(next, &ADVERBS)
            && after
                .find(|word| !word.eq_ignore_ascii_case("longer"))
                .is_some_and(|verb| verb.len() > 3 && verb.ends_with('s')))
}

/// Whether a part of a sentence asks Joel to do something: it opens,
/// after a "but", with one of `ACTS`. Not where all it says is to do
/// nothing, in three words at most, as "Read nothing new" does, which
/// stood in To Try on 2026-12-12 over a change to notes alone; a longer
/// one asks, as "Check nothing flickers as it opens" does. Inside its
/// sentence (`opens` false) a part written wholly in capitals names a
/// thing and asks nothing, as "with Deal With It, Go To and Put It Off"
/// names three acts of a row, a line that stood in To Try the same day;
/// one with a word written small asks, as "Go To a session" does. Nor
/// where it opens with an act's name and says what the act does
/// (`says_of_an_act`).
fn asks(part: &str, opens: bool) -> bool {
    let words: Vec<&str> = worded(part)
        .skip_while(|word| word.eq_ignore_ascii_case("but"))
        .collect();
    let Some(first) = words.first() else {
        return false;
    };
    let idle = words.len() <= 3
        && words
            .get(1)
            .is_some_and(|next| next.eq_ignore_ascii_case("nothing"));
    ACTS.iter().any(|act| first.eq_ignore_ascii_case(act))
        && !idle
        && !says_of_an_act(&words)
        && (opens
            || words
                .iter()
                .any(|word| word.starts_with(char::is_lowercase)))
}

/// A line's first sentence, its stop kept, or given one where the line
/// has none, since a name is a whole sentence with its stop or Title Case
/// (VKCF3Z, 2026-11-13); and what follows it. A stop ends one only before
/// a space or the line's end, so one in "core.nix" doesn't.
fn first_sentence(line: &str) -> (String, &str) {
    let line = line.trim();
    let ends = line.char_indices().find(|&(at, letter)| {
        matches!(letter, '.' | '?' | '!')
            && line[at + letter.len_utf8()..]
                .chars()
                .next()
                .is_none_or(char::is_whitespace)
    });
    match ends {
        Some((at, letter)) => (
            line[..at + letter.len_utf8()].to_owned(),
            line[at + letter.len_utf8()..].trim_start(),
        ),
        None => (format!("{line}."), ""),
    }
}

/// How long a landing asking Joel to try something waits in To Try, from
/// when it landed: past it, it's still in Landed, but no longer counted
/// as waiting on him. On 2026-11-11, 778 unread landings asked him to try
/// something "after the next switch", from as far back as 8 Nov, and
/// nobody tries 778 things; an ask he took too long on should go (Joel,
/// 2026-11-11: "if it is no longer applicable because i took too long
/// and things have changed, it should disappear"). A day holds about 50.
/// It's weighed each time the rows are made, and they're made again as
/// the day of one ends (`Inputs::landed_due`).
pub(crate) const TRY_FOR_MS: i64 = 24 * 60 * 60 * 1000;

/// The times after `now`, in ms, at which a landing as said reads
/// otherwise though nothing moved: as it leaves the day it asks for,
/// and, a post dated further ahead than a clock runs, as the clock
/// nears its date ([`stood`]). Nothing else Landed is made from reads
/// the clock, so its records stand until the first of these comes.
pub(crate) fn turns(one: &Value, now: i64) -> impl Iterator<Item = i64> + use<> {
    let at = clock::ms_of(&one["at"]);
    let leaves = at.map(|at| at.saturating_add(TRY_FOR_MS));
    let nears = at
        .filter(|_| post_of(one).is_some())
        .map(|at| at.saturating_sub(AHEAD_MS));
    [leaves, nears]
        .into_iter()
        .flatten()
        .filter(move |turn| *turn > now)
}

/// What stands where its time would in what a post's sayings fold by.
const POSTS: &str = "posts";

/// The kinds of notice a landing's session may say it is (the harness's
/// `noticeKind`), by which the launcher places it; any other word is
/// no kind.
const NOTICE_KINDS: [&str; 3] = ["important", "interest", "none"];

/// Who landed a landing, as its row and drawer say it, and whether that
/// session `lives`, running or parked, so it can still be steered.
struct Lander {
    address: String,
    title: String,
    id: String,
    lives: bool,
}

impl Lander {
    fn of(session: Session) -> Self {
        Self {
            address: session.address().to_owned(),
            title: session.named().0,
            id: session.id().to_owned(),
            lives: true,
        }
    }

    /// One standing for a session that has ended, by its address and id.
    fn ended(one: &Value) -> Self {
        Self {
            address: text(one, "address"),
            title: String::new(),
            id: text(one, "session"),
            lives: false,
        }
    }

    /// What its landings are kept by: its id, else its address.
    fn by(&self) -> &str {
        if self.id.is_empty() {
            &self.address
        } else {
            &self.id
        }
    }

    /// The key a landing of this session's is read by, its id's, else its
    /// address's, as the launcher kept it.
    fn key_of(&self, one: &Value) -> String {
        key_by(self.by(), one)
    }

    /// What every saying of the landing `one` shares, by which they fold
    /// into one row (`list`): its key, and for a post one that names no
    /// time, since all its session posted on one change is one landing
    /// whenever said. The row is still read and spoken of by the key of
    /// the saying held, so a later post reads anew.
    fn folds_as(&self, one: &Value) -> String {
        match post_of(one) {
            Some(_) => format!("{} {} {POSTS}", self.by(), text(one, "ref")),
            None => self.key_of(one),
        }
    }
}

/// One landing, by the session that landed it.
fn landing(lander: &Lander, one: &Value, now: i64) -> (String, Option<i64>, Value) {
    let key = lander.key_of(one);
    let what = text(one, "what");
    let what = if what.is_empty() {
        text(one, "ref")
    } else {
        what
    };
    let person = text(one, "person");
    let at = clock::ms_of(&one["at"]);
    // A review approved for him asks him nothing, whatever its line
    // says: it is listed so he sees what was said in his name.
    let approval = approval::of(one);
    let asks = approval.is_none() && tries(&person);
    // Where Return goes: the page of the change it approved, which the
    // node's record of a landing keeps, ahead of a page its landing
    // names itself, else that page. No drawer draws either yet.
    let url = approval
        .as_ref()
        .and_then(approval::page)
        .map(str::to_owned)
        .or_else(|| Some(text(one, "url")).filter(|url| url.starts_with("https://")))
        .unwrap_or_default();
    // A post made in his name asks him nothing either, and Return opens
    // the change it was made on, ahead of a page its landing names.
    let post = post_of(one);
    let asks = asks && post.is_none();
    let url = post
        .as_ref()
        .and_then(posted::page)
        .map_or(url, str::to_owned);
    // Named by what it asks Joel to do, the line's first sentence, where
    // it asks anything, since that's what he scans To Try for; else by
    // what landed (VKCF3Z, c2d01d53). The same wherever it's listed, as
    // one thing has one name.
    let name = if asks {
        first_sentence(&person).0
    } else {
        what.clone()
    };
    let mut said = json!({
        "key": key,
        "at": text(one, "at"),
        "ref": text(one, "ref"),
        "name": name,
        "what": what,
        "person": person,
        "tries": asks && at.is_some_and(|at| now - at < TRY_FOR_MS),
        "url": url,
        "quest": text(one, "quest"),
        "repo": text(one, "repo"),
        "machine": text(one, "machine"),
        "session": {"address": lander.address, "title": lander.title, "id": lander.id},
    });
    // The one ask that takes the review back rides its record whole,
    // while it can be taken back, so the shell sends nothing it made.
    if let Some(approval) = approval {
        said["approval"] = approval::offered(&key, approval, lander.lives);
    }
    if let Some(post) = post {
        said["posted"] = post;
    }
    // Which of his kinds of notice it is, only where its session said
    // one of them: one that said none is placed as before.
    if let Some(kind) = one["noticeKind"]
        .as_str()
        .filter(|kind| NOTICE_KINDS.contains(kind))
    {
        said["noticeKind"] = json!(kind);
    }
    (key, at, said)
}

/// One landing as said, by its key, when it landed and as it's served.
type Listed = (String, Option<i64>, Value);

/// Where each landing is listed, by what its sayings fold by
/// ([`Lander::folds_as`]), none for one not worth Joel's reading, and
/// how far the saying held of it stands ([`stood`]).
type Placed = HashMap<String, (Option<usize>, (u8, i64))>;

/// The landings listed so far: each as it's served, where each is
/// placed, and the keys they are served by, which no two share. Beside
/// each, which saying heard first listed it, counted from the first
/// (`first`, of `heard` so far): two that landed at one time are
/// served in that order.
#[derive(Default)]
struct Listing {
    all: Vec<Listed>,
    first: Vec<usize>,
    heard: usize,
    placed: Placed,
    taken: HashSet<String>,
}

impl Listing {
    /// Lists `one` where it's worth Joel's reading: the first saying of
    /// a landing, and in its place a saying of the same that stands
    /// further ([`stood`]), since its session says the same landing
    /// again to answer his taking a review back or to say a later post,
    /// and the node, the daemon's own file and the presence may each
    /// hold another saying. One whose key another landing is served by
    /// already is left out, the first said holding the key: a post and
    /// an approval of one ref said at one time fold apart and would
    /// else be two rows of one key, of which every reader keeps one.
    fn list(&mut self, lander: &Lander, one: &Value, (now, heard): (i64, Heard)) {
        let nth = self.heard;
        self.heard += 1;
        let fold = lander.folds_as(one);
        let stands = stood(one, now, heard);
        let before = self.placed.get(&fold).copied();
        if before.is_some_and(|(_, before)| stands <= before) {
            return;
        }
        let held = before.and_then(|(at, _)| at);
        if held.is_none() && !worth_reading(one) {
            self.placed.insert(fold, (None, stands));
            return;
        }
        let said = landing(lander, one, now);
        let kept = held.is_some_and(|at| self.all[at].0 == said.0);
        if kept && said.2["posted"].is_object() {
            // The same saying of a post, heard again: the copy listed
            // first stays, the kept one where there is one, which names
            // the machine and quest a presence's own may leave out.
            self.placed.insert(fold, (held, stands));
            return;
        }
        if !kept && self.taken.contains(&said.0) {
            return;
        }
        self.taken.insert(said.0.clone());
        let at = if let Some(at) = held {
            if !kept {
                self.taken.remove(&self.all[at].0);
            }
            self.all[at] = said;
            at
        } else {
            self.all.push(said);
            self.first.push(nth);
            self.all.len() - 1
        };
        self.placed.insert(fold, (Some(at), stands));
    }

    /// The landings listed, each with which saying first listed it, and
    /// the keys what he read stays kept by: the key each is served by,
    /// and what one not listed folds by.
    fn held(self) -> (Vec<(usize, Listed)>, HashSet<String>) {
        let unlisted = self.placed.into_iter().filter(|(_, (at, _))| at.is_none());
        let mut held: HashSet<String> = unlisted.map(|(fold, _)| fold).collect();
        held.extend(self.all.iter().map(|(key, ..)| key.clone()));
        (self.first.into_iter().zip(self.all).collect(), held)
    }
}

/// A landing's `try` record, where it waits in To Try or was read since:
/// none of one its session withdrew that he never read, which waits on
/// him no more and is no reading of his for History.
fn tried(record: &Value) -> Option<Value> {
    let said = &record["landed"];
    let withdrawn_unread = said["withdrawn"].is_number() && said["read"].is_null();
    (said["tries"] == true && !said["read"].is_boolean() && !withdrawn_unread).then(|| {
        let mut waits = json!({"landing": record["key"], "read": said["read"]});
        if let Some(kind) = said.get("noticeKind") {
            waits["noticeKind"] = kind.clone();
        }
        json!({"key": format!("{TRY}:{PLACE}:{}", text(said, "key")), "kind": TRY,
            "order": record["order"], "try": waits})
    })
}

/// Journals what Landed's rows hold off To Try once each landing the
/// running system doesn't carry yet is held back (`held_for_switch`):
/// how many are kept `quiet` by their kind and how many are `untold`
/// for what couldn't be read, as either count changes; and each one
/// that comes back to To Try once held off it though the system
/// carried it (`back_to_try.rs`), those now `lacking` held against
/// the `tries` that wait. Said where the counts are whole, of every
/// landing and not only those a making made again (`apart.rs`).
pub(crate) fn held_off_said<'a>(
    (quiet, untold): (usize, usize),
    lacking: Option<BTreeMap<String, Lacks>>,
    tries: impl Iterator<Item = &'a Value>,
) {
    HeldOff::journal(quiet, untold);
    if let Some(lacking) = lacking {
        Returns::journal(lacking, tries);
    }
}

/// Holds back from To Try each landing in `records` that the running
/// system doesn't carry yet (carried.rs): it stays in Landed, named as
/// it will be, but waits for the switch that brings it, since a line
/// tried before then fails (WCJQSG, 2026-11-13). Its `try` record goes
/// too, so it isn't shown as coming either. Gives how many of them wait for
/// what the daemon couldn't read rather than for a switch it can name, and
/// what each lacks that is held though the system carries it, by its
/// key: none where nothing is told of the system's core, so what was
/// held before is held to have stayed so.
pub(crate) fn held_for_switch(
    records: &mut Vec<Value>,
    carried: &Carried,
) -> (usize, Option<BTreeMap<String, Lacks>>) {
    let mut waiting = HashSet::new();
    let mut untold = 0;
    let mut lacking = BTreeMap::new();
    for record in records.iter_mut() {
        if record["landed"]["tries"] == true && !carried.carries(&record["landed"]) {
            untold += usize::from(carried.untold(&record["landed"]));
            if let Some(lacks) = carried.lacks(&record["landed"]) {
                lacking.insert(text(record, "key"), lacks);
            }
            record["landed"]["tries"] = json!(false);
            waiting.insert(text(record, "key"));
        }
    }
    records.retain(|record| {
        record["try"]["landing"]
            .as_str()
            .is_none_or(|key| !waiting.contains(key))
    });
    (untold, carried.says_core().then_some(lacking))
}

/// How many landings in `records` are kept to Landed for their kind of
/// notice, though their line asks him to try something.
pub fn kept_quiet(records: &[Value]) -> usize {
    let quiet = |record: &&Value| record["kind"] == "landed" && record["landed"]["quiet"] == true;
    records.iter().filter(quiet).count()
}

/// Whether a landing said at `at` with the kind of notice `kind` asks
/// him nothing, whatever its line says: one its session said is of
/// kind none, and one that said no kind since the daemon turned
/// (`quiet_from`), which the harness reads as none too (its
/// notice-kind.ts: a landing left unmarked is one of kind none). On 18
/// December "Type /guards", merged saying none, rose into To Try.
fn asks_nothing(kind: Option<&str>, at: Option<i64>, quiet_from: Option<i64>) -> bool {
    match kind {
        Some(kind) => kind == "none",
        None => matches!((at, quiet_from), (Some(at), Some(from)) if at >= from),
    }
}

/// How many landings were last journalled as kept from To Try, each
/// way: none where that way was never said.
#[derive(Debug, Default)]
pub struct HeldOff {
    quiet: Option<usize>,
    untold: Option<usize>,
}

impl HeldOff {
    /// The journal's lines for `quiet` landings kept to Landed by their
    /// kind and `untold` held off for what couldn't be read.
    pub fn lines(&mut self, quiet: usize, untold: usize) -> Vec<String> {
        let mut lines = Vec::new();
        if self.quiet.replace(quiet) != Some(quiet) {
            lines.push(format!(
                "agents: landings said none or unmarked, kept to Landed: {quiet}"
            ));
        }
        if self.untold.replace(untold) != Some(untold) {
            lines.push(format!(
                "agents: a landing held off To Try, its harness or its files unread: {untold}"
            ));
        }
        lines
    }

    /// Journals those lines for the daemon's own rows, against what it
    /// last journalled, so the hour at home can count what each rule
    /// holds off without a line each time the rows are made.
    pub fn journal(quiet: usize, untold: usize) {
        static SAID: Mutex<HeldOff> = Mutex::new(HeldOff {
            quiet: None,
            untold: None,
        });
        let mut said = SAID.lock().unwrap_or_else(PoisonError::into_inner);
        for line in said.lines(quiet, untold) {
            eprintln!("{line}");
        }
    }
}

/// Gives each landing in `records` its drawer, the same in Landed and in
/// For You, as the shell once worked out for itself (Landed.js): who
/// landed it and that it's a landing as its eyebrow; what landed as its
/// title; when it landed, its repository and machine as facts; what to
/// try as its words, since a sentence never fits beside the row (VKCF3Z,
/// 2026-11-10). Who landed it is named as Agents names it elsewhere, by
/// its session's title, else, for a session ended, by the title of the
/// quest it landed for (`titles`, by the quest's id), never by an
/// address; its ref and its quest's id are nerdy bits, folded away
/// where y copies them, since no identifier stands among what Joel
/// reads (VKCF3Z, 2026-11-12). Its time goes out for the shell to word,
/// and so does since when the machine has had it, where the switch that
/// brought it is told (`carried`), since a landing is only
/// worth trying once it runs. Each drawer is a record of its own,
/// `landed-drawer:agents:<key>`, its landing naming it by that key in
/// `drawer`.
pub fn drawn<S: BuildHasher>(
    records: &mut Vec<Value>,
    worded: (&Words, &dyn Fn(&str) -> String),
    titles: &HashMap<&str, &str, S>,
    carried: &Carried,
) {
    let mut apart = Vec::new();
    for record in records.iter_mut().filter(|one| one["kind"] == "landed") {
        let key = format!("{DRAWER}:{PLACE}:{}", text(&record["landed"], "key"));
        let drawer = drawer(&record["landed"], worded, titles, carried);
        record["landed"]["drawer"] = json!(key);
        apart.push(json!({"key": key, "kind": DRAWER, "drawer": drawer}));
    }
    records.extend(apart);
}

/// A landing's drawer, in `words`, the machine it landed from said as
/// `called` says one (called.rs).
fn drawer<S: BuildHasher>(
    one: &Value,
    (words, called): (&Words, &dyn Fn(&str) -> String),
    titles: &HashMap<&str, &str, S>,
    carried: &Carried,
) -> Value {
    let machine = || called(&text(one, "machine"));
    let named = |id: &str| words.names.word(id).to_owned();
    let quest = text(one, "quest");
    // A running session with no title is named by its address, which
    // Joel never reads (VKCF3Z, ee3bac47), so it's named by its quest too.
    let session = one["session"]["title"]
        .as_str()
        .filter(|title| *title != one["session"]["address"])
        .unwrap_or("");
    let who = if session.is_empty() {
        titles.get(quest.as_str()).copied().unwrap_or("")
    } else {
        session
    };
    let reference = text(one, "ref");
    let mut facts: Vec<Value> = clock::ms_of(&one["at"])
        .map(|at| json!({"label": named("landed"), "value": "", "at": {"at": at, "as": "dated"}}))
        .into_iter()
        .chain(carried.since(one).map(|since| {
            json!({"label": named("on-machine"), "value": "", "at": {"at": since, "as": "dated"}})
        }))
        .collect();
    let said = |pairs: Vec<(&str, String)>| {
        pairs
            .into_iter()
            .filter(|(_, value)| !value.is_empty())
            .map(|(fact, value)| json!({"label": named(fact), "value": value}))
            .collect::<Vec<_>>()
    };
    let kind = if is_change(&reference) {
        "change"
    } else {
        "item"
    };
    let eyebrow = json!([{"said": who, "keep": 2}, {"said": words.landed.word("kind"), "keep": 1}]);
    let person = text(one, "person");
    let approval = &one["approval"];
    // A post asks him nothing either, whatever its line says.
    if approval.is_object() || one["posted"].is_object() || !tries(&person) {
        facts.extend(approved(approval, words));
        facts.extend(posted::facts(&one["posted"], words));
        facts.extend(said(vec![
            ("repo", text(one, "repo")),
            ("machine", machine()),
        ]));
        return json!({
            "title": text(one, "what"),
            "eyebrow": eyebrow,
            "facts": facts,
            "body": told(approval, person, words),
            "nerd": said(vec![(kind, reference), ("task", quest)]),
        });
    }
    // One asking Joel to try something leads with it, as its row is named,
    // whole on as many lines as it takes, and the rest of the line after
    // as prose, never cut, since it's one line by contract rather than a
    // log; what landed is the one fact after when, and where it landed
    // folds with its ids (Joel, 2026-11-13: "it truncates text, make me
    // cursor in and manually scroll"; VKCF3Z, c2d01d53).
    let (lead, rest) = first_sentence(&person);
    facts.extend(said(vec![("changed", text(one, "what"))]));
    json!({
        "title": lead,
        "whole": true,
        "prose": true,
        "eyebrow": eyebrow,
        "facts": facts,
        "body": rest,
        "nerd": said(vec![
            (kind, reference),
            ("task", quest),
            ("repo", text(one, "repo")),
            ("machine", machine()),
        ]),
    })
}

/// The facts an approval's drawer may draw, by the names the launcher's
/// words give them under `agents:`, in the order they are drawn.
pub(crate) const APPROVAL_FACTS: [&str; 3] = [
    "approval-author",
    "approval-withdrawn",
    "approval-not-withdrawn",
];

/// What a landing's drawer says of the review it approved for him
/// (`approval`, as approval.rs serves it): its author, and once his
/// taking it back was answered, when it was taken back or why the host
/// wouldn't. Each only where the vocabulary names it, so one from before
/// these words draws no fact with no label.
fn approved(approval: &Value, words: &Words) -> Vec<Value> {
    // In APPROVAL_FACTS' order: its author, when it was taken back, and
    // the host's words why it wasn't.
    let withdrawn = &approval["withdrawn"];
    let taken = withdrawn["at"]
        .as_i64()
        .filter(|_| withdrawn["taken"] == true);
    let facts = [
        approval["author"].as_str().map(|by| json!({"value": by})),
        taken.map(|at| json!({"value": "", "at": {"at": at, "as": "dated"}})),
        withdrawn["why"].as_str().map(|why| json!({"value": why})),
    ];
    let named = APPROVAL_FACTS
        .into_iter()
        .zip(facts)
        .filter_map(|(id, fact)| {
            let label = words.names.word(id);
            let mut fact = fact.filter(|_| !label.is_empty())?;
            fact["label"] = json!(label);
            Some(fact)
        });
    named.collect()
}

/// The drawer's body of a landing that asks him nothing: the words of
/// his an approval went on, in the vocabulary's sentence where it has
/// one and bare where it has none, and after them the session's own
/// line for him, `person`, each only where there is one.
fn told(approval: &Value, person: String, words: &Words) -> String {
    let Some(on) = approval["on"].as_str() else {
        return person;
    };
    let sentence = words.landed.fill("approvedOn", &[("words", on)]);
    let on = if sentence.is_empty() {
        on.to_owned()
    } else {
        sentence
    };
    if person.is_empty() {
        on
    } else {
        format!("{on}\n\n{person}")
    }
}

/// What sessions landed: the harness's (`kept`, the node's `landing`
/// records) and those the sessions running or parked (`sessions`) still
/// carry, each once, worth Joel's reading. Each is a whole record, keyed
/// by its place and its landing's key, ordered by its time, newest first,
/// saying the date it landed on (`day`) and when Joel read it (`read`),
/// with the record of how many landed each day and of the days before
/// today.
/// One `kept` names twice, as the node and the daemon's own file of those
/// seen in a presence may (seen.rs), is one landing, the first said.
/// Answers the keys held too, which Joel's reading is kept of. Those
/// asking him to try something wait in To Try a day from `now`, in
/// milliseconds since 1970, each with a `try` record naming it: `read`
/// null while it waits, and when he read it once he has, for History.
/// One read before when was kept has no time to say, so it's neither's.
///
/// Given here before they are one list: each landing's record, their
/// `try` records to be made of them (`tried`) and the days' record of
/// the counts (`days`), since Landed makes them apart by who landed
/// them and puts the parts together (`apart.rs`).
pub(crate) fn made<'a>(
    kept: impl Iterator<Item = &'a Value>,
    sessions: &[Session<'a>],
    read: &Reading,
    now: i64,
) -> Made {
    let by_id: HashMap<&str, &Session> = sessions
        .iter()
        .filter(|one| !one.id().is_empty())
        .map(|one| (one.id(), one))
        .collect();
    let mut listing = Listing::default();
    for one in kept {
        let lander = by_id
            .get(text(one, "session").as_str())
            .map_or_else(|| Lander::ended(one), |session| Lander::of(**session));
        listing.list(&lander, one, (now, Heard::Kept));
    }
    for session in sessions {
        let landings = carried_by(*session);
        if landings.is_empty() {
            continue;
        }
        let lander = Lander::of(*session);
        for one in landings {
            listing.list(&lander, one, (now, Heard::Now));
        }
    }
    let (all, held) = listing.held();
    let mut days: BTreeMap<String, u64> = BTreeMap::new();
    let mut past: BTreeMap<String, u64> = BTreeMap::new();
    let mut records: Vec<(usize, Value)> = all
        .into_iter()
        .map(|(first, (key, at, mut said))| {
            let day = at.map(clock::date_of).unwrap_or_default();
            if !day.is_empty() {
                *days.entry(day.clone()).or_default() += 1;
            }
            let place = landing_place(at, &day, now);
            if place != PLACE {
                *past.entry(place.clone()).or_default() += 1;
            }
            said["day"] = json!(day);
            // When Joel read it, `true` where he read it before the shell
            // kept when, and null while he hasn't.
            said["read"] = match read.at.get(&key) {
                Some(Some(at)) => json!(at),
                Some(None) => json!(true),
                None => Value::Null,
            };
            // When its session withdrew it, beside when he read it and
            // never as that. Not of a review approved for him or a post
            // made in his name, which are his record of what was said as
            // him: no session takes those from it.
            let in_his_name = said["approval"].is_object() || said["posted"].is_object();
            if let Some(at) = read.withdrawn.get(&key).filter(|_| !in_his_name) {
                said["withdrawn"] = json!(at);
            }
            // One whose kind asks him nothing stays here, named and
            // worded as it is, and says it is kept quiet so it can be
            // counted: it waits in To Try no more than one withdrawn.
            let kind = said["noticeKind"].as_str();
            if said["tries"] == true && asks_nothing(kind, at, read.quiet_from) {
                said["tries"] = json!(false);
                said["quiet"] = json!(true);
            }
            let read_by = format!("landed:{place}:{key}");
            let order = -at.unwrap_or(0);
            let record = json!({"key": read_by, "kind": "landed", "order": order, "landed": said});
            (first, record)
        })
        .collect();
    records.sort_by_key(|(_, record)| record["order"].as_i64());
    Made {
        landed: records,
        held,
        days,
        past,
    }
}

/// The landings a session's presence says it carries, none where it
/// says none.
pub(crate) fn carried_by(session: Session<'_>) -> &[Value] {
    let presence = session.presence();
    let landings = presence.and_then(|presence| presence["landings"].as_array());
    landings.map_or(&[], Vec::as_slice)
}

/// What [`made`] makes of the sayings it is given.
pub(crate) struct Made {
    /// Each landing's record, newest first, with which saying heard
    /// first listed it, counted from the first: those that landed at
    /// one time stand in that order.
    pub landed: Vec<(usize, Value)>,
    /// The keys held, which Joel's reading is kept of.
    pub held: HashSet<String>,
    /// How many landed each day, by its date.
    pub days: BTreeMap<String, u64>,
    /// How many each place of a day before today holds, by its date.
    pub past: BTreeMap<String, u64>,
}

/// The record of how many landed each day (`days`), and of the days
/// before today whose places hold landings (`past`).
pub(crate) fn days(days: &BTreeMap<String, u64>, past: &BTreeMap<String, u64>) -> Value {
    json!({"key": days_key(), "kind": "landed-days", "days": days, "earlier": earlier(past)})
}

/// The place a landing's record is in: Agents' own while it landed within
/// the day its asking lasts, else the date it landed on, `2026-11-17`, so
/// a watch of Agents' place, as the shell's is, holds only the newest,
/// and a day's landings are told only to a watch naming that day, as the
/// shell watches the day stepped into. Every landing was the shell's to
/// hold, 4,270 of them and 3.95 MB on 19 November, and each made a row,
/// most of what the shell weighed (WCJQSG, bea3796d). One with no time or
/// no date stays in Agents' place, since no day would hold it.
fn landing_place(at: Option<i64>, day: &str, now: i64) -> String {
    match at {
        Some(at) if !day.is_empty() && now - at >= TRY_FOR_MS => day.to_owned(),
        _ => PLACE.to_owned(),
    }
}

/// The dates whose places hold landings, newest first, each with how
/// many it holds (`past`), as Landed lists a row for each after the
/// landings of the last day, which it lists itself: counted by the place
/// each landing's record is in, so the shell lists each landing once,
/// whatever its clock says the date is.
fn earlier(past: &BTreeMap<String, u64>) -> Vec<Value> {
    past.iter()
        .rev()
        .map(|(day, count)| json!({"day": day, "count": count}))
        .collect()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// Landed's records made of all the sayings at once, one list: each
    /// landing's, their `try` records and the days' record, with the
    /// keys held. What a making of every landing by one lander is, and
    /// what the parts put together are held against (`apart.rs`).
    pub(crate) fn landed<'a>(
        kept: impl Iterator<Item = &'a Value>,
        sessions: &[Session<'a>],
        read: &Reading,
        now: i64,
    ) -> (Vec<Value>, HashSet<String>) {
        let made = made(kept, sessions, read, now);
        let mut records: Vec<Value> = made.landed.into_iter().map(|(_, one)| one).collect();
        let tries: Vec<Value> = records.iter().filter_map(tried).collect();
        records.extend(tries);
        records.push(days(&made.days, &made.past));
        (records, made.held)
    }

    fn session(id: &str, address: &str, landings: &Value) -> Value {
        json!({"standing": "running", "presence": {"session": id, "addresses": [address],
            "questInfo": {"title": format!("The {id} Quest")}, "landings": landings}})
    }

    fn kept(session: &str, reference: &str, at: &str, person: &str) -> Value {
        json!({"session": session, "address": "GONE01", "ref": reference, "at": at,
            "what": format!("Land {reference}"), "person": person, "quest": "QEST-1",
            "repo": "o/r", "machine": "skiff",
            "url": format!("https://example.org/{reference}")})
    }

    /// The moment the tests' landings are read at, a day after the first
    /// of them landed, so all of them ask what they ask.
    fn now() -> i64 {
        clock::ms_of(&json!("2026-11-11T12:00:00Z")).expect("a time")
    }

    #[test]
    fn a_landing_waits_in_to_try_a_day_then_goes_quiet_in_landed() {
        let landings = [
            kept(
                "s",
                "o#1",
                "2026-11-10T11:59:00Z",
                "After the next switch, open Agents.",
            ),
            kept(
                "s",
                "o#2",
                "2026-11-10T12:01:00Z",
                "After the next switch, open Agents.",
            ),
        ];
        let (records, _) = landed(landings.iter(), &[], &Reading::default(), now());
        let tries: Vec<(&Value, &Value)> = records[..2]
            .iter()
            .map(|one| (&one["landed"]["ref"], &one["landed"]["tries"]))
            .collect();
        assert_eq!(
            tries,
            [
                (&json!("o#2"), &json!(true)),
                (&json!("o#1"), &json!(false))
            ],
            "newest first: what landed within the day still asks, the one before is only landed"
        );
    }

    #[test]
    fn a_landing_says_which_kind_of_notice_it_is_only_where_it_said_one_of_three() {
        let said = |kind: Value| {
            let mut one = kept(
                "s",
                "o#1",
                "2026-11-11T11:00:00Z",
                "After the next switch, open Agents.",
            );
            one["noticeKind"] = kind;
            let (records, _) = landed([one].iter(), &[], &Reading::default(), now());
            let tried = records
                .iter()
                .find(|record| record["kind"] == TRY)
                .expect("a landing that asks him to try something waits in To Try");
            (
                records[0]["landed"].get("noticeKind").cloned(),
                tried["try"].get("noticeKind").cloned(),
            )
        };
        for kind in ["important", "interest"] {
            assert_eq!(
                said(json!(kind)),
                (Some(json!(kind)), Some(json!(kind))),
                "a landing said {kind} says so in Landed and where it waits in To Try"
            );
        }
        for other in [
            json!("needs"),
            json!("loud"),
            json!(""),
            json!(3),
            Value::Null,
        ] {
            assert_eq!(
                said(other.clone()),
                (None, None),
                "a landing saying {other} for its kind, none of the three, says no kind"
            );
        }
    }

    // At 01:53Z on 18 December 2026 a landing its session said was of
    // kind none, "Type /guards …", rose into To Try all the same, since
    // its line read as asking.
    // The harness reads a landing that says no kind as one of kind none
    // (its notice-kind.ts), so a writer who leaves the kind out has said
    // none (DM2UB0, c98b3c51): but only of a landing said since the
    // daemon first knew it, so no row already risen leaves for it.
    #[test]
    fn a_landing_of_kind_none_or_of_no_kind_since_the_turn_waits_nowhere_and_stays_in_landed() {
        let line = "After the next switch, open Agents.";
        let of_kind = |reference: &str, at: &str, kind: Value| {
            let mut one = kept("s", reference, at, line);
            one["noticeKind"] = kind;
            one
        };
        let (before, after) = ("2026-11-11T10:00:00Z", "2026-11-11T11:00:00Z");
        let landings = [
            of_kind("o#1", after, json!("none")),
            of_kind("o#2", after, json!("interest")),
            of_kind("o#3", after, json!("important")),
            of_kind("o#4", after, Value::Null),
            of_kind("o#5", before, Value::Null),
            of_kind("o#6", before, json!("none")),
        ];
        let turned = Reading {
            quiet_from: clock::ms_of(&json!("2026-11-11T10:30:00Z")),
            ..Reading::default()
        };
        // The refs of what waits in To Try, and of what is kept quiet.
        let stands = |read: &Reading| -> (Vec<String>, Vec<String>, usize) {
            let (records, _) = landed(landings.iter(), &[], read, now());
            let refs = |holds: &dyn Fn(&Value) -> bool| -> Vec<String> {
                let mut refs: Vec<String> = records
                    .iter()
                    .filter(|record| record["kind"] == "landed" && holds(record))
                    .map(|record| text(&record["landed"], "ref"))
                    .collect();
                refs.sort_unstable();
                refs
            };
            let waits = |record: &Value| {
                records
                    .iter()
                    .any(|other| other["kind"] == TRY && other["try"]["landing"] == record["key"])
            };
            assert_eq!(
                refs(&|record| record["landed"]["tries"] == true),
                refs(&waits),
                "what Landed says asks him to try it isn't what waits in To Try"
            );
            (
                refs(&waits),
                refs(&|record| record["landed"]["quiet"] == true),
                kept_quiet(&records),
            )
        };
        let refs =
            |said: &[&str]| -> Vec<String> { said.iter().map(|one| (*one).to_owned()).collect() };
        assert_eq!(
            stands(&turned),
            (
                refs(&["o#2", "o#3", "o#5"]),
                refs(&["o#1", "o#4", "o#6"]),
                3
            ),
            "since the turn: one said interest or important waits in To Try, and one of no \
             kind said before the turn still does; one said none whenever, and one of no \
             kind said since, are kept to Landed and counted"
        );
        assert_eq!(
            stands(&Reading::default()),
            (
                refs(&["o#2", "o#3", "o#4", "o#5"]),
                refs(&["o#1", "o#6"]),
                2
            ),
            "where the daemon never turned, only one said none is kept to Landed"
        );
        let (records, _) = landed(landings.iter(), &[], &turned, now());
        let none = records
            .iter()
            .map(|record| &record["landed"])
            .find(|one| one["ref"] == "o#1")
            .expect("one said none is still listed in Landed");
        assert_eq!(
            (&none["noticeKind"], &none["person"], &none["name"]),
            (
                &json!("none"),
                &json!(line),
                &json!("After the next switch, open Agents.")
            ),
            "one kept quiet isn't listed with its kind, its line and its name as before"
        );
    }

    // DM2UB0, c98b3c51: where the harness installed or a merge's files
    // can't be told, a landing doesn't rise by the system's core alone.
    #[test]
    fn a_landing_whose_harness_cant_be_told_is_held_off_to_try_and_counted() {
        let try_it = "After the next switch, open Agents.";
        let core = |number: u64| {
            let mut one = kept(
                "s",
                &format!("core.nix#{number}"),
                "2026-11-11T11:00:00Z",
                try_it,
            );
            one["repo"] = json!("Jitsusama/core.nix");
            one
        };
        let landings = [core(1), core(2), core(4)];
        let (mut records, _) = landed(landings.iter(), &[], &Reading::default(), now());
        let (untold, lacking) =
            held_for_switch(&mut records, &Carried::uninstalled(&[1, 2, 3], &[2]));
        let second = records
            .iter()
            .find(|record| record["landed"]["ref"] == "core.nix#2")
            .map(|record| text(record, "key"))
            .expect("the second landing listed");
        assert_eq!(
            lacking,
            Some(BTreeMap::from([(second, Lacks::Reading)])),
            "what is held though the system carries it isn't given by its key with what \
             it lacks: #2 a reading, and #4, which only waits for its switch, not at all"
        );
        let (mut untold_core, _) = landed(landings.iter(), &[], &Reading::default(), now());
        assert_eq!(
            held_for_switch(&mut untold_core, &Carried::default()),
            (0, None),
            "with nothing told of the system's core nothing is held back, which was given \
             as nothing being held: each one kept as held would be journalled as returned, \
             though nothing came to hold it"
        );
        let mut tries: Vec<(String, bool)> = records
            .iter()
            .filter(|record| record["kind"] == "landed")
            .map(|record| {
                let one = &record["landed"];
                let waits = records
                    .iter()
                    .any(|other| other["kind"] == TRY && other["try"]["landing"] == record["key"]);
                assert_eq!(one["tries"] == true, waits, "{one} and To Try disagree");
                (text(one, "ref"), waits)
            })
            .collect();
        tries.sort_unstable();
        assert_eq!(
            (tries, untold),
            (
                vec![
                    ("core.nix#1".to_owned(), true),
                    ("core.nix#2".to_owned(), false),
                    ("core.nix#4".to_owned(), false),
                ],
                1
            ),
            "with no harness told: #1, which moved none of it, waits in To Try; #2, which \
             moved it, is held off and is the one counted untold; #4, no switch brought"
        );
    }

    // Rows already risen stay until he clears them (DM2UB0, c98b3c51),
    // so the turn is a time the daemon keeps, never one built in.
    #[test]
    fn the_turn_is_when_the_daemon_first_started_knowing_it_and_no_later_start_moves_it() {
        let folder = std::env::temp_dir().join(format!("agents-turn-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("the test's folder");
        let (path, shells) = (folder.join("landed.json"), folder.join("shells"));
        let before = json!({"read": {"s o#1 t": 5, "s o#2 t": null}, "withdrawn": {"s o#3 t": 6}});
        fs::write(&path, before.to_string()).expect("what was kept before the rule");
        let first = Reading::turned(&path, &shells, 1_000);
        assert_eq!(
            (first.quiet_from, first.at.len(), first.withdrawn.len()),
            (Some(1_000), 2, 1),
            "the first start that knows the rule doesn't turn at its own time, with what he \
             read and what was withdrawn as kept"
        );
        assert_eq!(
            Reading::turned(&path, &shells, 2_000),
            first,
            "a later start moved the turn, or lost what was kept"
        );
        let mut marked = first.clone();
        marked.at.insert("s o#4 t".to_owned(), Some(7));
        marked.write(&path).expect("a read of his kept");
        assert_eq!(
            Reading::read(&path).and_then(|kept| kept.quiet_from),
            Some(1_000),
            "keeping a read of his lost the turn"
        );
        let fresh = folder.join("fresh").join("landed.json");
        let started = Reading::turned(&fresh, &shells, 3_000);
        assert_eq!(
            (started.quiet_from, Reading::read(&fresh)),
            (Some(3_000), Some(started.clone())),
            "a daemon that kept nothing yet doesn't turn at its start and keep that"
        );
        fs::remove_dir_all(&folder).expect("the test's folder gone");
    }

    #[test]
    fn the_journal_says_each_count_held_off_once_and_again_only_as_it_changes() {
        let quiet = |count: usize| {
            format!("agents: landings said none or unmarked, kept to Landed: {count}")
        };
        let untold = |count: usize| {
            format!("agents: a landing held off To Try, its harness or its files unread: {count}")
        };
        let mut said = HeldOff::default();
        assert_eq!(
            said.lines(0, 0),
            [quiet(0), untold(0)],
            "the first counts, none held off among them, aren't each said once"
        );
        assert_eq!(
            said.lines(0, 0),
            Vec::<String>::new(),
            "counts that didn't change are said again"
        );
        assert_eq!(
            said.lines(2, 0),
            [quiet(2)],
            "only the count that changed isn't said"
        );
        assert_eq!(
            said.lines(2, 1),
            [untold(1)],
            "only the count that changed isn't said"
        );
    }

    fn keys(records: &[Value]) -> Vec<&str> {
        records
            .iter()
            .filter(|one| one["kind"] == "landed")
            .filter_map(|one| one["landed"]["key"].as_str())
            .collect()
    }

    #[test]
    fn what_landed_is_listed_newest_first_each_once_by_who_landed_it() {
        let here = session(
            "s-here",
            "HERE01",
            &json!([
                {"ref": "r#2", "at": "2026-11-11T10:00:00Z", "what": "Two"},
                {"ref": "r#9", "at": "2026-11-11T12:00:00Z", "what": "Nine"},
            ]),
        );
        let sessions = [Session(&here)];
        let landings = [
            kept("s-here", "r#2", "2026-11-11T10:00:00Z", ""),
            kept("s-gone", "r#1", "2026-11-10T09:00:00Z", "Try it."),
        ];
        let (records, held) = landed(landings.iter(), &sessions, &Reading::default(), now());
        assert_eq!(
            keys(&records),
            [
                "s-here r#9 2026-11-11T12:00:00Z",
                "s-here r#2 2026-11-11T10:00:00Z",
                "s-gone r#1 2026-11-10T09:00:00Z",
            ],
            "newest first, the one kept and still carried once"
        );
        assert_eq!(held.len(), 3, "every landing's key held");
        let two = &records[1]["landed"];
        assert_eq!(two["what"], "Land r#2", "the kept landing's own words");
        assert_eq!(
            two["session"],
            json!({"address": "HERE01", "title": "The s-here Quest", "id": "s-here"}),
            "by the session still here"
        );
        assert_eq!(
            records[2]["landed"]["session"],
            json!({"address": "GONE01", "title": "", "id": "s-gone"}),
            "by one standing for the session ended"
        );
        assert!(
            records[0]["order"].as_i64() < records[1]["order"].as_i64(),
            "ordered by time, newest first"
        );
    }

    #[test]
    fn only_a_change_or_one_saying_what_to_try_is_worth_reading() {
        let landings = [
            kept("s", "core.nix#3009", "2026-11-11T01:00:00Z", ""),
            kept("s", "PLAN-20261106-2ZPAI5#14", "2026-11-11T02:00:00Z", ""),
            kept(
                "s",
                "PLAN-20261106-2ZPAI5#15",
                "2026-11-11T03:00:00Z",
                "Open it.",
            ),
            kept("s", "a quest note", "2026-11-11T04:00:00Z", ""),
        ];
        let (records, held) = landed(landings.iter(), &[], &Reading::default(), now());
        assert_eq!(
            keys(&records),
            [
                "s PLAN-20261106-2ZPAI5#15 2026-11-11T03:00:00Z",
                "s core.nix#3009 2026-11-11T01:00:00Z",
            ],
            "a change, and an item saying what to try"
        );
        assert_eq!(held.len(), 4, "those not worth reading are still held");
    }

    #[test]
    fn a_link_is_kept_only_to_the_web_and_what_lacks_words_says_its_ref() {
        let mut one = kept("s", "o#1", "2026-11-11T01:00:00Z", "");
        one["url"] = json!("file:///etc/passwd");
        one["what"] = json!("");
        let (records, _) = landed([one].iter(), &[], &Reading::default(), now());
        assert_eq!(records[0]["landed"]["url"], "", "no link but the web's");
        assert_eq!(
            records[0]["landed"]["what"], "o#1",
            "its ref where it says nothing"
        );
    }

    #[test]
    fn only_a_line_asking_joel_to_try_something_waits_for_him_to() {
        let landings = [
            kept(
                "s",
                "o#1",
                "2026-11-11T01:00:00Z",
                "Open Agents and press :q.",
            ),
            kept(
                "s",
                "o#2",
                "2026-11-11T02:00:00Z",
                "Nothing to try: the net is faster.",
            ),
            kept(
                "s",
                "o#3",
                "2026-11-11T03:00:00Z",
                "nothing changes on screen",
            ),
            kept(
                "s",
                "o#4",
                "2026-11-11T04:00:00Z",
                "Nothingness is a theme now; try it.",
            ),
            kept("s", "o#5", "2026-11-11T05:00:00Z", ""),
        ];
        let (records, _) = landed(landings.iter(), &[], &Reading::default(), now());
        let tries: Vec<&Value> = records[..5]
            .iter()
            .map(|one| &one["landed"]["tries"])
            .collect();
        assert_eq!(
            tries,
            [
                &json!(false),
                &json!(true),
                &json!(false),
                &json!(false),
                &json!(true)
            ],
            "newest first: a line opening with nothing asks nothing, nor does no line"
        );
    }

    #[test]
    fn a_line_saying_nothing_to_try_after_what_landed_asks_nothing_either() {
        let landings = [
            kept(
                "s",
                "o#1",
                "2026-11-11T01:00:00Z",
                "Core refuses it now; nothing to try.",
            ),
            kept(
                "s",
                "o#2",
                "2026-11-11T02:00:00Z",
                "The net is faster. Nothing to try.",
            ),
            kept(
                "s",
                "o#3",
                "2026-11-11T03:00:00Z",
                "Paste from Super+V: nothing looks different, but Return pastes at once.",
            ),
            kept(
                "s",
                "o#4",
                "2026-11-11T04:00:00Z",
                "Try it: open Agents. Nothing else changes.",
            ),
        ];
        let (records, _) = landed(landings.iter(), &[], &Reading::default(), now());
        let tries: Vec<&Value> = records[..4]
            .iter()
            .map(|one| &one["landed"]["tries"])
            .collect();
        assert_eq!(
            tries,
            [&json!(true), &json!(true), &json!(false), &json!(false)],
            "newest first: a later part saying nothing asks nothing, unless it says but or else"
        );
    }

    #[test]
    fn each_says_when_joel_read_it_and_the_days_count_what_landed() {
        let landings = [
            kept("s", "o#1", "2026-11-10T12:00:00Z", ""),
            kept("s", "o#2", "2026-11-11T12:00:00Z", ""),
            kept("s", "o#3", "2026-11-11T13:00:00Z", ""),
        ];
        let mut read = Reading::default();
        read.at.insert("s o#2 2026-11-11T12:00:00Z".into(), Some(5));
        read.at.insert("s o#1 2026-11-10T12:00:00Z".into(), None);
        let (records, _) = landed(landings.iter(), &[], &read, now());
        let said: Vec<&Value> = records.iter().map(|one| &one["landed"]["read"]).collect();
        assert_eq!(
            said[..3],
            [&json!(null), &json!(5), &json!(true)],
            "not read, read at 5, or read before the shell kept when"
        );
        let days = &records[3];
        assert_eq!(days["key"], "landed-days:agents");
        let counted: u64 = days["days"]
            .as_object()
            .expect("days by date")
            .values()
            .filter_map(Value::as_u64)
            .sum();
        assert_eq!(counted, 3, "each landing counted on its day");
    }

    #[test]
    fn a_landing_past_its_day_is_told_only_to_a_watch_naming_its_date() {
        // Within the last day, yet yesterday by the clock; then exactly a
        // day before; then two days before; then one with no time.
        let landings = [
            kept(
                "s",
                "o#1",
                "2026-11-11T11:00:00Z",
                "After the next switch, open Agents.",
            ),
            kept("s", "o#4", "2026-11-10T13:00:00Z", ""),
            kept(
                "s",
                "o#2",
                "2026-11-10T12:00:00Z",
                "After the next switch, open Agents.",
            ),
            kept("s", "o#3", "2026-11-09T11:00:00Z", ""),
            json!({"session": "s", "ref": "o#5", "what": "Land o#5"}),
        ];
        let (records, _) = landed(landings.iter(), &[], &Reading::default(), now());
        let date = |at: &str| clock::date_of(clock::ms_of(&json!(at)).expect("a time"));
        let mut keys: Vec<&str> = records
            .iter()
            .filter(|one| one["kind"] == "landed")
            .filter_map(|one| one["key"].as_str())
            .collect();
        keys.sort_unstable();
        let mut meant = vec![
            "landed:agents:s o#1 2026-11-11T11:00:00Z".to_owned(),
            "landed:agents:s o#4 2026-11-10T13:00:00Z".to_owned(),
            format!(
                "landed:{}:s o#2 2026-11-10T12:00:00Z",
                date("2026-11-10T12:00:00Z")
            ),
            format!(
                "landed:{}:s o#3 2026-11-09T11:00:00Z",
                date("2026-11-09T11:00:00Z")
            ),
        ];
        let timeless = records
            .iter()
            .filter(|one| one["kind"] == "landed")
            .find(|one| one["landed"]["ref"] == "o#5")
            .and_then(|one| one["key"].as_str())
            .expect("one with no time is kept");
        meant.push(timeless.to_owned());
        meant.sort_unstable();
        assert_eq!(
            keys, meant,
            "within the last day in Agents' place, whatever its date, from a day on in its \
             date's, which a watch of Agents' place never hears"
        );
        assert!(
            timeless.starts_with("landed:agents:"),
            "one with no time stays in Agents' place: {timeless}"
        );
        assert_eq!(
            records[0]["landed"]["day"],
            json!(date("2026-11-11T11:00:00Z")),
            "each says the date it landed on"
        );
        let tried: Vec<&Value> = records
            .iter()
            .filter(|one| one["kind"] == TRY)
            .map(|one| &one["try"]["landing"])
            .collect();
        assert_eq!(
            tried,
            [&records[0]["key"]],
            "what waits in To Try is in Agents' place, so For You holds it"
        );
        let days = records.last().expect("the days");
        let earlier: Vec<&Value> = days["earlier"]
            .as_array()
            .expect("the days before today")
            .iter()
            .map(|one| &one["day"])
            .collect();
        let meant = [
            json!(date("2026-11-10T12:00:00Z")),
            json!(date("2026-11-09T11:00:00Z")),
        ];
        assert_eq!(
            earlier,
            meant.iter().collect::<Vec<_>>(),
            "the dates holding landings, newest first, not one only in Agents' place"
        );
        assert_eq!(
            days["earlier"][0]["count"],
            json!(1),
            "each counts only what its place holds"
        );
    }

    #[test]
    fn what_joel_read_is_kept_only_while_its_landing_is() {
        let folder = std::env::temp_dir().join(format!("agents-read-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let mut read = Reading::default();
        read.at.insert("gone".into(), Some(1));
        read.at.insert("still".into(), Some(2));
        let held: HashSet<String> = ["still", "new"].map(str::to_owned).into();
        let served: HashSet<&str> = ["still", "new"].into();
        read.mark(&["new".into(), "still".into()], 9, (&served, &held));
        assert_eq!(
            read.at,
            BTreeMap::from([("new".into(), Some(9)), ("still".into(), Some(2))]),
            "read again keeps its first time, and the gone are let go"
        );
        let path = folder.join("agents").join("landed.json");
        read.write(&path).expect("written");
        assert_eq!(Reading::read(&path), Some(read), "read back as written");
        assert_eq!(
            Reading::read(&folder.join("none.json")),
            None,
            "nothing kept"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_key_no_landing_has_is_read_by_nobody_and_lets_nothing_go() {
        let mut read = Reading::default();
        read.at.insert("gone".into(), Some(1));
        read.withdrawn.insert("gone too".into(), 2);
        let before = read.clone();
        let held: HashSet<String> = ["there", "unlisted"].map(str::to_owned).into();
        let served: HashSet<&str> = ["there"].into();
        let sent = ["landed:agents:there".to_owned(), "unlisted".to_owned()];
        let marked = read.mark(&sent, 9, (&served, &held));
        assert_eq!(
            (marked, &read),
            (false, &before),
            "keys no landing served has were kept as read, or let go what was kept before"
        );
        let marked = read.mark(&["there".into(), "nothing".into()], 9, (&served, &held));
        assert_eq!(
            (marked, &read.at, read.withdrawn.len()),
            (true, &BTreeMap::from([("there".into(), Some(9))]), 0),
            "a landing's own key is read and the key of nothing beside it isn't, and only \
             then is what's gone let go"
        );
        assert!(
            !read.mark(&["there".into()], 12, (&served, &held)),
            "one read already was told as read anew"
        );
    }

    #[test]
    fn what_its_session_withdrew_is_kept_apart_from_what_joel_read() {
        let folder = std::env::temp_dir().join(format!("agents-withdrew-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let mut read = Reading::default();
        read.at.insert("his".into(), Some(4));
        read.at.insert("gone".into(), Some(1));
        let held: HashSet<String> = ["his", "mine", "unlisted"].map(str::to_owned).into();
        let said = [
            ("mine".to_owned(), 7),
            ("unlisted".to_owned(), 8),
            ("no landing's".to_owned(), 7),
        ];
        assert!(
            read.withdraw(&said, &held),
            "a landing its session withdrew wasn't told as newly kept"
        );
        assert_eq!(
            (&read.withdrawn, &read.at),
            (
                &BTreeMap::from([("mine".into(), 7), ("unlisted".into(), 8)]),
                &BTreeMap::from([("his".into(), Some(4))])
            ),
            "each landing held is kept withdrawn at its time, one not listed too, and the \
             key of no landing isn't; none is among what he read, of which the gone go"
        );
        assert!(
            !read.withdraw(&[("mine".to_owned(), 99)], &held),
            "one withdrawn already was told as withdrawn anew"
        );
        assert_eq!(read.withdrawn["mine"], 7, "its first time wasn't kept");
        let path = folder.join("agents").join("landed.json");
        read.write(&path).expect("written");
        assert_eq!(
            Reading::read(&path),
            Some(read.clone()),
            "what was withdrawn isn't read back as it was written"
        );
        fs::write(&path, json!({"read": {"his": 4}}).to_string()).expect("written");
        read.withdrawn.clear();
        assert_eq!(
            Reading::read(&path),
            Some(read),
            "a file from before any was withdrawn reads as his reading, with none withdrawn"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    /// A true read of a landing its session withdrew stays a read: his
    /// record says what he did, and the withdrawal stands beside it,
    /// whichever came first.
    #[test]
    fn a_landing_withdrawn_and_read_is_kept_as_both_in_either_order() {
        let folder = std::env::temp_dir().join(format!("agents-both-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let mut read = Reading::default();
        let held: HashSet<String> = ["withdrawn first", "read first"].map(str::to_owned).into();
        let served: HashSet<&str> = ["withdrawn first", "read first"].into();
        assert!(
            read.withdraw(&[("withdrawn first".to_owned(), 7)], &held),
            "a landing its session withdrew wasn't told as newly kept"
        );
        assert!(
            read.mark(
                &["withdrawn first".into(), "read first".into()],
                9,
                (&served, &held)
            ),
            "his read of a landing withdrawn before it wasn't told as a new read"
        );
        assert!(
            read.withdraw(&[("read first".to_owned(), 11)], &held),
            "a withdrawal of a landing he had read wasn't told as newly kept"
        );
        let both = (
            BTreeMap::from([
                ("read first".to_owned(), Some(9)),
                ("withdrawn first".to_owned(), Some(9)),
            ]),
            BTreeMap::from([
                ("read first".to_owned(), 11),
                ("withdrawn first".to_owned(), 7),
            ]),
        );
        assert_eq!(
            (read.at.clone(), read.withdrawn.clone()),
            both,
            "a landing withdrawn and read isn't kept as both, each at its own time: his \
             read took the withdrawal's place, or the withdrawal his read's"
        );
        let path = folder.join("agents").join("landed.json");
        read.write(&path).expect("written");
        assert_eq!(
            Reading::read(&path),
            Some(read),
            "a landing kept as both isn't read back as both"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn what_the_launcher_kept_of_joels_reading_is_taken_once() {
        let shells = std::env::temp_dir().join(format!("agents-shells-{}", std::process::id()));
        let _ = fs::remove_dir_all(&shells);
        fs::create_dir_all(shells.join("one")).expect("a shell's folder");
        fs::create_dir_all(shells.join("two")).expect("another's");
        fs::write(
            shells.join("one").join("landings-read.json"),
            r#"{"keys": ["a", "b"], "at": {"a": 7}}"#,
        )
        .expect("one shell's reading");
        fs::write(
            shells.join("two").join("landings-read.json"),
            r#"{"keys": ["a"], "at": {"a": 3}}"#,
        )
        .expect("another's");
        let read = Reading::from_shell(&shells);
        assert_eq!(
            read.at,
            BTreeMap::from([("a".into(), Some(7)), ("b".into(), None)]),
            "every shell's keys, each at its latest time"
        );
        assert_eq!(
            Reading::from_shell(&shells.join("none")),
            Reading::default(),
            "no shell, nothing read"
        );
        let _ = fs::remove_dir_all(&shells);
    }

    fn words() -> Words {
        Words::from_vocabulary(crate::said::LAUNCHERS).expect("the launcher's words read")
    }

    /// What the tests' machines are said as: one a provider named goes
    /// by the name after its provider's, as a node calls its machine.
    fn short(name: &str) -> String {
        name.strip_prefix("provider-").unwrap_or(name).to_owned()
    }

    #[test]
    fn a_running_session_with_no_title_is_named_by_its_quest_never_its_address() {
        let here = json!({"standing": "running",
            "presence": {"session": "s-bare", "addresses": ["BARE01"], "landings": []}});
        let sessions = [Session(&here)];
        let landings = [kept(
            "s-bare",
            "core.nix#2141",
            "2026-11-11T10:00:00Z",
            "Try it.",
        )];
        let (mut records, _) = landed(landings.iter(), &sessions, &Reading::default(), now());
        let titles = HashMap::from([("QEST-1", "The Lighthouse Quest")]);
        drawn(
            &mut records,
            (&words(), &short),
            &titles,
            &Carried::default(),
        );
        assert_eq!(
            drawer_of(&records, 0)["eyebrow"][0]["said"],
            "The Lighthouse Quest",
            "a session named only by its address is named by the quest it landed for"
        );
    }

    #[test]
    fn a_landings_drawer_names_who_landed_it_and_folds_its_identifiers() {
        let here = session("s-here", "HERE01", &json!([]));
        let sessions = [Session(&here)];
        let mut bare = kept(
            "s-gone",
            "PLAN-20261106-2ZPAI5#4",
            "2026-11-10T09:00:00Z",
            "Try it.",
        );
        bare["quest"] = json!("QEST-UNKNOWN");
        bare["repo"] = json!("");
        let mut afar = kept(
            "s-here",
            "core.nix#2140",
            "2026-11-11T10:00:00Z",
            "Nothing changes on screen.",
        );
        afar["machine"] = json!("provider-skiff");
        let landings = [
            afar,
            kept("s-gone", "core.nix#2138", "2026-11-11T09:00:00Z", "Try it."),
            bare,
        ];
        let (mut records, _) = landed(landings.iter(), &sessions, &Reading::default(), now());
        let titles = HashMap::from([("QEST-1", "The Lighthouse Quest")]);
        drawn(
            &mut records,
            (&words(), &short),
            &titles,
            &Carried::default(),
        );
        let at = clock::ms_of(&json!("2026-11-11T10:00:00Z")).expect("a time");
        assert_eq!(
            drawer_of(&records, 0),
            &json!({
                "title": "Land core.nix#2140",
                "eyebrow": [{"said": "The s-here Quest", "keep": 2},
                    {"said": "landing", "keep": 1}],
                "facts": [
                    {"label": "Landed", "value": "", "at": {"at": at, "as": "dated"}},
                    {"label": "Repository", "value": "o/r"},
                    {"label": "Machine", "value": "skiff"},
                ],
                "body": "Nothing changes on screen.",
                "nerd": [{"label": "Change", "value": "core.nix#2140"},
                    {"label": "Hypha", "value": "QEST-1"}],
            }),
            "who landed it by its session's title, when as a time the shell words, its ids \
             folded, and its machine by the name its node calls it"
        );
        assert_eq!(
            drawer_of(&records, 1)["eyebrow"][0]["said"],
            "The Lighthouse Quest",
            "a session ended named by the quest it landed for, never its address"
        );
        let unknown = drawer_of(&records, 2);
        assert_eq!(
            (&unknown["eyebrow"][0]["said"], &unknown["nerd"][0]["label"]),
            (&json!(""), &json!("Item")),
            "one whose quest isn't known names nobody, and a plan's ref is an item"
        );
        assert_eq!(
            unknown["facts"].as_array().map(Vec::len),
            Some(2),
            "what isn't known isn't said"
        );
        assert!(
            records
                .iter()
                .filter(|one| one["kind"] != "landed" && one["kind"] != DRAWER)
                .all(|one| one.get("drawer").is_none()),
            "the days' count is drawn no drawer"
        );
        assert_eq!(
            records.iter().filter(|one| one["kind"] == DRAWER).count(),
            3,
            "each landing's drawer is a record of its own"
        );
    }

    #[test]
    fn a_landing_asking_joel_something_leads_with_it_whole_and_folds_where_it_landed() {
        let here = session("s-here", "HERE01", &json!([]));
        let sessions = [Session(&here)];
        let landings = [kept(
            "s-here",
            "core.nix#2140",
            "2026-11-11T10:00:00Z",
            "Open Machine \u{203a} Heat; it costs the laptop less now. It reads slow chips every \
             five seconds.",
        )];
        let (mut records, _) = landed(landings.iter(), &sessions, &Reading::default(), now());
        drawn(
            &mut records,
            (&words(), &short),
            &HashMap::<&str, &str>::new(),
            &Carried::default(),
        );
        let at = clock::ms_of(&json!("2026-11-11T10:00:00Z")).expect("a time");
        assert_eq!(
            records[0]["landed"]["name"],
            "Open Machine \u{203a} Heat; it costs the laptop less now.",
            "named by what it asks, its first sentence with its stop"
        );
        assert_eq!(
            drawer_of(&records, 0),
            &json!({
                "title": "Open Machine \u{203a} Heat; it costs the laptop less now.",
                "whole": true,
                "prose": true,
                "eyebrow": [{"said": "The s-here Quest", "keep": 2},
                    {"said": "landing", "keep": 1}],
                "facts": [
                    {"label": "Landed", "value": "", "at": {"at": at, "as": "dated"}},
                    {"label": "What Changed", "value": "Land core.nix#2140"},
                ],
                "body": "It reads slow chips every five seconds.",
                "nerd": [{"label": "Change", "value": "core.nix#2140"},
                    {"label": "Hypha", "value": "QEST-1"},
                    {"label": "Repository", "value": "o/r"},
                    {"label": "Machine", "value": "skiff"}],
            }),
            "its title is its name, whole; the rest of the line its prose; what landed its one \
             fact after when; where it landed folded with its ids"
        );
    }

    #[test]
    fn a_landings_drawer_says_since_when_the_machine_has_had_it_where_thats_told() {
        let here = session("s-here", "HERE01", &json!([]));
        let sessions = [Session(&here)];
        let mut landing = kept("s-here", "core.nix#2140", "2026-11-11T10:00:00Z", "Try it.");
        landing["repo"] = json!("Jitsusama/core.nix");
        let landings = [landing];
        let (mut records, _) = landed(landings.iter(), &sessions, &Reading::default(), now());
        let titles = HashMap::<&str, &str>::new();
        let switched = clock::ms_of(&json!("2026-11-11T12:30:00Z")).expect("a time");
        let mut told = records.clone();
        drawn(
            &mut told,
            (&words(), &short),
            &titles,
            &Carried::arrived(2140, switched),
        );
        assert_eq!(
            drawer_of(&told, 0)["facts"][1],
            json!({"label": "On the Machine", "value": "",
                   "at": {"at": switched, "as": "dated"}}),
            "since the switch that brought it, straight after when it landed"
        );
        drawn(
            &mut records,
            (&words(), &short),
            &titles,
            &Carried::arrived(2141, switched),
        );
        assert!(
            drawer_of(&records, 0)["facts"]
                .as_array()
                .is_some_and(|facts| facts.iter().all(|fact| fact["label"] != "On the Machine")),
            "no switch told brought it, so nothing says when: {}",
            drawer_of(&records, 0)["facts"]
        );
    }

    #[test]
    fn a_verb_with_nothing_after_it_and_an_acts_name_inside_a_sentence_ask_nothing() {
        let landings = [
            kept(
                "s",
                "o#1",
                "2026-11-11T01:00:00Z",
                "Read nothing new: the notes now match what landed; no program changed.",
            ),
            kept(
                "s",
                "o#2",
                "2026-11-11T02:00:00Z",
                "For You gives each ask a row, with Deal With It, Go To and Put It Off.",
            ),
            kept(
                "s",
                "o#3",
                "2026-11-11T03:00:00Z",
                "After the next switch, open Agents.",
            ),
            kept(
                "s",
                "o#4",
                "2026-11-11T04:00:00Z",
                "The list is shorter: Press d to put one off.",
            ),
            kept(
                "s",
                "o#5",
                "2026-11-11T05:00:00Z",
                "Check nothing flickers as the launcher opens.",
            ),
            kept(
                "s",
                "o#6",
                "2026-11-11T06:00:00Z",
                "Change nothing, but press d once more.",
            ),
            kept(
                "s",
                "o#7",
                "2026-11-11T07:00:00Z",
                "After the next switch, Go To a session that has no window.",
            ),
            kept(
                "s",
                "o#8",
                "2026-11-11T08:00:00Z",
                "Each row keeps one act, Put It Off.",
            ),
        ];
        let (records, _) = landed(landings.iter(), &[], &Reading::default(), now());
        let tries: Vec<&Value> = records[..8]
            .iter()
            .map(|one| &one["landed"]["tries"])
            .collect();
        assert_eq!(
            tries,
            [
                &json!(false),
                &json!(true),
                &json!(true),
                &json!(true),
                &json!(true),
                &json!(true),
                &json!(false),
                &json!(false)
            ],
            "newest first: an act's name alone after a comma asks nothing; an act's name \
             leading words written small, an act after a but, a verb with nothing and \
             more after it, an act opening a sentence and one written small after a \
             comma ask; a verb with nothing and one word after it, and acts' names in \
             capitals inside a sentence, ask nothing"
        );
    }

    #[test]
    fn what_stood_in_his_to_try_is_read_as_he_would_read_it() {
        // The sixteen lines his To Try held at 11:45 UTC on 2026-12-12, as the daemon
        // read them: a landing's line reaches it cut at 120 letters. Thirteen asked him
        // to press or type something, and three asked him nothing. Then lines of the
        // same kinds: what must ask nothing however it opens, and orders the rules that
        // tell those must leave be.
        let lines = [
            "A merge, close or comment a session holds for your word now shows as a row in your \
             launcher that you answer there, wher…",
            "Press Ctrl+G in Normal mode over a cell to read which cell it is, its address and \
             how far down you are, after the next…",
            "Press x, dd or cw over a cell in Normal mode to read Neovim's own E21 line in place \
             of the portal's words, after the ne…",
            "Press d, y, g, a quote or a count in the portal after the next laptop update and \
             :restart: the row under the bar stays…",
            "Press Ctrl+V over a cell on a cloud room after the next laptop update and :restart: \
             words copied on your laptop are pas…",
            "Press Ctrl+Z over a cell after the next laptop update and a :restart: the session \
             keeps running, and the row under the…",
            "Press Ctrl+V over a cloud cell with a huge copy after the next laptop update: it is \
             refused at once as past 16 MiB.",
            "Type :restart once after the next laptop update; from then a portal you leave in \
             normal mode for five minutes picks up…",
            "After the next laptop update: the same call asked again while another ask of its \
             kind stands (a look under it, say) rin…",
            "Type a command the portal doesn't know after the next update and :restart: it \
             answers with Neovim's E492 line alone.",
            "Press a key the portal doesn't take after the next update and :restart: it says the \
             key isn't here and nothing after.",
            "Copy a screenshot and press Ctrl+V over a cloud cell after the next update and \
             :restart: it should type the picture's p…",
            "Reopen Them All no longer puts an open window back before its sessions are placed, \
             which once left a chat on the sessio…",
            "Press Backspace, Home, End, Ctrl+Home or Ctrl+End in the portal's Normal mode after \
             the next update and a :restart: eac…",
            "Paste a whole-screen screenshot over a cloud cell after the next update and \
             :restart: it now has time to cross (about 1…",
            "Press g then a over a letter in the portal's normal mode, after the update that \
             carries it and a :restart: the row unde…",
            "After the next laptop update, the same call asked again while another ask of its \
             kind stands (a look under it, say) rings.",
            "In For You, a merge, close or comment a session holds now shows as a row.",
            "Go To now opens on one key.",
            "Paste now waits for the picture to cross.",
            "Put It Off is on d in every list.",
            "Open Agents now.",
            "Open Agents now to see the row.",
            "Hold Shift always.",
            "Press Ctrl+V across two cells.",
            "Press Ctrl+G now as you did before.",
            "Check Agents still lists a session after a boot.",
            "Check sessions reopen after a boot.",
            "The row stays, press d to see it.",
            "To see it, press d.",
            "Update the laptop and press Ctrl+V over a cell.",
            "Switch, then open Agents.",
            "Type or paste a path in the box.",
            "After the update (on a room, press d over it) the row stays.",
        ];
        let asked: Vec<(&str, bool)> = lines.iter().map(|line| (*line, tries(line))).collect();
        let meant = [
            false, true, true, true, true, true, true, true, false, true, true, true, false, true,
            true, true, false, false, false, false, false, true, true, true, true, true, true,
            true, true, true, true, true, true, true,
        ];
        let meant: Vec<(&str, bool)> = lines.iter().copied().zip(meant).collect();
        assert_eq!(
            asked, meant,
            "a list's item and an aside's end ask nothing; an act's name that goes on to \
             say what it does asks nothing; an order still asks, whatever opens its \
             sentence, comes after its capitals or stands in its brackets"
        );
    }

    #[test]
    fn a_line_naming_nothing_for_joel_to_do_isnt_his_to_try_and_is_named_by_what_landed() {
        let landings = [
            kept(
                "s",
                "o#1",
                "2026-11-11T11:00:00Z",
                "Terminal sessions held by mycelium now let go about 25 ms after their program \
                 ends.",
            ),
            kept(
                "s",
                "o#2",
                "2026-11-11T10:00:00Z",
                "After the next switch, open Agents.",
            ),
            kept(
                "s",
                "o#3",
                "2026-11-11T09:00:00Z",
                "Once core pins it, type ergodox --help and then press Return.",
            ),
        ];
        let (records, _) = landed(landings.iter(), &[], &Reading::default(), now());
        let named: Vec<(&Value, &Value)> = records[..3]
            .iter()
            .map(|one| (&one["landed"]["name"], &one["landed"]["tries"]))
            .collect();
        assert_eq!(
            named,
            [
                (&json!("Land o#1"), &json!(false)),
                (&json!("After the next switch, open Agents."), &json!(true)),
                (
                    &json!("Once core pins it, type ergodox --help and then press Return."),
                    &json!(true)
                ),
            ],
            "only a line with a part opening with an act asks, and is named by it"
        );
    }

    #[test]
    fn a_lines_first_sentence_ends_only_at_a_stop_before_a_space() {
        assert_eq!(
            first_sentence("Try core.nix's help in a terminal. Then more."),
            (
                "Try core.nix's help in a terminal.".to_owned(),
                "Then more."
            ),
            "a stop inside a word goes on; the first before a space ends it, kept"
        );
        assert_eq!(
            first_sentence("Does it wake? It should."),
            ("Does it wake?".to_owned(), "It should."),
            "a question keeps its mark"
        );
        assert_eq!(
            first_sentence("Open Agents"),
            ("Open Agents.".to_owned(), ""),
            "one with no stop is all its first sentence, given one"
        );
    }

    #[test]
    fn a_landing_of_cores_waits_for_the_switch_that_brings_it_before_to_try_holds_it() {
        let core = |reference: &str, at: &str| {
            let mut one = kept("s", reference, at, "Open Machine \u{203a} Heat.");
            one["repo"] = json!("Jitsusama/core.nix");
            one
        };
        let landings = [
            core("core.nix#4178", "2026-11-11T11:00:00Z"),
            core("core.nix#4177", "2026-11-11T10:00:00Z"),
        ];
        let (mut records, _) = landed(landings.iter(), &[], &Reading::default(), now());
        let _ = held_for_switch(&mut records, &Carried::of(&[4177]));
        let tries: Vec<(&Value, &Value)> = records[..2]
            .iter()
            .map(|one| (&one["landed"]["ref"], &one["landed"]["tries"]))
            .collect();
        assert_eq!(
            tries,
            [
                (&json!("core.nix#4178"), &json!(false)),
                (&json!("core.nix#4177"), &json!(true)),
            ],
            "only the one a switch brought asks to be tried; the other stays in Landed"
        );
        let waiting: Vec<&Value> = records
            .iter()
            .filter(|one| one["kind"] == TRY)
            .map(|one| &one["try"]["landing"])
            .collect();
        assert_eq!(
            waiting,
            [&records[1]["key"]],
            "To Try holds only the one carried, the other not even as coming"
        );
    }

    #[test]
    fn a_landing_still_in_its_sessions_presence_waits_for_its_switch_too() {
        // As the harness says one there: no repository, no session.
        let said = json!([{"ref": "core.nix#4178", "at": "2026-11-11T11:00:00Z",
            "what": "Land core.nix#4178", "person": "Open Machine \u{203a} Heat."}]);
        let here = session("s-here", "HERE01", &said);
        let sessions = [Session(&here)];
        let (mut records, _) = landed([].iter(), &sessions, &Reading::default(), now());
        assert_eq!(
            records[0]["landed"]["tries"],
            json!(true),
            "it asks to be tried until what runs is weighed"
        );
        let _ = held_for_switch(&mut records, &Carried::of(&[4177]));
        assert_eq!(
            records[0]["landed"]["tries"],
            json!(false),
            "one of core's no switch brought waits, though it says no repository"
        );
        assert!(
            records.iter().all(|one| one["kind"] != TRY),
            "and To Try holds it not even as coming"
        );
    }

    /// The drawer the `at`th landing names, served apart from it.
    fn drawer_of(records: &[Value], at: usize) -> &Value {
        let key = &records[at]["landed"]["drawer"];
        assert!(
            key.is_string(),
            "a landing names its drawer by its key, not {key}"
        );
        &records
            .iter()
            .find(|one| one["key"] == *key && one["kind"] == DRAWER)
            .expect("the drawer a landing names is served")["drawer"]
    }

    #[test]
    fn each_landing_for_you_holds_is_a_try_naming_it_and_when_it_was_read() {
        let try_it = "After the next switch, open Agents.";
        let landings = [
            kept("s", "o#1", "2026-11-11T11:00:00Z", try_it),
            kept("s", "o#2", "2026-11-11T10:00:00Z", try_it),
            kept("s", "o#3", "2026-11-11T09:00:00Z", try_it),
            kept("s", "o#4", "2026-11-11T08:00:00Z", "Nothing to try."),
        ];
        let read = Reading {
            at: BTreeMap::from([
                ("s o#2 2026-11-11T10:00:00Z".to_owned(), Some(1000)),
                ("s o#3 2026-11-11T09:00:00Z".to_owned(), None),
            ]),
            withdrawn: BTreeMap::new(),
            quiet_from: None,
        };
        let (records, _) = landed(landings.iter(), &[], &read, now());
        let tries: Vec<(&Value, &Value)> = records
            .iter()
            .filter(|one| one["kind"] == TRY)
            .map(|one| (&one["try"]["landing"], &one["try"]["read"]))
            .collect();
        assert_eq!(
            tries,
            [
                (
                    &json!("landed:agents:s o#1 2026-11-11T11:00:00Z"),
                    &Value::Null
                ),
                (
                    &json!("landed:agents:s o#2 2026-11-11T10:00:00Z"),
                    &json!(1000)
                ),
            ],
            "the one waiting, then the one read with when; none read before when was kept, \
             none asking nothing"
        );
    }
}

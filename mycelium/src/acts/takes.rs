//! The one word an act takes of whoever asks it, where its machine
//! says it takes one (`takes`): the shape any word has, the hosts a
//! row may name, whether a word is an https address on one of them,
//! and what refuses every other.
//!
//! Cloud machines are to have the same access as the person's own. A
//! session on a worker machine reads a signed-in page through the
//! machine that holds the sign-in, so an act there is told which
//! page. An act took nothing of its asker's, and what it takes now
//! is as little as that needs: one word, of one kind, on a host its
//! machine names. The node that declares the row judges the word
//! before anything runs and hands it to the act's program as its one
//! last word, through no shell. A word is never dropped: an act that
//! takes none refuses the ask that hands one, and a node from before
//! the key leaves a row that says it out whole.
//!
//! The host is compared byte for byte with those the row names, so
//! an address that says an account, a port or a host in capitals is
//! on none of them, however a browser would read it. A refusal never
//! says the word back: a model reads it, and the word came from one.

use serde::Deserializer;

use super::TELLS;

/// The most bytes an act's word holds.
pub const WORD_MOST: usize = 2048;

/// The most bytes a host's name holds.
const HOST_MOST: usize = 253;

/// How many of the hosts a row names a refusal says before it counts
/// the rest.
const HOSTS_SAID: usize = 8;

/// What refuses a word in no shape one has ([`worded`]), wherever it
/// is asked: said before any machine is asked anything.
pub const SHAPELESS: &str = "an act's word is one to 2048 bytes of printable ASCII with no \
                             space, quote or backslash, and this ask's is not, so nothing is \
                             asked: ask it as `mycelium act NAME --on MACHINE -- WORD`";

/// What refuses a word said beside a command: neither is asked.
pub const ONLY_AN_ACTS: &str = "only an act takes a word, and this ask names a command, so \
                                nothing is asked: ask a run by its command alone";

/// What refuses a word from an asker its own node judges strictly
/// fenced: such an asker reads what is not the person's, and an act
/// that takes a word reads the person's own for whoever asks.
pub const STRICT_HANDS_NONE: &str = "this node judges its asker strictly fenced, and such \
                                     an asker hands an act no word, since the act may read \
                                     for it what is the person's, so nothing is asked: ask \
                                     it from a session fenced looser than strict";

/// Whether `word` is in the shape an act's word has: one to
/// [`WORD_MOST`] bytes, each printable ASCII and none a space, a
/// quote of any kind or a backslash. It is kept in records and
/// handed to a program, so it holds nothing that breaks a line or
/// that a shell reading it by mistake would close a word at.
#[must_use]
pub fn worded(word: &str) -> bool {
    let letter = |one: u8| one.is_ascii_graphic() && !b"\"'`\\".contains(&one);
    !word.is_empty() && word.len() <= WORD_MOST && word.bytes().all(letter)
}

/// What an act takes, as its row says it: the hosts an https address
/// may be on, the most input it is fed ([`super::input`]), or both.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Takes {
    /// The hosts its one word may be on, each a name as [`hosted`]
    /// takes one; nothing where the row says no `https`, so the act
    /// takes no word. No host at all where the row named them, or
    /// its `takes` whole, in any other shape, which runs for no ask
    /// ([`refuses_all`]).
    pub https: Option<Vec<String>>,
    /// The most bytes of input it is fed; nothing where the row
    /// says no `input`, so the act is fed none. None of them
    /// ([`super::input::UNNAMED`]) where the row named them in any
    /// other shape, which runs for no ask too.
    pub input: Option<u64>,
}

impl Takes {
    /// What refuses every ask for the act `name` on `machine`,
    /// where its row says what it takes in no shape: the hosts of
    /// its word ([`refuses_all`]), then the most input it is fed
    /// ([`super::input::refuses_all`]).
    pub(super) fn unread(&self, machine: &str, name: &str) -> Option<String> {
        if self.https.as_ref().is_some_and(Vec::is_empty) {
            return Some(refuses_all(machine, name));
        }
        (self.input == Some(super::input::UNNAMED))
            .then(|| super::input::refuses_all(machine, name))
    }
}

/// Whether `name` is a host's: one to [`HOST_MOST`] small letters,
/// digits, dots and dashes, opening and ending with a letter or
/// digit, with no two dots together. So it is no address, and names
/// no account and no port.
fn hosted(name: &str) -> bool {
    let ends =
        |one: Option<u8>| one.is_some_and(|one| one.is_ascii_lowercase() || one.is_ascii_digit());
    let letter = |one: u8| one.is_ascii_lowercase() || one.is_ascii_digit() || b".-".contains(&one);
    name.len() <= HOST_MOST
        && ends(name.bytes().next())
        && ends(name.bytes().last())
        && name.bytes().all(letter)
        && !name.contains("..")
}

/// The hosts `said` names, where it is a list and each is a host's
/// name ([`hosted`]); none in any other shape.
fn hosts(said: &serde_json::Value) -> Option<Vec<String>> {
    let named: Option<Vec<String>> = (said.as_array()?.iter())
        .map(|one| one.as_str().filter(|one| hosted(one)).map(str::to_owned))
        .collect();
    named
}

/// What `said`, a row's `takes`, names: `{"https": [hosts]}`,
/// `{"input": bytes}` or both, and nothing else. Said in any other
/// shape it names no host, as a row whose hosts are none does.
fn named(said: &serde_json::Value) -> Takes {
    let keys = ["https", "input"];
    let said = (said.as_object())
        .filter(|said| !said.is_empty() && said.keys().all(|key| keys.contains(&key.as_str())));
    let Some(said) = said else {
        return Takes {
            https: Some(Vec::new()),
            input: None,
        };
    };
    let most = |said| super::input::most(said).unwrap_or(super::input::UNNAMED);
    Takes {
        https: (said.get("https")).map(|said| hosts(said).unwrap_or_default()),
        input: said.get("input").map(most),
    }
}

/// A row's `takes` as a row reads it: what it names, or none where
/// it is in no shape, never a row that can't be read. Read past, a
/// row that meant to hold its word to some hosts would take none or
/// any; left out whole, its asker would be told the machine declares
/// no such act, which is false. So it stays an act that runs for no
/// ask, and says why.
///
/// # Errors
///
/// Only where the row itself can't be read.
pub(super) fn declared<'de, D: Deserializer<'de>>(row: D) -> Result<Option<Takes>, D::Error> {
    let said = crate::heard::word(row)?;
    Ok(Some(named(&said)))
}

/// What refuses the act `name` on `machine` whose row says it takes
/// a word and names no host, or what is no host's name: what would
/// mend it, whose that is and who is told.
fn refuses_all(machine: &str, name: &str) -> String {
    format!(
        "{machine}'s act {name} names the hosts its word may be on, and what it names is \
         none or no host's name, so it is run for no ask. What mends it is its \
         declaration naming each host in small letters, digits, dots and dashes, or \
         leaving \"takes\" out, in {machine}'s configuration, which is for whoever keeps \
         {machine} to bring about. No ask runs {name} there until then: {TELLS}"
    )
}

/// The hosts a refusal says: the first [`HOSTS_SAID`], and how many
/// more there are, so a long declaration fills no refusal.
fn listed(hosts: &[String]) -> String {
    let said = hosts.len().min(HOSTS_SAID);
    let (first, more) = hosts.split_at(said);
    match more.len() {
        0 => first.join(", "),
        more => format!("{} and {more} more", first.join(", ")),
    }
}

/// Whether `word` is an https address on one of `hosts`: it opens
/// with `https://`, in small letters, and what follows up to the
/// first slash, question mark or hash, or to its end, is one of
/// them, byte for byte.
fn on_one(word: &str, hosts: &[String]) -> bool {
    let Some(rest) = word.strip_prefix("https://") else {
        return false;
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or(rest);
    hosts.iter().any(|one| one == host)
}

/// Holds the `word` an ask hands the act `name` on `machine` to what
/// its row `takes`: none for an act that takes none, one that is
/// only fed among them, and for one that takes a word, an https
/// address on a host the row names.
///
/// # Errors
///
/// Where a word is handed an act that takes none, none an act that
/// takes one, or one that is no such address, each ending with the
/// ask that works and none saying the word back.
pub fn held(
    machine: &str,
    name: &str,
    takes: Option<&Takes>,
    word: Option<&str>,
) -> Result<(), String> {
    let alone = format!("`mycelium act {name} --on {machine}`");
    let worded = format!("`mycelium act {name} --on {machine} -- https://HOST/PAGE`");
    match (takes.and_then(|takes| takes.https.as_deref()), word) {
        (None, None) => Ok(()),
        (None, Some(_)) => Err(format!(
            "{machine}'s act {name} takes no word, and this ask hands it one, so nothing \
             is run: ask it by its name alone, as {alone}"
        )),
        (Some(_), None) => Err(format!(
            "{machine}'s act {name} takes one word, an https address, and this ask hands \
             it none, so nothing is run: ask it as {worded}"
        )),
        (Some(hosts), Some(word)) if on_one(word, hosts) => Ok(()),
        (Some(hosts), Some(_)) => Err(format!(
            "{machine}'s act {name} takes one https address whose host is one of: {}. \
             This ask's word is no such address, so nothing is run: ask it as {worded}",
            listed(hosts)
        )),
    }
}

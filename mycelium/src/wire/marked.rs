//! The person's marks, as a socket is asked to keep one and asked of
//! one, and what a node answers of one it holds.
//!
//! Three words here are called typed, and each is another thing.
//! [`super::Typed`] is what a session asking a start says the person
//! typed to it, its `line` the sum of that line. [`TypedLine`] is a
//! pi's word to its own node that a line was typed in it, its `sha`
//! the sum of that line. And `typed` on a steer's mark
//! ([`SteerMark`], [`SteerCrossed`]) is whether the node laid on the
//! steer's line that the person typed its words; on a start's mark,
//! which is a [`SteerMark`] too, it is whether the sprout said its
//! words were typed where it was asked ([`super::Sprout`]'s
//! `typed_here`). A `sha` is always a SHA-256 in 64 lowercase hex
//! digits: of a line's words whole, as UTF-8, for a typed line, of
//! the inbox file's bytes whole for a steer, and of the first words
//! a start hands its session, whole, for a start ([`WasStarted`]).
//!
//! One word here names no sum and keeps no mark: [`Keyed`], the
//! portal's that the person's keys went to a cell, by which the node
//! keeps only when it last saw them write to that cell.
//!
//! An ask of the wrong shape is still an ask ([`Said`]): it is
//! refused in the words this file keeps, which the page of the
//! protocol says too, and never in a parser's, so its asker can tell
//! a node that knows these words from one before them.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::typed::is_a_hash;

/// The most bytes a session is named in.
pub const SESSION_MOST: usize = 256;

/// The most bytes a steer's file is named in.
pub const NAME_MOST: usize = 128;

/// The most bytes an address is said in: a file's name, since an
/// inbox is a folder named by one.
pub const ADDRESS_MOST: usize = 255;

/// The most bytes a machine is named in, a file's name too.
pub const MACHINE_MOST: usize = 255;

/// Why a `session` is refused.
pub const SESSION: &str = "`session` is a session's id in 1 to 256 bytes, and this isn't one: say \
                           the id its presence says";

/// Why a `sha` is refused.
pub const SHA: &str = "`sha` is a SHA-256 in 64 lowercase hex digits, and this isn't one: say the \
                       SHA-256 of the words' bytes in lowercase hex";

/// Why an `at` is refused: here where it is no whole number of
/// milliseconds since 1970, and by the node where it is further
/// than a minute from its clock.
pub const AT: &str = "`at` is when the line was typed, in whole milliseconds since 1970 and \
                      within 60 seconds of this node's clock, and this isn't: say `Typed` as the \
                      line is typed";

/// Why an `address` is refused.
pub const ADDRESS: &str = "`address` is an address a steer reaches, of letters and digits alone, \
                           and this isn't one: say the one the inbox is named by";

/// Why a `name` is refused.
pub const NAME: &str = "`name` is a steer's file's name as it was delivered, in 1 to 128 bytes \
                        with no `/`, and this isn't one: say the file's own name";

/// Why a `from` is refused.
pub const FROM: &str = "`from` is the machine a steer crossed from, by its name, and this is no \
                        machine's name: say the machine at the link's other end";

/// Why a `machine` is refused.
pub const MACHINE: &str = "`machine` is the machine a cell stands on, by its name, and this is \
                           no machine's name: say the machine the node's record of the cell names";

/// Why a `surface` is refused, after the name of the machine whose
/// node refuses it.
pub const SURFACE: &str = "takes no such `surface`: it is which of the person's surfaces asked \
                           a steer, in 1 to 32 lowercase letters. Say the word its node \
                           proved, or leave it out";

/// What an ask of a mark says: the ask where it has its shape, and
/// else why it hasn't, in the words its asker is refused in. It
/// reads whatever was said, so the socket's reader of an ask refuses
/// none of these for its shape, and it is written as it was read,
/// one that had no shape as `null`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Said<T>(pub Result<T, &'static str>);

/// An ask of a mark that [`Said`] reads.
pub trait Shaped: Sized {
    /// The ask `said` is.
    ///
    /// # Errors
    ///
    /// The words it is refused in, where it has another shape.
    fn shaped(said: &Value) -> Result<Self, &'static str>;
}

impl<'de, T: Shaped> Deserialize<'de> for Said<T> {
    fn deserialize<D: serde::Deserializer<'de>>(said: D) -> Result<Self, D::Error> {
        crate::heard::word(said).map(|said| Self(T::shaped(&said)))
    }
}

impl<T: Serialize> Serialize for Said<T> {
    fn serialize<S: serde::Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        match &self.0 {
            Ok(ask) => ask.serialize(to),
            Err(_) => to.serialize_unit(),
        }
    }
}

/// A pi's word to its own node that the person typed a line at its
/// terminal: `{"session", "sha", "at"}`. `session` is the session's
/// id, in 1 to [`SESSION_MOST`] bytes; `sha` the sum of the line's
/// words; `at` when it was typed, in whole milliseconds since 1970
/// and none before it, which the node holds to within a minute of
/// its own clock. A key it knows none of is passed over.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TypedLine {
    /// The session the line was typed in.
    pub session: String,
    /// The sum of the line's words.
    pub sha: String,
    /// When it was typed, in milliseconds since 1970.
    pub at: i64,
}

impl TypedLine {
    /// Why one that names less than its three words is refused.
    pub const FIELDS: &'static str = "`Typed` names a session, a sha and a time, as {\"session\", \
                                      \"sha\", \"at\"}, and this doesn't: say all three";
}

impl Shaped for TypedLine {
    fn shaped(said: &Value) -> Result<Self, &'static str> {
        let said = all_of(said, &["session", "sha", "at"]).ok_or(Self::FIELDS)?;
        let at = said["at"].as_i64().filter(|at| *at >= 0);
        Ok(Self {
            session: session(&said["session"]).ok_or(SESSION)?,
            sha: sha(&said["sha"]).ok_or(SHA)?,
            at: at.ok_or(AT)?,
        })
    }
}

/// An ask whether a line of a sum was typed: `{"sha"}`, and a
/// `session` beside it where only that session's mark is asked of.
/// A `session` said as `null` names none, and any other key is
/// refused.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WasTyped {
    /// The sum asked of.
    pub sha: String,
    /// The one session whose mark is asked of, where one is named.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
}

impl WasTyped {
    /// Why one that names no sum is refused.
    pub const FIELDS: &'static str = "`WasTyped` names a sha, as {\"sha\"}, and a session beside \
                                      it or none, and this doesn't: say the sum asked of";
    /// Why one that names a key beside its two is refused.
    pub const MORE: &'static str = "`WasTyped` names a sha and a session and nothing else, and \
                                    this names more: say those two alone";
}

impl Shaped for WasTyped {
    fn shaped(said: &Value) -> Result<Self, &'static str> {
        let said = all_of(said, &["sha"]).ok_or(Self::FIELDS)?;
        if said.keys().any(|key| key != "sha" && key != "session") {
            return Err(Self::MORE);
        }
        let named = said.get("session").filter(|named| !named.is_null());
        Ok(Self {
            sha: sha(&said["sha"]).ok_or(SHA)?,
            session: named
                .map(|named| session(named).ok_or(SESSION))
                .transpose()?,
        })
    }
}

/// A session's ask of a steer it took from its inbox, whether the
/// node that delivered it saw the person ask it:
/// `{"address", "name", "sha"}`. `address` is the address the inbox
/// is named by, of letters and digits alone, kept in capitals as an
/// inbox is named; `name` the file's name as it was delivered, in 1
/// to [`NAME_MOST`] bytes; `sha` the sum of the file's bytes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WasSteered {
    /// The address the inbox is named by.
    pub address: String,
    /// The file's name.
    pub name: String,
    /// The sum of the file's bytes.
    pub sha: String,
}

impl WasSteered {
    /// Why one that names less than its three words is refused.
    pub const FIELDS: &'static str = "`WasSteered` names an address, a name and a sha, as \
                                      {\"address\", \"name\", \"sha\"}, and this doesn't: say all \
                                      three";
}

impl Shaped for WasSteered {
    fn shaped(said: &Value) -> Result<Self, &'static str> {
        let said = all_of(said, &["address", "name", "sha"]).ok_or(Self::FIELDS)?;
        Ok(Self {
            address: address(&said["address"]).ok_or(ADDRESS)?,
            name: name(&said["name"]).ok_or(NAME)?,
            sha: sha(&said["sha"]).ok_or(SHA)?,
        })
    }
}

/// A session's ask of the first words it was handed as it started,
/// whether the node began that start for an asker it saw was the
/// person's own login: `{"session", "sha"}`. `session` is the id of
/// the session that asks, in 1 to [`SESSION_MOST`] bytes; `sha` the
/// sum of those first words. It is answered a [`SteerMark`], to the
/// first session that asks and to it again.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WasStarted {
    /// The session that asks.
    pub session: String,
    /// The sum of the first words it was handed.
    pub sha: String,
}

impl WasStarted {
    /// Why one that names less than its two words is refused.
    pub const FIELDS: &'static str = "`WasStarted` names a session and a sha, as {\"session\", \
                                      \"sha\"}, and this doesn't: say both";
}

impl Shaped for WasStarted {
    fn shaped(said: &Value) -> Result<Self, &'static str> {
        let said = all_of(said, &["session", "sha"]).ok_or(Self::FIELDS)?;
        Ok(Self {
            session: session(&said["session"]).ok_or(SESSION)?,
            sha: sha(&said["sha"]).ok_or(SHA)?,
        })
    }
}

/// A link's end asking its node to mark a steer that crossed its
/// link, before it names the steer's file in an inbox:
/// `{"from", "address", "name", "sha", "typed", "surface"}`. `from`
/// is the machine the steer crossed from; `address`, `name` and
/// `sha` are as [`WasSteered`] says them; `typed` is whether the end
/// laid on the steer's line that the person typed its words;
/// `surface` is which of the person's surfaces asked it, as that
/// machine's node proved and its link carried, left out or `null`
/// where it proved none.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SteerCrossed {
    /// The machine the steer crossed from.
    pub from: String,
    /// The address the inbox is named by.
    pub address: String,
    /// The file's name.
    pub name: String,
    /// The sum of the file's bytes.
    pub sha: String,
    /// Whether the line says the person typed its words.
    pub typed: bool,
    /// The surface the machine it crossed from proved asked it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub surface: Option<String>,
}

impl SteerCrossed {
    /// Why one that names less than its five words is refused.
    pub const FIELDS: &'static str = "`SteerCrossed` names where a steer crossed from, its \
                                      address, its name, its sha and whether it was typed, and \
                                      this doesn't: say all five";
}

impl Shaped for SteerCrossed {
    fn shaped(said: &Value) -> Result<Self, &'static str> {
        let all = ["from", "address", "name", "sha", "typed"];
        let said = all_of(said, &all).ok_or(Self::FIELDS)?;
        Ok(Self {
            from: machine(&said["from"]).ok_or(FROM)?,
            address: address(&said["address"]).ok_or(ADDRESS)?,
            name: name(&said["name"]).ok_or(NAME)?,
            sha: sha(&said["sha"]).ok_or(SHA)?,
            typed: said["typed"].as_bool().ok_or(Self::FIELDS)?,
            surface: surface(said.get("surface"))?,
        })
    }
}

/// The portal's word to the node of the machine it runs on that a
/// key of the person's was handed to a cell's terminal:
/// `{"address", "machine"}`, the cell's address, of letters and
/// digits alone, kept in capitals as an inbox is named, and the
/// machine it stands on, each as the node's own record of the cell
/// says it. It bears no key and no word of the person's. A key it
/// knows none of is passed over.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Keyed {
    /// The address the cell goes by.
    pub address: String,
    /// The machine the cell stands on.
    pub machine: String,
}

impl Keyed {
    /// Why one that names less than its two words is refused.
    pub const FIELDS: &'static str = "`Keyed` names a cell's address and the machine it stands \
                                      on, as {\"address\", \"machine\"}, and this doesn't: say \
                                      both";
}

impl Shaped for Keyed {
    fn shaped(said: &Value) -> Result<Self, &'static str> {
        let said = all_of(said, &["address", "machine"]).ok_or(Self::FIELDS)?;
        Ok(Self {
            address: address(&said["address"]).ok_or(ADDRESS)?,
            machine: machine(&said["machine"]).ok_or(MACHINE)?,
        })
    }
}

/// What a node answers the portal's word it kept ([`Keyed`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeysKept {
    /// The seconds its asker leaves before its next word of that
    /// cell: the node keeps one time an address, so a word sooner
    /// tells it nothing more.
    pub again_s: u32,
}

/// What a node holds of a line a pi said the person typed, as it
/// answers [`WasTyped`]. `joined` and `fenced` are the node's own
/// reading as the line was said, never the pi's word.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TypedMark {
    /// When the pi said it was typed, in milliseconds since 1970.
    pub at: i64,
    /// The session it was typed in.
    pub session: String,
    /// The machine of the node that holds the mark.
    pub machine: String,
    /// Whether a terminal was joined to the session then: none where
    /// the node couldn't count, said always and written `null`.
    #[serde(default)]
    pub joined: Option<bool>,
    /// Whether the node read the session's commands as fenced away
    /// from its pi then.
    pub fenced: bool,
}

/// What a node holds of a steer it delivered, or of a start it began
/// here, for an asker it saw was the person's own login, as it
/// answers [`WasSteered`], once, or [`WasStarted`], one session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SteerMark {
    /// The surface the node proved asked: none where it proved the
    /// person's login and no surface, said always and written `null`.
    #[serde(default)]
    pub surface: Option<String>,
    /// When the node marked it, on its own clock, in milliseconds
    /// since 1970.
    pub at: i64,
    /// Whether the steer's line says the person typed its words, or
    /// the start's sprout said they were typed where it was asked.
    pub typed: bool,
}

/// What `said` says key by key, where it is an object that says each
/// of `keys`.
pub(super) fn all_of<'a>(said: &'a Value, keys: &[&str]) -> Option<&'a Map<String, Value>> {
    let said = said.as_object()?;
    keys.iter()
        .all(|key| said.contains_key(*key))
        .then_some(said)
}

/// The surface `said` names: none where it is left out or `null`,
/// and refused where it is anything but a word a surface is named
/// by ([`super::Sprout::is_a_surface`]). The one judgement of a
/// surface said, for every ask that refuses one said wrongly.
///
/// # Errors
///
/// [`SURFACE`], where `said` is anything but such a word or none.
pub fn surface(said: Option<&Value>) -> Result<Option<String>, &'static str> {
    match said {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(word)) if super::Sprout::is_a_surface(word) => Ok(Some(word.clone())),
        Some(_) => Err(SURFACE),
    }
}

/// The session `said` names, where it is text of 1 to
/// [`SESSION_MOST`] bytes.
fn session(said: &Value) -> Option<String> {
    let said = said.as_str()?;
    (1..=SESSION_MOST)
        .contains(&said.len())
        .then(|| said.to_owned())
}

/// The sum `said` is, where it is one ([`is_a_hash`]).
fn sha(said: &Value) -> Option<String> {
    let said = said.as_str()?;
    is_a_hash(said).then(|| said.to_owned())
}

/// The machine `said` names, where it is a name safe as a folder's,
/// of no more than [`MACHINE_MOST`] bytes.
pub(super) fn machine(said: &Value) -> Option<String> {
    let named = said.as_str()?;
    let fits = named.len() <= MACHINE_MOST && crate::store::folders::safe(named).is_ok();
    fits.then(|| named.to_owned())
}

/// The address `said` is, in capitals as an inbox is named, where it
/// is 1 to [`ADDRESS_MOST`] letters and digits.
pub(super) fn address(said: &Value) -> Option<String> {
    let said = said.as_str()?;
    let fits = (1..=ADDRESS_MOST).contains(&said.len())
        && said.bytes().all(|byte| byte.is_ascii_alphanumeric());
    fits.then(|| said.to_ascii_uppercase())
}

/// The file's name `said` is, where it is text of 1 to [`NAME_MOST`]
/// bytes holding no `/`.
fn name(said: &Value) -> Option<String> {
    let said = said.as_str()?;
    ((1..=NAME_MOST).contains(&said.len()) && !said.contains('/')).then(|| said.to_owned())
}

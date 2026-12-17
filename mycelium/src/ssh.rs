//! What another machine's link key may run on this one. Its key is pinned
//! in this account's `authorized_keys` to `mycelium --realm REALM ssh
//! --from NAME`, so whatever its SSH client asks, this runs, and reads
//! what was asked from `SSH_ORIGINAL_COMMAND`. Only the three things a
//! machine asks of another are let through: its end of a link, joining a
//! session held here or a conversation a pi host here holds, and joining
//! through this machine a session held on another, which is served only
//! to the machine that made this one.
//! A link run so knows the machine at its far end is NAME, proven by its
//! key, and refuses an end saying it is another.

use std::ffi::OsStr;

use serde::de::{self, Visitor};

use crate::hosted_attach::{FEATURES, viewer};
use crate::link::Frame;
use crate::share::exchange::Say;

/// What a pinned key may ask, by the name [`Asked::name`] gives each.
/// [`asked`] refuses any ask not named here, so one added to [`Asked`]
/// is never served unlisted: it is refused until it is named here, and
/// naming it lists it in [`acts`].
pub const ASKS: [&str; 6] = [
    "link",
    "attach",
    "attach-hosted",
    "attach-on",
    "bulk",
    "attach-back",
];

/// Each kind of act a pinned key reaches on this machine, a line each:
/// each ask it may make as `ask NAME`, each kind of line it may say on
/// a bulk stream as `bulk NAME`, and each kind of frame its link may
/// carry as `frame NAME` and each kind of word of a quest shared over it
/// as `share NAME`, as the wire names them. What a frame or word carries
/// (a steer's act, a run's flags) isn't listed. The kinds of line, frame
/// and word are read from their own types, so one added there is listed
/// here unasked.
#[must_use]
pub fn acts() -> Vec<String> {
    let asks = ASKS.iter().map(|name| format!("ask {name}"));
    let lines = variants::<crate::bulk::lines::Sent>();
    let asks = asks.chain(lines.iter().map(|name| format!("bulk {name}")));
    let frames = variants::<Frame>()
        .iter()
        .map(|name| format!("frame {name}"));
    let says = variants::<Say>().iter().map(|name| format!("share {name}"));
    asks.chain(frames).chain(says).collect()
}

/// The names of enum `T`'s variants, as its `Deserialize` says them.
fn variants<T: for<'de> serde::Deserialize<'de>>() -> &'static [&'static str] {
    let mut read = Variants(&[]);
    let _ = T::deserialize(&mut read);
    read.0
}

/// A deserializer that reads nothing but keeps the variants an enum's
/// `Deserialize` names as it asks for one.
struct Variants(&'static [&'static str]);

impl<'de> de::Deserializer<'de> for &mut Variants {
    type Error = de::value::Error;

    fn deserialize_any<V: Visitor<'de>>(self, _: V) -> Result<V::Value, Self::Error> {
        Err(de::Error::custom("only an enum's variants are read"))
    }

    fn deserialize_enum<V: Visitor<'de>>(
        self,
        _: &'static str,
        variants: &'static [&'static str],
        _: V,
    ) -> Result<V::Value, Self::Error> {
        self.0 = variants;
        Err(de::Error::custom("its variants are read"))
    }

    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
        bytes byte_buf option unit unit_struct newtype_struct seq tuple
        tuple_struct map struct identifier ignored_any
    }
}

/// What a pinned key asked, of what it may.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Asked {
    /// This machine's end of a link, in the realm.
    Link,
    /// Joining the session held here by this id.
    Attach(String),
    /// Joining the session held here by this id for a terminal on
    /// another machine, through a pipe: what the asker sends goes to
    /// its holder as it came, and what the holder shows goes back
    /// ([`crate::hold::piped`]). An attach by name, so a key that may
    /// join a hold may join it so.
    AttachPiped(String),
    /// Joining a conversation a pi host here holds, by the host's key and
    /// the conversation's session id.
    AttachHosted {
        /// The pi host's key, such as `work-attended`.
        host: String,
        /// The conversation's pi session id.
        session: String,
    },
    /// Joining, through this machine, the session held by this id on
    /// another machine, by the words this machine's node says join it.
    AttachOn {
        /// The machine that holds it, by a name shaped as a machine's.
        machine: String,
        /// Its hold's id there, shaped as a hold's.
        id: String,
    },
    /// This machine's end of a bulk stream, in the realm: the parts
    /// of a carried session's scratch, landed where this machine
    /// keeps them ([`crate::bulk`]).
    Bulk,
    /// Joining back the window that waits here by this token, for
    /// the machine that dialled this one's link: what the asker
    /// sends goes to the window as it came, and what the window says
    /// goes back ([`crate::hold::back`]).
    AttachBack(String),
}

impl Asked {
    /// Its name among [`ASKS`].
    #[must_use]
    pub fn name(&self) -> &'static str {
        match self {
            Self::Link => "link",
            Self::Attach(_) | Self::AttachPiped(_) => "attach",
            Self::AttachHosted { .. } => "attach-hosted",
            Self::AttachOn { .. } => "attach-on",
            Self::Bulk => "bulk",
            Self::AttachBack(_) => "attach-back",
        }
    }
}

/// What `original`, the command a pinned key's client asked for, asks of
/// those it may in `realm`, or why it is refused.
///
/// A node asks `mycelium link --realm REALM` for a link and `mycelium
/// --realm REALM attach ID` to join a session, or `holds ID attach` as
/// it is spelt now, or `attach --host KEY --session ID` for a
/// conversation within a pi host, or `attach --piped ID` to join a
/// session for a terminal elsewhere, or `attach --back TOKEN` to join
/// back a window that waits here; the hosted one may end in `--by person` or
/// `--by agent` ([`by`]), each word plain,
/// since those are all that a node dials with, and a person's `mycelium
/// attach --through` asks `attach --on MACHINE ID`, a session held on
/// another machine joined through this one; and a node asks `mycelium
/// bulk --realm REALM` for a bulk stream, as it asks a link. Any
/// other words are refused, whatever program the first names.
///
/// An attach of a held session, in either spelling or with `--on`,
/// may end in `--viewers NAMES`, the features the asker's viewer
/// draws itself: a list held to the shape an attach holds its own
/// viewer's to, and refused whole where it breaks it.
///
/// # Errors
///
/// Anything else, including no command at all, which is a login.
pub fn asked(original: Option<&str>, realm: &str) -> Result<Asked, String> {
    let Some(original) = original else {
        return Err("a link key logs in to no shell".to_owned());
    };
    let words: Vec<&str> = original.split_ascii_whitespace().collect();
    let plain = |word: &&str| {
        word.bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-_./=:@%+,".contains(&byte))
    };
    if !words.iter().all(plain) {
        return Err(format!(
            "{original:?} isn't plain words, which a node asks in"
        ));
    }
    let realm_is = |asked: &str| {
        if asked == realm {
            Ok(())
        } else {
            Err(format!(
                "a link key of realm {realm} can't ask in realm {asked}"
            ))
        }
    };
    match words.as_slice() {
        [program, "link", "--realm", asked] if is_mycelium(program) => {
            realm_is(asked).map(|()| Asked::Link)
        }
        [program, "bulk", "--realm", asked] if is_mycelium(program) => {
            realm_is(asked).map(|()| Asked::Bulk)
        }
        // Ahead of an attach here, whose id would else read `--piped`.
        [program, "--realm", asked, "attach", "--piped", id] if is_mycelium(program) => {
            realm_is(asked).and_then(|()| piped(id))
        }
        // Ahead of an attach here, whose id would else read `--back`.
        [program, "--realm", asked, "attach", "--back", token] if is_mycelium(program) => {
            realm_is(asked).and_then(|()| back(token))
        }
        // Ahead of an attach here, whose id would else read `--on`.
        [
            program,
            "--realm",
            asked,
            "attach",
            "--on",
            machine,
            id,
            viewers @ ..,
        ] if is_mycelium(program) && ends_as_an_attach_may(viewers) => realm_is(asked)
            .and_then(|()| held_on(machine, id))
            .and_then(|ask| viewers_named(viewers).map(|()| ask)),
        [program, "--realm", asked, "attach", id, viewers @ ..]
        | [
            program,
            "--realm",
            asked,
            "holds",
            id,
            "attach",
            viewers @ ..,
        ] if is_mycelium(program) && ends_as_an_attach_may(viewers) => realm_is(asked)
            .and_then(|()| held(id))
            .and_then(|ask| viewers_named(viewers).map(|()| ask)),
        [
            program,
            "--realm",
            asked,
            "attach",
            "--host",
            host,
            "--session",
            session,
            by @ ..,
        ] if is_mycelium(program) && matches!(by, [] | ["--by", "person" | "agent"]) => {
            realm_is(asked)
                // A host its realm has none of is refused here, and so kept,
                // as any other ask a key may not make is.
                .and_then(|()| crate::hosted_attach::host_of(realm, host))
                .map(|()| Asked::AttachHosted {
                    host: (*host).to_owned(),
                    session: (*session).to_owned(),
                })
        }
        _ => Err(format!(
            "{original:?} isn't a link, an attach or a bulk stream, all a link key may ask"
        )),
    }
    .and_then(|ask| listed(ask, &ASKS))
}

/// Whose a view of a conversation a pi host holds is, as the words its
/// machine's link key asked in say it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum By {
    /// The person's, at the machine the key is of.
    Person,
    /// An agent's there, whose view is nobody's.
    Agent,
}

/// Whose view `original` says it asks, by its last two words: `--by
/// person` or `--by agent`. None where they say neither, as a client
/// from before it could say leaves them. It is the word of whatever
/// holds the far machine's key, read only of words [`asked`] took as
/// joining a conversation a pi host holds, which end so in no other
/// way.
#[must_use]
pub fn by(original: Option<&str>) -> Option<By> {
    let words: Vec<&str> = original?.split_ascii_whitespace().collect();
    match words.as_slice() {
        [.., "--by", "person"] => Some(By::Person),
        [.., "--by", "agent"] => Some(By::Agent),
        _ => None,
    }
}

/// Joining the session held as `id`, if it names one in the realm's own
/// hold folder: with no `/` it can't climb out to another realm's, and
/// with no leading `.` it can't name the folder's parent or a hidden file.
/// A holder gives no id that begins with a dash, so a word that does is
/// a flag's, and is refused here before anything is looked for by it.
fn held(id: &str) -> Result<Asked, String> {
    if id.contains('/') || id.starts_with(['.', '-']) {
        Err(format!("{id:?} names no session held in this realm"))
    } else {
        Ok(Asked::Attach(id.to_owned()))
    }
}

/// Joining the session held as `id` through a pipe, if it is shaped as
/// a holder's id: the one word of the asker's that picks what is
/// joined, so it is let be nothing else.
fn piped(id: &str) -> Result<Asked, String> {
    if shaped_as_a_holds_id(id) {
        Ok(Asked::AttachPiped(id.to_owned()))
    } else {
        Err(format!("{id:?} is shaped as no hold's id"))
    }
}

/// Joining back the window that waits by `token`, if it is shaped as
/// a window's token: the one word of the asker's that picks a socket,
/// so it is let be nothing else.
fn back(token: &str) -> Result<Asked, String> {
    if crate::hold::back::is_a_token(token) {
        Ok(Asked::AttachBack(token.to_owned()))
    } else {
        Err(format!("{token:?} is shaped as no window's token"))
    }
}

/// The most letters a machine's name has, as one label of a hostname.
const MACHINE_MOST: usize = 63;

/// Whether `name` is shaped as a machine's: letters, digits and dashes,
/// beginning with a letter or a digit, so it is one plain word that can
/// be no option of a command's and nothing a path is made of. That is
/// narrower than the names a realm keeps a machine by, which may hold
/// `_` or `@`: this word is read by another machine's shell and stands
/// where SSH may read a destination, in which `@` parts a login from
/// its host, so it is held to what one label of a hostname holds, and
/// a session on a machine named otherwise is opened through no worker.
#[must_use]
pub fn shaped_as_a_machine(name: &str) -> bool {
    name.len() <= MACHINE_MOST
        && name.starts_with(|first: char| first.is_ascii_alphanumeric())
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
}

/// Whether `id` is shaped as the id a holder is given: eight digits of
/// lower-case hex.
#[must_use]
pub fn shaped_as_a_holds_id(id: &str) -> bool {
    id.len() == 8
        && id
            .bytes()
            .all(|digit| matches!(digit, b'0'..=b'9' | b'a'..=b'f'))
}

/// Joining through this machine the session held as `id` on `machine`,
/// if each is shaped as what it names: they are the only words of the
/// asker's that pick what is run, and they pick among what this
/// machine's node says, so neither is let be anything else.
fn held_on(machine: &str, id: &str) -> Result<Asked, String> {
    if !shaped_as_a_machine(machine) {
        Err(format!("{machine:?} is shaped as no machine's name"))
    } else if !shaped_as_a_holds_id(id) {
        Err(format!("{id:?} is shaped as no hold's id"))
    } else {
        Ok(Asked::AttachOn {
            machine: machine.to_owned(),
            id: id.to_owned(),
        })
    }
}

/// Whether `ending`, the words after an attach of a held session's
/// own, is all such an attach may end in: nothing, or `--viewers` and
/// one word more.
fn ends_as_an_attach_may(ending: &[&str]) -> bool {
    matches!(ending, [] | ["--viewers", _])
}

/// Nothing, unless `ending` says a list of its viewer's features that
/// no viewer may say ([`viewer::named`]). A viewer that wraps an
/// attach names them in a variable, which a key's ask carries none
/// of, so the asker says them as words; they are the word of whatever
/// holds that machine's key, held here to the shape an attach holds
/// its own viewer's to and refused whole in the words it says
/// ([`viewer::REFUSED`]), the list standing where those name the
/// variable. A list that passes is read no further: an attach a key
/// asks says no features to the holder it joins.
fn viewers_named(ending: &[&str]) -> Result<(), String> {
    let [_, names] = ending else {
        return Ok(());
    };
    if viewer::named(Some(OsStr::new(names))).is_ok() {
        return Ok(());
    }
    let [first, second, last] = FEATURES;
    Err(format!(
        "{names:?} is no list of a viewer's features: it takes {} names at most with a \
         comma between, none said twice, each 1 to {} ASCII lowercase letters, digits and \
         dashes, and none of {first}, {second} and {last}, which attach says for itself",
        viewer::NAMES_MOST,
        viewer::NAME_LONGEST,
    ))
}

/// `ask`, if `asks` names it, so an ask added to [`Asked`] but not to
/// [`ASKS`] is refused rather than served unlisted.
fn listed(ask: Asked, asks: &[&str]) -> Result<Asked, String> {
    if asks.contains(&ask.name()) {
        Ok(ask)
    } else {
        Err(format!(
            "{} isn't among the asks a link key may make",
            ask.name()
        ))
    }
}

/// Whether `program` names the `mycelium` command, by any path.
fn is_mycelium(program: &str) -> bool {
    std::path::Path::new(program)
        .file_name()
        .is_some_and(|name| name == "mycelium")
}

#[cfg(test)]
mod tests;

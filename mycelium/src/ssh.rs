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

use serde::de::{self, Visitor};

use crate::link::Frame;
use crate::share::exchange::Say;

/// What a pinned key may ask, by the name [`Asked::name`] gives each.
/// [`asked`] refuses any ask not named here, so one added to [`Asked`]
/// is never served unlisted: it is refused until it is named here, and
/// naming it lists it in [`acts`].
pub const ASKS: [&str; 4] = ["link", "attach", "attach-hosted", "attach-on"];

/// Each kind of act a pinned key reaches on this machine, a line each:
/// each ask it may make as `ask NAME`, and each kind of frame its link may
/// carry as `frame NAME` and each kind of word of a quest shared over it
/// as `share NAME`, as the wire names them. What a frame or word carries
/// (a steer's act, a run's flags) isn't listed. The kinds of frame and
/// word are read from their own types, so one added there is listed here
/// unasked.
#[must_use]
pub fn acts() -> Vec<String> {
    let asks = ASKS.iter().map(|name| format!("ask {name}"));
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
}

impl Asked {
    /// Its name among [`ASKS`].
    #[must_use]
    pub fn name(&self) -> &'static str {
        match self {
            Self::Link => "link",
            Self::Attach(_) => "attach",
            Self::AttachHosted { .. } => "attach-hosted",
            Self::AttachOn { .. } => "attach-on",
        }
    }
}

/// What `original`, the command a pinned key's client asked for, asks of
/// those it may in `realm`, or why it is refused.
///
/// A node asks `mycelium link --realm REALM` for a link and `mycelium
/// --realm REALM attach ID` to join a session, or `holds ID attach` as
/// it is spelt now, or `attach --host KEY --session ID` for a
/// conversation within a pi host, which may end in `--by person` or
/// `--by agent` ([`by`]), each word plain,
/// since those are all that a node dials with, and a person's `mycelium
/// attach --through` asks `attach --on MACHINE ID`, a session held on
/// another machine joined through this one; any other words are
/// refused, whatever program the first names.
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
        [program, "--realm", asked, "attach", id]
        | [program, "--realm", asked, "holds", id, "attach"]
            if is_mycelium(program) =>
        {
            realm_is(asked).and_then(|()| held(id))
        }
        [program, "--realm", asked, "attach", "--on", machine, id] if is_mycelium(program) => {
            realm_is(asked).and_then(|()| held_on(machine, id))
        }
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
            "{original:?} isn't a link or an attach, all a link key may ask"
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
fn held(id: &str) -> Result<Asked, String> {
    if id.contains('/') || id.starts_with('.') {
        Err(format!("{id:?} names no session held in this realm"))
    } else {
        Ok(Asked::Attach(id.to_owned()))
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
/// a session on a machine named otherwise is opened through no room.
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
mod tests {
    use super::*;

    #[test]
    fn a_link_or_an_attach_in_its_realm_is_let_through() {
        assert_eq!(
            asked(Some("mycelium link --realm work"), "work"),
            Ok(Asked::Link),
            "a node's end of a link"
        );
        assert_eq!(
            asked(
                Some("/etc/profiles/per-user/joel/bin/mycelium link --realm work"),
                "work"
            ),
            Ok(Asked::Link),
            "by whatever path the dialler names it"
        );
        assert_eq!(
            asked(Some("mycelium --realm work attach 7bf12940"), "work"),
            Ok(Asked::Attach("7bf12940".to_owned())),
            "joining a held session"
        );
        assert_eq!(
            asked(Some("mycelium --realm work holds 7bf12940 attach"), "work"),
            Ok(Asked::Attach("7bf12940".to_owned())),
            "joining it as the holds tree spells it"
        );
        assert_eq!(
            asked(
                Some("mycelium --realm work attach --host work-attended --session 0193-ab"),
                "work"
            ),
            Ok(Asked::AttachHosted {
                host: "work-attended".to_owned(),
                session: "0193-ab".to_owned(),
            }),
            "joining a conversation a pi host holds"
        );
        assert!(
            asked(
                Some("mycelium --realm work attach --host home-attended --session 0193-ab"),
                "work"
            )
            .is_err_and(|why| why.contains("is no host of realm work")),
            "but not one in a host its realm has none of"
        );
    }

    // A view from another machine may be an agent's there, and an
    // agent's view is nobody's. So the words a link key's client asks
    // in may say whose the view is, after the session's id.
    #[test]
    fn a_hosted_attach_may_say_whose_view_it_is() {
        for by in ["person", "agent"] {
            let original = format!(
                "mycelium --realm work attach --host work-attended --session 0193-ab --by {by}"
            );
            assert_eq!(
                asked(Some(&original), "work"),
                Ok(Asked::AttachHosted {
                    host: "work-attended".to_owned(),
                    session: "0193-ab".to_owned(),
                }),
                "joining a conversation a pi host holds, said the {by}'s"
            );
        }
    }

    // Whose a view is said to be is one of two words, said once and
    // last. Anything else there is refused as any words a key may
    // not ask are, so no word is read as another's.
    #[test]
    fn a_hosted_attach_says_whose_view_it_is_in_those_words_alone() {
        for more in [
            "--by",
            "--by nobody",
            "--by=person",
            "--by person --by agent",
            "--by agent 0193-ab",
        ] {
            let original = format!(
                "mycelium --realm work attach --host work-attended --session 0193-ab {more}"
            );
            assert_eq!(
                asked(Some(&original), "work"),
                Err(format!(
                    "{original:?} isn't a link or an attach, all a link key may ask"
                )),
                "{more} says whose view it is in no words a key may"
            );
        }
    }

    #[test]
    fn the_acts_a_pinned_key_reaches_are_these_alone() {
        // Pins what a linked machine's key reaches here, so an act added
        // fails until it is named below, and then core's acts check.
        let asked = [
            Asked::Link,
            Asked::Attach("7bf12940".to_owned()),
            Asked::AttachHosted {
                host: "work-attended".to_owned(),
                session: "0193-ab".to_owned(),
            },
            Asked::AttachOn {
                machine: "tern".to_owned(),
                id: "7bf12940".to_owned(),
            },
        ];
        assert_eq!(
            asked.iter().map(Asked::name).collect::<Vec<_>>(),
            ASKS,
            "each ask is named once"
        );
        let frames = [
            "Hello",
            "Have",
            "Message",
            "Presence",
            "Patch",
            "Ended",
            "Share",
            "Machine",
            "Start",
            "Steer",
            "Update",
            "Stood",
            "Stays",
            "Stops",
            "StartsOf",
            "Entries",
            "Entered",
            "Unentries",
            "Unbegun",
            "Weigh",
            "Stands",
            "Secret",
            "Take",
            "Carry",
            "End",
            "Follow",
            "Replies",
            "Run",
            "Ran",
            "Taken",
            "Unrun",
            "Feed",
            "FeedTaken",
            "Lend",
            "Lent",
            "Unlend",
            "Hypha",
            "Hands",
            "Ways",
            "Watched",
            "Senses",
            "Started",
            "HandedOver",
            "Carries",
        ];
        let says = ["Shares", "Holds", "Want", "Name", "Piece", "File"];
        let named: Vec<String> = ASKS
            .iter()
            .map(|name| format!("ask {name}"))
            .chain(frames.iter().map(|name| format!("frame {name}")))
            .chain(says.iter().map(|name| format!("share {name}")))
            .collect();
        assert_eq!(acts(), named, "an act was added or taken away");
    }

    #[test]
    fn a_session_held_on_another_machine_is_asked_by_its_machine_and_its_hold() {
        assert_eq!(
            asked(
                Some("mycelium --realm work attach --on tern 7bf12940"),
                "work"
            ),
            Ok(Asked::AttachOn {
                machine: "tern".to_owned(),
                id: "7bf12940".to_owned(),
            }),
            "joining through this machine a session held on another"
        );
        assert_eq!(
            asked(
                Some("mycelium --realm personal attach --on tern 7bf12940"),
                "work"
            ),
            Err("a link key of realm work can't ask in realm personal".to_owned()),
            "and in its own realm alone"
        );
    }

    #[test]
    fn a_session_on_another_machine_is_asked_in_no_words_but_a_machines_and_a_holds() {
        let longest = "a".repeat(63);
        for machine in ["tern", "Tern-2", "7tern", longest.as_str()] {
            let original = format!("mycelium --realm work attach --on {machine} 7bf12940");
            assert!(
                asked(Some(&original), "work").is_ok(),
                "{machine:?} is shaped as a machine's name"
            );
        }
        let longer = "a".repeat(64);
        for machine in [
            "-oProxyCommand=id",
            "-tern",
            "tern.example",
            "../tern",
            "tern_2",
            "worker@tern",
            "tern:22",
            longer.as_str(),
        ] {
            let original = format!("mycelium --realm work attach --on {machine} 7bf12940");
            assert_eq!(
                asked(Some(&original), "work"),
                Err(format!("{machine:?} is shaped as no machine's name")),
                "a machine named in other letters is refused"
            );
        }
        for id in [
            "7bf1294",
            "7bf129400",
            "7BF12940",
            "7bf1294g",
            "--host=x",
            "../7bf12",
            ".7bf1294",
        ] {
            let original = format!("mycelium --realm work attach --on tern {id}");
            assert_eq!(
                asked(Some(&original), "work"),
                Err(format!("{id:?} is shaped as no hold's id")),
                "a hold named in other letters is refused"
            );
        }
        for more in [
            "mycelium --realm work attach --on tern",
            "mycelium --realm work attach --on tern 7bf12940 -- ssh tern",
            "mycelium --realm work attach --on tern 7bf12940 --through-here",
            "mycelium --realm work attach --on tern --host work-attended --session 0193-ab",
            "mycelium --realm work holds 7bf12940 attach --on tern",
        ] {
            assert!(
                asked(Some(more), "work")
                    .is_err_and(|why| why.contains("isn't a link or an attach")),
                "{more:?} is no ask a key makes"
            );
        }
    }

    // Round council-20261206T214342956-000066 (F16, F19): a key's ask is
    // held to plain words before either shape is read, so nothing above
    // hands either a letter a shell reads; the end that asks holds a
    // peer's own text to the same two shapes, with no such sieve first.
    #[test]
    fn a_machines_name_and_a_holds_id_are_each_one_word_no_shell_reads() {
        for machine in ["tern", "Tern-2", "7tern"] {
            assert!(shaped_as_a_machine(machine), "{machine:?} names a machine");
        }
        for machine in [
            "",
            "tern;id",
            "$(id)",
            "`id`",
            "tern id",
            "tern'",
            "tern\"",
            "tern|id",
            "tern&",
            "tern>x",
            "tern\nid",
            "t\u{e9}rn",
            "-tern",
        ] {
            assert!(!shaped_as_a_machine(machine), "{machine:?} names none");
        }
        assert!(shaped_as_a_holds_id("7bf12940"), "a holder's id");
        for id in [
            "",
            "7bf1 294",
            "7bf1;294",
            "$(id)890",
            "7bf1294`",
            "7BF12940",
            "7bf1294\u{e9}",
            "7bf129400",
        ] {
            assert!(!shaped_as_a_holds_id(id), "{id:?} is no hold's id");
        }
    }

    #[test]
    fn anything_else_is_refused_saying_why() {
        let refused = |original: Option<&str>| asked(original, "work").err();
        assert_eq!(
            refused(None),
            Some("a link key logs in to no shell".to_owned()),
            "no command is a login"
        );
        assert_eq!(
            refused(Some("mycelium link --realm personal")),
            Some("a link key of realm work can't ask in realm personal".to_owned()),
            "another realm's link"
        );
        for other in [
            "sh -c id",
            "mycelium --realm work node",
            "mycelium link --realm work --state /tmp/elsewhere",
            "evil/mycelium-not link --realm work",
        ] {
            assert!(
                refused(Some(other)).is_some_and(|why| why.contains("isn't a link or an attach")),
                "{other:?} is refused"
            );
        }
        assert!(
            refused(Some("mycelium --realm work attach 'x; id'"))
                .is_some_and(|why| why.contains("isn't plain words")),
            "a quoted word is refused before it is read"
        );
    }

    #[test]
    fn an_attach_can_reach_no_other_realms_sessions() {
        for original in [
            "mycelium --realm work attach ../personal.held/7bf12940",
            "mycelium --realm work holds ../personal.held/7bf12940 attach",
            "mycelium --realm work attach /run/user/1000/personal.held/7bf12940",
            "mycelium --realm work attach ..",
            "mycelium --realm work attach .hidden",
        ] {
            assert!(
                asked(Some(original), "work")
                    .is_err_and(|why| why.contains("names no session held in this realm")),
                "{original:?} is refused"
            );
        }
    }

    #[test]
    fn an_ask_left_off_the_list_is_refused() {
        assert_eq!(
            listed(Asked::Link, &["attach", "attach-hosted"]),
            Err("link isn't among the asks a link key may make".to_owned()),
            "an ask the list doesn't name"
        );
        assert_eq!(listed(Asked::Link, &ASKS), Ok(Asked::Link), "one it names");
    }
}

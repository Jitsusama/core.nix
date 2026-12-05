//! Membership: which machines a node links with. A link's two ends each
//! say who they are first, and each end's membership admits the other or
//! refuses it before anything else crosses.
//!
//! A machine's identity today is what SSH proved when the link was dialled,
//! so membership checks only what each end says of itself. When links run
//! over keys of their own, membership is where a realm's enrolled keys are
//! checked, behind the same trait.

use serde::{Deserialize, Serialize};

/// What this end of a link speaks; an end refuses one that speaks another.
pub const VERSION: u32 = 1;

/// What an end of a link says of itself, first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each says on the wire what an end knows of, apart, so an older end leaves it out"
)]
pub struct Hello {
    /// Its machine's name.
    pub machine: String,
    /// Its realm.
    pub realm: String,
    /// The link's version it speaks.
    pub version: u32,
    /// Whether it says what its machine is, and keeps what the other end
    /// says; an end older than this does neither, and would end a link
    /// that sent it.
    #[serde(default)]
    pub facts: bool,
    /// Whether it carries starts, asked of its machine's node and
    /// answered; an end older than this does neither, and would end a
    /// link that asked.
    #[serde(default)]
    pub starts: bool,
    /// Whether it carries steers, writing them into its sessions' inboxes
    /// and carrying talks' replies back; an end older than this does
    /// neither, and would end a link that sent one.
    #[serde(default)]
    pub steers: bool,
    /// Whether its way to the other end's machine can release that machine
    /// once it hands over, as a provider's program can a machine it lent;
    /// only an end that dialled one says so, and an end older than this
    /// is never handed over to.
    #[serde(default)]
    pub releases: bool,
    /// Whether it carries asks to update its machine, handing one to its
    /// node when its key proved who asked and refusing it otherwise; an
    /// end older than this does neither, and would end a link that asked.
    #[serde(default)]
    pub updates: bool,
    /// Whether it carries runs, handing one to its node when its key
    /// proved who asked and refusing it otherwise, and streaming back what
    /// it says; an end older than this does neither, and would end a link
    /// that asked.
    #[serde(default)]
    pub runs: bool,
    /// Whether it carries the person's carry of a quest's sessions off
    /// its machine, running the carry there when its key proved the
    /// machine and the asking end saw the person ask, and refusing it
    /// otherwise; an end older than this does neither, and would end a
    /// link that asked.
    #[serde(default)]
    pub carries: bool,
    /// Whether it tells of the carries its machine's node ordered, and
    /// keeps those the other end tells of so the person sees them from
    /// here; an end older than this does neither, and would end a link
    /// that told it.
    #[serde(default)]
    pub shows: bool,
    /// Whether it carries an end of a session held on its machine, ending
    /// it there when its key proved the machine and the asker may end
    /// it, and refusing it otherwise; an end older than this does
    /// neither, and would end a link that asked.
    #[serde(default)]
    pub ends: bool,
    /// Whether it carries the end a starting cell asks of its own start,
    /// asking its node, which ends it only where it booked that start as
    /// an agent's relayed from the asking end's machine; an end older
    /// than this can't read who asks, and would end a link that asked.
    #[serde(default)]
    pub ends_starts: bool,
    /// Whether it carries the end a starting cell's orchestrator asks of
    /// that cell's start once the cell has ended, asking its node, which
    /// ends it as a starter's end, but not while the session it holds is
    /// at work or has steers unread; an end older than this can't read
    /// who asks, and would end a link that asked.
    #[serde(default)]
    pub ends_orphans: bool,
    /// Whether its node judges a reopening relayed to it, taking pi's
    /// bare resume of a session only where that session ended there; an
    /// end older than this takes one as any start, so none is asked of it.
    #[serde(default)]
    pub reopens: bool,
    /// Whether it carries lends of model calls, handing a worker's to its
    /// machine's lender and streaming back what it answers, and refusing
    /// every other machine's; an end older than this does neither, and
    /// would end a link that asked.
    #[serde(default)]
    pub lends: bool,
    /// Whether it keeps a session the other end parked as parked, its
    /// process gone and its address still there to send to, so it hears
    /// of one; an end older than this would take one as running.
    #[serde(default)]
    pub parks: bool,
    /// Whether its node runs the person's run sent to it as an agent's
    /// (`asked_by`) through a shell that reads no profile of its home and
    /// finds no tool there; an end older than this drops `asked_by` and
    /// runs it through the login shell, profile and all, so none is asked
    /// of it.
    #[serde(default)]
    pub plain_runs: bool,
    /// Whether it hands the lend it is handed on to its node, which lends
    /// its own sessions from it where it came from the machine that node
    /// borrows from; an end older than this would end a link that handed
    /// it one.
    #[serde(default)]
    pub hands: bool,
    /// Whether it takes a presence it was sent as what moved of it since
    /// ([`Frame::Patch`](super::Frame::Patch)), making it whole against
    /// the presence last heard; an end older than this would skip one and
    /// keep the presence it last had, so none is sent it.
    #[serde(default)]
    pub patches: bool,
    /// Whether it carries asks to take a signed build
    /// ([`Frame::Take`](super::Frame::Take)), handing one to its node
    /// when its key proved the machine whose node was asked and refusing
    /// it otherwise; an end older than this does neither, and would end
    /// a link that asked.
    #[serde(default)]
    pub takes: bool,
    /// Whether it answers a quest asked of its node
    /// ([`Frame::Hypha`](super::Frame::Hypha)), or refuses it saying
    /// why; an end older than this skips the frame, as one it can't
    /// read, so the asker would wait on an answer that never comes,
    /// and none is asked of it.
    #[serde(default)]
    pub hyphae: bool,
}

/// Which machines a node links with.
pub trait Membership: Send + Sync + 'static {
    /// What this end says of itself.
    fn hello(&self) -> Hello;

    /// Admits the other end, or says why not.
    fn admit(&self, other: &Hello) -> Result<(), String>;

    /// Whether the other end is proven to be the machine it says by more
    /// than its hello, as a pinned key proves it, so it may ask this
    /// machine to update. None is, unless the membership says so.
    fn proves(&self) -> bool {
        false
    }
}

/// A realm: every machine of the same realm, speaking the same version,
/// is admitted, and a machine never links with itself.
#[derive(Debug, Clone)]
pub struct Realm {
    /// The realm's name.
    pub name: String,
    /// This machine's name.
    pub machine: String,
}

impl Membership for Realm {
    fn hello(&self) -> Hello {
        Hello {
            machine: self.machine.clone(),
            realm: self.name.clone(),
            version: VERSION,
            facts: true,
            starts: true,
            steers: true,
            releases: false,
            updates: true,
            runs: true,
            carries: true,
            shows: true,
            ends: true,
            ends_starts: true,
            ends_orphans: true,
            reopens: true,
            lends: true,
            parks: true,
            plain_runs: true,
            hands: true,
            patches: true,
            takes: true,
            hyphae: false,
        }
    }

    fn admit(&self, other: &Hello) -> Result<(), String> {
        if other.version != VERSION {
            // Said so whoever reads it knows which machine to update, as
            // neither can link to update the other.
            let (older, newer) = if other.version < VERSION {
                (&other.machine, &self.machine)
            } else {
                (&self.machine, &other.machine)
            };
            return Err(format!(
                "{} speaks link version {} and {} {VERSION}, so they link again once {older}'s \
                 mycelium is as new as {newer}'s",
                other.machine, other.version, self.machine
            ));
        }
        if other.realm != self.name {
            return Err(format!(
                "{} is in realm {}, not {}",
                other.machine, other.realm, self.name
            ));
        }
        if other.machine == self.machine {
            return Err(format!(
                "{} is this machine, which never links with itself",
                other.machine
            ));
        }
        Ok(())
    }
}

/// A membership whose far end is proven to be one machine, as the key a
/// link was let in by is that machine's: what `by` admits, and only if it
/// says it is `far`.
#[derive(Debug, Clone)]
pub struct Proven<M> {
    /// What it otherwise admits by.
    pub by: M,
    /// The machine the far end is proven to be.
    pub far: String,
}

impl<M: Membership> Membership for Proven<M> {
    fn hello(&self) -> Hello {
        self.by.hello()
    }

    fn admit(&self, other: &Hello) -> Result<(), String> {
        self.by.admit(other)?;
        if other.machine == self.far {
            Ok(())
        } else {
            Err(format!(
                "this link came in by {}'s key, so it can't be {}",
                self.far, other.machine
            ))
        }
    }

    fn proves(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_proven_end_is_admitted_only_as_the_machine_its_key_is() {
        let proven = Proven {
            by: realm("work", "skiff"),
            far: "kestrel".to_owned(),
        };
        assert_eq!(
            proven.admit(&realm("work", "kestrel").hello()),
            Ok(()),
            "the machine its key is"
        );
        assert_eq!(
            proven.admit(&realm("work", "tern").hello()),
            Err("this link came in by kestrel's key, so it can't be tern".to_owned()),
            "another machine saying it is itself"
        );
        assert!(
            proven.admit(&realm("personal", "kestrel").hello()).is_err(),
            "and what its realm refuses still is"
        );
    }

    #[test]
    fn an_older_hello_takes_no_patches() {
        // Proves a hello from a build before patches, which names none,
        // reads as taking none, so it is sent each presence whole.
        let mut older =
            serde_json::to_value(realm("work", "kestrel").hello()).expect("a hello is written");
        let said = older
            .as_object_mut()
            .and_then(|fields| fields.remove("patches"));
        assert_eq!(said, Some(serde_json::Value::Bool(true)));
        let older: Hello = serde_json::from_value(older).expect("an older hello is read");
        assert!(!older.patches, "{older:?}");
    }

    #[test]
    fn an_older_hello_takes_no_build() {
        // Proves a hello from a build before takes, which names none,
        // reads as taking none, so it is asked to take no build.
        let mut older =
            serde_json::to_value(realm("work", "kestrel").hello()).expect("a hello is written");
        let said = older
            .as_object_mut()
            .and_then(|fields| fields.remove("takes"));
        assert_eq!(said, Some(serde_json::Value::Bool(true)));
        let older: Hello = serde_json::from_value(older).expect("an older hello is read");
        assert!(!older.takes, "{older:?}");
    }

    #[test]
    fn an_older_hello_answers_no_quest() {
        // Proves a hello from a build before quests were asked over a
        // link, which names no `hyphae`, reads as answering none, so
        // no quest is asked of an end that would skip the ask.
        let mut older =
            serde_json::to_value(realm("work", "kestrel").hello()).expect("a hello is written");
        let said = older
            .as_object_mut()
            .and_then(|fields| fields.remove("hyphae"));
        assert_eq!(said, Some(serde_json::Value::Bool(true)));
        let older: Hello = serde_json::from_value(older).expect("an older hello is read");
        assert!(!older.hyphae, "{older:?}");
    }

    fn realm(name: &str, machine: &str) -> Realm {
        Realm {
            name: name.to_owned(),
            machine: machine.to_owned(),
        }
    }

    #[test]
    fn a_machine_of_the_same_realm_is_admitted() {
        let skiff = realm("work", "skiff");
        assert_eq!(skiff.admit(&realm("work", "kestrel").hello()), Ok(()));
    }

    #[test]
    fn another_version_says_both_and_which_machine_brings_them_level() {
        let skiff = realm("work", "skiff");
        let at = |version| Hello {
            version,
            ..realm("work", "kestrel").hello()
        };
        assert_eq!(
            skiff.admit(&at(VERSION + 1)),
            Err(format!(
                "kestrel speaks link version {} and skiff {VERSION}, so they link again \
                 once skiff's mycelium is as new as kestrel's",
                VERSION + 1
            )),
            "a newer machine waits on this one"
        );
        assert_eq!(
            skiff.admit(&at(VERSION - 1)),
            Err(format!(
                "kestrel speaks link version {} and skiff {VERSION}, so they link again \
                 once kestrel's mycelium is as new as skiff's",
                VERSION - 1
            )),
            "an older machine is the one to update"
        );
    }

    #[test]
    fn another_realm_this_machine_and_another_version_are_refused() {
        let skiff = realm("work", "skiff");
        for other in [
            realm("personal", "tern").hello(),
            realm("work", "skiff").hello(),
            Hello {
                version: VERSION + 1,
                ..realm("work", "kestrel").hello()
            },
        ] {
            assert!(skiff.admit(&other).is_err(), "{other:?} should be refused");
        }
    }
}

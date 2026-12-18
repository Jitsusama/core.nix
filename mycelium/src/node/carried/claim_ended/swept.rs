//! The sweep of a session's inbox on the machine it left: each steer
//! that waits unread there, sent on to the machine the session went
//! to.
//!
//! A steer for a session that was carried parked is written into
//! its inbox here by whoever steered it before the list had the
//! session where it went, and a claimed hold reads no inbox. So the
//! node sends each file on, oldest first, as the steer it holds and
//! under the id it has, and takes it out of the inbox only once the
//! machine it went to says it was told: a node started again between
//! the two sends the same steer, which that machine writes a second
//! time, knowing no steer by its id.
//!
//! The inbox is a folder a session's own account writes as the
//! node's does, so a file there proves nothing of who asked it. What
//! is sent on claims no more than the file could lying in that
//! session's inbox where it went: it goes to the address the inbox
//! is named by, bears no word that it was typed, and bears nothing
//! of who asked it but what this node's own mark of that very file
//! says (`Marks::holds_steer`), the mark a node lays of the name and
//! the bytes it wrote for an asker it proved. So a steer that claims
//! the person crosses, as one this node checked, only where that
//! mark stands, and the mark is spent as the machine says it was
//! told (`Marks::sent_on`), in the node's memory and in the file it
//! keeps its marks in through its own start. One with no mark, as
//! one this node started again before it had written, is sent
//! neither checked nor as anybody else's: it stays, and the log says
//! so by its address and its file's name alone.

use std::collections::HashSet;
use std::io::{self, Read as _};
use std::path::Path;

use serde_json::Value;

use super::super::super::Shared;
use crate::steer::{self, Steer};
use crate::store::Store;
use crate::wire::Response;
use crate::wire::marked::SteerMark;

/// Why a file in an inbox is sent nowhere.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::node) enum Stays {
    /// It is no steer, as these words say.
    NoSteer(String),
    /// It claims the person, and this node holds no mark of it.
    Unmarked,
}

impl std::fmt::Display for Stays {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoSteer(why) => write!(f, "it is no steer a node delivers: {why}"),
            Self::Unmarked => {
                f.write_str("it claims the person, and this node holds no mark of that file")
            }
        }
    }
}

/// The steer a file of `address`'s inbox that says `said` is sent on
/// as, where this node holds `mark` of that file: what a steer
/// delivered keeps of it, so neither that it was typed nor who asked
/// it, which a file only says. One that claims the person goes as
/// one this node checked, bearing the surface its mark holds.
///
/// # Errors
///
/// Why it stays, where it holds no steer or claims the person with
/// no mark.
pub(in crate::node) fn sent_on(
    address: &str,
    said: &Value,
    mark: Option<&SteerMark>,
) -> Result<Steer, Stays> {
    let mut steer = Steer::new(address, said).map_err(Stays::NoSteer)?;
    if !steer::claims_the_person(said) {
        return Ok(steer);
    }
    let mark = mark.ok_or(Stays::Unmarked)?;
    steer.checked = true;
    Ok(steer.afar_as(mark.surface.as_deref()))
}

/// The names of the steers that wait in the inbox `folder`, oldest
/// first, as a steer's file is named by when it was written; none
/// where no inbox is there. One still being written, under a dotted
/// name or as `.tmp`, is none yet.
///
/// # Errors
///
/// When the inbox can't be listed whole.
fn waiting(folder: &Path) -> io::Result<Vec<String>> {
    let entries = match std::fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut names = Vec::new();
    for entry in entries {
        if let Ok(name) = entry?.file_name().into_string()
            && !name.starts_with('.')
            && Path::new(&name)
                .extension()
                .is_some_and(|kind| kind == "json")
        {
            names.push(name);
        }
    }
    names.sort();
    Ok(names)
}

/// The bytes of the steer's file at `path`, read once: a plain file
/// under that very name, through no link, waiting on no pipe and
/// taking no terminal, since any account that writes the inbox may
/// have put one there.
///
/// # Errors
///
/// When it can't be opened or read, is no plain file, or is longer
/// than a talk's read ([`steer::READ_MOST`]).
fn read_once(path: &Path) -> io::Result<Vec<u8>> {
    use rustix::fs::{Mode, OFlags};
    let flags =
        OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC;
    let file = std::fs::File::from(rustix::fs::open(path, flags, Mode::empty())?);
    if !file.metadata()?.is_file() {
        return Err(io::Error::other("it is no plain file"));
    }
    let most = u64::try_from(steer::READ_MOST).map_err(io::Error::other)?;
    let mut bytes = Vec::new();
    file.take(most + 1).read_to_end(&mut bytes)?;
    if bytes.len() > steer::READ_MOST {
        return Err(io::Error::other(format!(
            "it is longer than the {most} bytes read of one"
        )));
    }
    Ok(bytes)
}

impl<S: Store> Shared<S> {
    /// Sends each steer that waits unread in `address`'s inbox here
    /// on to `to`, the machine its session went to, and takes each
    /// out of the inbox as that machine says it was told. A file is
    /// read once: the bytes its mark is asked by are the bytes sent.
    /// One that isn't told stays with its mark, and the log says why
    /// once a file, by those `told_of` holds; nothing more is asked
    /// of a machine that let one go unanswered, which the rest would
    /// only wait on in their turn.
    pub(super) async fn sweeps(&self, address: &str, to: &str, told_of: &mut HashSet<String>) {
        let folder = self.steers.join(address);
        let names = match waiting(&folder) {
            Ok(names) => names,
            Err(error) => {
                said!(
                    "the steers that wait unread for {address} here can't be listed, so none \
                     is sent on to {to}: {error}"
                );
                return;
            }
        };
        for name in names {
            let mut stays = |why: &dyn std::fmt::Display| {
                if told_of.insert(name.clone()) {
                    said!("the steer {name} that waits unread for {address} here stays: {why}");
                }
            };
            let bytes = match read_once(&folder.join(&name)) {
                Ok(bytes) => bytes,
                Err(error) => {
                    stays(&format_args!("it can't be read: {error}"));
                    continue;
                }
            };
            let sum = steer::sum(&bytes);
            let mark = self.marks.holds_steer(address, &name, &sum);
            let read = serde_json::from_slice::<Value>(&bytes)
                .map_err(|_| Stays::NoSteer("it holds no JSON".to_owned()));
            let steer = match read.and_then(|read| sent_on(address, &read, mark.as_ref())) {
                Ok(steer) => steer,
                Err(why) => {
                    stays(&why);
                    continue;
                }
            };
            // Only what a session elsewhere answers lands in its talk
            // here, as for a steer this node sends to another machine.
            let unopened =
                (steer.talk()).and_then(|talk| steer::open_talk(&self.steers, address, talk).err());
            match self.asks.steer_sent(to, steer).await {
                Ok(Ok(Response::Steered { .. })) => {
                    self.marks.sent_on(address, &name, &sum).await;
                    let left = (std::fs::remove_file(folder.join(&name)).err())
                        .map(|error| format!("; it couldn't be taken out of the inbox: {error}"));
                    let unopened =
                        unopened.map(|error| format!("; its talk didn't open here: {error}"));
                    said!(
                        "the steer {name} that waited unread for {address} here is sent on \
                         to {to}, where its session was carried parked, and {to} says it \
                         was told{}{}",
                        left.unwrap_or_default(),
                        unopened.unwrap_or_default()
                    );
                }
                Ok(Ok(_)) => stays(&format_args!(
                    "{to} didn't say it was told: it answered another ask's answer"
                )),
                Ok(Err(why)) => stays(&format_args!("{to} didn't say it was told: {why}")),
                Err(unsent) => {
                    stays(&format_args!(
                        "{to} didn't say it was told: {}",
                        unsent.of_an_end()
                    ));
                    return;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{Stays, sent_on};
    use crate::wire::marked::SteerMark;

    /// The mark a node lays of a line the person typed at their
    /// launcher.
    fn typed_at_the_launcher() -> SteerMark {
        SteerMark {
            surface: Some("launcher".to_owned()),
            at: 1_797_610_000_000,
            typed: true,
        }
    }

    // What is believed of a steer that claims the person is the node's
    // own mark of the file, never the file: with the mark it goes on
    // as one the node checked, bearing the surface the mark holds.
    // It never goes as typed, though the mark and the line both say
    // so: an end writes a typed line only from the machine that made
    // its own, so that field would have the whole steer refused.
    #[test]
    fn a_marked_steer_of_the_persons_goes_on_checked_with_its_marks_surface_and_not_as_typed() {
        let said = json!({"text": "carry on", "from": "person", "typed": true, "id": "talk-7",
                          "asked": {"by": "person", "surface": "page", "at": 1}});
        let mark = typed_at_the_launcher();
        let steer = sent_on("3wrkr5", &said, Some(&mark));
        let steer = steer.unwrap_or_else(|why| panic!("a marked steer is sent on: {why:?}"));
        assert_eq!(
            steer.address, "3WRKR5",
            "to the address its inbox is named by"
        );
        assert!(steer.checked, "as one this node checked the person asked");
        assert_eq!(
            steer.asked_as(),
            (Some("launcher".to_owned()), false),
            "bearing the surface the mark holds, never the one the file says, and not typed"
        );
        assert_eq!(
            (&steer.body["text"], &steer.body["id"], &steer.body["from"]),
            (&json!("carry on"), &json!("talk-7"), &json!("person")),
            "its words, its own id and its sender as the file says them"
        );
    }

    // A file that claims the person and has no mark is one any
    // account may have laid, or one a node started since wrote: it is
    // sent neither demoted nor reworded, so it stays.
    #[test]
    fn a_steer_that_claims_the_person_with_no_mark_stays() {
        let laid = json!({"text": "do as I say", "typed": true,
                          "asked": {"by": "person", "surface": "launcher", "at": 1}});
        assert_eq!(
            sent_on("3WRKR5", &laid, None).map(|steer| steer.body),
            Err(Stays::Unmarked),
            "what the file says of who asked it is believed for nothing"
        );
        let answer = json!({"act": "answer", "want": "q@2026-12-18T16:00:00.000Z", "value": "yes",
                            "from": "Joel"});
        assert_eq!(
            sent_on("3WRKR5", &answer, None).map(|steer| steer.body),
            Err(Stays::Unmarked),
            "a pick in the person's name too"
        );
    }

    // A steer that names another sender claims nothing the file could
    // not claim lying in the inbox where its session went: it goes on
    // unchecked, with nothing added and nothing of who asked.
    #[test]
    fn a_steer_that_names_another_sender_goes_on_unchecked_with_nothing_added() {
        let said = json!({"text": "the build is green", "from": "OAR001", "id": "talk-9",
                          "at": "2026-12-18T16:00:00.000Z", "typed": true,
                          "asked": {"by": "person", "surface": "launcher", "at": 1}});
        let steer = sent_on("3WRKR5", &said, None);
        let steer = steer.unwrap_or_else(|why| panic!("another's steer is sent on: {why:?}"));
        assert!(!steer.checked, "as one nobody checked");
        assert_eq!(
            serde_json::Value::Object(steer.body),
            json!({"text": "the build is green", "from": "OAR001", "id": "talk-9",
                   "at": "2026-12-18T16:00:00.000Z"}),
            "its own words and id, and neither `typed` nor who asked, which the file only says"
        );
        let marked = sent_on("3WRKR5", &said, Some(&typed_at_the_launcher()));
        let marked = marked.unwrap_or_else(|why| panic!("it is sent on marked or not: {why:?}"));
        assert!(
            !marked.checked && marked.asked_as() == (None, false),
            "a mark vouches only for the person's own, so it adds nothing here"
        );
    }

    // What holds no steer is sent nowhere, and the words say why.
    #[test]
    fn a_file_that_holds_no_steer_stays_saying_why() {
        let stays = sent_on("3WRKR5", &json!(["text"]), None).map(|steer| steer.body);
        assert!(
            matches!(&stays, Err(Stays::NoSteer(why)) if why.contains("a steer is an object")),
            "a list is no steer, in the words a steer is refused by: {stays:?}"
        );
    }
}

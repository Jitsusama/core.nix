//! Steers across a link. A steer the other end carries is written into
//! this machine's inbox for its session, and a talk it opens is followed
//! here: the whole lines its session appends are carried back, from where
//! the other end's copy ends, until a stage ends the talk, at each look
//! no more of a talk than [`steer::READ_MOST`]. The other end says which
//! talks it still follows each time a link starts, so a talk carries on
//! across a dropped link.
//!
//! Long because its tests, two thirds of it, each write a talk's file
//! and walk the looks that carry it.

use std::collections::HashMap;
use std::io;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::carry::ordered;
use crate::steer::{self, Crossed, Steer, Talk};

/// The talks this end carries back, and how far each has been carried.
pub(super) struct Following {
    inboxes: PathBuf,
    /// Each talk's address and id, and how far it has been carried.
    talks: HashMap<(String, String), Carried>,
}

/// How many looks in a row a talk's read fails between two lines that
/// say so: a look comes a second after the last ended, so an hour of
/// them or more. A talk whose
/// bytes are no text fails every look for as long as it is written to,
/// each look reading the same bytes again, so it is said 24 times a
/// day and not 86,400.
const UNREAD_SAID_EVERY: u64 = 3_600;

/// How far a talk has been carried.
struct Carried {
    /// The bytes of its file carried.
    bytes: u64,
    /// Whether a stage has ended it, so it is followed only until all
    /// its file holds is carried: one carried, or one its file held
    /// before where it was taken up from.
    ended: bool,
    /// Whether what its file held before where it was taken up from
    /// has yet to be read for such a stage, which the next look whose
    /// reads work does.
    unjudged: bool,
    /// How its reads have failed since one last worked, where the last
    /// did.
    unread: Option<Unread>,
}

/// A talk's reads failing, look after look.
struct Unread {
    /// The way the last failed: one failing another way is news.
    kind: io::ErrorKind,
    /// How many looks in a row have failed.
    looks: u64,
}

impl Carried {
    /// A talk carried as far as `bytes` of its file, not known to have
    /// ended: what the file holds before them says at its next look.
    fn to(bytes: u64) -> Self {
        Self {
            bytes,
            ended: false,
            unjudged: bytes > 0,
            unread: None,
        }
    }

    /// Counts a read of it that failed as `error` says, and answers how
    /// many looks in a row have failed where that is to be said: at the
    /// first, at each [`UNREAD_SAID_EVERY`] after it, and as the read
    /// fails another way than the look before.
    fn unread_as(&mut self, error: &io::Error) -> Option<u64> {
        let kind = error.kind();
        let was = self.unread.take();
        let looks = was.as_ref().map_or(1, |was| was.looks.saturating_add(1));
        let news =
            was.is_none_or(|was| was.kind != kind) || (looks - 1).is_multiple_of(UNREAD_SAID_EVERY);
        self.unread = Some(Unread { kind, looks });
        news.then_some(looks)
    }

    /// Takes a read of the talk, `named` by its address and id, as
    /// failed with `error`, and answers whether it is still followed:
    /// not once a stage has ended it or nothing has been written to
    /// the file at `path` for [`steer::FOLLOWED_FOR`]. It is said where
    /// [`Self::unread_as`] says, and as the talk is let go, with how
    /// much of its file was carried.
    fn failed(&mut self, named: (&str, &str), path: &std::path::Path, error: &io::Error) -> bool {
        let (address, id) = named;
        let failed = self.unread_as(error);
        let why = if self.ended {
            "a stage ended it"
        } else if stale(path) {
            "nothing was written to it for a day"
        } else {
            if let Some(looks) = failed {
                said!(
                    "reading the talk {id} for {address}: {error}; that is failed look {looks} \
                     in a row, so nothing it wrote since is carried, and it is said \
                     again only after 3,600 more of them or as it fails another way"
                );
            }
            return true;
        };
        said!(
            "the talk {id} for {address} is followed no more, since {why}, with its last read \
             failing: {error}; what its file holds past {} bytes was never carried",
            self.bytes
        );
        false
    }
}

/// Lines a session added to a talk, carried from where in its file they
/// start.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Replies {
    /// The session's address.
    pub address: String,
    /// The talk's id.
    pub id: String,
    /// Where in its file the lines start.
    pub from: u64,
    /// What the file holds from there to the end of a whole line, at
    /// the most [`steer::READ_MOST`] of it, which one look carries. It
    /// begins within a line where what was carried before ended within
    /// one, and ends without a newline where it is part of a line
    /// longer than that most.
    pub lines: String,
}

impl Following {
    /// Follows nothing yet, in the inboxes at `inboxes`.
    pub(super) fn new(inboxes: PathBuf) -> Self {
        Self {
            inboxes,
            talks: HashMap::new(),
        }
    }

    /// Writes what the other end says to `address` into its inbox here,
    /// following the talk it opens from the start. What claims to be from
    /// the person goes only where the end it came `from` checked who asked,
    /// as a node that can't tell, or an older one, never says it did; and
    /// a line said typed, only from this machine's maker ([`Steer::crossed`]).
    pub(super) fn deliver(
        &mut self,
        address: &str,
        said: &Value,
        from: Crossed,
    ) -> Result<(), String> {
        let steer = Steer::crossed(address, said, from)?;
        // Only the node where both sessions run proves who ordered a carry,
        // so none arrives from another machine.
        if said.get("act").and_then(Value::as_str) == Some(ordered::ACT) {
            return Err(
                "a carry is ordered only on the machine its session runs on, where \
                        its orchestrator is proved"
                    .to_owned(),
            );
        }
        if steer::claims_the_person(said) && !from.checked {
            return Err(
                "the machine it was asked on didn't say it saw who asked, so it \
                        can't come from the person: that machine's mycelium may be too old \
                        to say, or it couldn't tell"
                    .to_owned(),
            );
        }
        steer
            .deliver(&self.inboxes)
            .map_err(|error| format!("its inbox refused it: {error}"))?;
        if let Some(talk) = steer.talk() {
            self.carry_from((steer.address.clone(), talk.to_owned()), 0);
        }
        Ok(())
    }

    /// Follows `talk`, its address and id, from `bytes` of its file. One
    /// followed already keeps how its reads have failed, so a talk
    /// named again says nothing a look of it wouldn't have.
    fn carry_from(&mut self, talk: (String, String), bytes: u64) {
        let unread = self.talks.remove(&talk).and_then(|was| was.unread);
        let carried = Carried {
            unread,
            ..Carried::to(bytes)
        };
        self.talks.insert(talk, carried);
    }

    /// Carries on with the talks the other end still follows, from where
    /// its copies end, for each whose file is here; the rest are another
    /// machine's, or none. The other end names a talk again within a
    /// link where its copy came up short, whatever stage that copy
    /// holds, so one named from past the stage that ended it is
    /// carried to its file's end and followed no further
    /// ([`Self::look`]).
    pub(super) fn follow(&mut self, talks: Vec<Talk>) {
        for talk in talks {
            let here = steer::replies(&self.inboxes, &talk.address, &talk.id);
            if here.is_some_and(|path| path.is_file()) {
                self.carry_from((talk.address, talk.id), talk.has);
            }
        }
    }

    /// The lines each talk's session has appended since last looked, at
    /// the most [`steer::READ_MOST`] of a talk, the rest of it at the looks
    /// after. No more of a talk is looked for once a stage has ended it
    /// and a look finds all its file holds carried, or once nothing has
    /// been written to it for [`steer::FOLLOWED_FOR`]. A talk taken up
    /// from within its file is read here up to there for a stage that
    /// ended it, away from the link's own work as every look is, by
    /// the first look whose reads work: one that fails leaves it to
    /// the next, so no talk is taken as open for a read that failed,
    /// nor let go as ended before a read of what it is owed has
    /// worked. A file that can't be
    /// read is looked at again next time, until then too, with nothing
    /// of it carried meanwhile. That is said as it first fails, each
    /// hour of looks it still does and as it fails another way
    /// ([`Carried::unread_as`]), and once more as the talk is let go.
    pub(super) fn look(&mut self) -> Vec<Replies> {
        let mut carried = Vec::new();
        let inboxes = &self.inboxes;
        self.talks.retain(|(address, id), talk| {
            let Some(path) = steer::replies(inboxes, address, id) else {
                return false;
            };
            let judged = if talk.unjudged {
                match steer::ended_within(&path, talk.bytes) {
                    Ok(ended) => Some(ended),
                    Err(error) => return talk.failed((address, id), &path, &error),
                }
            } else {
                None
            };
            let (lines, next) = match steer::lines_from(&path, talk.bytes) {
                Ok(read) => read,
                Err(error) => return talk.failed((address, id), &path, &error),
            };
            if let Some(ended) = judged {
                talk.ended = ended;
                talk.unjudged = false;
            }
            // A read that works, whatever it carries.
            talk.unread = None;
            if lines.is_empty() {
                // An ended talk whose file holds more is in the midst
                // of a line, which is carried once it ends.
                return !(stale(&path) || talk.ended && carried_whole(&path, talk.bytes));
            }
            match steer::ended_by(&path, talk.bytes, &lines) {
                Ok(ended) => talk.ended = talk.ended || ended,
                Err(error) => said!("reading the talk {id} for {address} again: {error}"),
            }
            carried.push(Replies {
                address: address.clone(),
                id: id.clone(),
                from: talk.bytes,
                lines,
            });
            talk.bytes = next;
            true
        });
        carried
    }
}

/// Whether the file at `path` holds no more than the `bytes` of it
/// carried, as one no longer there does.
fn carried_whole(path: &std::path::Path, bytes: u64) -> bool {
    std::fs::metadata(path).map_or(true, |meta| meta.len() <= bytes)
}

/// Whether nothing has been written to `path` for [`steer::FOLLOWED_FOR`].
fn stale(path: &std::path::Path) -> bool {
    std::fs::metadata(path)
        .and_then(|meta| meta.modified())
        .ok()
        .and_then(|at| at.elapsed().ok())
        .is_some_and(|age| age >= steer::FOLLOWED_FOR)
}

/// Adds what the other end carried of a talk to its file here, if this
/// machine opened that talk; a talk this machine never opened isn't made.
pub(super) fn keep(inboxes: &std::path::Path, replies: &Replies) -> io::Result<()> {
    let Some(path) = steer::replies(inboxes, &replies.address, &replies.id) else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("{} {} can't name a talk", replies.address, replies.id),
        ));
    };
    if !path.is_file() {
        return Ok(());
    }
    steer::append(&path, replies.from, &replies.lines)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// What lies in `address`'s inbox in `inboxes`, in no order.
    fn held(inboxes: &std::path::Path, address: &str) -> Vec<String> {
        let mut held: Vec<String> = std::fs::read_dir(inboxes.join(address))
            .into_iter()
            .flatten()
            .flatten()
            .filter(|entry| entry.path().extension().is_some_and(|it| it == "json"))
            .map(|entry| {
                let read: Value =
                    serde_json::from_str(&std::fs::read_to_string(entry.path()).expect("it reads"))
                        .expect("it is JSON");
                read.to_string()
            })
            .collect();
        held.sort();
        held
    }

    #[test]
    fn a_steer_as_the_person_crosses_only_where_the_other_end_saw_who_asked() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut following = Following::new(dir.path().to_owned());
        let pause = json!({"act": "pause", "from": "joel"});

        assert_eq!(
            following.deliver("SAK9FZ", &pause, Crossed::seen(false)),
            Err(
                "the machine it was asked on didn't say it saw who asked, so it can't come \
                 from the person: that machine's mycelium may be too old to say, or it \
                 couldn't tell"
                    .to_owned()
            ),
            "a pause as Joel nobody checked is refused, saying why"
        );
        assert!(
            following
                .deliver("SAK9FZ", &json!({"text": "hello"}), Crossed::seen(false))
                .is_err(),
            "so is a steer naming nobody, which the harness reads as the person"
        );
        assert_eq!(held(dir.path(), "SAK9FZ"), Vec::<String>::new());

        let own = json!({"text": "the build is done", "from": "machine"});
        following
            .deliver("SAK9FZ", &own, Crossed::seen(false))
            .expect("what an agent says as itself needs no check");
        following
            .deliver("SAK9FZ", &pause, Crossed::seen(true))
            .expect("a pause the other end checked is delivered");
        let mut wanted = vec![pause.to_string(), own.to_string()];
        wanted.sort();
        assert_eq!(held(dir.path(), "SAK9FZ"), wanted);
    }

    #[test]
    fn an_ordered_carry_never_crosses_a_link() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut following = Following::new(dir.path().to_owned());
        let ordered = json!({"act": "ordered-carry", "to": "tern", "why": "its camera",
                             "by": "WCJQSG", "from": "WCJQSG"});
        for checked in [false, true] {
            assert_eq!(
                following.deliver("SAK9FZ", &ordered, Crossed::seen(checked)),
                Err(
                    "a carry is ordered only on the machine its session runs on, where its \
                     orchestrator is proved"
                        .to_owned()
                ),
                "the far end can't prove who ordered it, checked or not"
            );
        }
        assert_eq!(held(dir.path(), "SAK9FZ"), Vec::<String>::new());
    }

    // Our council on the most a line of a link may be, second round
    // (F68): a look carried all a talk had been written since the last,
    // in one line of a link however much that was.
    #[test]
    fn a_talk_grown_past_what_a_look_carries_is_carried_over_several_to_its_end() {
        const MOST: usize = steer::READ_MOST;
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut following = Following::new(dir.path().to_owned());
        let path = steer::replies(dir.path(), "SAK9FZ", "t1").expect("a talk's file");
        std::fs::create_dir_all(path.parent().expect("a folder")).expect("made");
        // The stage that ends it first, and five mebibytes after it.
        let line = format!(
            "{{\"stage\":\"delivered\",\"text\":\"{}\"}}\n",
            "a".repeat(1000)
        );
        let written = format!("{{\"stage\":\"replied\"}}\n{}", line.repeat(5000));
        std::fs::write(&path, &written).expect("written");
        following.follow(vec![Talk {
            address: "SAK9FZ".to_owned(),
            id: "t1".to_owned(),
            has: 0,
        }]);
        let mut carried = String::new();
        for look in 0..3 {
            let replies = following.look();
            let [replies] = replies.as_slice() else {
                assert!(replies.is_empty(), "one talk is followed");
                assert_eq!(look, 2, "the talk is carried in two looks");
                break;
            };
            assert_eq!(
                usize::try_from(replies.from).ok(),
                Some(carried.len()),
                "each from where the last ended"
            );
            assert!(
                replies.lines.len() <= MOST,
                "one look carries {} bytes, past the most it may",
                replies.lines.len()
            );
            carried.push_str(&replies.lines);
        }
        // Matched rather than compared, which would print the talk.
        assert!(
            carried == written,
            "all the talk held as it ended is carried, though its end came first"
        );
        std::fs::write(&path, format!("{written}{line}")).expect("written");
        assert!(
            following.look().is_empty(),
            "and once all of it is, an ended talk is followed no further"
        );
    }

    // The same finding: a line longer than a look carries crosses in
    // parts, none of which reads as an event, so a stage in it that
    // ends the talk would go unseen and the talk be followed for a
    // day.
    #[test]
    fn a_talk_ended_in_a_line_longer_than_a_look_carries_is_followed_no_further() {
        const MOST: usize = steer::READ_MOST;
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut following = Following::new(dir.path().to_owned());
        let path = steer::replies(dir.path(), "SAK9FZ", "t1").expect("a talk's file");
        std::fs::create_dir_all(path.parent().expect("a folder")).expect("made");
        let long = |stage: &str| {
            format!(
                "{{\"stage\":\"{stage}\",\"text\":\"{}\"}}\n",
                "a".repeat(MOST + MOST / 2)
            )
        };
        // A short line, then a long one that ends nothing.
        let mut written = format!("{{\"stage\":\"delivered\"}}\n{}", long("delivered"));
        std::fs::write(&path, &written).expect("written");
        following.follow(vec![Talk {
            address: "SAK9FZ".to_owned(),
            id: "t1".to_owned(),
            has: 0,
        }]);
        let mut carried = String::new();
        let carry = |following: &mut Following, carried: &mut String| {
            let mut looks = 0;
            while let [replies] = following.look().as_slice() {
                assert_eq!(
                    usize::try_from(replies.from).ok(),
                    Some(carried.len()),
                    "each from where the last ended"
                );
                assert!(
                    replies.lines.len() <= MOST,
                    "one look carries {} bytes, past the most it may",
                    replies.lines.len()
                );
                carried.push_str(&replies.lines);
                looks += 1;
            }
            looks
        };
        assert_eq!(
            carry(&mut following, &mut carried),
            3,
            "the short line, and the long one in two parts"
        );
        assert!(carried == written, "all of it is carried, in order");

        // A long line that ends the talk, after which nothing is
        // followed.
        written.push_str(&long("replied"));
        std::fs::write(&path, &written).expect("written");
        assert_eq!(
            carry(&mut following, &mut carried),
            2,
            "a talk a long line didn't end is followed on, its next line in two parts"
        );
        assert!(carried == written, "all of it is carried, in order");
        written.push_str("{\"stage\":\"delivered\"}\n");
        std::fs::write(&path, &written).expect("written");
        assert!(
            following.look().is_empty(),
            "a talk a long line ended is followed no further"
        );
    }

    /// A talk `t1` for SAK9FZ in `inboxes`, its file holding `written`:
    /// where its file is.
    fn talk_of(inboxes: &std::path::Path, written: &[u8]) -> PathBuf {
        let path = steer::replies(inboxes, "SAK9FZ", "t1").expect("a talk's file");
        std::fs::create_dir_all(path.parent().expect("a folder")).expect("made");
        std::fs::write(&path, written).expect("written");
        path
    }

    /// What follows the talk `t1` for SAK9FZ in `inboxes` from `has`
    /// bytes of it on.
    fn following_from(inboxes: &std::path::Path, has: u64) -> Following {
        let mut following = Following::new(inboxes.to_owned());
        following.follow(vec![Talk {
            address: "SAK9FZ".to_owned(),
            id: "t1".to_owned(),
            has,
        }]);
        following
    }

    /// Adds `more` to the end of the file at `path`.
    fn add(path: &std::path::Path, more: &[u8]) {
        use std::io::Write as _;
        std::fs::OpenOptions::new()
            .append(true)
            .open(path)
            .and_then(|mut file| file.write_all(more))
            .expect("added");
    }

    /// What a look of `following` carries, as each talk's lines.
    fn looked(following: &mut Following) -> Vec<String> {
        let looked = following.look();
        looked.into_iter().map(|replies| replies.lines).collect()
    }

    /// How many bytes `written` is.
    fn bytes(written: &str) -> u64 {
        u64::try_from(written.len()).expect("a count of bytes")
    }

    // The round on the join of the change that tells a room's talks
    // only where they are wanted (000094 F1, the owner's go on it): a
    // talk the other end asked for again, its copy short, was followed
    // as one no stage had ended though this end's file held the stage
    // before where it asked from, and so was looked at each second
    // until a later stage or a day with nothing written.
    #[test]
    fn a_talk_named_from_past_the_stage_that_ended_it_is_followed_only_to_its_files_end() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let stage = "{\"stage\":\"replied\"}\n";
        let path = talk_of(dir.path(), format!("{stage}{{\"n\":1}}\n").as_bytes());
        // The other end's copy holds the stage and no more.
        let mut following = following_from(dir.path(), bytes(stage));
        assert_eq!(
            looked(&mut following),
            ["{\"n\":1}\n"],
            "what the other end's copy lacks is carried"
        );
        assert!(looked(&mut following).is_empty(), "which is all it held");
        add(&path, b"{\"n\":2}\n");
        assert!(
            looked(&mut following).is_empty(),
            "a talk named from past the stage that ended it was followed past its file's end"
        );

        // One whose copy ends within the line that holds the stage is
        // judged by that line as it is carried, as ever.
        let path = talk_of(dir.path(), format!("{stage}{{\"n\":1}}\n").as_bytes());
        let mut following = following_from(dir.path(), 4);
        assert_eq!(looked(&mut following).len(), 1, "the rest of it is carried");
        assert!(looked(&mut following).is_empty(), "which is all it held");
        add(&path, b"{\"n\":2}\n");
        assert!(
            looked(&mut following).is_empty(),
            "a talk named from within the line that ended it was followed past its file's end"
        );

        // And one no stage has ended is followed on, wherever it is
        // named from.
        let line = "{\"stage\":\"delivered\"}\n";
        let path = talk_of(dir.path(), line.as_bytes());
        let mut following = following_from(dir.path(), bytes(line));
        assert!(looked(&mut following).is_empty(), "all of it is there");
        add(&path, b"{\"n\":2}\n");
        assert_eq!(looked(&mut following), ["{\"n\":2}\n"], "it is open still");
    }

    // The round on the mend of that (000013 F1, F10): what a talk's
    // file held before where it was named from was read for a stage
    // the once, so a read that failed left the talk followed as one
    // no stage had ended.
    #[test]
    fn a_talk_named_from_past_its_stage_as_its_file_cant_be_read_is_judged_once_it_can() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let stage = "{\"stage\":\"replied\"}\n";
        let whole = format!("{stage}{{\"n\":1}}\n");
        let path = talk_of(dir.path(), whole.as_bytes());
        let mut following = following_from(dir.path(), bytes(stage));
        // A folder where the file was fails every read of it.
        std::fs::remove_file(&path).expect("removed");
        std::fs::create_dir(&path).expect("made");
        assert!(
            looked(&mut following).is_empty(),
            "a folder is no talk's file"
        );
        std::fs::remove_dir(&path).expect("removed");
        std::fs::write(&path, whole.as_bytes()).expect("written");
        assert_eq!(
            looked(&mut following),
            ["{\"n\":1}\n"],
            "what the other end's copy lacks is carried once its file reads"
        );
        assert!(looked(&mut following).is_empty(), "which is all it held");
        add(&path, b"{\"n\":2}\n");
        assert!(
            looked(&mut following).is_empty(),
            "a talk whose file couldn't be read as it was named was followed past the stage"
        );
    }

    // The round on that mend (000015 F14, F17, F23): the case above
    // fails the read that judges, so nothing held the other half, a
    // talk judged ended whose next read fails being let go as ended
    // with what the other end's copy lacks never carried.
    #[test]
    fn a_talk_judged_ended_as_what_it_is_owed_cant_be_read_is_carried_once_it_can() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let stage = "{\"stage\":\"replied\"}\n";
        // What is before where it is named from reads, and holds the
        // stage; what is after is no text, which no read carries.
        let path = talk_of(dir.path(), &[stage.as_bytes(), b"\xff\n"].concat());
        let mut following = following_from(dir.path(), bytes(stage));
        assert!(
            looked(&mut following).is_empty(),
            "what is no text is carried"
        );
        std::fs::write(&path, format!("{stage}{{\"n\":1}}\n")).expect("written");
        assert_eq!(
            looked(&mut following),
            ["{\"n\":1}\n"],
            "a talk judged ended was let go before what its copy lacks was carried"
        );
        assert!(looked(&mut following).is_empty(), "which is all it held");
        add(&path, b"{\"n\":2}\n");
        assert!(
            looked(&mut following).is_empty(),
            "a talk a stage ended was followed past what its copy lacked"
        );
    }

    // The same finding's other half (000095 F8): a talk followed here
    // already, a stage carried having ended it, was taken as open
    // again by being named.
    #[test]
    fn a_talk_a_stage_ended_is_no_more_open_for_being_named_again() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let stage = "{\"stage\":\"failed\"}\n";
        let path = talk_of(dir.path(), format!("{stage}{{\"text\":\"a pl").as_bytes());
        let mut following = following_from(dir.path(), 0);
        assert_eq!(looked(&mut following), [stage], "the stage is carried");
        // The other end, whose copy came up short of the stage, asks
        // for the talk again from where its copy ends, and is carried
        // the stage once more.
        following.follow(vec![Talk {
            address: "SAK9FZ".to_owned(),
            id: "t1".to_owned(),
            has: 0,
        }]);
        assert_eq!(
            looked(&mut following),
            [stage],
            "the stage is carried again"
        );
        // It asks once more, from past the stage: the line still being
        // written is carried as it ends, and nothing after it.
        following.follow(vec![Talk {
            address: "SAK9FZ".to_owned(),
            id: "t1".to_owned(),
            has: bytes(stage),
        }]);
        assert!(looked(&mut following).is_empty(), "the line has yet to end");
        add(&path, b"an\"}\n");
        assert_eq!(
            looked(&mut following),
            ["{\"text\":\"a plan\"}\n"],
            "the line being written as it ended is carried once whole"
        );
        assert!(looked(&mut following).is_empty(), "which is all it held");
        add(&path, b"{\"n\":2}\n");
        assert!(
            looked(&mut following).is_empty(),
            "a talk a stage ended was followed on for being named again"
        );
    }

    // The same finding: a talk a stage ended was let go at once, so
    // with a look carrying no more than its most, a line still being
    // written as the stage was carried would never cross.
    #[test]
    fn a_talk_ended_before_a_line_still_being_written_is_followed_until_that_line_ends() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let path = talk_of(
            dir.path(),
            b"{\"stage\":\"replied\"}\n{\"stage\":\"came\",\"text\":\"a pl",
        );
        let mut following = following_from(dir.path(), 0);
        let carried = |following: &mut Following| -> Vec<String> {
            let looked = following.look();
            looked.into_iter().map(|replies| replies.lines).collect()
        };
        assert_eq!(
            carried(&mut following),
            ["{\"stage\":\"replied\"}\n"],
            "the stage that ends it is carried, and not the line still being written"
        );
        assert!(carried(&mut following).is_empty(), "nor is it at the next");
        add(&path, b"an concluded\"}\n");
        assert_eq!(
            carried(&mut following),
            ["{\"stage\":\"came\",\"text\":\"a plan concluded\"}\n"],
            "the line is carried once it ends, though the talk had ended"
        );
        assert!(carried(&mut following).is_empty(), "which is all it held");
        add(&path, b"{\"stage\":\"over\"}\n");
        assert!(
            carried(&mut following).is_empty(),
            "and a talk all carried as it ended is followed no further"
        );

        // An ended talk that can't be read is let go, where one not
        // ended is looked at again: a line that isn't UTF-8, begun
        // before the stage was carried.
        let path = talk_of(dir.path(), b"{\"stage\":\"failed\"}\n\xff");
        let mut following = following_from(dir.path(), 0);
        assert_eq!(carried(&mut following), ["{\"stage\":\"failed\"}\n"]);
        add(&path, b"\n");
        assert!(carried(&mut following).is_empty(), "it can't be read");
        std::fs::write(&path, b"{\"stage\":\"failed\"}\n{\"stage\":\"over\"}\n").expect("written");
        assert!(
            carried(&mut following).is_empty(),
            "an ended talk that couldn't be read is followed no further"
        );
    }

    // KP0L6A's note on the bound of what a look carries (its go of 5
    // December 2026): a talk whose bytes are no text had its failed
    // read said at every look, each second for up to a day.
    #[test]
    fn a_talk_that_cant_be_read_is_said_once_until_a_read_of_it_works() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let path = talk_of(dir.path(), b"\xff\n");
        let mut following = following_from(dir.path(), 0);
        let said = || {
            let said = crate::lines::said();
            let of_it = said
                .iter()
                .filter(|line| line.contains("reading the talk t1"));
            of_it.count()
        };
        for _ in 0..3 {
            assert!(following.look().is_empty(), "it can't be read");
        }
        assert_eq!(said(), 1, "a read that fails at each look is said once");
        std::fs::write(&path, b"{\"stage\":\"came\"}\n").expect("written");
        assert_eq!(following.look().len(), 1, "a read that works is carried");
        add(&path, b"\xff\n");
        for _ in 0..3 {
            assert!(following.look().is_empty(), "it can't be read again");
        }
        assert_eq!(said(), 2, "and a read that fails after it is said anew");
    }

    /// The lines said of reading the talk `talk`.
    fn said_of_reading(talk: &str) -> Vec<String> {
        let reading = format!("reading the talk {talk} ");
        let said = crate::lines::said().into_iter();
        said.filter(|line| line.contains(&reading)).collect()
    }

    // Our council on saying an unread talk once (F17, F18, F20): a
    // talk whose bytes are no text fails every look for as long as it
    // is written to, since each look reads the same bytes again. Said
    // once, nothing told a talk still held back from one whose read
    // failed for a second, nor named a read that came to fail another
    // way.
    #[test]
    fn a_talk_still_unread_is_said_each_hour_of_looks_and_as_it_fails_another_way() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let path = talk_of(dir.path(), b"\xff\n");
        let mut following = following_from(dir.path(), 0);
        // A look comes a second after the last, so an hour of them.
        for _ in 0..3_600 {
            assert!(following.look().is_empty(), "it can't be read");
        }
        let said = said_of_reading("t1");
        assert_eq!(said.len(), 1, "an hour of failed looks is said once");
        assert!(following.look().is_empty(), "nor at the next");
        let said = said_of_reading("t1");
        assert!(
            said.len() == 2 && said[1].contains("failed look 3601 in a row"),
            "the first look of the next hour says it again, and how long it has failed: {said:?}"
        );

        // A read that works makes the next failure news, though it
        // carries nothing: here a line not yet ended.
        std::fs::write(&path, b"{\"sta").expect("written");
        assert!(following.look().is_empty(), "no line of it has ended");
        std::fs::write(&path, b"\xff\n").expect("written");
        assert!(following.look().is_empty(), "it can't be read again");
        let said = said_of_reading("t1");
        assert!(
            said.len() == 3 && said[2].contains("failed look 1 in a row"),
            "a failure after a read that worked is said anew: {said:?}"
        );

        // A folder where the file was fails the read another way.
        std::fs::remove_file(&path).expect("removed");
        std::fs::create_dir(&path).expect("made");
        for _ in 0..3 {
            assert!(following.look().is_empty(), "a folder is no talk's file");
        }
        let said = said_of_reading("t1");
        assert_eq!(
            said.len(),
            4,
            "a read failing another way is said: {said:?}"
        );
    }

    // The same round (F19, F21): the other end names the talks it
    // follows as each link opens and as a worker's presence moves, and
    // a talk named again was taken up as one never read.
    #[test]
    fn each_unread_talk_is_said_once_and_not_again_for_being_followed_anew() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let first = talk_of(dir.path(), b"\xff\n");
        let second = steer::replies(dir.path(), "SAK9FZ", "t2").expect("a talk's file");
        std::fs::copy(&first, &second).expect("written");
        let talks = |ids: &[&str]| -> Vec<Talk> {
            let talk = |id: &&str| Talk {
                address: "SAK9FZ".to_owned(),
                id: (*id).to_owned(),
                has: 0,
            };
            ids.iter().map(talk).collect()
        };
        let mut following = Following::new(dir.path().to_owned());
        following.follow(talks(&["t1", "t2"]));
        for _ in 0..3 {
            assert!(following.look().is_empty(), "neither can be read");
        }
        let said = [said_of_reading("t1").len(), said_of_reading("t2").len()];
        assert_eq!(said, [1, 1], "each talk that can't be read is said once");
        for _ in 0..3 {
            following.follow(talks(&["t1"]));
            assert!(following.look().is_empty(), "neither can be read");
        }
        let said = [said_of_reading("t1").len(), said_of_reading("t2").len()];
        assert_eq!(
            said,
            [1, 1],
            "and a talk followed anew is said no more for it"
        );
    }

    // The same round (F17): a talk let go with its last read failing
    // went with no line saying what of it was never carried.
    #[test]
    fn a_talk_let_go_unread_is_said_to_go_with_what_was_never_carried() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let path = talk_of(dir.path(), b"{\"stage\":\"replied\"}\n");
        let mut following = following_from(dir.path(), 0);
        assert_eq!(
            following.look().len(),
            1,
            "the stage that ends it is carried"
        );
        add(&path, b"\xff\n");
        assert!(following.look().is_empty(), "what follows can't be read");
        let said = crate::lines::said();
        let gone: Vec<&String> = said
            .iter()
            .filter(|line| line.contains("the talk t1 for SAK9FZ is followed no more"))
            .collect();
        assert!(
            gone.len() == 1 && gone[0].contains("past 20 bytes"),
            "an ended talk let go unread says what was never carried: {said:?}"
        );
    }

    // The same finding: a link that drops while a line longer than a
    // look carries is crossing leaves the other end's copy within that
    // line, and the link made next takes the talk up from there, having
    // seen none of how the line began.
    #[test]
    fn a_talk_taken_up_within_a_long_line_that_ends_it_is_followed_no_further() {
        const MOST: usize = steer::READ_MOST;
        let far = tempfile::tempdir().expect("a temporary folder");
        let near = tempfile::tempdir().expect("a temporary folder");
        // The talk's first line, in three parts, ends it.
        let written = format!(
            "{{\"stage\":\"replied\",\"text\":\"{}\"}}\n",
            "a".repeat(2 * MOST + MOST / 2)
        );
        let path = talk_of(far.path(), written.as_bytes());
        let copy = talk_of(near.path(), b"");
        let keep = |following: &mut Following| {
            let looked = following.look();
            for replies in &looked {
                assert!(
                    replies.lines.len() <= MOST,
                    "one look carries {} bytes, past the most it may",
                    replies.lines.len()
                );
                steer::append(&copy, replies.from, &replies.lines).expect("appended");
            }
            looked.len()
        };
        let mut following = following_from(far.path(), 0);
        assert_eq!(keep(&mut following), 1, "the first part");
        assert_eq!(keep(&mut following), 1, "and the second");
        drop(following);

        // The other end's copy stands within the line, so it names the
        // talk as open still, with how much of it it has.
        let open = steer::open_talks(near.path());
        assert_eq!(
            open.iter().map(|talk| talk.has).collect::<Vec<_>>(),
            [u64::try_from(2 * MOST).expect("a count of bytes")],
            "a copy that ends within a line is asked for from where it ends"
        );
        let mut following = Following::new(far.path().to_owned());
        following.follow(open);
        assert_eq!(keep(&mut following), 1, "the last part");
        assert!(
            std::fs::read(&copy).expect("read") == written.as_bytes(),
            "all of it is carried, in order"
        );
        assert_eq!(keep(&mut following), 0, "which is all the file held");
        add(&path, b"{\"stage\":\"over\"}\n");
        assert_eq!(
            keep(&mut following),
            0,
            "a talk ended by a line whose beginning this link never carried is followed no further"
        );
        assert!(
            steer::open_talks(near.path()).is_empty(),
            "and the other end, whose copy holds the stage, asks for no more of it"
        );
    }

    // Our council on the most a look carries of a talk (F36): the most
    // was of the bytes read, and nothing said how long the line that
    // carries them is, which is what a most over a link's lines will
    // be held against.
    #[test]
    fn a_look_of_a_talk_said_as_a_line_is_at_most_six_times_what_it_carries() {
        const MOST: usize = steer::READ_MOST;
        let dir = tempfile::tempdir().expect("a temporary folder");
        // Control bytes, each said in six as JSON, in lines of a
        // kibibyte: twice what a look carries.
        let mut line = vec![1; 1023];
        line.push(b'\n');
        talk_of(dir.path(), &line.repeat(2 * MOST / 1024));
        let mut following = following_from(dir.path(), 0);
        let mut looks = 0;
        loop {
            let looked = following.look();
            if looked.is_empty() {
                break;
            }
            for replies in looked {
                let said = serde_json::to_vec(&crate::link::Frame::Replies(replies))
                    .expect("a frame is said as JSON")
                    .len();
                assert!(
                    said <= 6 * MOST + 1024,
                    "a look's line is {said} bytes, past six times the most it carries and a \
                     kibibyte for whose talk it is"
                );
            }
            looks += 1;
        }
        assert_eq!(looks, 2, "the talk is carried in two looks");
    }
}

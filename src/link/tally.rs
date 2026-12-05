//! What a link sends, counted by the kind of frame: how many of each and
//! how many bytes their lines took. A realm's links once ran a third of a
//! home uplink, and nothing said which frames it went on, so each end
//! counts every line it writes, keeps the count in its store each minute
//! and as it ends, and `mycelium health` says it for each link up and
//! summed over them.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::Frame;

/// How many frames of one kind went, and the bytes their lines took,
/// each line's newline counted.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Count {
    /// How many frames.
    pub frames: u64,
    /// How many bytes.
    pub bytes: u64,
}

impl Count {
    /// This count with `other` added.
    #[must_use]
    pub const fn and(self, other: Self) -> Self {
        Self {
            frames: self.frames.saturating_add(other.frames),
            bytes: self.bytes.saturating_add(other.bytes),
        }
    }
}

/// What one link has sent since it began, by the kind of frame.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tally {
    /// When the link began, in milliseconds since the epoch.
    pub since: i64,
    /// What went of each kind, by the kind's name as the line says it.
    pub kinds: BTreeMap<String, Count>,
}

impl Tally {
    /// Nothing sent yet, by a link that began `since`.
    #[must_use]
    pub const fn since(since: i64) -> Self {
        Self {
            since,
            kinds: BTreeMap::new(),
        }
    }

    /// Counts a line of `bytes` that said a frame of `kind`.
    pub fn count(&mut self, kind: &str, bytes: usize) {
        let line = Count {
            frames: 1,
            bytes: u64::try_from(bytes).unwrap_or(u64::MAX),
        };
        let counted = self.kinds.entry(kind.to_owned()).or_default();
        *counted = counted.and(line);
    }

    /// Every kind's count together.
    #[must_use]
    pub fn whole(&self) -> Count {
        self.kinds
            .values()
            .fold(Count::default(), |all, one| all.and(*one))
    }
}

/// A link's way out, and the tally of what was written to it.
pub struct Counted<W> {
    /// Where the lines go.
    pub writing: W,
    /// What has gone.
    pub tally: Tally,
}

impl<W> Counted<W> {
    /// `writing`, with nothing written to it yet by a link begun `since`.
    pub const fn new(writing: W, since: i64) -> Self {
        Self {
            writing,
            tally: Tally::since(since),
        }
    }
}

/// The name a line says `frame`'s kind by, as the tally counts it. Every
/// kind is named, so one added later is counted under its own name.
#[must_use]
pub const fn kind(frame: &Frame) -> &'static str {
    match frame {
        Frame::Hello(_) => "Hello",
        Frame::Have { .. } => "Have",
        Frame::Message { .. } => "Message",
        Frame::Presence { .. } => "Presence",
        Frame::Patch { .. } => "Patch",
        Frame::Ended { .. } => "Ended",
        Frame::Share(_) => "Share",
        Frame::Machine(_) => "Machine",
        Frame::Start { .. } => "Start",
        Frame::Steer { .. } => "Steer",
        Frame::Update { .. } => "Update",
        Frame::Take { .. } => "Take",
        Frame::Carry { .. } => "Carry",
        Frame::End { .. } => "End",
        Frame::Follow { .. } => "Follow",
        Frame::Replies(_) => "Replies",
        Frame::Run { .. } => "Run",
        Frame::Ran { .. } => "Ran",
        Frame::Taken { .. } => "Taken",
        Frame::Unrun { .. } => "Unrun",
        Frame::Lend { .. } => "Lend",
        Frame::Lent { .. } => "Lent",
        Frame::Unlend { .. } => "Unlend",
        Frame::Started { .. } => "Started",
        Frame::HandedOver => "HandedOver",
        Frame::Carries { .. } => "Carries",
        Frame::Hands(_) => "Hands",
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::link::membership::{Membership, Realm};
    use crate::link::{send, stubs};
    use crate::share::exchange::Say;
    use crate::share::settle::State;
    use crate::share::version::Version;

    const QUEST: &str = "QEST-20261115-3QK7XW";
    const OTHER: &str = "QEST-20261116-8HV2MD";

    /// What skiff's end of a link has counted once it has said its hello
    /// and then `frames`, as its store keeps it, and how long each of
    /// those frames' lines was.
    async fn counted(frames: &[Frame]) -> (serde_json::Value, Vec<u64>) {
        let mut writing = Counted::new(tokio::io::sink(), 5);
        let skiff = Realm {
            name: "work".to_owned(),
            machine: "skiff".to_owned(),
        };
        send(&mut writing, &Frame::Hello(skiff.hello()))
            .await
            .expect("a hello goes");
        let mut lines = Vec::new();
        for frame in frames {
            send(&mut writing, frame).await.expect("a frame goes");
            let line = serde_json::to_vec(frame).expect("a frame writes");
            lines.push(line.len() as u64 + 1);
        }
        let kept = serde_json::to_value(&writing.tally).expect("a tally writes");
        (kept, lines)
    }

    /// One frame of `bytes`, as a tally writes a count.
    fn one(bytes: u64) -> serde_json::Value {
        json!({"frames": 1, "bytes": bytes})
    }

    /// The state of a file changed once on each of `machines`.
    fn changed_on(machines: &[&str]) -> State {
        State {
            hash: Some("0".repeat(64)),
            version: machines
                .iter()
                .fold(Version::default(), |version, machine| {
                    version.changed_on(machine)
                }),
        }
    }

    /// A whole file of `quest`'s, changed on `machines`, as it crosses.
    fn file(quest: &str, machines: &[&str]) -> Frame {
        Frame::Share(Say::File {
            quest: quest.to_owned(),
            file: "notes.md".to_owned(),
            state: changed_on(machines),
            body: Some("aGVyb24=".to_owned()),
            mode: None,
        })
    }

    /// A piece of a file of `quest`'s, changed on `machines`.
    fn piece(quest: &str, machines: &[&str]) -> Frame {
        Frame::Share(Say::Piece {
            quest: quest.to_owned(),
            file: "scratch/chart.bin".to_owned(),
            state: changed_on(machines),
            at: 0,
            len: 200_000,
            body: "aGVyb24=".to_owned(),
            mode: None,
        })
    }

    /// What this end holds of `quest`, naming no file.
    fn holds(quest: &str) -> Frame {
        Frame::Share(Say::Holds {
            quest: quest.to_owned(),
            files: BTreeMap::new(),
        })
    }

    /// An ask for `file` of `quest`'s.
    fn want(quest: &str, file: &str) -> Frame {
        Frame::Share(Say::Want {
            quest: quest.to_owned(),
            file: file.to_owned(),
            at: None,
        })
    }

    /// `session`'s presence: a stub for one on the worker `relayed`
    /// names, or a session of this machine's own.
    fn presence(session: &str, relayed: Option<&str>) -> Frame {
        let mut body = json!({"session": session, "state": "idle"});
        if let Some(worker) = relayed {
            body[stubs::RELAYED_FROM] = json!(worker);
        }
        Frame::Presence {
            session: session.to_owned(),
            body,
            leases: None,
            held: None,
            started_by: None,
        }
    }

    /// What moved of `session`'s presence.
    fn patch(session: &str) -> Frame {
        Frame::Patch {
            session: session.to_owned(),
            set: [("state".to_owned(), json!("busy"))].into_iter().collect(),
            unset: Vec::new(),
            leases: None,
            held: None,
            started_by: None,
        }
    }

    /// A message, as this machine keeps one said on `worker`, or one
    /// said here.
    fn message(id: &str, worker: Option<&str>) -> Frame {
        let mut body = json!({"from": "@20KSI7", "text": "the tide turns"});
        if let Some(worker) = worker {
            body["worker"] = json!(worker);
        }
        Frame::Message {
            id: id.to_owned(),
            body,
        }
    }

    #[tokio::test]
    async fn a_file_this_machine_never_changed_is_counted_as_passed_on() {
        // Proves a link counts apart the files it only passes on: one
        // whose version holds no change of this machine's was written
        // elsewhere and crosses this machine on its way, while one this
        // machine changed at all, or that no machine has, and what this
        // end says of a quest, are its own.
        let (tally, lines) = counted(&[
            file(QUEST, &["wren"]),
            file(QUEST, &["wren", "skiff"]),
            file(QUEST, &["skiff"]),
            piece(QUEST, &["wren", "tern"]),
            file(QUEST, &[]),
            holds(QUEST),
            want(QUEST, "notes.md"),
        ])
        .await;
        assert_eq!(tally["kinds"]["Share"]["frames"], 7, "{tally}");
        assert_eq!(
            tally["passed"],
            json!({"Share": {"frames": 2, "bytes": lines[0] + lines[3]}}),
            "only the file and the piece no change of skiff's is in: {tally}"
        );
    }

    #[tokio::test]
    async fn a_workers_session_and_its_words_are_counted_as_passed_on() {
        // Proves a link counts apart what it says for a worker: the
        // stub of a session there, what moves of it and its ending, and
        // a message said there, while this machine's own sessions and
        // messages are its own. An id that ended as a worker's and is
        // said again as a session here is this machine's from then.
        let (tally, lines) = counted(&[
            presence("lane", Some("wren")),
            patch("lane"),
            presence("mine", None),
            patch("mine"),
            Frame::Ended {
                session: "lane".to_owned(),
            },
            Frame::Ended {
                session: "mine".to_owned(),
            },
            presence("lane", None),
            patch("lane"),
            message("m1", Some("wren")),
            message("m2", None),
        ])
        .await;
        assert_eq!(tally["kinds"]["Presence"]["frames"], 3, "{tally}");
        assert_eq!(tally["kinds"]["Patch"]["frames"], 3, "{tally}");
        assert_eq!(
            tally["passed"],
            json!({
                "Presence": one(lines[0]),
                "Patch": one(lines[1]),
                "Ended": one(lines[4]),
                "Message": one(lines[8]),
            }),
            "only the worker's session and message are passed on: {tally}"
        );
    }

    #[tokio::test]
    async fn a_patch_saying_whose_a_session_is_moves_how_it_is_counted() {
        // Proves a link follows a session that changes hands with no
        // presence said whole: a patch that takes the worker's name off
        // a stub makes the session this machine's from that line on,
        // and one that puts a worker's name on makes it the worker's.
        let moved = |session: &str, worker: Option<&str>| Frame::Patch {
            session: session.to_owned(),
            set: worker
                .map(|worker| (stubs::RELAYED_FROM.to_owned(), json!(worker)))
                .into_iter()
                .collect(),
            unset: match worker {
                Some(_) => Vec::new(),
                None => vec![stubs::RELAYED_FROM.to_owned()],
            },
            leases: None,
            held: None,
            started_by: None,
        };
        let (tally, lines) = counted(&[
            presence("lane", Some("wren")),
            moved("lane", None),
            patch("lane"),
            presence("mine", None),
            moved("mine", Some("wren")),
            patch("mine"),
        ])
        .await;
        assert_eq!(tally["kinds"]["Patch"]["frames"], 4, "{tally}");
        assert_eq!(
            tally["passed"],
            json!({
                "Presence": one(lines[0]),
                "Patch": {"frames": 2, "bytes": lines[4] + lines[5]},
            }),
            "a session is counted as whose its last line said it was: {tally}"
        );
    }

    #[tokio::test]
    async fn what_is_shared_is_counted_by_its_quest() {
        // Proves a link counts what it shares by the quest each line
        // names, a file's bytes and what is said of them alike, so a
        // read says which quest's files a link went on; a line naming
        // every quest, and one of no share, are counted under none.
        // A tally kept before this reads as it was, and says nothing
        // more.
        let every = serde_json::from_value::<Frame>(json!({
            "Share": {"Shares": {"quests": [QUEST, OTHER]}},
        }))
        .expect("a frame");
        let (tally, lines) = counted(&[
            file(QUEST, &["skiff"]),
            piece(QUEST, &["wren"]),
            holds(QUEST),
            want(OTHER, "notes.md"),
            every,
            presence("mine", None),
        ])
        .await;
        assert_eq!(tally["kinds"]["Share"]["frames"], 5, "{tally}");
        assert_eq!(
            tally["quests"],
            json!({
                QUEST: {"frames": 3, "bytes": lines[0] + lines[1] + lines[2]},
                OTHER: one(lines[3]),
            }),
            "each share is counted under the quest it names: {tally}"
        );

        let before = json!({"since": 5, "kinds": {"Share": {"frames": 1, "bytes": 9}}});
        let read: Tally = serde_json::from_value(before.clone()).expect("an older tally reads");
        assert_eq!(
            serde_json::to_value(&read).expect("a tally writes"),
            before,
            "a tally with nothing passed on or shared says neither"
        );
    }

    #[tokio::test]
    async fn only_the_quests_most_was_shared_of_are_kept_by_name() {
        // Proves a link's tally names at most 64 quests, so a link that
        // shares hundreds keeps a small file each minute: past that the
        // quest least was shared of gives up its name, and its count is
        // kept with the others', so nothing shared goes uncounted.
        let quest = |nth: usize| format!("QEST-20261117-{nth:06}");
        let frames: Vec<Frame> = (0..70)
            .map(|nth| want(&quest(nth), &"x".repeat(nth + 1)))
            .collect();
        let (tally, lines) = counted(&frames).await;
        let named = tally["quests"].as_object().expect("quests are named");
        assert_eq!(named.len(), 64, "{tally}");
        for nth in 0..70 {
            assert_eq!(
                named.contains_key(&quest(nth)),
                nth >= 6,
                "the six least was shared of give up their names: {nth}"
            );
        }
        assert_eq!(
            tally["others"],
            json!({"frames": 6, "bytes": lines[..6].iter().sum::<u64>()}),
            "what they were sent is still counted: {tally}"
        );
    }

    #[test]
    fn each_kind_is_named_as_its_line_says_it() {
        // Proves the tally names each kind as the line's own tag, so what
        // health says reads against a captured line.
        let frames = [
            Frame::HandedOver,
            Frame::Ended {
                session: "a".to_owned(),
            },
            Frame::Taken { ask: 1 },
        ];
        for frame in frames {
            let line = serde_json::to_value(&frame).expect("a frame writes");
            let tag = match &line {
                serde_json::Value::String(tag) => tag.clone(),
                serde_json::Value::Object(fields) => fields.keys().next().expect("a tag").clone(),
                other => panic!("a frame is a tag or an object: {other}"),
            };
            assert_eq!(kind(&frame), tag, "{line}");
        }
    }

    #[test]
    fn a_tally_counts_each_kinds_frames_and_bytes_and_their_whole() {
        // Proves each kind's frames and bytes are counted apart and summed
        // whole.
        let mut tally = Tally::since(5);
        tally.count("Presence", 300);
        tally.count("Presence", 200);
        tally.count("Message", 60_000);
        assert_eq!(
            tally.kinds["Presence"],
            Count {
                frames: 2,
                bytes: 500
            }
        );
        assert_eq!(
            tally.kinds["Message"],
            Count {
                frames: 1,
                bytes: 60_000
            }
        );
        assert_eq!(
            tally.whole(),
            Count {
                frames: 3,
                bytes: 60_500
            }
        );
        assert_eq!(tally.since, 5);
    }
}

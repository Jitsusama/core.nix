//! A stop the person said, kept on a worker machine: what is asked of
//! its stops folder, the record it keeps there, and how an ask ended.
//!
//! A person stops their agents by a word said where they work. The
//! tool that hears it writes a record of each stop into a folder that
//! every session on that machine reads before it goes on. A worker
//! machine is another machine, with a folder of its own. The one
//! other road for a record onto it is a command run there as the
//! person's, and a worker machine whose launcher runs commands as
//! another account than its node's can begin none: a stop said where
//! the person works would hold no session there. So a worker
//! machine's node keeps the record itself
//! ([`crate::wire::Request::Stops`]), for one asker alone, the machine
//! that made it, as it lays a brake ([`crate::wire::Request::Stays`]).
//!
//! The node makes the file's name and its bytes from typed fields
//! ([`Record`]), so nothing an asker words is a path or a line of the
//! file. What bounds a record is said beside each bound.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// A stop's record asked kept or dropped on a worker machine
/// ([`crate::wire::Request::Stops`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Asked {
    /// The worker machine whose stops folder it is.
    pub machine: String,
    /// What is asked of that folder.
    pub act: Act,
    /// The machine that asked, as the end of its link with this one
    /// says; absent where a client asks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
}

/// What is asked of a worker machine's stops folder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Act {
    /// Keep this record, in the place of one of its id where one is
    /// there.
    Keep(Box<Record>),
    /// Drop the record of this id, which may not be there.
    Drop(String),
}

impl Act {
    /// The id of the record it is asked of.
    #[must_use]
    pub fn id(&self) -> &str {
        match self {
            Self::Keep(record) => &record.id,
            Self::Drop(id) => id,
        }
    }

    /// What it asks, as a log says it.
    #[must_use]
    pub const fn word(&self) -> &'static str {
        match self {
            Self::Keep(_) => "keep",
            Self::Drop(_) => "drop",
        }
    }

    /// Why no node takes this, where its id is none a file is named
    /// by or its record is more than a worker machine keeps: read by
    /// each node it reaches, before the id is said in any log.
    #[must_use]
    pub fn untaken(&self) -> Option<String> {
        if !is_an_id(self.id()) {
            return Some(NO_ID.to_owned());
        }
        match self {
            Self::Keep(record) => record.too_long(),
            Self::Drop(_) => None,
        }
    }
}

/// What an id that names no file is refused with. The id isn't said:
/// it is the asker's word, and is refused for what it holds.
pub const NO_ID: &str = "a stop's id is 1 to 200 letters, digits, `.` and `-`, the first of them \
                         no `.`, and this one isn't";

/// The longest id, which with `.json` after it still names a file.
const ID_LONGEST: usize = 200;

/// Whether `id` is one a worker machine names a record's file by:
/// letters, digits, `.` and `-` alone, so it holds no slash and is
/// one name in one folder, and no `.` first, so it is neither `..`
/// nor a name the node stages a record under.
#[must_use]
pub fn is_an_id(id: &str) -> bool {
    let letters = id.bytes();
    !id.is_empty()
        && id.len() <= ID_LONGEST
        && !id.starts_with('.')
        && letters
            .into_iter()
            .all(|letter| letter.is_ascii_alphanumeric() || letter == b'.' || letter == b'-')
}

/// What a worker machine keeps of a stop: what a session there reads
/// of one, and no more. Any other field is refused by its name, never
/// dropped: a field dropped unseen could be the one that narrows a
/// stop or lifts it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Record {
    /// Its id, which is its file's name there with `.json` after it,
    /// so the two can't part.
    pub id: String,
    /// Whether whoever heard it only watches, holding nothing yet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shadow: Option<bool>,
    /// Who said it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub said_by: Option<String>,
    /// Where it was said.
    #[serde(default, rename = "where", skip_serializing_if = "Option::is_none")]
    pub said_where: Option<Where>,
    /// The words it was said in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub words: Option<String>,
    /// What it reaches, each in the words of the tool that heard it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reaches: Option<Vec<String>>,
    /// When it was resumed and by whom, where it was.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resumed: Option<Resumed>,
    /// When whatever asked sent this copy, in milliseconds since 1970
    /// by its own clock. An id stands again after it was resumed, a
    /// copy in the same words as the first, and an ask that went
    /// unanswered may land after one sent since: so a worker
    /// machine's node writes no copy over one of its id sent later,
    /// and the copies end as they were sent in whatever order they
    /// land. A copy that says none asks no order, as one a hand
    /// keeps.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sent: Option<u64>,
}

/// Where a stop was said.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Where {
    /// In words.
    Said(String),
    /// As a link and the thread under it.
    At(At),
}

/// A link a stop was said at, and its thread.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct At {
    /// The link.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
    /// The thread under it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thread: Option<String>,
}

/// When a stop was resumed, and by whom.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Resumed {
    /// When, in milliseconds since 1970.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<u64>,
    /// By whom.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
}

/// How many records a worker machine's folder holds, every one
/// counted, the resumed with the standing, before a keep of an id not
/// there takes away the resumed record sent longest ago. What asks
/// resumes a stop by keeping its record again, and each session there
/// reads every record in the folder before it goes on, so left alone
/// the folder grows with every stop ever said and resumed. A record
/// kept in the place of one of its id counts nothing.
pub const MAKES_ROOM_AT: usize = 256;

/// The most records a worker machine's folder holds where none of
/// them says it was resumed, past which a keep of an id not there is
/// refused. A stop that stands is never taken away for another, so
/// only this guards the worker machine's one disk: at a record's most
/// it is 128 MiB. Short of it a stop the person said is kept, however
/// many stand.
pub const MOST_RECORDS: usize = 4096;

/// The field a worker machine's node writes into each record it
/// keeps: the machine that had it kept, as its link's key proved it,
/// so a record says which road laid it. No asker says it.
pub const CARRIED_FROM: &str = "carried_from";

/// The fields a worker machine keeps of a stop, as a refusal lists
/// them.
const KEPT: &str = "id, shadow, said_by, where, words, reaches, resumed and sent";

/// The most of a field's name a refusal shows: it is the asker's word.
const NAME_SHOWN: usize = 40;

impl Record {
    /// The most bytes of a record as it crosses, which is this record
    /// written as one line of JSON. It crosses as one line of a link
    /// that every other ask of its machine shares, and each session
    /// on that machine reads every record its folder holds before it
    /// goes on, so a record of any length would hold both for as long
    /// as it is.
    pub const MOST_BYTES: usize = 32 * 1024;

    /// The record `said` words, a JSON object.
    ///
    /// # Errors
    ///
    /// Why a worker machine keeps none of it: it is no object, it
    /// holds a field that machine doesn't keep, which is named, a
    /// field is of another shape than that machine keeps it in, its
    /// id names no file, or it is longer than that machine keeps.
    pub fn read(said: &str) -> Result<Self, String> {
        let no_record =
            |error: &dyn std::fmt::Display| format!("this is no stop's record: {error}");
        let said: Value = serde_json::from_str(said).map_err(|error| no_record(&error))?;
        let Value::Object(fields) = &said else {
            return Err(no_record(&"it is no JSON object"));
        };
        let unkept = |within: &str, kept: &[&str], listed: &str| {
            let fields = match within {
                "" => Some(fields),
                within => fields.get(within).and_then(Value::as_object),
            };
            let name = fields?.keys().find(|name| !kept.contains(&name.as_str()))?;
            let name: String = name.chars().take(NAME_SHOWN).collect();
            let of = match within {
                "" => "a stop".to_owned(),
                within => format!("a stop's `{within}`"),
            };
            Some(format!(
                "a room keeps no field {name:?} of {of}: it keeps {listed}"
            ))
        };
        let top = [
            "id", "shadow", "said_by", "where", "words", "reaches", "resumed", "sent",
        ];
        let refused = unkept("", &top, KEPT)
            .or_else(|| unkept("where", &["link", "thread"], "link and thread"))
            .or_else(|| unkept("resumed", &["at", "by"], "at and by"));
        if let Some(why) = refused {
            return Err(why);
        }
        let record: Self = serde_json::from_value(said).map_err(|error| no_record(&error))?;
        match Act::Keep(Box::new(record.clone())).untaken() {
            Some(why) => Err(why),
            None => Ok(record),
        }
    }

    /// Why this is more than a worker machine keeps, where it is
    /// ([`Self::MOST_BYTES`]).
    fn too_long(&self) -> Option<String> {
        let most = Self::MOST_BYTES;
        // A record that can't be written crosses no link either.
        let bytes = serde_json::to_vec(self).map_or(usize::MAX, |line| line.len());
        (bytes > most).then(|| {
            format!(
                "a stop's record is {bytes} bytes as it crosses, and a room keeps one of at \
                 most {most}"
            )
        })
    }
}

/// How a stop's record asked kept or dropped on a worker machine
/// ended ([`crate::wire::Response::Stops`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Answered {
    /// The worker machine asked.
    pub machine: String,
    /// How it ended.
    pub ended: Ended,
}

/// How an ask of a worker machine's stops folder ended, each told
/// apart by a word and a status ([`Self::word`], [`Self::status`]),
/// since what asks holds the stop itself and asks again by which it
/// was.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Ended {
    /// The record stands in the worker machine's folder, renamed into
    /// place and the folder synced.
    Kept,
    /// No record of that id stands in the worker machine's folder.
    Dropped,
    /// The ask was put nowhere that could act on it: no node here
    /// answered, no link reaches the worker machine now, or its end
    /// couldn't ask its node. The record is as it was.
    Unreached {
        /// Why.
        why: String,
    },
    /// The ask was put to the worker machine's link, or to a node,
    /// and never answered, or answered by what is no ending of it, so
    /// the record may be kept or dropped or as it was; or the worker
    /// machine did what was asked and couldn't sync its folder after,
    /// so it may not stand after a power cut. An ask is safe made
    /// again: a record kept twice is the same bytes, and one dropped
    /// twice is as gone.
    Unknown {
        /// Why.
        why: String,
    },
    /// The ask reached the machine it names and was judged there and
    /// not done, for what asking again wouldn't mend: the record is
    /// none a worker machine keeps, the one of its id there was sent
    /// later, its folder is full of stops that stand, or it couldn't
    /// be written or taken away. That machine answered, so it is in
    /// reach, and the record of that id there is as it was.
    Refused {
        /// Why, on one line.
        why: String,
    },
    /// The ask was refused on the asker's own machine before any link
    /// was tried, so it says nothing of whether the machine it names
    /// is in reach: the record is none a worker machine keeps, the
    /// asker isn't the person, or the node there takes no such ask
    /// from it. Asking again the same way ends the same.
    Unasked {
        /// Why, on one line.
        why: String,
    },
    /// The machine asked doesn't take the asking machine's word as
    /// that of the one that made it: its link's key isn't proved, or
    /// its record names no maker or another. Such a machine may be
    /// the person's own, where their own command keeps a stop.
    NotItsMaker {
        /// Why, on one line.
        why: String,
    },
    /// The worker machine's node keeps no stops folder: its start
    /// told it of none, and the one its account would read isn't
    /// there.
    NoFolder,
    /// A node on the way, or either end of the worker machine's link,
    /// is from before this ask.
    TooOld {
        /// What it said.
        why: String,
    },
}

impl Ended {
    /// The one word this is said in, first on a line.
    #[must_use]
    pub const fn word(&self) -> &'static str {
        match self {
            Self::Kept => "kept",
            Self::Dropped => "dropped",
            Self::Unreached { .. } => "unreached",
            Self::Unknown { .. } => "unknown",
            Self::Refused { .. } => "refused",
            Self::Unasked { .. } => "unasked",
            Self::NotItsMaker { .. } => "not-its-maker",
            Self::NoFolder => "no-folder",
            Self::TooOld { .. } => "too-old",
        }
    }

    /// The status `mycelium stops` ends with for this: 0 where it was
    /// done, and otherwise the shell's own for a service out of reach
    /// (69), a failure that may pass (75), data refused (65), an
    /// asker not let (77), a configuration lacking (78), a protocol
    /// the other end doesn't speak (76) and a command wrongly used
    /// (64), said of an ask refused before any link was tried. A
    /// client from before the act ends 64 too, its status for words
    /// it can't read: it asked nothing of the machine either.
    #[must_use]
    pub const fn status(&self) -> u8 {
        match self {
            Self::Kept | Self::Dropped => 0,
            Self::Unreached { .. } => 69,
            Self::Unknown { .. } => 75,
            Self::Refused { .. } => 65,
            Self::Unasked { .. } => 64,
            Self::NotItsMaker { .. } => 77,
            Self::NoFolder => 78,
            Self::TooOld { .. } => 76,
        }
    }

    /// Why it wasn't done, where it wasn't.
    #[must_use]
    pub fn why(&self) -> Option<&str> {
        match self {
            Self::Kept | Self::Dropped => None,
            Self::Unreached { why }
            | Self::Unknown { why }
            | Self::Refused { why }
            | Self::Unasked { why }
            | Self::NotItsMaker { why }
            | Self::TooOld { why } => Some(why),
            Self::NoFolder => Some(NO_FOLDER),
        }
    }
}

/// What a worker machine that keeps no stops folder is said with.
pub const NO_FOLDER: &str = "its node was told of no stops folder as it started, and the one \
                             its own account would read isn't there";

/// What a node from before this ask answers one: it reads no such
/// request, and says so in these words first.
pub const UNREAD_BY_AN_OLDER_NODE: &str = "not a request: ";

/// What an end from before this ask can't do, as the end that would
/// ask it says of it.
pub const AN_OLDER_END_CANNOT: &str = "keep or drop a stop's record";

/// What a link from before this ask carries none of, as the node
/// that would hand it one says of it.
pub const AN_OLDER_LINK_CARRIES_NO: &str = "a stop's record";

/// The stops folder a node told of none keeps a stop's record in
/// ([`Asked`]): `pineapple/stops` in its account's state home, where
/// the tool that hears the person's stops keeps its own, and only
/// where that stands as a folder already. The node never makes it: a
/// folder it made would be one no session there reads. It is for
/// worker machines made before their unit named the folder
/// (`MYCELIUM_STOPS`), whose image lays a link there to the folder
/// their sessions read; the link is followed.
#[must_use]
pub fn standing() -> Option<PathBuf> {
    standing_in(&crate::place::state_home())
}

/// The stops folder standing in the state home `state_home`
/// ([`standing`]): none under one not named whole from the
/// root, which would be found from wherever the node was started.
fn standing_in(state_home: &Path) -> Option<PathBuf> {
    let folder = state_home.join("pineapple").join("stops");
    (folder.is_absolute() && std::fs::metadata(&folder).is_ok_and(|found| found.is_dir()))
        .then_some(folder)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// Why a worker machine keeps none of `said`.
    fn unkept(said: &Value) -> String {
        Record::read(&said.to_string()).expect_err("no record a room keeps")
    }

    #[test]
    fn a_record_is_read_from_the_eight_fields_a_machine_keeps_each_but_its_id_left_out_or_null() {
        let whole = json!({
            "id": "slack-C1-1.000000", "shadow": false, "said_by": "U1",
            "where": {"link": "https://chat.example/1", "thread": "1.000000"},
            "words": "halt", "reaches": ["everything"],
            "resumed": {"at": 1_796_500_000_000_u64, "by": "U1"}, "sent": 1_796_500_000_001_u64,
        });
        let read = Record::read(&whole.to_string()).expect("a record");
        assert_eq!(
            serde_json::to_value(&read).expect("it is JSON"),
            whole,
            "written as it was read, a link and its thread, who resumed it and when it was \
             sent among it"
        );
        let bare = Record::read("{\"id\":\"stop-1\"}").expect("an id alone");
        assert_eq!(
            serde_json::to_string(&bare).ok().as_deref(),
            Some("{\"id\":\"stop-1\"}"),
            "a field left out is left out of the file, so a stop that says nothing of \
             its shadow is read there as one in shadow, as it was said"
        );
        let nulls = json!({
            "id": "stop-1", "shadow": null, "said_by": null, "where": null, "words": null,
            "reaches": null, "resumed": null, "sent": null,
        });
        assert_eq!(
            Record::read(&nulls.to_string()),
            Ok(bare),
            "and one said as null is as one left out"
        );
        let said = json!({"id": "stop-1", "where": "a channel"});
        let read = Record::read(&said.to_string()).expect("where, in words");
        assert_eq!(read.said_where, Some(Where::Said("a channel".to_owned())));
    }

    #[test]
    fn a_field_a_worker_machine_doesnt_keep_is_refused_by_its_name_and_never_dropped() {
        assert_eq!(
            unkept(&json!({"id": "stop-1", "narrowed_to": ["one quest"]})),
            "a room keeps no field \"narrowed_to\" of a stop: it keeps id, shadow, said_by, \
             where, words, reaches, resumed and sent",
            "a field dropped unseen could be the one that narrows a stop"
        );
        assert_eq!(
            unkept(&json!({"id": "stop-1", "carried_from": "wren"})),
            "a room keeps no field \"carried_from\" of a stop: it keeps id, shadow, said_by, \
             where, words, reaches, resumed and sent",
            "nor does an asker say which machine had it kept: the room's node writes that"
        );
        assert_eq!(
            unkept(&json!({"id": "stop-1", "where": {"link": "l", "channel": "c"}})),
            "a room keeps no field \"channel\" of a stop's `where`: it keeps link and thread"
        );
        assert_eq!(
            unkept(&json!({"id": "stop-1", "resumed": {"at": 1, "why": "done"}})),
            "a room keeps no field \"why\" of a stop's `resumed`: it keeps at and by"
        );
        let long = "n".repeat(300);
        let why = unkept(&json!({"id": "stop-1", long.as_str(): 1}));
        assert!(
            why.contains(&"n".repeat(40)) && !why.contains(&"n".repeat(41)),
            "a name is the asker's word, and is shown only so far: {why}"
        );
    }

    #[test]
    fn what_is_no_record_is_refused_saying_what_it_is() {
        for (said, opens) in [
            ("halt", "this is no stop's record: "),
            ("[]", "this is no stop's record: it is no JSON object"),
            ("{}", "this is no stop's record: missing field `id`"),
            ("{\"id\":7}", "this is no stop's record: "),
            (
                "{\"id\":\"a\",\"shadow\":\"no\"}",
                "this is no stop's record: ",
            ),
            (
                "{\"id\":\"a\",\"reaches\":\"all\"}",
                "this is no stop's record: ",
            ),
            (
                "{\"id\":\"a\",\"resumed\":{\"at\":\"now\"}}",
                "this is no stop's record: ",
            ),
        ] {
            let why = Record::read(said).expect_err("no record");
            assert!(why.starts_with(opens), "{said}: {why}");
        }
        assert_eq!(unkept(&json!({"id": "../stop-1"})), NO_ID);
        let most = Record::MOST_BYTES;
        let long = json!({"id": "a", "words": "w".repeat(most)});
        assert_eq!(
            unkept(&long),
            format!(
                "a stop's record is {} bytes as it crosses, and a room keeps one of at most \
                 {most}",
                most + "{\"id\":\"a\",\"words\":\"\"}".len()
            )
        );
    }

    #[test]
    fn an_id_is_one_name_in_one_folder() {
        for id in ["a", "A.b-9", "slack-C1-1.000000", &"a".repeat(200)] {
            assert!(is_an_id(id), "{id:?} names a file");
        }
        for id in [
            "",
            ".",
            "..",
            ".a",
            "a/b",
            "/a",
            "a\\b",
            "a b",
            "a:b",
            "a_b",
            "a\n",
            "\u{e9}",
            &"a".repeat(201),
        ] {
            assert!(!is_an_id(id), "{id:?} names none");
            assert_eq!(Act::Drop(id.to_owned()).untaken().as_deref(), Some(NO_ID));
        }
        assert!(
            !NO_ID.contains("a/b"),
            "a refusal says the rule and never the id, which is the asker's word"
        );
    }

    #[test]
    fn each_way_an_ask_ends_is_told_by_a_word_and_a_status_of_its_own() {
        let why = || "w".to_owned();
        let ways = [
            (Ended::Kept, "kept", 0, json!("kept")),
            (Ended::Dropped, "dropped", 0, json!("dropped")),
            (
                Ended::Unreached { why: why() },
                "unreached",
                69,
                json!({"unreached": {"why": "w"}}),
            ),
            (
                Ended::Unknown { why: why() },
                "unknown",
                75,
                json!({"unknown": {"why": "w"}}),
            ),
            (
                Ended::Refused { why: why() },
                "refused",
                65,
                json!({"refused": {"why": "w"}}),
            ),
            (
                Ended::Unasked { why: why() },
                "unasked",
                64,
                json!({"unasked": {"why": "w"}}),
            ),
            (
                Ended::NotItsMaker { why: why() },
                "not-its-maker",
                77,
                json!({"not-its-maker": {"why": "w"}}),
            ),
            (Ended::NoFolder, "no-folder", 78, json!("no-folder")),
            (
                Ended::TooOld { why: why() },
                "too-old",
                76,
                json!({"too-old": {"why": "w"}}),
            ),
        ];
        let mut statuses = std::collections::BTreeSet::new();
        for (ended, word, status, wire) in ways {
            assert_eq!((ended.word(), ended.status()), (word, status));
            assert_eq!(
                serde_json::to_value(&ended).expect("it is JSON"),
                wire,
                "and crosses under the same word"
            );
            assert_eq!(
                ended.why().is_none(),
                status == 0,
                "{word}: why is said of each that wasn't done"
            );
            statuses.insert(status);
        }
        assert_eq!(
            statuses.len(),
            8,
            "done is one status, and each other way has its own"
        );
        assert_eq!(
            Ended::Unasked { why: why() }.status(),
            64,
            "an ask refused before a link is tried ends as a client from before the act \
             does on words it can't read: neither asked the machine anything"
        );
        assert_eq!(Ended::NoFolder.why(), Some(NO_FOLDER));
    }

    #[test]
    fn an_act_crosses_as_its_word_and_says_its_id() {
        let keep: Act = serde_json::from_value(json!({"keep": {"id": "stop-1"}})).expect("a keep");
        let dropped: Act = serde_json::from_value(json!({"drop": "stop-1"})).expect("a drop");
        assert_eq!(
            (keep.id(), keep.word(), dropped.id(), dropped.word()),
            ("stop-1", "keep", "stop-1", "drop")
        );
        assert_eq!((keep.untaken(), dropped.untaken()), (None, None));
        let unkept = serde_json::from_value::<Act>(json!({"keep": {"id": "a", "lifted": true}}));
        assert!(
            unkept.is_err(),
            "a node reads no field a room doesn't keep, whoever framed it"
        );
    }

    // A worker machine made before its unit named its stops folder is
    // laid a link in its node's state home to the folder its sessions
    // read. A node that made the folder where none stood would keep
    // records no session there reads, and say each was kept.
    #[test]
    fn a_stops_folder_a_node_is_told_nothing_of_is_one_that_stands_already_and_never_made() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let state = dir.path().join("state");
        std::fs::create_dir_all(&state).expect("a state home");
        assert_eq!(standing_in(&state), None, "none stands there");
        assert!(
            !state.join("pineapple").exists(),
            "and looking makes none: one made here is one no session reads"
        );
        let read = dir.path().join("read");
        std::fs::create_dir_all(&read).expect("the folder sessions read");
        std::fs::create_dir_all(state.join("pineapple")).expect("the tool's folder");
        let stops = state.join("pineapple").join("stops");
        std::fs::write(&stops, "").expect("a file in its place");
        assert_eq!(standing_in(&state), None, "a file there is no folder");
        std::fs::remove_file(&stops).expect("it is taken away");
        std::os::unix::fs::symlink(&read, &stops).expect("a link to it");
        assert_eq!(
            standing_in(&state),
            Some(stops.clone()),
            "a link to a folder is followed, as a room's image lays one"
        );
        std::fs::remove_dir(&read).expect("the folder goes");
        assert_eq!(standing_in(&state), None, "a link to nothing is none");
        std::fs::remove_file(&stops).expect("the link goes");
        std::fs::create_dir(&stops).expect("a folder of its own");
        assert_eq!(standing_in(&state), Some(stops));
        assert_eq!(
            standing_in(Path::new("")),
            None,
            "and none under a state home not named whole from the root, which would be \
             found from wherever the node was started"
        );
    }
}

//! The read ask: the person read landings, by their keys, which the
//! launcher says as he opens one or its drawer (Agents.qml's
//! `readLanding`) and the daemon keeps (landed.rs's `Reading`).
//!
//! It is taken from the launcher alone, proved as the asker of a start
//! is (asker.rs), since a record of what he read must say only what he
//! did. Until 17 December 2026 any program of his account was taken at
//! its word: a session with no way to take its own landings off his
//! list sent the ask from a shell, and his record said he read three
//! landings he never opened. A session withdraws a landing of its own
//! instead (withdrawn.rs), and each refusal here ends on that.
//!
//! It says the truth of what it did, too. That night the ask first
//! named keys no landing had, was answered the three it sent, and wrote
//! three marks of nothing over sixteen older ones. Only a key a landing
//! served has is told the loop, the answer counts those, and with none
//! the ask is refused and nothing is told.
//!
//! A shell a check runs outside its unit, on a nested niri, can't be
//! proved, and such a check reads a landing to see it reach History. So
//! a daemon started with [`FROM_ANY`] takes a read from any program of
//! its account, as every daemon did before; its unit never gives the
//! flag, which checks.nix holds, and it says so as it starts.

use std::os::unix::net::UnixStream;
use std::path::Path;
use std::sync::mpsc;

use serde_json::{Value, json};

use crate::asker;
use crate::clock;
use crate::feedback::Landings;
use crate::pained;
use crate::sources::Heard;
use crate::starts::{self, Keeping};
use crate::wants::kept::ungiven::{self, Ungiven};
use crate::wants::kept::{FILE, Kept};

/// The ask, as the launcher sends it: `{"ask": "read", "keys": [..]}`.
pub const ASK: &str = "read";

/// The flag a check starts the daemon with, where its shell runs
/// outside the unit a shell is proved by.
pub const FROM_ANY: &str = "--reads-from-any";

/// The starts kept and the asks kept, as the daemon reads them at its
/// start.
pub type Keeps = (Keeping, Kept);

/// What a read is held to: the landings served, by key, and what says
/// whether a connection is the launcher's. With them, his answers that
/// reached nobody, which he clears as he reads them and which are
/// held to the same proof (wants/kept/ungiven.rs).
pub struct Reads {
    pub landings: Landings,
    pub ungiven: Ungiven,
    /// asker.rs's `the_shell`; a stand-in's word in a case; and every
    /// connection's yes where the daemon was started [`FROM_ANY`].
    pub shell: fn(&UnixStream) -> Result<(), String>,
}

impl Reads {
    /// Reads held to `landings` and taken from the launcher alone, or,
    /// `from_any`, from any program of the account, which is said to
    /// the journal once, here.
    pub fn of(landings: Landings, from_any: bool) -> Self {
        if from_any {
            eprintln!(
                "agents: started {FROM_ANY}, as a check starts it: a read is taken from any \
                 program of this account, so what is marked read may be more than the \
                 person read"
            );
        }
        Self {
            landings,
            ungiven: Ungiven::default(),
            shell: if from_any {
                |_| Ok(())
            } else {
                asker::the_shell
            },
        }
    }

    /// The starts kept and the asks kept, each read from beside
    /// `kept`, and reads as [`of`] makes them, held too to his
    /// answers that reached nobody among those asks. All are read
    /// before the socket listens, so a shell's first ask of which
    /// starts are kept, and its first clearing of such an answer,
    /// find them. What the reading of the asks left out, or why none
    /// is, is said here.
    ///
    /// [`of`]: Reads::of
    pub fn with_keeps(kept: &Path, landings: Landings, from_any: bool) -> (Keeps, Self) {
        let keeping = Keeping::read(&kept.with_file_name(starts::FILE), clock::now_ms());
        let (mut kept, unread) = Kept::read(&kept.with_file_name(FILE));
        // That none stands for a file unread is a pain (pained.rs).
        pained::say(unread, &kept.pained());
        let ungiven = kept.ungiven();
        let reads = Self::of(landings, from_any);
        ((keeping, kept), Self { ungiven, ..reads })
    }

    /// What the shell's word of what he read is answered, on the
    /// connection `stream` it came on: a read of landings (`answer`),
    /// at this moment, or a clearing of answers of his that reached
    /// nobody (ungiven.rs's `READ`), which tells the loop only that
    /// some went. Each is held to `shell` and says to `journal` what
    /// it refused that may be his own.
    pub fn answer(
        &self,
        said: &Value,
        stream: &UnixStream,
        told: &mpsc::Sender<Heard>,
        journal: impl FnOnce(String, &str),
    ) -> Value {
        let shell = || (self.shell)(stream);
        if said["ask"] == ungiven::READ {
            let moved = || drop(told.send(Heard::UngivenRead));
            return self.ungiven.answer(said, shell, moved, journal);
        }
        let now = i64::try_from(clock::now_ms()).unwrap_or(0);
        answer(said, shell, &self.landings, (told, now), journal)
    }
}

/// How a session takes a landing of its own off the person's list,
/// which every refusal here ends on: the harness's away tool, by the
/// landing's ref.
const WITHDRAW: &str =
    "a session withdraws a landing of its own with the away tool's `withdraw: \"landing:<ref>\"`";

/// The most of a landing's key the journal's line says, as long as the
/// daemon makes one; the most a refusal says, its session and its ref,
/// since the asker sent it; and the most of why an asker couldn't be
/// told. So no line grows with what was sent.
const KEY_MOST: usize = 76;
const KEY_REFUSED_MOST: usize = 56;
const WHY_MOST: usize = 70;

/// What a read is answered, by the connection it came on: how many of
/// its `keys` a landing served has, each of which the loop is `told`
/// he read at `now`, in milliseconds, with the keys no landing has
/// named beside the count as `unserved`. `shell` says whether the
/// launcher asked, as asker.rs proves it, and `landings` are those
/// served, by key. Refused, with nothing told the loop: an ask naming
/// no key; one from any other program, as `refused`; one whose asker
/// couldn't be told, as `unproved`, which may be his own and so is
/// handed to `journal` with why, to say in one line; and one none of
/// whose keys a landing has, as `no-landing`.
pub fn answer(
    said: &Value,
    shell: impl FnOnce() -> Result<(), String>,
    landings: &Landings,
    (told, now): (&mpsc::Sender<Heard>, i64),
    journal: impl FnOnce(String, &str),
) -> Value {
    let Some(keys) = said["keys"].as_array() else {
        return refused("not-an-ask", "a read names no `keys`");
    };
    let keys: Vec<&str> = keys.iter().filter_map(Value::as_str).collect();
    let Some(first) = keys.first() else {
        return refused("not-an-ask", "a read names no `keys`");
    };
    let more = keys.len() - 1;
    if let Err(why) = shell() {
        if why == asker::REFUSED {
            return refused(
                "refused",
                &format!(
                    "only the launcher says what the person read, and what asked isn't it, so \
                     nothing was marked read: {WITHDRAW}"
                ),
            );
        }
        journal(unproved(first, more, &why), &why);
        return refused(
            "unproved",
            &format!(
                "{}, so nothing was marked read: opening the landing again asks anew, and \
                 {WITHDRAW}",
                cut(&why, WHY_MOST)
            ),
        );
    }
    let served: Vec<&str> = keys.iter().filter_map(|key| landings.own(key)).collect();
    let unserved: Vec<&str> = keys
        .iter()
        .filter(|key| landings.own(key).is_none())
        .copied()
        .collect();
    if served.is_empty() {
        let others = match more {
            0 => String::new(),
            1 => ", nor the 1 more asked".to_owned(),
            more => format!(", nor any of the {more} more asked"),
        };
        return refused(
            "no-landing",
            &format!(
                "no landing served has the key {:?}{others}, so nothing was marked read; \
                 {WITHDRAW}",
                cut(first, KEY_REFUSED_MOST)
            ),
        );
    }
    let read = served.iter().map(|key| (*key).to_owned()).collect();
    let _ = told.send(Heard::Read(read, now));
    let mut answer = json!({"read": served.len()});
    if !unserved.is_empty() {
        answer["unserved"] = json!(unserved);
    }
    answer
}

fn refused(code: &str, message: &str) -> Value {
    json!({"error": {"code": code, "message": message}})
}

/// The first `most` characters of `said`.
fn cut(said: &str, most: usize) -> String {
    said.chars().take(most).collect()
}

/// What the journal says of a read refused because who asked couldn't
/// be told, and `why`, naming the `first` key it asked of and how many
/// `more`: it may be the person's own, which the launcher then shows
/// him didn't take, so the line is counted and should never be said.
pub fn unproved(first: &str, more: usize, why: &str) -> String {
    let others = match more {
        0 => String::new(),
        more => format!(" and {more} more"),
    };
    format!(
        "agents: a read of the person's refused, launcher not proved ({}): of the key \
         {:?}{others}",
        cut(why, WHY_MOST),
        cut(first, KEY_MOST)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A landing's key as the daemon makes one: its session, its ref and
    /// when it landed.
    const KEY: &str =
        "019b2f6e-7c1a-7d5e-9b1f-3a4c5d6e7f80 core.nix#12505 2026-12-17T01:58:11.204Z";

    fn held() -> Landings {
        let landings = Landings::default();
        let records = [
            json!({"key": format!("landed:agents:{KEY}"), "kind": "landed",
                "landed": {"key": KEY, "read": null}}),
            json!({"key": "landed:2026-12-15:s o#2 at", "kind": "landed",
                "landed": {"key": "s o#2 at", "read": 5}}),
            json!({"key": "row:agents:SKIFF", "kind": "row"}),
        ];
        landings.hold(records.into_iter());
        landings
    }

    /// The answer to a read of `keys` from an asker `shell` says so of,
    /// with what the loop was told he read and what the journal said.
    fn asked(keys: &Value, shell: Result<(), String>) -> (Value, Vec<Vec<String>>, Vec<String>) {
        let (told, heard) = mpsc::channel();
        let mut lines = Vec::new();
        let answer = answer(
            &json!({"ask": ASK, "keys": keys}),
            || shell,
            &held(),
            (&told, 9),
            |line, _| lines.push(line),
        );
        let read = heard
            .try_iter()
            .filter_map(|said| match said {
                Heard::Read(keys, 9) => Some(keys),
                _ => None,
            })
            .collect();
        (answer, read, lines)
    }

    #[test]
    fn the_launcher_is_answered_how_many_landings_its_keys_have() {
        let (answer, read, lines) = asked(
            &json!([KEY, "landed:2026-12-15:s o#2 at", "landed:agents:gone", 7]),
            Ok(()),
        );
        assert_eq!(
            answer,
            json!({"read": 2, "unserved": ["landed:agents:gone"]}),
            "the answer counts the keys a landing served has, by its own key or its \
             record's, and names the one no landing has"
        );
        assert_eq!(
            read,
            [[KEY.to_owned(), "s o#2 at".to_owned()]],
            "the loop is told he read those two, each by its landing's own key, once"
        );
        assert!(
            lines.is_empty(),
            "a read taken says nothing to the journal: {lines:?}"
        );
        let (whole, ..) = asked(&json!([KEY]), Ok(()));
        assert_eq!(
            whole,
            json!({"read": 1}),
            "with every key a landing's, none is named unserved"
        );
    }

    #[test]
    fn a_read_of_no_landing_served_is_refused_and_tells_the_loop_nothing() {
        let sent = json!([
            "landed:agents:s core.nix#12505",
            "landed:agents:s core.nix#12518",
            "landed:agents:s core.nix#12610"
        ]);
        let (answer, read, lines) = asked(&sent, Ok(()));
        assert_eq!(
            answer["error"]["code"], "no-landing",
            "three keys no landing has were answered {answer}, not refused"
        );
        assert_eq!(
            answer.get("read"),
            None,
            "a read of nothing was answered a count: {answer}"
        );
        assert!(
            read.is_empty() && lines.is_empty(),
            "a read of nothing told the loop {read:?} and the journal {lines:?}"
        );
        for keys in [json!([]), json!([7]), Value::Null] {
            let (unsaid, read, _) = asked(&keys, Ok(()));
            assert_eq!(
                (&unsaid["error"]["code"], read.len()),
                (&json!("not-an-ask"), 0),
                "a read whose `keys` are {keys} names no key, so it is no ask: {unsaid}"
            );
        }
    }

    #[test]
    fn a_refusal_counts_the_keys_it_names_none_of() {
        let said = |keys: &Value| {
            let (answer, ..) = asked(keys, Ok(()));
            answer["error"]["message"]
                .as_str()
                .and_then(|message| message.split_once(", so nothing"))
                .map(|(named, _)| named.to_owned())
        };
        assert_eq!(
            [
                said(&json!(["a"])),
                said(&json!(["a", "b"])),
                said(&json!(["a", "b", "c"])),
            ],
            [
                Some(r#"no landing served has the key "a""#.to_owned()),
                Some(r#"no landing served has the key "a", nor the 1 more asked"#.to_owned()),
                Some(
                    r#"no landing served has the key "a", nor any of the 2 more asked"#.to_owned()
                ),
            ],
            "the first key is named and the rest counted, with no count where there is \
             none"
        );
        let line = "agents: a read of the person's refused, launcher not proved (why): of the";
        assert_eq!(
            [unproved("a", 0, "why"), unproved("a", 2, "why")],
            [
                format!(r#"{line} key "a""#),
                format!(r#"{line} key "a" and 2 more"#)
            ],
            "the journal's line names the first key and counts the rest, with no count \
             where there is none"
        );
    }

    #[test]
    fn a_read_from_anything_but_the_launcher_marks_nothing() {
        let (answer, read, lines) = asked(&json!([KEY]), Err(asker::REFUSED.to_owned()));
        assert_eq!(
            answer["error"]["code"], "refused",
            "a read another program sent was answered {answer}"
        );
        assert!(
            read.is_empty(),
            "a read another program sent told the loop he read {read:?}"
        );
        assert!(
            lines.is_empty(),
            "a program that plainly isn't the launcher is refused with no journal line, which \
             any program could fill it with: {lines:?}"
        );
    }

    #[test]
    fn a_read_whose_asker_cant_be_told_is_refused_and_said_in_the_journal() {
        let why = "who asked can't be told: No such process (os error 3)";
        let (answer, read, lines) = asked(&json!([KEY, "another"]), Err(why.to_owned()));
        assert_eq!(
            (&answer["error"]["code"], read.len()),
            (&json!("unproved"), 0),
            "a read whose asker couldn't be told was answered {answer} and told the loop \
             {read:?}"
        );
        assert_eq!(
            lines,
            [format!(
                "agents: a read of the person's refused, launcher not proved ({why}): of the \
                 key {KEY:?} and 1 more"
            )],
            "the journal says one line, naming the landing and why, since the read may be \
             his own"
        );
    }

    #[test]
    fn only_a_daemon_a_check_started_takes_a_read_from_any_program() {
        let (here, _there) = UnixStream::pair().expect("a pair of sockets");
        let proved = (Reads::of(Landings::default(), false).shell)(&here);
        assert!(
            proved.is_err(),
            "a case's own process, which is no shell, was taken for the launcher"
        );
        assert_eq!(
            (Reads::of(Landings::default(), true).shell)(&here),
            Ok(()),
            "a daemon started {FROM_ANY} didn't take a read from a program that is no shell"
        );
    }

    /// The rows kept that a start can't read are a pain of the
    /// daemon's, said as it starts so the machine's count hears it
    /// (pained.rs); a file read whole says none.
    #[test]
    fn a_start_on_rows_kept_that_cant_be_read_says_so_as_a_pain() {
        let folder = std::env::temp_dir().join(format!("agents-read-pain-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("a folder for the case");
        let kept = folder.join("reopen.json");
        let asks = kept.with_file_name(FILE);
        let started = |written: &str| {
            std::fs::write(&asks, written).expect("the file of the asks kept");
            let _ = pained::said();
            let _ = Reads::with_keeps(&kept, Landings::default(), false);
            pained::said()
        };
        let cut = started("{\"v\": 1, \"asks\": [");
        let whole = started("{\"v\": 1, \"asks\": []}");
        let _ = std::fs::remove_dir_all(&folder);
        let opens = format!(
            "agents: can't read the asks kept, {}, so none stands: ",
            asks.display()
        );
        assert!(
            cut.len() == 1 && cut[0].0.starts_with(&opens) && cut[0].1 == pained::Pain::Unread,
            "a start on a file of the asks kept cut short said no pain of it: {cut:?}"
        );
        assert_eq!(whole, [], "a start on a file read whole said a pain");
    }

    #[test]
    fn every_refusal_is_short_and_ends_on_what_a_session_can_do() {
        let why = "who asked can't be told: ".to_owned() + &"y".repeat(400);
        let long = "k".repeat(400);
        for (keys, shell) in [
            (json!([KEY]), Err(asker::REFUSED.to_owned())),
            (json!([KEY]), Err(why.clone())),
            (json!([long, "more", "and", "more"]), Ok(())),
        ] {
            let (answer, ..) = asked(&keys, shell);
            let message = answer["error"]["message"].as_str().unwrap_or("");
            assert!(
                message.ends_with("with the away tool's `withdraw: \"landing:<ref>\"`"),
                "a refusal doesn't end on the call a session can make: {message:?}"
            );
            assert!(
                message.chars().count() < 240,
                "a refusal grew with what it was sent, to {} characters: {message:?}",
                message.chars().count()
            );
        }
        let line = unproved(&long, 999, &why);
        assert!(
            line.chars().count() < 240,
            "the journal's line grew with the key it was sent, to {} characters",
            line.chars().count()
        );
    }
}

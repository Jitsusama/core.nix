//! A stop kept, or dropped, by a machine's own node rather than by a run
//! there: the road a stop takes to a machine whose agents can read the
//! stops folder and can't write it.
//!
//! A machine made for agents keeps that folder from the account they run
//! as, since an agent that could write it could take its own stop away.
//! A run there is an agent's, so the script that writes a stop on one of
//! Joel's machines never starts on such a one. Its node holds the folder
//! instead, and takes a keep or a drop of one record as the person's ask
//! alone: it makes the file's name and bytes itself, writes the record
//! whole and renames it into place, and answers that it did only then.
//!
//! Each machine is asked the act first, and the run only where the
//! answer says the act isn't for it: the machine keeps no such folder,
//! or its node, or the mycelium here, is from before the act. A machine
//! whose node keeps the folder says so by taking the act, so nothing
//! here names which machines are which. One that the act never reached,
//! or that refused it, or that didn't say it was done, is not run on:
//! it failed, and is tried again as after any failure
//! (src/pause/carry.rs). mycelium says which by how its client ends,
//! and a word it prints first where the act was done.
//! The machines are asked a lot at a time, the runs a lot needs following
//! its acts, so a machine that takes a run waits for its own lot's acts
//! alone, never for every lot's.
//!
//! The copy a node is handed holds only what a machine's guard reads of
//! a stop, since the node refuses any field it doesn't know, and its
//! words cut short, since a node bounds what it writes and the words
//! are the whole message as it was said. The copy's id is the name the
//! stop is kept under here, which the node names its file by: two
//! records of one message, kept apart here by name, stay apart there.
//! What this machine notes the other holds is the record whole, so a
//! copy is sent again whenever the record here changes at all. The node
//! names where the copy came from itself, from the link that asked.
//!
//! A node counts every record in its folder against a bound, so a stop
//! resumed is dropped there rather than kept as resumed: a guard reads
//! a record gone as it reads one resumed. A stop pressed again over its
//! resume is kept again, as any change to a record is.

use std::path::Path;

use serde_json::{Map, Value, json};

use super::super::reach::{self, Reached};
use super::super::{AT_ONCE, Runs, unstarted};
use super::kept::stands;
use super::{Failed, Here, script, taken_away};

/// mycelium's word for the acts on a machine's stops, said before `keep`
/// or `drop`.
const ACT: &str = "stops";

/// How mycelium's client ends where no link reaches the machine, or the
/// link dropped before the act was answered: nothing is known of it.
const UNREACHED: i32 = 69;

/// How mycelium's client ends where the act isn't for the machine, so
/// the run is: its node was told no stops folder; its node, or this
/// machine's, is from before the act; and the client here is, which
/// ends so on words it can't read as a command.
const UNKEPT: [i32; 3] = [78, 76, 64];

/// What mycelium's client prints first once a node has kept a copy.
const KEPT: &str = "kept";

/// What it prints first once a node has dropped one, or held none.
const DROPPED: &str = "dropped";

/// How what a failed run said ends, before the status its program ended
/// with (src/pause/system.rs).
const ENDED: &str = "(exit status: ";

/// The fields of a record a machine's copy holds: what the guard there
/// reads of a stop, and nothing pineapple keeps for itself.
const COPIED: [&str; 7] = [
    "id", "shadow", "said_by", "where", "words", "reaches", "resumed",
];

/// The most characters of a stop's words a copy holds: enough to say
/// which stop it is, where the words as said may run to a whole message.
pub(super) const WORDS_MOST: usize = 2_000;

/// What a copy's words end with where they were cut.
pub(super) const CUT: &str = " ...";

/// What a machine is asked of the stop kept here under a name.
#[derive(Clone, Copy)]
pub(super) enum Act<'a> {
    /// To keep this record, as it stands here.
    Keep(&'a Value),
    /// To drop the copy it was given.
    Drop,
}

/// How a node answered the act.
enum Answer {
    /// It kept or dropped the copy.
    Done,
    /// The act isn't for this machine, so the run is asked of it.
    Unkept,
    /// It didn't, or didn't say.
    Failed(Failed),
}

/// The copy of `record`, kept here under `name`, that a node is handed:
/// only the fields a guard reads, its id `name`, and its words no longer
/// than 2,000 characters, ending in ` ...` where they were cut.
#[must_use]
pub fn copy(name: &str, record: &Value) -> Value {
    let mut copy = Map::new();
    for field in COPIED {
        if let Some(value) = record.get(field) {
            copy.insert(field.to_owned(), value.clone());
        }
    }
    copy.insert("id".to_owned(), json!(name));
    let words = record.get("words").and_then(Value::as_str);
    if let Some(words) = words.filter(|words| words.chars().count() > WORDS_MOST) {
        let start: String = words.chars().take(WORDS_MOST).collect();
        copy.insert("words".to_owned(), json!(format!("{start}{CUT}")));
    }
    Value::Object(copy)
}

/// What `mycelium` is asked for `act` on the stop `name` at `target`, and
/// the word it prints first once that is done: a keep of the copy while
/// the record stands, and a drop of it otherwise.
fn asked(act: Act<'_>, name: &str, target: &Reached) -> (Vec<String>, &'static str) {
    let kept = match act {
        Act::Keep(record) if stands(record) => Some(copy(name, record).to_string()),
        Act::Keep(_) | Act::Drop => None,
    };
    let (verb, done) = if kept.is_some() {
        ("keep", KEPT)
    } else {
        ("drop", DROPPED)
    };
    let mut args = reach::asked(&[ACT, verb], target.realm.as_deref());
    args.push(target.machine.clone());
    args.push(kept.unwrap_or_else(|| name.to_owned()));
    (args, done)
}

/// How mycelium's `answer` to the act reads, `done` being the word it
/// prints first once the act is done and `unstarted` how a run that
/// couldn't start here begins. Only an answer that opens with `done` is
/// the act done, since a copy taken as kept when it wasn't leaves agents
/// running through a stop untold; a failure is read by how the client
/// ended, and one that ended any way unnamed here failed.
fn read(answer: Result<String, String>, done: &str, unstarted: &str) -> Answer {
    let why = match answer {
        Ok(text) if text.split_whitespace().next() == Some(done) => return Answer::Done,
        Ok(text) if text.trim().is_empty() => {
            return Answer::Failed(Failed {
                why: "mycelium answered nothing".to_owned(),
                never_ran: false,
                unsent: false,
            });
        }
        Ok(text) => {
            return Answer::Failed(Failed {
                why: format!(
                    "mycelium didn't answer `{done}`: {}",
                    reach::start_of(&text)
                ),
                never_ran: false,
                unsent: false,
            });
        }
        Err(why) => why,
    };
    let ended = ended(&why);
    if ended.is_some_and(|status| UNKEPT.contains(&status)) {
        return Answer::Unkept;
    }
    Answer::Failed(Failed {
        unsent: why.starts_with(unstarted),
        never_ran: ended == Some(UNREACHED),
        why: reach::without_begun(&why),
    })
}

/// The status the program whose run failed saying `why` ended with, or
/// nothing where it didn't end by itself, as one killed at its limit.
fn ended(why: &str) -> Option<i32> {
    let (_, status) = why.rsplit_once(ENDED)?;
    status.strip_suffix(')')?.parse().ok()
}

/// Asks each machine `at` names for `act` on the stop `name`, [`AT_ONCE`]
/// at a time, and of each machine the act isn't for, the run that does
/// the same there; answers each in the order named.
pub(super) fn give(
    here: Here<'_>,
    runs: &mut dyn Runs,
    at: &[Reached],
    name: &str,
    act: Act<'_>,
) -> Vec<Result<(), Failed>> {
    let Some(mycelium) = &here.plan.mycelium else {
        let unnamed = "this machine names no mycelium to reach it";
        let failed = || Failed {
            why: unnamed.to_owned(),
            never_ran: false,
            unsent: true,
        };
        return at.iter().map(|_| Err(failed())).collect();
    };
    let script = match act {
        Act::Keep(record) => script(name, record, here.host),
        Act::Drop => taken_away(name),
    };
    let unstarted = unstarted(mycelium);
    let mut answers = Vec::new();
    for lot in at.chunks(AT_ONCE) {
        let (acts, done): (Vec<Vec<String>>, Vec<&str>) =
            lot.iter().map(|one| asked(act, name, one)).unzip();
        let read: Vec<Answer> = all(runs, mycelium, &acts)
            .into_iter()
            .zip(done)
            .map(|(answer, done)| read(answer, done, &unstarted))
            .collect();
        let unkept: Vec<Vec<String>> = lot
            .iter()
            .zip(&read)
            .filter(|(_, answer)| matches!(answer, Answer::Unkept))
            .map(|(one, _)| reach::run_there(&one.machine, one.realm.as_deref(), script.clone()))
            .collect();
        let mut ran = all(runs, mycelium, &unkept).into_iter();
        answers.extend(read.into_iter().map(|answer| {
            match answer {
                Answer::Done => Ok(()),
                Answer::Failed(failed) => Err(failed),
                Answer::Unkept => ran
                    .next()
                    .unwrap_or_else(|| Err("nothing ran".to_owned()))
                    .map(|_| ())
                    .map_err(|why| Failed {
                        unsent: why.starts_with(&unstarted),
                        why: reach::without_begun(&why),
                        never_ran: reach::didnt_run(&why),
                    }),
            }
        }));
    }
    answers
}

/// Runs `mycelium` with each of `asked` together, or nothing where none
/// is asked.
fn all(runs: &mut dyn Runs, mycelium: &Path, asked: &[Vec<String>]) -> Vec<Result<String, String>> {
    if asked.is_empty() {
        return Vec::new();
    }
    let each: Vec<(&Path, &[String])> = asked
        .iter()
        .map(|args| (mycelium, args.as_slice()))
        .collect();
    runs.run_all(&each)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{Answer, CUT, DROPPED, KEPT, WORDS_MOST, copy, read};

    /// How `answer` to an act that prints `done` reads: which way, and
    /// for a failure whether it never ran, whether nothing was sent, and
    /// why.
    fn reads(answer: Result<&str, &str>, done: &str) -> (&'static str, bool, bool, String) {
        let answer = answer.map(str::to_owned).map_err(str::to_owned);
        match read(answer, done, "mycelium can't run: ") {
            Answer::Done => ("done", false, false, String::new()),
            Answer::Unkept => ("unkept", false, false, String::new()),
            Answer::Failed(failed) => ("failed", failed.never_ran, failed.unsent, failed.why),
        }
    }

    #[test]
    fn only_the_word_for_the_act_asked_reads_as_done() {
        let done = ("done", false, false, String::new());
        assert_eq!(reads(Ok("kept\n"), KEPT), done, "a keep kept");
        assert_eq!(
            reads(Ok("dropped slack-C1-1.0\n"), DROPPED),
            done,
            "a drop dropped, whatever follows the word"
        );
        for (said, why) in [
            ("dropped\n", "mycelium didn't answer `kept`: dropped"),
            ("keptish\n", "mycelium didn't answer `kept`: keptish"),
            ("not kept\n", "mycelium didn't answer `kept`: not kept"),
            (" \n", "mycelium answered nothing"),
        ] {
            assert_eq!(
                reads(Ok(said), KEPT),
                ("failed", false, false, why.to_owned()),
                "{said:?} doesn't say the copy is kept, so the stop is given again"
            );
        }
    }

    #[test]
    fn how_the_client_ended_says_whether_the_run_is_asked_or_the_act_failed() {
        for status in [78, 76, 64] {
            let said =
                format!("mycelium: of (exit status: 65), not for it (exit status: {status})");
            assert_eq!(
                reads(Err(&said), KEPT).0,
                "unkept",
                "ending {status}, the act isn't for the machine"
            );
        }
        let unreached = "mycelium: unreached: no link reaches room now (exit status: 69)";
        assert_eq!(
            reads(Err(unreached), KEPT),
            ("failed", true, false, unreached.to_owned()),
            "one the act never reached never ran it, as a run that never ran"
        );
        for said in [
            "mycelium: refused: its folder holds 256 stops (exit status: 65)",
            "mycelium: No such file or directory (os error 2) (exit status: 1)",
            "mycelium: said (exit status: 78) of another (exit status: 65)",
            "mycelium: cut off (exit status: 78) (signal: 9 (SIGKILL))",
            "mycelium: (exit status: 78 )",
        ] {
            assert_eq!(
                reads(Err(said), KEPT),
                ("failed", false, false, said.to_owned()),
                "any other end is a failure that may have reached it, and no run is asked"
            );
        }
        let unsent = "mycelium can't run: Argument list too long (os error 7)";
        assert_eq!(
            reads(Err(unsent), KEPT),
            ("failed", false, true, unsent.to_owned()),
            "an act that couldn't start here sent nothing"
        );
    }

    #[test]
    fn a_copy_holds_what_a_guard_reads_under_the_name_kept_here_with_its_words_cut() {
        let long = "\u{e9}".repeat(WORDS_MOST + 1);
        let record = json!({
            "id": "slack:C1:1.0", "shadow": false, "said_by": "U1", "where": "there",
            "words": long, "said_at": "1.0", "heard_at": 2, "by_joel": false,
            "reaches": ["everything"], "fell_back": false, "resumed": null,
            "widened": {"at": 1, "by": "joel"}, "stopped_by": null,
        });

        let copied = copy("slack-C1-1.0", &record);

        let cut = format!("{}{CUT}", "\u{e9}".repeat(WORDS_MOST));
        assert_eq!(
            copied,
            json!({
                "id": "slack-C1-1.0", "shadow": false, "said_by": "U1", "where": "there",
                "words": cut, "reaches": ["everything"], "resumed": null,
            }),
            "only what a guard reads, the id the file's name, the words cut by characters"
        );
        let mut whole = record.clone();
        whole["words"] = json!("\u{e9}".repeat(WORDS_MOST));
        assert_eq!(
            copy("n", &whole)["words"],
            whole["words"],
            "words no longer than the most are kept whole"
        );
        assert_eq!(
            copy("n", &json!({"shadow": false})),
            json!({"id": "n", "shadow": false}),
            "a field the record lacks is left out"
        );
    }
}

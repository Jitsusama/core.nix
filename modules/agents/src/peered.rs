//! The daemon's own asks that are answered by the connection each came
//! on (daemon-serve's `peered`), so what only the shell may ask is told
//! apart from what any program of the account sends the socket, and a
//! press of a row's the shell says a key of the person's made is said
//! to the node as the launcher's.

use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, mpsc};

use daemon_serve::serve::Shared;
use serde_json::{Value, json};

use crate::acts;
use crate::asker;
use crate::clock;
use crate::named;
use crate::offers;
use crate::places;
use crate::said::Said;
use crate::sources::Heard;
use crate::sprout;
use crate::starts::{self, Keeping, Starts};
use crate::starts_stopped;

/// What answers the daemon's own asks that no connection is asked of:
/// the ask, and the surface a press of a row's is said to the node as
/// made on ([`pressed_on`]), none where none is or the ask is no press.
pub type Answers = Arc<dyn Fn(&Value, Option<&'static str>) -> Option<Value> + Send + Sync>;

/// What says whether a connection is the shell's, and why it isn't.
pub type Shell = fn(&UnixStream) -> Result<(), String>;

/// What a press of a row's is answered by, and what says whether the
/// connection it came on is the shell's.
pub struct Presses {
    /// What answers the press, told the surface it was made on.
    pub answers: Answers,
    /// Whether a connection is the shell's: asker.rs's `the_shell`, and
    /// a stand-in's word in a case, which is no shell.
    pub shell: Shell,
}

impl Presses {
    /// Presses `answers` answers, proved the shell's as the daemon
    /// proves every ask of the shell's (asker.rs).
    pub fn by_the_shell(answers: Answers) -> Self {
        Self {
            answers,
            shell: asker::the_shell,
        }
    }
}

/// The asks answered by the connection each came on: what only the
/// shell may ask, and each press of a row's (acts.rs's `PRESSED`).
pub const PEERED: [&str; 15] = [
    sprout::ASK,
    places::ASK,
    offers::ASK,
    starts::TOLD,
    starts::KEPT,
    starts_stopped::ASK,
    "pause",
    "resume",
    "stop",
    "close",
    "wake",
    "park",
    "talk",
    "answer",
    "withdraw-review",
];

/// The surface a press is said to the node as made on: the launcher's
/// where the ask `said` says a key of the person's made it there
/// (`keyed`, true) and `shell`, what asker.rs makes of its connection,
/// takes it for the shell's; none otherwise. Both, since the shell
/// sends what no key of his made too, as an act a walk from outside
/// asked it for and a terminal's `launcher do`, whose talk bears words
/// a program chose: only the shell knows which, and only its own word
/// of it is taken. Who sent it is asked only of an ask that says
/// `keyed`. None refuses nothing: the press is steered as one that
/// names no surface, as every press was; one that says `keyed` and
/// isn't shown to be the shell's is said to `journal` in one line, by
/// its ask as acts.rs lists it, a press where it lists none, and why:
/// that it didn't come from the shell, or what kept its sender from
/// being told, with no word of its sender's.
pub fn pressed_on(
    said: &Value,
    shell: impl FnOnce() -> Result<(), String>,
    journal: impl FnOnce(String),
) -> Option<&'static str> {
    if said["keyed"] != Value::Bool(true) {
        return None;
    }
    match shell() {
        Ok(()) => Some(asker::LAUNCHER),
        Err(why) => {
            let ask = acts::PRESSED
                .iter()
                .find(|press| said["ask"] == **press)
                .map_or("press", |press| *press);
            // The shell's proof says a sprout's refusal of what isn't the
            // shell, which is untrue of a press: nothing asked to start.
            let why = if why == asker::REFUSED {
                "it didn't come from the shell's main process".to_owned()
            } else {
                why
            };
            journal(format!(
                "agents: a {ask} whose sender said a key of the person's made it is steered \
                 naming no surface, since {why}"
            ));
            None
        }
    }
}

/// How long after one journal line of a keyed press from no shell the
/// same line is said again: any program of the account can send such
/// presses as fast as it likes, and a line for each would crowd the
/// daemon's others out of the journal.
const UNMARKED_EVERY_MS: u128 = 60_000;

/// How many such lines are paced apart, the ones said last: an ask's
/// word and the few reasons a sender can't be told for make no more.
const PACED_MOST: usize = 16;

/// One such line the journal was told: when, and how many more of it
/// went unsaid since.
struct Told {
    line: String,
    at: u128,
    unsaid: u64,
}

/// The lines the journal was last told of keyed presses from no shell,
/// each paced by itself, so a line a stranger can cause at will never
/// holds back the one that says the person's own press went unmarked.
#[derive(Default)]
pub struct Pace {
    told: Vec<Told>,
}

impl Pace {
    /// `line` as the journal is told it at `now_ms`, with how many of
    /// it went unsaid since it was last said; or none, counted, where
    /// it was said less than [`UNMARKED_EVERY_MS`] ago. A clock set
    /// back says it at once. Past [`PACED_MOST`] lines the one said
    /// longest ago is forgotten, its count with it.
    pub fn said(&mut self, line: String, now_ms: u128) -> Option<String> {
        if let Some(told) = self.told.iter_mut().find(|told| told.line == line) {
            if now_ms >= told.at && now_ms - told.at < UNMARKED_EVERY_MS {
                told.unsaid += 1;
                return None;
            }
            let unsaid = std::mem::take(&mut told.unsaid);
            told.at = now_ms;
            return Some(if unsaid == 0 {
                line
            } else {
                format!("{line}; {unsaid} more of it went unsaid since it was last said")
            });
        }
        if self.told.len() >= PACED_MOST {
            let oldest = (0..self.told.len()).min_by_key(|&at| self.told[at].at);
            if let Some(oldest) = oldest {
                self.told.swap_remove(oldest);
            }
        }
        self.told.push(Told {
            line: line.clone(),
            at: now_ms,
            unsaid: 0,
        });
        Some(line)
    }
}

/// Start New Work, asked of `node` for the shell or a portal, and where
/// it can begin, whether the cloud can take it and Let Them Start, asked
/// only for the shell, each told apart by the connection it came on,
/// so no agent lifts the stop Joel put on their starts or reads his
/// places; what the node says of the starts once they're let start is
/// `stood` at once, rather than at the next poll. Feedback, a sprout,
/// the places and letting them start wait on the node, so none holds up
/// an ask after it. Each start the shell names by a
/// token is kept on disk before the node is asked, its end before the
/// shell hears it, and its told before that's answered, until the shell
/// says it told Joel its end (starts.rs), so neither a restart of the
/// shell nor one of this daemon ends it untold or tells it twice. The
/// loop is told each change, to serve the starts' records anew. A press
/// of a row's is answered by `presses` whoever asked, as it was, and
/// said to the node as the launcher's only where the shell sent it and
/// says a key of his made it ([`pressed_on`]).
pub fn sprouts_for_the_shell(
    shared: &Shared,
    node: Option<PathBuf>,
    keeping: Keeping,
    told: mpsc::Sender<Heard>,
    (stood, words): (Arc<starts_stopped::Told>, Said),
    presses: Presses,
) {
    let pace = Mutex::new(Pace::default());
    shared.peered(
        &PEERED,
        Box::new(move |said, stream| {
            if acts::PRESSED.contains(&said["ask"].as_str().unwrap_or("")) {
                let surface = pressed_on(
                    said,
                    || (presses.shell)(stream),
                    |line| {
                        // A pace nothing can read says every line.
                        let paced = match pace.lock() {
                            Ok(mut pace) => pace.said(line, clock::now_ms()),
                            Err(_) => Some(line),
                        };
                        if let Some(line) = paced {
                            eprintln!("{line}");
                        }
                    },
                );
                return (presses.answers)(said, surface);
            }
            if said["ask"] == places::ASK {
                return Some(places::answer(|| asker::the_shell(stream), node.as_deref()));
            }
            if said["ask"] == offers::ASK {
                return Some(offers::answer(|| asker::the_shell(stream), node.as_deref()));
            }
            if said["ask"] == starts_stopped::ASK {
                let (answer, now) =
                    starts_stopped::answer(asker::the_shell(stream), node.as_deref(), &words);
                if let Some(now) = now {
                    stood.tell(now);
                }
                return Some(answer);
            }
            // Whether the change reached the disk: a start or its end is
            // answered either way, the shell being told as it would be with
            // no file, but a told isn't taken, so the shell sends it again
            // rather than a restart serving it a second time.
            let keep = |change: &dyn Fn(&mut Starts)| {
                let kept = keeping.change(change);
                if let Err(why) = &kept {
                    eprintln!("agents: can't keep {}: {why}", starts::FILE);
                }
                let _ = told.send(Heard::StartsMoved);
                kept
            };
            if said["ask"] == starts::KEPT {
                return Some(json!({"kept": keeping.kept(&starts::told_of(said))}));
            }
            let asker = asker::the_shell(stream);
            if said["ask"] == starts::TOLD {
                return Some(match asker {
                    Ok(()) => {
                        let tokens = starts::told_of(said);
                        match keep(&|kept: &mut Starts| kept.told(&tokens)) {
                            Ok(()) => json!({"told": tokens.len()}),
                            Err(why) => json!({"error": {"code": "unkept",
                                "message": format!("can't keep {}: {why}", starts::FILE)}}),
                        }
                    }
                    Err(why) => json!({"error": {"code": "untold", "message": why}}),
                });
            }
            // Only the shell's are kept, so no other program fills the file.
            let token = asker.as_ref().ok().and_then(|()| starts::token_of(said));
            if let Some(token) = &token {
                let at = clock::now_ms();
                let _ = keep(&|kept: &mut Starts| kept.begun(token, at));
            }
            let answer = sprout::answer(said, asker::surface(asker, stream), node.as_deref());
            if let Some(token) = &token {
                let _ = keep(&|kept: &mut Starts| kept.ended(token, &answer));
            }
            Some(answer)
        }),
    );
    // Told asks the shell's systemd who the shell is, as a sprout does.
    // An answer waits on the node up to acts.rs's PATIENCE, so queued
    // behind the shell's other acts it could come back after the Talk lets
    // a second go (TalkAnswers.js's SENT_STANDS_MS). A search of the
    // mycelium's places waits on the loop (asks.rs), and would hold the
    // next letter's search and a star behind it.
    shared.slow(&[
        "answer",
        "feedback",
        "search",
        named::ASK,
        sprout::ASK,
        places::ASK,
        offers::ASK,
        starts::TOLD,
        starts_stopped::ASK,
    ]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_press_is_answered_by_the_connection_it_came_on() {
        for press in acts::PRESSED {
            assert!(
                PEERED.contains(&press),
                "{press} is a press, so who made it is asked of its connection"
            );
        }
    }

    #[test]
    fn only_a_press_the_shell_made_is_said_as_the_launchers() {
        let keyed = json!({"ask": "talk", "keyed": true});
        assert_eq!(
            pressed_on(&keyed, || Ok(()), |_| ()),
            Some("launcher"),
            "the shell's own press, made by a key of his, is the launcher's"
        );
        assert_eq!(
            pressed_on(&keyed, || Err(asker::UNPROVED.to_owned()), |_| ()),
            None,
            "one nothing proved the shell's names no surface, and is refused nothing"
        );
    }

    #[test]
    fn a_keyed_press_from_no_shell_is_said_in_the_journal_by_its_ask() {
        let keyed = json!({"ask": "talk", "keyed": true, "text": "words the sender chose"});
        let mut lines = Vec::new();
        let surface = pressed_on(
            &keyed,
            || Err(asker::REFUSED.to_owned()),
            |line| lines.push(line),
        );
        assert_eq!(surface, None, "it names no surface all the same");
        let untold = "who asked can't be told: no bus";
        let _ = pressed_on(&keyed, || Err(untold.to_owned()), |line| lines.push(line));
        let forged = json!({"ask": "talk\nagents: a line of the sender's", "keyed": true});
        let _ = pressed_on(
            &forged,
            || Err(asker::REFUSED.to_owned()),
            |line| lines.push(line),
        );
        let steered = "whose sender said a key of the person's made it is steered naming no \
                       surface, since";
        let unsent = "it didn't come from the shell's main process";
        assert_eq!(
            lines,
            [
                format!("agents: a talk {steered} {unsent}"),
                format!("agents: a talk {steered} {untold}"),
                format!("agents: a press {steered} {unsent}"),
            ],
            "each line names an ask acts.rs lists, or a press, and why, in no word of the sender's"
        );
        let mut quiet = Vec::new();
        let _ = pressed_on(&keyed, || Ok(()), |line| quiet.push(line));
        let _ = pressed_on(
            &json!({"ask": "talk"}),
            || Err(asker::UNPROVED.to_owned()),
            |line| quiet.push(line),
        );
        assert!(
            quiet.is_empty(),
            "the shell's own press, and one no key made, say nothing: {quiet:?}"
        );
    }

    #[test]
    fn the_journal_is_told_a_line_once_a_minute_with_how_many_of_it_went_unsaid() {
        let mut pace = Pace::default();
        let told = |pace: &mut Pace, at: u128| pace.said("a line".to_owned(), at);
        assert_eq!(told(&mut pace, 5).as_deref(), Some("a line"), "the first");
        assert_eq!(told(&mut pace, 6), None, "one a moment later");
        assert_eq!(
            pace.said("another".to_owned(), 7).as_deref(),
            Some("another"),
            "a line unlike it is held back by none of that"
        );
        assert_eq!(
            told(&mut pace, 60_004),
            None,
            "one just short of a minute on"
        );
        assert_eq!(
            told(&mut pace, 60_005).as_deref(),
            Some("a line; 2 more of it went unsaid since it was last said"),
            "the next a minute on says how many went unsaid"
        );
        assert_eq!(
            told(&mut pace, 60_006),
            None,
            "and the minute runs from that one"
        );
        assert_eq!(
            told(&mut pace, 7).as_deref(),
            Some("a line; 1 more of it went unsaid since it was last said"),
            "a clock set back says it at once"
        );
    }

    #[test]
    fn only_the_lines_said_last_are_paced() {
        let mut pace = Pace::default();
        for at in 0..=PACED_MOST {
            let line = format!("line {at}");
            let now = u128::try_from(at).expect("a small count");
            assert_eq!(pace.said(line.clone(), now), Some(line), "each is new");
        }
        assert_eq!(
            pace.said("line 0".to_owned(), 20).as_deref(),
            Some("line 0"),
            "the one said longest ago was forgotten, so it is said again"
        );
        assert_eq!(
            pace.said("line 2".to_owned(), 21),
            None,
            "and one still held is paced"
        );
    }

    #[test]
    fn an_ask_the_shell_sends_for_a_walk_is_no_press_of_his() {
        for unkeyed in [json!(null), json!(false), json!("true"), json!(1)] {
            let mut said = json!({"ask": "talk"});
            if !unkeyed.is_null() {
                said["keyed"] = unkeyed.clone();
            }
            assert_eq!(
                pressed_on(&said, || Ok(()), |_| ()),
                None,
                "the shell's ask with keyed as {unkeyed} names no surface: a walk made it"
            );
        }
        let mut asked = false;
        let _ = pressed_on(
            &json!({"ask": "talk"}),
            || {
                asked = true;
                Ok(())
            },
            |_| (),
        );
        assert!(
            !asked,
            "who sent an ask no key made isn't asked of the kernel"
        );
    }
}

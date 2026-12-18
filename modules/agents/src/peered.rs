//! The daemon's own asks that are answered by the connection each came
//! on (daemon-serve's `peered`), so what only the shell may ask is told
//! apart from what any program of the account sends the socket, and a
//! press of a row's the shell says a key of the person's made is said
//! to the node as the launcher's, and words the sites' server sends as
//! a page's (`by_page.rs`).

use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, mpsc};

use daemon_serve::serve::Shared;
use serde_json::{Value, json};

use crate::acts;
use crate::asker;
use crate::by_page;
use crate::clock;
use crate::named;
use crate::offers;
use crate::places;
use crate::read::{self, Reads};
use crate::said::Said;
use crate::sources::Heard;
use crate::sprout;
use crate::starts::{self, Keeping, Starts};
use crate::starts_stopped;
use crate::void;
use crate::wants::kept::ungiven;
use crate::wants::{Wants, rehearsed};

/// What answers the daemon's own asks that no connection is asked of:
/// the ask, and the surface a press of a row's is said to the node as
/// made on ([`pressed_on`]), none where none is or the ask is no press.
pub type Answers = Arc<dyn Fn(&Value, Option<&'static str>) -> Option<Value> + Send + Sync>;

/// What says whether a connection is one program's, the shell's or the
/// sites' server's, and why it isn't.
pub type Proof = fn(&UnixStream) -> Result<(), String>;

/// What a press of a row's is answered by, and what says whether the
/// connection it came on is the shell's, or the sites' server's.
pub struct Presses {
    /// What answers the press, told the surface it was made on.
    pub answers: Answers,
    /// Whether a connection is the shell's: asker.rs's `the_shell`, and
    /// a stand-in's word in a case, which is no shell.
    pub shell: Proof,
    /// Whether a connection is the sites' server's: asker.rs's
    /// `the_sites`, and a stand-in's word in a case.
    pub sites: Proof,
    /// Whether a connection is a portal's: asker/keyed.rs's `a_portal`.
    pub portal: Proof,
    /// What rehearsals ask, which only a hand shown to be none of
    /// those three answers, beside what he is asked (wants/rehearsed.rs).
    pub rehearsals: rehearsed::Asks,
}

impl Presses {
    /// Presses `answers` answers, proved the shell's, or the sites'
    /// server's, as the daemon proves every ask of the shell's
    /// (asker.rs).
    pub fn by_the_shell(answers: Answers) -> Self {
        Self {
            answers,
            shell: asker::the_shell,
            sites: asker::the_sites,
            portal: asker::keyed::a_portal,
            rehearsals: rehearsed::Asks::default(),
        }
    }

    /// These, a hand's answer found among the asks `rehearsals` holds
    /// and told from an answer to what `his` hold.
    #[must_use]
    pub fn rehearsing(self, rehearsals: Wants, his: Wants) -> Self {
        let rehearsals = rehearsed::Asks::of(rehearsals, his);
        Self { rehearsals, ..self }
    }
}

/// The asks answered by the connection each came on: what only the
/// shell may ask, each press of a row's (acts.rs's `PRESSED`), and
/// whether the screen is shared, held by who said it.
pub const PEERED: [&str; 19] = [
    read::ASK,
    ungiven::READ,
    sprout::ASK,
    void::ASK,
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
    SHARING,
];

/// The ask that says whether the screen is shared, which the shell sends
/// as the daemon answers it and as niri's casts change (Agents.qml's
/// `tellSharing`), so no amount is served to a cast.
pub const SHARING: &str = "sharing";

/// A process that said the screen is shared: told from another, and
/// known to run still.
pub trait Sharer {
    /// Whether it still runs.
    fn runs(&self) -> bool;
    /// Whether `other` is this same process.
    fn is(&self, other: &Self) -> bool;
}

/// Who holds the screen shared: each process that said so and has
/// neither taken it back nor ended, and one whose sender couldn't be
/// told, held as none.
#[derive(Debug)]
pub struct Sharing<S> {
    by: Vec<Option<S>>,
}

impl<S> Default for Sharing<S> {
    fn default() -> Self {
        Self { by: Vec::new() }
    }
}
impl<S: Sharer> Sharing<S> {
    /// Whether the screen is taken as shared once `who` has said it is,
    /// or isn't. Shared is held for whoever says it; that it isn't takes
    /// back only what `who` itself said, so no program unshares a screen
    /// the shell holds shared, and the shell's own word needs no proof,
    /// which the account's manager can't give in a switch. One that
    /// ended holds it no longer, as the next word is heard, and one
    /// whose sender couldn't be told is held until then alone. As many
    /// are held as processes say so and run: each costs its sender a
    /// process, as a connection does.
    pub fn said(&mut self, who: Option<S>, shared: bool) -> bool {
        self.by.retain(|one| one.as_ref().is_some_and(Sharer::runs));
        let held = |by: &[Option<S>], who: &S| by.iter().flatten().any(|one| one.is(who));
        match (&who, shared) {
            (Some(who), true) if held(&self.by, who) => {}
            (_, true) => self.by.push(who),
            (Some(who), false) => self
                .by
                .retain(|one| !one.as_ref().is_some_and(|one| one.is(who))),
            (None, false) => {}
        }
        !self.by.is_empty()
    }
}

/// Takes `who`'s word into the table and tells `tell` what the screen
/// is taken as after it, while the table is held, so two connections'
/// words are told in the order the table took them: told after, a
/// «not shared» taken first could be told last and unshare what the
/// shell holds. A table nothing can read holds the screen shared, and
/// is told so.
fn said_and_told<S: Sharer>(
    sharers: &Mutex<Sharing<S>>,
    who: Option<S>,
    shared: bool,
    tell: impl FnOnce(bool),
) -> bool {
    let Ok(mut sharers) = sharers.lock() else {
        tell(true);
        return true;
    };
    let sharing = sharers.said(who, shared);
    tell(sharing);
    sharing
}

impl Sharer for asker::Process {
    fn runs(&self) -> bool {
        self.runs()
    }

    fn is(&self, other: &Self) -> bool {
        self.is(other)
    }
}

/// Whether the ask `said` says the screen is shared: unless it says in
/// a boolean that it isn't, since the worst a wrong «shared» does is
/// withhold an amount.
#[must_use]
pub fn says_shared(said: &Value) -> bool {
    said["sharing"].as_bool() != Some(false)
}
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
/// isn't shown to be the shell's is handed to `journal`, to say in one
/// line ([`unmarked`]): its ask as acts.rs lists it, a press where it
/// lists none, and why, that it didn't come from the shell or what kept
/// its sender from being told, with no word of its sender's.
pub fn pressed_on(
    said: &Value,
    shell: impl FnOnce() -> Result<(), String>,
    journal: impl FnOnce(&'static str, &str),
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
                "it didn't come from the shell's main process"
            } else {
                why.as_str()
            };
            journal(ask, why);
            None
        }
    }
}

/// What the journal says of a keyed press `ask` steered naming no
/// surface, and `why`.
pub fn unmarked(ask: &str, why: &str) -> String {
    format!(
        "agents: a {ask} whose sender said a key of the person's made it is steered naming no \
         surface, since {why}"
    )
}

/// How long after one journal line of a keyed press from no shell the
/// next for the same reason is said: any program of the account can send
/// such presses as fast as it likes, and a line for each would crowd
/// the daemon's others out of the journal.
const UNMARKED_EVERY_MS: u128 = 60_000;

/// How many reasons are paced apart, the first heard: a sender can
/// cause few, and what kept one from being told has few more.
const PACED_MOST: usize = 16;

/// One reason the journal was told of: when, and how many more presses
/// went unsaid for it since.
struct Told {
    why: String,
    at: u128,
    unsaid: u64,
}

/// What the journal was last told of keyed presses from no shell, and
/// of words whose sender couldn't be told (`by_page.rs`), each reason
/// paced by itself, so the reason any program can cause at will
/// doesn't hold back the line that says the manager kept the person's
/// own press from being marked. Whatever is sent, no more than
/// [`PACED_MOST`] lines are said in [`UNMARKED_EVERY_MS`]: the reasons
/// past that many share the last one's pace and its count.
#[derive(Default)]
pub struct Pace {
    told: Vec<Told>,
}

impl Pace {
    /// The `line` of a press unmarked for `why`, as the journal is
    /// told it at `now_ms`, with how many more went unsaid for that
    /// reason since one was last said; or none, counted, where one was
    /// said less than [`UNMARKED_EVERY_MS`] ago. A clock set back says
    /// it at once.
    pub fn said(&mut self, line: String, why: &str, now_ms: u128) -> Option<String> {
        let Some(told) = self.paced_as(why) else {
            self.told.push(Told {
                why: why.to_owned(),
                at: now_ms,
                unsaid: 0,
            });
            return Some(line);
        };
        if now_ms >= told.at && now_ms - told.at < UNMARKED_EVERY_MS {
            told.unsaid += 1;
            return None;
        }
        let unsaid = std::mem::take(&mut told.unsaid);
        told.at = now_ms;
        Some(if unsaid == 0 {
            line
        } else {
            format!("{line}; {unsaid} more like it went unsaid since the last")
        })
    }

    /// What `why` is paced by: its own telling, the last one's where as
    /// many are held as are told apart, and none where it is new.
    fn paced_as(&mut self, why: &str) -> Option<&mut Told> {
        let own = self.told.iter().position(|told| told.why == why);
        let at = own.or((self.told.len() >= PACED_MOST).then_some(PACED_MOST - 1))?;
        self.told.get_mut(at)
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
/// loop is told each change, to serve the starts' records anew, a start's
/// answer and its kept end saying its machine as `called` (called.rs). A press
/// of a row's is answered by `presses` whoever asked, as it was, and
/// said to the node as the launcher's only where the shell sent it and
/// says a key of his made it ([`pressed_on`]), as a page's where the
/// sites' server sent it and it says words (`by_page.rs`), and as a
/// portal's where it is an answer a portal's key gave. Whether
/// the screen is shared is held as [`Sharing`] says, and the loop told.
/// A line said into the void is done by the program `line` names, asked
/// only for the shell (void.rs), on a thread of its own as a sprout is.
/// That he read a landing is taken only from a connection `reads`
/// says is the shell's (read.rs), and a read whose asker couldn't be
/// told is said in the journal at the pace a press unmarked is. That
/// he cleared an answer of his that reached nobody is held to the
/// same (wants/kept/ungiven.rs).
pub fn sprouts_for_the_shell(
    shared: &Shared,
    node: Option<PathBuf>,
    keeping: Keeping,
    (told, reads, called): (mpsc::Sender<Heard>, Reads, crate::called::Held),
    (stood, words): (Arc<starts_stopped::Told>, Said),
    presses: Presses,
    line: Option<Vec<String>>,
) {
    let pace = Mutex::new(Pace::default());
    let sharers = Mutex::new(Sharing::<asker::Process>::default());
    shared.peered(
        &PEERED,
        Box::new(move |said, stream| {
            let journal = |line: String, why: &str| {
                // A pace nothing can read says every line.
                let paced = match pace.lock() {
                    Ok(mut pace) => pace.said(line, why, clock::now_ms()),
                    Err(_) => Some(line),
                };
                if let Some(line) = paced {
                    eprintln!("{line}");
                }
            };
            if [read::ASK, ungiven::READ].contains(&said["ask"].as_str().unwrap_or("")) {
                return Some(reads.answer(said, stream, &told, journal));
            }
            if acts::PRESSED.contains(&said["ask"].as_str().unwrap_or("")) {
                // What a rehearsal asks is a hand's to answer, never his.
                let hand = rehearsed::answer(&presses, said, stream, (node.as_deref(), &told));
                return hand.or_else(|| {
                    // A page's words first, whatever they say of a key:
                    // the sites' server is never the shell.
                    let paged = by_page::on(said, || (presses.sites)(stream), journal);
                    // Then an answer a portal's key gave, the one press of
                    // a portal's that names its surface (asker/keyed.rs).
                    let ported =
                        || asker::keyed::by_a_portal(said, || (presses.portal)(stream), journal);
                    let surface = paged.or_else(ported).or_else(|| {
                        pressed_on(
                            said,
                            || (presses.shell)(stream),
                            |ask, why| journal(unmarked(ask, why), why),
                        )
                    });
                    let answer = (presses.answers)(said, surface);
                    answer.map(|answer| by_page::answered(answer, surface))
                });
            }
            if said["ask"] == SHARING {
                let who = asker::Process::of(stream).ok();
                let sharing = said_and_told(&sharers, who, says_shared(said), |sharing| {
                    let _ = told.send(Heard::Sharing(sharing));
                });
                return Some(json!({"sharing": sharing}));
            }
            if said["ask"] == void::ASK {
                return Some(void::answer(
                    said,
                    asker::the_shell(stream),
                    line.as_deref(),
                ));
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
            Some(called.started(answer, |answer| {
                let ended = |token: &str| keep(&|kept: &mut Starts| kept.ended(token, answer));
                let _ = token.as_deref().map(ended);
            }))
        }),
    );
    shared.slow(&SLOW);
}

/// The asks done off the shell's other acts, each on a thread of its
/// own. Told asks the shell's systemd who the shell is, as a sprout
/// does. An answer waits on the node up to acts.rs's PATIENCE, so queued
/// behind the shell's other acts it could come back after the Talk lets
/// a second go (TalkAnswers.js's `SENT_STANDS_MS`). A search of the
/// mycelium's places makes a realm to find in (asks.rs), and would
/// hold the next letter's search and a star behind it.
const SLOW: [&str; 10] = [
    "answer",
    "feedback",
    "search",
    named::ASK,
    sprout::ASK,
    void::ASK,
    places::ASK,
    offers::ASK,
    starts::TOLD,
    starts_stopped::ASK,
];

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
            pressed_on(&keyed, || Ok(()), |_, _| ()),
            Some("launcher"),
            "the shell's own press, made by a key of his, is the launcher's"
        );
        assert_eq!(
            pressed_on(&keyed, || Err(asker::UNPROVED.to_owned()), |_, _| ()),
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
            |ask, why| lines.push(unmarked(ask, why)),
        );
        assert_eq!(surface, None, "it names no surface all the same");
        let untold = "who asked can't be told: no bus";
        let _ = pressed_on(
            &keyed,
            || Err(untold.to_owned()),
            |ask, why| lines.push(unmarked(ask, why)),
        );
        let forged = json!({"ask": "talk\nagents: a line of the sender's", "keyed": true});
        let _ = pressed_on(
            &forged,
            || Err(asker::REFUSED.to_owned()),
            |ask, why| lines.push(unmarked(ask, why)),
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
        let _ = pressed_on(&keyed, || Ok(()), |ask, why| quiet.push(unmarked(ask, why)));
        let _ = pressed_on(
            &json!({"ask": "talk"}),
            || Err(asker::UNPROVED.to_owned()),
            |ask, why| quiet.push(unmarked(ask, why)),
        );
        assert!(
            quiet.is_empty(),
            "the shell's own press, and one no key made, say nothing: {quiet:?}"
        );
    }

    #[test]
    fn the_journal_is_told_each_reason_once_a_minute_with_how_many_went_unsaid() {
        let mut pace = Pace::default();
        let stranger = unmarked("talk", "it wasn't the shell");
        let silent = unmarked("stop", "the manager was silent");
        let strangers =
            |pace: &mut Pace, at| pace.said(stranger.clone(), "it wasn't the shell", at);
        let silents = |pace: &mut Pace, at| pace.said(silent.clone(), "the manager was silent", at);
        assert_eq!(strangers(&mut pace, 5), Some(stranger.clone()), "the first");
        assert_eq!(strangers(&mut pace, 6), None, "one a moment later");
        assert_eq!(
            pace.said(
                unmarked("pause", "it wasn't the shell"),
                "it wasn't the shell",
                7
            ),
            None,
            "nor another ask for the same reason"
        );
        assert_eq!(
            silents(&mut pace, 8),
            Some(silent.clone()),
            "one for another reason is held back by none of that"
        );
        assert_eq!(silents(&mut pace, 9), None, "and is paced by itself");
        assert_eq!(
            strangers(&mut pace, 60_004),
            None,
            "just short of a minute on"
        );
        assert_eq!(
            strangers(&mut pace, 60_005),
            Some(format!(
                "{stranger}; 3 more like it went unsaid since the last"
            )),
            "the next a minute on says how many went unsaid for its reason"
        );
        assert_eq!(
            strangers(&mut pace, 60_006),
            None,
            "the minute runs from that one"
        );
        assert_eq!(
            silents(&mut pace, 60_008),
            Some(format!(
                "{silent}; 1 more like it went unsaid since the last"
            )),
            "the other reason's count is its own"
        );
        assert_eq!(
            silents(&mut pace, 120_008),
            Some(silent),
            "one a minute on with none unsaid is said bare"
        );
        assert_eq!(
            strangers(&mut pace, 7),
            Some(format!(
                "{stranger}; 1 more like it went unsaid since the last"
            )),
            "a clock set back says it at once"
        );
        assert_eq!(
            strangers(&mut pace, 8),
            None,
            "and the minute runs from then"
        );
    }

    #[test]
    fn more_reasons_than_are_told_apart_are_never_said_faster() {
        let mut pace = Pace::default();
        for at in 0..PACED_MOST {
            let why = format!("reason {at}");
            let now = u128::try_from(at).expect("a small count");
            assert_eq!(
                pace.said(unmarked("talk", &why), &why, now),
                Some(unmarked("talk", &why)),
                "each of the first is new"
            );
        }
        for at in PACED_MOST..PACED_MOST * 3 {
            let why = format!("reason {at}");
            assert_eq!(
                pace.said(unmarked("talk", &why), &why, 30),
                None,
                "one past them shares the last one's pace, so none is said in its minute"
            );
        }
        assert_eq!(
            pace.said(unmarked("talk", "reason 0"), "reason 0", 31),
            None,
            "the first still held is paced"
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
                pressed_on(&said, || Ok(()), |_, _| ()),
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
            |_, _| (),
        );
        assert!(
            !asked,
            "who sent an ask no key made isn't asked of the kernel"
        );
    }

    /// A stand-in process: told by a number, and running until a case
    /// says it ended.
    #[derive(Debug)]
    struct Stood(u32, std::rc::Rc<std::cell::Cell<bool>>);

    impl Sharer for Stood {
        fn runs(&self) -> bool {
            self.1.get()
        }

        fn is(&self, other: &Self) -> bool {
            self.0 == other.0
        }
    }

    #[test]
    fn only_who_said_the_screen_shared_takes_it_back() {
        assert!(
            PEERED.contains(&SHARING),
            "who says the screen's sharing is asked of its connection"
        );
        let runs = std::rc::Rc::new(std::cell::Cell::new(true));
        let shell = || Some(Stood(7, std::rc::Rc::clone(&runs)));
        let other = || Some(Stood(9, std::rc::Rc::new(std::cell::Cell::new(true))));
        let mut sharing = Sharing::default();
        assert!(!sharing.said(other(), false), "nobody said it shared");
        assert!(sharing.said(shell(), true), "the shell says it shared");
        assert!(sharing.said(shell(), true), "and says so again");
        assert!(
            sharing.said(other(), false),
            "another's word takes back nothing of the shell's"
        );
        assert!(
            sharing.said(None, false),
            "nor does one whose sender couldn't be told"
        );
        assert!(
            !sharing.said(shell(), false),
            "the shell takes back its own, said twice, at once"
        );
        assert!(sharing.said(other(), true), "another may say it shared");
        assert!(sharing.said(shell(), true), "beside the shell");
        assert!(
            sharing.said(shell(), false),
            "the shell's taking back leaves the other's standing"
        );
        assert!(!sharing.said(other(), false), "which the other takes back");
        assert!(
            sharing.said(shell(), true),
            "the shell says it shared once more"
        );
        runs.set(false);
        assert!(
            !sharing.said(other(), false),
            "one that ended holds it shared no longer, as the next word is heard"
        );
        assert!(
            sharing.said(None, true),
            "shared is taken from a sender that couldn't be told"
        );
        assert!(
            !sharing.said(None, false),
            "and is held only until the next word"
        );
    }

    #[test]
    fn the_loop_is_told_of_sharing_while_the_table_is_held() {
        let sharers = Mutex::new(Sharing::default());
        let shell = Stood(7, std::rc::Rc::new(std::cell::Cell::new(true)));
        let mut told = Vec::new();
        let sharing = said_and_told(&sharers, Some(shell), true, |sharing| {
            let held = matches!(sharers.try_lock(), Err(std::sync::TryLockError::WouldBlock));
            told.push((sharing, held));
        });
        assert_eq!(
            (sharing, told),
            (true, vec![(true, true)]),
            "told once as shared, the table held as it was told"
        );
    }

    #[test]
    fn a_table_nothing_can_read_holds_the_screen_shared() {
        let sharers = Mutex::new(Sharing::<Stood>::default());
        // Unwound past the held table without the panic's line, which
        // is what leaves it unreadable.
        let unwound = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _held = sharers.lock();
            std::panic::resume_unwind(Box::new(()));
        }));
        let mut told = Vec::new();
        let sharing = said_and_told(&sharers, None, false, |sharing| told.push(sharing));
        assert_eq!(
            (unwound.is_err(), sharers.is_poisoned(), sharing, told),
            (true, true, true, vec![true]),
            "«not shared» said to a table nothing can read is answered and told as shared"
        );
    }

    #[test]
    fn an_ask_says_the_screen_shared_unless_it_says_it_isnt() {
        for (said, shared) in [
            (json!({"ask": "sharing", "sharing": true}), true),
            (json!({"ask": "sharing", "sharing": false}), false),
            (json!({"ask": "sharing"}), true),
            (json!({"ask": "sharing", "sharing": "false"}), true),
            (json!({"ask": "sharing", "sharing": 0}), true),
            (json!({"ask": "sharing", "sharing": null}), true),
        ] {
            assert_eq!(
                says_shared(&said),
                shared,
                "{said} says the screen shared: {shared}"
            );
        }
    }
}

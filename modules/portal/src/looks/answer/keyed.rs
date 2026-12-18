//! An approval answered from the window: his pick is asked of the
//! agents daemon where one is there, and of the node only where
//! none is.
//!
//! A session takes a yes that lets a guarded call run only from a
//! surface of his that its node vouches, and a node vouches a
//! surface only on the agents daemon's word (modules/agents,
//! asker/keyed.rs). So the answer to an approval that asks goes
//! to that daemon, on the socket its unit makes under the login's
//! runtime folder, one line of JSON each way, saying a key of his
//! made it. The daemon reads from the kernel whether what asks is
//! a portal in a terminal window of his, and says the node so; the
//! window's own word for that would be worth nothing.
//!
//! Not there to ask is: no runtime folder, as on a Mac; nothing
//! listening; a daemon that took no line; and a window given a
//! node's socket, since the daemon asks only its own node. The
//! answer is then the node's to take as any other is (node.rs,
//! `saw`), and its session says what it makes of one no surface
//! vouched: a row held for his word takes it, and a guard's gate
//! turns it back, saying where it is answered. Which road each
//! went is said to the journal. Once the daemon has the line the
//! answer is its to say for and is never asked of the node,
//! whatever follows: a daemon that hangs up or says nothing in
//! time may have told the session.
//!
//! A look is an approval too as its session's harness raises one,
//! and its answer is none of these: it goes to the node as it did.
//!
//! The answer names a talk as his launcher's does, `answer-<ms>-<n>`
//! (the daemon's receipts.rs), so what its session made of it is
//! read from the node's record of that talk as any answer's is
//! (the window's taken.rs). The count is the portal's own: two to
//! the fortieth and up, by its process and how many it has named,
//! past any a shell or the to-do daemon counts to and short of the
//! agents daemon's.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};
use terminal_kit::layout::one_line;

use super::{Answer, Names};
use crate::cells;
use crate::journal::{self, Journal};
use crate::node::{self, Node};
use crate::reach::Reach;
use crate::sprout::agents::{self, ID};

/// How long the daemon has to answer: it gives its node five
/// seconds to keep what a choice bids and five more to take the
/// steer, and this is a little past both.
const ANSWERS: Duration = Duration::from_secs(15);

/// The least count of a talk this portal names.
const OURS_FROM: u64 = 1 << 40;

/// How many talks one process names before its counts come round:
/// the moment in each name tells those apart.
const NAMED_MOST: u64 = 1 << 20;

/// What follows each way the daemon may have told its session and
/// not said so.
const MAYBE: &str = "its session may have been told all the same";

/// Whether an answer naming `names` is asked of the agents daemon:
/// one to an approval that asks, which alone wants a surface
/// vouched.
pub(super) fn vouched(names: &Names) -> bool {
    matches!(names, Names::Approval(_))
}

/// A name for the talk an answer goes with, as the daemon takes one
/// (its receipts.rs, `is_answers`): unlike any other this portal
/// gives by how many it has `made`, and unlike another portal's by
/// its `process`, at `now_ms` since 1970.
fn talk_named(now_ms: u128, process: u32, made: u64) -> String {
    let nth = OURS_FROM + u64::from(process) * NAMED_MOST + made % NAMED_MOST;
    format!("answer-{now_ms}-{nth}")
}

/// The line that asks the daemon to answer a want as `answer` says,
/// going with `talk`, as a key of his: what his launcher sends
/// (modules/agents/src/wants.rs, `answer_of`).
fn asking(answer: &Answer, talk: &str) -> Value {
    let address = answer.address.to_uppercase();
    let mut ask = json!({"id": ID, "ask": "answer", "address": address, "talk": talk,
        "keyed": true});
    if let Names::Approval(want) | Names::Want(want) = &answer.names {
        ask["want"] = json!(want);
    }
    let (given, said) = answer.given();
    ask[given] = json!(said);
    if let Some(raised) = answer.raised {
        ask["raised"] = json!(raised);
    }
    ask
}

/// What became of asking the daemon.
#[derive(Debug, PartialEq, Eq)]
enum Asked {
    /// It took the line: the surface its node laid the answer as
    /// keyed on, none where it laid none, or why the session isn't
    /// known to be told, in words for the line.
    Took(Result<Option<String>, String>),
    /// It wasn't there to ask, and why, for the journal: the
    /// answer is the node's to take.
    Absent(String),
}

/// What the daemon's answer says became of the ask.
fn read(said: &Value) -> Result<Option<String>, String> {
    let steered = &said["steered"];
    if steered.is_object() {
        return Ok(steered["surface"].as_str().map(str::to_owned));
    }
    if said.get("kept").is_some() {
        let kept = "agents keeps it for when its session asks again";
        return Err(kept.to_owned());
    }
    let error = &said["error"];
    let message = error["message"].as_str().map(one_line);
    let message = message.as_deref().map(str::trim).unwrap_or_default();
    match error["code"].as_str() {
        Some("unanswered") => Err(format!("the node hasn't answered agents: {MAYBE}")),
        _ if message.is_empty() => Err(format!("agents didn't say it was sent: {MAYBE}")),
        _ => Err(message.to_owned()),
    }
}

/// Asks the daemon listening at `door` what `ask` says, which it
/// has `within` to answer.
fn asked(door: Option<&Path>, ask: &Value, within: Duration) -> Asked {
    let Some(door) = door else {
        return Asked::Absent("no daemon is asked from this window".to_owned());
    };
    let stream = match agents::sent(door, ask) {
        Ok(stream) => stream,
        Err(why) => return Asked::Absent(why),
    };
    let unheard = |unheard: agents::Unheard| format!("{}: {MAYBE}", unheard.said(within));
    let heard = agents::heard(stream, within).map_err(unheard);
    Asked::Took(heard.and_then(|said| read(&said)))
}

/// Where the agents daemon is asked from a window that reads its
/// cells by `reach`, under the `runtime` folder the login names:
/// nowhere where it names none, and nowhere for a window given a
/// node's socket.
fn door(runtime: Option<OsString>, reach: &Reach) -> Option<PathBuf> {
    agents::listens(runtime).filter(|_| reach.socket.is_none())
}

/// The roads an answer goes by: the node, and the agents daemon
/// where one is asked.
pub(super) struct Roads {
    pub(super) node: Node,
    /// The daemon's socket; none where the window asks none.
    door: Option<PathBuf>,
    /// What gives the journal the roads taken are said to.
    login: fn() -> Journal,
}

impl Roads {
    /// Those of a window that reads its cells by `reach`.
    pub(super) fn of(reach: &Reach) -> Self {
        let runtime = std::env::var_os("XDG_RUNTIME_DIR");
        Self {
            node: reach.node.clone(),
            door: door(runtime, reach),
            login: || Journal::login(std::env::var_os(journal::ELSEWHERE)),
        }
    }

    /// Those named, with a journal that leads nowhere.
    #[cfg(test)]
    pub(super) fn by(node: Node, door: Option<PathBuf>) -> Self {
        let login = Journal::default;
        Self { node, door, login }
    }

    /// The journal the roads taken are said to.
    pub(super) fn journal(&self) -> Journal {
        (self.login)()
    }

    /// Answers an approval as `answer` says, as a key of his, by
    /// the agents daemon, or by the node where no daemon is there
    /// to ask, and tells `journal` which. Either says only that the
    /// node took the steer; what the session made of it is said in
    /// the talk it went with, and this gives its name.
    ///
    /// # Errors
    ///
    /// Why its session isn't known to be told, in words for the
    /// line: the daemon or a node refused in its own words, the
    /// daemon kept the answer, or one of them didn't say in time.
    pub(super) fn told(&self, journal: &Journal, answer: &Answer) -> Result<String, String> {
        static MADE: AtomicU64 = AtomicU64::new(0);
        let made = MADE.fetch_add(1, Ordering::Relaxed);
        let since = SystemTime::now().duration_since(UNIX_EPOCH);
        let now_ms = since.map_or(0, |since| since.as_millis());
        let talk = talk_named(now_ms, std::process::id(), made);
        match asked(self.door.as_deref(), &asking(answer, &talk), ANSWERS) {
            Asked::Took(went) => {
                if let Ok(surface) = &went {
                    journal.answered_through_agents(surface.as_deref());
                }
                went.map(|_| talk)
            }
            Asked::Absent(why) => {
                journal.answered_by_the_node(&why);
                node::saw(&self.node, answer, cells::now())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::Pick;
    use super::*;
    use crate::journal::tests::{gone, listening, next};
    use crate::sprout::agents::tests::{Does, door as standing_in};

    /// His pick of an approval the gate's session raised a fourth
    /// time.
    fn approving() -> Answer {
        let (value, label) = ("yes-1f0c".to_owned(), "Push It".to_owned());
        Answer {
            address: "mirror".to_owned(),
            names: Names::Approval("approval@2026-12-14T01:00:00.250Z".to_owned()),
            raised: Some(4),
            picked: Some(Box::new(Pick::Choice { value, label })),
        }
    }

    /// A node that isn't there.
    fn nowhere() -> Node {
        Node {
            socket: PathBuf::from("/nonexistent/portal-test.sock"),
            realm: None,
        }
    }

    /// What became of asking a stand-in that `does` so, and the
    /// line it was asked.
    fn asked_of(test: &str, does: Does, ask: &Value) -> (Asked, Option<Value>) {
        let door = standing_in(test, does);
        let went = asked(Some(&door.socket), ask, Duration::from_secs(30));
        (went, door.asked())
    }

    #[test]
    fn only_an_answer_to_an_approval_that_asks_is_asked_of_the_daemon() {
        let named = || "approval@2026-12-14T01:00:00.250Z".to_owned();
        assert!(vouched(&Names::Approval(named())), "an approval's");
        assert!(!vouched(&Names::Want(named())), "a look's, of that kind");
        assert!(!vouched(&Names::Look(named())), "a look's own");
    }

    #[test]
    fn a_window_given_a_node_s_socket_or_no_runtime_folder_asks_no_daemon() {
        let reach = |socket: Option<&str>| Reach {
            node: nowhere(),
            socket: socket.map(str::to_owned),
        };
        let runtime = || Some(OsString::from("/run/user/1000"));
        let listens = PathBuf::from("/run/user/1000/daemons/agents.sock");
        assert_eq!(door(runtime(), &reach(None)), Some(listens));
        let given = reach(Some("/nonexistent/portal-test.sock"));
        assert_eq!(door(runtime(), &given), None, "given a node's socket");
        assert_eq!(door(None, &reach(None)), None, "no runtime folder");
    }

    #[test]
    fn a_talk_is_named_as_the_daemon_takes_an_answer_s_past_what_others_count_to() {
        let first = talk_named(1_797_210_150_250, 0, 0);
        assert_eq!(first, "answer-1797210150250-1099511627776");
        let nth = |process: u32, made: u64| {
            let named = talk_named(7, process, made);
            let count = named.strip_prefix("answer-7-").expect("as an answer's");
            count.parse::<u64>().expect("a whole number")
        };
        assert_eq!(nth(3, 5), OURS_FROM + 3 * NAMED_MOST + 5, "by process");
        assert_ne!(nth(3, NAMED_MOST - 1), nth(4, 0), "none reaches another's");
        assert_eq!(nth(3, NAMED_MOST), nth(3, 0), "its counts come round");
        assert!(
            nth(u32::MAX, NAMED_MOST - 1) < 1 << 63,
            "short of the daemon's"
        );
    }

    #[test]
    fn a_pick_is_asked_as_a_key_of_his_and_the_surface_the_node_laid_is_read() {
        let steered = json!({"id": 1, "steered": {"machine": "skiff", "surface": "portal"}});
        let ask = asking(&approving(), "answer-7-1099511627776");
        let before = json!({"id": 9, "error": {"code": "refused", "message": "another's"}});
        let (went, asked) = asked_of("steered", Does::Says(vec![before, steered]), &ask);
        let laid = Asked::Took(Ok(Some("portal".to_owned())));
        assert_eq!(went, laid, "the answer that bears the ask's number");
        let sent = json!({"id": 1, "ask": "answer", "address": "MIRROR",
            "want": "approval@2026-12-14T01:00:00.250Z", "value": "yes-1f0c", "raised": 4,
            "talk": "answer-7-1099511627776", "keyed": true});
        assert_eq!(asked, Some(sent), "what the daemon was asked");
        let unmarked = json!({"id": 1, "steered": {"machine": "skiff"}});
        let (went, _) = asked_of("unmarked", Does::Says(vec![unmarked]), &ask);
        assert_eq!(
            went,
            Asked::Took(Ok(None)),
            "a steer the node laid no surface on"
        );
        // Words of his go as his own, and name no raising where
        // the session counts none.
        let words = Answer {
            raised: None,
            picked: Some(Box::new(Pick::Words("not on a Friday".to_owned()))),
            ..approving()
        };
        let ask = asking(&words, "answer-7-1099511627777");
        assert_eq!(ask["other"], "not on a Friday", "his words");
        assert_eq!(ask.get("value"), None, "and no pick");
        assert_eq!(ask.get("raised"), None, "no raising it didn't name");
    }

    #[test]
    fn what_the_daemon_answers_that_is_no_steer_is_said_in_words_for_the_line() {
        let said = |test: &str, answer: Value| {
            let ask = asking(&approving(), "answer-7-1099511627776");
            asked_of(test, Does::Says(vec![answer]), &ask).0
        };
        let took = |why: &str| Asked::Took(Err(why.to_owned()));
        let refused = json!({"id": 1, "error": {"code": "refused",
            "message": "MIRROR asks\nsomething else now "}});
        assert_eq!(
            said("refused", refused),
            took("MIRROR asks something else now"),
            "a refusal, in the words it came in, on one line"
        );
        assert_eq!(
            said("kept", json!({"id": 1, "kept": "MIRROR"})),
            took("agents keeps it for when its session asks again"),
            "an answer kept for a session nothing hears"
        );
        let late = json!({"id": 1, "error": {"code": "unanswered", "message": "too slow"}});
        let maybe = "its session may have been told all the same";
        assert_eq!(
            said("unanswered", late),
            took(&format!("the node hasn't answered agents: {maybe}")),
            "a node that may have taken it"
        );
        let unworded = json!({"id": 1, "error": {"code": "refused", "message": " "}});
        for (test, unsaid) in [
            ("bare", json!({"id": 1})),
            ("unworded", unworded),
            ("unshaped", json!({"id": 1, "steered": true})),
        ] {
            assert_eq!(
                said(test, unsaid),
                took(&format!("agents didn't say it was sent: {maybe}")),
                "an answer that says neither"
            );
        }
        let ask = asking(&approving(), "answer-7-1099511627776");
        let (went, taken) = asked_of("hung-up", Does::HangsUp, &ask);
        assert_eq!(
            went,
            took(&format!("agents hung up before it answered: {maybe}")),
            "a daemon that took the line and said nothing"
        );
        assert_eq!(taken, Some(ask), "which it did take");
        let torn = agents::Unheard::Unread("torn".to_owned()).said(ANSWERS);
        assert_eq!(
            torn, "agents couldn't be heard: torn",
            "one unread says why"
        );
    }

    #[test]
    fn a_daemon_that_isn_t_there_leaves_the_answer_the_node_s_and_says_why() {
        let ask = asking(&approving(), "answer-7-1099511627776");
        assert_eq!(
            asked(None, &ask, Duration::from_secs(30)),
            Asked::Absent("no daemon is asked from this window".to_owned()),
            "no door to ask at"
        );
        let nowhere = std::env::temp_dir().join("portal-keyed-no-such-folder/agents.sock");
        let Asked::Absent(why) = asked(Some(&nowhere), &ask, Duration::from_secs(30)) else {
            panic!("nothing listens there, and it was taken as asked");
        };
        let opens = format!("agents isn't at {}: ", nowhere.display());
        assert!(why.starts_with(&opens), "where it was looked for: {why}");
    }

    #[test]
    fn the_road_an_approval_s_answer_took_is_said_to_the_journal_each_way() {
        let (heard, journal, folder) = listening("keyed-roads");
        let steered = json!({"id": 1, "steered": {"machine": "skiff", "surface": "portal"}});
        let daemon = standing_in("road-agents", Does::Says(vec![steered]));
        let roads = Roads::by(nowhere(), Some(daemon.socket.clone()));
        let talk = roads
            .told(&journal, &approving())
            .expect("the daemon took it");
        let asked = daemon.asked().expect("the daemon was asked");
        assert_eq!(
            asked["talk"],
            json!(talk),
            "the talk it gives is the one asked"
        );
        let entry = next(&heard).expect("an entry for the daemon's road");
        assert!(entry.contains("\nPORTAL_ANSWER_BY=agents\n"), "{entry}");
        assert!(
            entry.contains("\nPORTAL_ANSWER_SURFACE=portal\n"),
            "{entry}"
        );
        // A daemon that refuses says nothing of a road it didn't
        // take, and the node is asked nothing in its place.
        let refused = json!({"id": 1, "error": {"code": "refused", "message": "not now"}});
        let daemon = standing_in("road-refused", Does::Says(vec![refused]));
        let roads = Roads::by(nowhere(), Some(daemon.socket.clone()));
        let went = roads.told(&journal, &approving());
        let _ = daemon.asked();
        assert_eq!(went, Err("not now".to_owned()), "the daemon's refusal");
        assert_eq!(next(&heard), None, "an entry for a road not taken");
        // With no daemon it is the node's, which isn't there.
        let went = Roads::by(nowhere(), None).told(&journal, &approving());
        assert_eq!(
            went,
            Err("the node didn't answer".to_owned()),
            "by the node"
        );
        let entry = next(&heard).expect("an entry for the node's road");
        assert!(entry.contains("\nPORTAL_ANSWER_BY=node\n"), "{entry}");
        let why = "\nPORTAL_AGENTS=no daemon is asked from this window\n";
        assert!(entry.contains(why), "{entry}");
        gone(&folder);
    }
}

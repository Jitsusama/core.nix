//! A portal started before what it opens is there. After a boot the
//! node begins the sessions it brings back one at a time, over
//! minutes, and whatever opens the portal's window again then (the
//! desktop's shell, or Joel himself in the first seconds) is ahead of
//! it: the node isn't answering yet, or holds no session's cell, or
//! not the one the line names. A portal asked to `--wait` says which
//! of those it waits on, once, and opens as it would have once that is
//! there, in place of ending as one that found nothing to open (Joel,
//! 2026-12-10, after a boot: "from the portal I could not load the
//! buffers with them at all, i got an error").
//!
//! Nothing is drawn while it waits and no key is read: the line it
//! says is written where the portal was typed, and Ctrl+C ends it as
//! it ends any program there. Its doors are open all the while, and
//! a show asked at one is answered where it is heard and never
//! kept: one of the very address waited for is told its cell is
//! opening here, and any other is let go, so its caller asks
//! elsewhere. The thread that took the show answers it ([`Wait`]),
//! since the wait's own may sit in an ask of its node for as long
//! as a caller waits. A portal not asked to wait ends as it always
//! has.
//!
//! A cell named whose session ended for good is never coming, and a
//! portal kept from before a boot is opened again on its cell
//! whatever became of it, so that wait would stand in its window for
//! ever. It ends where the node says so itself: every session that
//! went by the name is listed as ended, and each is either one the
//! node says it won't bring back (`returning`: `failed`, `let-go`)
//! or one its machine's node keeps as ended for good (its `end`
//! kind, watched for as long as the wait lasts). The sessions are
//! listed as the wait begins and again as that watch says an end;
//! as the cells' watch says something moved they are listed only
//! while one of the name is a session the node says it brings
//! back, whose refusal no end tells, since a busy node's cells move
//! many times a minute. Nothing is polled. All else waits as it
//! did: a session to come (`waits`, `asked`), one of another
//! machine that says only `ended`, a node from before the `end`
//! kind, and a name no session the node lists went by. An end is
//! the node's to say ten minutes after it happened, so a wait begun
//! sooner stops then; and a return refused while nothing else moves
//! isn't seen until something does.

use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use daemon_serve::watch::Held;
use serde_json::Value;
use terminal_kit::{Exit, Failure};

use crate::cells;
use crate::door::{Asked, Came};
use crate::node::Heard;
use crate::window::Told;

mod said;

pub use said::Said;

/// How long a node that isn't answering is left before it's asked
/// again: as long as a watch its node hung up waits to open again.
pub const AGAIN: Duration = Duration::from_secs(2);

/// What a portal started before its cell is there does with a show
/// asked of it from outside: while the wait lasts each is answered
/// here, on the thread that heard it, so neither an ask of the node
/// nor the pause between two holds its caller; once it is over, as
/// in a portal that never waited, each is its window's.
#[derive(Clone)]
pub struct Wait(Arc<Mutex<Lasts>>, said::Tells);

/// Whether a wait lasts, and for what.
enum Lasts {
    /// For the cell the line named, or whichever session comes,
    /// with what it has told of the shows it answered.
    For(Option<String>, said::Paced),
    Over,
}

impl Wait {
    /// The wait of a line that `waits`, for the cell it `named`; one
    /// that doesn't is over as it begins.
    #[must_use]
    pub fn begun(waits: bool, named: Option<&str>) -> Self {
        Self::telling(waits, named, |_| {})
    }

    /// A wait as [`Wait::begun`] makes it, which `tells` what it
    /// did with each show it answered itself.
    #[must_use]
    pub fn telling(
        waits: bool,
        named: Option<&str>,
        tells: impl Fn(Said) + Send + Sync + 'static,
    ) -> Self {
        let lasts = if waits {
            Lasts::For(named.map(str::to_owned), said::Paced::default())
        } else {
            Lasts::Over
        };
        Self(Arc::new(Mutex::new(lasts)), Arc::new(tells))
    }

    /// Answers `asked` where the wait lasts. A show of the very
    /// address it waits for is told its cell is opening here,
    /// whether or not it ever comes; any other is let go, its
    /// answer dropped unsaid, which its caller hears at once and
    /// asks elsewhere. A wait for whichever session comes names
    /// none. Where the wait is over the show is handed back, its
    /// window's to answer.
    #[must_use]
    pub fn hears(&self, asked: Asked) -> Option<Asked> {
        let mut lasts = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let Lasts::For(named, paced) = &mut *lasts else {
            return Some(asked);
        };
        let Asked {
            address,
            by,
            at,
            answer,
        } = asked;
        let waited_for = |named: &String| named.eq_ignore_ascii_case(&address);
        let opening = named.as_ref().is_some_and(waited_for);
        if opening {
            // A caller that has gone hears nothing.
            drop(answer.send(Ok(Came::Opening)));
        }
        let told = paced.show(address, by, opening, at);
        // Its caller has its answer, or none, before anything is
        // told of it, and the next show is heard meanwhile.
        drop(answer);
        drop(lasts);
        if let Some(told) = told {
            (self.1)(told);
        }
        None
    }

    /// Ends it: every show heard from here is its window's. What
    /// it answered and never told is told now, as one count.
    pub fn over(&self) {
        let mut lasts = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let was = std::mem::replace(&mut *lasts, Lasts::Over);
        drop(lasts);
        let Lasts::For(_, paced) = was else { return };
        if let Some(left) = paced.left() {
            (self.1)(left);
        }
    }
}

/// Whether what the line asks for is among the cells `held`: the
/// cell it names, or any session's where it names none. A name that
/// several cells answer to is there, and is refused as it always is
/// once the line is read.
#[must_use]
pub fn there(held: &Held, named: Option<&str>) -> bool {
    match named {
        Some(named) => {
            cells::found(held, named).map_or_else(|why| why.exit != Exit::NotFound, |_| true)
        }
        None => !cells::sessions(held).is_empty(),
    }
}

/// Whether every session that went by `named` has ended for good,
/// as the node lists its `sessions` and holds the `ends` of its own
/// machine: at least one went by it, by the address its cell had or
/// the one it was first present as, and each of them is listed as
/// ended and either isn't brought back, in the node's own word, or
/// is among the ends. A row that says it is to come, says a return
/// in a shape this portal doesn't know, or says only that it ended
/// with no end kept here, as a session of another machine does, is
/// one that may come yet.
#[must_use]
pub fn over(named: &str, sessions: &[Value], ends: &Held) -> bool {
    let mut went = sessions.iter().filter(|row| went_by(row, named));
    let for_good = |row: &Value| {
        let kept = || id(row).is_some_and(|id| ends.get(&format!("end:{id}")).is_some());
        row.get("state").and_then(Value::as_str) == Some("ended")
            && let_go(row).unwrap_or_else(kept)
    };
    went.next().is_some_and(for_good) && went.all(for_good)
}

/// The id of the session a `row` of the node's list is of.
fn id(row: &Value) -> Option<&str> {
    row.get("key")?.as_str()?.strip_prefix("session:")
}

/// Whether the session of `row` went by `named`: by the address
/// its cell had, or the one it was first present as.
fn went_by(row: &Value, named: &str) -> bool {
    let address = row.get("address").and_then(Value::as_str);
    address.is_some_and(|address| address.eq_ignore_ascii_case(named))
        || id(row).is_some_and(|id| cells::present_as(id, named))
}

/// Whether the node says it won't bring the session of `row` back;
/// none where the row says nothing of bringing it back.
fn let_go(row: &Value) -> Option<bool> {
    let state = row.get("returning")?.get("state").and_then(Value::as_str);
    Some(matches!(state, Some("failed" | "let-go")))
}

/// Ends a wait on the cell `named` where the node says every
/// session that went by the name is `over`, which is asked only
/// where a cell is named and the node holds its `ends`. Where the
/// wait goes on, whether the sessions are to be listed again as a
/// cell moves: while one of the name is a session the node says it
/// brings back, which it can refuse with no end said, and while
/// the node didn't list them, which says nothing of any.
fn coming(
    named: Option<&str>,
    ends: Option<&Held>,
    sessions: &impl Fn() -> Option<Vec<Value>>,
) -> Result<bool, Failure> {
    let (Some(named), Some(ends)) = (named, ends) else {
        return Ok(false);
    };
    let Some(listed) = sessions() else {
        return Ok(true);
    };
    if over(named, &listed, ends) {
        let ended = format!("{named}'s session has ended: nothing to wait for");
        return Err(Failure::new(Exit::NotFound, ended));
    }
    let returns = |row: &&Value| went_by(row, named) && let_go(row) == Some(false);
    Ok(listed.iter().any(|row| returns(&row)))
}

/// The node's cells, watched as `watched` opens the watch, and once
/// what the line asks for is among them where it `waits`: a node
/// that isn't answering is asked again after each `pause`, and one
/// that holds nothing to open is heard through `told`, which the
/// watch tells of every change, until it does. What is waited on is
/// said through `says`, each thing once. A cell named that isn't
/// there is waited on only while it may come: `ends` opens the
/// watch of the sessions that ended for good, which `told` hears
/// too, and `sessions` lists the node's sessions, as the wait
/// begins, as an end is said, and as a cell moves while `coming`
/// says a session of the name may be refused. A show asked of it
/// from outside in that wait is none of this thread's: [`Wait`]
/// answers it where it is heard.
///
/// # Errors
///
/// What `watched` failed with: any failure where the line doesn't
/// wait, and any but a node not answering where it does. Not found,
/// 66, where it waits on a cell whose session has ended for good.
pub fn held(
    (waits, named): (bool, Option<&str>),
    mut watched: impl FnMut() -> Result<Held, Failure>,
    told: &Receiver<Told>,
    mut says: impl FnMut(&str),
    pause: impl Fn(),
    (ends, sessions): (
        impl FnOnce() -> Option<Held>,
        impl Fn() -> Option<Vec<Value>>,
    ),
) -> Result<Held, Failure> {
    if !waits {
        return watched();
    }
    let mut unsaid = true;
    let mut held = loop {
        match watched() {
            Err(why) if why.exit == Exit::Unavailable => {
                if std::mem::take(&mut unsaid) {
                    says("the node isn't answering yet: waiting for it · Ctrl+C leaves");
                }
                pause();
            }
            answered => break answered?,
        }
    };
    if there(&held, named) {
        return Ok(held);
    }
    let mut ends = named.and_then(|_| ends());
    let mut returns = coming(named, ends.as_ref(), &sessions)?;
    says(&match named {
        Some(named) => {
            format!("no cell answers to {named} yet: waiting for it · Ctrl+C leaves")
        }
        None => "no session is here yet: waiting for one · Ctrl+C leaves".to_owned(),
    });
    loop {
        // Each watch says every change, and nothing ends either
        // while the portal runs.
        let ended = match told.recv() {
            Ok(Told::Node(Heard::Answer(answer))) => {
                drop(held.took(&answer));
                false
            }
            Ok(Told::Node(Heard::Ends(answer))) => {
                drop(ends.as_mut().map(|ends| ends.took(&answer)));
                true
            }
            Ok(_) => continue,
            Err(_) => break,
        };
        if there(&held, named) {
            break;
        }
        if ended || returns {
            returns = coming(named, ends.as_ref(), &sessions)?;
        }
    }
    Ok(held)
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::sync::mpsc::{self, TryRecvError};
    use std::time::Instant;

    use serde_json::{Value, json};

    use super::*;
    use crate::door::Refusal;

    /// What the node holds once it has said `records`.
    fn holding(cells: &Value) -> Held {
        let mut node = Held::default();
        node.took(&json!({"records": cells}));
        node
    }

    /// A session's cell as the node says one.
    fn cell(address: &str, title: &str) -> Value {
        json!({"key": format!("cell:{address}"), "kind": "cell", "type": "session",
            "name": address, "title": title, "id": format!("id-{address}"), "standing": "quiet"})
    }

    /// What tells an end where nothing does: a node that holds no
    /// `end` kind, which then lists no session either.
    fn untold() -> (
        impl FnOnce() -> Option<Held>,
        impl Fn() -> Option<Vec<Value>>,
    ) {
        (|| None, || None)
    }

    /// A session's row as the node lists one it holds no cell for:
    /// ended, with what it says of bringing it back, which a session
    /// that ended by itself and one of a node from before 11
    /// December 2026 leave out.
    fn row(id: &str, address: &str, returning: Option<&str>) -> Value {
        let mut row = json!({"key": format!("session:{id}"), "kind": "session",
            "state": "ended", "machine": "home", "address": address});
        if let Some(state) = returning {
            row["returning"] = json!({"state": state, "was": "idle"});
        }
        row
    }

    /// The ends a node holds once it has said those of `ids`.
    fn ended(ids: &[&str]) -> Held {
        let ends: Vec<Value> = ids
            .iter()
            .map(|id| json!({"key": format!("end:{id}"), "kind": "end", "session": id}))
            .collect();
        holding(&json!(ends))
    }

    #[test]
    fn a_line_that_doesn_t_wait_ends_as_the_watch_does() {
        let (_tell, told) = mpsc::channel();
        let refused = || Err(Failure::new(Exit::Unavailable, "the node isn't answering"));
        let said = RefCell::new(Vec::new());
        let says = |words: &str| said.borrow_mut().push(words.to_owned());
        let ended = held((false, None), refused, &told, says, || {}, untold());
        assert_eq!(ended.err().map(|why| why.exit), Some(Exit::Unavailable));
        // A node that holds nothing is what it's given, and nothing
        // is waited for.
        let nothing = || Ok(Held::default());
        let ended = held((false, Some("gate")), nothing, &told, says, || {}, untold());
        assert!(ended.is_ok(), "a node that holds nothing was waited on");
        assert_eq!(*said.borrow(), [""; 0], "something was said of a wait");
    }

    #[test]
    fn a_node_not_answering_is_asked_again_and_said_once() {
        let (_tell, told) = mpsc::channel();
        let asked = Cell::new(0);
        let watched = || {
            asked.set(asked.get() + 1);
            if asked.get() < 4 {
                return Err(Failure::new(Exit::Unavailable, "the node isn't answering"));
            }
            Ok(holding(&json!([cell(
                "GATE01",
                "π - Gate on a Room - core.nix"
            )])))
        };
        let paused = Cell::new(0);
        let said = RefCell::new(Vec::new());
        let says = |words: &str| said.borrow_mut().push(words.to_owned());
        let pause = || paused.set(paused.get() + 1);
        let ended = held((true, None), watched, &told, says, pause, untold());
        assert!(
            ended.is_ok_and(|held| there(&held, None)),
            "its cell is held"
        );
        assert_eq!(
            (asked.get(), paused.get()),
            (4, 3),
            "asked after each pause"
        );
        let waited = ["the node isn't answering yet: waiting for it · Ctrl+C leaves"];
        assert_eq!(*said.borrow(), waited);
        // Any other failure ends it, as it would a line that doesn't
        // wait.
        let refused = || Err(Failure::new(Exit::Config, "nothing says which realm"));
        let ended = held((true, None), refused, &told, |_: &str| {}, || {}, untold());
        assert_eq!(ended.err().map(|why| why.exit), Some(Exit::Config));
    }

    #[test]
    fn a_node_that_holds_nothing_to_open_is_heard_until_it_does() {
        let (tell, told) = mpsc::channel();
        let said = RefCell::new(Vec::new());
        let says = |words: &str| said.borrow_mut().push(words.to_owned());
        // What a window hears that isn't the node's cells changes
        // nothing; a cell that isn't a session's is none to open.
        let receptor = json!({"key": "cell:mail", "kind": "cell", "type": "receptor",
            "name": "mail"});
        let mirror = cell("MIRROR", "π - The Mirror Builds - world");
        for heard in [
            Told::Stop,
            Told::Node(Heard::Silent),
            Told::Node(Heard::Answer(json!({"changed": [receptor]}))),
            Told::Node(Heard::Answer(json!({"changed": [mirror]}))),
        ] {
            tell.send(heard).expect("it's heard");
        }
        // A line that names no cell waits on no one session, so
        // what ended is asked of nothing.
        let asked = Cell::new(0);
        let ends = || {
            asked.set(asked.get() + 1);
            None
        };
        let nothing = || Ok(Held::default());
        let ended = held((true, None), nothing, &told, says, || {}, (ends, || None));
        assert_eq!(asked.get(), 0, "the ends were asked for with no cell named");
        let held_now = ended.expect("the node answered");
        assert_eq!(cells::sessions(&held_now).len(), 1, "the mirror alone");
        assert_eq!(
            *said.borrow(),
            ["no session is here yet: waiting for one · Ctrl+C leaves"]
        );
        assert!(
            told.try_recv().is_err(),
            "it heard on past what it waited for"
        );
    }

    #[test]
    fn a_cell_named_is_waited_for_by_its_address_and_by_its_name() {
        let gate = cell("GATE01", "π - Gate on a Room - core.nix");
        let mirror = cell("MIRROR", "π - The Mirror of a Room - world");
        let one = holding(&json!([mirror.clone()]));
        assert!(!there(&one, Some("gate01")), "a cell not held is there");
        for named in ["mirror", "of a room"] {
            assert!(there(&one, Some(named)), "{named} isn't there");
        }
        // A name two cells answer to is there: it's the line's to
        // refuse, not to wait on.
        let both = holding(&json!([gate.clone(), mirror]));
        assert!(there(&both, Some("room")), "a name of two was waited on");
        let (tell, told) = mpsc::channel();
        let changed = json!({"changed": [gate]});
        tell.send(Told::Node(Heard::Answer(changed)))
            .expect("it's heard");
        let said = RefCell::new(Vec::new());
        let says = |words: &str| said.borrow_mut().push(words.to_owned());
        let watched = || {
            Ok(holding(&json!([cell(
                "MIRROR",
                "π - The Mirror Builds - world"
            )])))
        };
        let ended = held(
            (true, Some("gate01")),
            watched,
            &told,
            says,
            || {},
            untold(),
        );
        assert!(
            ended.is_ok_and(|held| there(&held, Some("gate01"))),
            "the gate is held"
        );
        assert_eq!(
            *said.borrow(),
            ["no cell answers to gate01 yet: waiting for it · Ctrl+C leaves"]
        );
    }

    #[test]
    fn a_name_is_over_once_every_session_that_went_by_it_ended_for_good() {
        let none = Held::default();
        // The node's own word that it brings one back or doesn't, as
        // a node since 11 December 2026 says it on the row.
        for (returning, over_now) in [
            ("failed", true),
            ("let-go", true),
            ("waits", false),
            ("asked", false),
            ("a word of a later node", false),
        ] {
            let listed = [row("id-gate", "GATE01", Some(returning))];
            assert_eq!(over("gate01", &listed, &none), over_now, "{returning}");
        }
        // One that says only that it ended is over where its
        // machine's node keeps its end, and may come yet where none
        // is kept: a session of another machine, or one ended under
        // ten minutes ago.
        let bare = [row("id-gate", "GATE01", None)];
        assert!(
            over("Gate01", &bare, &ended(&["id-gate"])),
            "its end is kept"
        );
        assert!(!over("gate01", &bare, &none), "no end is kept of it");
        let another = ended(&["id-mirror"]);
        assert!(
            !over("gate01", &bare, &another),
            "another's end was taken for its"
        );
        // A name no session went by is waited on as it was, as is
        // one a session that lives yet goes by.
        assert!(
            !over("mirror", &bare, &ended(&["id-gate"])),
            "no row is its"
        );
        let mut lives = row("id-gate", "GATE01", None);
        lives["state"] = json!("idle");
        assert!(!over("gate01", &[lives], &ended(&["id-gate"])), "it lives");
        // Each session that went by the name counts: one to come
        // keeps the wait, whatever became of the others.
        let (old, new) = (
            row("id-old", "GATE01", None),
            row("id-new", "GATE01", Some("waits")),
        );
        let kept = ended(&["id-old", "id-new"]);
        assert!(
            !over("gate01", &[old.clone(), new], &kept),
            "one is to come"
        );
        let both = [old, row("id-new", "GATE01", Some("let-go"))];
        assert!(over("gate01", &both, &kept), "both ended for good");
        // A session is known too by the address it was first present
        // as, its id's last eight letters, which a sprout's answer
        // gives.
        let sprouted = [row("0193f2aa-7c1e-4b2d-9e11-5a6b7c8d9e0f", "QUEST1", None)];
        let its = ended(&["0193f2aa-7c1e-4b2d-9e11-5a6b7c8d9e0f"]);
        assert!(
            over("7C8D9E0F", &sprouted, &its),
            "its first address isn't its"
        );
    }

    #[test]
    fn a_cell_whose_session_ended_for_good_is_not_waited_on() {
        // Nothing more is told, so a wait that began would end here
        // with nothing held, not stand for ever.
        let (tell, told) = mpsc::channel();
        drop(tell);
        let said = RefCell::new(Vec::new());
        let says = |words: &str| said.borrow_mut().push(words.to_owned());
        let mirror = || {
            Ok(holding(&json!([cell(
                "MIRROR",
                "π - The Mirror Builds - world"
            )])))
        };
        // A portal kept from before a boot, opened again on a cell
        // whose session ended before it: the node holds its end
        // already, so nothing is waited on and nothing said of a wait.
        let listed = || Some(vec![row("id-gate", "GATE01", None)]);
        let gone = (|| Some(ended(&["id-gate"])), listed);
        let ended_now = held((true, Some("gate01")), mirror, &told, says, || {}, gone);
        let why = ended_now.expect_err("a session ended for good was waited on");
        assert_eq!(why.exit, Exit::NotFound);
        assert_eq!(why.what, "gate01's session has ended: nothing to wait for");
        assert_eq!(*said.borrow(), [""; 0], "a wait was said and then ended");
    }

    #[test]
    fn a_wait_ends_as_the_node_says_its_session_ended_for_good() {
        let (tell, told) = mpsc::channel();
        let said = RefCell::new(Vec::new());
        let says = |words: &str| said.borrow_mut().push(words.to_owned());
        let mirror = || {
            Ok(holding(&json!([cell(
                "MIRROR",
                "π - The Mirror Builds - world"
            )])))
        };
        // The session ended under ten minutes ago, so the node keeps
        // no end of it yet: it's waited on, through a cell that moves
        // and a key pressed, until the node says its end.
        // Another name's session waits its turn beside it, which is
        // nothing to list this one's again for.
        let asked = Cell::new(0);
        let listed = || {
            asked.set(asked.get() + 1);
            let beside = row("id-mirror", "MIRROR", Some("waits"));
            Some(vec![row("id-gate", "GATE01", None), beside])
        };
        let retitled = json!({"changed": [cell("MIRROR", "π - The Mirror Built - world")]});
        let end = json!({"key": "end:id-gate", "kind": "end", "session": "id-gate"});
        for heard in [
            Told::Node(Heard::Answer(retitled)),
            Told::Stop,
            Told::Node(Heard::Ends(json!({"changed": [end]}))),
        ] {
            tell.send(heard).expect("it's heard");
        }
        // A wait that heard all this and stood would end here.
        drop(tell);
        let gone = (|| Some(Held::default()), listed);
        let ended_now = held((true, Some("gate01")), mirror, &told, says, || {}, gone);
        let why = ended_now.expect_err("its end was said and it was waited on");
        assert_eq!(why.exit, Exit::NotFound);
        assert_eq!(
            *said.borrow(),
            ["no cell answers to gate01 yet: waiting for it · Ctrl+C leaves"]
        );
        // Listed as the wait began and as its end was said, and not
        // for a cell that moved while none of its name was to come,
        // nor for anything else it heard.
        assert_eq!(asked.get(), 2, "its sessions were listed otherwise");
    }

    #[test]
    fn a_session_the_node_brings_back_is_listed_again_as_a_cell_moves() {
        let retitled = json!({"changed": [cell("MIRROR", "π - The Mirror Built - world")]});
        // How a wait on the gate ends and how often it listed the
        // node's sessions, where a cell moves three times and nothing
        // more is told: the node lists `rows` in turn, the last again.
        let waited = |rows: &[Option<Vec<Value>>]| {
            let (tell, told) = mpsc::channel();
            for _ in 0..3 {
                let moved = Told::Node(Heard::Answer(retitled.clone()));
                tell.send(moved).expect("it's heard");
            }
            drop(tell);
            let asked = Cell::new(0);
            let listed = || {
                asked.set(asked.get() + 1);
                rows[(asked.get() - 1).min(rows.len() - 1)].clone()
            };
            let gone = (|| Some(Held::default()), listed);
            let nothing = || Ok(Held::default());
            let silent = |_: &str| {};
            let ended = held((true, Some("gate01")), nothing, &told, silent, || {}, gone);
            (ended.map(drop).map_err(|why| why.exit), asked.get())
        };
        let waits = Some(vec![row("id-gate", "GATE01", Some("waits"))]);
        // The node didn't list its sessions as the wait began, which
        // says nothing of any; then it says the one of the name
        // waits its turn, and then that it couldn't bring it back,
        // which no end tells: only the list, read as a cell moves.
        let failed = Some(vec![row("id-gate", "GATE01", Some("failed"))]);
        assert_eq!(
            waited(&[None, waits.clone(), failed]),
            (Err(Exit::NotFound), 3),
            "a return refused was waited on, or listed otherwise"
        );
        // Once it says no more of bringing it back, and keeps no end
        // of it yet, only an end can tell more: no cell lists again.
        let bare = Some(vec![row("id-gate", "GATE01", None)]);
        assert_eq!(
            waited(&[waits, bare]),
            (Ok(()), 2),
            "its sessions were listed for cells that could tell nothing"
        );
    }

    #[test]
    fn a_session_to_come_is_waited_on_until_its_cell_is_held() {
        let (tell, told) = mpsc::channel();
        let gate = cell("GATE01", "π - Gate on a Room - core.nix");
        tell.send(Told::Node(Heard::Answer(json!({"changed": [gate]}))))
            .expect("it's heard");
        // After a boot its node says it waits its turn, and keeps
        // the end of the one that went by its name before it.
        let listed = || {
            Some(vec![
                row("id-old", "GATE01", None),
                row("id-gate", "GATE01", Some("waits")),
            ])
        };
        let gone = (|| Some(ended(&["id-old"])), listed);
        let nothing = || Ok(Held::default());
        let ended_now = held(
            (true, Some("gate01")),
            nothing,
            &told,
            |_: &str| {},
            || {},
            gone,
        );
        assert!(
            ended_now.is_ok_and(|held| there(&held, Some("gate01"))),
            "the gate is held"
        );
    }

    /// A show asked of it from outside, with where its answer is
    /// waited for.
    fn show(address: &str) -> (Asked, mpsc::Receiver<Result<Came, Refusal>>) {
        let (answer, answered) = mpsc::channel();
        let asked = Asked {
            address: address.to_owned(),
            by: Some(7),
            at: Instant::now(),
            answer,
        };
        (asked, answered)
    }

    /// What a caller whose show was let go finds where its answer
    /// was to come: nothing, and nobody left to say anything.
    const LET_GO: Result<Result<Came, Refusal>, TryRecvError> = Err(TryRecvError::Disconnected);

    /// A show asked of it while it waits is answered where it is
    /// heard, before anything else is: one of the very cell it
    /// waits for is told that cell is opening here, whether or not
    /// it ever comes and whatever the case of its letters, and any
    /// other is let go, so its caller asks elsewhere at once.
    #[test]
    fn a_show_asked_while_it_waits_is_answered_where_it_is_heard_and_none_is_kept() {
        let wait = Wait::begun(true, Some("gate01"));
        let (asked, answered) = show("GATE01");
        assert!(wait.hears(asked).is_none(), "its own cell was kept");
        let said = answered.try_recv();
        assert_eq!(said, Ok(Ok(Came::Opening)), "a show of the cell waited for");
        let (asked, answered) = show("MIRROR");
        assert!(wait.hears(asked).is_none(), "another cell was kept");
        assert_eq!(answered.try_recv(), LET_GO, "a show of another cell");
    }

    /// One that waits for whichever session comes names no cell to
    /// say is opening, and one started on a cell's name can't tell
    /// which address that will be: each lets every show go.
    #[test]
    fn a_wait_that_names_no_address_lets_every_show_go() {
        for named in [None, Some("gate")] {
            let wait = Wait::begun(true, named);
            let (asked, answered) = show("GATE01");
            assert!(wait.hears(asked).is_none(), "{named:?}: it was kept");
            assert_eq!(answered.try_recv(), LET_GO, "a wait for {named:?}");
        }
    }

    /// A show heard once the wait is over, or by a portal that
    /// never waited, is handed back unanswered: its window's.
    #[test]
    fn a_show_asked_once_the_wait_is_over_is_its_windows_to_answer() {
        let waited = Wait::begun(true, Some("GATE01"));
        waited.over();
        for wait in [waited, Wait::begun(false, Some("GATE01"))] {
            let (asked, answered) = show("GATE01");
            let handed = wait.hears(asked);
            let address = handed.as_ref().map(|asked| asked.address.as_str());
            assert_eq!(address, Some("GATE01"), "it wasn't handed on");
            let unsaid = Err(TryRecvError::Empty);
            assert_eq!(answered.try_recv(), unsaid, "the wait answered it");
        }
    }

    /// The wait's own thread hears no show: one told to it all the
    /// same is let go, and the wait goes on to its cell.
    #[test]
    fn a_show_told_to_the_waits_own_thread_is_let_go_and_the_wait_goes_on() {
        let (tell, told) = mpsc::channel();
        let (asked, answered) = show("GATE01");
        let gate = cell("GATE01", "π - Gate on a Room - core.nix");
        let came = Told::Node(Heard::Answer(json!({"changed": [gate]})));
        for heard in [Told::Outside(crate::door::Outside::Show(asked)), came] {
            tell.send(heard).expect("it's heard");
        }
        let nothing = || Ok(Held::default());
        let named = (true, Some("GATE01"));
        let ended = held(named, nothing, &told, |_: &str| {}, || {}, untold());
        assert!(ended.is_ok(), "its cell came and the wait went on");
        assert_eq!(answered.try_recv(), LET_GO, "what its caller was told");
    }
}

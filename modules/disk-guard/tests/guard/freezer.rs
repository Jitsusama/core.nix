use disk_guard::desktop::patient;
use disk_guard::dial::Dialler;
use disk_guard::freezer::{COMMAND_PATIENCES, Freeze, Freezer, Session, thaw_all, thaw_by};
use std::collections::BTreeMap;
use std::os::unix::net::UnixStream;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;
use test_pace::Timed;
use zbus::blocking::Connection;
use zbus::blocking::connection::Builder;
use zbus::zvariant::{OwnedObjectPath, OwnedValue};

/// What the fake manager was asked, the units it has, each unit's freezer
/// state, how many freezes it fails, then refuses as under way, then
/// cancels, before one holds, how many thaws it refuses, and a thaw it
/// holds unanswered until the test lets go.
#[derive(Clone, Default)]
struct Told {
    calls: Arc<Mutex<Vec<String>>>,
    known: Arc<Mutex<Vec<&'static str>>>,
    units: Arc<Mutex<BTreeMap<String, &'static str>>>,
    fails: Arc<Mutex<u32>>,
    busy: Arc<Mutex<u32>>,
    cancels: Arc<Mutex<u32>>,
    thaws_refused: Arc<Mutex<u32>>,
    thaw_held: Arc<Mutex<Option<mpsc::Receiver<()>>>>,
}

/// A freeze refused, named as systemd names it.
#[derive(Debug, zbus::DBusError)]
#[zbus(prefix = "org.freedesktop.systemd1")]
enum Refused {
    #[zbus(error)]
    ZBus(zbus::Error),
    /// A freeze the scope's cgroup events undid.
    FreezeCancelled(String),
    /// Any failure but a cancel, such as a unit gone.
    NoSuchUnit(String),
    /// A freeze asked for while one is still under way, as when the
    /// first outlasted the guard's patience.
    UnitBusy(String),
}

/// Takes one from `count`, saying whether there was one to take.
fn took(count: &Mutex<u32>) -> bool {
    let mut count = count.lock().unwrap();
    let had = *count > 0;
    *count = count.saturating_sub(1);
    had
}

impl Told {
    fn calls(&self) -> Vec<String> {
        self.calls.lock().unwrap().clone()
    }
}

fn unit_path(name: &str) -> OwnedObjectPath {
    let escaped: String = name
        .bytes()
        .map(|byte| match byte {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' => (byte as char).to_string(),
            other => format!("_{other:02x}"),
        })
        .collect();
    OwnedObjectPath::try_from(format!("/org/freedesktop/systemd1/unit/{escaped}")).unwrap()
}

struct Manager(Told);

type Listed = (
    String,
    String,
    String,
    String,
    String,
    String,
    OwnedObjectPath,
    u32,
    String,
    OwnedObjectPath,
);

#[zbus::interface(name = "org.freedesktop.systemd1.Manager")]
impl Manager {
    fn start_transient_unit(
        &self,
        name: String,
        mode: &str,
        properties: Vec<(String, OwnedValue)>,
        aux: Vec<(String, Vec<(String, OwnedValue)>)>,
    ) -> OwnedObjectPath {
        // The guard asks for no auxiliary units.
        drop(aux);
        let pids = properties
            .into_iter()
            .find(|(key, _)| key == "PIDs")
            .map(|(_, value)| Vec::<u32>::try_from(value).unwrap());
        self.0
            .calls
            .lock()
            .unwrap()
            .push(format!("start {name} {mode} {pids:?}"));
        self.0.units.lock().unwrap().insert(name, "running");
        OwnedObjectPath::try_from("/org/freedesktop/systemd1/job/1").unwrap()
    }

    fn freeze_unit(&self, name: String) -> Result<(), Refused> {
        self.0.calls.lock().unwrap().push(format!("freeze {name}"));
        if took(&self.0.fails) {
            return Err(Refused::NoSuchUnit(format!("Unit {name} not loaded.")));
        }
        if took(&self.0.busy) {
            self.0.units.lock().unwrap().insert(name, "freezing");
            let still = "Previously requested freezer operation for unit is still in progress";
            return Err(Refused::UnitBusy(still.to_owned()));
        }
        if took(&self.0.cancels) {
            let aborted = "Freeze operation aborted".to_owned();
            return Err(Refused::FreezeCancelled(aborted));
        }
        self.0.units.lock().unwrap().insert(name, "frozen");
        Ok(())
    }

    fn thaw_unit(&self, name: String) -> Result<(), Refused> {
        self.0.calls.lock().unwrap().push(format!("thaw {name}"));
        if took(&self.0.thaws_refused) {
            return Err(Refused::NoSuchUnit(format!("Unit {name} not loaded.")));
        }
        let held = self.0.thaw_held.lock().unwrap().take();
        if let Some(held) = held {
            // Unanswered until the test drops its end, so its patience runs
            // out first however loaded the machine, rather than racing a
            // sleep against it; and answered after half a minute whatever
            // the test does, so a guard that lost its patience fails the
            // test rather than hanging it.
            let _ = held.recv_timeout(HELD_AT_MOST);
        }
        self.0.units.lock().unwrap().insert(name, "running");
        Ok(())
    }

    /// A unit's path, or for one it doesn't have the refusal systemd gives,
    /// or for `BUSY` another.
    fn get_unit(&self, name: &str) -> Result<OwnedObjectPath, Refused> {
        if name == BUSY {
            return Err(Refused::UnitBusy(format!("Unit {name} is busy.")));
        }
        let known = self.0.known.lock().unwrap();
        if !known.contains(&name) {
            return Err(Refused::NoSuchUnit(format!("Unit {name} not loaded.")));
        }
        Ok(unit_path(name))
    }

    #[expect(
        clippy::needless_pass_by_value,
        reason = "zbus hands each argument over by value, and a list can't borrow from a message"
    )]
    fn list_units_by_patterns(&self, states: Vec<String>, patterns: Vec<&str>) -> Vec<Listed> {
        // Every unit is listed, whatever its state.
        drop(states);
        assert_eq!(patterns, ["disk-guard-freeze-*.scope"]);
        let units = self.0.units.lock().unwrap();
        units
            .keys()
            .map(|name| {
                let path = unit_path(name);
                let job = OwnedObjectPath::try_from("/").unwrap();
                let none = String::new;
                (
                    name.clone(),
                    none(),
                    none(),
                    none(),
                    none(),
                    none(),
                    path,
                    0,
                    none(),
                    job,
                )
            })
            .collect()
    }
}

struct Unit {
    name: &'static str,
    told: Told,
}

#[zbus::interface(name = "org.freedesktop.systemd1.Unit")]
impl Unit {
    #[zbus(property)]
    fn freezer_state(&self) -> String {
        self.told
            .units
            .lock()
            .unwrap()
            .get(self.name)
            .copied()
            .unwrap_or("running")
            .to_owned()
    }

    #[zbus(property)]
    #[expect(
        clippy::unused_self,
        reason = "zbus serves a property on its object, and every unit here is active"
    )]
    fn active_state(&self) -> String {
        "active".to_owned()
    }
}

/// The longest the fake holds a call the test holds, far past the
/// guard's patience.
const HELD_AT_MOST: Duration = Duration::from_secs(30);

/// The longest a call waiting on a held dial takes on an idle host: the
/// guard's patience of 2 s, and a second for the rest of the call. A dial
/// waited on without bound takes the fake's hold, which a busy host's
/// bound is held short of.
const HELD_CALL: Duration = Duration::from_secs(3);

/// A freezer talking to a fake manager that knows `units` by name.
fn freezer(units: &[&'static str]) -> (Freezer, Told) {
    let (connection, told) = manager(units);
    (Freezer::new(connection), told)
}

/// A connection to a fake manager that knows `units` by name.
fn manager(units: &[&'static str]) -> (Connection, Told) {
    let told = Told::default();
    told.known.lock().unwrap().extend(units);
    let (ours, theirs) = UnixStream::pair().unwrap();
    let serving = told.clone();
    let units: Vec<&'static str> = units.to_vec();
    let server = std::thread::spawn(move || {
        let mut builder = Builder::async_io_unix_stream(theirs)
            .server(zbus::Guid::generate())
            .unwrap()
            .p2p()
            .serve_at("/org/freedesktop/systemd1", Manager(serving.clone()))
            .unwrap();
        for name in units {
            let unit = Unit {
                name,
                told: serving.clone(),
            };
            builder = builder.serve_at(unit_path(name), unit).unwrap();
        }
        builder.build().unwrap()
    });
    let client = patient(Builder::async_io_unix_stream(ours).p2p()).unwrap();
    std::mem::forget(server.join().unwrap());
    (client, told)
}

const UNIT: &str = "disk-guard-freeze-10.scope";

/// What a test's session says when it connects afresh.
const REDIAL: &str = "dialled afresh";

/// Connects a test's session afresh by refusing to, saying so, so a
/// session over a fake manager never reaches the account's real one.
fn no_redial() -> zbus::Result<Connection> {
    Err(zbus::Error::Failure(REDIAL.to_owned()))
}

/// A dial's failure, saying `why`.
fn failure(why: &str) -> zbus::Error {
    zbus::Error::Failure(why.to_owned())
}

/// What a dial says when it is dialled and a test expects none.
fn refusal() -> zbus::Error {
    failure("dialled again")
}

/// A dial that refuses, as one dialled when a test expects none.
fn refused() -> zbus::Result<Connection> {
    Err(refusal())
}

/// How a test's session dials.
type Dial = Box<dyn Fn() -> zbus::Result<Connection> + Send + Sync>;

/// A dial that gives `connection` once and refuses after.
fn once(connection: Connection) -> Dial {
    let given = Mutex::new(Some(connection));
    Box::new(move || given.lock().unwrap().take().ok_or_else(refusal))
}

/// A dial as a bus that takes the socket but answers nothing until the
/// test drops the other end of `held`; its first dial then answers
/// `first`, and every later one as `then` does. With a count of its
/// dials, each test's own, so no two tests share one, and word as its
/// first dial answers, so a test makes the call that takes it up once
/// that answer is on its way, rather than calling until one does.
fn held_dial(
    held: mpsc::Receiver<()>,
    first: zbus::Result<Connection>,
    then: impl Fn() -> zbus::Result<Connection> + Send + Sync + 'static,
) -> (Dial, Arc<AtomicU32>, mpsc::Receiver<()>) {
    let dials = Arc::new(AtomicU32::new(0));
    let counted = Arc::clone(&dials);
    let (answering, answered) = mpsc::channel();
    let waiting = Mutex::new(Some((held, first, answering)));
    let dial: Dial = Box::new(move || {
        counted.fetch_add(1, Ordering::SeqCst);
        let Some((held, first, answering)) = waiting.lock().unwrap().take() else {
            return then();
        };
        let _ = held.recv_timeout(HELD_AT_MOST);
        let _ = answering.send(());
        first
    });
    (dial, dials, answered)
}

/// Waits for a held dial the test let go to answer. What is left is the
/// moment between its answer and its thread's handing it on, which the
/// call that takes it up waits on within its patience.
fn let_go(answered: &mpsc::Receiver<()>) {
    let heard = answered.recv_timeout(HELD_AT_MOST);
    heard.expect("a dial let go never answered");
}

/// What `session` says of `UNIT`, asked in a call judged against
/// `HELD_CALL`, short of the fake's hold.
fn held_call(session: &mut Session) -> Result<bool, String> {
    let timed = Timed::start().short_of(HELD_AT_MOST);
    let answer = session.frozen(UNIT);
    assert!(
        timed.within(HELD_CALL),
        "a dial waited past its patience: {}",
        timed.said(HELD_CALL)
    );
    answer
}

/// A unit the fake manager refuses to look up for a reason but its being
/// gone.
const BUSY: &str = "disk-guard-freeze-98.scope";

#[test]
fn a_unit_systemd_no_longer_has_is_not_frozen_and_any_other_refusal_says_nothing() {
    // The guard lets go of a frozen writer whose scope systemd collected,
    // as when it was killed, and keeps one systemd won't answer for.
    let (freezer, _) = freezer(&[UNIT]);
    let gone = freezer.frozen("disk-guard-freeze-99.scope");
    let gone = gone.expect("a unit gone said nothing");
    assert!(!gone, "a unit gone is frozen");
    let busy = freezer.frozen(BUSY);
    assert!(busy.is_err(), "a refusal taken for an answer: {busy:?}");
}

#[test]
fn a_writer_and_its_descendants_are_frozen_in_a_scope_of_their_own() {
    let (freezer, told) = freezer(&[UNIT]);
    freezer
        .freeze(UNIT, &[10, 11, 12], "dd, filling /")
        .unwrap();
    assert_eq!(
        told.calls(),
        [
            format!("start {UNIT} fail Some([10, 11, 12])"),
            format!("freeze {UNIT}")
        ]
    );
    assert!(
        freezer.frozen(UNIT).unwrap(),
        "the scope is neither frozen nor freezing"
    );
    assert_eq!(freezer.ours().unwrap(), [UNIT]);
}

#[test]
fn a_freeze_systemd_cancels_is_asked_for_again() {
    let (freezer, told) = freezer(&[UNIT]);
    *told.cancels.lock().unwrap() = 1;
    freezer.freeze(UNIT, &[10], "dd, filling /").unwrap();
    let start = format!("start {UNIT} fail Some([10])");
    let freeze = format!("freeze {UNIT}");
    assert_eq!(told.calls(), [start, freeze.clone(), freeze]);
    assert!(freezer.frozen(UNIT).unwrap(), "the scope is left running");
}

#[test]
fn a_freeze_given_up_on_is_thawed_and_then_frozen_in_place() {
    let (freezer, told) = freezer(&[UNIT]);
    // More than the guard ever asks.
    *told.cancels.lock().unwrap() = 99;
    let given_up = freezer.freeze(UNIT, &[10], "dd, filling /");
    let why = given_up.expect_err("a freeze cancelled every time held");
    let why = why.to_string();
    assert!(why.contains("FreezeCancelled"), "not the cancel: {why}");
    let calls = told.calls();
    let thaw = format!("thaw {UNIT}");
    assert_eq!(calls.last(), Some(&thaw), "not thawed once given up on");
    let asked = |call: &&String| call.starts_with("freeze");
    let tries = calls.iter().filter(asked).count();
    assert_eq!(tries, 3, "a cancel wasn't asked thrice: {calls:?}");
    assert!(!freezer.frozen(UNIT).unwrap(), "given up on, it's frozen");
    *told.cancels.lock().unwrap() = 0;
    freezer.freeze_in_place(UNIT).unwrap();
    assert_eq!(told.calls()[calls.len()..], [format!("freeze {UNIT}")]);
    assert!(freezer.frozen(UNIT).unwrap(), "the scope is left running");
}

#[test]
fn a_failure_but_a_cancel_is_not_asked_again_and_is_thawed() {
    let (freezer, told) = freezer(&[UNIT]);
    *told.fails.lock().unwrap() = 1;
    let failed = freezer.freeze(UNIT, &[10], "dd, filling /");
    assert!(failed.is_err(), "a failed freeze held");
    let start = format!("start {UNIT} fail Some([10])");
    let calls = [start, format!("freeze {UNIT}"), format!("thaw {UNIT}")];
    assert_eq!(told.calls(), calls);
}

#[test]
fn a_freeze_still_under_way_counts_as_frozen_and_is_not_thawed() {
    let (freezer, told) = freezer(&[UNIT]);
    *told.busy.lock().unwrap() = 1;
    let under_way = freezer.freeze(UNIT, &[10], "dd, filling /");
    under_way.expect("a freeze under way was called failed");
    let start = format!("start {UNIT} fail Some([10])");
    assert_eq!(told.calls(), [start, format!("freeze {UNIT}")]);
    assert!(freezer.frozen(UNIT).unwrap(), "the freeze under way undone");
}

#[test]
fn a_thaw_refused_by_reply_is_said_so_and_keeps_the_connection() {
    // A refusal waited less than the guard's patience, so it spends no
    // wait; and as the connection carries answers, the call after it is
    // made on it rather than on a session bus dialled afresh.
    let (freezer, told) = freezer(&[UNIT]);
    let mut session = Session::over(freezer, no_redial);
    told.units.lock().unwrap().insert(UNIT.to_owned(), "frozen");
    *told.thaws_refused.lock().unwrap() = 1;
    let refused = session.thaw(UNIT);
    assert!(refused.is_err(), "a refused thaw held");
    assert!(session.replied(), "a refusal read as a wait");
    // Only the fake manager has it, and has it frozen.
    let frozen = session.frozen(UNIT).expect("asked off the connection kept");
    assert!(frozen, "asked of a manager but the one kept");
    assert!(!session.replied(), "an answer read as a refusal");
    assert_eq!(told.calls(), [format!("thaw {UNIT}")]);
}

#[test]
fn a_thaw_that_outlasts_the_patience_is_no_reply_and_drops_the_connection() {
    // One that ran out its patience may have waited it out, so the step
    // counts it as a wait; and as the connection may be gone stale, the
    // call after it connects afresh.
    let (freezer, told) = freezer(&[UNIT]);
    let mut session = Session::over(freezer, no_redial);
    let (release, held) = mpsc::channel();
    *told.thaw_held.lock().unwrap() = Some(held);
    let late = session.thaw(UNIT);
    let why = late.expect_err("a thaw past its patience held");
    assert!(why.contains("timed out"), "not the patience run out: {why}");
    assert!(!session.replied(), "a wait read as a refusal");
    let after = session.frozen(UNIT);
    let why = after.expect_err("asked off a connection past its patience");
    assert!(why.contains(REDIAL), "the connection kept: {why}");
    drop(release);
}

#[test]
fn a_dial_that_outlasts_the_patience_is_waited_on_and_a_later_call_takes_it_up() {
    // A bus that takes the socket but doesn't answer holds the call no
    // longer than its patience; the call after it waits on the same
    // dial rather than dialling again, and once that dial answers, the
    // next call takes its connection up, the one every call after is
    // made on.
    let (connection, told) = manager(&[UNIT]);
    told.units.lock().unwrap().insert(UNIT.to_owned(), "frozen");
    let (release, held) = mpsc::channel();
    let (dial, dialled, answered) = held_dial(held, Ok(connection), refused);
    let mut session = Session::by(dial);
    let late = held_call(&mut session);
    let why = late.expect_err("a dial past its patience connected");
    assert!(why.contains("its patience"), "not its patience: {why}");
    let later = held_call(&mut session);
    let why = later.expect_err("a dial still held connected");
    assert!(why.contains("its patience"), "not waited on: {why}");
    let dials = dialled.load(Ordering::SeqCst);
    assert_eq!(dials, 1, "dialled while one was under way");
    drop(release);
    let_go(&answered);
    let frozen = session.frozen(UNIT).expect("the late dial not taken up");
    assert!(frozen, "asked of a manager but the one dialled");
    let again = session.frozen(UNIT).expect("its connection not kept");
    assert!(again, "asked again of a manager but the one dialled");
    let dials = dialled.load(Ordering::SeqCst);
    assert_eq!(dials, 1, "dialled once one had answered");
}

#[test]
fn a_kept_dial_that_failed_is_dialled_afresh_by_the_call_that_takes_it_up() {
    // A dial that fails once nobody waits on it, as a bus killed while
    // it held one, says nothing of the bus by the next call, which dials
    // afresh within its patience rather than fail by the old error, or
    // by its patience without dialling.
    let (connection, told) = manager(&[UNIT]);
    told.units.lock().unwrap().insert(UNIT.to_owned(), "frozen");
    let (release, held) = mpsc::channel();
    let went = Err(failure("the bus went"));
    let (dial, dialled, answered) = held_dial(held, went, once(connection));
    let mut session = Session::by(dial);
    let late = held_call(&mut session);
    let why = late.expect_err("a dial past its patience connected");
    assert!(why.contains("its patience"), "not its patience: {why}");
    drop(release);
    let_go(&answered);
    let taken = session.frozen(UNIT);
    let frozen = taken.expect("not dialled afresh by the call");
    assert!(frozen, "asked of a manager but the one dialled");
    let dials = dialled.load(Ordering::SeqCst);
    assert_eq!(dials, 2, "not dialled afresh once");
}

#[test]
fn a_kept_dial_that_failed_is_named_when_the_fresh_one_outlasts_the_patience_too() {
    // The kept dial's failure may be the only word of why the bus won't
    // connect, so a fresh dial that is held too says it, within the
    // patience of the call that dialled it.
    let (release, held) = mpsc::channel();
    let (still, stays) = mpsc::channel();
    let (fresh, freshly, _) = held_dial(stays, Err(failure("still held")), refused);
    let went = Err(failure("the bus went"));
    let (dial, dialled, answered) = held_dial(held, went, fresh);
    let mut session = Session::by(dial);
    let late = held_call(&mut session);
    let why = late.expect_err("a dial past its patience connected");
    assert!(why.contains("its patience"), "not its patience: {why}");
    drop(release);
    let_go(&answered);
    let answer = held_call(&mut session);
    let why = answer.expect_err("a fresh dial still held connected");
    let named = "within its patience; the dial before it failed: the bus went";
    assert!(why.ends_with(named), "the failure not named: {why}");
    // The fresh dial still held is the same condition, said the same
    // way, so what tells a reason once until it changes tells it once.
    let again = held_call(&mut session);
    let said = again.expect_err("a fresh dial still held connected");
    assert_eq!(said, why, "one condition said two ways");
    let dials = dialled.load(Ordering::SeqCst);
    assert_eq!(dials, 2, "not dialled afresh once");
    let fresh_dials = freshly.load(Ordering::SeqCst);
    assert_eq!(fresh_dials, 1, "the fresh dial not the one held");
    drop(still);
}

#[test]
fn thawing_all_thaws_every_scope_the_guard_made_and_says_which() {
    let other = "disk-guard-freeze-20.scope";
    let (freezer, told) = freezer(&[UNIT, other]);
    freezer.freeze(UNIT, &[10], "dd, filling /").unwrap();
    freezer.freeze(other, &[20], "cp, filling /").unwrap();
    assert_eq!(thaw_all(&freezer).unwrap(), [UNIT, other]);
    let calls = told.calls();
    assert!(calls.contains(&format!("thaw {UNIT}")), "{calls:?}");
    assert!(calls.contains(&format!("thaw {other}")), "{calls:?}");
}

#[test]
fn a_dial_that_failed_at_once_is_named_when_the_next_outlasts_the_patience() {
    // The dial before is the last that failed, whether it was kept or
    // failed within its call, so its word is the one said.
    let (still, stays) = mpsc::channel();
    let (held, holds, _) = held_dial(stays, Err(failure("still held")), refused);
    let (gone, _) = failing();
    let first = Mutex::new(Some(gone));
    let dial = move || {
        let gone = first.lock().unwrap().take();
        if let Some(gone) = gone {
            gone()
        } else {
            held()
        }
    };
    let mut session = Session::by(dial);
    let gone = session.frozen(UNIT).expect_err("a bus gone connected");
    assert!(gone.contains("the bus went"), "not why it failed: {gone}");
    let late = held_call(&mut session);
    let why = late.expect_err("a dial past its patience connected");
    let named = "within its patience; the dial before it failed: the bus went";
    assert!(why.ends_with(named), "the failure not named: {why}");
    let dials = holds.load(Ordering::SeqCst);
    assert_eq!(dials, 1, "the held dial not dialled once");
    drop(still);
}

/// What a dial says that ended without an answer, as only a panic in it
/// ends one.
const ENDED: &str = "the session bus's dial ended without an answer";

/// What a dial outlasting its patience says after one ended so.
const ENDED_BEFORE: &str = "within its patience; the dial before it ended without an answer";

#[test]
fn a_dial_that_ends_without_an_answer_says_so_and_is_named_after() {
    let (still, stays) = mpsc::channel();
    let (held, holds, _) = held_dial(stays, Err(failure("still held")), refused);
    let first = AtomicBool::new(true);
    let dial = move || {
        let once = first.swap(false, Ordering::SeqCst);
        assert!(!once, "a dial that ends without an answer");
        held()
    };
    let mut session = Session::by(dial);
    let ended = session.frozen(UNIT);
    let why = ended.expect_err("a dial that ended connected");
    assert!(why.ends_with(ENDED), "not said to have ended: {why}");
    let late = held_call(&mut session);
    let why = late.expect_err("a dial past its patience connected");
    assert!(why.ends_with(ENDED_BEFORE), "the end not named: {why}");
    let dials = holds.load(Ordering::SeqCst);
    assert_eq!(dials, 1, "the held dial not dialled once");
    drop(still);
}

#[test]
fn a_kept_dial_that_ends_without_an_answer_is_named_after() {
    // A kept dial that ended says nothing of the bus now, so a fresh one
    // is dialled, and the end named when that one is held too.
    let (release, held) = mpsc::channel::<()>();
    let (answering, answered) = mpsc::channel();
    let (still, stays) = mpsc::channel();
    let (fresh, freshly, _) = held_dial(stays, Err(failure("still held")), refused);
    let waiting = Mutex::new(Some((held, answering)));
    let dial = move || {
        let Some((held, answering)) = waiting.lock().unwrap().take() else {
            return fresh();
        };
        let _ = held.recv_timeout(HELD_AT_MOST);
        let _ = answering.send(());
        panic!("a kept dial that ends without an answer");
    };
    let mut session = Session::by(dial);
    let late = held_call(&mut session);
    let why = late.expect_err("a dial past its patience connected");
    assert!(why.contains("its patience"), "not its patience: {why}");
    drop(release);
    let_go(&answered);
    let late = held_call(&mut session);
    let why = late.expect_err("a fresh dial still held connected");
    assert!(why.ends_with(ENDED_BEFORE), "the end not named: {why}");
    let dials = freshly.load(Ordering::SeqCst);
    assert_eq!(dials, 1, "not dialled afresh once");
    drop(still);
}

/// How long a slow bus takes to answer its dial: past the guard's
/// patience, and short of a command's patiences by more than a busy
/// host's lateness.
const SLOW_DIAL: Duration = Duration::from_secs(3);

#[test]
fn a_thaw_waits_on_a_bus_slower_than_one_patience() {
    // Nothing takes up a dial a command gave up on, so a command waits
    // on its one dial a few patiences, and a bus slow to shake hands on a
    // nearly full machine still thaws.
    let (connection, told) = manager(&[UNIT]);
    told.units.lock().unwrap().insert(UNIT.to_owned(), "frozen");
    let answers = once(connection);
    let slow = move || {
        std::thread::sleep(SLOW_DIAL);
        answers()
    };
    let thawed = thaw_by(slow).expect("a bus slower than a patience not waited on");
    assert_eq!(thawed, [UNIT]);
    assert_eq!(told.calls(), [format!("thaw {UNIT}")]);
}

#[test]
fn a_thaw_whose_dial_fails_at_once_says_why_without_dialling_again() {
    let (dial, dialled) = failing();
    let why = thaw_by(dial).expect_err("a dial that failed connected");
    let said = "the session bus's dial failed: the bus went";
    assert!(why.ends_with(said), "not why it failed: {why}");
    let dials = dialled.load(Ordering::SeqCst);
    assert_eq!(dials, 1, "a failed dial dialled again");
}

#[test]
fn a_thaw_dials_afresh_a_bus_whose_kept_dial_failed() {
    // A kept dial's failure may be past, on a bus since come back, so a
    // command dials afresh as the daemon's next call would. Its dial is
    // held past a patience, rather than slept, so it is kept however late
    // a busy host wakes the test, then let go to fail.
    let (connection, told) = manager(&[UNIT]);
    told.units.lock().unwrap().insert(UNIT.to_owned(), "frozen");
    let (still, stays) = mpsc::channel::<()>();
    let (held, _, answered) = held_dial(stays, Err(failure("the bus went")), once(connection));
    let mut dialler = Dialler::new("the session bus", held);
    assert!(dialler.connect().is_err(), "a held dial connected");
    drop(still);
    let_go(&answered);
    let connected = dialler.connect_within(COMMAND_PATIENCES);
    let connection = connected.expect("a bus back after a slow failure not dialled");
    let thawed = thaw_all(&Freezer::new(connection)).unwrap();
    assert_eq!(thawed, [UNIT]);
}

#[test]
fn a_command_gives_up_on_a_dial_held_past_its_patiences() {
    let (still, stays) = mpsc::channel();
    let (held, holds, _) = held_dial(stays, Err(failure("still held")), refused);
    let mut dialler = Dialler::new("the session bus", held);
    let Err(why) = dialler.connect_within(2) else {
        panic!("a dial held past its patiences connected");
    };
    let said = "the session bus didn't connect within 2 patiences of 2 s";
    assert_eq!(why, said, "not given up on as held");
    let dials = holds.load(Ordering::SeqCst);
    assert_eq!(dials, 1, "a dial under way dialled again");
    drop(still);
}

/// A thaw's five patiences of two seconds, which a busy host only adds to.
const THAW_PATIENCES: Duration = Duration::from_secs(10);

#[test]
fn a_thaw_gives_up_on_a_dial_held_past_its_five_patiences() {
    let (still, stays) = mpsc::channel();
    let (held, holds, _) = held_dial(stays, Err(failure("still held")), refused);
    let timed = Timed::start().short_of(HELD_AT_MOST);
    let Err(why) = thaw_by(held) else {
        panic!("a thaw over a held dial thawed");
    };
    let said = "the session bus didn't connect within 5 patiences of 2 s";
    assert_eq!(why, said, "not given up on after five patiences");
    let waited = timed.elapsed();
    assert!(waited >= THAW_PATIENCES, "given up early: {waited:?}");
    let room = THAW_PATIENCES + HELD_CALL;
    assert!(timed.within(room), "given up late: {}", timed.said(room));
    let dials = holds.load(Ordering::SeqCst);
    assert_eq!(dials, 1, "a dial under way dialled again");
    drop(still);
}

#[test]
fn a_connect_forgets_the_failure_before_it() {
    let (still, stays) = mpsc::channel();
    let (held, _, _) = held_dial(stays, Err(failure("still held")), refused);
    let given = once(manager(&[UNIT]).0);
    let count = AtomicU32::new(0);
    let dial = move || match count.fetch_add(1, Ordering::SeqCst) {
        0 => Err(failure("the bus went")),
        1 => given(),
        _ => held(),
    };
    let mut dialler = Dialler::new("the session bus", dial);
    assert!(dialler.connect().is_err(), "a bus gone connected");
    assert!(dialler.connect().is_ok(), "a bus back didn't connect");
    let Err(why) = dialler.connect() else {
        panic!("a dial held past its patience connected");
    };
    let said = "the session bus didn't connect within its patience";
    assert_eq!(why, said, "a failure from before a connect named");
    drop(still);
}

/// A dial that fails at once, as a bus gone would, with a count of its
/// dials.
fn failing() -> (Dial, Arc<AtomicU32>) {
    let dials = Arc::new(AtomicU32::new(0));
    let counted = Arc::clone(&dials);
    let dial: Dial = Box::new(move || {
        counted.fetch_add(1, Ordering::SeqCst);
        Err(failure("the bus went"))
    });
    (dial, dials)
}

#[test]
fn a_thawed_scope_runs_again() {
    let (freezer, told) = freezer(&[UNIT]);
    freezer.freeze(UNIT, &[10], "dd, filling /").unwrap();
    freezer.thaw(UNIT).unwrap();
    assert_eq!(told.calls().last().unwrap(), &format!("thaw {UNIT}"));
    assert!(
        !freezer.frozen(UNIT).unwrap(),
        "the thawed scope is frozen or freezing"
    );
}

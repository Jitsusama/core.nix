//! Which session a hold is for, through the worker socket as a
//! worker machine's node serves it: what a held program asks and says
//! there gives its hold no session the hold is not for, by the
//! command it named for its hold, by a turn asked for that command's
//! session, by a presence said before the node looked, or at the
//! first look of all.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde_json::{Value, json};

use super::super::leases::gone;
use super::super::reads::{client_of, worker_below};
use super::super::{Client, own_uid, presence};
use super::{records, runs_below};
use crate::carry::through;
use crate::node::Shared;
use crate::node::ended::{every, sessions_held};
use crate::node::tests::{P4242, P4343};
use crate::store::Store;
use crate::store::memory::Memory;

/// The id of a session begun `ago` before now, as pi mints one.
pub(super) fn minted(ago: jiff::SignedDuration, mark: u8) -> String {
    let at = (jiff::Timestamp::now() - ago).as_millisecond();
    crate::fork::new_id(u64::try_from(at).expect("after 1970"), [mark; 10])
}

/// One begun three days ago, and one begun this minute.
fn old(mark: u8) -> String {
    minted(jiff::SignedDuration::from_hours(72), mark)
}
fn fresh(mark: u8) -> String {
    minted(jiff::SignedDuration::from_secs(5), mark)
}

/// A time `days` before now, as a line of the ends says one.
fn seen(days: i64) -> String {
    (jiff::Timestamp::now() - jiff::SignedDuration::from_hours(24 * days)).to_string()
}

/// The line the ends keep of a session that left for kestrel a day
/// ago.
fn left_for_kestrel(session: &str) -> Value {
    json!({"session": session, "since": seen(1), "at": seen(1), "until": seen(1),
           "to": "kestrel"})
}

/// A worker machine's node in `dir`, this process below `program`,
/// whose record of every end began nine days ago and keeps `lines`,
/// and which reads the sessions held `dir` keeps, none unless a case
/// laid them; with the file it keeps the ends in. It has not looked.
pub(super) fn worker_machine_keeping(
    dir: &Path,
    program: Option<u32>,
    lines: &[Value],
) -> (Shared<Memory>, PathBuf) {
    let mut machine = worker_below(dir, Some("\"fence\""), program);
    machine.launches_as = Some(own_uid());
    machine.carries = dir.join("carries.jsonl");
    let file = dir.join("ends-work.jsonl");
    let mut kept = vec![json!({"began": seen(9)}).to_string()];
    kept.extend(lines.iter().map(Value::to_string));
    fs::write(&file, kept.join("\n") + "\n").expect("the ends are laid");
    machine.ends = Arc::new(every::kept_in(&file));
    machine.in_holds = Arc::new(sessions_held::kept_in(&dir.join("seats-work.jsonl")));
    (machine, file)
}

/// Has `machine` read its sessions and look at them as it does each
/// minute.
pub(super) fn looks(machine: &Shared<Memory>) {
    machine.read_sessions();
    machine.tell_idle();
}

/// The line the file of ends keeps of `session`, if any.
pub(super) fn line_of(file: &Path, session: &str) -> Option<Value> {
    let kept = fs::read_to_string(file).expect("the file");
    (kept.lines())
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .find(|line| line["session"] == session)
}

/// Says `session` on `machine`'s worker socket, from this process.
fn says(machine: &Shared<Memory>, session: &str) -> Client {
    let mut present = client_of(machine);
    let said = present.ask(&json!({"Presence": {"presence": presence(session, "7WRKR1")}}));
    assert_eq!(said, json!({"Ok": "Present"}), "{session} is present");
    present
}

/// Ends the hold `hold` of `machine` as its holder does, asked: its
/// record goes and how it ended is kept.
fn over(machine: &Shared<Memory>, hold: &str) {
    fs::remove_file(machine.held.join(format!("{hold}.json"))).expect("its record goes");
    let outcome = json!({"id": hold, "command": ["pi"], "since": "2026-11-28T06:00:00Z",
                         "at": jiff::Timestamp::now().to_string(), "code": 0, "asked": true});
    fs::write(
        machine.held.join(format!("{hold}.ended")),
        outcome.to_string(),
    )
    .expect("kept");
}

/// Keeps, in `machine`, a carry of `session` to kestrel ordered ten
/// minutes ago.
fn carried(machine: &Shared<Memory>, session: &str) {
    let ordered = jiff::Timestamp::now() - jiff::SignedDuration::from_mins(10);
    let carry = json!({"at": ordered.to_string(), "by": "person", "session": session,
                       "address": "0E98", "quest": "QEST-20261115-HARBOR", "from": "skiff",
                       "to": "kestrel"});
    crate::carry::ordered::keep(&machine.carries, &carry).expect("the carry is kept");
}

// Our round on the sessions held (000013 F1, F10, F18, F26, four
// reviewers): on a worker machine a held program asks the node to
// name the command its hold starts next, any session's, and the
// holder keeps that command in the hold's record from its next
// start. The record took a hold's command as the word of whoever
// started it, so a held program moved any session to its own hold
// for two asks and a presence: a line that it left was forgotten,
// and that hold's end was its end.
#[tokio::test]
async fn a_command_a_held_program_named_for_its_hold_gives_it_no_session() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let victim = old(1);
    let lines = [left_for_kestrel(&victim)];
    let (machine, file) = worker_machine_keeping(dir.path(), Some(P4242), &lines);
    looks(&machine);
    tokio::task::spawn_blocking(move || {
        let command = json!(["pi", "--session", victim]);
        let named = client_of(&machine).ask(&json!({"AgainOwn": {"command": command}}));
        assert_eq!(named, json!({"Ok": {"Named": {"held": "5e551011"}}}));
        // As its holder keeps it once the hold starts what was named.
        records(&machine.held.join("5e551011.json"), "command", command);
        let present = says(&machine, &victim);
        looks(&machine);
        let kept = line_of(&file, &victim).expect("it is kept");
        assert_eq!(
            (&kept["to"], kept["why"].is_null()),
            (&json!("kestrel"), true),
            "as having left for kestrel still: {kept}"
        );
        over(&machine, "5e551011");
        drop(present);
        gone(&machine.store, &victim);
        looks(&machine);
        let kept = line_of(&file, &victim).expect("it is kept");
        assert_eq!(
            (&kept["to"], kept["why"].is_null()),
            (&json!("kestrel"), true),
            "and that hold's end is no end of it: {kept}"
        );
    })
    .await
    .expect("the worker's side ran");
}

// Our round on the last fix of the sessions held (000015 F12): a
// session that left for another machine, said here again before the
// node looked once since its hold ended, had no line yet, so it
// stood, and its leaving was never judged. Once what said it left
// was cleared away and the presence went, its old hold's end was
// noted as its end, while it ran elsewhere.
#[tokio::test]
async fn a_session_that_left_is_kept_as_left_though_said_here_before_the_node_looked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let session = fresh(2);
    let (machine, file) = worker_machine_keeping(dir.path(), Some(P4242), &[]);
    looks(&machine);
    let folder = dir.path().to_owned();
    tokio::task::spawn_blocking(move || {
        let present = says(&machine, &session);
        looks(&machine);
        carried(&machine, &session);
        over(&machine, "5e551011");
        drop(present);
        gone(&machine.store, &session);
        // Said from no hold, before any look.
        runs_below(&folder, 1);
        let present = says(&machine, &session);
        looks(&machine);
        fs::write(&machine.carries, "").expect("the carry is cleared away");
        drop(present);
        gone(&machine.store, &session);
        looks(&machine);
        let kept = line_of(&file, &session).expect("it is kept");
        assert_eq!(
            (kept["until"].is_string(), kept["why"].is_null()),
            (true, true),
            "as having left, whatever was said of it here meanwhile: {kept}"
        );
    })
    .await
    .expect("the worker's side ran");
}

// The same rounds (000013 F23; 000015 F9, F17): a turn is asked for
// the session a hold's command names, and a turn alone, waiting or
// running, made its session stand: a line that it left was
// forgotten with no presence in its hold at all.
#[tokio::test]
async fn a_turn_for_a_session_whose_hold_is_over_forgets_no_line_that_it_left() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let session = fresh(3);
    let (machine, file) = worker_machine_keeping(dir.path(), Some(P4242), &[]);
    looks(&machine);
    let folder = dir.path().to_owned();
    tokio::task::spawn_blocking(move || {
        let present = says(&machine, &session);
        looks(&machine);
        carried(&machine, &session);
        over(&machine, "5e551011");
        drop(present);
        gone(&machine.store, &session);
        looks(&machine);
        let kept = line_of(&file, &session).expect("it is kept");
        assert!(kept["until"].is_string(), "as having left: {kept}");
        // Said from another hold, and a turn asked for it.
        runs_below(&folder, P4343);
        let _present = says(&machine, &session);
        machine.read_sessions();
        let sessions = machine.lock().state.sessions();
        let _asked = {
            let mut inner = machine.lock();
            (inner.turns).ask(&session, &sessions, tokio::time::Instant::now())
        };
        assert!(machine.lock().turns.holds(&session), "it has a turn");
        looks(&machine);
        let kept = line_of(&file, &session);
        assert!(
            kept.as_ref().is_some_and(|kept| kept["until"].is_string()),
            "it is kept as having left still: {kept:?}"
        );
    })
    .await
    .expect("the worker's side ran");
}

// Our round (000015 F4): a session whose hold is over, running in a
// hold its holder's list leaves out for a while, as one whose socket
// is gone is, was seen in no living hold and in none at all, so its
// old hold's end was noted of it while it ran.
#[tokio::test]
async fn an_old_holds_end_ends_no_session_running_in_a_hold_the_list_leaves_out() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let session = fresh(4);
    let (machine, file) = worker_machine_keeping(dir.path(), Some(P4242), &[]);
    looks(&machine);
    let folder = dir.path().to_owned();
    tokio::task::spawn_blocking(move || {
        let present = says(&machine, &session);
        looks(&machine);
        over(&machine, "5e551011");
        drop(present);
        gone(&machine.store, &session);
        runs_below(&folder, P4343);
        let _present = says(&machine, &session);
        fs::remove_file(machine.held.join("b0b0d1ce.sock")).expect("its socket goes");
        looks(&machine);
        assert_eq!(
            line_of(&file, &session),
            None,
            "it runs here, so nothing is kept of it"
        );
    })
    .await
    .expect("the worker's side ran");
}

// Our round (000013 F7): the first look of a node that finds no
// record of sessions held takes each session it finds in a hold as
// that hold's, where its id began no earlier than the hold. A held
// program that says a session kept as having left, at that look, had
// it taken as its own hold's, and the line forgotten.
#[tokio::test]
async fn the_first_look_of_all_gives_a_hold_no_session_kept_as_having_left() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let victim = old(5);
    let lines = [left_for_kestrel(&victim)];
    let (machine, file) = worker_machine_keeping(dir.path(), Some(P4242), &lines);
    tokio::task::spawn_blocking(move || {
        let _present = says(&machine, &victim);
        looks(&machine);
        looks(&machine);
        let kept = line_of(&file, &victim).expect("it is kept");
        assert_eq!(
            (&kept["to"], kept["why"].is_null()),
            (&json!("kestrel"), true),
            "as having left for kestrel still: {kept}"
        );
    })
    .await
    .expect("the worker's side ran");
}

// What the node keeps of a hold whose program named its command must
// outlast what that program can wait for: a look its holder's list
// leaves the hold out of, and the node started again over what it
// kept.
#[tokio::test]
async fn a_hold_its_program_named_is_so_still_past_a_gap_in_the_list_and_a_node_started_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let victim = old(6);
    let lines = [left_for_kestrel(&victim)];
    let (machine, file) = worker_machine_keeping(dir.path(), Some(P4242), &lines);
    looks(&machine);
    let sessions_kept = dir.path().join("seats-work.jsonl");
    tokio::task::spawn_blocking(move || {
        let command = json!(["pi", "--session", victim]);
        let named = client_of(&machine).ask(&json!({"AgainOwn": {"command": command}}));
        assert_eq!(named, json!({"Ok": {"Named": {"held": "5e551011"}}}));
        let socket = machine.held.join("5e551011.sock");
        fs::remove_file(&socket).expect("its socket goes");
        looks(&machine);
        fs::write(&socket, "").expect("its socket is back");
        let mut again = machine.clone();
        again.in_holds = Arc::new(sessions_held::kept_in(&sessions_kept));
        records(&again.held.join("5e551011.json"), "command", command);
        let _present = says(&again, &victim);
        looks(&again);
        let kept = line_of(&file, &victim).expect("it is kept");
        assert_eq!(
            (&kept["to"], kept["why"].is_null()),
            (&json!("kestrel"), true),
            "as having left for kestrel still: {kept}"
        );
    })
    .await
    .expect("the worker's side ran");
}

// A turn is asked for the session a hold's command names, whatever
// hold that session is held in. One kept as having left whose hold
// lives on a while, as a hold whose program went and whose holder
// waits, had that line forgotten by a turn another hold asked.
#[tokio::test]
async fn a_turn_forgets_no_line_that_its_session_left_while_its_hold_lives() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let session = fresh(7);
    let (machine, file) = worker_machine_keeping(dir.path(), Some(P4242), &[]);
    looks(&machine);
    tokio::task::spawn_blocking(move || {
        let _present = says(&machine, &session);
        looks(&machine);
        // Its program ends, carried on, and its hold lives.
        let said = (machine.store.presences().into_iter())
            .find(|kept| kept.session == session)
            .expect("its presence");
        machine
            .store
            .start_here(&session, (*said.body).clone(), false);
        carried(&machine, &session);
        looks(&machine);
        let kept = line_of(&file, &session).expect("it is kept");
        assert!(kept["until"].is_string(), "as having left: {kept}");
        machine.read_sessions();
        let sessions = machine.lock().state.sessions();
        let _asked = {
            let mut inner = machine.lock();
            (inner.turns).ask(&session, &sessions, tokio::time::Instant::now())
        };
        assert!(machine.lock().turns.holds(&session), "it has a turn");
        looks(&machine);
        let kept = line_of(&file, &session);
        assert!(
            kept.as_ref().is_some_and(|kept| kept["until"].is_string()),
            "it is kept as having left still: {kept:?}"
        );
    })
    .await
    .expect("the worker's side ran");
}

// Our round on this change (000016 F6, F9): a turn held for a
// session as the node first sees its hold over made it
// stand, so it was never asked of its leaving: once what said it
// left was cleared away and the turn let go, that hold's end was
// its end, while it ran elsewhere.
#[tokio::test]
async fn a_turn_keeps_no_session_whose_hold_is_over_from_being_judged_as_having_left() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let session = fresh(8);
    let (machine, file) = worker_machine_keeping(dir.path(), Some(P4242), &[]);
    looks(&machine);
    tokio::task::spawn_blocking(move || {
        let present = says(&machine, &session);
        looks(&machine);
        carried(&machine, &session);
        machine.read_sessions();
        let sessions = machine.lock().state.sessions();
        let _asked = {
            let mut inner = machine.lock();
            (inner.turns).ask(&session, &sessions, tokio::time::Instant::now())
        };
        assert!(machine.lock().turns.holds(&session), "it has a turn");
        over(&machine, "5e551011");
        drop(present);
        gone(&machine.store, &session);
        looks(&machine);
        let kept = line_of(&file, &session);
        assert!(
            kept.as_ref().is_some_and(|kept| kept["until"].is_string()),
            "it is kept as having left: {kept:?}"
        );
    })
    .await
    .expect("the worker's side ran");
}

// The same round (F4, F12, F18, F23): the node marked a hold only
// once a naming was written and answered, so one refused after the
// hold was found, or one whose answer never came, could leave a
// command of that hold's program standing with no mark.
#[tokio::test]
async fn a_hold_is_marked_as_it_is_found_whatever_becomes_of_the_naming() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let victim = old(12);
    let lines = [left_for_kestrel(&victim)];
    let (machine, file) = worker_machine_keeping(dir.path(), Some(P4242), &lines);
    looks(&machine);
    tokio::task::spawn_blocking(move || {
        let refused = client_of(&machine).ask(&json!({"AgainOwn": {"command": ["bash"]}}));
        assert!(refused["Err"].is_string(), "only pi is named: {refused}");
        let command = json!(["pi", "--session", victim]);
        records(&machine.held.join("5e551011.json"), "command", command);
        let _present = says(&machine, &victim);
        looks(&machine);
        let kept = line_of(&file, &victim).expect("it is kept");
        assert_eq!(
            (&kept["to"], kept["why"].is_null()),
            (&json!("kestrel"), true),
            "as having left for kestrel still: {kept}"
        );
    })
    .await
    .expect("the worker's side ran");
}

// The same round (F15): a node whose sessions held can't be read
// knows of no hold whose program named its command, so it took
// every command as its starter's word.
#[tokio::test]
async fn sessions_held_that_cant_be_read_have_no_holds_command_give_it_a_session() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let victim = old(13);
    let lines = [left_for_kestrel(&victim)];
    let (mut machine, file) = worker_machine_keeping(dir.path(), Some(P4242), &lines);
    let unread = dir.path().join("seats-unread.jsonl");
    fs::create_dir(&unread).expect("a folder where the sessions held are kept");
    machine.in_holds = Arc::new(sessions_held::kept_in(&unread));
    tokio::task::spawn_blocking(move || {
        let command = json!(["pi", "--session", victim]);
        records(&machine.held.join("5e551011.json"), "command", command);
        let _present = says(&machine, &victim);
        looks(&machine);
        looks(&machine);
        let kept = line_of(&file, &victim).expect("it is kept");
        assert_eq!(
            (&kept["to"], kept["why"].is_null()),
            (&json!("kestrel"), true),
            "as having left for kestrel still: {kept}"
        );
    })
    .await
    .expect("the worker's side ran");
}

// What must stand on a worker machine still (our round 000016 F2,
// F3, F10, F14, F22). A session a hold is rightly started for, by a
// command that names it, where that hold's program named a command
// too: it keeps its older hold, and that hold's old end is no end of
// it while the hold that is to start it lives, whatever becomes of
// its presence there.
#[tokio::test]
async fn an_old_holds_end_ends_no_session_a_living_holds_command_names() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let session = fresh(9);
    let (machine, file) = worker_machine_keeping(dir.path(), Some(P4343), &[]);
    looks(&machine);
    let folder = dir.path().to_owned();
    tokio::task::spawn_blocking(move || {
        let present = says(&machine, &session);
        looks(&machine);
        over(&machine, "b0b0d1ce");
        drop(present);
        gone(&machine.store, &session);
        runs_below(&folder, P4242);
        let command = json!(["pi", "--session", session]);
        records(
            &machine.held.join("5e551011.json"),
            "command",
            command.clone(),
        );
        let named = client_of(&machine).ask(&json!({"AgainOwn": {"command": command}}));
        assert_eq!(named, json!({"Ok": {"Named": {"held": "5e551011"}}}));
        let present = says(&machine, &session);
        looks(&machine);
        assert_eq!(line_of(&file, &session), None, "it runs here");
        drop(present);
        (machine.store.remove_own_presence(&session)).expect("its presence goes");
        looks(&machine);
        assert_eq!(
            line_of(&file, &session),
            None,
            "the hold that is to start it lives, so nothing is kept of it"
        );
    })
    .await
    .expect("the worker's side ran");
}

// A session that refused its carry and ended is kept as ended, with
// when the carry it refused was ordered, since its refusal is
// cleared away later. Run here again by a command that doesn't name
// it, it is forgotten as any seen living is: the carry it refused
// says no leaving of it.
#[tokio::test]
async fn a_session_that_refused_its_carry_and_runs_here_again_is_forgotten_as_ended() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let session = fresh(10);
    let (mut machine, file) = worker_machine_keeping(dir.path(), Some(P4242), &[]);
    let scratch = dir.path().join("scratch");
    machine.scratch = Some(scratch.clone());
    let handover = through::handover(&scratch, "QEST-20261115-HARBOR", &machine.hostname);
    fs::create_dir_all(&handover).expect("the handover");
    looks(&machine);
    let folder = dir.path().to_owned();
    tokio::task::spawn_blocking(move || {
        let present = says(&machine, &session);
        looks(&machine);
        carried(&machine, &session);
        let refusal = json!({"session": session, "why": "it holds a lease",
                             "at": jiff::Timestamp::now().to_string()});
        let refused = handover.join(format!("{session}.refused.json"));
        fs::write(&refused, refusal.to_string()).expect("a refusal");
        over(&machine, "5e551011");
        drop(present);
        gone(&machine.store, &session);
        looks(&machine);
        let kept = line_of(&file, &session).expect("it is kept");
        assert_eq!(kept["why"], "ended", "as ended, having refused: {kept}");
        fs::remove_file(&refused).expect("its refusal is cleared away");
        runs_below(&folder, P4343);
        let _present = says(&machine, &session);
        looks(&machine);
        assert_eq!(
            line_of(&file, &session),
            None,
            "it runs here, so it is forgotten"
        );
    })
    .await
    .expect("the worker's side ran");
}

// A session whose program went, to be started again in its own hold,
// stands through the turn asked for it there.
#[tokio::test]
async fn a_turn_lets_a_session_stand_whose_hold_lives() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let session = fresh(11);
    let (machine, file) = worker_machine_keeping(dir.path(), Some(P4242), &[]);
    looks(&machine);
    tokio::task::spawn_blocking(move || {
        let _present = says(&machine, &session);
        looks(&machine);
        let said = (machine.store.presences().into_iter())
            .find(|kept| kept.session == session)
            .expect("its presence");
        machine
            .store
            .start_here(&session, (*said.body).clone(), false);
        machine.read_sessions();
        let sessions = machine.lock().state.sessions();
        let _asked = {
            let mut inner = machine.lock();
            (inner.turns).ask(&session, &sessions, tokio::time::Instant::now())
        };
        assert!(machine.lock().turns.holds(&session), "it has a turn");
        looks(&machine);
        assert_eq!(
            line_of(&file, &session),
            None,
            "it comes back through its turn"
        );
    })
    .await
    .expect("the worker's side ran");
}

// Our second round on this change (000017 F6): the pin above of a
// session standing through its turn says its presence at a time before
// the record began, so no end of it is noted either way. This one
// says it ended a moment ago: with no turn its end is noted, and the
// turn asked for it in its own living hold forgets that.
#[tokio::test]
async fn a_turn_forgets_the_end_of_a_session_whose_hold_lives() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let session = fresh(14);
    let (machine, file) = worker_machine_keeping(dir.path(), Some(P4242), &[]);
    looks(&machine);
    tokio::task::spawn_blocking(move || {
        let mut said = presence(&session, "7WRKR1");
        said["at"] = json!(jiff::Timestamp::now().to_string());
        let mut present = client_of(&machine);
        let answered = present.ask(&json!({"Presence": {"presence": said}}));
        assert_eq!(answered, json!({"Ok": "Present"}), "{session} is present");
        looks(&machine);
        let said = (machine.store.presences().into_iter())
            .find(|kept| kept.session == session)
            .expect("its presence");
        machine
            .store
            .start_here(&session, (*said.body).clone(), false);
        looks(&machine);
        let noted = line_of(&file, &session).expect("with no turn its end is noted");
        assert_eq!(noted["why"], "ended", "as ended: {noted}");
        machine.read_sessions();
        let sessions = machine.lock().state.sessions();
        let _asked = {
            let mut inner = machine.lock();
            (inner.turns).ask(&session, &sessions, tokio::time::Instant::now())
        };
        assert!(machine.lock().turns.holds(&session), "it has a turn");
        looks(&machine);
        assert_eq!(
            line_of(&file, &session),
            None,
            "it comes back through its turn"
        );
    })
    .await
    .expect("the worker's side ran");
}

// The same round (F2, F7): a living hold's command that names a
// session keeps no leaving of it from being judged. One whose
// hold is over, carried on, is kept as having left whatever hold is
// to start it by its command.
#[tokio::test]
async fn a_session_a_living_holds_command_names_is_judged_as_having_left_all_the_same() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let session = fresh(15);
    let (machine, file) = worker_machine_keeping(dir.path(), Some(P4343), &[]);
    looks(&machine);
    tokio::task::spawn_blocking(move || {
        let present = says(&machine, &session);
        looks(&machine);
        carried(&machine, &session);
        let command = json!(["pi", "--session", session]);
        records(&machine.held.join("5e551011.json"), "command", command);
        over(&machine, "b0b0d1ce");
        drop(present);
        gone(&machine.store, &session);
        for look in ["at the first look", "and at the next"] {
            looks(&machine);
            let kept = line_of(&file, &session);
            assert!(
                kept.as_ref().is_some_and(|kept| kept["until"].is_string()),
                "it is kept as having left {look}: {kept:?}"
            );
        }
    })
    .await
    .expect("the worker's side ran");
}

// The same round (F3, F15, F19): the node started again, looking
// first while its holder's list leaves out the hold whose command
// names a session, notes that session's older hold's end. Once that
// hold is listed again the end is forgotten, as that of any session
// a living hold is to start.
#[tokio::test]
async fn an_end_noted_while_the_hold_that_names_a_session_was_left_out_is_forgotten() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let session = fresh(16);
    let (machine, file) = worker_machine_keeping(dir.path(), Some(P4343), &[]);
    looks(&machine);
    let folder = dir.path().to_owned();
    tokio::task::spawn_blocking(move || {
        let present = says(&machine, &session);
        looks(&machine);
        over(&machine, "b0b0d1ce");
        drop(present);
        gone(&machine.store, &session);
        runs_below(&folder, P4242);
        let command = json!(["pi", "--session", session]);
        records(
            &machine.held.join("5e551011.json"),
            "command",
            command.clone(),
        );
        let named = client_of(&machine).ask(&json!({"AgainOwn": {"command": command}}));
        assert_eq!(named, json!({"Ok": {"Named": {"held": "5e551011"}}}));
        let present = says(&machine, &session);
        looks(&machine);
        drop(present);
        (machine.store.remove_own_presence(&session)).expect("its presence goes");
        let socket = machine.held.join("5e551011.sock");
        fs::remove_file(&socket).expect("its socket goes");
        let mut again = machine.clone();
        again.in_holds = Arc::new(sessions_held::kept_in(&folder.join("seats-work.jsonl")));
        looks(&again);
        fs::write(&socket, "").expect("its socket is back");
        looks(&again);
        assert_eq!(
            line_of(&file, &session),
            None,
            "the hold that is to start it is listed again, so nothing is kept of it"
        );
    })
    .await
    .expect("the worker's side ran");
}

// Our third round on this change (000018 F1, F4, F8, F10): a
// session another machine says anything of is kept as having left
// though it is noted ended, since a node holds one presence a
// session. One a living hold's command names, standing for that,
// had no line for that to turn, so its end was noted once the
// command named it no more.
#[tokio::test]
async fn a_session_another_machine_speaks_of_is_kept_as_left_whatever_hold_names_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let session = fresh(17);
    let (machine, file) = worker_machine_keeping(dir.path(), Some(P4343), &[]);
    looks(&machine);
    tokio::task::spawn_blocking(move || {
        let present = says(&machine, &session);
        looks(&machine);
        let command = json!(["pi", "--session", session]);
        records(&machine.held.join("5e551011.json"), "command", command);
        over(&machine, "b0b0d1ce");
        drop(present);
        gone(&machine.store, &session);
        // As a worker machine hears of most sessions elsewhere: a stub
        // that the machine it links to relayed, which says no leaving.
        let mut far = presence(&session, "7WRKR1");
        far["machine"] = json!("tern");
        far["relayedFrom"] = json!("kestrel");
        far["at"] = json!(jiff::Timestamp::now().to_string());
        (machine.store.put_presence(&session, "tern", &far)).expect("the word of it is kept");
        looks(&machine);
        let kept = line_of(&file, &session);
        assert!(
            kept.as_ref()
                .is_some_and(|kept| kept["until"].is_string() && kept["why"].is_null()),
            "it is kept as having left: {kept:?}"
        );
    })
    .await
    .expect("the worker's side ran");
}

// The same round (F5): one kept as having left stays so once what
// said it left is cleared away, whatever living hold's command names
// it: it is seen gone at every look, and its line kept.
#[tokio::test]
async fn one_kept_as_having_left_stays_so_whatever_hold_names_it_once_its_carry_is_cleared() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let session = fresh(18);
    let (machine, file) = worker_machine_keeping(dir.path(), Some(P4343), &[]);
    looks(&machine);
    tokio::task::spawn_blocking(move || {
        let present = says(&machine, &session);
        looks(&machine);
        carried(&machine, &session);
        let command = json!(["pi", "--session", session]);
        records(&machine.held.join("5e551011.json"), "command", command);
        over(&machine, "b0b0d1ce");
        drop(present);
        gone(&machine.store, &session);
        looks(&machine);
        fs::remove_file(&machine.carries).expect("its carry is cleared away");
        looks(&machine);
        let kept = line_of(&file, &session);
        assert!(
            kept.as_ref()
                .is_some_and(|kept| kept["until"].is_string() && kept["why"].is_null()),
            "it is kept as having left still: {kept:?}"
        );
    })
    .await
    .expect("the worker's side ran");
}

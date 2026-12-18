//! What a worker machine is told of a unit its source says stays on
//! the machine that reads it, as that the person typed a line to a
//! session there: the cases of the one judge of what leaves a
//! machine, asked of a sense. Such a unit names a session by its
//! address, and a line of it is told only where every session of
//! this machine that goes by that address is shown to be the realm's
//! work.

use super::*;
use crate::declared::Kind;
use crate::sense::Open;
use crate::wire::Request;

/// The address a unit names skiff's session s-harbour by: its id's
/// last eight letters and digits, in capitals.
const HARBOURS: &str = "SHARBOUR";

/// The table skiff's node reads in these cases: that the person
/// typed a line to a session there, open to its cells with no fence
/// and said to stay.
fn typed_stays() -> Value {
    json!({"unfenced": ["typed/skiff"], "sources": {"typed": {
        "units": [[["skiff"], "id"]],
        "fields": {"at": "time", "chars": "count", "sha": "hex"},
        "stays": ["skiff"],
    }}})
}

/// `shared`, asked from now on by its own process, as a link it
/// keeps to wren asks it, its table [`typed_stays`], read from a
/// folder of its own under `dir`.
fn asked_by_wren(shared: &mut Shared<Memory>, dir: &Path) {
    let folder = dir.join("table");
    fs::create_dir(&folder).expect("its folder");
    let file = folder.join("senses.json");
    fs::write(&file, typed_stays().to_string()).expect("written");
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o700)).expect("its folder shut");
    fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).expect("it shut");
    let declarers = [0, 65534, rustix::process::getuid().as_raw()];
    let (open, why) = Open::read(Some(&file), &declarers);
    assert_eq!(why, None, "the table is taken");
    shared.client = i32::try_from(std::process::id()).ok();
    shared.sensing.tray.opened(&open);
    drop(shared.asks.taking_a_run("wren"));
}

/// A reader's line of a line typed to the session at `address`.
fn typed_to(address: &str) -> Value {
    json!({"unit": format!("typed/skiff/{address}"),
           "fields": {"at": "2026-12-16T14:00:00Z", "chars": "5"}})
}

/// What `shared` answers wren asking of `units` of the lines typed
/// for a cell it says runs in no fence: its lines and the units it
/// says are shut.
fn wren_asks(shared: &Shared<Memory>, units: &[&str]) -> (Vec<Value>, Vec<String>) {
    let units: Vec<String> = units.iter().map(|unit| (*unit).to_owned()).collect();
    let fences = (units.iter())
        .map(|unit| (unit.clone(), Kind::None))
        .collect();
    let asked = Request::MachineSenses(crate::wire::MachineSenses {
        machine: "wren".to_owned(),
        source: "typed".to_owned(),
        fences,
        units,
        after: 0,
        ask: 0,
        opened: 0,
    });
    match shared.answer(asked) {
        Ok(Response::MachineSensed { lines, shut, .. }) => (lines, shut),
        other => panic!("a worker machine's ask is answered what it senses: {other:?}"),
    }
}

/// What wren is told of a line typed to each of `addresses` on
/// `shared`'s machine, asking of the word whole and of each
/// address beneath it: it asks, so the node keeps what it asks of,
/// the reader says the lines, and it asks again from the start.
fn wren_is_told(shared: &Shared<Memory>, addresses: &[&str]) -> (Vec<Value>, Vec<String>) {
    let mut units = vec!["typed/skiff".to_owned()];
    units.extend(addresses.iter().map(|one| format!("typed/skiff/{one}")));
    let units: Vec<&str> = units.iter().map(String::as_str).collect();
    assert_eq!(
        wren_asks(shared, &units),
        (Vec::new(), Vec::new()),
        "a unit that stays is open to a worker machine as its fence opens it, and nothing \
         is told before a line is said"
    );
    let lines: Vec<Value> = addresses.iter().map(|one| typed_to(one)).collect();
    let now = jiff::Timestamp::now().as_millisecond();
    let taken = shared.sensing.tray.found("typed", &lines, now);
    assert_eq!(
        taken.map(|found| found.moved),
        Ok(addresses.len()),
        "each line is held for the worker machine that asks of it"
    );
    wren_asks(shared, &units)
}

// The person, of the lines typed at home being told to no worker
// machine: «i never said laptop only btw». What is told of a line
// is when it was typed and how long it is, never a word of it, and
// a realm's cells are to hold the same wherever they run. But a
// node lists sessions that are none of its realm's work, a person's
// own among them, and when they typed to one of those is no worker
// machine's to hear. So a line is told a worker machine only of a
// session the judge of what leaves shows to be the realm's work
// (the steward's ruling, WCJQSG 475b73e5).
#[tokio::test]
async fn a_worker_machine_is_told_a_line_typed_to_a_session_only_where_it_is_shown_work() {
    let shown = [(None, "may-leave")];
    let unshown = UNSHOWN.map(|(readme, answer)| (Some(readme), answer));
    for (readme, answer) in shown.into_iter().chain(unshown) {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let socket = dir.path().join("skiff").join("work.sock");
        if let Some(readme) = readme {
            harbours_readme(&socket, readme);
        }
        let mut shared = easing_skiff(&socket, &["remote"]).await;
        let _stops = Stops(shared.stopped.clone());
        asked_by_wren(&mut shared, dir.path());

        let told = wren_is_told(&shared, &[HARBOURS]);

        let lines = if answer == "may-leave" {
            vec![typed_to(HARBOURS)]
        } else {
            Vec::new()
        };
        assert_eq!(
            told,
            (lines, Vec::new()),
            "a line typed to a session whose record says {answer}, and nothing shut either way"
        );
        assert_eq!(
            judged_in(&socket.with_file_name("leaves")),
            [json!(["sense", "s-harbour", answer])],
            "and the day's record keeps the judge's answer either way, once"
        );
    }
}

// The person's steward, of what a worker machine is told of a line
// typed at home (WCJQSG 90019648): that it was typed, when, to
// which hypha and how long it was. A sum of the line is a fifth
// thing. Its key lies where a fenced command at home reads it, so a
// session carried off with the key could try a short line's words
// against a sum told where it then runs.
#[tokio::test]
async fn a_worker_machine_is_told_a_line_typed_with_no_sum_of_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let mut shared = easing_skiff(&socket, &["remote"]).await;
    let _stops = Stops(shared.stopped.clone());
    asked_by_wren(&mut shared, dir.path());
    let unit = format!("typed/skiff/{HARBOURS}");
    assert_eq!(
        wren_asks(&shared, &[unit.as_str()]),
        (Vec::new(), Vec::new()),
        "the unit is kept for the worker machine, with nothing said of it yet"
    );
    let mut summed = typed_to(HARBOURS);
    summed["fields"]["sha"] = json!("0123456789abcdef");
    let now = jiff::Timestamp::now().as_millisecond();
    let taken = shared.sensing.tray.found("typed", &[summed], now);
    assert_eq!(
        taken.map(|found| found.moved),
        Ok(1),
        "the reader's line is held, its sum with it"
    );

    let told = wren_asks(&shared, &[unit.as_str()]);

    assert_eq!(
        told,
        (vec![typed_to(HARBOURS)], Vec::new()),
        "a line typed to a session shown to be work is told with when and how long, \
         and no sum of it"
    );
}

// An address is a session's id cut to its last eight, so two
// sessions may go by one, and a unit may name an address no session
// here goes by at all: the judge fails closed on both.
#[tokio::test]
async fn a_line_typed_to_an_address_not_one_shown_sessions_alone_is_told_no_worker_machine() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let mut shared = easing_skiff(&socket, &["remote"]).await;
    let _stops = Stops(shared.stopped.clone());
    // A second session whose id ends as s-harbour's does, on no hypha.
    let also = json!({"session": "xs-harbour", "addresses": ["XHARBR"], "groups": [],
                      "busy": false, "state": "listening",
                      "at": jiff::Timestamp::now().to_string()});
    shared.store.start_here("xs-harbour", also, true);
    shared.read_sessions();
    asked_by_wren(&mut shared, dir.path());

    let told = wren_is_told(&shared, &[HARBOURS, "NOBODY01"]);

    assert_eq!(
        told,
        (Vec::new(), Vec::new()),
        "neither the line of an address two sessions go by, one of them unshown, nor that \
         of an address none goes by"
    );
    let mut judged = judged_in(&socket.with_file_name("leaves"));
    judged.sort_by_key(Value::to_string);
    assert_eq!(
        judged,
        [
            json!(["sense", "", "no-quest"]),
            json!(["sense", "s-harbour", "may-leave"]),
            json!(["sense", "xs-harbour", "no-quest"]),
        ],
        "each session judged is kept, and the address no session goes by under no session"
    );
}

// On a machine made to work nothing is asked, as of a carry: what
// runs there was started by the realm's own nodes or judged as it
// left another, so a line typed to a session there is told the
// worker machines beside it whatever hypha it is on.
#[tokio::test]
async fn a_machine_made_to_work_tells_a_line_typed_there_with_the_judge_asked_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let mut machine = carries_itself::skiff_worker_machine(dir.path(), &store);
    store.start_here("01b2", presence("01b2", "7WRKR1"), true);
    machine.read_sessions();
    asked_by_wren(&mut machine, dir.path());

    let told = wren_is_told(&machine, &["01B2"]);

    assert_eq!(
        (told, judged_in(&machine.carries.with_file_name("leaves"))),
        ((vec![typed_to("01B2")], Vec::new()), Vec::new()),
        "a worker that keeps which machine made it tells the line of a session on a hypha \
         whose README it doesn't hold"
    );
}

//! A machine one realm says is off and another's link last carried.

use super::tests::{NOW, OTHERS, QUIET, carried, machines, off, off_said, over, personal};
use super::*;

/// What a counted machine's line says where a link last carried it
/// by a stamp after a stop another realm's row of it says still.
const PAST: &str =
    "as a link last carried it, stamped after a stop another realm's row still says,";

const NONE: &str = r#"{"Ok":{"Sessions":[]}}"#;

/// A machine one realm says is off and another's link last carried is
/// off, as its node's own word says, unless the link is known to have
/// carried it after that word: at a time that reads, not ahead of the
/// hour, and over ten minutes after the stop was last said, since the
/// two are stamped by two clocks. Ranked above every last-carried
/// row, a stop record left standing in one realm silenced another
/// realm's fresh count of a machine that runs, each hour, for as long
/// as the record stood (round 000446, F11; round 000439, F4, F12).
/// Every doubt goes to the stop, as before: a carry inside the ten
/// minutes, one that says no time or a time ahead (round 000451,
/// F12, F17), a row past the hour, and a stop that says no time that
/// reads, which a node of another build may have said a moment ago
/// (round 000453, F2), or says the epoch, as `mycelium machines`
/// prints such a stop (round 000455, F11), or a time ahead of the
/// hour. The counted line is the carried row's, told apart by what it
/// is over (F7), and says the stop it passed over: without that its
/// owner was asked of a machine another realm calls off with no word
/// why, and a far clock set fast can count one that is (round 000453,
/// F22). It says the carry is stamped after the stop, not that it
/// came after: the order is the far machine's own stamp against the
/// node's, and said as fact it told the owner of a machine counted
/// on a fast clock the opposite of what happened (round 000461, F14).
#[test]
fn a_stop_stands_unless_a_link_is_known_to_have_carried_its_machine_after() {
    let read = |rows: [&String; 2]| {
        let both = |rows: [&String; 2]| {
            let answers = rows.map(|row| machines(std::slice::from_ref(row)));
            let m = crowded(&answers, &personal(NONE), &QUIET, "OWNER");
            (m.now, m.behind, m.says)
        };
        let (one, other) = (both(rows), both([rows[1], rows[0]]));
        assert_eq!(one, other, "the order the rows came in changed the answer");
        one
    };
    let stopped = |ago: i64| off_said("shared", &(NOW - ago).to_string());
    let on_io = |row: String| row.replace("cpu", "io");
    let held = on_io(carried("shared", 60, 2));
    let untimed = on_io(over("shared", "unreachable")).replace(r#""holds":0,"#, r#""holds":2,"#);
    let (ahead, old) = (on_io(carried("shared", -60, 2)), carried("shared", 7200, 2));
    let unsaid = stopped(7200).replace(&format!(r#""said":{},"#, NOW - 7200), "");
    let in_words = off_said("shared", r#""now""#);
    let line = format!("shared is over its room (io) {PAST} while mac has room");
    let counted = (1.0, vec![line], SAYS.to_owned());
    let at_hour = on_io(carried("shared", 0, 2));
    assert_eq!(
        [(661, &held), (7200, &held), (7200, &at_hour)]
            .map(|(ago, row)| read([&stopped(ago), row])),
        [(); 3].map(|()| counted.clone()),
        "a stop last said over ten minutes before a link carried its machine, at the \
         hour itself too, left the machine unjudged, or the stop's row worded the \
         line, or the line didn't say the stop it passed over"
    );
    let off_note = format!("{SAYS} (shared is off, not judged)");
    let unjudged = (0.0, Vec::new(), off_note);
    assert_eq!(
        [
            read([&stopped(660), &held]),
            read([&stopped(30), &held]),
            read([&off("shared"), &untimed]),
            read([&stopped(7200), &untimed]),
            read([&off("shared"), &ahead]),
            read([&stopped(7200), &ahead]),
            read([&stopped(10_800), &old]),
            read([&unsaid, &held]),
            read([&in_words, &held]),
            read([&off_said("shared", &i64::MAX.to_string()), &held]),
            read([&off_said("shared", "0"), &held]),
            read([&stopped(-3600), &held]),
        ],
        [(); 12].map(|()| unjudged.clone()),
        "a machine its node says is off was judged on a link not known to have carried \
         it after: one inside ten minutes of the stop, one that says no time or a time \
         ahead, one past the hour, or one beside a stop that says no time that reads"
    );
}

/// What follows a stop left from before, where a link carried the
/// machine after: the carried row is judged as it is alone, so one
/// that holds nothing with no session listed is set aside, and one
/// counted by a third realm's older row says both clauses. Of two
/// rows a link last carried, the later words the line, whichever
/// comes first (round 000451, F7, F3).
///
/// Two of these reads hold a known wrong as the rule, so a change of
/// either is seen. A machine stopped, run again in another realm and
/// truly stopped since is counted for the hour its last carry lasts,
/// where a session is still listed on it (round 000455, F8). And a
/// row past the hour that held sessions counts the machine beside a
/// carry that holds none, as it does beside a row of now (round
/// 000453, F4).
#[test]
fn a_machine_carried_after_a_stop_is_judged_by_what_its_rows_hold() {
    let listed = r#"{"Ok":{"Sessions":[{"machine":"shared","state":"unreachable"}]}}"#;
    let read_with = |rows: &[&String], sessions: &str| {
        let each = |row: &&String| machines(std::slice::from_ref(*row));
        let answers: Vec<_> = rows.iter().map(each).collect();
        let m = crowded(&answers, &personal(sessions), &QUIET, "OWNER");
        (m.now, m.behind, m.says)
    };
    let read = |rows: &[&String]| read_with(rows, NONE);
    let stale = off_said("shared", &(NOW - 7200).to_string());
    let (bare, old) = (carried("shared", 60, 0), carried("shared", 7200, 2));
    let later = carried("shared", 30, 2).replace("cpu", "io");
    let aside = "shared is over with no session on it as a link last carried it, not counted";
    let last = "as a link last carried it,";
    let both = format!("shared is over its room (cpu) {PAST} {OTHERS}, while mac has room");
    let on_io = format!("shared is over its room (io) {last} while mac has room");
    let sat_on = format!("shared is over its room (cpu) {PAST} while mac has room");
    assert_eq!(
        [
            read(&[&stale, &bare]),
            read_with(&[&stale, &bare], listed),
            read(&[&stale, &bare, &old]),
            read(&[&bare, &later]),
            read(&[&later, &bare]),
        ],
        [
            (0.0, Vec::new(), format!("{SAYS} ({aside})")),
            (1.0, vec![sat_on], SAYS.to_owned()),
            (1.0, vec![both], SAYS.to_owned()),
            (1.0, vec![on_io.clone()], SAYS.to_owned()),
            (1.0, vec![on_io], SAYS.to_owned()),
        ],
        "a machine a link carried after a stale stop wasn't judged by what its rows \
         hold and the sessions listed on it, or didn't say the stop it passed over, or \
         the earlier of two rows a link last carried worded the line"
    );
}

/// What the measure says of `answers`, each a realm's whole answer,
/// with no session listed.
fn measured(answers: &[String]) -> (f64, Vec<String>, String) {
    let m = crowded(answers, &personal(NONE), &QUIET, "OWNER");
    (m.now, m.behind, m.says)
}

/// What the measure says of `rows`, each a realm's one row beside a
/// mac with room, with no session listed.
fn read(rows: &[&String]) -> (f64, Vec<String>, String) {
    let each = |row: &&String| machines(std::slice::from_ref(*row));
    measured(&rows.iter().map(each).collect::<Vec<_>>())
}

/// Rows of one kind are weighed by their times whatever order the
/// realms come in. Of two stops with a carry between them the later
/// stands: weighed two by two, the carry over the earlier stop and
/// then met by the later, a fold that kept only which kind won would
/// count the machine in some orders (round 000453, F10).
#[test]
fn rows_of_one_kind_are_weighed_by_their_times_in_whatever_order_they_come() {
    let stopped = |ago: i64| off_said("shared", &(NOW - ago).to_string());
    let three = [stopped(7200), carried("shared", 60, 2), stopped(30)];
    let orders = [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ];
    let unjudged = (
        0.0,
        Vec::new(),
        format!("{SAYS} (shared is off, not judged)"),
    );
    assert_eq!(
        orders.map(|order| read(&order.map(|at| &three[at]))),
        [(); 6].map(|()| unjudged.clone()),
        "a carry between two stops was judged over the later of them in some order"
    );
}

/// Two rows a link last carried at one moment tie, and the first met
/// words the line: the realms come in the config's order, so the line
/// is the same from hour to hour (round 000453, F17). Here the order
/// the realms come in does decide, so it is a case of its own and not
/// under a name that says no order does (round 000461, F10).
#[test]
fn of_two_rows_a_link_last_carried_at_one_moment_the_first_met_words_the_line() {
    let on_cpu = carried("shared", 60, 2);
    let on_io = on_cpu.replace("cpu", "io");
    let line = |over: &str| {
        let last = "as a link last carried it,";
        vec![format!(
            "shared is over its room ({over}) {last} while mac has room"
        )]
    };
    assert_eq!(
        [read(&[&on_cpu, &on_io]), read(&[&on_io, &on_cpu])],
        [
            (1.0, line("cpu"), SAYS.to_owned()),
            (1.0, line("io"), SAYS.to_owned())
        ],
        "of two rows a link last carried at one moment the first didn't word the line"
    );
}

/// A stop is weighed whatever its own row is over and whether its
/// realm names a machine with room. A stopped record keeps the room
/// its node last heard, so a machine idle as it was stopped says it
/// is over nothing, and a realm's rows were all dropped where none
/// had room: such a stop never reached the weighing, so a machine
/// another realm's link last carried was counted though the stop was
/// said after the carry, and one counted over a stale stop said
/// nothing of it (round 000461, F6, F12). A stop no other row of its
/// machine is beside says nothing, as before: a realm's every
/// stopped record isn't named each hour.
#[test]
fn a_stop_is_weighed_whatever_its_own_row_is_over_and_whoever_has_room() {
    let pair = |stop: &String, held: &String| {
        let (one, other) = (
            measured(&[stop.clone(), held.clone()]),
            measured(&[held.clone(), stop.clone()]),
        );
        assert_eq!(
            one, other,
            "the order the realms came in changed the answer"
        );
        one
    };
    let stopped = |ago: i64| off_said("shared", &(NOW - ago).to_string());
    let idle = |row: String| row.replace(r#""over":["cpu"]"#, r#""over":[]"#);
    let alone = |row: String| format!(r#"{{"Ok":{{"Machines":[{row}]}}}}"#);
    let held = machines(&[carried("shared", 60, 2).replace("cpu", "io")]);
    let stops = |ago: i64| {
        [
            machines(&[idle(stopped(ago))]),
            alone(stopped(ago)),
            alone(idle(stopped(ago))),
        ]
    };
    let unjudged = (
        0.0,
        Vec::new(),
        format!("{SAYS} (shared is off, not judged)"),
    );
    assert_eq!(
        stops(30).map(|stop| pair(&stop, &held)),
        [(); 3].map(|()| unjudged.clone()),
        "a stop said after a link carried its machine didn't stand where its own row \
         is over nothing or its realm names no machine with room"
    );
    let line = format!("shared is over its room (io) {PAST} while mac has room");
    let counted = (1.0, vec![line], SAYS.to_owned());
    assert_eq!(
        stops(7200).map(|stop| pair(&stop, &held)),
        [(); 3].map(|()| counted.clone()),
        "a machine counted on a link over a stale stop didn't say the stop where the \
         stop's own row is over nothing or its realm names no machine with room"
    );
    assert_eq!(
        stops(30).map(|stop| measured(&[stop])),
        [(); 3].map(|()| (0.0, Vec::new(), SAYS.to_owned())),
        "a stop no other row of its machine is beside, over nothing or in a realm \
         with no machine with room, was named"
    );
}

/// A stop that says no time that reads is weighed only where its own
/// row crowds, as before every stop was weighed. Such a stop stands
/// over every carry, so one left of a machine idle as it was stopped,
/// by a build from before a stop said its time, read the machine off
/// each hour though it was started again and a link carried it
/// crowded in another realm, with no way out but the stop said again
/// (round 000475, F22). One whose own row crowds stands, as before.
///
/// The last read holds a known wrong as the rule, so a change of it
/// is seen: a stop that says its time stands over a row past the
/// hour whatever the two times are, one last said well before that
/// carry too, which words the machine off where a link is known to
/// have carried it since (round 000475, F4, F9, F15).
#[test]
fn a_stop_that_says_no_time_is_weighed_only_where_its_own_row_crowds() {
    let both = |stop: &String, held: &String| {
        let one = measured(&[stop.clone(), held.clone()]);
        let other = measured(&[held.clone(), stop.clone()]);
        assert_eq!(
            one, other,
            "the order the realms came in changed the answer"
        );
        one
    };
    let idle = |row: String| row.replace(r#""over":["cpu"]"#, r#""over":[]"#);
    let alone = |row: String| format!(r#"{{"Ok":{{"Machines":[{row}]}}}}"#);
    let untimed = || off_said("shared", "0");
    let held = machines(&[carried("shared", 60, 2).replace("cpu", "io")]);
    let line = "shared is over its room (io) as a link last carried it, while mac has room";
    let counted = (1.0, vec![line.to_owned()], SAYS.to_owned());
    assert_eq!(
        [
            machines(&[idle(untimed())]),
            alone(untimed()),
            alone(idle(untimed())),
        ]
        .map(|stop| both(&stop, &held)),
        [(); 3].map(|()| counted.clone()),
        "a stop that says no time, its own row over nothing or in a realm with no \
         machine with room, stood over what a link last carried of its machine"
    );
    let off_note = format!("{SAYS} (shared is off, not judged)");
    let unjudged = (0.0, Vec::new(), off_note);
    assert_eq!(
        both(&machines(&[untimed()]), &held),
        unjudged,
        "a stop that says no time, its own row over its room beside a machine with \
         room, didn't stand over what a link last carried"
    );
    let old = machines(&[carried("shared", 7200, 2)]);
    let stopped = |ago: i64| machines(&[idle(off_said("shared", &(NOW - ago).to_string()))]);
    assert_eq!(
        [30, 10_800].map(|ago| both(&stopped(ago), &old)),
        [(); 2].map(|()| unjudged.clone()),
        "a stop that says its time, its own row over nothing, didn't word its machine \
         off beside a row past the hour"
    );
}

/// A machine its row says is off is no room for another: a stopped
/// record keeps the room its node last heard, so a machine over its
/// room beside one stopped while idle that took builds was counted
/// each hour, its owner sent to a machine that is off (round 000475,
/// F21).
#[test]
fn a_machine_over_its_room_beside_only_one_that_is_off_is_not_counted() {
    let laptop = over("laptop", "ready").replace(r#""holds":0,"#, r#""holds":2,"#);
    let cloud = off("cloud")
        .replace(r#""over":["cpu"]"#, r#""over":[]"#)
        .replace(r#""builds":0"#, r#""builds":8"#);
    let answer = format!(r#"{{"Ok":{{"Machines":[{laptop},{cloud}]}}}}"#);
    assert_eq!(
        measured(&[answer]),
        (0.0, Vec::new(), SAYS.to_owned()),
        "a machine over its room was counted against the room of one that is off"
    );
}

//! A machine one realm says is off and another's link last carried.

use super::tests::{NOW, OTHERS, QUIET, carried, machines, off, off_said, over, personal};
use super::*;

/// What a counted machine's line says where a link last carried it
/// by a stamp after a stop another realm's row of it says still.
const PAST: &str =
    "as a link last carried it, stamped after a stop another realm's row still says,";

/// What it says where the stop it passed over says no time known.
const PAST_UNTIMED: &str =
    "as a link last carried it, past a stop another realm's row says with no time known,";

/// What it says where the stop it passed over says a time over ten
/// minutes ahead of the hour.
const PAST_AHEAD: &str = "as a link last carried it, past a stop another realm's row stamps over \
                          ten minutes ahead of this hour,";

pub(super) const NONE: &str = r#"{"Ok":{"Sessions":[]}}"#;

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
/// Each stop here is of a row over its room beside a machine with
/// room; one that says no time known and whose own row doesn't crowd
/// is a case of its own below (round 000484, F7).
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

/// What the measure says of two realms' answers, which is the same
/// whichever of them comes first.
fn either_way(one: &str, other: &str) -> (f64, Vec<String>, String) {
    let (first, second) = (
        measured(&[one.to_owned(), other.to_owned()]),
        measured(&[other.to_owned(), one.to_owned()]),
    );
    assert_eq!(
        first, second,
        "the order the realms came in changed the answer"
    );
    first
}

/// `row` as of a machine over nothing.
fn idle(row: &str) -> String {
    row.replace(r#""over":["cpu"]"#, r#""over":[]"#)
}

/// A realm's answer naming `row` alone, so none of it has room.
fn alone(row: &str) -> String {
    format!(r#"{{"Ok":{{"Machines":[{row}]}}}}"#)
}

/// A stop's row in each place where it doesn't crowd: over nothing
/// beside a machine with room, over its room in a realm where none
/// has room, and over nothing there.
fn uncrowding(stop: &str) -> [String; 3] {
    [machines(&[idle(stop)]), alone(stop), alone(&idle(stop))]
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
    let held = machines(&[carried("shared", 60, 2).replace("cpu", "io")]);
    let stops = |ago: i64| uncrowding(&off_said("shared", &(NOW - ago).to_string()));
    let unjudged = (
        0.0,
        Vec::new(),
        format!("{SAYS} (shared is off, not judged)"),
    );
    assert_eq!(
        stops(30).map(|stop| either_way(&stop, &held)),
        [(); 3].map(|()| unjudged.clone()),
        "a stop said after a link carried its machine didn't stand where its own row \
         is over nothing or its realm names no machine with room"
    );
    let line = format!("shared is over its room (io) {PAST} while mac has room");
    let counted = (1.0, vec![line], SAYS.to_owned());
    assert_eq!(
        stops(7200).map(|stop| either_way(&stop, &held)),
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

/// A stop that says no time known, none that reads or one over ten
/// minutes ahead of the hour, is weighed as every stop is. Where its
/// own row doesn't crowd it stands over a carry that says no time
/// known either, and under one whose time reads. Such a stop, of a machine idle as it
/// was stopped, can't be told from one a moment old, so beside a
/// carry with no time every doubt goes to it, as to any stop: left
/// out, the machine was counted each hour (round 000484, F1; round
/// 000451, F12, F17). Over a carry whose time reads it read the
/// machine off each hour for as long as the record stood, though a
/// link carried it crowded in another realm since (round 000475,
/// F22): there the carry counts, and its line says the stop it
/// passed and that the stop says no time known, not that the carry
/// was stamped after it, which nothing shows (round 000484, F2,
/// F14). One stamped an hour ahead is weighed the same: read as
/// a time, it stood over every carry until the hour passed it (F4,
/// F23). Its line says the stop is stamped ahead, not that no time
/// is known: its record says one, and said the other way its owner
/// looked for a node of another build where a clock is wrong (round
/// 000494, F7, F13). One whose own row crowds stands over every
/// carry, as before stops were weighed whatever their rows are over.
#[test]
fn a_stop_whose_time_cant_be_weighed_stands_over_a_carry_with_none_and_under_one_with_a_time() {
    let zero = off_said("shared", "0");
    let unsaid = zero.replace(r#""said":0,"#, "");
    assert!(
        !unsaid.contains("said"),
        "the stop's record no longer says its time as this case takes it out"
    );
    let stops = [zero, unsaid, off_said("shared", &(NOW + 3600).to_string())];
    let on_io = |row: String| machines(&[row.replace("cpu", "io")]);
    let held = on_io(carried("shared", 60, 2));
    let timeless = over("shared", "unreachable").replace(r#""holds":0,"#, r#""holds":2,"#);
    let (timeless, early) = (on_io(timeless), on_io(carried("shared", -60, 2)));
    let each = |beside: &String| {
        let read = |stop: &String| uncrowding(stop).map(|stop| either_way(&stop, beside));
        stops.each_ref().map(read)
    };
    let counted = |past: &str| {
        let line = format!("shared is over its room (io) {past} while mac has room");
        [(); 3].map(|()| (1.0, vec![line.clone()], SAYS.to_owned()))
    };
    assert_eq!(
        each(&held),
        [PAST_UNTIMED, PAST_UNTIMED, PAST_AHEAD].map(counted),
        "a stop that says no time known, its own row not crowding, stood over a carry \
         whose time reads, or the machine counted past it didn't say the stop and \
         that it says no time, of a stop at the epoch and one unsaid, or that it is \
         stamped ahead, of one an hour ahead"
    );
    let off_note = format!("{SAYS} (shared is off, not judged)");
    let unjudged = (0.0, Vec::new(), off_note);
    assert_eq!(
        [each(&timeless), each(&early)],
        [(); 2].map(|()| [(); 3].map(|()| [(); 3].map(|()| unjudged.clone()))),
        "a stop whose time can't be weighed, its own row not crowding, didn't stand \
         over a carry that says no time, or one ahead of the hour"
    );
    assert_eq!(
        stops
            .each_ref()
            .map(|stop| either_way(&machines(std::slice::from_ref(stop)), &held)),
        [(); 3].map(|()| unjudged.clone()),
        "a stop whose time can't be weighed, its own row over its room beside a \
         machine with room, didn't stand over what a link last carried"
    );
}

/// A known wrong held as the rule, so a change of it is seen: a stop
/// stands over a row past the hour whatever the two times are. One
/// last said three hours ago words its machine off beside what a
/// link carried two hours ago, where the link is known to have
/// carried the machine since the stop (round 000475, F4, F9, F15).
/// A stop said after that carry stands by right, and is read apart
/// so the wrong is told from it (round 000484, F10). One with no
/// time known whose own row doesn't crowd stands over it too, the
/// stop trusted least over the row that knows least: main named no
/// such stop, and said the machine was last carried over an hour
/// ago (round 000490, F2, F8). One stamped a day ahead does as well,
/// which is where its own known wrong ends: its machine is counted
/// past it only while the carry is within the hour, and no case read
/// the two together (round 000502, F1, F9, F18). That bound is read
/// of this stop itself, at the hour and a second past it: beside the
/// stop with no time known alone, the day-ahead read took the same
/// path and held nothing of its own (round 000505, F5, F7).
#[test]
fn a_stop_stands_over_a_row_past_the_hour_though_the_link_carried_it_since() {
    let old = machines(&[carried("shared", 7200, 2)]);
    let untimed = uncrowding(&off_said("shared", "0"));
    let ahead = uncrowding(&off_said("shared", &(NOW + 86_400).to_string()));
    let stopped = |ago: i64| machines(&[idle(&off_said("shared", &(NOW - ago).to_string()))]);
    let off_note = format!("{SAYS} (shared is off, not judged)");
    let unjudged = (0.0, Vec::new(), off_note);
    assert_eq!(
        either_way(&stopped(30), &old),
        unjudged,
        "a stop said after a row past the hour was carried didn't word its machine off"
    );
    assert_eq!(
        either_way(&stopped(10_800), &old),
        unjudged,
        "the known wrong changed: a stop last said before a row past the hour was \
         carried no longer words its machine off; say so here and in the measure"
    );
    assert_eq!(
        [untimed, ahead].map(|stops| stops.map(|stop| either_way(&stop, &old))),
        [(); 2].map(|()| [(); 3].map(|()| unjudged.clone())),
        "the known wrong changed: a stop with no time known, or one stamped a day \
         ahead, its own row not crowding, no longer words its machine off beside a \
         row past the hour; say so here and in the measure"
    );
    let day_ahead = || uncrowding(&off_said("shared", &(NOW + 86_400).to_string()));
    let carried_at = |ago: i64| machines(&[carried("shared", ago, 2)]);
    let line = format!("shared is over its room (cpu) {PAST_AHEAD} while mac has room");
    assert_eq!(
        [3600, 3601].map(|ago| day_ahead().map(|stop| either_way(&stop, &carried_at(ago)))),
        [
            [(); 3].map(|()| (1.0, vec![line.clone()], SAYS.to_owned())),
            [(); 3].map(|()| unjudged.clone()),
        ],
        "a machine past a stop stamped a day ahead wasn't counted, saying the stop, \
         beside a carry an hour old, or was beside one a second older"
    );
}

/// A stop last said at the hour itself, or ahead of it by no more
/// than the ten minutes two clocks are given, says its time. Read as
/// one with no time known, a stop a second ahead lay under every
/// carry whose time reads where its own row doesn't crowd: a machine
/// just stopped, noted by a clock a little fast, was counted for the
/// hour on what a link carried before the stop, its owner asked to
/// move work off a machine that is off, and read off again the next
/// hour (round 000490, F17, F13). It stands as one said at the hour
/// does, which no case read on a row that doesn't crowd (F3, F9).
///
/// One a second past the ten minutes is read as no time known, a
/// known wrong held as the rule so a change of it is seen: where its
/// own row doesn't crowd it lies under a carry whose time reads, so a
/// machine just stopped, noted by a clock over ten minutes fast, is
/// counted on what a link carried before the stop, for as long as
/// that carry is within the hour and the hour is over ten minutes
/// short of the stamp, so an hour at most, where every doubt once
/// went to the stop. Its line says the stop is stamped ahead
/// (round 000494, F1, F7, F13; round 000502, F1, F9, F18).
#[test]
fn a_stop_stamped_a_little_ahead_of_the_hour_stands_as_one_said_at_the_hour() {
    let held = machines(&[carried("shared", 60, 2).replace("cpu", "io")]);
    let stops = |ahead: i64| uncrowding(&off_said("shared", &(NOW + ahead).to_string()));
    let off_note = format!("{SAYS} (shared is off, not judged)");
    let unjudged = (0.0, Vec::new(), off_note);
    assert_eq!(
        stops(0).map(|stop| either_way(&stop, &held)),
        [(); 3].map(|()| unjudged.clone()),
        "a stop last said at the hour itself, its own row not crowding, didn't stand \
         over what a link carried a minute before"
    );
    assert_eq!(
        [1, 600].map(|ahead| stops(ahead).map(|stop| either_way(&stop, &held))),
        [(); 2].map(|()| [(); 3].map(|()| unjudged.clone())),
        "a stop stamped a second or ten minutes ahead of the hour, its own row not \
         crowding, didn't stand over what a link carried a minute before the hour"
    );
    let line = format!("shared is over its room (io) {PAST_AHEAD} while mac has room");
    assert_eq!(
        stops(601).map(|stop| either_way(&stop, &held)),
        [(); 3].map(|()| (1.0, vec![line.clone()], SAYS.to_owned())),
        "the known wrong changed: a stop stamped a second past ten minutes ahead of \
         the hour, its own row not crowding, no longer lies under what a link carried \
         a minute before the hour, or the machine counted past it no longer says the \
         stop is stamped ahead; say so here and in the measure"
    );
}

/// Of two stops a counted machine's carry passed, one that says its
/// time and one with no time known, the line says the one with no
/// time known, whatever order the three realms come in. The carry is
/// known to be stamped after the first; of the second nothing is
/// known, and that doubt is what its owner is told: by the greater
/// of the two as they were ordered, the line said the carry was
/// stamped after «a stop» and nothing of the one it can't be set
/// beside, and no case read two stops of two kinds (round 000490,
/// F7, F11). One stamped ahead is between the two: said over one
/// that says its time, and under one with no time known, of which
/// least is known.
#[test]
fn a_machine_past_two_stops_says_the_one_whose_time_is_least_known() {
    let stop = |said: &str| machines(&[idle(&off_said("shared", said))]);
    let (stale, ahead) = ((NOW - 7200).to_string(), (NOW + 3600).to_string());
    let held = machines(&[carried("shared", 60, 2).replace("cpu", "io")]);
    let orders = [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ];
    let said = |one: &str, other: &str| {
        let rows = [stop(one), stop(other), held.clone()];
        orders.map(|order| measured(&order.map(|at| rows[at].clone())))
    };
    let counted = |past: &str| {
        let line = format!("shared is over its room (io) {past} while mac has room");
        [(); 6].map(|()| (1.0, vec![line.clone()], SAYS.to_owned()))
    };
    assert_eq!(
        said(&stale, "0"),
        counted(PAST_UNTIMED),
        "a machine counted past a stop that says its time and one with no time known \
         didn't say the one with no time known, in each order the three realms come in"
    );
    assert_eq!(
        [said(&stale, &ahead), said(&ahead, "0")],
        [PAST_AHEAD, PAST_UNTIMED].map(counted),
        "a machine counted past a stop stamped ahead didn't say it over one that says \
         its time, or said it over one with no time known, in some order of the realms"
    );
}

/// A row over its room in a realm with no room never words the line
/// nor says how much is known, though it is one of now and the row
/// that may is what a link last carried. Wording it, the line named
/// no machine with room («while have room») and dropped that a link
/// last carried the machine, in one order of the realms alone; no
/// case set such a row beside one that knows less (round 000490, F1,
/// F6, F12, F18). Beside a stop whose own row crowds the machine
/// reads off, as on main, where such a row was never handed on: a
/// choice held here, since the row of now is its own node's word
/// that the machine runs (F4, F15). Beside another realm's row past
/// the hour the machine reads as last carried long ago, the other
/// half of that choice, which no case read (round 000494, F2, F6,
/// F15).
#[test]
fn a_row_of_now_in_a_realm_with_no_room_words_nothing_beside_one_that_may() {
    let held = over("laptop", "ready").replace(r#""holds":0,"#, r#""holds":2,"#);
    let last = machines(&[carried("laptop", 60, 0).replace("cpu", "io")]);
    let line = format!(
        "laptop is over its room (io) as a link last carried it, {OTHERS}, while mac \
         has room"
    );
    assert_eq!(
        either_way(&alone(&held), &last),
        (1.0, vec![line], SAYS.to_owned()),
        "a row of now over its room in a realm with no room worded the line, or said \
         how much is known, beside a crowding row a link last carried"
    );
    let off_note = format!("{SAYS} (laptop is off, not judged)");
    assert_eq!(
        either_way(&alone(&held), &machines(&[off("laptop")])),
        (0.0, Vec::new(), off_note),
        "the choice changed: a row of now in a realm with no room now unsays another \
         realm's stop of its machine; say so here and in the measure"
    );
    let old_note = format!("{SAYS} (laptop was last carried over an hour ago, not judged)");
    assert_eq!(
        either_way(&alone(&held), &machines(&[carried("laptop", 7200, 2)])),
        (0.0, Vec::new(), old_note),
        "the choice changed: a row of now in a realm with no room now judges its \
         machine beside another realm's row past the hour; say so here and in the \
         measure"
    );
}

/// What a realm's node holds on a machine counts wherever the machine
/// is judged, whatever room that realm has. A realm's row over its
/// room was handed on only while a machine of that realm had room,
/// so a laptop holding two sessions of a realm with no room, or with
/// none but a machine that is off, read as holding nothing by the
/// other realm's row alone and was set aside, where before an off
/// machine was no room it was counted (round 000484, F20). One that
/// holds nothing in either realm is set aside as before. Whether
/// that realm's work can go to the other's machine is asked of no
/// one here (round 000490, F19): a session any realm lists on the
/// machine counted it already, whatever room its realm has, which
/// the last read holds, and what a node holds now agrees with that.
#[test]
fn what_a_realm_with_no_room_holds_on_a_machine_counts_it_in_another() {
    let held = over("laptop", "ready").replace(r#""holds":0,"#, r#""holds":2,"#);
    let cloud = idle(&off("cloud")).replace(r#""builds":0"#, r#""builds":8"#);
    let beside_off = format!(r#"{{"Ok":{{"Machines":[{held},{cloud}]}}}}"#);
    let roomy = machines(&[over("laptop", "ready")]);
    let line = format!("laptop is over its room (cpu) {OTHERS}, while mac has room");
    assert_eq!(
        [alone(&held), beside_off].map(|realm| either_way(&realm, &roomy)),
        [(); 2].map(|()| (1.0, vec![line.clone()], SAYS.to_owned())),
        "a machine holding sessions of a realm where no machine has room, or none but \
         one that is off, wasn't counted on another realm's row of it, or didn't say \
         another realm's row counted it"
    );
    let aside = "laptop is over with no session on it, not counted";
    assert_eq!(
        either_way(&alone(&over("laptop", "ready")), &roomy),
        (0.0, Vec::new(), format!("{SAYS} ({aside})")),
        "a machine holding nothing in either realm wasn't set aside"
    );
    let listed = personal(r#"{"Ok":{"Sessions":[{"machine":"laptop","state":"idle"}]}}"#);
    let sat_on = |answers: [String; 2]| crowded(&answers, &listed, &QUIET, "OWNER").behind;
    let bare = alone(&over("laptop", "ready"));
    assert_eq!(
        [[bare.clone(), roomy.clone()], [roomy, bare]].map(sat_on),
        [(); 2].map(|()| ["laptop is over its room (cpu) while mac has room".to_owned()]),
        "a machine a listed session sits on, holding nothing by either node, wasn't \
         counted on the row of the realm that has room: this held before a realm \
         with no room's rows were handed on, and is read so a change of it is seen"
    );
}

/// A machine its row says is off is no room for another: a stopped
/// record keeps the room its node last heard, so a machine over its
/// room beside one stopped while idle that took builds was counted
/// each hour, its owner sent to a machine that is off (round 000475,
/// F21). A stop that says no time is off as one that says its time
/// is (round 000484, F8, F16). The same row of now is room, read
/// first so the case fails where its rows stop being made as room
/// (F12).
#[test]
fn a_machine_over_its_room_beside_only_one_that_is_off_is_not_counted() {
    let laptop = over("laptop", "ready").replace(r#""holds":0,"#, r#""holds":2,"#);
    let answer = |cloud: String| {
        let cloud = idle(&cloud).replace(r#""builds":0"#, r#""builds":8"#);
        format!(r#"{{"Ok":{{"Machines":[{laptop},{cloud}]}}}}"#)
    };
    let line = "laptop is over its room (cpu) while cloud has room";
    assert_eq!(
        measured(&[answer(over("cloud", "ready"))]),
        (1.0, vec![line.to_owned()], SAYS.to_owned()),
        "a machine over its room beside one of now, over nothing and taking builds, \
         wasn't counted: the case's rows no longer read as room"
    );
    assert_eq!(
        [off("cloud"), off_said("cloud", "0")].map(|cloud| measured(&[answer(cloud)])),
        [(); 2].map(|()| (0.0, Vec::new(), SAYS.to_owned())),
        "a machine over its room was counted against the room of one that is off, \
         its stop saying its time or none"
    );
}

//! The words a row sends that a line says: what a machine is over,
//! and which machines have room.

use super::stop_tests::NONE;
use super::tests::{NOW, OTHERS, QUIET, carried, machines, off, off_said, over as row, personal};
use super::*;
use crate::hour::owing::LINE_MOST;

/// The lines behind a laptop over its room on `over`, as its row
/// words them, beside the machines with room `roomy`.
fn beside(over: &[&str], roomy: &[&str]) -> Vec<String> {
    let over: Vec<_> = over.iter().map(|word| format!(r#""{word}""#)).collect();
    let mut rows = vec![format!(
        r#"{{"name":"laptop","room":{{"over":[{}],"takes":{{"builds":0}}}}}}"#,
        over.join(",")
    )];
    rows.extend(
        roomy.iter().map(|name| {
            format!(r#"{{"name":"{name}","room":{{"over":[],"takes":{{"builds":4}}}}}}"#)
        }),
    );
    let answer = format!(r#"{{"Ok":{{"Machines":[{}]}}}}"#, rows.join(","));
    crowded(&[answer], &[], &QUIET, "OWNER").behind
}

/// The lines behind a laptop over its room on `over` beside a mac
/// with room.
fn behind(over: &[&str]) -> Vec<String> {
    beside(over, &["mac"])
}

/// The laptop's one line, saying it is over `over`.
fn over(over: &str) -> [String; 1] {
    [format!(
        "laptop is over its room ({over}) while mac has room"
    )]
}

/// What a machine is over is its node's words, however many its row
/// carries, and the line goes whole to the card and into its owner's
/// ask: the first three are said and the rest counted, as the
/// machines with room are. Each word was cut to a name's length and
/// their number to nothing (round 000490, F16; round 000494, F12).
#[test]
fn a_crowded_machine_says_three_things_it_is_over_and_counts_the_rest() {
    assert_eq!(
        behind(&["cpu", "memory", "io"]),
        over("cpu, memory, io"),
        "three things a machine is over weren't each said"
    );
    assert_eq!(
        [
            behind(&["cpu", "memory", "io", "disk"]),
            behind(&["cpu", "memory", "io", "disk", "net", "heat"]),
        ],
        [
            over("cpu, memory, io and 1 more"),
            over("cpu, memory, io and 3 more"),
        ],
        "four or six things a machine is over weren't said as three and a count"
    );
}

/// A word is made sayable before it takes one of the three places:
/// taken first, a word with no letter of a name filled a place with
/// nothing and one said twice filled two, so a row's junk hid what
/// the machine is over behind a count (round 000502, F2, F10, F16,
/// F20). Said already is judged by the sayable word, so one the row
/// sends with a mark more is the same word, and a word of a name's
/// marks alone, a dash or three stops, says nothing a machine is
/// over and takes no place either: no case read one, nor a word
/// whose first letters aren't a name's (round 000505, F2, F18, F20).
#[test]
fn a_thing_a_machine_is_over_is_made_sayable_before_it_takes_a_place() {
    assert_eq!(
        [
            behind(&["%", " ", "", "cpu"]),
            behind(&["cpu", "cpu", "memory", "cpu", "io", "memory"]),
            behind(&["%", "cpu", "cpu", "memory", "io", "disk", "disk", "net"]),
        ],
        [
            over("cpu"),
            over("cpu, memory, io"),
            over("cpu, memory, io and 2 more"),
        ],
        "a word with no letter of a name, or one said twice, took one of the three \
         places or was counted among the rest"
    );
    assert_eq!(
        [
            behind(&["cpu", "cpu%", " cpu"]),
            behind(&["-", "...", "_", "@", "cpu"]),
            behind(&["%%%%%%%%%%%%%cpu"]),
        ],
        [(); 3].map(|()| over("cpu")),
        "a word said again with a mark no name holds took a second place, or a word \
         of a name's marks alone took one, or a word was cut before it was made \
         sayable"
    );
    assert_eq!(
        behind(&["-", "5"]),
        over("5"),
        "a word of digits alone took no place, where only one with no letter or digit \
         takes none (round 000508, F5, F8)"
    );
}

/// A word is said by twelve letters at most, the longest a node says
/// being six: at a name's length, three of them pushed what the line
/// says of a stop past where its owner's ask is cut (round 000502,
/// F14). One cut says so, by its last letter: said as twelve letters
/// bare, its owner looked for a word no node says (round 000505, F3,
/// F19). The cut is of the sayable word, so a mark no name holds
/// among its letters costs it none of them.
#[test]
fn a_thing_a_machine_is_over_is_said_by_twelve_letters_and_says_where_it_is_cut() {
    let long = "swap-pressure-stall".repeat(4);
    assert_eq!(
        [
            behind(&["io", &long]),
            behind(&["io", "swap-pressur"]),
            behind(&["io", "swap-pressure"]),
            behind(&["io", "s%wap-pressure"]),
        ],
        [
            over("io, swap-pressu…"),
            over("io, swap-pressur"),
            over("io, swap-pressu…"),
            over("io, swap-pressu…"),
        ],
        "a thing a machine is over wasn't said by twelve letters at most, or one cut \
         didn't say so, or one of twelve letters said it was, or a mark no name holds \
         cost a word a letter"
    );
}

/// Two things alike in their first twelve letters are two things:
/// each is said, alike as they read, and each counted. Judged said
/// already by its cut form, the second was neither said nor counted,
/// where the line before the cut said both (round 000505, F1, F6,
/// F14, F16). One word sent twice is still one.
#[test]
fn two_things_alike_in_their_first_twelve_letters_are_each_said_and_counted() {
    let (some, full) = ("memory-pressure-some", "memory-pressure-full");
    assert_eq!(
        [
            behind(&[some, full]),
            behind(&[some, full, "cpu", "io", "disk"]),
            behind(&[some, some, "cpu"]),
        ],
        [
            over("memory-pres…, memory-pres…"),
            over("memory-pres…, memory-pres…, cpu and 2 more"),
            over("memory-pres…, cpu"),
        ],
        "two things a machine is over, alike in their first twelve letters, were said \
         or counted as one, or one sent twice as two"
    );
    // Alike for longer than a name is: said already was still judged
    // after a name's cut, so the same wrong stood at 63 letters (round
    // 000508, F3, F9, F24).
    let stem = "swap-pressure-stall".repeat(4);
    let (some, full) = (format!("{stem}-some"), format!("{stem}-full"));
    assert_eq!(
        behind(&[&some, &full, "cpu", "io"]),
        over("swap-pressu…, swap-pressu…, cpu and 1 more"),
        "two things a machine is over, alike for longer than a name is, were said or \
         counted as one"
    );
}

/// A row over its room by no word that can be said is counted, as
/// its row crowds, and its line says so: it read «()», which no case
/// held (round 000505, F10).
#[test]
fn a_machine_over_nothing_that_can_be_said_says_so() {
    assert_eq!(
        [behind(&["%", " "]), behind(&["-"])],
        [(); 2].map(|()| over("by no word that can be said")),
        "a machine whose row says it is over nothing a line can say wasn't counted, \
         or its line named what it is over as nothing"
    );
}

/// The machines with room are made sayable before three are named,
/// as what a machine is over is: taken first, three names with no
/// letter of a name counted away the one that tells its owner where
/// the work could go (round 000505, F8). A machine with room is one
/// whatever its name, so one whose name can't be said takes none of
/// the three places and is counted with the rest: dropped uncounted
/// once another could be said, three with room read as one (round
/// 000508, F1, F7). Where none can be said the line counts them.
#[test]
fn the_machines_with_room_are_each_counted_and_three_that_can_be_said_named() {
    let line = |roomy: &str| [format!("laptop is over its room (cpu) while {roomy}")];
    assert_eq!(
        [
            beside(&["cpu"], &["%", " ", "%%", "d"]),
            beside(&["cpu"], &["%", "a", "%%", "b", "c", "d", "e"]),
            beside(&["cpu"], &["%"]),
            beside(&["cpu"], &["%", "%%"]),
        ],
        [
            line("d and 3 more have room"),
            line("a, b, c and 4 more have room"),
            line("one whose name can't be said has room"),
            line("2 whose names can't be said have room"),
        ],
        "a machine with room whose name can't be said took one of the three places or \
         wasn't counted among the rest, or machines with room and no name that can \
         be said weren't counted"
    );
    // Two rows are two machines though their names read alike once
    // made sayable, or are one name; a name of digits is a name.
    assert_eq!(
        [
            beside(&["cpu"], &["build 1", "build1"]),
            beside(&["cpu"], &["mac", "mac"]),
            beside(&["cpu"], &["10"]),
        ],
        [
            line("build1, build1 have room"),
            line("mac, mac have room"),
            line("10 has room"),
        ],
        "two machines with room whose names read alike were said as one, or one \
         named by digits alone wasn't named (round 000508, F5, F9, F16)"
    );
}

/// The machines left out are worded by the same as those with room,
/// and the line names each so a machine wrongly set aside shows: one
/// whose name can't be said is counted there too. Beside one that
/// could be said it went unnamed and uncounted, where the line before
/// said a blank and counted it, and no case read a left-out list with
/// such a name (round 000508, F2, F7, F15, F22).
#[test]
fn a_machine_left_out_is_counted_whatever_its_name() {
    let says = |rows: &[String]| crowded(&[machines(rows)], &personal(NONE), &QUIET, "OWNER").says;
    let idle = |names: &[&str]| {
        names
            .iter()
            .map(|name| row(name, "ready"))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        [
            says(&[off("halted"), off("")]),
            says(&[off("%")]),
            says(&idle(&["lap top", "laptop"])),
            says(&idle(&["a", "b", "c", "", "%"])),
        ],
        [
            format!("{SAYS} (halted and 1 more are off, not judged)"),
            format!("{SAYS} (one whose name can't be said is off, not judged)"),
            format!("{SAYS} (laptop, laptop are over with no session on them, not counted)"),
            format!("{SAYS} (a, b, c and 2 more are over with no session on them, not counted)"),
        ],
        "a machine left out whose name can't be said, or reads as another's, went \
         uncounted beside one that can be said"
    );
}

/// A counted machine whose name can't be said says so, as the
/// machines with room do: its line opened with nothing, and its
/// owner was asked to move work off a machine the ask didn't name
/// (round 000508, F13, F18, F25).
#[test]
fn a_counted_machine_whose_name_cant_be_said_says_so() {
    let behind = |name: &str| {
        let held = row(name, "ready").replace(r#""holds":0,"#, r#""holds":1,"#);
        crowded(&[machines(&[held])], &personal(NONE), &QUIET, "OWNER").behind
    };
    assert_eq!(
        [behind(""), behind("%"), behind("-"), behind("7")],
        [
            ["one whose name can't be said is over its room (cpu) while mac has room"],
            ["one whose name can't be said is over its room (cpu) while mac has room"],
            ["one whose name can't be said is over its room (cpu) while mac has room"],
            ["7 is over its room (cpu) while mac has room"],
        ],
        "a counted machine whose name can't be said opened its line with nothing or a \
         mark, or one named by a digit wasn't named"
    );
}

/// What the hour counts, says and names of `realms`, each realm's
/// rows beside a mac with room, no session listed on any.
fn read(realms: &[&[String]]) -> (f64, String, Vec<String>) {
    let answers: Vec<_> = realms.iter().map(|rows| machines(rows)).collect();
    let m = crowded(&answers, &personal(NONE), &QUIET, "OWNER");
    (m.now, m.says, m.behind)
}

/// A row of now over its room on cpu, its node holding one.
fn held(name: &str) -> String {
    row(name, "ready").replace(r#""holds":0,"#, r#""holds":1,"#)
}

/// The line of a counted machine that says no name, `how` it is
/// known.
fn unnamed(how: &str) -> String {
    format!("{UNNAMED} is over its room (cpu){how} while mac has room")
}

/// The measure's words with `what` said of the machines left out.
fn left(what: &str) -> String {
    format!("{SAYS} ({what})")
}

/// A row that says no name is no other row's machine. Two of one
/// realm were one by the name neither said: two that are off said
/// as one, three left out as two, two counted as one (round 000513,
/// F2, F5, F17).
#[test]
fn rows_that_say_no_name_are_each_a_machine() {
    assert_eq!(
        [
            read(&[&[off(""), off("")]]),
            read(&[&[row("a", "ready"), row("", "ready"), row("", "ready")]]),
            read(&[&[held(""), held("")]]),
        ],
        [
            (
                0.0,
                left("2 whose names can't be said are off, not judged"),
                vec![]
            ),
            (
                0.0,
                left("a and 2 more are over with no session on them, not counted"),
                vec![]
            ),
            (2.0, SAYS.to_owned(), vec![unnamed(""), unnamed("")]),
        ],
        "two rows of one realm that say no name were read as one machine"
    );
}

/// Nor is one realm's row that says no name another realm's: a stop
/// said of one stood over another's that a link carried before it,
/// in either order, and what one node held kept in a machine
/// another's node holds nothing on (round 000513, F11). Two realms'
/// rows of one name that is said are one machine still.
#[test]
fn two_realms_rows_that_say_no_name_are_two_machines() {
    let (stopped, last, bare) = (off(""), carried("", 60, 2), row("", "ready"));
    let is_off = left(&format!("{UNNAMED} is off, not judged"));
    let past = unnamed(" as a link last carried it,");
    assert_eq!(
        [
            read(&[std::slice::from_ref(&stopped), std::slice::from_ref(&last)]),
            read(&[std::slice::from_ref(&last), std::slice::from_ref(&stopped)]),
            read(&[&[held("")], &[bare]]),
            read(&[&[held("shared")], &[row("shared", "ready")]]),
        ],
        [
            (1.0, is_off.clone(), vec![past.clone()]),
            (1.0, is_off, vec![past]),
            (
                1.0,
                left(&format!(
                    "{UNNAMED} is over with no session on it, not counted"
                )),
                vec![unnamed("")]
            ),
            (
                1.0,
                SAYS.to_owned(),
                vec!["shared is over its room (cpu) while mac has room".to_owned()]
            ),
        ],
        "a stop one realm's unnamed row says stood over another realm's unnamed row, \
         or what one realm's node holds on an unnamed machine kept another's in, or \
         two realms' rows of one name that is said were two machines"
    );
}

/// The widest line a row can word still says its stop, and that
/// another realm's row counted it, inside what an ask quotes of a
/// line: a name of 63 letters, three things of twelve and a count, a
/// stop stamped ahead, the longest said of one, and another realm's
/// count. Twelve letters to a word were chosen for that, and only
/// the number was held: a longer clause or a fourth would cut the
/// stop away again with every case green (round 000505, F9, F15).
/// Six letters are left for a count of millions. The clauses are the
/// line's own, and the case holds that the stop stamped ahead is the
/// longest said of one and three cut words longer than the words for
/// none: picked by hand, a longer clause left it green (round
/// 000508, F4, F10). The machines with room come after and aren't in
/// the sum: three names of 63 letters pass what an ask quotes, which
/// cuts among them and says so (F17, F23).
#[test]
fn the_widest_line_says_its_stop_and_whose_count_inside_what_an_ask_quotes() {
    let name = "m".repeat(70);
    let things: Vec<String> = (0..12).map(|n| format!(r#""swap-pressure-{n}""#)).collect();
    let things = format!(r#""over":[{}]"#, things.join(","));
    let stop =
        off_said(&name, &(NOW + 3600).to_string()).replace(r#""over":["cpu"]"#, r#""over":[]"#);
    let bare = carried(&name, 60, 0).replace(r#""over":["cpu"]"#, &things);
    let old = carried(&name, 7200, 2);
    let answers = [stop, bare, old].map(|row| machines(&[row]));
    let behind = crowded(&answers, &personal(NONE), &QUIET, "OWNER").behind;
    let three = "swap-pressu…, swap-pressu…, swap-pressu… and 9 more";
    let said = format!(
        "{} is over its room ({three}){PAST_A_STOP_AHEAD} {OTHERS},",
        "m".repeat(63)
    );
    let stops = [PAST_A_STOP, PAST_AN_UNTIMED_STOP, PAST_A_STOP_AHEAD].map(str::len);
    assert_eq!(
        (
            stops.iter().max(),
            OVER_UNSAID.len() <= three.chars().count()
        ),
        (stops.last(), true),
        "a stop stamped ahead is no longer the longest said of a stop, or three cut \
         words and a count no longer the longest said of what a machine is over, so \
         this case no longer builds the widest line"
    );
    assert_eq!(
        behind,
        [format!("{said} while mac has room")],
        "the widest line a row can word didn't say three things cut, a count, the \
         stop stamped ahead and another realm's count"
    );
    assert!(
        said.chars().count() + 6 <= LINE_MOST,
        "what the widest line says before the machines with room, and six letters \
         more of a count, no longer fits what an ask quotes of a line: {} of {LINE_MOST}",
        said.chars().count()
    );
}

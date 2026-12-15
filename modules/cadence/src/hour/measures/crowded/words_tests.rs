//! The words a row sends that a line says: what a machine is over,
//! and which machines have room.

use super::tests::{NOW, OTHERS, QUIET, carried, machines, off_said, personal};
use super::*;
use crate::hour::owing::LINE_MOST;

const NONE: &str = r#"{"Ok":{"Sessions":[]}}"#;

/// What it says where the stop it passed over says a time over ten
/// minutes ahead of the hour.
const PAST_AHEAD: &str = "as a link last carried it, past a stop another realm's row stamps over \
                          ten minutes ahead of this hour,";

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
/// the work could go (round 000505, F8). Where none can be said the
/// line counts them, since they have room all the same.
#[test]
fn the_machines_with_room_are_made_sayable_before_three_are_named() {
    let line = |roomy: &str| [format!("laptop is over its room (cpu) while {roomy}")];
    assert_eq!(
        [
            beside(&["cpu"], &["%", " ", "%%", "d"]),
            beside(&["cpu"], &["%", "a", "%%", "b", "c", "d", "e"]),
            beside(&["cpu"], &["%"]),
            beside(&["cpu"], &["%", "%%"]),
        ],
        [
            line("d has room"),
            line("a, b, c and 2 more have room"),
            line("one whose name can't be said has room"),
            line("2 whose names can't be said have room"),
        ],
        "a machine with room whose name can't be said took one of the three places or \
         was counted among the rest, or machines with room and no name that can be \
         said weren't counted"
    );
}

/// The widest line a row can word still says its stop, and that
/// another realm's row counted it, inside what an ask quotes of a
/// line: a name of 63 letters, three things of twelve and a count, a
/// stop stamped ahead, the longest said of one, and another realm's
/// count. Twelve letters to a word were chosen for that, and only
/// the number was held: a longer clause or a fourth would cut the
/// stop away again with every case green (round 000505, F9, F15).
/// Six letters are left for a count of millions.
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
    let said = format!(
        "{} is over its room (swap-pressu…, swap-pressu…, swap-pressu… and 9 more) \
         {PAST_AHEAD} {OTHERS},",
        "m".repeat(63)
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

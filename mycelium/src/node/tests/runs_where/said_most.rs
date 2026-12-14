//! The tests of how many lines the node's log says of what the node
//! refuses, and how long one may be. A kind of line is said sixty
//! times in the hour from its first, each kind counted apart: the
//! sixtieth is followed by a line that says at most one a minute is
//! said until the hour ends, one past it is said once sixty seconds
//! have passed since the last one said, and the first said once the
//! hour has ended follows how many went unsaid, where any did. And a
//! line that says a sprout is refused before any start of it is
//! asked stays under 500 bytes.
//!
//! An hour here is the test's own, stepped by hand on a clock that
//! stands still between steps. The minutes a line says are read of
//! the machine's clock as the sixtieth is said, which no test steps:
//! each case reads that clock before and after, and takes the line
//! made of either reading.

use std::time::{Duration, SystemTime};

use crate::lines::RefusalLine;
use crate::sprout::{RefusedAt, keys_refused};

/// How long a kind's count runs from its first line.
const HOUR: Duration = Duration::from_secs(3600);

/// What a line of a run refused opens with.
const RUN: &str = "a run is refused";

/// What a line of a sprout refused at the node's socket opens with.
const AT_NODE: &str = "a sprout is refused at the node's socket";

/// What a line of a sprout refused at a worker socket opens with.
const AT_WORKER: &str = "a sprout is refused at a worker socket";

/// What a line of a sprout that started nothing holds after its
/// asker's address.
const NOTHING: &str = "sprouted nothing";

/// Each line the log holds of a run refused, and of their count.
fn runs_said() -> Vec<String> {
    crate::lines::said_holding(RUN)
}

/// Refuses a run for each number in `whys`, and gives the line the
/// log says of each where it says one.
fn refuses(whys: std::ops::Range<usize>) -> Vec<String> {
    whys.map(|n| {
        crate::node::refused(&format!("no folder {n}"));
        format!("{RUN}: no folder {n}")
    })
    .collect()
}

/// `at` as a line says a time: its hour and minute in UTC, the whole
/// minute at or after it.
fn minute(at: SystemTime) -> String {
    let since = at
        .duration_since(SystemTime::UNIX_EPOCH)
        .expect("a time since 1970");
    let minutes = since.as_nanos().div_ceil(60_000_000_000);
    format!("{:02}:{:02}Z", minutes / 60 % 24, minutes % 60)
}

/// The line that follows the sixtieth of the kind `opening` names,
/// said as the machine's clock read `at` with `left` of its hour to
/// run.
fn ends(opening: &str, at: SystemTime, left: Duration) -> String {
    format!(
        "{opening}: at most one such line a minute is said until {}, 60 having been said in the \
         hour from the first; each ask is still answered its refusal",
        minute(at + left)
    )
}

/// The line that says `unsaid`, in words and with its noun, went
/// unsaid of the kind `opening` names, in an hour whose sixtieth was
/// said as the machine's clock read `at` with `left` of it to run.
fn went_unsaid(opening: &str, unsaid: &str, at: SystemTime, left: Duration) -> String {
    format!(
        "{opening}: {unsaid} went unsaid from {} to {}; each was answered to its asker and is in \
         no log",
        minute(at),
        minute(at + left)
    )
}

// A line is said of each run refused, and an asker may ask as often
// as it likes, so one asking without end would fill the journal
// with them. Sixty of a kind are said in the hour from the first;
// the sixtieth is followed by one line that says at most one a
// minute is said and until when, and the sixty-first, asked with
// it, is said nowhere, though its asker is answered as before.
// Another kind is counted apart, so its first line is said still.
#[tokio::test(start_paused = true)]
async fn the_sixtieth_line_of_a_kind_slows_them_for_its_hour_and_another_kind_is_said_still() {
    let early = SystemTime::now();
    let sixty = refuses(0..60);
    let late = SystemTime::now();

    let said = runs_said();
    assert_eq!(
        said.get(..60),
        Some(&sixty[..]),
        "wanted each of the first sixty said as its asker heard it, in order"
    );
    let wanted = [ends(RUN, early, HOUR), ends(RUN, late, HOUR)];
    assert!(
        said.len() == 61 && wanted.contains(&said[60]),
        "wanted one line after the sixtieth, {:?}, and the log says after it {:?}",
        wanted[0],
        said.get(60..)
    );
    assert!(
        said[60].len() < 200,
        "wanted the line that slows them under 200 bytes, and it takes {}",
        said[60].len()
    );

    refuses(60..61);

    assert_eq!(
        runs_said().len(),
        61,
        "wanted the sixty-first, asked with the sixtieth, said nowhere, so 61 lines still"
    );
    let mut log = Vec::new();
    RefusedAt::Node
        .tell("it says no words", &mut log)
        .expect("a log takes a line");
    assert_eq!(
        String::from_utf8(log).expect("words"),
        format!("{AT_NODE}: it says no words\n"),
        "wanted another kind's first line said, as each kind is counted apart"
    );
}

// A count runs for the hour from its kind's first line and no
// longer. Past the sixtieth a line is said only once sixty seconds
// have passed since the last one said: two asked with the sixtieth
// go unsaid, one asked two seconds before the hour ends is said,
// and one in the hour's last second, a second after it, goes unsaid.
// The first a second later is said, behind one line that says how
// many went unsaid and between which minutes, so whoever keeps the
// machine reads that refusals went on; the one said past sixty is
// not among them. The count begins anew with it: fifty-nine more
// are said, and the last of them slows the lines for the hour that
// began a second after the first one ended.
#[tokio::test(start_paused = true)]
async fn a_refusal_in_the_hours_last_second_goes_unsaid_and_the_next_says_how_many_did() {
    refuses(0..59);
    tokio::time::advance(Duration::from_secs(540)).await;
    let early = SystemTime::now();
    refuses(59..60);
    let late = SystemTime::now();
    // What the hour has left, 540 of its 3600 seconds having gone.
    let left = Duration::from_secs(3060);
    refuses(60..62);
    tokio::time::advance(Duration::from_secs(3058)).await;
    let slowed = refuses(62..63);
    tokio::time::advance(Duration::from_secs(1)).await;
    refuses(63..64);
    assert_eq!(
        runs_said().get(61..),
        Some(&slowed[..]),
        "wanted, of the four after the sixtieth, only the one asked 3058 seconds after it \
         said, and the one in the hour's last second said nowhere, so 62 lines"
    );

    tokio::time::advance(Duration::from_secs(1)).await;
    let first = refuses(64..65);

    let said = runs_said();
    let wanted = [
        went_unsaid(RUN, "3 such lines", early, left),
        went_unsaid(RUN, "3 such lines", late, left),
    ];
    assert!(
        said.len() == 64 && wanted.contains(&said[62]),
        "wanted the count of the unsaid first, {:?}, and the log says after the hour {:?}",
        wanted[0],
        said.get(62..)
    );
    assert!(
        said[62].len() < 200,
        "wanted the line of the count under 200 bytes, and it takes {}",
        said[62].len()
    );
    assert_eq!(
        said.get(63..),
        Some(&first[..]),
        "wanted the first refusal of the new hour said behind the count"
    );

    let more = refuses(65..123);
    assert_eq!(
        runs_said().get(64..),
        Some(&more[..]),
        "wanted the fifty-eight after it said, the count begun anew, and no line slowing them"
    );
    let early = SystemTime::now();
    let last = refuses(123..124);
    let late = SystemTime::now();
    let said = runs_said();
    let wanted = [ends(RUN, early, HOUR), ends(RUN, late, HOUR)];
    assert!(
        said.len() == 124 && said[122] == last[0] && wanted.contains(&said[123]),
        "wanted the new hour's sixtieth said and then {:?}, a whole hour of it left, and the \
         log says {:?}",
        wanted[0],
        said.get(122..)
    );
}

// Past sixty a kind's lines are slowed and not ended, so another
// asker's refusal of that kind still has its reason in the log: a
// line is said whole once sixty seconds have passed since the last
// one said, and the others go unsaid. One asked fifty-nine seconds
// after the sixtieth goes unsaid; of two asked a second later the
// first is said and the second is not; one asked sixty seconds on
// is said. What is said past sixty is not counted with the unsaid:
// the next hour's first line follows a count of two.
#[tokio::test(start_paused = true)]
async fn past_sixty_a_line_of_a_kind_is_said_once_sixty_seconds_have_passed_since_the_last() {
    let early = SystemTime::now();
    refuses(0..60);
    let late = SystemTime::now();
    tokio::time::advance(Duration::from_secs(59)).await;
    refuses(60..61);
    assert_eq!(
        runs_said().len(),
        61,
        "wanted the one asked 59 seconds after the sixtieth said nowhere, so 61 lines still"
    );

    tokio::time::advance(Duration::from_secs(1)).await;
    let minute_on = refuses(61..63);
    assert_eq!(
        runs_said().get(61..),
        minute_on.get(..1),
        "wanted the first asked sixty seconds after the sixtieth said whole, and the one \
         asked with it said nowhere"
    );

    tokio::time::advance(Duration::from_secs(60)).await;
    let later = refuses(63..64);
    assert_eq!(
        runs_said().get(62..),
        Some(&later[..]),
        "wanted the one asked sixty seconds after the last one said to be said whole"
    );

    tokio::time::advance(HOUR).await;
    let first = refuses(64..65);
    let said = runs_said();
    let wanted = [
        went_unsaid(RUN, "2 such lines", early, HOUR),
        went_unsaid(RUN, "2 such lines", late, HOUR),
    ];
    assert!(
        said.len() == 65 && wanted.contains(&said[63]) && said[64] == first[0],
        "wanted {:?}, the two said past sixty not among them, and then the new hour's first \
         line, and the log says after the hour {:?}",
        wanted[0],
        said.get(63..)
    );
}

// The count of the unsaid is said only where a line went unsaid, and
// says one as one. An hour whose sixty were said and one more
// refused says of the first after it that 1 such line went unsaid;
// an hour whose sixty were said and none refused after says nothing
// of a count, only the next hour's first line.
#[tokio::test(start_paused = true)]
async fn an_hour_that_left_one_line_unsaid_says_one_and_an_hour_that_left_none_says_no_count() {
    let early = SystemTime::now();
    refuses(0..60);
    let late = SystemTime::now();
    refuses(60..61);
    tokio::time::advance(HOUR).await;

    let first = refuses(61..62);

    let said = runs_said();
    let wanted = [
        went_unsaid(RUN, "1 such line", early, HOUR),
        went_unsaid(RUN, "1 such line", late, HOUR),
    ];
    assert!(
        said.len() == 63 && wanted.contains(&said[61]) && said[62] == first[0],
        "wanted {:?} and then the new hour's first line, and the log says after the hour {:?}",
        wanted[0],
        said.get(61..)
    );

    refuses(62..121);
    assert_eq!(
        runs_said().len(),
        123,
        "wanted the new hour's other fifty-nine said and the line that slows them, so 123"
    );
    tokio::time::advance(HOUR).await;
    let first = refuses(121..122);

    assert_eq!(
        runs_said().get(123..),
        Some(&first[..]),
        "wanted the third hour's first line alone, no line having gone unsaid in the second"
    );
}

// The line of a sprout refused at the node's own socket is written
// to the node's log by its own writer, not through the lines said
// of a run, so it is held to the bound where it is written: the
// sixtieth in an hour is followed by the line that slows them, and
// the sixty-first, told with it, is written nowhere.
#[test]
fn the_sixty_first_sprout_refused_at_the_nodes_socket_in_an_hour_is_written_to_no_log() {
    let mut log = Vec::new();
    let early = SystemTime::now();
    let whys: Vec<String> = (0..61).map(|n| format!("it names {n}")).collect();
    for why in &whys {
        RefusedAt::Node
            .tell(why, &mut log)
            .expect("a log takes a line");
    }
    let late = SystemTime::now();

    let log = String::from_utf8(log).expect("words");
    let written: Vec<&str> = log.lines().collect();
    let sixty: Vec<String> = (whys[..60].iter())
        .map(|why| format!("{AT_NODE}: {why}"))
        .collect();
    assert_eq!(
        written.get(..60),
        Some(&sixty.iter().map(String::as_str).collect::<Vec<_>>()[..]),
        "wanted each of the first sixty written as it was told, in order"
    );
    let wanted = [ends(AT_NODE, early, HOUR), ends(AT_NODE, late, HOUR)];
    assert!(
        written.len() == 61 && wanted.iter().any(|line| line == written[60]),
        "wanted one line after the sixtieth, {:?}, and none of the sixty-first, and the log \
         holds after it {:?}",
        wanted[0],
        written.get(60..)
    );
}

// Each kind has a count of its own. Fifty-nine lines of each of the
// four, said by turns on one thread, are 236 lines, near four times
// the most one kind is said in an hour: each is said, in order, and
// no line says a kind's lines have ended, as one would were two
// kinds counted as one.
#[test]
fn fifty_nine_lines_of_each_kind_said_by_turns_are_each_said_and_none_ends_a_kind() {
    let mut at_node = Vec::new();
    let mut wanted = [const { Vec::new() }; 4];
    for n in 0..59 {
        crate::node::refused(&format!("no folder {n}"));
        wanted[0].push(format!("{RUN}: no folder {n}"));
        let nothing = format!("cell {n} {NOTHING}: no machine takes it");
        RefusalLine::SproutedNothing.say(&nothing);
        wanted[1].push(nothing);
        RefusalLine::AtWorker.say_why(&format!("no hold {n}"));
        wanted[2].push(format!("{AT_WORKER}: no hold {n}"));
        RefusedAt::Node
            .tell(&format!("no quest {n}"), &mut at_node)
            .expect("a log takes a line");
        wanted[3].push(format!("{AT_NODE}: no quest {n}"));
    }

    let at_node = String::from_utf8(at_node).expect("words");
    let said = [
        runs_said(),
        crate::lines::said_holding(NOTHING),
        crate::lines::said_holding(AT_WORKER),
        at_node.lines().map(str::to_owned).collect(),
    ];
    for (kind_said, kind_wanted) in said.iter().zip(&wanted) {
        assert_eq!(
            kind_said, kind_wanted,
            "wanted the 59 lines of a kind said, each once and in order, and no line of its count"
        );
    }
}

// A line written for the node's socket is escaped as the log's
// lines are. A why that holds a line break is one line with its
// break escaped, so no asker writes a line of its own making under
// a refusal's.
#[test]
fn a_sprout_refused_at_the_nodes_socket_for_a_why_with_a_line_break_is_one_escaped_line() {
    let mut log = Vec::new();
    RefusedAt::Node
        .tell("no quest\na run is refused: made up", &mut log)
        .expect("a log takes a line");
    assert_eq!(
        String::from_utf8(log).expect("words"),
        format!("{AT_NODE}: no quest\\na run is refused: made up\n"),
        "wanted one line, the why's break escaped as the log's lines are"
    );
}

// A pipe keeps one write whole up to a limit of its own, 512 bytes
// on some systems, and a line past it may land in two parts with
// another's words between. The longest line said of a sprout refused
// before any start is asked is of one that names more taints than it
// may: its refusal ends on the call, and so on the realm's name. It
// is held under 500 bytes at either socket for a realm named in 200
// bytes and a count said in twenty digits, eighteen more than here.
// The refusal of words too long, said at a worker socket alone and
// reached by no call from here, is the shorter by its own text.
#[test]
fn the_longest_line_of_a_sprout_refused_early_is_under_500_bytes_in_a_realm_of_200() {
    let realm = "r".repeat(200);
    let keys: Vec<String> = (0..33).map(|n| format!("key-{n}")).collect();
    let many = keys_refused(&keys, &realm).expect("33 taints are more than a sprout names");
    let long = keys_refused(&["e".repeat(65)], &realm).expect("65 characters are too many");
    assert!(
        many.len() > long.len(),
        "wanted the refusal for the count the longer of the two, so it is the one measured: \
         {} and {}",
        many.len(),
        long.len()
    );
    for at in [RefusedAt::Worker, RefusedAt::Node] {
        let line = at.said(&many);
        assert!(
            line.len() + 18 < 500,
            "wanted the line of {at:?} under 500 bytes with a count of twenty digits, and it \
             takes {}",
            line.len() + 18
        );
    }
}

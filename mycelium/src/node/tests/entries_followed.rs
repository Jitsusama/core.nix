//! The tests of a session's entries followed: an ask that says
//! `follow` is answered what the log holds and then each entry as
//! the reader says it, and one that doesn't is answered as it was
//! before the word. A follow asked on the session's own machine
//! stands for as long as its asker takes its lines, ended by no
//! clock; one made over a link is answered for as long as an ask
//! is, and cut. What ends one that stands is `entries_ended.rs`'s.
//!
//! Each asker speaks the node's socket in JSON as written, or a
//! link's end's words where it asks for another machine
//! ([`entering_afar`]), and each time that passes does so on a
//! clock the case holds ([`passes`]), so no case waits a beat out.
//! Until a case holds it the node's beat runs on the machine's own,
//! so a follow's end is read past each beat a busy machine had the
//! node say first ([`followed_to_its_end`]).

use super::entries_afar::{asks as asks_afar, asks_as, made_by_tern};
use super::entries_said::{
    Said, as_far_as, asks, entering, entries_of, entry, handed, next, passes, reader_saying, rest,
    said_its_reader_failed, skiff,
};
use super::makers::MAKER;
use super::recalled::socket_in;
use super::*;

/// How long a followed ask says nothing before its node says so,
/// as the page has it.
pub(super) const QUIET_EVERY: Duration = Duration::from_secs(15);

/// How long an ask made over a link is answered for, as the page
/// has it: a follow asked on its own machine stands past it.
const LONGEST: Duration = Duration::from_secs(300);

/// How long the asker of a follow that stands has to take a line
/// the node wrote it, as the page has it.
const LAST_WITHIN: Duration = Duration::from_secs(30);

/// The least time a node's clock tells apart: it counts whole
/// milliseconds and rounds a time to come up to the next.
const TICK: Duration = Duration::from_millis(1);

/// How many turns a case gives the node's tasks to do all they can
/// with nothing waited for. A count and no time: what a node does
/// of an answer its asker takes no more of passes through a
/// handful of tasks, a turn each, and waits on nothing outside it.
const TURNS: usize = 64;

/// The line a node refuses an ask to follow by while it answers as
/// many as it follows at once.
const BUSY: &str = "8 asks to follow a session's entries are being answered here already, the \
                    most at once: ask without following, and follow again once one has ended";

/// The line a node refuses an ask that follows nothing by while it
/// answers as many of those as it answers at once.
const READS_BUSY: &str = "4 asks for a session's entries are being answered here already, the \
                          most at once: ask again once one has ended";

/// An ask to follow the entries of the session `session`, whole.
pub(super) fn follows(session: &str) -> Value {
    json!({"Entries": {"session": session, "follow": true}})
}

/// Gives the node's tasks [`TURNS`] turns with nothing waited for,
/// so a clock the case holds stays where it is.
async fn turns() {
    for _ in 0..TURNS {
        tokio::task::yield_now().await;
    }
}

/// The line `said` holds next where it holds one whole now, and
/// none where it doesn't or has ended. Nothing is waited for: a
/// clock a case holds is set on by a wait, to the next time
/// anything waits for.
async fn at_once(said: &mut Said) -> Option<String> {
    tokio::select! {
        biased;
        line = said.next_line() => line.expect("the node's line is read"),
        () = std::future::ready(()) => None,
    }
}

/// Holds the clock and has the asker of `said`, a follow that
/// stands whose reader has said more than a connection holds,
/// leave a line untaken on it. A mebibyte is taken first, with
/// nothing waited for, which is each line the node began before
/// the clock was held: the line its write waits on after that was
/// begun on the held clock, so its 30 seconds are counted from
/// that line's beginning and by nothing else. A moment short of
/// them the log says no hang-up, and a moment past them it says
/// one. Answers the bytes of the pieces it took.
async fn left_a_line_for_30_seconds(said: &mut Said) -> usize {
    tokio::time::pause();
    let (mut taken, mut idle) = (0, 0);
    while taken < 1024 * 1024 {
        let Some(line) = at_once(said).await else {
            idle += 1;
            assert!(
                idle <= TURNS * TURNS,
                "the node writes on while its asker takes"
            );
            tokio::task::yield_now().await;
            continue;
        };
        idle = 0;
        let line = serde_json::from_str::<Value>(&line).expect("the node says JSON");
        let piece = line.get("Out").and_then(Value::as_str);
        let piece = piece.unwrap_or_else(|| panic!("the answer ended as {line}"));
        taken += run::bytes(piece).expect("a piece is base64").len();
    }
    let hung_up = || crate::lines::said_holding("hung up on").len();
    turns().await;
    tokio::time::advance(LAST_WITHIN.saturating_sub(TICK)).await;
    turns().await;
    assert_eq!(
        hung_up(),
        0,
        "a moment short of 30 seconds the asker is not hung up on"
    );
    tokio::time::advance(TICK * 2).await;
    turns().await;
    assert_eq!(hung_up(), 1, "and a moment past them it is");
    tokio::time::resume();
    taken
}

/// Skiff as a machine that reads tern as the one that made it, its
/// reader the one [`reader_saying`] left in `dir`, and this process
/// read as its end of a link.
pub(super) fn afar(dir: &Path) -> Shared<Memory> {
    let mut node = made_by_tern(dir);
    asks_as(dir, false);
    node.entries = entries_with(&socket_in(dir)).into();
    node
}

/// What `node` says of the entries `asked` names, which its link's
/// end says tern asked over a link its key proved, once it has said
/// that skiff's reader reads them.
pub(super) async fn entering_afar(node: &Shared<Memory>, asked: Value) -> Said {
    let mut said = asks_afar(node, (MAKER, true, true), asked).await;
    assert_eq!(
        next(&mut said).await,
        json!({"Ok": {"Entering": {"machine": "skiff"}}}),
        "the node says first that skiff's reader reads them"
    );
    said
}

/// The most beats [`past_each_beat`] passes over before the bytes
/// it reads for are whole: a minute of the node saying nothing,
/// twice the patience one line is given.
const BEATS_PASSED: usize = 4;

/// The bytes `said` holds next, a piece at a time, until they come
/// to `whole`'s length, each `Quiet` said among them passed over:
/// once a case has let the clock go the node's beat runs on the
/// machine's own again. A node that says beat after beat and never
/// the bytes fails the case here, past [`BEATS_PASSED`] of them.
async fn past_each_beat(said: &mut Said, whole: &str) -> String {
    let mut bytes = Vec::new();
    let mut beats = 0;
    while bytes.len() < whole.len() {
        let line = next(said).await;
        if line == json!("Quiet") {
            beats += 1;
            assert!(
                beats <= BEATS_PASSED,
                "wanted {} bytes said within {BEATS_PASSED} beats: the node said {beats} \
                 beats and {} of the bytes",
                whole.len(),
                bytes.len()
            );
            continue;
        }
        let piece = line.get("Out").and_then(Value::as_str);
        let piece = piece.unwrap_or_else(|| panic!("the answer ended as {line}"));
        bytes.extend(run::bytes(piece).expect("a piece is base64"));
    }
    String::from_utf8(bytes).expect("what the reader said is text")
}

/// What `said` ends with once the time an ask is answered for has
/// passed, `already` of it having passed before, and that nothing
/// but that came first. No more than that time passes in all: the
/// node hangs up on an asker not long after it.
async fn ended_at_its_time(said: &mut Said, already: Duration) -> Value {
    passes(entries::LONGEST.saturating_sub(already)).await;
    let (more, ended) = rest(said).await;
    assert_eq!(more, "", "nothing more is said first");
    ended
}

/// What `said`, the answer to a follow over a link, ends with once
/// its time has passed ([`ended_at_its_time`]), each `Quiet` said
/// first passed over, however many. Until a case holds the clock
/// the node's beat runs on the machine's own: where fifteen seconds pass
/// there between an answer's last line and here, the node has said so,
/// truly, and a case that took that line for the answer's end fails on a
/// busy machine. It ends as the answer does, which the node cuts at its
/// time, each line waited for no longer than [`next`] waits.
async fn followed_to_its_end(said: &mut Said, already: Duration) -> Value {
    let mut ended = ended_at_its_time(said, already).await;
    while ended == json!("Quiet") {
        let (more, after) = rest(said).await;
        assert_eq!(more, "", "nothing more is said first");
        ended = after;
    }
    ended
}

// An ask that doesn't say `follow` is told nothing while its reader
// is quiet, however long: the beat is a follow's alone, so an asker
// that never learned the word reads no line it doesn't know.
#[tokio::test]
async fn an_ask_that_follows_nothing_is_said_no_quiet_while_its_reader_says_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let lines = entry("e1", 5);
    reader_saying(dir.path(), &lines, "sleep 30");
    let _node = skiff(dir.path());

    let mut said = entering(dir.path(), &entries_of("s-a")).await;
    assert_eq!(as_far_as(&mut said, &lines).await, lines, "the entry");
    passes(QUIET_EVERY).await;
    passes(QUIET_EVERY).await;
    let ended = ended_at_its_time(&mut said, QUIET_EVERY * 2).await;
    assert_eq!(
        ended["Cut"]["after"],
        json!("e1"),
        "the next line is its end: {ended}"
    );
}

// The portal's ask of 11 December 2026: a page that shows a session
// asks its entries again on a timer, since an ask ends once the
// reader has caught up. An ask says `follow` instead, and the node,
// which reads no log, hands the reader the word as the ask said it:
// the reader is what stays. An ask that doesn't say it hands the
// reader no such word, as before.
#[tokio::test]
async fn a_follow_is_handed_to_the_reader_as_the_ask_said_it_and_a_read_is_handed_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let lines = entry("e1", 5);
    reader_saying(dir.path(), &lines, "true");
    let _node = skiff(dir.path());

    let ask = json!({"Entries": {"session": "s-a", "after": "e0", "follow": true}});
    let mut said = entering(dir.path(), &ask).await;
    let (text, ended) = rest(&mut said).await;
    assert_eq!((text, ended), (lines.clone(), json!("Ended")), "a follow");
    assert_eq!(
        handed(dir.path()),
        Some(json!({"session": "s-a", "after": "e0", "follow": true})),
        "the reader is handed the word"
    );

    let mut said = entering(dir.path(), &entries_of("s-a")).await;
    let (text, ended) = rest(&mut said).await;
    assert_eq!((text, ended), (lines, json!("Ended")), "a read");
    assert_eq!(
        handed(dir.path()),
        Some(json!({"session": "s-a"})),
        "and a read is handed none"
    );
}

// A session that writes nothing for a while and an answer that has
// died look the same to an asker that follows: nothing comes. So
// the node that runs the reader says `Quiet` once it has sent
// nothing for 15 seconds, and again each 15 that nothing is sent,
// and the asker needs no clock of its own to guess by. Asked on the
// session's own machine the answer is ended by no clock, so what it
// is said at the time an ask made over a link is cut is the beat
// again.
#[tokio::test]
async fn a_follow_that_is_sent_nothing_is_said_quiet_each_fifteen_seconds() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let lines = entry("e1", 5);
    reader_saying(dir.path(), &lines, "sleep 30");
    let _node = skiff(dir.path());

    let mut said = entering(dir.path(), &follows("s-a")).await;
    assert_eq!(as_far_as(&mut said, &lines).await, lines, "the entry");
    passes(QUIET_EVERY).await;
    assert_eq!(next(&mut said).await, json!("Quiet"), "the first beat");
    passes(QUIET_EVERY).await;
    assert_eq!(next(&mut said).await, json!("Quiet"), "the second");
    passes(LONGEST.saturating_sub(QUIET_EVERY * 2)).await;
    assert_eq!(
        next(&mut said).await,
        json!("Quiet"),
        "and at 300 seconds the beat again, no end"
    );
}

// A follow made over a link is answered for an ask's time, and one
// past it has not failed for having sent no entry: its session
// wrote none. It is cut as any ask is, after the entry it named, so
// its asker asks again by the answer's own word and reads no
// failure's prose to learn to; and the log, which says a reader
// that failed, says nothing of it.
#[tokio::test]
async fn a_follow_past_its_time_that_sent_no_entry_is_cut_after_the_entry_it_named() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let header = "{\"type\":\"header\",\"header\":{\"id\":\"s-a\"}}\n";
    reader_saying(dir.path(), header, "sleep 30");
    let link = afar(dir.path());

    let ask = json!({"session": "s-a", "after": "e7", "follow": true});
    let mut said = entering_afar(&link, ask).await;
    assert_eq!(as_far_as(&mut said, header).await, header, "the header");
    let ended = followed_to_its_end(&mut said, Duration::ZERO).await;
    assert_eq!(
        ended,
        json!({"Cut": {"after": "e7", "why": "an ask for entries is answered for 300 seconds \
                                             at most: ask again after this entry"}}),
        "cut after the entry the ask named"
    );
    assert!(!said_its_reader_failed(), "and the log says no failure");
}

// And one that named no entry is cut with none named, which says to
// ask again for the whole: a `Cut` still, and no failure.
#[tokio::test]
async fn a_follow_past_its_time_that_named_no_entry_and_sent_none_is_cut_naming_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let header = "{\"type\":\"header\",\"header\":{\"id\":\"s-a\"}}\n";
    reader_saying(dir.path(), header, "sleep 30");
    let link = afar(dir.path());

    let ask = json!({"session": "s-a", "follow": true});
    let mut said = entering_afar(&link, ask).await;
    assert_eq!(as_far_as(&mut said, header).await, header, "the header");
    let ended = followed_to_its_end(&mut said, Duration::ZERO).await;
    assert_eq!(
        ended,
        json!({"Cut": {"why": "an ask for entries is answered for 300 seconds at most: ask \
                              again"}}),
        "cut with no entry named"
    );
    assert!(!said_its_reader_failed(), "and the log says no failure");
}

// A beat said before a follow's time is up is no end of it: an asker
// that has read `Quiet` reads the cut after it all the same, with
// the entry to ask again after. So an agents' machine slow enough for the
// node to say a beat before a case holds the clock changes nothing of how
// the answer ends. Asked over a link, as each follow is that has a time.
#[tokio::test]
async fn a_follow_said_quiet_and_then_past_its_time_is_cut_after_the_beat() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let lines = entry("e1", 5);
    reader_saying(dir.path(), &lines, "sleep 30");
    let link = afar(dir.path());

    let ask = json!({"session": "s-a", "follow": true});
    let mut said = entering_afar(&link, ask).await;
    assert_eq!(as_far_as(&mut said, &lines).await, lines, "the entry");
    passes(QUIET_EVERY).await;
    // Read here, the beat is said before the clock is set on to the
    // answer's end: set on with the beat unread, this case read the
    // end and no beat before it.
    assert_eq!(next(&mut said).await, json!("Quiet"), "the beat");
    let ended = followed_to_its_end(&mut said, QUIET_EVERY).await;
    assert_eq!(
        ended,
        json!({"Cut": {"after": "e1", "why": "an ask for entries is answered for 300 seconds \
                                             at most: ask again after this entry"}}),
        "the beat passed over, and the cut after it"
    );
}

// A follow holds its turn for as long as an ask is answered, so
// follows take turns of their own: the pages a person keeps open
// never have a read refused, and the reads never a follow. Eight
// are followed at once beside four read, and a ninth is refused at
// once in words of its own, which say what to do instead.
#[tokio::test]
async fn eight_follows_are_answered_at_once_beside_four_reads_and_a_ninth_is_refused() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    reader_saying(dir.path(), &entry("e1", 5), "sleep 30");
    let _node = skiff(dir.path());

    let mut held = Vec::new();
    for nth in 1..=4 {
        let mut said = asks(dir.path(), &entries_of("s-a")).await;
        let first = next(&mut said).await;
        assert!(first["Ok"].get("Entering").is_some(), "read {nth}: {first}");
        held.push(said);
    }
    for nth in 1..=8 {
        let mut said = asks(dir.path(), &follows("s-a")).await;
        let first = next(&mut said).await;
        assert!(
            first["Ok"].get("Entering").is_some(),
            "follow {nth}: {first}"
        );
        held.push(said);
    }
    let mut ninth = asks(dir.path(), &follows("s-a")).await;
    assert_eq!(
        next(&mut ninth).await,
        json!({"Err": BUSY}),
        "a ninth follow is refused in words of its own"
    );
    let mut fifth = asks(dir.path(), &entries_of("s-a")).await;
    assert_eq!(
        next(&mut fifth).await,
        json!({"Err": READS_BUSY}),
        "and a fifth read as it was"
    );
}

// A follow asked on the session's own machine is ended by no
// clock. Cut each 300 seconds and asked again, a session at rest
// had a reader run for it twelve times an hour, for nothing. The
// reader here says what it is handed by a pipe: at the time an ask
// made over a link is cut, and an hour on, the answer has not
// ended, and what the reader is handed then is said on the answer
// the follow began. Only the reader it began with says anything
// there: a node starts one reader for an ask and none again.
#[tokio::test]
async fn a_follow_asked_on_its_own_machine_stands_past_300_seconds_with_the_reader_it_began_with() {
    use std::io::Write as _;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let more = dir.path().join("more");
    let made = std::process::Command::new("mkfifo")
        .arg(&more)
        .status()
        .expect("mkfifo runs");
    assert!(made.success(), "a pipe the reader is handed more by");
    // Held open here to the case's end, so the reader's read of it
    // ends only as the reader does.
    let handing = fs::OpenOptions::new().read(true).write(true).open(&more);
    let mut handing = handing.expect("the pipe is opened");
    let first = entry("e1", 5);
    reader_saying(dir.path(), &first, &format!("cat '{}'", more.display()));
    let _node = skiff(dir.path());

    let mut said = entering(dir.path(), &follows("s-a")).await;
    assert_eq!(
        as_far_as(&mut said, &first).await,
        first,
        "what the log held"
    );
    passes(LONGEST).await;
    assert_eq!(
        next(&mut said).await,
        json!("Quiet"),
        "at 300 seconds a beat, and no end"
    );
    passes(Duration::from_secs(3600)).await;
    assert_eq!(
        next(&mut said).await,
        json!("Quiet"),
        "and an hour on the same"
    );
    let second = entry("e2", 5);
    (handing.write_all(second.as_bytes())).expect("the reader is handed more");
    assert_eq!(
        past_each_beat(&mut said, &second).await,
        second,
        "what was written since is said on the answer the follow began"
    );
}

// What stands in the clock's place for an asker that stays and
// takes nothing: one that has not taken a line 30 seconds after the
// node wrote it is hung up on, with no last line, and the node's
// log says so once, naming the asker by what it asked, the
// session's id and the entry it asked after, and by nothing else.
// The asker that comes back asks again after the last entry it
// took whole and is said each entry after that one, none missing
// and none twice: the second whole, where the node cuts the answer
// at the bytes one ask is answered, the bound a follow that stands
// keeps, and the third once it asks after the second as that cut
// says. The reader here does as the harness's: it says what
// follows the entry it is asked after, and stays until the node
// lets go of its input. The 30 seconds are the bound itself: the
// case holds the clock from before the node begins the line its
// asker leaves, so a moment short of them the asker has not been
// hung up on, and a moment past them it has.
#[tokio::test]
async fn a_follower_that_takes_no_line_for_30_seconds_is_hung_up_on_and_asking_again_loses_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    // The second is more than a connection and the pieces that wait
    // hold between them, so the node's write of it waits on its asker.
    let entries = [entry("e1", 5), entry("e2", 4 * 1024 * 1024), entry("e3", 5)];
    let [first, second, third] = &entries;
    for (name, line) in ["e1", "e2", "e3"].iter().zip(&entries) {
        fs::write(dir.path().join(name), line).expect("an entry is left");
    }
    let then = format!(
        "cd '{}'; case \"$ask\" in *'\"after\":\"e2\"'*) cat e3 ;; \
         *'\"after\":\"e1\"'*) cat e2 e3 ;; *) cat e1 e2 e3 ;; esac; cat > /dev/null",
        dir.path().display()
    );
    reader_saying(dir.path(), "", &then);
    let _node = skiff(dir.path());

    let follows_after =
        |after: &str| json!({"Entries": {"session": "s-a", "after": after, "follow": true}});
    let mut said = entering(dir.path(), &follows_after("e0")).await;
    assert_eq!(
        as_far_as(&mut said, first).await,
        *first,
        "the first entry, taken whole"
    );
    // A piece of the second has the reader have said it whole, so
    // from here the node waits on nothing but its asker.
    let mut taken = past_each_beat(&mut said, "t").await.len();
    taken += left_a_line_for_30_seconds(&mut said).await;
    let left = async {
        while let Ok(Some(line)) = said.next_line().await {
            // The line it was hung up on within reads as none, and a
            // beat said while the reader had the second yet to say
            // ends nothing.
            let line = serde_json::from_str::<Value>(&line).unwrap_or_default();
            let piece = line.get("Out").and_then(Value::as_str);
            let ends = !line.is_null() && piece.is_none() && line != json!("Quiet");
            assert!(!ends, "no last line: {line}");
            taken += piece.map_or(0, |piece| run::bytes(piece).map_or(0, |piece| piece.len()));
        }
    };
    tokio::time::timeout(PATIENCE, left)
        .await
        .expect("the asker is hung up on");
    assert!(
        taken < second.len(),
        "the second entry was never taken whole: {taken} bytes of {}",
        second.len()
    );

    let mut said = entering(dir.path(), &follows_after("e1")).await;
    let again = past_each_beat(&mut said, second).await;
    assert!(
        again == *second,
        "asked again after the first, the second and no other: {} bytes of {}",
        again.len(),
        second.len()
    );
    let cut = next(&mut said).await;
    assert_eq!(
        cut,
        json!({"Cut": {"after": "e2", "why": "an ask for entries is answered 262144 bytes at \
                                             most: ask again after this entry"}}),
        "cut at the bytes one ask is answered in the node's tests, which no follow outstands"
    );
    let mut said = entering(dir.path(), &follows_after("e2")).await;
    assert_eq!(
        past_each_beat(&mut said, third).await,
        *third,
        "and asked again after the second, the third: none missing, none twice"
    );
    assert_eq!(
        handed(dir.path()),
        Some(json!({"session": "s-a", "after": "e2", "follow": true})),
        "each asked of the reader after the entry its asker took last"
    );
    assert_eq!(
        crate::lines::said_holding("hung up on"),
        [
            "a follow of session s-a, asked after entry e0, was hung up on: its asker took no \
             line within 30 seconds"
        ],
        "the log says the hang-up once, naming what was asked and no more"
    );
}

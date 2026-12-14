//! What a worker's end sends a machine held by its reach: no line a
//! worker can't use and none whose sayer it is left untold of, until
//! an answer judges it. Each is held for it by no hour, across the
//! link's end and an end killed past a keep or as the hold began, and
//! sent once it is judged one of the person's own.

use super::told::{a_steer_numbered, costs, one_more_than_few};
use super::*;

mod handed;
mod turns;

/// Two hours, in milliseconds: past the hour a line held as from a
/// worker is kept.
const TWO_HOURS: i64 = 2 * 3_600_000;

/// As many lines as a link holds for a machine a reach holds, as the
/// retries' row gives it.
const MOST: usize = 4096;

/// A session of skiff's that says TIDE01's lines, on `store`.
fn tide_speaks(store: &Memory) {
    let tide = json!({"session": "tide01", "addresses": ["TIDE01"], "groups": ["#crew"]});
    store.start_here("tide01", tide, true);
}

/// Skiff's end of a link tern dialled, in a folder of its own under
/// `dir` called `name`, behind a node that answers nothing of what
/// it guards until `answers` is set and then that it guards none:
/// tern has greeted it and said nothing of its machine yet, and how
/// the end comes to end is given with it.
async fn skiff_in(
    dir: &std::path::Path,
    name: &str,
    store: &Memory,
    answers: &Arc<AtomicBool>,
) -> (FarLines, WriteHalf<DuplexStream>, Starting, Ended) {
    skiff_guarding_in(dir, name, store, (answers, &[], false)).await
}

/// As [`skiff_in`], behind a node that answers, once `answers` is
/// set, that it guards `guards`, and that where `relays` is
/// nobody's worker, so tells of the sessions living through its
/// other links.
async fn skiff_guarding_in(
    dir: &std::path::Path,
    name: &str,
    store: &Memory,
    (answers, guards, relays): (&Arc<AtomicBool>, &'static [&'static str], bool),
) -> (FarLines, WriteHalf<DuplexStream>, Starting, Ended) {
    let folder = dir.join(name);
    std::fs::create_dir(&folder).expect("a folder");
    let mut starting = skiff_starting(&folder, costs(), &Arc::new(AtomicBool::new(false)));
    starting.relays = relays;
    let answered = Arc::clone(answers);
    asks_by(&mut starting, move || {
        if answered.load(Ordering::SeqCst) {
            Guarded::of(guards)
        } else {
            Guarded::of_no_node()
        }
    });
    let opens = (starting, &opening("tern")[..]);
    let (mut lines, far, starting, ended) =
        skiff_dialled_until(realm("skiff"), &folder, store.clone(), opens).await;
    heard_until(&mut lines, |frame| matches!(frame, Frame::Machine(_))).await;
    (lines, far, starting, ended)
}

/// As [`skiff_in`], tern let in by a worker's way, behind a node that
/// never answers.
async fn skiff_reached_by_a_worker(
    dir: &std::path::Path,
    store: &Memory,
) -> (FarLines, WriteHalf<DuplexStream>, Ended) {
    let starting = skiff_starting(dir, costs(), &Arc::new(AtomicBool::new(false)));
    let (home, store) = (top_and_child(dir, None), store.clone());
    let (near, far) = tokio::io::duplex(1 << 20);
    let (reading, writing) = tokio::io::split(near);
    let ended = tokio::spawn(async move {
        let end = Connection {
            worker: true,
            ..connection(reading, writing)
        };
        run(store, &realm("skiff"), end, Some(home), Some(starting)).await
    });
    let (far_reading, mut far) = tokio::io::split(far);
    says(&mut far, &opening("tern")).await;
    let mut lines = BufReader::new(far_reading).lines();
    heard_until(&mut lines, |frame| matches!(frame, Frame::Machine(_))).await;
    (lines, far, ended)
}

/// Says `id` on `store` to a group no session of tern's hears, and
/// after it a line to nobody, and gives what tern hears until that
/// second line, which is sent to any end. The second says it was
/// sent before any link here reaches back to, so no catch-up reads
/// it: it goes only as the store tells of it, behind the first,
/// and its going says the first was judged.
async fn says_to_the_crew(store: &Memory, lines: &mut FarLines, id: &str, n: usize) -> Vec<Frame> {
    let marker = recent(TWO_HOURS / 8, "TIDE01", n);
    said(store, id, "#crew");
    said(store, &marker, "#nobody");
    let heard = heard_until(lines, |frame| message_of(frame, &marker)).await;
    assert!(
        went(&heard, &[&marker]),
        "the link stands and sends the second line: {heard:?}"
    );
    heard
}

/// Says `id` on `store` as the session `from`, to a group that goes
/// to any end.
fn says_as(store: &Memory, id: &str, from: &str) {
    let body = json!({"id": id, "from": from, "to": ["#nobody"], "text": "said"});
    store.send_here(id, body);
}

/// Says `id` on `store` as a word skiff heard over its link with
/// gull, to a group no session of tern's hears.
fn heard_from_gull(store: &Memory, id: &str) {
    let body = json!({"id": id, "to": ["#crew"], "text": "said", "heardFrom": "gull"});
    store.send_here(id, body);
}

/// Has the link's clock alone run on until skiff's log holds a line
/// with `words`, as a keep says one, and answers whether it came to
/// within three keeps.
async fn keeps_until_said(words: &str) -> bool {
    tokio::time::pause();
    let says_it = async {
        while crate::lines::said_holding(words).is_empty() {
            tokio::time::sleep(KEEP_EVERY / 4).await;
        }
    };
    let said_it = tokio::time::timeout(3 * KEEP_EVERY, says_it).await;
    tokio::time::resume();
    said_it.is_ok()
}

/// Has the link's clock alone run `long` on, a count of whole keeps,
/// and an eighth of a keep more, so that each keep due in `long` is
/// done as this returns. A stopped clock moves to what is due next
/// only once all due before it is done, and what falls due in the
/// millisecond a wait ends in may be woken and not yet run, the
/// case's own body going first. A wait of whole keeps begun in the
/// millisecond its link began in ends in a keep's own, and that keep
/// then writes on the clock that runs, behind whatever the case does
/// next. The eighth more ends the wait in no keep's millisecond, nor
/// in that of a quarter of a keep, which other waits here count by.
async fn keeps_run(long: Duration) {
    tokio::time::pause();
    tokio::time::sleep(long + KEEP_EVERY / 8).await;
    tokio::time::resume();
}

/// Skiff's end in `dir`, behind a node that gives no answer, having
/// held from tern, yet to say its machine, the line it gives, said
/// two hours ago, and set it aside at a keep, so no record names
/// it; tern has then said its reach.
async fn held_once_a_keep_set_aside(
    dir: &std::path::Path,
    store: &Memory,
    answers: &Arc<AtomicBool>,
) -> (FarLines, WriteHalf<DuplexStream>, Ended, String) {
    tide_speaks(store);
    let (mut lines, mut far, _starting, ended) = skiff_in(dir, "first", store, answers).await;
    let before = recent(TWO_HOURS, "TIDE01", 1);
    says_to_the_crew(store, &mut lines, &before, 2).await;
    let set_aside = keeps_until_said("set aside 1 of the messages held back from tern").await;
    let kept = store.held_back("tern", 0);
    assert!(
        set_aside && !kept.contains(&before),
        "a keep sets aside the line held from tern, unheard, two hours ago, and its \
         record names none: {kept:?}"
    );
    says(&mut far, &[tern_reaching_cove(), a_steer()]).await;
    heard_until(&mut lines, answers_the_steer).await;
    (lines, far, ended, before)
}

/// Tern's machine, saying that it always reaches cove and, where
/// `attended`, that a person works at it.
fn tern_reaching(attended: bool) -> Frame {
    let mut tern = tern_undeclared();
    tern.declared = Some(reaches("cove"));
    if attended {
        tern.attended = facts::Attended::ByAPerson;
    }
    Frame::Machine(Box::new(tern))
}

/// Has tern leave the link, and holds that skiff's end then ends in
/// order.
async fn leaves_in_order(lines: FarLines, far: WriteHalf<DuplexStream>, ended: Ended) {
    drop((lines, far));
    let ended = tokio::time::timeout(PATIENCE, ended).await;
    assert!(
        matches!(ended, Ok(Ok(Ok(_)))),
        "the link ends in order as tern leaves it: {ended:?}"
    );
}

/// What `lines` hears until each of `ids` has gone, every one of
/// them: a link that ends before one has fails here.
async fn hears_each(lines: &mut FarLines, ids: &[&String]) -> Vec<Frame> {
    let mut heard = Vec::new();
    while let Some(next) = ids.iter().find(|id| !went(&heard, &[**id])) {
        let more = heard_until(lines, |frame| message_of(frame, next)).await;
        assert!(
            went(&more, &[*next]),
            "the link sends {next} before it ends: {more:?}"
        );
        heard.extend(more);
    }
    heard
}

// A machine held by its reach is held to a worker's rules, and a
// worker is sent no line for a group none of its sessions hears. A
// worker's end sent a held machine each such line, as one of the
// person's own is sent it. It holds each from it until an ask reads
// an answer and the machine says itself again: one the answer
// judges the person's own is then sent each, with nothing of the
// line moved, and one it judges a worker is sent none. A worker
// sends a machine where a person works each line its own sessions
// say, and a held machine that says one works there is held from
// them all the same: its word of a person is its own. The end of
// a node that is nobody's worker passes each word it hears on
// whatever the other machine is, so it waits on no word of tern's
// that the answer could settle, and it too sends what it held as
// tern next says its machine: a word it heard over another link
// among them, which is a line it would send as its own are, and
// neither where the answer makes tern a worker. An end that passes
// none on has such a word wait, as before.
#[tokio::test]
async fn a_line_a_worker_cant_use_is_held_from_a_held_machine_until_an_answer_judges_it() {
    type Turn = (&'static [&'static str], bool, bool, bool);
    let turns: [Turn; 5] = [
        (&[], true, false, false),
        (&["cove"], false, false, false),
        (&[], true, true, false),
        (&[], true, false, true),
        (&["cove"], false, false, true),
    ];
    for (guards, lasting, attended, relays) in turns {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (store, answers) = (Memory::default(), Arc::new(AtomicBool::new(false)));
        tide_speaks(&store);
        let (mut lines, mut far, starting, _ended) =
            skiff_guarding_in(dir.path(), "first", &store, (&answers, guards, relays)).await;
        says(&mut far, &[tern_reaching(attended), a_steer()]).await;
        heard_until(&mut lines, answers_the_steer).await;
        let (grouped, passed) = (recent(0, "TIDE01", 1), recent(0, "GULL01", 3));
        heard_from_gull(&store, &passed);
        let early = says_to_the_crew(&store, &mut lines, &grouped, 2).await;
        assert!(
            !went(&early, &[&grouped]) && !went(&early, &[&passed]),
            "tern is held by its reach, so it is sent no line a worker can't use, a person \
             working there ({attended}) or none, by an end that passes each word on \
             ({relays}) or not, nor a word that end heard: {early:?}"
        );

        answers.store(true, Ordering::SeqCst);
        keeps_until_answered(&starting).await;
        says(&mut far, &[tern_reaching(attended), a_steer_numbered(3)]).await;
        let answers_the_second = |frame: &Frame| matches!(frame, Frame::Started { ask: 3, .. });
        let late = heard_until(&mut lines, answers_the_second).await;
        let stands = late.iter().any(answers_the_second);
        assert_eq!(
            (stands, went(&late, &[&grouped]), went(&late, &[&passed])),
            (true, lasting, lasting),
            "once skiff's node answers that it guards {guards:?} the link stands, and the \
             line held from tern and the word skiff heard go where that makes tern one of \
             the person's own, and never where it makes tern a worker: {late:?}"
        );
    }
}

// The hold may outlast the hour a line held from a worker is kept,
// and the link: the answer that judges the machine may come to the
// link after. So a line held for a hold is kept for the next link
// past its hour, and so is one skiff held from tern before tern said
// its reach, as from any end yet to say its machine, though no
// presence of tern's had it judged again: the hold's beginning
// does. Skiff's node then guards nothing, and the link after sends
// tern both.
#[tokio::test]
async fn a_line_held_before_a_machine_said_its_reach_is_kept_past_its_hour_for_the_link_after() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (store, answers) = (Memory::default(), Arc::new(AtomicBool::new(false)));
    tide_speaks(&store);
    let (mut lines, mut far, _starting, ended) =
        skiff_in(dir.path(), "first", &store, &answers).await;
    let (before, after) = (
        recent(TWO_HOURS, "TIDE01", 1),
        recent(TWO_HOURS, "TIDE01", 2),
    );
    let mut early = says_to_the_crew(&store, &mut lines, &before, 3).await;
    says(&mut far, &[tern_reaching_cove(), a_steer()]).await;
    early.extend(heard_until(&mut lines, answers_the_steer).await);
    early.extend(says_to_the_crew(&store, &mut lines, &after, 4).await);
    assert!(
        !went(&early, &[&before]) && !went(&early, &[&after]),
        "tern, unheard and then held by its reach, is sent no line a worker can't use: \
         {early:?}"
    );
    leaves_in_order(lines, far, ended).await;
    let kept = store.held_back("tern", 0);
    assert!(
        kept.contains(&before) && kept.contains(&after),
        "the link keeps for the next each line it held from tern, two hours old, the one \
         held before tern said its reach among them: {kept:?}"
    );

    answers.store(true, Ordering::SeqCst);
    let (mut lines, mut far, _starting, _ended) =
        skiff_in(dir.path(), "second", &store, &answers).await;
    says(&mut far, &[tern_reaching_cove()]).await;
    hears_each(&mut lines, &[&before, &after]).await;
}

// A keep may come before tern says its machine, and sets aside a
// line held from it past its hour, which no record then names. As
// tern says its reach, what a keep set aside is judged again as it
// is for any end no longer sent to as a worker: the line is held
// for the hold from then, the record the link leaves names it, and
// the link after sends it.
#[tokio::test]
async fn a_line_a_keep_set_aside_before_a_machine_said_its_reach_is_held_as_its_hold_begins() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (store, answers) = (Memory::default(), Arc::new(AtomicBool::new(false)));
    let (lines, far, ended, before) =
        held_once_a_keep_set_aside(dir.path(), &store, &answers).await;
    leaves_in_order(lines, far, ended).await;
    let kept = store.held_back("tern", 0);
    assert!(
        kept.contains(&before),
        "the hold's beginning has what the keep set aside judged again, and the link \
         keeps it for the next: {kept:?}"
    );

    answers.store(true, Ordering::SeqCst);
    let (mut lines, mut far, _starting, _ended) =
        skiff_in(dir.path(), "second", &store, &answers).await;
    says(&mut far, &[tern_reaching_cove()]).await;
    hears_each(&mut lines, &[&before]).await;
}

// A hold may outlast more links than one. The link after one that
// held a line for a hold is handed it, and where its node is silent
// still and tern says its reach again, holds it again and keeps it
// for the link after that, which sends it once its node answers.
#[tokio::test]
async fn a_hold_that_outlasts_a_link_holds_its_line_at_the_next_and_keeps_it_for_the_one_after() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (store, answers) = (Memory::default(), Arc::new(AtomicBool::new(false)));
    tide_speaks(&store);
    let grouped = recent(TWO_HOURS, "TIDE01", 1);
    for (name, n) in [("first", 2), ("second", 3)] {
        let (mut lines, mut far, _starting, ended) =
            skiff_in(dir.path(), name, &store, &answers).await;
        says(&mut far, &[tern_reaching_cove(), a_steer()]).await;
        let mut heard = heard_until(&mut lines, answers_the_steer).await;
        let line = if name == "first" {
            grouped.clone()
        } else {
            recent(0, "TIDE01", 9)
        };
        heard.extend(says_to_the_crew(&store, &mut lines, &line, n).await);
        assert!(
            !went(&heard, &[&grouped]),
            "tern is held by its reach on the {name} link, and is sent no line a worker \
             can't use: {heard:?}"
        );
        leaves_in_order(lines, far, ended).await;
        let kept = store.held_back("tern", 0);
        assert!(
            kept.contains(&grouped),
            "the {name} link keeps the line for the next, two hours old: {kept:?}"
        );
    }

    answers.store(true, Ordering::SeqCst);
    let (mut lines, mut far, _starting, _ended) =
        skiff_in(dir.path(), "third", &store, &answers).await;
    says(&mut far, &[tern_reaching_cove()]).await;
    hears_each(&mut lines, &[&grouped]).await;
}

// An end may be killed with no word, and then leaves nothing in
// order: what it keeps for the next link is what its last keep
// wrote. A line held for a hold is in that record past its hour, as
// no hour sets it aside, where one held as from a worker is named
// no more past its hour. So skiff's end, killed after a keep with
// tern still held, has kept the line it held from tern two hours
// ago, and the link after sends the line once skiff's node guards
// nothing. The log's line of what is held, why, and who to ask was
// said by the record written as the hold began, of the one line
// held then: the keep that names the second comes inside the ten
// minutes that line is said once in, and says none.
#[tokio::test]
async fn an_end_killed_past_a_keep_has_kept_the_line_it_held_for_a_hold_past_its_hour() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (store, answers) = (Memory::default(), Arc::new(AtomicBool::new(false)));
    tide_speaks(&store);
    let (mut lines, mut far, _starting, ended) =
        skiff_in(dir.path(), "first", &store, &answers).await;
    let before = recent(TWO_HOURS, "TIDE01", 1);
    says_to_the_crew(&store, &mut lines, &before, 2).await;
    says(&mut far, &[tern_reaching_cove(), a_steer()]).await;
    heard_until(&mut lines, answers_the_steer).await;

    let since = recent(0, "TIDE01", 3);
    says_to_the_crew(&store, &mut lines, &since, 4).await;

    // The link's clock alone runs on, past a keep, whose record is
    // the first to name the line said since the hold began.
    tokio::time::pause();
    let kept = async {
        while !store.held_back("tern", 0).contains(&since) {
            tokio::time::sleep(KEEP_EVERY / 4).await;
        }
    };
    let kept = tokio::time::timeout(3 * KEEP_EVERY, kept).await;
    tokio::time::resume();
    let named = store.held_back("tern", 0);
    assert!(
        kept.is_ok() && named.contains(&before),
        "a keep's record names the line held for tern's hold, two hours old, with the \
         one said since: {named:?}"
    );
    let line = "skiff keeps from tern lines it would send it, 1 now, each one a worker \
                can't use or one whose sayer tern isn't told of, since tern says it always \
                reaches a network and skiff's node has given no answer of the networks it \
                guards: each is read again once a minute and kept for the next link, for a \
                week from when it was sent, until that node answers or tern declares \
                otherwise. Where no answer comes, ask whoever started skiff's node";
    assert_eq!(
        crate::lines::said_holding("skiff keeps from tern"),
        [line],
        "and the writing as the hold began said what was held then, why, and who to ask"
    );
    ended.abort();
    drop((lines, far));
    assert!(
        ended.await.is_err_and(|ended| ended.is_cancelled()),
        "skiff's end is killed, and leaves nothing in order"
    );

    answers.store(true, Ordering::SeqCst);
    let (mut lines, mut far, _starting, _ended) =
        skiff_in(dir.path(), "second", &store, &answers).await;
    says(&mut far, &[tern_reaching_cove()]).await;
    hears_each(&mut lines, &[&before]).await;
}

// And an end killed before any keep has written no record of a
// line it held for a hold since the last. Such a line is within the
// next link's reach, which goes back from when this end last heard
// tern by as long as a far end's line is noted: so skiff's end,
// killed the moment it held a line from tern, names it in no
// record, and the link after sends it all the same. Nothing was
// held as the hold began, so no record was owed then, and a
// presence of tern's that moves since has none written early.
#[tokio::test]
async fn an_end_killed_before_a_keep_leaves_the_line_it_just_held_within_the_next_links_reach() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (store, answers) = (Memory::default(), Arc::new(AtomicBool::new(false)));
    tide_speaks(&store);
    let (mut lines, mut far, _starting, ended) =
        skiff_in(dir.path(), "first", &store, &answers).await;
    says(&mut far, &[tern_reaching_cove(), a_steer()]).await;
    heard_until(&mut lines, answers_the_steer).await;
    let grouped = recent(0, "TIDE01", 1);
    let early = says_to_the_crew(&store, &mut lines, &grouped, 2).await;
    assert!(
        !went(&early, &[&grouped]),
        "tern is held by its reach, so it is sent no line a worker can't use: {early:?}"
    );
    let moves = [terns("gust01", &["GUST01"], &[]), a_steer_numbered(3)];
    says(&mut far, &moves).await;
    heard_until(&mut lines, |frame| {
        matches!(frame, Frame::Started { ask: 3, .. })
    })
    .await;
    ended.abort();
    drop((lines, far));
    assert!(
        ended.await.is_err_and(|ended| ended.is_cancelled()),
        "skiff's end is killed, and leaves nothing in order"
    );
    let kept = store.held_back("tern", 0);
    assert!(
        !kept.contains(&grouped),
        "no keep came, so no record names the line: {kept:?}"
    );

    answers.store(true, Ordering::SeqCst);
    let (mut lines, mut far, _starting, _ended) =
        skiff_in(dir.path(), "second", &store, &answers).await;
    says(&mut far, &[tern_reaching_cove()]).await;
    hears_each(&mut lines, &[&grouped]).await;
}

// The line a keep had set aside is two hours old, before any reach
// of the link after, and a worker's end sent it to tern the moment
// tern said a reach. So the record is written as a hold begins,
// with no wait for a keep: skiff's end, killed the moment after,
// has kept the line, and the link after sends it.
#[tokio::test]
async fn an_end_killed_as_a_hold_begins_has_kept_the_line_a_keep_had_set_aside_before_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (store, answers) = (Memory::default(), Arc::new(AtomicBool::new(false)));
    let (lines, far, ended, before) =
        held_once_a_keep_set_aside(dir.path(), &store, &answers).await;
    ended.abort();
    drop((lines, far));
    assert!(
        ended.await.is_err_and(|ended| ended.is_cancelled()),
        "skiff's end is killed, and leaves nothing in order"
    );
    let kept = store.held_back("tern", 0);
    assert!(
        kept.contains(&before),
        "the record names the line from the moment the hold began: {kept:?}"
    );

    answers.store(true, Ordering::SeqCst);
    let (mut lines, mut far, _starting, _ended) =
        skiff_in(dir.path(), "second", &store, &answers).await;
    says(&mut far, &[tern_reaching_cove()]).await;
    hears_each(&mut lines, &[&before]).await;
}

// A held machine is told no more of a worker's sessions than a
// worker is, and an end that hears a worker takes its line only
// from a sender whose presence it holds: one of a session left out
// waited there two minutes for that presence and was let go, and
// came back at no lift. So a line of a session tern has yet to be
// told of is held for the hold as one a worker can't use is: past
// the two minutes, each keep's record naming it, until skiff's node
// guards nothing, when tern is told that session and then sent its
// line. And the log says, as the hold begins, what tern is told and
// sent meanwhile and who to ask.
#[tokio::test]
async fn a_line_whose_sayer_a_held_machine_isnt_told_of_is_held_until_it_is_told_as_a_hold_lifts() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (store, answers) = (Memory::default(), Arc::new(AtomicBool::new(false)));
    let last = one_more_than_few(&store);
    let (mut lines, mut far, starting, _ended) =
        skiff_in(dir.path(), "first", &store, &answers).await;
    heard_until(&mut lines, |frame| presence_of(frame, "tide063")).await;
    says(&mut far, &[tern_reaching_cove(), a_steer()]).await;
    heard_until(&mut lines, answers_the_steer).await;
    let began = "tern says it always reaches a network and skiff's node has given no answer \
                 of the networks it guards, so tern is held by its reach: it is told no \
                 more than 64 of skiff's sessions it wasn't told before, each as a worker \
                 beside reads one, and sent no line a worker can't use or whose sayer it \
                 isn't told of, each held for it, until that node answers or tern declares \
                 otherwise. Where no answer comes, ask whoever started skiff's node";
    says(&mut far, &[tern_reaching_cove(), a_steer_numbered(3)]).await;
    let answers_the_second = |frame: &Frame| matches!(frame, Frame::Started { ask: 3, .. });
    heard_until(&mut lines, answers_the_second).await;
    assert_eq!(
        crate::lines::said_holding("so tern is held by its reach"),
        [began],
        "the log says what a held machine is told and sent, and who to ask, once though \
         tern says its reach again"
    );

    let (line, told) = (recent(0, "TIDE064", 1), recent(0, "TIDE000", 2));
    says_as(&store, &line, &last);
    says_as(&store, &told, "tide000");
    let early = heard_until(&mut lines, |frame| message_of(frame, &told)).await;
    assert!(
        !went(&early, &[&line]),
        "tern is told nothing of {last}, so it is sent no line of its, and each of a \
         session it is told of: {early:?}"
    );

    // The link's clock alone runs on, past the two minutes an end
    // waits for a sayer's presence, and past two keeps.
    keeps_run(3 * KEEP_EVERY).await;
    let kept = store.held_back("tern", 0);
    assert!(
        kept.contains(&line),
        "a keep's record names the line held for tern's hold: {kept:?}"
    );
    let after = recent(0, "TIDE000", 3);
    says_as(&store, &after, "tide000");
    let held = heard_until(&mut lines, |frame| message_of(frame, &after)).await;
    assert!(
        !went(&held, &[&line]),
        "three minutes on tern is held still, and each minute's reading sent it none: \
         {held:?}"
    );

    answers.store(true, Ordering::SeqCst);
    keeps_until_answered(&starting).await;
    says(&mut far, &[tern_reaching_cove()]).await;
    let late = hears_each(&mut lines, &[&line]).await;
    let at = |wanted: &dyn Fn(&Frame) -> bool| late.iter().position(wanted);
    let told = at(&|frame| presence_of(frame, &last));
    assert!(
        told.is_some() && told < at(&|frame| message_of(frame, &line)),
        "once skiff's node guards nothing tern is told {last}, and then sent the line \
         held from it: {late:?}"
    );
}

// A keep says how many lines a hold holds and, where as many are
// held as may be, that they are the most and how many more are
// held beside them as from a worker; and it says neither once the
// hold has lifted. So skiff, holding as many lines for tern as a
// link holds so, says at its first keep that they are the most,
// with none beside them; one more comes and is held as from a
// worker, and a keep ten minutes on says it is; skiff's node then
// guards nothing, tern is sent them all, and ten minutes of keeps
// say nothing more of lines kept from tern.
#[tokio::test]
async fn a_keep_says_what_a_hold_holds_and_what_beside_it_and_nothing_once_the_hold_lifts() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (store, answers) = (Memory::default(), Arc::new(AtomicBool::new(false)));
    tide_speaks(&store);
    let (mut lines, mut far, starting, _ended) =
        skiff_in(dir.path(), "first", &store, &answers).await;
    says(&mut far, &[tern_reaching_cove(), a_steer()]).await;
    heard_until(&mut lines, answers_the_steer).await;
    for n in 0..MOST - 1 {
        said(&store, &recent(0, "TIDE01", n), "#crew");
    }
    let full = recent(0, "TIDE01", MOST - 1);
    says_to_the_crew(&store, &mut lines, &full, MOST + 1).await;

    let said_it = keeps_until_said("skiff keeps from tern").await;
    let first = crate::lines::said_holding("skiff keeps from tern");
    let most = |beside: usize| {
        format!(
            "skiff keeps from tern lines it would send it, {MOST} now, each one a worker \
             can't use or one whose sayer tern isn't told of, since tern says it always \
             reaches a network and skiff's node has given no answer of the networks it \
             guards: each is read again once a minute and kept for the next link, for a \
             week from when it was sent, until that node answers or tern declares \
             otherwise. {MOST} is the most held so. Held beside them as from a worker: \
             {beside}, each an hour from when it was sent and for no link after. Where no \
             answer comes, ask whoever started skiff's node"
        )
    };
    assert!(
        said_it && first == [most(0)],
        "a keep says how many it holds, that they are the most, with none beside them, \
         and last who to ask: {first:?}"
    );
    let last = recent(0, "TIDE01", MOST);
    says_to_the_crew(&store, &mut lines, &last, MOST + 4).await;
    keeps_run(set_aside::SAID_EVERY + KEEP_EVERY).await;
    assert_eq!(
        crate::lines::said_holding("skiff keeps from tern"),
        [most(0), most(1)],
        "and ten minutes on a keep says how many more are held beside the most as from \
         a worker: the one that came since"
    );

    answers.store(true, Ordering::SeqCst);
    keeps_until_answered(&starting).await;
    says(&mut far, &[tern_reaching_cove(), a_steer_numbered(3)]).await;
    let answers_the_second = |frame: &Frame| matches!(frame, Frame::Started { ask: 3, .. });
    let late = heard_until(&mut lines, answers_the_second).await;
    assert!(
        went(&late, &[&last]),
        "once skiff's node guards nothing tern is sent what was held from it, the line \
         said last among them"
    );
    keeps_run(set_aside::SAID_EVERY + 2 * KEEP_EVERY).await;
    let since = recent(0, "TIDE01", MOST + 2);
    let still = says_to_the_crew(&store, &mut lines, &since, MOST + 3).await;
    assert!(
        went(&still, &[&since]),
        "the link stands ten minutes on, and sends tern each line: {still:?}"
    );
    assert_eq!(
        crate::lines::said_holding("skiff keeps from tern").len(),
        2,
        "and no keep of those minutes said anything of lines kept from tern"
    );
}

// A far end that hears a worker takes its line from no sender whose
// presence it lacks, living or not, so a line said under a name no
// session answers to is held from a held machine as one of a
// session it is left untold of is, whatever a reading of who lives
// says, and goes once skiff's node guards nothing. A node's own
// line, which a far end takes behind no presence, goes as before.
#[tokio::test]
async fn a_line_whose_sayer_lives_nowhere_is_held_from_a_held_machine_until_its_hold_lifts() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (store, answers) = (Memory::default(), Arc::new(AtomicBool::new(false)));
    tide_speaks(&store);
    let (mut lines, mut far, starting, _ended) =
        skiff_in(dir.path(), "first", &store, &answers).await;
    says(&mut far, &[tern_reaching_cove(), a_steer()]).await;
    heard_until(&mut lines, answers_the_steer).await;
    let (gone, told) = (recent(0, "EBB001", 1), recent(0, "TIDE01", 3));
    let nodes = recent(0, "MYCELIUM", 2);
    says_as(&store, &gone, "EBB001");
    says_as(&store, &nodes, "mycelium@skiff");
    says_as(&store, &told, "TIDE01");
    let early = heard_until(&mut lines, |frame| message_of(frame, &told)).await;
    assert!(
        !went(&early, &[&gone]) && went(&early, &[&nodes]),
        "tern is held and told of no session that answers to EBB001, so it is sent no \
         line of its, and each of skiff's node and of a session it is told of: {early:?}"
    );

    answers.store(true, Ordering::SeqCst);
    keeps_until_answered(&starting).await;
    says(&mut far, &[tern_reaching_cove()]).await;
    hears_each(&mut lines, &[&gone]).await;
}

// A hold has no word this end heard wait for its sayer: the far
// end takes such a word behind no presence of this machine's. So
// skiff, which passes on each word it hears and holds tern by its
// reach, as its log says, sends tern a word that any end can use,
// of a sayer tern is told nothing of.
#[tokio::test]
async fn a_word_an_end_heard_goes_to_a_held_machine_whoever_said_it_as_before() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (store, answers) = (Memory::default(), Arc::new(AtomicBool::new(false)));
    tide_speaks(&store);
    let (mut lines, mut far, _starting, _ended) =
        skiff_guarding_in(dir.path(), "first", &store, (&answers, &[], true)).await;
    says(&mut far, &[tern_reaching_cove(), a_steer()]).await;
    heard_until(&mut lines, answers_the_steer).await;
    assert_eq!(
        crate::lines::said_holding("so tern is held by its reach").len(),
        1,
        "skiff's end, which passes each word on, holds tern by its reach"
    );
    let passed = recent(0, "GULL01", 1);
    let word = json!({"id": passed, "from": "GULL01", "to": ["#nobody"], "text": "said"});
    store.send_here(&passed, heard_from(word, "gull"));
    hears_each(&mut lines, &[&passed]).await;
}

// A worker by its way in is sent to as a worker whatever it says it
// reaches, and no hold of its reach holds a line for it any longer:
// one it can't use is held an hour and kept for no link after, as
// before. So a line two hours old that skiff held from tern, let in
// by a worker's way and saying a reach skiff's node gives no answer
// of, is named by no record as the link ends.
#[tokio::test]
async fn a_line_held_from_a_worker_by_its_way_in_is_kept_an_hour_whatever_reach_it_says() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    tide_speaks(&store);
    let (mut lines, mut far, ended) = skiff_reached_by_a_worker(dir.path(), &store).await;
    says(&mut far, &[tern_reaching_cove(), a_steer()]).await;
    heard_until(&mut lines, answers_the_steer).await;
    let old = recent(TWO_HOURS, "TIDE01", 1);
    let early = says_to_the_crew(&store, &mut lines, &old, 2).await;
    assert!(
        !went(&early, &[&old]),
        "a worker by its way in is sent no line a worker can't use: {early:?}"
    );
    assert_eq!(
        crate::lines::said_holding("is held by its reach"),
        Vec::<String>::new(),
        "and the log says of no hold that it began"
    );
    leaves_in_order(lines, far, ended).await;
    let kept = store.held_back("tern", 0);
    assert!(
        !kept.contains(&old),
        "the link keeps it for no link after, two hours old, as any held from a worker: \
         {kept:?}"
    );
}

// Only a hold has a line wait for its sayer to be told. An end yet
// to say its machine is told few of a worker's sessions too, and
// is sent the line of one it is left untold of as before: what it
// does with the line is its own.
#[tokio::test]
async fn a_line_whose_sayer_an_end_no_reach_holds_isnt_told_of_goes_to_it_as_before() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (store, answers) = (Memory::default(), Arc::new(AtomicBool::new(false)));
    let last = one_more_than_few(&store);
    let (mut lines, _far, _starting, _ended) =
        skiff_in(dir.path(), "first", &store, &answers).await;
    let mut told = heard_until(&mut lines, |frame| presence_of(frame, "tide063")).await;
    let line = recent(0, "TIDE064", 1);
    says_as(&store, &line, &last);
    told.extend(hears_each(&mut lines, &[&line]).await);
    assert!(
        !told.iter().any(|frame| presence_of(frame, &last)),
        "tern, yet to say its machine, is told nothing of {last} and sent its line: {told:?}"
    );
}

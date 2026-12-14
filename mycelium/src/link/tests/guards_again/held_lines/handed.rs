//! What the link after a hold does with the lines it is handed, as
//! it first catches up and the machine has yet to say anything of
//! itself: one whose sayer the machine is untold of, and one a
//! worker can't use, stay in hand, under no hour, until the machine
//! says its reach, and a link that ends before then keeps each for
//! the link after. A presence that moves ahead of that catch-up
//! leaves each in hand too, and one left in hand goes as the machine
//! says it reaches no network.
//! And what bounds that: a line no link handed on, an end that
//! holds a line for no hold, a machine that says itself a worker
//! before the link first catches up or after, a hold that begins,
//! a second catch-up, and a word the end heard.

use super::*;

/// Skiff's end of a link tern dialled and greeted with `opens`, in a
/// folder of its own under `dir` called `name`, behind a node that
/// never answers what it guards.
async fn skiff_greeted_with(
    dir: &std::path::Path,
    name: &str,
    store: &Memory,
    opens: &[Frame],
) -> (FarLines, WriteHalf<DuplexStream>, Starting, Ended) {
    let folder = dir.join(name);
    std::fs::create_dir(&folder).expect("a folder");
    let starting = skiff_starting(&folder, costs(), &Arc::new(AtomicBool::new(false)));
    let opens = (starting, opens);
    let (mut lines, far, starting, ended) =
        skiff_dialled_until(realm("skiff"), &folder, store.clone(), opens).await;
    heard_until(&mut lines, |frame| matches!(frame, Frame::Machine(_))).await;
    (lines, far, starting, ended)
}

/// Skiff's end of a link with tern that holds a line for no hold,
/// in a folder of its own under `dir` called `name`: one of the
/// person's lasting machines where `lasting`, and otherwise a
/// worker's that let tern in by a worker's way.
async fn skiff_holding_for_no_hold(
    dir: &std::path::Path,
    name: &str,
    store: &Memory,
    lasting: bool,
) -> (FarLines, WriteHalf<DuplexStream>, Ended) {
    let folder = dir.join(name);
    std::fs::create_dir(&folder).expect("a folder");
    if !lasting {
        return skiff_reached_by_a_worker(&folder, store).await;
    }
    let declared = json!({"reach": [], "outlives": [], "costs_money": false, "taints": []});
    let starting = skiff_starting(&folder, declared, &Arc::new(AtomicBool::new(true)));
    let opens = (starting, &opening("tern")[..]);
    let (mut lines, far, _starting, ended) =
        skiff_dialled_until(realm("skiff"), &folder, store.clone(), opens).await;
    heard_until(&mut lines, |frame| matches!(frame, Frame::Machine(_))).await;
    (lines, far, ended)
}

/// Holds that a link of skiff's handed the line `old`, two hours
/// old, holds it from tern by its hour, tern having said itself a
/// worker: tern is sent neither it nor a line said on that link,
/// and the record the link's end writes names the line said on it
/// and not `old`. Ends the link, of `lines`, `far` and `ended`, in
/// order.
async fn ends_with_its_hour_on(
    store: &Memory,
    link: (FarLines, WriteHalf<DuplexStream>, Ended),
    old: &str,
) {
    let (mut lines, far, ended) = link;
    let (old, fresh) = (old.to_owned(), recent(0, "TIDE01", 3));
    let opening = says_to_the_crew(store, &mut lines, &fresh, 4).await;
    assert!(
        !went(&opening, &[&old, &fresh]),
        "tern, a worker by its own word, is sent neither line: {opening:?}"
    );
    leaves_in_order(lines, far, ended).await;
    let kept = store.held_back("tern", 0);
    assert!(
        kept.contains(&fresh),
        "the record the link's end writes names the line said on that link: {kept:?}"
    );
    assert!(
        !kept.contains(&old),
        "and not the one handed on, two hours old, held from a worker by its hour: {kept:?}"
    );
}

/// A first link of skiff's with tern, held by its reach, in `dir`:
/// it held from tern a line of the one session of skiff's that tern
/// is left untold of, and kept it for the next as tern left. Gives
/// that line and that session.
async fn held_for_its_sayer_by_a_first_link(
    dir: &std::path::Path,
    store: &Memory,
    answers: &Arc<AtomicBool>,
) -> (String, String) {
    let last = one_more_than_few(store);
    let (mut lines, mut far, _starting, ended) = skiff_in(dir, "first", store, answers).await;
    heard_until(&mut lines, |frame| presence_of(frame, "tide063")).await;
    says(&mut far, &[tern_reaching_cove(), a_steer()]).await;
    heard_until(&mut lines, answers_the_steer).await;
    let (line, told) = (recent(0, "TIDE064", 1), recent(0, "TIDE000", 2));
    says_as(store, &line, &last);
    says_as(store, &told, "tide000");
    let early = hears_each(&mut lines, &[&told]).await;
    assert!(
        !went(&early, &[&line]),
        "the first link holds the line of {last} from tern, held by its reach: {early:?}"
    );
    leaves_in_order(lines, far, ended).await;
    let kept = store.held_back("tern", 0);
    assert!(
        kept.contains(&line),
        "and keeps it for the next link: {kept:?}"
    );
    (line, last)
}

/// The line, two hours old, that a first link of skiff's in `dir`
/// held from tern, held by its reach, and kept for the next as tern
/// left: one a worker can't use.
async fn held_past_its_hour_by_a_first_link(
    dir: &std::path::Path,
    store: &Memory,
    answers: &Arc<AtomicBool>,
) -> String {
    tide_speaks(store);
    let (mut lines, mut far, _starting, ended) = skiff_in(dir, "first", store, answers).await;
    says(&mut far, &[tern_reaching_cove(), a_steer()]).await;
    heard_until(&mut lines, answers_the_steer).await;
    let old = recent(TWO_HOURS, "TIDE01", 1);
    let early = says_to_the_crew(store, &mut lines, &old, 2).await;
    assert!(
        !went(&early, &[&old]),
        "the first link holds the line from tern, held by its reach: {early:?}"
    );
    leaves_in_order(lines, far, ended).await;
    let kept = store.held_back("tern", 0);
    assert!(
        kept.contains(&old),
        "and keeps it for the next link: {kept:?}"
    );
    old
}

/// Whether `heard` tells of `session` at or before the line `id`
/// goes, or `id` never goes.
fn told_by_the_line(heard: &[Frame], session: &str, id: &str) -> bool {
    let line = heard.iter().position(|frame| message_of(frame, id));
    line.is_none_or(|line| {
        heard[..line]
            .iter()
            .any(|frame| presence_of(frame, session))
    })
}

// The link after one that held a line of a session tern is left
// untold of is handed it, and first catches up before tern says
// anything of its machine. That catch-up sends an end yet to say
// its machine what a worker can use, and tern, hearing a worker,
// would let this line go for want of its sayer: so it leaves in
// hand a line it was handed whose sayer it has yet to tell, and
// tern's reach, said a moment on, holds it again. Skiff's node then
// guards nothing, and tern is told the session and sent its line.
#[tokio::test]
async fn a_line_handed_on_whose_sayer_is_untold_waits_at_a_links_opening_for_a_reach_to_be_said() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (store, answers) = (Memory::default(), Arc::new(AtomicBool::new(false)));
    let (line, last) = held_for_its_sayer_by_a_first_link(dir.path(), &store, &answers).await;

    let (mut lines, mut far, starting, _ended) =
        skiff_in(dir.path(), "second", &store, &answers).await;
    let mut opening = heard_until(&mut lines, |frame| presence_of(frame, "tide063")).await;
    says(&mut far, &[tern_reaching_cove(), a_steer()]).await;
    opening.extend(heard_until(&mut lines, answers_the_steer).await);
    let after = recent(0, "TIDE000", 3);
    says_as(&store, &after, "tide000");
    opening.extend(hears_each(&mut lines, &[&after]).await);
    assert!(
        !went(&opening, &[&line]),
        "the link after sends tern, unheard and then held, no line of {last}: {opening:?}"
    );

    answers.store(true, Ordering::SeqCst);
    keeps_until_answered(&starting).await;
    says(&mut far, &[tern_reaching_cove()]).await;
    let late = hears_each(&mut lines, &[&line]).await;
    assert!(
        told_by_the_line(&late, &last, &line),
        "once skiff's node guards nothing tern is told {last}, and then sent the line two \
         links held from it: {late:?}"
    );
}

// A link may end before the machine says anything of itself: one
// that drops as it opens does. The line a hold held, two hours
// old, is handed to the link after. Judged at that link's first
// catch-up as from an end yet to say its machine, it would be held
// by its hour, set aside by the keep written as the link ends, and
// named by no record that moved. In hand it is set aside by no
// hour, so the record that link's end writes, moved by a line said
// meanwhile, names both, and the link after that sends the old one
// once skiff's node guards nothing.
#[tokio::test]
async fn a_line_handed_on_from_a_hold_outlasts_a_link_that_ends_before_a_reach_is_said() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (store, answers) = (Memory::default(), Arc::new(AtomicBool::new(false)));
    let old = held_past_its_hour_by_a_first_link(dir.path(), &store, &answers).await;

    let (mut lines, far, _starting, ended) = skiff_in(dir.path(), "second", &store, &answers).await;
    let fresh = recent(0, "TIDE01", 3);
    let opening = says_to_the_crew(&store, &mut lines, &fresh, 4).await;
    assert!(
        !went(&opening, &[&old, &fresh]),
        "the second link sends tern, yet to say its machine, neither line: {opening:?}"
    );
    leaves_in_order(lines, far, ended).await;
    let kept = store.held_back("tern", 0);
    assert!(
        kept.contains(&fresh),
        "the record the second link's end writes moved: it names the line said on that \
         link: {kept:?}"
    );
    assert!(
        kept.contains(&old),
        "and it names the line the first link held for its hold, two hours old: {kept:?}"
    );

    answers.store(true, Ordering::SeqCst);
    let (mut lines, mut far, _starting, _ended) =
        skiff_in(dir.path(), "third", &store, &answers).await;
    says(&mut far, &[tern_reaching_cove()]).await;
    hears_each(&mut lines, &[&old]).await;
}

// A line left in hand as a link opened is held for no hold while
// none stands: it is judged again as the machine says what it is,
// where one held for a hold waits for the minute. So an end that
// passes each word on, which waits on no word of the machine's,
// leaves in hand as the link opens the line the last link held for
// want of its sayer, and a machine that says it reaches no network
// is told that sayer and sent the line, with no keep run.
#[tokio::test]
async fn a_line_left_in_hand_goes_with_no_keep_run_to_a_machine_that_says_it_reaches_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (store, answers) = (Memory::default(), Arc::new(AtomicBool::new(false)));
    let (line, last) = held_for_its_sayer_by_a_first_link(dir.path(), &store, &answers).await;

    let (mut lines, mut far, _starting, _ended) =
        skiff_guarding_in(dir.path(), "second", &store, (&answers, &[], true)).await;
    // The steer is answered once the catch-up tern's `Have` started
    // has run.
    says(&mut far, &[a_steer()]).await;
    let opening = heard_until(&mut lines, answers_the_steer).await;
    assert!(
        !went(&opening, &[&line]),
        "the link after, which passes each word on, sends tern, unheard, no line of \
         {last}: {opening:?}"
    );
    let mut tern = tern_undeclared();
    tern.declared = Some(declares(false));
    says(&mut far, &[Frame::Machine(Box::new(tern))]).await;
    let late = hears_each(&mut lines, &[&line]).await;
    assert!(
        told_by_the_line(&late, &last, &line),
        "tern, which reaches no network, is told {last} and then sent its line: {late:?}"
    );
}

// A presence of the machine's that moves ahead of its `Have` has
// each handed line judged before the link first catches up, and
// that judging leaves in hand what the catch-up would. So the line
// the last link held for want of its sayer, which tern would be
// sent at that presence untold of who said it, is in hand still
// once the catch-up the `Have` starts has run, and goes behind its
// sayer's presence as tern says it reaches no network.
#[tokio::test]
async fn a_line_handed_on_stays_in_hand_though_a_presence_moves_before_a_links_first_catch_up() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (store, answers) = (Memory::default(), Arc::new(AtomicBool::new(false)));
    let (line, last) = held_for_its_sayer_by_a_first_link(dir.path(), &store, &answers).await;

    let [hello, _] = opening("tern");
    let (mut lines, mut far, _starting, _ended) =
        skiff_greeted_with(dir.path(), "second", &store, &[hello]).await;
    let have = Frame::Have {
        messages: Vec::new(),
        living: Some(vec!["gull01".to_owned()]),
    };
    // The steer is answered once the presence has moved and the
    // catch-up the `Have` started has run.
    let moves = terns("gull01", &[], &["#crew"]);
    says(&mut far, &[moves, have, a_steer()]).await;
    let early = heard_until(&mut lines, answers_the_steer).await;
    assert!(
        !went(&early, &[&line]),
        "neither a presence of tern's that moves ahead of its `Have` nor the catch-up \
         after sends tern, unheard, a line of {last}: {early:?}"
    );
    let mut tern = tern_undeclared();
    tern.declared = Some(declares(false));
    says(&mut far, &[Frame::Machine(Box::new(tern))]).await;
    let late = hears_each(&mut lines, &[&line]).await;
    assert!(
        told_by_the_line(&late, &last, &line),
        "tern, which reaches no network, is told {last} and then sent its line: {late:?}"
    );
}

// Only a line the last link handed on waits so. One said between
// two links, which no link has held, goes as the second first
// catches up to an end yet to say its machine, though its sayer is
// one that end is left untold of: nothing shelters a line no hold
// can have held, and what the end does with the line is its own.
#[tokio::test]
async fn a_line_no_link_handed_on_whose_sayer_is_untold_goes_as_a_link_opens() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (store, answers) = (Memory::default(), Arc::new(AtomicBool::new(false)));
    let last = one_more_than_few(&store);
    let (mut lines, far, _starting, ended) = skiff_in(dir.path(), "first", &store, &answers).await;
    heard_until(&mut lines, |frame| presence_of(frame, "tide063")).await;
    leaves_in_order(lines, far, ended).await;
    let line = recent(0, "TIDE064", 1);
    says_as(&store, &line, &last);
    let kept = store.held_back("tern", 0);
    assert!(
        !kept.contains(&line),
        "no link held the line, said once the first had ended: {kept:?}"
    );

    let (mut lines, _far, _starting, _ended) =
        skiff_in(dir.path(), "second", &store, &answers).await;
    let told = hears_each(&mut lines, &[&line]).await;
    assert!(
        !told.iter().any(|frame| presence_of(frame, &last)),
        "tern, yet to say its machine, is told nothing of {last} and sent its line, said \
         before the link opened: {told:?}"
    );
}

// And only an end that may come to hold a line for a hold leaves
// one in hand as a link opens. One of the person's lasting
// machines, and a worker's end that let the other in by a worker's
// way, hold no line for a hold, so each sends as the link opens a
// line the last link handed on whose sayer it never told: here one
// a hold held, of a sayer that is no session, at a first link
// skiff's end began as a worker's that tern dialled.
#[tokio::test]
async fn a_line_handed_on_goes_as_a_link_opens_from_an_end_that_holds_a_line_for_no_hold() {
    for lasting in [true, false] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (store, answers) = (Memory::default(), Arc::new(AtomicBool::new(false)));
        tide_speaks(&store);
        let (mut lines, mut far, _starting, ended) =
            skiff_in(dir.path(), "first", &store, &answers).await;
        says(&mut far, &[tern_reaching_cove(), a_steer()]).await;
        heard_until(&mut lines, answers_the_steer).await;
        let (line, after) = (recent(0, "EBB001", 1), recent(0, "TIDE01", 2));
        says_as(&store, &line, "EBB001");
        says_as(&store, &after, "tide01");
        let early = hears_each(&mut lines, &[&after]).await;
        assert!(
            !went(&early, &[&line]),
            "the first link holds from tern, held by its reach, the line of a sayer it is \
             untold of: {early:?}"
        );
        leaves_in_order(lines, far, ended).await;
        let kept = store.held_back("tern", 0);
        assert!(
            kept.contains(&line),
            "and keeps it for the next link: {kept:?}"
        );

        let (mut lines, _far, _ended) =
            skiff_holding_for_no_hold(dir.path(), "second", &store, lasting).await;
        // The link after sends it as it opens: a link that ends
        // before it has fails here.
        hears_each(&mut lines, &[&line]).await;
    }
}

// A machine may say what it is before the link first catches up.
// One that said itself a worker by then may say no reach that
// holds it, so that catch-up holds from it by the hour the line a
// hold held that a worker can't use, as it holds any from a
// worker: the link ends, its record moved by a line said
// meanwhile, and doesn't name the old one, two hours old.
#[tokio::test]
async fn a_line_handed_on_is_under_its_hour_at_a_machine_that_said_itself_a_worker_first() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (store, answers) = (Memory::default(), Arc::new(AtomicBool::new(false)));
    let old = held_past_its_hour_by_a_first_link(dir.path(), &store, &answers).await;

    let mut tern = tern_undeclared();
    tern.declared = Some(declares(true));
    let [hello, have] = opening("tern");
    let opens = [hello, Frame::Machine(Box::new(tern)), have];
    let (lines, far, _starting, ended) =
        skiff_greeted_with(dir.path(), "second", &store, &opens).await;
    ends_with_its_hour_on(&store, (lines, far, ended), &old).await;
}

// A machine says what it is after its `Have` as a rule, so the
// link's first catch-up leaves in hand the line a hold held that a
// worker can't use. One that then says itself a worker, held by no
// reach, has it judged at that word, at an end that waited on the
// word and at one that passes each word on alike: it is held from
// a worker by its hour, and the link ends, its record moved by a
// line said meanwhile, and doesn't name the old one, two hours old.
#[tokio::test]
async fn a_line_left_in_hand_is_under_its_hour_once_the_machine_says_itself_a_worker() {
    for relays in [false, true] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (store, answers) = (Memory::default(), Arc::new(AtomicBool::new(false)));
        let old = held_past_its_hour_by_a_first_link(dir.path(), &store, &answers).await;

        let (lines, mut far, _starting, ended) =
            skiff_guarding_in(dir.path(), "second", &store, (&answers, &[], relays)).await;
        let mut tern = tern_undeclared();
        tern.declared = Some(declares(true));
        says(&mut far, &[Frame::Machine(Box::new(tern))]).await;
        ends_with_its_hour_on(&store, (lines, far, ended), &old).await;
    }
}

// A hold that begins on a link that left lines in hand writes its
// record at once, as one that begins on any link does: the reach
// tern says has all held judged by the hold's own beginning, not
// by the judging owed the lines in hand. So the record names a line
// said on that link ahead of the reach, two hours old, with no keep
// run and the link standing.
#[tokio::test]
async fn a_hold_that_begins_on_lines_left_in_hand_writes_its_record_at_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (store, answers) = (Memory::default(), Arc::new(AtomicBool::new(false)));
    let old = held_past_its_hour_by_a_first_link(dir.path(), &store, &answers).await;

    let (mut lines, mut far, _starting, _ended) =
        skiff_in(dir.path(), "second", &store, &answers).await;
    let fresh = recent(TWO_HOURS, "TIDE01", 3);
    let mut early = says_to_the_crew(&store, &mut lines, &fresh, 4).await;
    says(&mut far, &[tern_reaching_cove(), a_steer()]).await;
    early.extend(heard_until(&mut lines, answers_the_steer).await);
    assert!(
        !went(&early, &[&old, &fresh]),
        "tern, unheard and then held, is sent neither line: {early:?}"
    );
    let kept = store.held_back("tern", 0);
    assert!(
        kept.contains(&fresh),
        "the record written as the hold begins names the line said on this link: {kept:?}"
    );
    assert!(
        kept.contains(&old),
        "and the one the link before handed on: {kept:?}"
    );
}

// A link leaves what it was handed in hand at its first catch-up
// alone. A machine that says nothing of itself and has the link
// catch up again, as a second `Have` does, is sent then the line
// the last link held for want of its sayer, as any end yet to say
// its machine is sent a line: so one that never says itself has
// each handed line read once more, and no oftener.
#[tokio::test]
async fn a_line_handed_on_goes_at_a_links_second_catch_up_to_a_machine_silent_still() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (store, answers) = (Memory::default(), Arc::new(AtomicBool::new(false)));
    let (line, last) = held_for_its_sayer_by_a_first_link(dir.path(), &store, &answers).await;

    let (mut lines, mut far, _starting, _ended) =
        skiff_in(dir.path(), "second", &store, &answers).await;
    let [_, have] = opening("tern");
    says(&mut far, &[have]).await;
    let told = hears_each(&mut lines, &[&line]).await;
    assert!(
        !told.iter().any(|frame| presence_of(frame, &last)),
        "tern, silent still at the link's second catch-up, is sent the line of {last} \
         untold of it: {told:?}"
    );
}

// A word an end heard over another link waits on no sayer, whom
// another machine tells of. So an end that passes each word on
// sends as the link opens a word the last link handed on, said by
// a session that lives on neither machine: here one the last
// link, at an end that passed none on, had wait on what tern is.
#[tokio::test]
async fn a_word_an_end_heard_handed_on_goes_as_a_link_opens_whoever_said_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (store, answers) = (Memory::default(), Arc::new(AtomicBool::new(false)));
    tide_speaks(&store);
    let (mut lines, mut far, _starting, ended) =
        skiff_in(dir.path(), "first", &store, &answers).await;
    says(&mut far, &[tern_reaching_cove(), a_steer()]).await;
    heard_until(&mut lines, answers_the_steer).await;
    let (word, after) = (recent(0, "GULL07", 1), recent(0, "TIDE01", 2));
    let heard = json!({
        "id": word, "from": "gull07", "to": ["#nobody"], "text": "said", "heardFrom": "gull"
    });
    store.send_here(&word, heard);
    says_as(&store, &after, "tide01");
    let early = hears_each(&mut lines, &[&after]).await;
    assert!(
        !went(&early, &[&word]),
        "the first link, which passes no word on, has the word wait on what tern is: \
         {early:?}"
    );
    leaves_in_order(lines, far, ended).await;
    let kept = store.held_back("tern", 0);
    assert!(kept.contains(&word), "and keeps it for the next: {kept:?}");

    let (mut lines, _far, _starting, _ended) =
        skiff_guarding_in(dir.path(), "second", &store, (&answers, &[], true)).await;
    hears_each(&mut lines, &[&word]).await;
}

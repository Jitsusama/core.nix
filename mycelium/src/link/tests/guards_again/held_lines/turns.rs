//! What a hold's turns do with the lines an end holds: one the link
//! keeps nothing of is held as a hold begins, a hold the machine
//! leaves by its own word sends what was held and one begun again
//! says no second line, and an end whose lift was cut short says of
//! no hold that it stands. And what turns nothing: a presence of the
//! held machine's that moves has no line held for the hold sent. A
//! keep does: of a line a session of the machine's came to hear, and
//! of one whose sayer the machine came to be told of. And a word an
//! end heard and passes on is held for the hold as its own lines are.

use super::*;

/// Says `id` on `store` to one group more than a link keeps of a
/// line it holds, each heard by a session of skiff's and by none
/// of tern's, so the link keeps nothing of it and judges it by its
/// file alone.
fn says_to_many(store: &Memory, id: &str) {
    let to: Vec<String> = (0..=64).map(|n| format!("#crew{n}")).collect();
    let hears = json!({"session": "many01", "addresses": ["MANY01"], "groups": to});
    store.start_here("many01", hears, true);
    store.send_here(id, json!({"id": id, "to": to, "text": "said"}));
}

// A line that names more than sixty-four is held with nothing kept
// of it, and no presence that moves has it judged again: the
// minute's reading does. The record written as a hold begins comes
// before that minute, so each line held is judged as a hold begins:
// one left as it was would be set aside by its hour in that
// writing, named by no record after, and lost where the link ended
// with the hold standing. So this one is held for the hold from
// then, named by that record and by each after, and sent by the
// link after once skiff's node guards nothing.
#[tokio::test]
async fn a_line_a_link_keeps_nothing_of_is_held_as_a_hold_begins_and_kept_for_the_link_after() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (store, answers) = (Memory::default(), Arc::new(AtomicBool::new(false)));
    tide_speaks(&store);
    let (mut lines, mut far, _starting, ended) =
        skiff_in(dir.path(), "first", &store, &answers).await;
    let (many, one) = (
        recent(TWO_HOURS, "TIDE01", 1),
        recent(TWO_HOURS, "TIDE01", 2),
    );
    says_to_many(&store, &many);
    let mut early = says_to_the_crew(&store, &mut lines, &one, 3).await;
    says(&mut far, &[tern_reaching_cove(), a_steer()]).await;
    early.extend(heard_until(&mut lines, answers_the_steer).await);
    let kept = store.held_back("tern", 0);
    assert!(
        !went(&early, &[&many]) && kept.contains(&many) && kept.contains(&one),
        "tern, unheard and then held, is sent neither line, and the record written as \
         its hold began names both, two hours old, the one that names sixty-five groups \
         among them: {kept:?} {early:?}"
    );

    // The link's clock alone runs on, past three keeps, and a line
    // said after them is read before tern leaves: no keep sent what
    // is held, and the end has no more to write as tern goes.
    keeps_run(3 * KEEP_EVERY).await;
    let last = recent(TWO_HOURS / 8, "TIDE01", 6);
    said(&store, &last, "#nobody");
    let late = heard_until(&mut lines, |frame| message_of(frame, &last)).await;
    assert!(
        went(&late, &[&last]) && !went(&late, &[&many]) && !went(&late, &[&one]),
        "three keeps on tern is held still, and none of them sent it a line held \
         for its hold: {late:?}"
    );
    leaves_in_order(lines, far, ended).await;
    let kept = store.held_back("tern", 0);
    assert!(
        kept.contains(&many),
        "no keep since set it aside, and the link keeps it for the next: {kept:?}"
    );

    answers.store(true, Ordering::SeqCst);
    let (mut lines, mut far, _starting, _ended) =
        skiff_in(dir.path(), "second", &store, &answers).await;
    says(&mut far, &[tern_reaching_cove()]).await;
    hears_each(&mut lines, &[&many, &one]).await;
}

/// Has tern say its reach over the link whose ends are given, so
/// that skiff's end holds it, and then says `grouped` to the crew:
/// what tern heard as that line was said.
async fn said_once_tern_is_held(
    store: &Memory,
    lines: &mut FarLines,
    far: &mut WriteHalf<DuplexStream>,
    grouped: &str,
) -> Vec<Frame> {
    says(far, &[tern_reaching_cove(), a_steer()]).await;
    heard_until(lines, answers_the_steer).await;
    says_to_the_crew(store, lines, grouped, 2).await
}

/// Tern's machine, declaring that it reaches no network and costs
/// nothing: one no reach holds, whatever skiff's node answers.
fn tern_reaching_none() -> Frame {
    let mut tern = tern_undeclared();
    tern.declared = Some(declares(false));
    Frame::Machine(Box::new(tern))
}

// A hold lifts by the machine's own word too: one that declares it
// reaches no network is held by no reach, though skiff's node has
// answered nothing, and is sent what was held from it. Where it
// says a reach again it is held again, and the link, which had
// begun to share quests with it as with one of the person's own,
// ends in order to begin again. The log, told what a held machine
// is told and sent as the first hold of the link began, is told so
// no second time: an end that says a reach and none in turn would
// otherwise have this one say a line each time.
#[tokio::test]
async fn a_hold_left_by_the_machines_own_word_sends_what_was_held_and_begins_again_unsaid() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (store, answers) = (Memory::default(), Arc::new(AtomicBool::new(false)));
    tide_speaks(&store);
    let (mut lines, mut far, _starting, ended) =
        skiff_in(dir.path(), "first", &store, &answers).await;
    let grouped = recent(0, "TIDE01", 1);
    let early = said_once_tern_is_held(&store, &mut lines, &mut far, &grouped).await;
    let begun = crate::lines::said_holding("so tern is held by its reach").len();
    assert!(
        !went(&early, &[&grouped]) && begun == 1,
        "tern is held by its reach, so it is sent no line a worker can't use, and the \
         log is told so as that first hold begins ({begun}): {early:?}"
    );

    says(&mut far, &[tern_reaching_none(), a_steer_numbered(3)]).await;
    let answers_the_second = |frame: &Frame| matches!(frame, Frame::Started { ask: 3, .. });
    let late = heard_until(&mut lines, answers_the_second).await;
    assert!(
        went(&late, &[&grouped]),
        "tern declares that it reaches no network, so no reach holds it and it is sent \
         what was held from it, with no answer of skiff's node: {late:?}"
    );

    says(&mut far, &[tern_reaching_cove(), a_steer_numbered(4)]).await;
    let answers_the_third = |frame: &Frame| matches!(frame, Frame::Started { ask: 4, .. });
    let last = heard_until(&mut lines, answers_the_third).await;
    let ended = tokio::time::timeout(PATIENCE, ended).await;
    assert!(
        last.iter().any(answers_the_third) && matches!(ended, Ok(Ok(Ok(_)))),
        "tern says a reach again and is held again: skiff's end, which answered what \
         tern asked with that, ends in order to begin again: {ended:?} {last:?}"
    );
    assert_eq!(
        crate::lines::said_holding("so tern is held by its reach").len(),
        1,
        "and the log is told no second time what a held machine is told and sent"
    );
    drop((lines, far));
}

/// How many lines the case below holds for tern: with how long
/// each is they are more than a link's pipe holds unread, so an end
/// that sends them all to a far end that reads none waits part way
/// through.
const LONG_LINES: usize = 12;

/// How long each of those lines is, in bytes.
const LONG: usize = 160 << 10;

// A lift judges each line held again and sends what it may, and a
// far end that takes nothing part way through cuts that short:
// what was yet to be judged is held for a hold still, though none
// stands. The record names each for the next link, which sends
// what tern never took, though each was said two hours ago, past
// any link's reach. The log's line
// of what a hold holds, said by a keep and by the keep an end
// leaves with, is said only while a hold stands: by the count
// alone it would say, of a machine its node has just answered of,
// that the node has given no answer. So skiff holds
// lines for tern, says so at a keep, and eight minutes on reads its
// node's answer; tern says its reach again and reads nothing more,
// and skiff's end, three minutes into sending what it held, gives
// up on tern and ends: more than ten minutes after it last said
// what the hold holds, when a keep would say so again.
#[tokio::test]
async fn an_end_whose_lift_was_cut_short_says_of_no_hold_that_it_stands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (store, answers) = (Memory::default(), Arc::new(AtomicBool::new(false)));
    tide_speaks(&store);
    let (mut lines, mut far, starting, ended) =
        skiff_in(dir.path(), "first", &store, &answers).await;
    says(&mut far, &[tern_reaching_cove(), a_steer()]).await;
    heard_until(&mut lines, answers_the_steer).await;
    let text = "s".repeat(LONG);
    let mut held: Vec<String> = (0..LONG_LINES)
        .map(|n| recent(TWO_HOURS, "TIDE01", n))
        .collect();
    for id in &held {
        store.send_here(id, json!({"id": id, "to": ["#crew"], "text": text}));
    }
    held.push(recent(TWO_HOURS, "TIDE01", LONG_LINES));
    says_to_the_crew(&store, &mut lines, &held[LONG_LINES], LONG_LINES + 1).await;
    assert!(
        keeps_until_said("skiff keeps from tern").await,
        "a keep says what the hold holds while it stands"
    );

    // Eight minutes, inside the ten a keep says that line once in.
    keeps_run(8 * KEEP_EVERY).await;
    answers.store(true, Ordering::SeqCst);
    keeps_until_answered(&starting).await;
    tokio::time::pause();
    says(&mut far, &[tern_reaching_cove()]).await;
    tokio::time::sleep(4 * KEEP_EVERY).await;
    tokio::time::resume();
    let ended = tokio::time::timeout(PATIENCE, ended).await;
    let gave_up = |error: &io::Error| error.to_string().contains("took nothing for");
    assert!(
        matches!(&ended, Ok(Ok(Err(error))) if gave_up(error)),
        "skiff's end gives up on tern, which takes nothing, part way through sending \
         what it held: {ended:?}"
    );
    assert_eq!(
        crate::lines::said_holding("skiff keeps from tern").len(),
        1,
        "the keep the end leaves with says of no hold that it stands, more than ten \
         minutes after a keep last said so, though lines are held for one still"
    );
    drop((lines, far));

    // Tern took none of them on that link, and none is within the
    // next link's reach: each comes by the record alone.
    let (mut lines, mut far, _starting, _ended) =
        skiff_in(dir.path(), "second", &store, &answers).await;
    says(&mut far, &[tern_reaching_cove()]).await;
    hears_each(&mut lines, &held.iter().collect::<Vec<_>>()).await;
}

// As many as 4096 lines are held for a hold, each read from its
// file where it is judged, so none is judged as a presence of the
// held machine's moves: a machine that says a session a second
// would otherwise cost this end a reading of each. The minute's
// keep judges them. What is sent shows it: a line held from tern
// for a group none of its sessions hears stays held as tern says a
// session that hears that group, and goes at the next keep, the
// hold still standing, as a line a worker can use does. It was
// said two hours ago, past the reach a keep reads by, so that keep
// sends it only as one it holds.
#[tokio::test]
async fn a_line_held_for_a_hold_goes_at_the_minute_and_at_no_move_of_a_presence() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (store, answers) = (Memory::default(), Arc::new(AtomicBool::new(false)));
    tide_speaks(&store);
    let (mut lines, mut far, _starting, _ended) =
        skiff_in(dir.path(), "first", &store, &answers).await;
    let grouped = recent(TWO_HOURS, "TIDE01", 1);
    let mut early = said_once_tern_is_held(&store, &mut lines, &mut far, &grouped).await;

    let joins = [
        terns("gust01", &["GUST01"], &["#crew"]),
        a_steer_numbered(3),
    ];
    says(&mut far, &joins).await;
    let answers_the_second = |frame: &Frame| matches!(frame, Frame::Started { ask: 3, .. });
    early.extend(heard_until(&mut lines, answers_the_second).await);
    assert!(
        !went(&early, &[&grouped]),
        "tern is held, and a session of its that comes to hear the line's group has no \
         line held for the hold sent: {early:?}"
    );

    // The link's clock alone runs on, past a keep, which judges
    // the line and sends tern, held still, what a worker can use.
    keeps_run(2 * KEEP_EVERY).await;
    hears_each(&mut lines, &[&grouped]).await;
}

// A line held for want of its sayer's presence waits on that
// presence, not on the lift: once this link has told tern of the
// sayer, the next keep sends the line, tern held still, and leaves
// held the one a worker can't use. The line is said before its
// session stands on skiff, so tern has been told nothing of its
// sayer, and two hours ago, so a keep sends it only as one it
// holds.
#[tokio::test]
async fn a_line_held_for_its_sayer_goes_at_the_keep_after_that_sayer_is_told_the_hold_standing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (store, answers) = (Memory::default(), Arc::new(AtomicBool::new(false)));
    tide_speaks(&store);
    let (grouped, line) = (
        recent(TWO_HOURS, "TIDE01", 1),
        recent(TWO_HOURS, "GALE01", 3),
    );
    let (mut lines, mut far, _starting, _ended) =
        skiff_in(dir.path(), "first", &store, &answers).await;
    said_once_tern_is_held(&store, &mut lines, &mut far, &grouped).await;
    says_as(&store, &line, "GALE01");
    let gale = json!({"session": "gale01", "addresses": ["GALE01"], "groups": []});
    store.start_here("gale01", gale, true);
    let told = |frame: &Frame| presence_of(frame, "gale01");
    let mut early = heard_until(&mut lines, told).await;
    let after = recent(TWO_HOURS / 8, "TIDE01", 4);
    said(&store, &after, "#nobody");
    early.extend(heard_until(&mut lines, |frame| message_of(frame, &after)).await);
    assert!(
        early.iter().any(told) && went(&early, &[&after]) && !went(&early, &[&line]),
        "tern, held, is told of gale01, and that telling sends no line held for want \
         of it: {early:?}"
    );

    // The link's clock alone runs on, past a keep.
    keeps_run(2 * KEEP_EVERY).await;
    let late = hears_each(&mut lines, &[&line]).await;
    assert!(
        !went(&late, &[&grouped]),
        "the keep sends the line whose sayer tern is now told of, and holds still the \
         one a worker can't use: {late:?}"
    );
}

// An end that passes on what it hears holds a word it heard, one a
// worker can't use, for the hold as it holds its own lines: by no
// hour. Held as from a worker it would be set aside an hour from
// when it was sent, and kept for no link after. So a word skiff
// heard, sent two hours ago, is held through two keeps, and one
// heard after them is held with no keep between it and the link's
// end; the record the link leaves names both, and the link after,
// behind a node that guards nothing, sends both.
#[tokio::test]
async fn a_word_an_end_heard_is_held_for_a_hold_past_its_hour_and_kept_for_the_link_after() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (store, answers) = (Memory::default(), Arc::new(AtomicBool::new(false)));
    tide_speaks(&store);
    let (mut lines, mut far, _starting, ended) =
        skiff_guarding_in(dir.path(), "first", &store, (&answers, &[], true)).await;
    let (grouped, passed) = (
        recent(TWO_HOURS, "TIDE01", 1),
        recent(TWO_HOURS, "GULL01", 3),
    );
    let mut early = said_once_tern_is_held(&store, &mut lines, &mut far, &grouped).await;
    heard_from_gull(&store, &passed);
    let after = recent(TWO_HOURS / 8, "TIDE01", 4);
    said(&store, &after, "#nobody");
    early.extend(heard_until(&mut lines, |frame| message_of(frame, &after)).await);
    assert!(
        went(&early, &[&after]) && !went(&early, &[&passed]) && !went(&early, &[&grouped]),
        "tern is held, so skiff's end, which passes each word on, sends it neither its \
         own line nor the word it heard, a worker able to use neither: {early:?}"
    );

    // The link's clock alone runs on, past three keeps.
    keeps_run(3 * KEEP_EVERY).await;
    // One more is heard as the link is about to leave, which no
    // catch-up judges again ahead of the keep its end makes.
    let (late, last) = (
        recent(TWO_HOURS, "GULL01", 5),
        recent(TWO_HOURS / 8, "TIDE01", 6),
    );
    heard_from_gull(&store, &late);
    said(&store, &last, "#nobody");
    let rest = heard_until(&mut lines, |frame| message_of(frame, &last)).await;
    assert!(
        went(&rest, &[&last]) && !went(&rest, &[&late]),
        "a word heard after those keeps is held from tern as the first was: {rest:?}"
    );
    leaves_in_order(lines, far, ended).await;
    let kept = store.held_back("tern", 0);
    assert!(
        kept.contains(&passed) && kept.contains(&late),
        "no keep set either word aside by its hour, the one its end makes neither, and \
         the link keeps both for the next: {kept:?}"
    );

    answers.store(true, Ordering::SeqCst);
    let (mut lines, mut far, _starting, _ended) =
        skiff_guarding_in(dir.path(), "second", &store, (&answers, &[], true)).await;
    says(&mut far, &[tern_reaching_cove()]).await;
    hears_each(&mut lines, &[&passed, &late, &grouped]).await;
}

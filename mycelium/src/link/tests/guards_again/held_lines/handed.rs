//! What the link after a hold does with the lines it is handed, as
//! it first catches up and the machine has yet to say anything of
//! itself: one whose sayer the machine is untold of, and one a
//! worker can't use, stay in hand, under no hour, until the machine
//! says its reach, and a link that ends before then keeps each for
//! the link after.

use super::*;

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
// old, is handed to the link after and judged by its first
// catch-up as from an end yet to say its machine, which a worker's
// end holds from by the hour: held so, the keep written as that
// link ended set it aside, and a record that moved named it no
// more. It stays in hand instead, set aside by no hour, so the
// record that link's end writes, moved by a line said meanwhile,
// names both, and the link after that sends the old one once
// skiff's node guards nothing.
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

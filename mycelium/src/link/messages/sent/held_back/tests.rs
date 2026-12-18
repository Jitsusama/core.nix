use super::*;

/// When the cases' words were sent, and the hour before which one
/// held back is set aside, in milliseconds.
const SENT: i64 = 1_797_000_000_000;

/// The id of the `n`th word TIDE01 said, sent at `at`.
fn word(at: i64, n: usize) -> String {
    format!("{at}-TIDE01-1-{n:05x}")
}

/// Holds `id` back as a word that waits on what a machine at
/// either end is known for.
fn waits(held: &mut HeldBack, id: String) {
    held.wait(id);
}

/// What `held` keeps for the next link as its link ends, and how
/// many words that waited it lets go.
fn ends(held: &mut HeldBack) -> (BTreeSet<String>, usize) {
    let let_go = held.held_again_at_its_end();
    (held.to_keep().unwrap_or_default(), let_go)
}

/// Has `held` be as it is once a catch-up of its link has judged
/// all it holds.
fn catches_up(held: &mut HeldBack) {
    held.caught_up();
}

/// How many words that waited and were set aside `held` keeps
/// in hand for its link's end.
fn in_hand(held: &HeldBack) -> usize {
    held.waited.len()
}

/// Leaves `id` in hand as a link opens, where `held` may, and
/// answers whether it did.
fn leaves_in_hand(held: &mut HeldBack, id: &str) -> bool {
    held.leave_in_hand(id)
}

/// What the log is owed now of the words that wait.
fn owed(held: &mut HeldBack) -> Option<(usize, usize)> {
    held.waits_owed(Instant::now())
}

// A lead's ruling of 12 December 2026 on a wait that may last a
// link's life: a machine held by its reach waits, as one yet to
// declare itself does, on what it is known for, and each word it
// heard waited with it, every one read again each minute for an
// hour, with no count. No more than 4096 are read again a
// minute: one that comes while so many wait is set aside as it
// comes, and takes a place once one is let go. One held with
// nothing kept of it for another cause takes no place among
// them (our council 000018).
#[test]
fn no_more_words_that_wait_are_read_again_a_minute_than_the_most_and_the_rest_are_set_aside() {
    let mut held = HeldBack::default();
    held.hold(word(SENT - 1, 0), None);
    for n in 0..=MOST {
        waits(&mut held, word(SENT, n));
    }
    let last = word(SENT, MOST);
    assert_eq!(
        held.ids().count(),
        MOST + 1,
        "as many as a minute reads again, beside the one held for another cause"
    );
    assert!(
        !held.holds(&last) && held.aged.contains(last.as_str()) && held.aged.len() == 1,
        "and the one past them is set aside as it comes: {:?}",
        held.aged
    );
    waits(&mut held, word(SENT, 0));
    assert_eq!(
        held.ids().count(),
        MOST + 1,
        "one that waits already waits once"
    );
    held.let_go(&word(SENT, 0));
    waits(&mut held, word(SENT, MOST + 1));
    assert!(
        held.holds(&word(SENT, MOST + 1)) && held.aged.len() == 1,
        "and one let go leaves its place to the next that comes"
    );
    // Two hand faults lived here: a word that waits is judged by
    // its file, read again, and one held before that is set
    // aside as it comes to wait leaves the record.
    let known = std::sync::Arc::new(usable::Known::of(&[], 0));
    let lives = usable::Lives::among(known, "tern", true);
    assert_eq!(
        (
            held.holds(&word(SENT, 1)),
            held.usable(&word(SENT, 1), &lives, |_| None)
        ),
        (true, None),
        "a word that waits is held, and judged by nothing kept of it"
    );
    let (mut full, late) = (HeldBack::default(), word(SENT, MOST + 1));
    full.hold(late.clone(), None);
    for n in 0..MOST {
        waits(&mut full, word(SENT, n));
    }
    full.changed = false;
    waits(&mut full, late);
    assert!(
        full.to_keep().is_some(),
        "one held, set aside as it comes to wait past the most, moves what is kept"
    );
}

// The same ruling, and what its writer then found at the source:
// a wait that ends by ending the link, as a held machine's may
// once its node answers, left what was set aside in no record,
// and the next link reaches back ten minutes before it last
// heard that machine. So a word that waited and was set aside
// is named in the record the link's end keeps, and one set
// aside that waited on no machine is not, as before, on a link
// where words waited too.
#[test]
fn what_was_set_aside_while_words_waited_is_kept_for_the_next_link_as_this_one_ends() {
    let hour = SENT + 1;
    let mut aside = set_aside::Gathered::default();
    let mut held = HeldBack::default();
    waits(&mut held, word(SENT, 1));
    held.hold(word(SENT, 2), None);
    held.age(hour, 0, &mut aside);
    assert!(held.is_empty(), "an hour sets both aside");
    let (kept, let_go) = ends(&mut held);
    assert!(
        kept.contains(&word(SENT, 1)) && let_go == 0,
        "and the link's end keeps the one that waited for the next: {kept:?}"
    );
    assert!(
        !kept.contains(&word(SENT, 2)),
        "one set aside that waited on no machine is left out, as it was: {kept:?}"
    );
}

// Our council 000018, four of its reviewers: a link's end held
// again every word ever set aside on it, and the next link read
// each one's file, set it aside again and named it again at its
// own end, a week of words a link for as long as a node stayed
// silent. A link's end keeps for the next no more words that
// waited than a minute reads again: those that still wait, then
// those set aside last, and it counts the others as let go. So
// the link after it, where the wait stands, holds no more.
#[test]
fn a_links_end_keeps_for_the_next_no_more_words_that_waited_than_a_minute_reads_again() {
    let mut held = HeldBack::default();
    for n in 0..MOST + 10 {
        waits(&mut held, word(SENT, n));
    }
    let (kept, let_go) = ends(&mut held);
    assert_eq!(
        (kept.len(), let_go),
        (MOST, 10),
        "those that wait fill the most, so each set aside is let go"
    );
    assert_eq!(ends(&mut held).1, 0, "which an end counts once");

    let hour = SENT + 1;
    let mut aside = set_aside::Gathered::default();
    let mut held = HeldBack::default();
    for n in 0..MOST + 10 {
        waits(&mut held, word(SENT, n));
    }
    held.age(hour, 0, &mut aside);
    assert!(held.is_empty(), "an hour sets aside each that waited");
    assert_eq!(
        in_hand(&held),
        MOST,
        "and of those set aside no more are kept in hand than a link's end may keep"
    );
    for n in 0..3 {
        waits(&mut held, word(hour, n));
    }
    let (kept, let_go) = ends(&mut held);
    let in_hand_first = (0..3).any(|n| kept.contains(&word(SENT, n)));
    assert_eq!(
        (kept.len(), let_go, in_hand_first),
        (MOST, 13, false),
        "three still wait, and of those in hand the first three set aside are let go"
    );
    assert!(
        kept.contains(&word(SENT, 3)) && kept.contains(&word(SENT, MOST - 1)),
        "and each set aside after them is kept"
    );

    let mut next = HeldBack::of(kept.into_iter().collect());
    for id in next.read_again() {
        waits(&mut next, id);
    }
    let (_, let_go) = ends(&mut next);
    assert_eq!(
        (next.ids().count(), let_go),
        (MOST, 0),
        "the next link, where the wait stands, holds and leaves no more"
    );
}

// Our council 000019: no case ended a link after a wait that had
// settled once, where what was set aside before is counted no
// more, nor one that opened on words a link's end kept, which
// are an hour old as it opens. Each keeps no more than the most
// and counts what it lets go from what was set aside since.
#[test]
fn a_link_that_judged_all_again_or_opened_on_what_was_kept_ends_by_the_same_bound() {
    let hour = SENT + 1;
    let mut held = HeldBack::default();
    waits(&mut held, word(SENT, 0));
    held.age(hour, 0, &mut set_aside::Gathered::default());
    held.judge_aged_again();
    assert_eq!(
        in_hand(&held),
        0,
        "judged again, none is in hand as one set aside"
    );
    for n in 1..MOST + 2 {
        waits(&mut held, word(hour, n));
    }
    let (kept, let_go) = ends(&mut held);
    assert_eq!(
        (kept.len(), let_go),
        (MOST + 1, 1),
        "the one judged again is held as any, the most wait, and the one past them is let go"
    );

    let mut next = HeldBack::default();
    for n in 0..MOST {
        waits(&mut next, word(SENT, n));
    }
    next.age(hour, 0, &mut set_aside::Gathered::default());
    for n in 0..MOST + 5 {
        waits(&mut next, word(hour, n));
    }
    let (kept, let_go) = ends(&mut next);
    let new_kept = (0..MOST).all(|n| kept.contains(&word(hour, n)));
    assert_eq!(
        (kept.len(), let_go, new_kept),
        (MOST, MOST + 5, true),
        "a link opened on the most, each an hour old, keeps the most that wait and lets go \
         each set aside"
    );
}

// A word the last link kept for this one to judge is an hour old
// as this one opens. Where this link ended in order before a
// catch-up of its own judged it, the end's keep set it aside past
// its hour, so a record written then named it no more and the next
// link's reach is before it. No word a link was handed is set
// aside until a catch-up of that link has judged it: a link that
// ends first keeps each in hand, lets none go and says none let go,
// and writes a record only where something moved, which names
// each, however many, so one that moved nothing leaves the last
// record as it stood. Once a catch-up has judged all held, what
// it left is set aside past its hour as any word a link holds is:
// one that never waited is kept for no link, and none is let go.
#[test]
fn a_word_a_link_was_handed_is_kept_in_hand_until_a_catch_up_of_its_own_has_judged_it() {
    let hour = SENT + 1;
    let handed: HashSet<String> = (0..MOST + 3).map(|n| word(SENT, n)).collect();
    let mut held = HeldBack::of(handed.clone());
    held.age(hour, 0, &mut set_aside::Gathered::default());
    assert_eq!(
        held.ids().count(),
        MOST + 3,
        "an hour sets aside no word this link was handed and has yet to judge"
    );
    assert_eq!(
        (held.held_again_at_its_end(), held.to_keep()),
        (0, None),
        "a link that ends so lets none go, and having moved nothing writes no record, so \
         the last stands"
    );
    held.hold(word(hour, 0), None);
    let kept = held.to_keep().expect("what is held moved");
    assert!(
        handed.iter().all(|id| kept.contains(id)),
        "and where something moved, the record names each handed word still, past the most \
         a minute reads again"
    );

    catches_up(&mut held);
    held.age(hour, 0, &mut set_aside::Gathered::default());
    assert!(
        !handed.iter().any(|id| held.holds(id)),
        "one a catch-up of this link judged and left held is set aside past its hour"
    );
    let (kept, let_go) = ends(&mut held);
    assert!(
        let_go == 0 && !handed.iter().any(|id| kept.contains(id)),
        "as one that never waited: kept for no link, and none let go, as before"
    );
}

// A word that waited, was set aside past its hour and is held
// again as a wait ends is judged by the pass that follows, and a
// link that ends before that pass reaches it kept it for no link:
// it was held again as any word and set aside as one that never
// waited. It is kept in hand as one the link was handed. One held
// for another cause and judged again with it ages as before, so a
// judging again keeps for the next link no word that never waited.
// The record a keep wrote while both were set aside names neither,
// so the link's end writes one anew.
#[test]
fn a_word_that_waited_and_is_judged_again_is_kept_in_hand_and_no_other_is() {
    let hour = SENT + 1;
    let mut held = HeldBack::default();
    waits(&mut held, word(SENT, 0));
    held.hold(word(SENT, 1), None);
    held.age(hour, 0, &mut set_aside::Gathered::default());
    assert!(held.is_empty(), "an hour sets both aside");
    // A keep writes the record while both are set aside, so it names
    // neither.
    held.changed = false;
    held.judge_aged_again();
    held.age(hour, 0, &mut set_aside::Gathered::default());
    let let_go = held.held_again_at_its_end();
    let kept = held.to_keep().expect("a record is written anew");
    assert!(
        kept.contains(&word(SENT, 0)) && let_go == 0,
        "the one that waited is kept for the next link, and none is let go: {kept:?}"
    );
    assert!(
        !kept.contains(&word(SENT, 1)),
        "the one that never waited is set aside again and left out, as before: {kept:?}"
    );
}

// The same ruling: a machine that has waited a week reads as one
// in its log. What waits is owed a line at the first keep that
// finds any, with how many wait and how many that waited are
// set aside; then once in ten minutes.
#[tokio::test(start_paused = true)]
async fn what_waits_is_owed_the_log_once_in_ten_minutes_with_how_many_wait_and_are_set_aside() {
    let mut held = HeldBack::default();
    assert_eq!(owed(&mut held), None, "none waits, so nothing is said");
    held.hold(word(SENT - 1, 0), None);
    assert_eq!(owed(&mut held), None, "nor of one held for another cause");
    waits(&mut held, word(SENT - 1, 2));
    assert_eq!(
        held.judged_at_a_move(),
        Vec::<String>::new(),
        "and neither is judged again as a presence moves, which a word that waits isn't for"
    );
    held.let_go(&word(SENT - 1, 2));
    waits(&mut held, word(SENT - 1, 1));
    held.age(SENT, 0, &mut set_aside::Gathered::default());
    held.judge_aged_again();
    held.let_go(&word(SENT - 1, 1));
    held.let_go(&word(SENT - 1, 0));
    assert_eq!(
        owed(&mut held),
        None,
        "nor of one that waited, was set aside and has been judged again since"
    );
    for n in 0..MOST + 2 {
        waits(&mut held, word(SENT, n));
    }
    assert_eq!(
        owed(&mut held),
        Some((MOST, 2)),
        "those that wait, and those that waited and are set aside"
    );
    let short = set_aside::SAID_EVERY.saturating_sub(Duration::from_secs(1));
    tokio::time::advance(short).await;
    assert_eq!(owed(&mut held), None, "within ten minutes nothing more");
    waits(&mut held, word(SENT, MOST + 2));
    tokio::time::advance(Duration::from_secs(1)).await;
    assert_eq!(
        owed(&mut held),
        Some((MOST, 3)),
        "and ten minutes on, with one more set aside since"
    );
}

/// Holds `id` back for a machine a reach holds.
fn holds_for_a_hold(held: &mut HeldBack, id: String) {
    held.hold_for_a_hold(id, None);
}

/// Holds `id`, held as from a worker, for a machine a reach holds
/// instead, where one more may be held so.
fn turns_to_a_hold(held: &mut HeldBack, id: &str) {
    held.turn_to_a_hold(id);
}

/// What the log is owed now of the lines held for a machine a
/// reach holds: how many, and how many more are held beside the
/// most as from a worker.
fn held_owed(held: &mut HeldBack) -> Option<(usize, usize)> {
    held.holds_owed(Instant::now())
}

// A line a worker's end holds from a machine a reach holds may
// wait longer than its hour for the answer that judges that
// machine, and what an hour sets aside no record names: a link
// that ended after it, or an end killed, would lose the line to a
// machine that may be the person's own. No hour sets such a line
// aside, and each record names it, where one held beside it as
// from a worker is set aside and named no more. It is read with
// the minute alone, as one kept whole is, and held no more once it
// is sent. The week a record reaches back sets it aside.
#[test]
fn no_hour_sets_aside_a_line_held_for_a_machine_a_reach_holds_and_each_record_names_it() {
    let hour = SENT + 1;
    let mut held = HeldBack::default();
    holds_for_a_hold(&mut held, word(SENT, 0));
    held.hold(word(SENT, 1), None);
    assert_eq!(
        held.judged_at_a_move(),
        Vec::<String>::new(),
        "neither is judged again as a presence moves"
    );
    assert_eq!(
        held_owed(&mut held),
        Some((1, 0)),
        "and the log is owed one held for the hold, and nothing of the one beside it \
         while fewer are held so than may be"
    );
    held.age(hour, 0, &mut set_aside::Gathered::default());
    let kept = held.to_keep().expect("what is held moved");
    assert!(
        kept.contains(&word(SENT, 0)),
        "a line held for a machine a reach holds is kept past its hour: {kept:?}"
    );
    assert!(
        !kept.contains(&word(SENT, 1)),
        "one held as from a worker is set aside by its hour, as before: {kept:?}"
    );
    held.changed = false;
    held.age(hour + 1, 0, &mut set_aside::Gathered::default());
    assert!(
        held.holds(&word(SENT, 0)) && held.to_keep().is_none(),
        "it stays held at the keep after, and a record that names it is written no more \
         than once"
    );
    held.release(&word(SENT, 0));
    assert!(held.is_empty(), "and is held no more once it is sent");

    // One an hour set aside comes back to be judged with no record
    // written for it, and is held as from a worker again with none.
    held.judge_aged_again();
    held.hold(word(SENT, 1), None);
    assert!(
        held.to_keep().is_none(),
        "one set aside and held again as from a worker is named by no record, as before"
    );
    turns_to_a_hold(&mut held, &word(SENT, 1));
    let kept = held.to_keep().expect("what is held for a hold moved");
    assert!(
        kept.contains(&word(SENT, 1)),
        "and by the next once it is held for a machine a reach holds instead: {kept:?}"
    );
    held.age(hour, SENT + 1, &mut set_aside::Gathered::default());
    assert!(
        held.is_empty(),
        "and a keep sets it aside once it was sent before the week a record reaches back"
    );
}

// The lines held for a machine a reach holds are counted by
// themselves: a word heard over a link that waits takes none of
// their places, and they take none of its. As many are held so as
// a minute reads again, the first to come: one that comes while so
// many are held is held as from a worker, set aside by its hour
// and kept for no link, and counted for the log for as long as it
// is held so, and takes a place once one is let go. One held so
// and then held as from a worker, as a lift holds each it leaves
// to a machine judged a worker, gives its place up as well, and
// the log is owed nothing of a hold once each has.
#[tokio::test(start_paused = true)]
async fn lines_held_for_a_hold_are_counted_apart_and_those_past_the_most_are_a_workers() {
    let hour = SENT + 2;
    let mut held = HeldBack::default();
    assert_eq!(
        held_owed(&mut held),
        None,
        "the log is owed nothing where none is held"
    );
    for n in 0..MOST {
        waits(&mut held, word(SENT, n));
    }
    for n in 0..=MOST {
        holds_for_a_hold(&mut held, word(SENT + 1, n));
    }
    assert_eq!(
        held_owed(&mut held),
        Some((MOST, 1)),
        "as many are held for the hold as may be, beside as many words that wait, and one \
         more is held beside them as from a worker"
    );
    assert_eq!(
        held_owed(&mut held),
        None,
        "which the log is owed no more until ten minutes have gone"
    );
    tokio::time::advance(set_aside::SAID_EVERY).await;
    assert_eq!(
        held_owed(&mut held),
        Some((MOST, 1)),
        "and is owed the same then, both being held still"
    );
    assert_eq!(
        owed(&mut held),
        Some((MOST, 0)),
        "and no word that waits gave up its place to them"
    );
    turns_to_a_hold(&mut held, &word(SENT + 1, MOST));
    held.age(hour, 0, &mut set_aside::Gathered::default());
    let kept = held.to_keep().expect("what is held moved");
    assert!(
        (0..MOST).all(|n| kept.contains(&word(SENT + 1, n))),
        "the first to come are kept, past their hour"
    );
    assert!(
        !kept.contains(&word(SENT + 1, MOST)),
        "and the last, which came once as many were held as may be and may not be turned \
         to one of them, is set aside by its hour as a worker's is"
    );
    held.let_go(&word(SENT + 1, 0));
    holds_for_a_hold(&mut held, word(SENT + 1, MOST + 1));
    held.age(hour, 0, &mut set_aside::Gathered::default());
    assert!(
        held.holds(&word(SENT + 1, MOST + 1)),
        "one that comes once a place is free takes it, and no hour sets it aside"
    );
    for n in 1..MOST + 2 {
        held.hold(word(SENT + 1, n), None);
    }
    tokio::time::advance(set_aside::SAID_EVERY).await;
    assert_eq!(
        held_owed(&mut held),
        None,
        "and once each is held as from a worker instead, none is held for a hold and \
         the log is owed nothing of one"
    );
}

/// The most that wait at once, as the ruling names it.
const MOST: usize = 4096;

// A link leaves in hand as it opens no more of what it was handed
// than a hold may hold: one past them is judged as any is, so links
// that keep ending as they open leave no more than that under no
// hour. And none the last link's record didn't name.
#[test]
fn a_link_leaves_in_hand_no_more_of_what_it_was_handed_than_a_hold_may_hold() {
    let mut held = HeldBack::of((0..=MOST).map(|n| word(SENT, n)).collect());
    assert!(
        !leaves_in_hand(&mut held, &word(SENT + 1, 0)),
        "one no link handed on isn't left in hand"
    );
    let left = (0..MOST).filter(|n| leaves_in_hand(&mut held, &word(SENT, *n)));
    assert_eq!(
        left.count(),
        MOST,
        "as many are left in hand as a hold may hold"
    );
    assert!(
        !leaves_in_hand(&mut held, &word(SENT, MOST)),
        "and one more is judged as any is"
    );
}

// A measure of a node with 41 links: each held back the same hour
// of messages and kept a copy of its own of every id and of what
// each message names, some 56 MiB of the 731 MiB the node held.
// So links that hold back one message keep one copy of its id and
// of what it names.
#[test]
fn links_that_hold_back_one_message_keep_one_copy_of_its_id_and_of_what_it_names() {
    let known = std::sync::Arc::new(usable::Known::of(&[], 0));
    let lives = usable::Lives::among(known, "tern", true);
    let body = serde_json::json!({"from": "TIDE01", "to": ["@TIDE02"]});
    let mut links = [HeldBack::default(), HeldBack::default()];
    for held in &mut links {
        let (usable, aim) = lives.judged(&body, |_| None);
        assert!(
            !usable && aim.is_some(),
            "a worker no session of which is the peer can't use it"
        );
        held.hold(word(SENT, 1), aim);
    }
    let kept = |held: &HeldBack| {
        let (id, by) = held.held.iter().next().expect("the one held");
        let HeldBy::Aim(aim) = by else {
            panic!("it is held by what was kept of it: {by:?}");
        };
        let peer = aim.peers().next().expect("the peer it names");
        (id.as_ptr(), peer.as_ptr())
    };
    let [kestrel, osprey] = &links;
    assert_eq!(
        kept(kestrel),
        kept(osprey),
        "the two links keep the one copy of its id and of the peer it names"
    );
}

// The same measure: what a link keeps of each message beside what
// links share is kept once a link, in the map of what it holds
// back, where an id took 24 bytes and what one is judged by 96.
// A link keeps there a name for the id, and for what the message
// names with what the link itself found of what it answers.
#[test]
fn a_link_keeps_of_each_message_it_holds_back_only_a_name_for_what_links_share() {
    let mut held = HeldBack::default();
    held.hold(word(SENT, 1), None);
    let id = held.held.keys().next().expect("the one held");
    assert_eq!(
        (size_of_val(id) <= 16, size_of::<HeldBy>() <= 32),
        (true, true),
        "an id is kept in {} bytes and what it is held by in {}",
        size_of_val(id),
        size_of::<HeldBy>()
    );
}

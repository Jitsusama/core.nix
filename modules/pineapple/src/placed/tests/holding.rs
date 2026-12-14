//! A stops folder held to one writer, and waited for no longer than
//! its wait when another keeps it.

use super::*;
use std::time::Duration;

/// What a holder waited out in 20 ms is said to have been.
const KEPT: &str = "another still holds it after 20ms, and for the next minute, or until one \
                    is taken, a folder asked for here is waited for no longer than 50ms";

/// What a folder that can't be held at all is said with.
const ONCE: &str = " since it was read; the command or connection that asked says no more \
                    of one that can't be held at all, this or another, for a minute or until \
                    it holds a folder";

/// Whether `folder` is held now, as another open of it finds it.
fn held_now(folder: &Path) -> bool {
    let other = File::open(folder).expect("the folder opens");
    hold::tests::held_by_another(&other)
}

#[test]
fn a_folder_let_go_is_free_though_a_copy_of_the_file_it_was_held_by_stays_open() {
    let folder = scratch("hold-copied");
    let first = File::open(&folder).expect("the folder opens");
    first.try_lock().expect("the folder is free");
    let left = first.try_clone().expect("a copy of the first open's file");
    drop(first);
    let stays = held_now(&folder);
    left.unlock().expect("the copy lets go");
    assert!(
        stays && !held_now(&folder),
        "a copy left open of a file that took the hold keeps it past that \
         file's close, as a child's copy does, until an unlock: {stays}"
    );
    let looked = File::open(&folder).expect("the folder opens");
    let copy = looked.try_clone().expect("a copy of the look's file");
    let found = hold::tests::held_by_another(&looked);
    drop(looked);
    assert!(
        !found && !held_now(&folder),
        "a look that finds the folder free takes the hold to see, and lets go by \
         an unlock, so a copy of its file left open, as a child started meanwhile \
         keeps one until it runs its program, holds nothing: {found}"
    );
    let held = alone(&folder).sure();
    let kept = held.copied().expect("a copy of the hold's file");
    drop(held);
    assert!(
        !held_now(&folder),
        "and a hold dropped lets go the same way, whatever copy of its file \
         stays open"
    );
    drop((copy, kept));
    let _ = fs::remove_dir_all(&folder);
}

/// What is said of `folder` gone on with unheld, for `why`.
fn unheld(folder: &Path, why: &str) -> String {
    format!(
        "the stops' folder {} isn't held, as {why}, so a record is read and placed there \
         without holding it, and may be placed over one another placed since it was read",
        folder.display()
    )
}

#[test]
fn a_folder_another_lets_go_of_in_its_wait_is_held_and_nothing_is_said() {
    let folder = scratch("hold-waits");
    let other = alone(&folder).sure();
    hold::tests::waiting(move || drop(other));
    let (held, said, _) = placing(None, || alone(&folder));
    assert!(
        held.holds() && said.is_empty() && held_now(&folder),
        "one that found the folder held has it once the other lets go, and says \
         nothing: {held:?} {said:?}"
    );
    drop(held);
    assert!(
        !held_now(&folder) && hold::tests::ran_out().is_none(),
        "and it is held no longer than what was answered is kept, by a thread no \
         wait has spent, as its wait got the folder"
    );
    let _ = fs::remove_dir_all(&folder);
}

#[test]
fn a_folder_let_go_only_as_its_wait_is_up_is_asked_for_once_more_and_held() {
    let folder = scratch("hold-last");
    let other = alone(&folder).sure();
    // Long enough that a thread kept from running for less than it,
    // between the wait's start and its first ask, still finds that
    // wait not yet up.
    let wait = Duration::from_millis(250);
    // Let go only once the folder was found held, as by one kept from
    // running.
    hold::tests::waiting(move || {
        // The wait passes, begun before this, so it is up before the
        // folder is asked for again.
        std::thread::sleep(wait);
        drop(other);
    });
    let (held, said, _) = placing(None, || hold::within(&folder, wait));
    assert!(
        held.holds() && said.is_empty() && hold::tests::ran_out().is_none(),
        "a folder is asked for a last time once its wait is up, so one let go by \
         then is held however late, and nothing is said: {held:?} {said:?}"
    );
    let _ = fs::remove_dir_all(&folder);
}

#[test]
fn a_folder_still_held_once_its_wait_is_up_is_gone_on_without_which_is_said_once() {
    let folder = scratch("hold-kept");
    let other = alone(&folder).sure();
    let wait = Duration::from_millis(20);
    let (gone_on, said, _) = placing(None, || hold::within(&folder, wait));
    let names = unheld(&folder, KEPT);
    let (asked, again) = (hold::tests::found_held(), hold::tests::asked_held());
    assert!(
        !gone_on.holds() && said == [names.clone()],
        "what waited out a holder that kept the folder goes on without the hold, \
         and says so: {gone_on:?} {said:?}"
    );
    // The next asks on this thread, as for a resume's later records.
    let (unheld, said, _) = placing(None, || [alone(&folder), alone(&folder)]);
    let again = hold::tests::asked_held() - again;
    assert!(
        unheld.iter().all(|one| !one.holds())
            && said.is_empty()
            && hold::tests::found_held() == asked + 2
            && held_now(&folder),
        "a thread that waited a holder out asks for each record after and says no \
         more: {unheld:?} {said:?}"
    );
    assert!(
        (4..=2 * hold::tests::brief_asks()).contains(&again),
        "and it waits the less for each: it asks again through no more than its \
         brief wait, where the whole would have it ask a thousand times: {again}"
    );
    drop(other);
    assert!(
        !held_now(&folder),
        "and none of them holds a thing, so the next to ask isn't kept waiting"
    );
    let (free, said, _) = placing(None, || alone(&folder));
    assert!(
        free.holds() && said.is_empty(),
        "and it still takes a folder that is free: {free:?} {said:?}"
    );
    drop(free);
    let other = alone(&folder).sure();
    let (gone_on, said, _) = placing(None, || hold::within(&folder, wait));
    assert!(
        !gone_on.holds() && said == [names],
        "having taken the folder, the thread is spent no longer: the next that \
         keeps it is waited out in full, which is said again: {gone_on:?} {said:?}"
    );
    drop(other);
    let _ = fs::remove_dir_all(&folder);
}

#[test]
fn a_thread_that_waited_a_holder_out_still_waits_a_little_for_one_that_lets_go() {
    let folder = scratch("hold-brief");
    let other = alone(&folder).sure();
    hold::tests::ran_out_since(Duration::from_secs(30));
    hold::tests::waiting(move || drop(other));
    let (held, said, _) = placing(None, || alone(&folder));
    assert!(
        held.holds() && said.is_empty() && hold::tests::ran_out().is_none(),
        "within its minute it asks again for a folder found held, so has one let \
         go meanwhile, which ends its minute: {held:?} {said:?}"
    );
    let _ = fs::remove_dir_all(&folder);
}

#[test]
fn a_thread_that_waited_a_holder_out_waits_in_full_again_once_its_minute_is_up() {
    let folder = scratch("hold-minute");
    let other = alone(&folder).sure();
    let wait = Duration::from_millis(20);
    // Half its minute gone: what it asks for and doesn't get leaves
    // the minute counted from the wait that ran out.
    let at = hold::tests::ran_out_since(Duration::from_secs(30));
    let (within, said, _) = placing(None, || hold::within(&folder, wait));
    assert!(
        !within.holds() && said.is_empty() && hold::tests::ran_out() == at,
        "within its minute it goes on unheld and says nothing, and its minute \
         isn't begun again: {within:?} {said:?}"
    );
    hold::tests::ran_out_since(Duration::from_secs(60));
    let (after, said, _) = placing(None, || hold::within(&folder, wait));
    assert!(
        !after.holds() && said == [unheld(&folder, KEPT)],
        "its minute up, it waits a holder out in full again, which is said: \
         {after:?} {said:?}"
    );
    drop(other);
    let _ = fs::remove_dir_all(&folder);
}

#[test]
fn a_folder_that_cant_be_opened_to_hold_is_gone_on_without_which_is_said_once_a_minute() {
    let made = scratch("hold-none");
    let folder = made.join("none");
    let (held, said, _) = placing(None, || alone(&folder));
    let names = unheld(&folder, "it couldn't be opened: ");
    let names = names
        .split_once(", so a record")
        .map_or(names.as_str(), |(start, _)| start);
    assert!(
        !held.holds() && said.len() == 1 && said[0].starts_with(names),
        "no folder to hold refuses nothing: what asked goes on unheld and says why, \
         naming it: {held:?} {said:?}"
    );
    assert!(
        said[0].ends_with(ONCE),
        "and it says last that it isn't said again for a minute: {said:?}"
    );
    // The next asks on this thread, as for a resume's later records.
    let (again, more, _) = placing(None, || [alone(&folder), alone(&folder)]);
    assert!(
        again.iter().all(|one| !one.holds()) && more.is_empty(),
        "it is said once in the thread's minute, not for each record asked for \
         after: {again:?} {more:?}"
    );
    // Half its minute gone: an ask left unsaid leaves the minute
    // counted from the saying.
    let at = hold::tests::said_none_since(Duration::from_secs(30));
    let (within, more, _) = placing(None, || alone(&folder));
    assert!(
        !within.holds() && more.is_empty() && hold::tests::said_none() == at,
        "half a minute on it still says nothing, and its minute isn't begun \
         again: {within:?} {more:?}"
    );
    hold::tests::said_none_since(Duration::from_secs(60));
    let (after, more, _) = placing(None, || alone(&folder));
    assert!(
        !after.holds() && more == said,
        "and again once that minute is up: {after:?} {more:?}"
    );
    // Any folder taken ends the minute, here another than the one
    // that couldn't be held.
    let there = scratch("hold-none-taken");
    drop(alone(&there).sure());
    let (unheld, more, _) = placing(None, || alone(&folder));
    assert!(
        !unheld.holds() && more == said,
        "having taken a folder since, the thread says the next it can't hold: \
         {unheld:?} {more:?}"
    );
    let _ = fs::remove_dir_all(&there);
    let _ = fs::remove_dir_all(&made);
}

#[test]
fn a_folder_whose_ask_is_refused_is_said_in_the_one_minute_with_one_that_cant_be_opened() {
    let folder = scratch("hold-refused");
    hold::tests::refusing_the_ask();
    let (held, said, _) = placing(None, || alone(&folder));
    let names = unheld(&folder, "it couldn't be asked for: ");
    let names = names
        .split_once(", so a record")
        .map_or(names.as_str(), |(start, _)| start);
    assert!(
        !held.holds() && said.len() == 1 && said[0].starts_with(names) && said[0].ends_with(ONCE),
        "a folder the disk won't hold refuses nothing: what asked goes on unheld \
         and says why: {held:?} {said:?}"
    );
    hold::tests::refusing_the_ask();
    let (again, more, _) = placing(None, || [alone(&folder), alone(&folder.join("none"))]);
    assert!(
        again.iter().all(|one| !one.holds()) && more.is_empty(),
        "refused again, and for a folder that can't be opened, it says no more \
         in the same minute, whatever the folder and why: {again:?} {more:?}"
    );
    hold::tests::said_none_since(Duration::from_secs(60));
    hold::tests::refusing_the_ask();
    let (after, more, _) = placing(None, || alone(&folder));
    assert!(
        !after.holds() && more == said,
        "and again once that minute is up: {after:?} {more:?}"
    );
    let _ = fs::remove_dir_all(&folder);
}

#[test]
fn a_folder_waited_out_and_one_that_cant_be_held_are_each_said_in_the_others_minute() {
    let folder = scratch("hold-apart");
    let none = folder.join("none");
    let other = alone(&folder).sure();
    let wait = Duration::from_millis(20);
    // Said for real, so the wait meets what the saying leaves.
    let (_, said, _) = placing(None, || alone(&none));
    let at = hold::tests::said_none();
    assert!(
        said.len() == 1 && at.is_some() && hold::tests::ran_out().is_none(),
        "a folder that can't be held is said, which spends no wait: {said:?}"
    );
    let (gone_on, said, _) = placing(None, || hold::within(&folder, wait));
    assert!(
        !gone_on.holds() && said == [unheld(&folder, KEPT)] && hold::tests::said_none() == at,
        "a thread that said a folder can't be held still waits out in full, and \
         says, the one another keeps from it, which names a second writer, and \
         the minute of what it said is left as it was: {gone_on:?} {said:?}"
    );
    // The thread is now spent by that wait, and its other minute is up.
    let spent = hold::tests::ran_out();
    hold::tests::said_none_since(Duration::from_secs(60));
    let (unopened, said, _) = placing(None, || alone(&none));
    assert!(
        !unopened.holds() && said.len() == 1 && said[0].contains("it couldn't be opened: "),
        "and one spent by a wait still says a folder it can't hold at all: \
         {unopened:?} {said:?}"
    );
    assert!(
        spent.is_some() && hold::tests::ran_out() == spent,
        "which leaves the minute of its wait as it was"
    );
    // Its other minute up again, the ask itself refused, the thread
    // still spent by its wait.
    hold::tests::said_none_since(Duration::from_secs(60));
    hold::tests::refusing_the_ask();
    let (refused, said, _) = placing(None, || alone(&folder));
    assert!(
        !refused.holds()
            && said.len() == 1
            && said[0].contains("it couldn't be asked for: ")
            && hold::tests::ran_out() == spent,
        "and so too one whose ask is refused, the minute of its wait left as it \
         was: {refused:?} {said:?}"
    );
    drop(other);
    let _ = fs::remove_dir_all(&folder);
}

#[test]
fn a_folder_that_cant_be_held_is_said_by_each_thread_that_asks_in_its_own_minute() {
    let made = scratch("hold-each");
    let folder = made.join("none");
    let (_, said, _) = placing(None, || alone(&folder));
    let at = hold::tests::said_none();
    let there = folder.clone();
    let other = std::thread::spawn(move || {
        let (held, said, _) = placing(None, || alone(&there));
        (held.holds(), said)
    })
    .join()
    .expect("another thread asks and ends");
    // Read before the first asks again, so what is held of the
    // minute is the other thread's doing alone.
    let left = hold::tests::said_none();
    // The first asks again, the other having said it since.
    let (_, later, _) = placing(None, || alone(&folder));
    assert!(
        said.len() == 1 && other == (false, said.clone()) && later.is_empty() && left == at,
        "what goes quiet is the thread that said it: another that asks within that \
         minute says it too, and leaves the first's minute as it was, in which it \
         says no more: {said:?} {other:?} {later:?}"
    );
    let _ = fs::remove_dir_all(&made);
}

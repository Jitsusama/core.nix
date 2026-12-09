//! What a round of the GitHub reader couldn't read, owed and read again
//! from where it was to be until it is. So one that keeps failing, or a
//! flood past Joel's rate limit, holds back neither how far the reader
//! has read nor anything else it names. One that fails is asked less
//! often each time, so a broken thread costs his shared limit little, and
//! after [`TRIES`] failed asks it's let go, the journal and a row in For
//! You naming the span nobody read, with its link, so he can look there
//! himself; while that row can't be written, after [`UNTOLD`], the
//! journal alone saying so. One his search or his notifications list again, as it
//! changed, is asked early at no try; one the watch lists again waits its
//! turn, as the watch lists it each round until his words there are read.
//!
//! A thread that was read, where a stop's record couldn't be kept, is
//! owed the same way and counted no failed read: its stop stays unjudged
//! (judging.rs), so each read of the thread judges that stop again. That
//! a stop was heard there is kept with what's owed, so however its last
//! try ends, once it's let go the journal and a row of its own say the
//! stop may not stand, never that the thread went unread. It's let go
//! only once that row is written, and only at a round that asked its
//! thread, so a round cut short before it never ends what the read it
//! wasn't given might yet keep. Where the row can't be written, as on
//! the full disk that keeps no stop either, it's owed for as long as
//! it takes, asked each thirty-second round, since a stop heard is
//! never dropped untold. That holds
//! as far as the mark does: what's owed is kept in the mark, so where
//! that can't be written either, a reader started again knows what it
//! owed only as the mark last said it, and hears the stop again where
//! its thread is listed again from where the mark had read to.
//!
//! Two ways out tell Joel nothing, the journal alone saying the thread
//! is owed no more. A stop whose comment is taken away or
//! edited before its record is kept is judged as it then reads, as one
//! edited before it was first read is. So is one whose words stand and
//! whose standing changed: a stop counts by who said it and where Joel
//! works, both asked again at each read, so one said by a colleague
//! since removed, or on a repository that then answers as none of his,
//! is waved through at that read. Nor is being let go the end: one let
//! go whose thread is listed again while the stop is still within reach
//! is owed afresh, which may yet keep a stop its row said may not stand.

use pineapple::github::{self, Thread};
use pineapple::progress::Owed;

use super::Left;

/// How many failed asks a pull request or issue is owed before it's let
/// go. With each wait doubling up to [`LONGEST`] rounds, that's 224 rounds
/// that tried it, about two hours at a round each half minute, four on a
/// site searched by author, a round a minute: never time asleep, rounds that
/// couldn't start, asks a spent limit kept back, or asks made early
/// because it changed, so a busy thread is let go no sooner.
const TRIES: u32 = 12;

/// How many failed asks a thread whose row in For You can't be written is
/// owed before it's let go anyway, the journal alone saying so: twelve
/// more, 384 rounds at the longest wait, about three hours at a round
/// each half minute, six on a site searched by author, a round a minute,
/// so a rows file that stays broken can't hold every such thread owed for
/// good, each asked every quarter hour against Joel's limit and the site
/// read as never whole.
const UNTOLD: u32 = 2 * TRIES;

/// How many doublings an owed thread's wait between asks grows by, so the
/// longest is 31 rounds, about a quarter hour, half an hour by author.
const LONGEST: u32 = 5;

/// A pull request or issue a round reads, with when what's judged there is
/// from and when it's read from.
pub(super) type Listed = (Thread, u64, u64);

/// What a round reads: the search's `hits` first, as likeliest to hold
/// Joel's stop, then what's `owed` and due, fewest failed asks and oldest
/// first, so neither a flood of what `notified` him, last, nor a thread
/// that keeps failing holds back one never asked. One owed that a search
/// hits again takes its turn among what's owed, so three that keep failing
/// and changing can't spend every round's failures before the rest are
/// asked. One listed twice is read once from the farther back of the two,
/// so nothing owed is skipped; one owed that changed is due at once.
pub(super) fn list(hits: Vec<Listed>, notified: Vec<Listed>, owed: &[Owed]) -> Vec<Listed> {
    let mut threads = hits;
    let mut due = Vec::new();
    for owed in owed {
        let mut listed = (owed.thread.clone(), owed.from, owed.read_from);
        let hit = threads
            .iter()
            .position(|(thread, _, _)| *thread == owed.thread);
        if let Some(place) = hit {
            let (_, from, read_from) = threads.remove(place);
            listed.1 = listed.1.min(from);
            listed.2 = listed.2.min(read_from);
        }
        let changed = hit.is_some() || notified.iter().any(|(thread, _, _)| *thread == owed.thread);
        if owed.skip == 0 || changed {
            due.push((owed.tries, listed));
        }
    }
    due.sort_by_key(|(tries, (_, from, _))| (*tries, *from));
    threads.extend(due.into_iter().map(|(_, listed)| listed));
    for (thread, from, read_from) in notified {
        if !merged(&mut threads, &thread, from, read_from) {
            threads.push((thread, from, read_from));
        }
    }
    threads
}

/// Where Joel `spoke` lately that the search didn't find, read from its
/// `reach`, then what it `found`: his words are listed there long before
/// they're searched, and only what's fresh is read, so they're read first,
/// and owed like the search's. They come before its hits, which anyone's
/// words may list, so others flooding his rate limit can't spend it
/// before what only his own words list is read. That's only for threads
/// not yet owed: one already `owed` isn't listed but owed from no later
/// than the `reach`, so it takes its turn among what's owed, after the
/// search's hits, yet is read from as far back as his words: the watch
/// lists it each round until they're judged, where the search lists one
/// again only once it changes, so listed it would be asked every round,
/// and three failing would spend each round's failures before what
/// notified him is read.
pub(super) fn with_spoken(
    found: Vec<Listed>,
    spoke: Option<Vec<Thread>>,
    reach: u64,
    owed: &mut [Owed],
) -> Vec<Listed> {
    let mut spoken: Vec<Listed> = Vec::new();
    for thread in spoke.into_iter().flatten() {
        if let Some(owed) = owed.iter_mut().find(|owed| owed.thread == thread) {
            owed.from = owed.from.min(reach);
            owed.read_from = owed.read_from.min(reach);
        } else if !found
            .iter()
            .chain(&spoken)
            .any(|(known, _, _)| *known == thread)
        {
            spoken.push((thread, reach, reach));
        }
    }
    spoken.extend(found);
    spoken
}

/// Whether `thread` is in `threads` already, then read from the farther
/// back of where it was and `from` and `read_from`.
fn merged(threads: &mut [Listed], thread: &Thread, from: u64, read_from: u64) -> bool {
    let Some((_, judged, read)) = threads.iter_mut().find(|(listed, _, _)| listed == thread) else {
        return false;
    };
    *judged = (*judged).min(from);
    *read = (*read).min(read_from);
    true
}

/// What a round on the site whose rows `tell` writes, which `began` then
/// owes, of the `threads` it listed, as it `read` them (where they failed,
/// where GitHub said they were gone, and where it stopped asking): those
/// that failed, asked again later each time; those from where it stopped,
/// which a spent limit or too many failures kept back, and what it owed
/// `before` and didn't list, each a round nearer due. One owed that
/// GitHub says is gone is asked again as one that failed, as it says so
/// of one that's there when an organization's sign-in lapses, and one
/// truly gone is let go after its tries, its span named to Joel. One gone
/// that wasn't owed goes, as it did before anything was owed: what notified
/// Joel loses a round's span, but a search hit loses from its reach on,
/// as the search gives it again only once it changes, and while a sign-in
/// lapses each new one there goes so, under a warning each. One read
/// where a stop's record went `unkept` is owed as one that failed, though
/// it's counted among what the round read.
pub(super) fn kept(
    tell: &Left,
    threads: &[Listed],
    read: (&[usize], &[usize], usize),
    before: &[Owed],
    began: u64,
    unkept: &[usize],
) -> Vec<Owed> {
    let (failed, gone, unasked) = read;
    let was = |thread: &Thread| before.iter().find(|owed| owed.thread == *thread);
    let unread = |place: usize| {
        failed.contains(&place)
            || (gone.contains(&place)
                && threads
                    .get(place)
                    .is_some_and(|(it, _, _)| was(it).is_some()))
    };
    let missed = (0..unasked).filter(|place| unread(*place)).count();
    if missed > 0 || unasked < threads.len() {
        eprintln!(
            "<4>{} read {} of the {} it named, so the rest is read again later",
            tell.name,
            unasked - missed,
            threads.len()
        );
    }
    let unlisted = before
        .iter()
        .filter(|owed| !threads.iter().any(|(thread, _, _)| *thread == owed.thread));
    let mut owed: Vec<Owed> = unlisted
        .map(|owed| Owed {
            skip: owed.skip.saturating_sub(1),
            ..owed.clone()
        })
        .collect();
    for (place, (thread, from, read_from)) in threads.iter().enumerate() {
        let asked = place < unasked;
        let unkept = unkept.contains(&place);
        let was = was(thread);
        if asked && !unread(place) && !unkept {
            // Kept at last, or no stop as it now reads (the module's
            // doc): either way the journal says its debt ended.
            if was.is_some_and(|owed| owed.unkept) {
                eprintln!(
                    "<5>{} is owed no more: read again, nothing said there is a stop left \
                     unkept",
                    thread.key()
                );
            }
            continue;
        }
        // Kept from each try before, so one that ends unread tells of
        // the stop heard there all the same.
        let unkept = unkept || was.is_some_and(|owed| owed.unkept);
        // Only an ask its wait chose is a try: one asked early, as it
        // changed, costs nothing, so a busy thread isn't let go sooner.
        let chosen = asked && was.is_none_or(|owed| owed.skip == 0);
        let at = was.map_or(began, |owed| owed.at);
        let tries = was.map_or(0, |owed| owed.tries) + u32::from(chosen);
        // One whose stop went unkept is let go only where it was asked:
        // the read a round cut short before it didn't give it may yet
        // keep it.
        let ends = tries >= TRIES && (asked || !unkept);
        if ends && let_go(tell, (thread, *from), (at, tries), (chosen, unkept)) {
            continue;
        }
        // Asked the round after a first failure, then after waits doubling;
        // one asked early, or not at all, is a round nearer due.
        let skip = if chosen {
            (1 << tries.saturating_sub(1).min(LONGEST)) - 1
        } else {
            was.map_or(0, |owed| owed.skip.saturating_sub(1))
        };
        owed.push(Owed {
            thread: thread.clone(),
            from: *from,
            read_from: *read_from,
            at,
            tries,
            skip,
            unkept,
        });
    }
    owed
}

/// Whether `thread`, judged from `from`, owed since `at` and at its last
/// of `tries`, is let go: once Joel's row says so; one whose row can't
/// be written is owed still, its row tried again each round that lists
/// it and doesn't end it, until its tries reach [`UNTOLD`], or with no
/// such end where a stop heard there went `unkept` on any try, whose
/// row is tried only at rounds that asked it. It's said
/// aloud where this ask was `chosen` by its wait, and as a stop that
/// couldn't be kept where one went `unkept`.
fn let_go(
    tell: &Left,
    (thread, from): (&Thread, u64),
    (at, tries): (u64, u32),
    (chosen, unkept): (bool, bool),
) -> bool {
    let told = if unkept {
        tell.unkept(thread, from, chosen)
    } else {
        tell.thread(thread, from, chosen)
    };
    if told || (tries >= UNTOLD && !unkept) {
        // So the journal tells one Joel was told of from one he wasn't.
        let untold = if told {
            ""
        } else {
            ", and his row in For You saying so couldn't be written"
        };
        let (key, since) = (thread.key(), github::stamp(at));
        if unkept {
            eprintln!(
                "<3>a stop said on {key} couldn't be kept in {tries} tries since {since}, each \
                 failing to read it or to keep its record, so it may not stand: look there \
                 for a stop"
            );
        } else {
            eprintln!(
                "<3>couldn't read {key} in {tries} tries since {since}, each failing or \
                 answered gone, so what was said there from {} on goes unjudged{untold}: look \
                 there for a stop",
                github::stamp(from)
            );
        }
        return true;
    }
    // Said only on a try, not each round a busy thread is listed.
    if chosen && unkept {
        eprintln!(
            "<4>{} is owed still, as a stop said there couldn't be kept and Joel's row saying \
             so isn't written, until its record is kept or the row is",
            thread.key()
        );
    } else if chosen {
        eprintln!(
            "<4>{} is owed still, as Joel's row saying it went unread isn't written, until \
             the row is or it's failed {UNTOLD} tries",
            thread.key()
        );
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::left::Rows;

    /// example/shop's pull request `number`.
    fn thread(number: u64) -> Thread {
        Thread {
            site: "github".to_owned(),
            repo: "example/shop".to_owned(),
            number,
            pull: true,
        }
    }

    /// Pull request `number` owed from `from`, failed `tries` times and
    /// waiting `skip` rounds.
    fn owed(number: u64, from: u64, tries: u32, skip: u32) -> Owed {
        Owed {
            thread: thread(number),
            from,
            read_from: from,
            at: 0,
            tries,
            skip,
            unkept: false,
        }
    }

    #[test]
    fn one_owed_where_joel_spoke_waits_owed_from_as_far_back_as_the_watch_reaches() {
        // Owed from a notification a minute back, where the watch reaches
        // an hour back to Joel's words.
        let mut owing = [Owed {
            read_from: 3540,
            ..owed(12, 3600, 2, 1)
        }];
        let spoke = |numbers: &[u64]| Some(numbers.iter().copied().map(thread).collect::<Vec<_>>());
        let found = with_spoken(Vec::new(), spoke(&[12, 13]), 60, &mut owing);
        assert_eq!(
            found,
            [(thread(13), 60, 60)],
            "only the one not owed is listed"
        );
        assert_eq!(
            owing,
            [Owed {
                read_from: 60,
                ..owed(12, 60, 2, 1)
            }],
            "the owed one is read from his words, waiting as it did"
        );
        let found = with_spoken(Vec::new(), spoke(&[12]), 120, &mut owing);
        assert!(found.is_empty(), "the owed one is listed no later round");
        assert_eq!(owing[0].from, 60, "a later reach never moves it on");
        let found = with_spoken(vec![(thread(20), 9, 9)], spoke(&[20, 21, 21]), 60, &mut []);
        assert_eq!(
            found,
            [(thread(21), 60, 60), (thread(20), 9, 9)],
            "where only he spoke comes before the search's hits, each once"
        );
    }

    #[test]
    fn one_failing_its_last_try_whose_row_cant_be_written_is_owed_still() {
        let rows = Rows::new("unwritten");
        rows.break_home();
        let before = [owed(14, 100, TRIES - 1, 0)];
        let threads = list(Vec::new(), vec![(thread(14), 100, 100)], &before);
        let owing = kept(&rows.left, &threads, (&[0], &[], 1), &before, 900, &[]);

        assert_eq!(
            owing,
            [owed(14, 100, TRIES, 31)],
            "not let go untold, its row tried again when it's next listed"
        );

        // No stop was heard there, so no read is waited for.
        rows.free_home();
        let threads = list(Vec::new(), vec![(thread(14), 100, 100)], &owing);
        let owing = kept(&rows.left, &threads, (&[], &[], 0), &owing, 950, &[]);
        let written = std::fs::read_to_string(rows.home.join("pineapple/missed-github.json"))
            .unwrap_or_default();
        assert!(
            owing.is_empty() && written.contains("pineapple-github-missed-thread-"),
            "listed again, in a round cut short before it, its row is written and it's \
             let go: {written}"
        );
    }

    #[test]
    fn one_whose_row_cant_be_written_is_let_go_at_its_last_held_try() {
        assert_eq!(
            UNTOLD, 24,
            "a rows file that stays broken holds a thread twelve tries past its last"
        );
        let rows = Rows::new("untold");
        rows.break_home();
        let before = [owed(14, 100, UNTOLD - 2, 0)];
        let threads = list(Vec::new(), vec![(thread(14), 100, 100)], &before);
        let mut owing = kept(&rows.left, &threads, (&[0], &[], 1), &before, 900, &[]);
        assert_eq!(
            owing,
            [owed(14, 100, UNTOLD - 1, 31)],
            "a try before its last held try, it's owed still, at the longest wait"
        );

        // Its wait counts down in rounds that don't list it.
        for round in 1..=31 {
            let threads = list(Vec::new(), Vec::new(), &owing);
            owing = kept(
                &rows.left,
                &threads,
                (&[], &[], 0),
                &owing,
                900 + round,
                &[],
            );
        }
        assert_eq!(
            owing,
            [owed(14, 100, UNTOLD - 1, 0)],
            "its wait over, it's due"
        );
        let threads = list(Vec::new(), vec![(thread(14), 100, 100)], &owing);
        let owing = kept(&rows.left, &threads, (&[0], &[], 1), &owing, 940, &[]);
        assert!(
            owing.is_empty(),
            "a rows file that stays broken holds it no longer, the journal alone saying so"
        );
    }

    /// The rounds of the first `rounds` in which one failing every ask is
    /// asked, notified in each if `busy` and only the first if not, and
    /// whether it's owed after them.
    fn asked_while_failing(rounds: u64, busy: bool) -> (Vec<u64>, bool) {
        let rows = Rows::new(&format!("failing-{rounds}-{busy}"));
        let (mut owing, mut asked) = (Vec::new(), Vec::new());
        for round in 1..=rounds {
            let notified = (busy || round == 1).then(|| (thread(14), 100, 100));
            let threads = list(Vec::new(), notified.into_iter().collect(), &owing);
            let failed: Vec<usize> = (0..threads.len()).collect();
            if !threads.is_empty() {
                asked.push(round);
            }
            owing = kept(
                &rows.left,
                &threads,
                (&failed, &[], threads.len()),
                &owing,
                round,
                &[],
            );
        }
        (asked, !owing.is_empty())
    }

    #[test]
    fn one_failing_every_ask_is_asked_after_waits_doubling_to_31_rounds_and_let_go_at_its_twelfth()
    {
        let (asked, owing) = asked_while_failing(224, false);
        assert_eq!(
            asked,
            [1, 2, 4, 8, 16, 32, 64, 96, 128, 160, 192, 224],
            "its waits double to 31 rounds, no longer"
        );
        assert!(!owing, "its twelfth failed ask lets it go");
    }

    #[test]
    fn one_failing_every_ask_that_changes_each_round_is_asked_each_round_and_let_go_no_sooner() {
        let (asked, owing) = asked_while_failing(223, true);
        assert_eq!(
            asked.len(),
            223,
            "one that changes is asked at once, each round"
        );
        assert!(
            owing,
            "asks its changes brought early aren't tries, so it's still owed"
        );
        let (_, owing) = asked_while_failing(224, true);
        assert!(!owing, "it's let go when one untouched is");
    }

    #[test]
    fn a_round_reads_fresh_hits_then_whats_owed_and_due_fewest_tries_first_then_what_notified_joel()
    {
        let hits = vec![(thread(1), 300, 200), (thread(2), 300, 200)];
        let notified = vec![(thread(3), 400, 400), (thread(4), 400, 400)];
        let owing = [
            owed(2, 250, 3, 7),
            owed(4, 350, 1, 5),
            owed(5, 100, 1, 0),
            owed(6, 90, 0, 0),
            owed(7, 50, 1, 3),
        ];
        let threads = list(hits, notified, &owing);

        let numbers: Vec<u64> = threads.iter().map(|(thread, _, _)| thread.number).collect();
        assert_eq!(
            numbers,
            [1, 6, 5, 4, 2, 3],
            "a fresh hit, then what's due by tries and from, a hit or a notified one owed among \
             them though it waits, then the rest notified; one waiting and unchanged isn't read"
        );
        assert_eq!(
            (threads[4].clone(), threads[3].clone()),
            ((thread(2), 250, 200), (thread(4), 350, 350)),
            "one listed twice is judged and read from the farther back of each"
        );
    }

    #[test]
    fn what_a_spent_limit_kept_back_neither_ages_nor_counts_a_try() {
        let before = [Owed {
            at: 5,
            ..owed(14, 100, 11, 0)
        }];
        let threads = list(vec![(thread(12), 300, 300)], Vec::new(), &before);
        let rows = Rows::new("limit");
        let owing = kept(&rows.left, &threads, (&[], &[], 0), &before, 900, &[]);

        let fresh = Owed {
            at: 900,
            ..owed(12, 300, 0, 0)
        };
        assert_eq!(
            owing,
            [fresh, before[0].clone()],
            "both are owed as they were, the one a try from let go not let go"
        );
    }

    #[test]
    fn what_a_spent_limit_kept_back_while_it_waited_is_a_round_nearer_due() {
        // Its search hit lists it early; the limit keeps it unasked.
        let before = [owed(15, 100, 4, 3)];
        let threads = list(vec![(thread(15), 300, 300)], Vec::new(), &before);
        let rows = Rows::new("waited");
        let owing = kept(&rows.left, &threads, (&[], &[], 0), &before, 900, &[]);

        assert_eq!(
            owing,
            [owed(15, 100, 4, 2)],
            "its wait counts the round down, its tries and span kept"
        );
    }

    #[test]
    fn one_owed_that_github_says_is_gone_stays_owed_as_one_failed_and_one_new_goes() {
        let before = [owed(14, 100, 1, 0)];
        let threads = list(vec![(thread(12), 300, 300)], Vec::new(), &before);
        let rows = Rows::new("gone");
        let owing = kept(&rows.left, &threads, (&[], &[0, 1], 2), &before, 900, &[]);

        assert_eq!(
            owing,
            [owed(14, 100, 2, 1)],
            "the owed one is asked again later, the new one goes"
        );
    }

    #[test]
    fn one_read_where_a_stops_record_went_unkept_is_owed_and_read_again_until_its_kept() {
        let rows = Rows::new("unkept");
        let notified = vec![(thread(12), 300, 240), (thread(13), 300, 300)];
        let threads = list(Vec::new(), notified, &[]);
        let owing = kept(&rows.left, &threads, (&[], &[], 2), &[], 900, &[0]);
        let first = Owed {
            read_from: 240,
            at: 900,
            unkept: true,
            ..owed(12, 300, 1, 0)
        };
        assert_eq!(
            owing,
            [first],
            "owed from where it was judged and read, due the next round; the other isn't"
        );

        let threads = list(Vec::new(), Vec::new(), &owing);
        assert_eq!(
            threads,
            [(thread(12), 300, 240)],
            "it's read again though nothing lists it"
        );
        let still = kept(&rows.left, &threads, (&[], &[], 1), &owing, 930, &[0]);
        let second = Owed {
            read_from: 240,
            at: 900,
            unkept: true,
            ..owed(12, 300, 2, 1)
        };
        assert_eq!(
            still,
            [second],
            "unkept again, it waits a round, owed since it first was"
        );

        let threads = list(Vec::new(), vec![(thread(12), 960, 960)], &still);
        let done = kept(&rows.left, &threads, (&[], &[], 1), &still, 990, &[]);
        assert!(
            done.is_empty() && !rows.home.join("pineapple").exists(),
            "read with its record kept, it's owed no longer, and Joel is told nothing"
        );
    }

    #[test]
    fn a_stop_never_kept_is_let_go_in_a_row_of_its_own_saying_it_may_not_stand() {
        let rows = Rows::new("unkept-let-go");
        rows.break_home();
        let heard = |tries: u32, skip: u32| Owed {
            unkept: true,
            ..owed(14, 100, tries, skip)
        };
        let before = [owed(14, 100, UNTOLD - 1, 0)];
        let threads = list(Vec::new(), Vec::new(), &before);
        let owing = kept(&rows.left, &threads, (&[], &[], 1), &before, 900, &[0]);
        assert_eq!(
            owing,
            [heard(UNTOLD, 31)],
            "not let go untold, however many tries a thread that went unread would be"
        );
        // Its wait counts down in rounds that don't list it.
        let mut owing = owing;
        for round in 1..=31 {
            owing = kept(&rows.left, &[], (&[], &[], 0), &owing, 900 + round, &[]);
        }
        assert_eq!(
            owing,
            [heard(UNTOLD, 0)],
            "that a stop was heard there is kept through each round that doesn't list it"
        );
        // Its next try fails to read it.
        let threads = list(Vec::new(), Vec::new(), &owing);
        let owing = kept(&rows.left, &threads, (&[0], &[], 1), &owing, 940, &[]);
        assert_eq!(
            owing,
            [heard(UNTOLD + 1, 31)],
            "nor at a try that fails to read it, the stop heard before owed still"
        );

        // Its row can be written again, in a round cut short before it.
        rows.free_home();
        let row = || {
            std::fs::read_to_string(rows.home.join("pineapple/missed-github.json"))
                .unwrap_or_default()
        };
        let threads = list(Vec::new(), vec![(thread(14), 100, 100)], &owing);
        let owing = kept(&rows.left, &threads, (&[], &[], 0), &owing, 950, &[]);
        assert!(
            owing == [heard(UNTOLD + 1, 30)] && row().is_empty(),
            "a round that didn't ask it lets nothing go and writes no row, as a read \
             may yet keep its stop: {owing:?}"
        );
        let read = kept(&rows.left, &threads, (&[], &[], 1), &owing, 955, &[]);
        assert!(
            read.is_empty() && row().is_empty(),
            "and one that reads it, nothing there left unkept, ends what it owes with \
             no row, however many its tries: {read:?}"
        );
        let owing = kept(&rows.left, &threads, (&[0], &[], 1), &owing, 960, &[]);
        let written = row();
        assert!(owing.is_empty(), "its row written, it's let go: {owing:?}");
        for said in [
            "pineapple-github-missed-unkept-",
            "The Safe Word Couldn't Keep a Stop on GitHub",
            "The safe word heard a stop said on example/shop#14 ",
            " and couldn't keep its record however often it tried, so that stop may not stand",
            "Read https://github.com/example/shop/pull/14 for the stop said then",
        ] {
            assert!(written.contains(said), "the row says {said}: {written}");
        }
        assert!(
            !written.contains("never read") && !written.contains("-missed-thread-"),
            "and nothing says the thread went unread, as it was read, though the try \
             its row was written at didn't read it: {written}"
        );
    }

    #[test]
    fn a_stop_never_kept_and_a_thread_never_read_are_told_in_rows_that_dont_meet() {
        let rows = Rows::new("unkept-apart");
        let before = [owed(14, 100, TRIES - 1, 0)];
        let threads = list(Vec::new(), Vec::new(), &before);
        let unread = kept(&rows.left, &threads, (&[0], &[], 1), &before, 900, &[]);
        let unkept = kept(&rows.left, &threads, (&[], &[], 1), &before, 900, &[0]);
        let written = std::fs::read_to_string(rows.home.join("pineapple/missed-github.json"))
            .unwrap_or_default();
        let rows_of = |kind: &str| written.matches(kind).count();
        assert!(
            unread.is_empty() && unkept.is_empty(),
            "each is let go at its last try"
        );
        assert_eq!(
            (rows_of("-missed-thread-"), rows_of("-missed-unkept-")),
            (1, 1),
            "one thread, one span, and still a row of each kind: {written}"
        );

        // A stop heard on its earlier tries, its last failing to read.
        let heard = [Owed {
            unkept: true,
            ..owed(15, 100, TRIES - 1, 0)
        }];
        let threads = list(Vec::new(), Vec::new(), &heard);
        let ended = kept(&rows.left, &threads, (&[0], &[], 1), &heard, 900, &[]);
        let written = std::fs::read_to_string(rows.home.join("pineapple/missed-github.json"))
            .unwrap_or_default();
        let rows_of = |kind: &str| written.matches(kind).count();
        assert!(
            ended.is_empty() && (rows_of("-missed-thread-"), rows_of("-missed-unkept-")) == (1, 2),
            "one whose stop was heard is told as a stop that couldn't be kept, though its \
             last try didn't read it: {ended:?} {written}"
        );
    }
}

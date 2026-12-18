//! When the owners are asked: each [`PACE`] while a view is told at
//! once, which is someone looking, and otherwise only just ahead of a
//! paced view's next telling, [`REST`] apart at most. The shut launcher
//! and the machine's mycelium node watch always, so asking each pace
//! whoever watched cost 39 to 47 CPU seconds an hour on a laptop at rest
//! (2026-12-18), nearly all of it the owners' commands.
//!
//! A view is a watch that holds the machines or their builders
//! ([`VIEWED`]), as the launcher's and a page's do. The launcher paces
//! its own while its card is down. A view that begins, or drops its pace
//! as the launcher's does when its card comes up, has the owners asked
//! at once where what's held is more than a pace old, so it's told what
//! stands now a tenth of a second after the answer it began with.
//!
//! A watch of the summary and the parts alone is the words being
//! carried, as the node carries them to the realm: it's told at once
//! whatever an ask moves and has the owners asked no sooner, so every
//! other machine reads this one's words at most the rest old. It is
//! told apart by what it watches rather than by a pace of its own
//! because a node is started from a build of its own, which no switch
//! moves, so a node from before this would hold the owners to every
//! pace until its next start.
//!
//! The clock the paces are counted on stops while the machine sleeps,
//! so what's held is aged by the wall's clock too, looked at each pace:
//! a laptop woken from a sleep longer than the rest has the owners asked
//! within a pace of waking, as it had when they were asked every pace.

use std::sync::Arc;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::{Duration, Instant, SystemTime};

use daemon_serve::serve::Shared;
use serde_json::Value;

/// The kinds only a view watches: a machine and a builder are drawn, in
/// the launcher's Machine and on the system page, where the summary and
/// the parts are also carried as words.
pub(super) const VIEWED: [&str; 2] = ["machine", "builder"];

/// How often the owners are asked while a view is told at once. The
/// four together answer in about a tenth of a second, and a machine's
/// state moves on the order of tens of seconds, so this keeps a page
/// and an open launcher within a breath of now. The journal, asked for
/// the firmware's error records in one to two seconds, is asked once a
/// boot, again only when it couldn't be read, and only for a day after
/// the boot (power.rs).
const PACE: Duration = Duration::from_secs(15);

/// How long the owners are left be at most, while every view is paced
/// or none is held: an ask costs a fifth of a CPU second, so thirty an
/// hour is 6 CPU seconds where 240 were 47. A missed read still stands
/// on its owner's last answer for five of these (kept.rs).
const REST: Duration = Duration::from_secs(120);

/// How far ahead of a paced view's telling the owners are asked, so it
/// is told what was read just then rather than a pace before: well past
/// the tenth of a second they take, and under a pace, so asking ahead
/// never asks twice.
const AHEAD: Duration = Duration::from_secs(2);

// `due` holds an ask between a pace and the rest after the last, which
// has no meaning, and panics, where the pace is the longer.
const _: () = assert!(
    PACE.as_millis() <= REST.as_millis() && AHEAD.as_millis() < PACE.as_millis(),
    "the paces are out of order: ahead is under the pace, which is no longer than the rest"
);

/// The paces the owners are asked at.
pub struct Paces {
    /// Between asks while a view is told at once.
    pub looked: Duration,
    /// Between asks at most.
    pub rest: Duration,
    /// Ahead of a paced view's telling.
    pub ahead: Duration,
}

impl Paces {
    /// The daemon's own.
    pub const OURS: Paces = Paces {
        looked: PACE,
        rest: REST,
        ahead: AHEAD,
    };

    /// When the owners are next asked, having last answered at `read`:
    /// `told_in` is how long from `now` until a view is next told
    /// (daemon-serve's `told_in`), none while none is held.
    fn due(&self, read: Instant, told_in: Option<Duration>, now: Instant) -> Instant {
        let (soonest, latest) = (read + self.looked, read + self.rest);
        let Some(told_in) = told_in else {
            return latest;
        };
        let ahead = now + told_in.saturating_sub(self.ahead);
        ahead.clamp(soonest, latest)
    }
}

/// How long the machine slept since a read `awake` ago by the clock that
/// stops in a sleep, where the wall's clock says it was `on_the_wall`
/// ago: none where the wall's was set back past the read, which says
/// nothing of a sleep.
fn slept(awake: Duration, on_the_wall: Option<Duration>) -> Duration {
    on_the_wall.unwrap_or_default().saturating_sub(awake)
}

/// Holds what `read` answers in `shared`, read again as the paces say,
/// for as long as the daemon runs. `wall` is the wall's clock, which
/// goes on through a sleep.
pub fn follow(
    shared: &Arc<Shared>,
    paces: &Paces,
    wall: impl Fn() -> SystemTime,
    mut read: impl FnMut() -> (Vec<Value>, Value),
) -> ! {
    // One stir kept is enough: each is only a reason to look again at
    // when the owners are due. Both are told with the records locked,
    // so they only pass it on.
    let (stir, stirred) = mpsc::sync_channel::<()>(1);
    let began_or_ended = stir.clone();
    shared.on_watches(Box::new(move || {
        let _ = began_or_ended.try_send(());
    }));
    shared.on_unpaced(Box::new(move || {
        let _ = stir.try_send(());
    }));
    loop {
        let (records, sources) = read();
        shared.change(records, sources);
        let (answered, on_the_wall) = (Instant::now(), wall());
        loop {
            // A paced view holding nothing back is owed the next ask's
            // answer from the last, so it's told a pace after that one
            // and what it's told is read just ahead.
            let viewed = |kind: &str, _: Option<&str>| VIEWED.contains(&kind);
            let told_in = shared.told_in(viewed, Some(answered));
            let now = Instant::now();
            // What's held is as old as the wall says where the machine
            // slept since, and is asked again now where that can't be
            // counted back.
            let on_the_wall = wall().duration_since(on_the_wall).ok();
            let slept = slept(now - answered, on_the_wall);
            let Some(read) = answered.checked_sub(slept) else {
                break;
            };
            let due = paces.due(read, told_in, now);
            if due <= now {
                break;
            }
            // Shared keeps both stirs for as long as it's held, which is
            // as long as this runs, so the wait ends stirred or due. It
            // ends each pace too, to see a sleep: the wait is counted on
            // the clock that stops in one.
            let wait = (due - now).min(paces.looked);
            if stirred.recv_timeout(wait) == Err(RecvTimeoutError::Disconnected) {
                std::thread::sleep(wait);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
    use std::thread;

    use daemon_client::{Client, until};
    use daemon_serve::asks::Domain;
    use daemon_serve::serve;
    use serde_json::json;

    use super::*;

    const SYSTEM: Domain = Domain {
        name: "system",
        kinds: &["summary", "part", "machine", "builder"],
        sole: &["summary"],
        named_only: &[],
    };

    const HOUR: Duration = Duration::from_secs(3600);

    fn ms(count: u64) -> Duration {
        Duration::from_millis(count)
    }

    /// A folder of the test's own, gone when it ends.
    struct Folder(PathBuf);

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// A daemon following stand-in owners at `paces`, a client of it,
    /// and how many times the owners were asked. Each answer's summary
    /// says which ask it was and when, in milliseconds since `began`,
    /// so each moves the record, as the daemon's own says when it was
    /// read. The client is handed back once the first answer is held, so
    /// no case takes the telling of it for one it brought on.
    fn followed(name: &str, paces: Paces) -> (Client, Arc<AtomicUsize>, Instant, Folder) {
        followed_on(name, paces, SystemTime::now)
    }

    /// The same, on a wall's clock of the case's own.
    fn followed_on(
        name: &str,
        paces: Paces,
        wall: impl Fn() -> SystemTime + Send + 'static,
    ) -> (Client, Arc<AtomicUsize>, Instant, Folder) {
        let folder =
            std::env::temp_dir().join(format!("system-pace-{name}-{}", std::process::id()));
        let socket = folder.join("system.sock");
        let shared = Shared::new(SYSTEM, Box::new(|_| None));
        let listener = serve::listen(&socket).expect("the socket is bound");
        serve::accept(Arc::clone(&shared), listener);
        let asked = Arc::new(AtomicUsize::new(0));
        let began = Instant::now();
        let counting = Arc::clone(&asked);
        thread::spawn(move || {
            follow(&shared, &paces, wall, || {
                let ask = counting.fetch_add(1, Ordering::SeqCst) + 1;
                let at = u64::try_from(began.elapsed().as_millis()).unwrap_or(u64::MAX);
                let summary = json!({"key": "summary", "kind": "summary", "ask": ask, "at": at});
                (vec![summary], json!({}))
            })
        });
        let mut client = Client::connect(&socket);
        let held = std::cell::RefCell::new(&mut client);
        until("the first answer was never held", || {
            let listed = json!({"id": "held", "ask": "list", "kind": "summary"});
            let listed = held.borrow_mut().ask(&listed);
            listed["records"]
                .as_array()
                .is_some_and(|held| !held.is_empty())
        });
        (client, asked, began, Folder(folder))
    }

    fn asks(asked: &AtomicUsize) -> usize {
        asked.load(Ordering::SeqCst)
    }

    /// A watch as the launcher asks its one, of the words and the
    /// machines, at `every` milliseconds or told at once.
    fn view(every: Option<u64>) -> Value {
        let mut view = json!({"id": "all", "ask": "watch", "kind": ["summary", "machine"]});
        if let Some(every) = every {
            view["every"] = json!(every);
        }
        view
    }

    /// That the owners are asked once more at most in the half second
    /// from now, one ask maybe under way already: `why` they'd be left be.
    fn left_be(asked: &AtomicUsize, why: &str) {
        let before = asks(asked);
        thread::sleep(ms(500));
        let more = asks(asked) - before;
        assert!(
            more <= 1,
            "the owners were asked {more} times in half a second {why}"
        );
    }

    /// Waits until the daemon has taken every line `client` sent: it
    /// answers a connection's lines in order.
    fn taken(client: &mut Client) {
        client.ask(&json!({"id": "taken", "ask": "hello"}));
    }

    #[test]
    fn with_no_watch_the_owners_are_asked_again_only_after_the_rest() {
        let paces = Paces {
            looked: ms(15_000),
            rest: ms(120_000),
            ahead: ms(2_000),
        };
        let read = Instant::now();
        let due = paces.due(read, None, read + ms(40_000));
        assert_eq!(due, read + ms(120_000));
    }

    #[test]
    fn a_view_told_at_once_has_the_owners_asked_each_pace_and_no_oftener() {
        let paces = Paces {
            looked: ms(15_000),
            rest: ms(120_000),
            ahead: ms(2_000),
        };
        let read = Instant::now();
        let at_once = Some(Duration::ZERO);
        let soon = paces.due(read, at_once, read + ms(3_000));
        let late = paces.due(read, at_once, read + ms(40_000));
        assert_eq!(
            (soon, late),
            (read + ms(15_000), read + ms(40_000)),
            "a pace after the last answer where that is yet to come, and now where what's \
             held is older, as a launcher opening after a rest finds it"
        );
    }

    #[test]
    fn a_paced_view_has_the_owners_asked_just_ahead_of_its_telling() {
        let paces = Paces {
            looked: ms(15_000),
            rest: ms(120_000),
            ahead: ms(2_000),
        };
        let read = Instant::now();
        let now = read + ms(1_000);
        let due = |told_in: u64| paces.due(read, Some(ms(told_in)), now);
        assert_eq!(
            (due(89_000), due(4_000), due(600_000)),
            (read + ms(88_000), read + ms(15_000), read + ms(120_000)),
            "ahead of a telling 90 s after the last answer; no sooner than a pace after \
             it for a view paced faster; and no later than the rest for one paced slower"
        );
    }

    #[test]
    fn a_sleep_is_how_far_the_walls_clock_ran_ahead_and_never_less_than_none() {
        let slept = [
            slept(ms(5_000), Some(ms(3_605_000))),
            slept(ms(5_000), Some(ms(3_000))),
            slept(ms(5_000), None),
        ];
        assert_eq!(
            slept,
            [ms(3_600_000), ms(0), ms(0)],
            "an hour's sleep; none where the wall's clock ran behind; and none where \
             it was set back past the read"
        );
    }

    // A laptop's lid shut for longer than the rest: the clock the paces
    // are counted on stood still, so by it the owners aren't due, and
    // what's held is from before the sleep.
    #[test]
    fn a_sleep_past_the_rest_has_the_owners_asked_as_the_machine_wakes() {
        let paces = Paces {
            looked: ms(20),
            rest: HOUR,
            ahead: ms(0),
        };
        let slept = Arc::new(AtomicU64::new(0));
        let ahead = Arc::clone(&slept);
        let wall = move || SystemTime::now() + Duration::from_secs(ahead.load(Ordering::SeqCst));
        let (_client, asked, _began, _folder) = followed_on("slept", paces, wall);
        left_be(&asked, "with nobody watching and no sleep");
        let before = asks(&asked);
        slept.store(2 * 3600, Ordering::SeqCst);
        until(
            "the owners were never asked after a sleep past the rest",
            || asks(&asked) > before,
        );
        left_be(&asked, "once asked after the sleep");
    }

    #[test]
    fn the_owners_are_left_be_while_every_view_is_paced() {
        let paces = Paces {
            looked: ms(20),
            rest: HOUR,
            ahead: ms(0),
        };
        let (mut client, asked, _began, _folder) = followed("paced", paces);
        client.ask(&view(Some(3_600_000)));
        left_be(&asked, "with only a paced view held");
    }

    // The node's watches, told at once and held always: they are the
    // words carried, which nobody reads off a screen, so they don't have
    // the owners asked, and hear at once what an ask for a view moves.
    #[test]
    fn a_watch_of_the_words_alone_leaves_the_owners_be_and_hears_each_ask() {
        let paces = Paces {
            looked: ms(20),
            rest: HOUR,
            ahead: ms(0),
        };
        let (mut node, asked, _began, folder) = followed("words", paces);
        node.ask(&json!({"id": 1, "ask": "watch", "kind": ["summary", "part"]}));
        left_be(&asked, "with only the words watched");
        let before = asks(&asked);
        let mut launcher = Client::connect(&folder.0.join("system.sock"));
        launcher.ask(&view(None));
        let told = node.changed("summary");
        assert!(
            told["ask"].as_u64().is_some_and(|ask| ask > before as u64),
            "the words were told {told}, read before the view began at ask {before}"
        );
    }

    #[test]
    fn a_view_told_at_once_has_the_owners_asked_while_it_is_held() {
        let paces = Paces {
            looked: ms(20),
            rest: HOUR,
            ahead: ms(0),
        };
        let (mut client, asked, _began, _folder) = followed("looked", paces);
        until("the owners were never asked first", || asks(&asked) >= 1);
        client.ask(&view(None));
        until("a view told at once never had the owners asked", || {
            asks(&asked) >= 4
        });
        client.ask(&json!({"id": "all", "ask": "unwatch"}));
        left_be(&asked, "after the view ended");
    }

    // The launcher's watch, paced while its card is down and told at once
    // as it comes up: an opening has the owners asked then, not at the
    // rest's end.
    #[test]
    fn a_view_dropping_its_pace_has_the_owners_asked_at_once() {
        let paces = Paces {
            looked: ms(20),
            rest: HOUR,
            ahead: ms(0),
        };
        let (mut client, asked, _began, _folder) = followed("opens", paces);
        client.ask(&view(Some(3_600_000)));
        // Past a pace, so what's held is older than an open launcher's is.
        thread::sleep(ms(100));
        let before = asks(&asked);
        client.send(&view(None));
        // What it held back is told first, where an ask was under way as
        // it was paced. With the rest an hour, only the opening has the
        // owners asked again, and the client's patience fails the case
        // where it doesn't.
        while client.changed("summary")["ask"]
            .as_u64()
            .is_none_or(|ask| ask <= before as u64)
        {}
        client.send(&view(Some(3_600_000)));
        taken(&mut client);
        left_be(&asked, "once the view was paced again");
    }

    // The shut launcher's watch, paced, beside a page's, which is told at
    // once while it's open: each ask the page has made leaves the paced
    // watch holding something back, and once the page has gone, what the
    // paced watch is told each pace is read just ahead of the telling,
    // not at the telling before.
    #[test]
    fn a_paced_view_is_told_what_was_read_just_ahead_of_its_telling() {
        let paces = Paces {
            looked: ms(300),
            rest: HOUR,
            ahead: ms(1_200),
        };
        let (mut shut, asked, began, folder) = followed("ahead", paces);
        shut.ask(&view(Some(2_500)));
        let mut page = Client::connect(&folder.0.join("system.sock"));
        page.ask(&json!({"id": 1, "ask": "watch", "kind": "machine"}));
        let opened = asks(&asked);
        until("an open page never had the owners asked", || {
            asks(&asked) > opened
        });
        page.ask(&json!({"id": 1, "ask": "unwatch"}));
        for telling in ["first", "second"] {
            let told = shut.changed("summary");
            let heard = u64::try_from(began.elapsed().as_millis()).unwrap_or(u64::MAX);
            let read = told["at"].as_u64().unwrap_or(0);
            // Asked ahead, it's read 1,200 ms before the telling; asked
            // at the telling, what's told is what the page had read, some
            // 2,200 ms before. A busy host has 1,200 ms to be late asking
            // and 700 ms to be late telling.
            assert!(
                heard.saturating_sub(read) < 1_900,
                "the {telling} telling after the page went said what was read {} ms \
                 before it, at a pace of 2,500",
                heard.saturating_sub(read)
            );
        }
    }
}

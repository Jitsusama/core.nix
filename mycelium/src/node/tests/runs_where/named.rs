//! The tests of what a run that names its machine is told where no
//! machine takes it: that machine's own reasons and no other
//! machine's, as is one that may wait for its machine while it is
//! out of reach, ending with the flags that ask again where what
//! refuses is a taint the run could say it tolerates; and, where no
//! machine is the one named, that the realm knows none of that name,
//! with the call that lists those it knows. A start that names its
//! machine asks no provider what it offers, and ends with its
//! flags whichever road refuses it: a reopening, one relayed to
//! its machine or falling back on it, and one weighed ahead. A
//! refusal no flag asks past ends saying so and what is taken
//! meanwhile, as one that may wait does on each road, though not
//! after a start is told to say it may cost; a condition the work
//! would fail under, and a machine being emptied, end on what is
//! taken meanwhile alone; a
//! taint whose key isn't one plain word, and what a machine says a
//! session there would lack, end on who mends it; and a
//! taint a machine declares under a key that opens as a lack's
//! does is told as any taint is. A run that names two machines, which
//! no machine is, is told every machine's reasons.

use super::super::begun_later::{asks_a_provider, declares};
use super::super::carry_failed::{arrival_answered, carried_on};
use super::*;
use crate::declared::{Effect, Taint};

/// Why a machine that refuses work by the key `stepping` says it
/// does.
const STEPPING: &str = "not yet keyed and at main";

/// A node on tern, asked by the person, its runs kept in `home`,
/// that knows each of `others` as its room says it now.
fn tern_knowing(home: &Path, others: &[facts::Machine]) -> Shared<Memory> {
    let tern = tern_asked_by_the_person(home);
    for one in others {
        tern.store.put_machine(one).expect("its word is kept");
    }
    tern
}

/// `machine`, declaring that it takes no work that doesn't tolerate
/// `key`, since `why`.
fn refusing(mut machine: facts::Machine, key: &str, why: &str) -> facts::Machine {
    let declared = machine.declared.as_mut().expect("it declares what it is");
    declared.taints.push(Taint {
        key: key.to_owned(),
        effect: Effect::Never,
        why: why.to_owned(),
    });
    machine
}

// A run that named one machine, of a realm of 76, was refused in one
// line of 15,255 bytes and 76 clauses, 75 of them saying that a
// machine nobody asked about isn't the one named, and the named
// machine's own reason one clause among them.
#[tokio::test]
async fn a_run_that_names_its_machine_is_told_that_machines_reasons_and_no_others() {
    let home = tempfile::tempdir().expect("a temporary folder");
    let others = ["osprey", "wren", "heron"].map(saying_two_of_eight);
    let tern = tern_knowing(home.path(), &others);
    let mut run = run_of("osprey", "true");
    run.work.needs.push(cores_free(9));
    assert_eq!(
        refused_by(&tern, run).await,
        format!("nowhere: osprey lacks 9 cores free{NO_FLAG}"),
        "a run naming osprey is told something other than why osprey doesn't take it and \
         what is taken meanwhile: tern, wren and heron it never asked about"
    );
}

// A run that may wait for its machine while it is out of reach is
// refused in other words, which say that machine's reason alone
// as well, and end as any refusal no flag asks past does: waiting
// is asked already, and waits for nothing.
#[tokio::test]
async fn a_run_that_may_wait_for_its_machine_away_is_told_of_that_machine_alone() {
    let home = tempfile::tempdir().expect("a temporary folder");
    let mut osprey = saying_two_of_eight("osprey");
    osprey.state = Readiness::Unreachable;
    let tern = tern_knowing(home.path(), &[osprey, saying_two_of_eight("wren")]);
    let mut run = run_of("osprey", "true");
    run.work.may_wait = true;
    assert_eq!(
        refused_by(&tern, run).await,
        format!(
            "nowhere now, though a machine out of reach would do: osprey is out of reach{NO_FLAG}"
        ),
        "a run that may wait for osprey is told something other than that osprey is away \
         and what is taken meanwhile: tern and wren it never asked about"
    );
}

// A start weighed ahead is refused by a return of its own where
// only a machine out of reach would take it, which ended on
// nothing.
#[tokio::test]
async fn a_start_weighed_ahead_that_may_wait_for_its_machine_away_ends_as_a_run_does() {
    let home = tempfile::tempdir().expect("a temporary folder");
    let mut osprey = saying_two_of_eight("osprey");
    osprey.state = Readiness::Unreachable;
    let tern = tern_knowing(home.path(), &[osprey, saying_two_of_eight("wren")]);
    let mut waits = work(vec![Need::Machine("osprey".to_owned())]);
    waits.may_wait = true;
    let ahead = Taking::of(vec![Start {
        work: waits,
        ..start_of_skiff()
    }]);
    assert_eq!(
        tern.would_take(&ahead).await.err(),
        Some(format!(
            "nowhere now, though a machine out of reach would do: osprey is out of reach{NO_FLAG}"
        )),
        "a start weighed ahead that may wait for osprey ends on something other than that \
         no flag asks past its being away, and what is taken meanwhile"
    );
}

// A start itself, placed where only a machine out of reach would
// take it, went on to ask every provider what it offers, and ended
// on their words.
#[tokio::test]
async fn a_start_that_may_wait_for_its_machine_away_ends_as_a_run_does() {
    let home = tempfile::tempdir().expect("a temporary folder");
    let mut osprey = saying_two_of_eight("osprey");
    osprey.state = Readiness::Unreachable;
    let tern = tern_knowing(home.path(), &[osprey, saying_two_of_eight("wren")]);
    let mut waits = work(vec![Need::Machine("osprey".to_owned())]);
    waits.may_wait = true;
    let start = Start {
        work: waits,
        ..start_of_skiff()
    };
    let at = jiff::Timestamp::now().as_millisecond();
    let asked = tern.placed((start, at), None, Screen::Ground, false);
    assert_eq!(
        asked.await.err(),
        Some(format!(
            "nowhere now, though a machine out of reach would do: osprey is out of reach{NO_FLAG}"
        )),
        "a start that may wait for osprey ends on something other than that no flag asks \
         past its being away, and what is taken meanwhile"
    );
}

// What changes the answer of a machine that refuses by a taint is
// the run saying it tolerates that taint, so its refusal ends with
// the flag that says so, in the flag's own letters.
#[tokio::test]
async fn a_run_its_machine_refuses_by_a_taint_is_told_the_flag_that_asks_again() {
    let home = tempfile::tempdir().expect("a temporary folder");
    let osprey = refusing(saying_two_of_eight("osprey"), "stepping", STEPPING);
    let tern = tern_knowing(home.path(), &[osprey, saying_two_of_eight("wren")]);
    assert_eq!(
        refused_by(&tern, run_of("osprey", "true")).await,
        "nowhere: osprey takes only work that tolerates stepping, since not yet keyed and at \
         main: ask again with --tolerate stepping",
        "a run osprey refuses by its taint is told the taint's key, why, and the flag that \
         asks again past it"
    );
}

// Two taints end with two flags, and the ending is a promise that
// the run asked again as it says is taken: so the flags are read
// back out of the refusal, the run is asked again tolerating each
// key they name, and it runs to its end.
#[tokio::test]
async fn a_run_asked_again_with_the_flags_its_refusal_ends_with_is_taken() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = a_machine_sharing(dir.path());
    declares(&skiff, |said| {
        for (key, why) in [("stepping", STEPPING), ("on-loan", "lent for a day")] {
            said.taints.push(Taint {
                key: key.to_owned(),
                effect: Effect::Never,
                why: why.to_owned(),
            });
        }
    });
    let why = refused(&skiff, run_of("skiff", "true")).await;
    assert_eq!(
        why,
        "nowhere: skiff takes only work that tolerates stepping, since not yet keyed and at \
         main, and on-loan, since lent for a day: ask again with --tolerate stepping --tolerate \
         on-loan",
        "a run skiff refuses by two taints is told each key with its why, and both flags"
    );
    let (_, flags) = (why.rsplit_once(": ask again with ")).expect("it ends with its flags");
    let mut again = run_of("skiff", "true");
    let mut words = flags.split(' ');
    while let Some(flag) = words.next() {
        assert_eq!(
            flag, "--tolerate",
            "each word it ends with is the flag or the key that follows one: {why}"
        );
        let key = words.next().expect("a key follows its flag");
        again.work.tolerates.push(key.to_owned());
    }
    let (_, said) = (skiff.run(again).await).expect("asked again as its refusal ends, it is taken");
    let (_, ended) = heard(said).await;
    assert_eq!(ended, Ran::Exited(0), "and it runs to its end");
}

// Tolerating its taint would not have osprey take a run it lacks
// the cores for, so that run is told no flag: asked again with it,
// it would be refused again.
#[tokio::test]
async fn a_run_its_machine_refuses_for_more_than_a_taint_is_told_no_flag() {
    let home = tempfile::tempdir().expect("a temporary folder");
    let osprey = refusing(saying_two_of_eight("osprey"), "stepping", STEPPING);
    let tern = tern_knowing(home.path(), &[osprey]);
    let mut run = run_of("osprey", "true");
    run.work.needs.push(cores_free(9));
    assert_eq!(
        refused_by(&tern, run).await,
        format!(
            "nowhere: osprey lacks 9 cores free, and takes only work that tolerates stepping, \
             since not yet keyed and at main{NO_FLAG}"
        ),
        "a run osprey lacks the cores for is told something other than that, then its taint \
         in the words a taint alone is told in, and that no flag asks past the two"
    );
}

// Each machine's reason was that it isn't the one named, which
// told a run that mistyped its machine nothing of what to do.
#[tokio::test]
async fn a_run_that_names_no_machine_of_the_realm_is_told_the_call_that_lists_them() {
    let home = tempfile::tempdir().expect("a temporary folder");
    let tern = tern_knowing(home.path(), &[saying_two_of_eight("osprey")]);
    assert_eq!(
        refused_by(&tern, run_of("kestrel", "true")).await,
        "nowhere: the realm knows no machine \"kestrel\"; `mycelium machines` lists each one it \
         knows",
        "a run naming a machine the realm knows none of is told so, and the call that lists \
         those it knows"
    );
}

// No offer is of a machine by its name, one not yet made having
// none, so a start that names its machine was never made one: it
// ran every provider's program for its offers all the same, and
// was told the providers' words between its machine's reasons and
// the call it ends with.
#[tokio::test]
async fn a_start_that_names_its_machine_asks_no_provider_for_an_offer() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, _session, _began) = carried_on(dir.path(), "K3STR1");
    let run = asks_a_provider(&mut skiff, dir.path());
    let why = (arrival_answered(&skiff).await).expect_err("skiff knows no tern to start it on");
    assert_eq!(
        why,
        "nowhere: the realm knows no machine \"tern\"; `mycelium machines` lists each one it \
         knows",
        "a start at a machine the realm knows none of is told something other than that and \
         the call that lists those it knows"
    );
    assert!(
        !run.exists(),
        "a provider's program was run for a start no offer of its would take: {why}"
    );
}

// A start that never said it may cost, naming a machine kept
// stopped that costs, is told to say it may cost, which is a flag:
// nothing after it says that no flag asks past its machine's
// reasons.
#[tokio::test]
async fn a_start_told_to_say_it_may_cost_is_told_after_of_no_flag_that_asks_past() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _dials) = skiff_with_osprey_stopped(dir.path(), "exit 0");
    let at = jiff::Timestamp::now().as_millisecond();
    let refused = skiff
        .placed((start_of_osprey(false), at), None, Screen::Ground, false)
        .await
        .expect_err("a start that never said it may cost starts no machine that costs");
    assert_eq!(
        refused,
        "nowhere: osprey is stopped, since 2026-12-02T02:53:20Z; and osprey, which is stopped, \
         would take it once started, but costs 0.12 USD an hour, so say it may cost",
        "a start told to say it may cost ends on that, and on nothing that says no flag would do"
    );
}

/// Skiff, an agents' machine that takes no work that doesn't tolerate
/// `stepping`, its declaration kept under `dir`.
fn skiff_refusing_by_stepping(dir: &Path) -> Shared<Memory> {
    let skiff = a_machine_sharing(dir);
    declares(&skiff, |said| {
        said.taints.push(Taint {
            key: "stepping".to_owned(),
            effect: Effect::Never,
            why: STEPPING.to_owned(),
        });
    });
    skiff
}

// A reopening starts on its own machine or nowhere, so it is
// refused before any provider is asked what it offers, by a return
// of its own: that one ends with the flags as the other does.
#[tokio::test]
async fn a_reopening_its_machine_refuses_by_a_taint_is_told_the_flag_too() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_refusing_by_stepping(dir.path());
    let reopening = Start {
        command: ["pi", "--session", "s-closed"].map(str::to_owned).to_vec(),
        ..start_of_skiff()
    };
    let at = jiff::Timestamp::now().as_millisecond();
    let asked = skiff.placed((reopening, at), None, Screen::Ground, true);
    assert_eq!(
        asked.await.err().as_deref(),
        Some(
            "nowhere: skiff takes only work that tolerates stepping, since not yet keyed and \
             at main: ask again with --tolerate stepping"
        ),
        "a reopening skiff refuses by its taint is told the taint's key, why, and the flag \
         that asks again past it"
    );
}

// A start another machine's node relays to the machine it names,
// which then doesn't take it, is refused in that machine's own
// words: they say its reasons and end with the flag the same way.
#[tokio::test]
async fn a_start_relayed_to_its_machine_which_doesnt_take_it_is_told_the_flag_too() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_refusing_by_stepping(dir.path());
    let relayed = skiff.here(start_of_skiff(), None, false, None);
    assert_eq!(
        relayed.await.err().as_deref(),
        Some(
            "skiff doesn't take it now: skiff takes only work that tolerates stepping, since \
             not yet keyed and at main: ask again with --tolerate stepping"
        ),
        "a start relayed to skiff, which refuses it by its taint, is told the taint's key, \
         why, and the flag that asks again past it"
    );
}

// A start that began nowhere else falls back on the machine it
// names, by a road of its own that says the same words.
#[tokio::test]
async fn a_start_falling_back_on_its_machine_which_doesnt_take_it_is_told_the_flag_too() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_refusing_by_stepping(dir.path());
    let at = jiff::Timestamp::now().as_millisecond();
    let admits = skiff.admits().await;
    let fallen = skiff.placed_here((start_of_skiff(), at), None, Screen::Ground, &admits);
    assert_eq!(
        fallen.await.err().as_deref(),
        Some(
            "skiff doesn't take it now: skiff takes only work that tolerates stepping, since \
             not yet keyed and at main: ask again with --tolerate stepping"
        ),
        "a start falling back on skiff, which refuses it by its taint, is told the taint's \
         key, why, and the flag that asks again past it"
    );
}

/// What tern, knowing `osprey` and wren, answers a start that names
/// osprey and is weighed ahead of being asked.
async fn osprey_weighed_ahead(osprey: facts::Machine) -> Option<String> {
    let home = tempfile::tempdir().expect("a temporary folder");
    let tern = tern_knowing(home.path(), &[osprey, saying_two_of_eight("wren")]);
    let ahead = Taking::of(vec![Start {
        work: work(vec![Need::Machine("osprey".to_owned())]),
        ..start_of_skiff()
    }]);
    tern.would_take(&ahead).await.err()
}

// A carry weighs its arrival ahead of asking it, and is told then
// what the start itself would be.
#[tokio::test]
async fn a_start_weighed_ahead_its_machine_refuses_by_a_taint_is_told_the_flag_too() {
    let osprey = refusing(saying_two_of_eight("osprey"), "stepping", STEPPING);
    assert_eq!(
        osprey_weighed_ahead(osprey).await.as_deref(),
        Some(
            "nowhere: osprey takes only work that tolerates stepping, since not yet keyed and \
             at main: ask again with --tolerate stepping"
        ),
        "a start weighed ahead that osprey refuses by its taint is told the taint's key, \
         why, and the flag that asks again past it"
    );
}

// A judge lays each of these keys on a machine whatever the work
// tolerates, so a flag that tolerates one would change nothing and
// none is told. No ask that names its machine meets one today, each
// being told plainly before or laid on no machine that was named:
// each is declared here as a taint of its key, which is read alike.
#[tokio::test]
async fn a_refusal_no_toleration_lifts_ends_saying_no_flag_asks_past_it() {
    for key in [
        placement::WORKER,
        placement::LOOSER_GROUND,
        placement::RUNS_NOTHING,
        placement::LIFTS_FENCE,
        placement::LACKS_FOLDER,
    ] {
        let osprey = refusing(saying_two_of_eight("osprey"), key, "its judge laid it");
        assert_eq!(
            osprey_weighed_ahead(osprey).await,
            Some(format!(
                "nowhere: osprey refuses: its judge laid it{NO_FLAG}"
            )),
            "a refusal keyed {key}, which no toleration lifts, is told a flag that would \
             leave it refused, or other machines' reasons, or ends on something other than \
             that no flag asks past it"
        );
    }
}

// A toleration lifts a battery too low, and a session told the flag
// follows it: it would land on a machine about to be let sleep.
#[tokio::test]
async fn a_battery_too_low_ends_on_what_is_taken_meanwhile_and_no_flag() {
    let mut low = saying_two_of_eight("osprey");
    low.power = Some(facts::Power {
        on_battery: true,
        charge: Some(awake::LOW_CHARGE - 1),
    });
    assert_eq!(
        osprey_weighed_ahead(low).await,
        Some(format!(
            "nowhere: osprey refuses: its battery is below {}%, so it is let sleep; work that \
             names no machine goes wherever one takes it",
            awake::LOW_CHARGE
        )),
        "a start osprey refuses for its battery is told a flag that would land it on a \
         machine about to sleep, or other machines' reasons, or ends on something other \
         than what is taken meanwhile"
    );
}

// A toleration lifts a disk critically full, for work that frees it,
// which its own why says: a session told the flag follows it, and
// would land where no write is taken.
#[tokio::test]
async fn a_disk_critically_full_ends_on_what_is_taken_meanwhile_and_no_flag() {
    let mut full = saying_two_of_eight("osprey");
    full.disk_band = Some(crate::disk::Band::CriticallyFull);
    assert_eq!(
        osprey_weighed_ahead(full).await.as_deref(),
        Some(
            "nowhere: osprey refuses: its disk guard says its disk is critically full, so \
             what it starts would fail to write (work that frees it may tolerate disk-full); \
             work that names no machine goes wherever one takes it"
        ),
        "a start osprey refuses for its disk is told a flag that would land it where no \
         write is taken, or other machines' reasons, or ends on something other than what \
         is taken meanwhile"
    );
}

// A toleration lifts the taint of a machine being emptied, and a
// session told the flag follows it: it would begin on the machine
// its realm is moving every session off.
#[tokio::test]
async fn a_machine_being_emptied_ends_on_what_is_taken_meanwhile_and_no_flag() {
    let emptied = refusing(
        saying_two_of_eight("osprey"),
        placement::CORDONED,
        "it is being emptied",
    );
    assert_eq!(
        osprey_weighed_ahead(emptied).await.as_deref(),
        Some(
            "nowhere: osprey refuses: it is being emptied; work that names no machine goes \
             wherever one takes it"
        ),
        "a start osprey refuses while it is emptied is told a flag that would begin it \
         there, or other machines' reasons, or ends on something other than what is taken \
         meanwhile"
    );
}

// Nothing holds the key a machine's own node says to a shape. Said
// after the flag, one with a space in it would read as more words
// of the call, and one opening with a hyphen as another flag. Such
// a key is a fault of what the machine's node says, so its refusal
// ends on whose it is to mend, what is taken meanwhile and who is
// told.
#[tokio::test]
async fn a_key_that_isnt_one_plain_word_ends_on_who_mends_it_and_no_flag() {
    for key in ["stepping --in /srv", "-stepping"] {
        let osprey = refusing(saying_two_of_eight("osprey"), key, STEPPING);
        assert_eq!(
            osprey_weighed_ahead(osprey).await,
            Some(format!(
                "nowhere: osprey refuses: not yet keyed and at main; the key it refuses by \
                 isn't one plain word, which is for whoever keeps osprey to mend, and work \
                 that names no machine goes wherever one takes it: {}",
                crate::acts::TELLS
            )),
            "a taint keyed {key:?} is told a flag, whose key would read as more of the \
             call than a key, or ends on something other than who mends the key"
        );
    }
}

/// Why a machine whose own record says a session there would lack
/// a feed says it refuses a start.
const LACKS_FEED: &str = "its own record says a session there would lack feed (key lacks-feed); no \
                          run is kept off";

/// Osprey, its own record saying a session there would lack a feed.
fn osprey_lacking_a_feed() -> facts::Machine {
    let mut osprey = saying_two_of_eight("osprey");
    osprey.room.as_mut().expect("a room").lacks = Some(vec!["feed".to_owned()]);
    osprey
}

// A start that tolerates what a session on a machine would lack
// lands one there that fails in its first minute, so the flag is
// told to nobody: the lack is said as it was, its key in its why,
// and the refusal ends on whose it is to mend, the start that is
// taken meanwhile and who is told.
#[tokio::test]
async fn a_start_its_machines_room_lacks_a_thing_for_is_told_who_mends_it_and_no_flag() {
    assert_eq!(
        osprey_weighed_ahead(osprey_lacking_a_feed()).await,
        Some(format!(
            "nowhere: osprey refuses: {LACKS_FEED}; what a session there would lack is for \
             whoever keeps osprey to mend, and a start that names no machine goes wherever \
             one takes it: {}",
            crate::acts::TELLS
        )),
        "a start that would lack a feed on osprey is told the lack as it was, no flag that \
         would land it there to fail, and what mends it"
    );
}

// Beside a taint the start could tolerate, the lack is one of the
// other reasons: the taint follows it with no flag, and the refusal
// ends as a lack's does.
#[tokio::test]
async fn a_lack_beside_a_taint_is_told_no_flag_and_ends_as_a_lack_does() {
    let osprey = refusing(osprey_lacking_a_feed(), "stepping", STEPPING);
    assert_eq!(
        osprey_weighed_ahead(osprey).await,
        Some(format!(
            "nowhere: osprey refuses: {LACKS_FEED}, and takes only work that tolerates \
             stepping, since not yet keyed and at main; what a session there would lack is \
             for whoever keeps osprey to mend, and a start that names no machine goes \
             wherever one takes it: {}",
            crate::acts::TELLS
        )),
        "a start osprey refuses by a taint and by what a session there would lack is told \
         the lack, the taint after it with no flag, and what mends the lack"
    );
}

// What a session started on a machine would lack is taken away
// before a run is judged, so a run meets a key that opens as a
// lack's does only where a machine declares a taint under it, or
// is given one. That one is no lack: its run was told of a lack
// nothing said, that the machine's keeper mends it, and of a
// start.
#[tokio::test]
async fn a_taint_declared_under_a_lacks_key_is_told_a_run_as_any_taint_is() {
    let home = tempfile::tempdir().expect("a temporary folder");
    let osprey = refusing(
        saying_two_of_eight("osprey"),
        "lacks-feed",
        "it is kept for feeds",
    );
    let tern = tern_knowing(home.path(), &[osprey]);
    assert_eq!(
        refused_by(&tern, run_of("osprey", "true")).await,
        "nowhere: osprey takes only work that tolerates lacks-feed, since it is kept for \
         feeds: ask again with --tolerate lacks-feed",
        "a run osprey refuses by a taint it declares under a lack's key is told something \
         other than the taint's key, why, and the flag that asks again past it"
    );
}

// A run that names two machines asks for one that is both, which no
// machine is: no one machine's reasons are its answer, so it is told
// every machine's, as a run that names none is.
#[tokio::test]
async fn a_run_that_names_two_machines_is_told_every_machines_reasons() {
    let home = tempfile::tempdir().expect("a temporary folder");
    let others = ["osprey", "wren"].map(saying_two_of_eight);
    let tern = tern_knowing(home.path(), &others);
    let mut run = run_of("osprey", "true");
    run.work.needs.push(Need::Machine("wren".to_owned()));
    assert_eq!(
        refused_by(&tern, run).await,
        "nowhere: tern isn't osprey, isn't wren; osprey isn't wren; wren isn't osprey",
        "a run naming osprey and wren is told why each machine of the realm isn't both"
    );
}

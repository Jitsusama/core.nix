//! What a train still owes a rider its ask gave no answer for, or
//! whose fall left no trace, and what it reads of a list of asks owed
//! that it never wrote.

use serde_json::json;

use super::asks::{another_runs, merged_by, owed_file, owed_kept, second_aboard};
use super::*;
use crate::earlier::critical::held_as;
use crate::earlier::critical::tests::{keep, rounds_of, state as rounds_in};
use crate::train::owed::{asks_by, held_aboard};
use crate::train::{Merging, falls_again, fell_folder};

/// Have the train under `state` yield, for `turn`, to a run another
/// train says on `remote`, which then ends: whether it yielded.
fn yielded_once(
    (remote, state): (&Path, &Path),
    git: Git,
    turn: &Turn,
    unsaid: &mut Unsaid,
) -> bool {
    let other = another_runs(remote);
    let yielded = cut_for_a_run(state, git, turn, unsaid, &mut Splitting::default());
    git_in(remote, &["update-ref", "-d", &other]).unwrap();
    matches!(yielded, Ok(None))
}

/// A folder of rounds made as `name`, where a round was asked of pull
/// request 2 and what it found reads as `findings`: the folder, and
/// the one under it that the train reads.
fn rounds_with(name: &str, findings: &str) -> (PathBuf, PathBuf) {
    let kept = rounds_in(name);
    let round = json!([{"id": "council-1", "witness": "0".repeat(40)}]);
    keep(&kept, "runs", "pr-2", &rounds_of("2", &round));
    fs::write(kept.join("findings").join("pr-2.json"), findings).unwrap();
    let rounds = kept.join("runs");
    (kept, rounds)
}

/// A turn that knows and takes `heads`, the last of them as pull
/// request 2.
fn turn_with_the_second(heads: &[&str]) -> Turn {
    let mut turn = turn_of(heads);
    for riders in [&mut turn.known, &mut turn.takes] {
        riders.last_mut().unwrap().number = 2;
    }
    turn
}

// A round files what it finds while the change it reads rides, into
// the file the train's ask opens. Read as it was written, that file
// is no list, which holds a head: at `ready` the asker asks again
// once it reads, and aboard it was a fall, whose record bars the head
// from the train for good. So a rider whose rounds can't be read
// stays aboard, out of the cut and still owed its ask, and is asked
// at the next.
#[test]
fn a_rider_whose_rounds_cant_be_read_stays_aboard_owed_its_ask_until_they_read() {
    let (remote, state, [first, unknown]) = cloned_with_riders("elsewhere-owing-unread");
    let second = second_aboard(&remote, &state);
    let (kept, rounds) = rounds_with("owing-unread", "{\"findings\": [");
    let again = |rider: &Merging| held_aboard("owner/name", &rounds, rider);
    let asked = RefCell::new(Vec::new());
    let git = asking(&state, &asked, |_| false);
    let (now, pause) = (|| NOW, |_: Duration| ());
    let mut unsaid = Unsaid::by(&now, &pause, &again);
    let turn = turn_with_the_second(&[&first, &second]);
    assert!(
        yielded_once((&remote, &state), &git, &turn, &mut unsaid),
        "the case's train didn't yield"
    );
    let cut = cut_for_a_run(&state, &git, &turn, &mut unsaid, &mut Splitting::default());
    let mut waiting = [&second, &unknown];
    waiting.sort();
    assert!(
        merged_by(&cut).iter().eq([&first])
            && rider_at(&state, &second).is_some()
            && fell(&state, &second).is_none()
            && owed_kept(&state).iter().eq(waiting),
        "a rider whose rounds couldn't be read was cut, fell or is owed its ask no \
         longer: cut {cut:?}, fell as {:?}, owed {:?}",
        fell(&state, &second),
        owed_kept(&state)
    );
    // The round has filed what it found, and nothing of it is critical.
    keep(
        &kept,
        "findings",
        "pr-2",
        &json!({"findings": [], "issued": 0}),
    );
    let cut = cut_for_a_run(&state, &git, &turn, &mut unsaid, &mut Splitting::default());
    assert!(
        merged_by(&cut).contains(&second)
            && fell(&state, &second).is_none()
            && owed_kept(&state).iter().eq([&unknown]),
        "a rider whose rounds read at last wasn't asked and cut: cut {cut:?}, fell as \
         {:?}, owed {:?}",
        fell(&state, &second),
        owed_kept(&state)
    );
    for folder in [&remote, &state, &kept] {
        fs::remove_dir_all(folder).unwrap();
    }
}

// A file that never reads would keep its rider aboard for good, told
// at boarding to push nothing. So it waits as long as a rider waits
// for GitHub's answer and then falls, told what couldn't be read,
// and a train left with nothing to cut meanwhile pauses before it
// asks again, rather than ask the remote over and over.
#[test]
fn a_rider_whose_rounds_never_read_falls_once_that_has_lasted() {
    let (remote, state, [first, unknown]) = cloned_with_riders("elsewhere-owing-blind");
    let second = second_aboard(&remote, &state);
    let (kept, rounds) = rounds_with("owing-blind", "not a list");
    let again = |rider: &Merging| held_aboard("owner/name", &rounds, rider);
    let (clock, pauses) = (Cell::new(NOW), Cell::new(0));
    let (now, pause) = (|| clock.get(), |_: Duration| pauses.set(pauses.get() + 1));
    let asked = RefCell::new(Vec::new());
    let git = asking(&state, &asked, |_| false);
    let mut unsaid = Unsaid::by(&now, &pause, &again);
    // GitHub answers for the second alone.
    let turn = turn_with_the_second(&[&second]);
    let yielded = yielded_once((&remote, &state), &git, &turn, &mut unsaid);
    for (after, paused) in [(0, 2), (UNTAKEN_FOR - 1, 3)] {
        clock.set(NOW + after);
        let cut = cut_for_a_run(&state, &git, &turn, &mut unsaid, &mut Splitting::default());
        assert!(
            yielded
                && matches!(cut, Ok(None))
                && rider_at(&state, &second).is_some()
                && fell(&state, &second).is_none()
                && pauses.get() == paused,
            "{after} s on, a rider whose rounds can't be read was cut or fell, or its \
             train paused {} times in all before asking again: {cut:?}, fell as {:?}",
            pauses.get(),
            fell(&state, &second)
        );
    }
    clock.set(NOW + UNTAKEN_FOR);
    let cut = cut_for_a_run(&state, &git, &turn, &mut unsaid, &mut Splitting::default());
    let why = fell(&state, &second).unwrap_or_default();
    assert!(
        matches!(cut, Ok(None))
            && why.contains("couldn't be read for 30 minutes")
            && why.contains("isn't a list of findings"),
        "a rider whose rounds never read didn't fall for it once that had lasted: \
         {cut:?}, {why:?}"
    );
    assert_eq!(
        pauses.get(),
        3,
        "a train whose rider fell, so none waits on its rounds, paused as for one"
    );
    let mut waiting = [&first, &unknown];
    waiting.sort();
    assert!(
        owed_kept(&state).iter().eq(waiting),
        "a rider that fell is still owed an ask, or one its turn never knew isn't: {:?}",
        owed_kept(&state)
    );
    for folder in [&remote, &state, &kept] {
        fs::remove_dir_all(folder).unwrap();
    }
}

// A head was let go as its rider was asked, before the fall of one
// held was known to be kept. A fall that leaves no trace leaves its
// rider aboard, remembered only by the ride, so a train started
// again found it aboard, owed nothing, and cut it with the finding
// standing. A rider held is let go once it is off the train.
#[test]
fn a_rider_held_whose_fall_leaves_no_trace_stays_owed_its_ask() {
    let (remote, state, [head, unknown]) = cloned_with_riders("elsewhere-owing-untraced");
    let asks = Cell::new(0);
    let again = |_: &Merging| {
        asks.set(asks.get() + 1);
        Ok(Some("a finding stands".to_owned()))
    };
    let (now, pause) = (|| NOW, |_: Duration| ());
    let asked = RefCell::new(Vec::new());
    let git = asking(&state, &asked, |_| false);
    let turn = turn_of(&[&head]);
    let mut unsaid = Unsaid::by(&now, &pause, &again);
    let yielded = yielded_once((&remote, &state), &git, &turn, &mut unsaid);
    // The disk takes neither the fall's reason nor its line.
    let line = folder(&state).join("landed.jsonl");
    fs::write(fell_folder(&state), "").unwrap();
    fs::create_dir_all(&line).unwrap();
    let cut = cut_for_a_run(&state, &git, &turn, &mut unsaid, &mut Splitting::default());
    let mut waiting = [&head, &unknown];
    waiting.sort();
    assert!(
        yielded
            && merged_by(&cut).is_empty()
            && rider_at(&state, &head).is_some()
            && owed_kept(&state).iter().eq(waiting),
        "a rider held whose fall left no trace was cut, left, or is owed its ask no \
         longer: {cut:?}, owed {:?}",
        owed_kept(&state)
    );
    // The disk takes both again, and the train is started again.
    fs::remove_file(fell_folder(&state)).unwrap();
    fs::remove_dir_all(&line).unwrap();
    let mut started_again = Unsaid::by(&now, &pause, &again);
    let cut = cut_for_a_run(
        &state,
        &git,
        &turn,
        &mut started_again,
        &mut Splitting::default(),
    );
    assert!(
        asks.get() == 2
            && merged_by(&cut).is_empty()
            && fell(&state, &head).is_some_and(|why| why.contains("a finding stands"))
            && owed_kept(&state).iter().eq([&unknown]),
        "a train started again didn't ask of the rider a finding held, or cut it: asked \
         {} times, {cut:?}, fell as {:?}, owed {:?}",
        asks.get(),
        fell(&state, &head),
        owed_kept(&state)
    );
    assert!(
        !falls_again(&state),
        "the fall kept at last still holds the train"
    );
    for folder in [&remote, &state] {
        fs::remove_dir_all(folder).unwrap();
    }
}

// The train writes each head it owes an ask whole on a line of its
// own, and takes the list away rather than leave it empty. One that
// is there and empty, or holds a line that is no head, or ends in no
// new line, isn't the train's writing: a rename that outlived a
// crash without its words, say. It read as nobody owed, or as fewer,
// where a list that can't be read owes each rider aboard.
#[test]
fn a_list_of_asks_owed_the_train_never_wrote_owes_each_rider_aboard_an_ask() {
    let no_head = format!("{}\n", "z".repeat(40));
    let rows = ["", "0123456789abcdef0123\n", "HEAD", &no_head];
    for (row, damaged) in rows.iter().enumerate() {
        let name = format!("elsewhere-owing-damaged-{row}");
        let (remote, state, [head, unknown]) = cloned_with_riders(&name);
        fs::write(owed_file(&state), damaged.replace("HEAD", &head)).unwrap();
        let asks = RefCell::new(Vec::new());
        let again = |rider: &Merging| {
            asks.borrow_mut().push(rider.head.clone());
            Ok(None)
        };
        let asked = RefCell::new(Vec::new());
        let git = asking(&state, &asked, |_| false);
        let (now, pause) = (|| NOW, |_: Duration| ());
        let mut started_again = Unsaid::by(&now, &pause, &again);
        let (turn, mut splitting) = (turn_of(&[&head]), Splitting::default());
        let cut = cut_for_a_run(&state, &git, &turn, &mut started_again, &mut splitting);
        assert!(
            merged_by(&cut).iter().eq([&head])
                && asks.borrow().iter().eq([&head])
                && owed_kept(&state).iter().eq([&unknown]),
            "a train that found {damaged:?} kept as its asks owed didn't owe each rider \
             aboard one: asked {:?}, cut {cut:?}, owed {:?}",
            asks.borrow(),
            owed_kept(&state)
        );
        for folder in [&remote, &state] {
            fs::remove_dir_all(folder).unwrap();
        }
    }
}

// The train's unit reads the rounds folder its own environment
// names, which a `ready` asked from another shell may not share.
// Where it isn't there no round holds a rider, as on a machine that
// never asked one, and the ask said nothing: a train's log read the
// same whether its riders were clear or it had looked nowhere.
#[test]
fn a_rounds_folder_that_isnt_there_holds_no_rider_and_is_said() {
    let nowhere = format!("merge-net-owing-no-rounds-{}", std::process::id());
    let absent = std::env::temp_dir().join(nowhere).join("runs");
    let (held, told) = held_as(&"a".repeat(40), ("owner/name", 2), &absent);
    assert_eq!(
        held,
        Ok(None),
        "a rounds folder that isn't there held a rider, or couldn't be read"
    );
    let folder = absent.display().to_string();
    assert!(
        told.iter()
            .any(|line| line.contains(&folder) && line.contains("aren't there")),
        "a rounds folder that isn't there was said nowhere: {told:?}"
    );
    let kept = rounds_in("owing-there");
    let (held, told) = held_as(&"a".repeat(40), ("owner/name", 2), &kept.join("runs"));
    assert!(
        held == Ok(None) && told.is_empty(),
        "a rounds folder that is there and holds no round held a rider, or was said \
         not to be there: {held:?}, {told:?}"
    );
    fs::remove_dir_all(&kept).unwrap();
}

// A ride says once, as it begins, which folder it asks by, so its
// log shows where it looked whatever its riders then read as.
#[test]
fn a_ride_says_which_rounds_it_asks_by_and_when_they_arent_there() {
    let kept = rounds_in("owing-says");
    let rounds = kept.join("runs");
    let folder = rounds.display().to_string();
    let said = asks_by(&rounds);
    assert!(
        said.contains(&folder) && !said.contains("isn't there"),
        "a ride didn't say the rounds folder it asks by, or said one that is there \
         isn't: {said}"
    );
    fs::remove_dir_all(&kept).unwrap();
    let said = asks_by(&rounds);
    assert!(
        said.contains(&folder) && said.contains("isn't there now, so no round holds a rider"),
        "a ride didn't say its rounds folder isn't there: {said}"
    );
}

// The wait for a rider's rounds to read is counted through one stay
// aboard. A rider that left the train and boarded again half an
// hour on waits afresh: with the time kept from its first stay, it
// fell at its first ask, told its rounds couldn't be read for 30
// minutes, most of which it wasn't aboard for.
#[test]
fn a_rider_that_left_and_boarded_again_waits_afresh_for_its_rounds_to_read() {
    let (remote, state, [first, _]) = cloned_with_riders("elsewhere-owing-again");
    let second = second_aboard(&remote, &state);
    let (kept, rounds) = rounds_with("owing-again", "not a list");
    let again = |rider: &Merging| held_aboard("owner/name", &rounds, rider);
    let clock = Cell::new(NOW);
    let (now, pause) = (|| clock.get(), |_: Duration| ());
    let asked = RefCell::new(Vec::new());
    let git = asking(&state, &asked, |_| false);
    let mut unsaid = Unsaid::by(&now, &pause, &again);
    let (both, alone) = (turn_with_the_second(&[&first, &second]), turn_of(&[&first]));
    let mut cut_after = |after: u64, turn: &Turn| {
        clock.set(NOW + after);
        let yielded = yielded_once((&remote, &state), &git, turn, &mut unsaid);
        let cut = cut_for_a_run(&state, &git, turn, &mut unsaid, &mut Splitting::default());
        (yielded, merged_by(&cut))
    };
    let stayed = cut_after(0, &both);
    let file = folder(&state).join("riders").join(format!("{second}.json"));
    fs::remove_file(file).unwrap();
    let away = cut_after(60, &alone);
    aboard(&state, &second);
    let back = cut_after(UNTAKEN_FOR, &both);
    let cuts = [&stayed, &away, &back];
    assert!(
        cuts.iter()
            .all(|(yielded, cut)| *yielded && cut.iter().eq([&first]))
            && rider_at(&state, &second).is_some()
            && fell(&state, &second).is_none(),
        "a rider that left the train and boarded again was cut unasked, or fell at its \
         first ask for the time its rounds couldn't be read in its first stay: cuts \
         {cuts:?}, fell as {:?}",
        fell(&state, &second)
    );
    for folder in [&remote, &state, &kept] {
        fs::remove_dir_all(folder).unwrap();
    }
}

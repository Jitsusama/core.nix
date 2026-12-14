//! Files of runs, and the tally that counts each run of the disk once:
//! what a place holds alone is its own, and what another names too is
//! shared, by place and by class.

use disk_guard::runs::{Held, Kept, Place, Run, Source, tally, write};
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

const BLOCK: u64 = 4096;

fn run(at: u64, bytes: u64, place: u32) -> Run {
    Run { at, bytes, place }
}

/// Every run the file at `path` holds, front to back.
fn read(path: &Path) -> Vec<Run> {
    let mut kept = Kept::open(path).unwrap();
    let mut runs = Vec::new();
    while let Some(run) = kept.next_run().unwrap() {
        runs.push(run);
    }
    runs
}

fn place(class: &str, item: Option<&str>) -> Place {
    Place {
        class: class.to_owned(),
        item: item.map(str::to_owned),
    }
}

#[test]
fn runs_are_kept_in_the_order_of_the_disk_each_once_for_a_place() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("257.0.runs");
    let places = [place("", None), place("trees", Some("tree-a"))];
    let mut runs = vec![
        run(40 * BLOCK, 2 * BLOCK, 1),
        run(8 * BLOCK, BLOCK, 0),
        run(40 * BLOCK, 2 * BLOCK, 1),
        run(8 * BLOCK, 3 * BLOCK, 1),
        run(1 << 40, 32_768 * BLOCK, 0),
    ];
    let wrote = write(&path, Some(&places), &mut runs, &mut Vec::new()).unwrap();
    assert_eq!(wrote, 4, "a run a place's files name twice is kept once");
    let kept = Kept::open(&path).unwrap();
    assert_eq!(kept.places.as_deref(), Some(&places[..]), "by name");
    assert_eq!(
        read(&path),
        [
            run(8 * BLOCK, BLOCK, 0),
            run(8 * BLOCK, 3 * BLOCK, 1),
            run(40 * BLOCK, 2 * BLOCK, 1),
            run(1 << 40, 32_768 * BLOCK, 0),
        ],
        "sorted by where each starts, then by place"
    );
    let size = fs::metadata(&path).unwrap().len();
    let whole = fs::read(&path).unwrap();
    let opening = whole.iter().position(|&byte| byte == b'\n').unwrap() + 1;
    assert!(
        size - u64::try_from(opening).unwrap() <= 20,
        "whole blocks are counted in blocks, a few bytes a run: {size} bytes"
    );
}

#[test]
fn a_file_of_one_places_runs_names_no_place_and_reads_as_place_nought() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("260.0.runs");
    let mut runs = vec![run(3 * BLOCK, BLOCK, 7), run(BLOCK, BLOCK, 9)];
    write(&path, None, &mut runs, &mut Vec::new()).unwrap();
    assert!(
        Kept::open(&path).unwrap().places.is_none(),
        "its reader knows"
    );
    assert_eq!(
        read(&path),
        [run(BLOCK, BLOCK, 0), run(3 * BLOCK, BLOCK, 0)],
        "whichever place they were written as"
    );
}

#[test]
fn runs_that_arent_whole_blocks_are_kept_to_the_byte() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("odd.runs");
    let mut runs = vec![run(4097, 513, 0), run(u64::MAX - 5000, 4999, 0)];
    write(&path, None, &mut runs, &mut Vec::new()).unwrap();
    assert_eq!(
        read(&path),
        [run(4097, 513, 0), run(u64::MAX - 5000, 4999, 0)]
    );
}

// A length is kept beside one bit that says whether stretches follow,
// so the longest a file keeps is half what a number holds. Only a
// damaged item says a run longer, and one such run mustn't cost the
// disk its count, nor be kept as a short one.
#[test]
fn a_run_too_long_to_keep_is_kept_as_the_longest_there_is_a_number_for() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("long.runs");
    let longest = (1 << 63) - 1;
    write(&path, None, &mut vec![run(1, longest, 0)], &mut Vec::new()).unwrap();
    assert_eq!(read(&path), [run(1, longest, 0)], "the longest is kept");
    for longer in [1 << 63, u64::MAX] {
        write(&path, None, &mut vec![run(1, longer, 0)], &mut Vec::new()).unwrap();
        assert_eq!(
            read(&path),
            [run(1, longest, 0)],
            "a run of {longer} bytes is kept as other than the longest"
        );
    }
}

#[test]
fn a_file_cut_short_within_a_run_is_damage_rather_than_fewer_runs() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("cut.runs");
    let mut runs = vec![run(BLOCK, BLOCK, 0), run(900 * BLOCK, 700 * BLOCK, 0)];
    write(&path, None, &mut runs, &mut Vec::new()).unwrap();
    let whole = fs::read(&path).unwrap();
    // The second run's length, spoiled where it stands: its top bit
    // says more follows, and the file ends.
    let mut spoiled = whole.clone();
    *spoiled.last_mut().unwrap() |= 0x80;
    fs::write(&path, &spoiled).unwrap();
    let mut kept = Kept::open(&path).unwrap();
    assert_eq!(kept.next_run().unwrap(), Some(run(BLOCK, BLOCK, 0)));
    let error = kept.next_run().unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidData, "{error}");
    fs::write(&path, "not an opening line\n").unwrap();
    assert!(
        Kept::open(&path).is_err(),
        "nor is a file that opens wrongly"
    );
}

#[test]
fn a_file_that_isnt_as_long_as_its_opening_says_is_damage_wherever_it_was_cut() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("cut.runs");
    let mut runs = vec![run(BLOCK, BLOCK, 0), run(900 * BLOCK, 700 * BLOCK, 0)];
    write(&path, None, &mut runs, &mut Vec::new()).unwrap();
    let whole = fs::read(&path).unwrap();
    let opening = whole.iter().position(|&byte| byte == b'\n').unwrap() + 1;
    // The first run takes two bytes, so this ends between two runs,
    // where a reader that only read on would see one run and no damage.
    for (length, how) in [
        (whole.len() - 1, "within a run"),
        (opening + 2, "between two runs"),
        (opening, "before any run"),
    ] {
        fs::write(&path, &whole[..length]).unwrap();
        let error = Kept::open(&path).err().map(|error| error.kind());
        assert_eq!(error, Some(ErrorKind::InvalidData), "cut {how}");
    }
    let mut longer = whole.clone();
    longer.extend([1, 1]);
    fs::write(&path, &longer).unwrap();
    assert!(Kept::open(&path).is_err(), "nor one added to");
    fs::write(&path, &whole).unwrap();
    assert_eq!(read(&path).len(), 2, "the file as it was written reads");
}

#[test]
fn a_tally_told_to_stop_says_nothing_rather_than_a_part() {
    let dir = tempfile::tempdir().unwrap();
    let runs: Vec<Run> = (0..(1 << 17)).map(|at| run(at * BLOCK, BLOCK, 0)).collect();
    let asked = std::cell::Cell::new(0);
    let stop = || {
        asked.set(asked.get() + 1);
        asked.get() > 1
    };
    let sources = vec![source(dir.path(), "a.runs", &[1], &runs)];
    let stopped = tally(sources, &[0, 1], 2, &stop).unwrap();
    assert_eq!(stopped, None, "stopped the second time it asked");
    assert_eq!(asked.get(), 2, "it was asked twice");
    let sources = vec![source(dir.path(), "a.runs", &[1], &runs)];
    asked.set(0);
    let never = || {
        asked.set(asked.get() + 1);
        false
    };
    let whole = tally(sources, &[0, 1], 2, &never).unwrap().unwrap();
    assert_eq!(whole.runs, 1 << 17, "and one never stopped counts all");
    assert_eq!(asked.get(), 2, "asked once every 65,536 runs, not at each");
}

#[test]
fn a_file_longer_than_one_part_is_read_whole() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("long.runs");
    let wrote: Vec<Run> = (0..20_000)
        .map(|index| run(index * 1000 * BLOCK, (index % 300 + 1) * BLOCK, 0))
        .collect();
    write(&path, None, &mut wrote.clone(), &mut Vec::new()).unwrap();
    assert!(
        fs::metadata(&path).unwrap().len() > 3 * (8 << 10),
        "more than three parts of 8 KiB"
    );
    assert_eq!(read(&path), wrote, "every run, across each part's edge");
}

/// A source of `runs`, each naming a place by its number in `places`,
/// which are the count's numbers.
fn source(dir: &Path, name: &str, places: &[u32], runs: &[Run]) -> Source {
    let path = dir.join(name);
    let named: Vec<Place> = places
        .iter()
        .map(|place| self::place("class", Some(&place.to_string())))
        .collect();
    write(&path, Some(&named), &mut runs.to_vec(), &mut Vec::new()).unwrap();
    Source {
        kept: Kept::open(&path).unwrap(),
        places: places.to_vec(),
    }
}

#[test]
fn a_run_is_its_places_own_when_nothing_else_names_it_and_shared_when_something_does() {
    let dir = tempfile::tempdir().unwrap();
    // Places 1 and 2 are of class 1, place 3 of class 2.
    let class_of = [0, 1, 1, 2];
    let sources = vec![
        source(
            dir.path(),
            "a.runs",
            &[1],
            &[run(0, BLOCK, 0), run(2 * BLOCK, BLOCK, 0)],
        ),
        source(
            dir.path(),
            "b.runs",
            &[2],
            &[run(2 * BLOCK, 2 * BLOCK, 0), run(4 * BLOCK, BLOCK, 0)],
        ),
        source(
            dir.path(),
            "c.runs",
            &[3],
            &[run(4 * BLOCK, BLOCK, 0), run(8 * BLOCK, 5 * BLOCK, 0)],
        ),
    ];
    let tally = tally(sources, &class_of, 3, &|| false).unwrap().unwrap();
    let held = |own: u64, shared: u64| Held {
        own: own * BLOCK,
        shared: shared * BLOCK,
    };
    assert_eq!(
        tally.places,
        [held(0, 0), held(1, 2), held(0, 3), held(5, 1)],
        "a run two files give different lengths for is as long as the longer says"
    );
    assert_eq!(
        tally.classes,
        [held(0, 0), held(3, 1), held(5, 1)],
        "what two places of one class share is that class's own"
    );
    assert_eq!(tally.between, BLOCK, "what two classes share, once");
    assert_eq!((tally.runs, tally.bytes), (4, 9 * BLOCK), "each run once");
    let own: u64 = tally.classes.iter().map(|class| class.own).sum();
    assert_eq!(own + tally.between, tally.bytes, "nothing counted twice");
}

#[test]
fn a_run_two_files_of_one_place_name_is_that_places_own() {
    let dir = tempfile::tempdir().unwrap();
    let class_of = [0, 1];
    let sources = vec![
        source(dir.path(), "a.runs", &[1], &[run(0, BLOCK, 0)]),
        source(dir.path(), "b.runs", &[1], &[run(0, BLOCK, 0)]),
    ];
    let tally = tally(sources, &class_of, 2, &|| false).unwrap().unwrap();
    let own = Held {
        own: BLOCK,
        shared: 0,
    };
    assert_eq!(
        tally.places.get(1),
        Some(&own),
        "deleting the place gives the run back, however many of its files name it"
    );
    assert_eq!(tally.classes.get(1), Some(&own));
    assert_eq!(tally.between, 0, "nothing is shared between classes");
}

#[test]
fn one_file_naming_a_run_for_two_places_shares_it_between_them() {
    let dir = tempfile::tempdir().unwrap();
    let runs = [
        run(BLOCK, BLOCK, 0),
        run(BLOCK, BLOCK, 1),
        run(9 * BLOCK, BLOCK, 1),
    ];
    let sources = vec![source(dir.path(), "home.runs", &[1, 2], &runs)];
    let tally = tally(sources, &[0, 1, 1], 2, &|| false).unwrap().unwrap();
    assert_eq!(
        tally.places[1..],
        [
            Held {
                own: 0,
                shared: BLOCK
            },
            Held {
                own: BLOCK,
                shared: BLOCK
            }
        ],
        "a file copied by reference from one quest's scratch to another's"
    );
    assert_eq!(
        tally.classes[1].own,
        2 * BLOCK,
        "the class holds both alone"
    );
    assert_eq!(tally.between, 0, "one class shares with no other");
}

//! What of each run nothing reads. A run is held whole while any part
//! of it is read, so a file of runs keeps what its place reads of a run
//! it reads less than all of, and the tally says the rest of each run:
//! once for the disk, and for every place and class that names it.

use disk_guard::runs::{Kept, Part, Partly, Run, Source, Stretches, Tally, tally, write};
use std::fs;
use std::path::Path;

const BLOCK: u64 = 4096;
const BLOCK_32: u32 = 4096;

fn run(at: u64, bytes: u64, place: u32) -> Run {
    Run { at, bytes, place }
}

/// The stretch of `run` from its block `from`, `blocks` long, read by a
/// file of its place: the run is `of` blocks long once read.
fn partly(run: Run, from: u32, blocks: u32, of: u32) -> Partly {
    let part = Part {
        from: from * BLOCK_32,
        bytes: blocks * BLOCK_32,
        of: of * BLOCK_32,
    };
    Partly { run, part }
}

/// What a place reads of a run: how long the run is once read, and each
/// stretch read of it; none where it reads all of it.
type Read = Option<(u64, Vec<(u64, u64)>)>;

/// Every run the file at `path` holds, front to back, each with what
/// its place reads of it.
fn read(path: &Path) -> Vec<(Run, Read)> {
    let mut kept = Kept::open(path).unwrap();
    let mut runs = Vec::new();
    while let Some(run) = kept.next_run().unwrap() {
        let mut read = Stretches::default();
        let of = kept.stretches(&mut read).unwrap();
        runs.push((run, of.map(|of| (of, read.joined().to_vec()))));
    }
    runs
}

/// The tally of the files at `paths`, each of one place: the first's
/// place 0 and so on, each place in the class `class_of` gives it.
fn tallied(paths: &[&Path], class_of: &[u32]) -> Tally {
    let sources = paths.iter().zip(0..).map(|(path, place)| Source {
        kept: Kept::open(path).unwrap(),
        places: vec![place],
    });
    let classes = class_of.iter().max().map_or(0, |most| *most as usize + 1);
    tally(sources.collect(), class_of, classes, &|| false)
        .unwrap()
        .unwrap()
}

#[test]
fn a_file_keeps_what_its_place_reads_of_a_run_it_reads_less_than_all_of() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("257.0.runs");
    let (fresh, rewritten, both) = (
        run(8 * BLOCK, 2 * BLOCK, 0),
        run(40 * BLOCK, 32 * BLOCK, 0),
        run(80 * BLOCK, 8 * BLOCK, 0),
    );
    let mut whole = vec![fresh, both];
    let mut parts = vec![
        // Read by two files alike, as a copy by reference reads it, and
        // by a third that reads on past where they end.
        partly(rewritten, 16, 4, 32),
        partly(rewritten, 16, 4, 32),
        partly(rewritten, 18, 6, 32),
        // Two stretches that touch, as a page rewritten between them
        // and then put back by reference leaves.
        partly(rewritten, 4, 4, 32),
        partly(rewritten, 0, 4, 32),
        // One file reads a part of a run another of its place reads
        // whole.
        partly(both, 0, 2, 8),
    ];
    let wrote = write(&path, None, &mut whole, &mut parts).unwrap();
    assert_eq!(wrote, 3, "each run once, however many parts name it");
    let stretches = vec![(0, 8 * BLOCK), (16 * BLOCK, 8 * BLOCK)];
    assert_eq!(
        read(&path),
        [
            (fresh, None),
            (rewritten, Some((32 * BLOCK, stretches))),
            (both, None),
        ],
        "the stretches read, joined where they touch or overlap, and none for a run a file \
         of the place reads whole"
    );
    let size = fs::metadata(&path).unwrap().len();
    let all = fs::read(&path).unwrap();
    let opening = all.iter().position(|&byte| byte == b'\n').unwrap() + 1;
    assert_eq!(
        size - u64::try_from(opening).unwrap(),
        12,
        "two bytes a run read whole, and six more for the two stretches: {size} bytes"
    );
}

#[test]
fn a_part_that_isnt_whole_blocks_is_kept_to_the_byte() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("257.0.runs");
    // A run kept compressed: 1,000 bytes on the disk, 8,192 once read.
    let squeezed = run(100 * BLOCK, 1_000, 0);
    let part = Part {
        from: 4_096,
        bytes: 4_096,
        of: 8_192,
    };
    let mut parts = vec![Partly {
        run: squeezed,
        part,
    }];
    write(&path, None, &mut Vec::new(), &mut parts).unwrap();
    assert_eq!(
        read(&path),
        [(squeezed, Some((8_192, vec![(4_096, 4_096)])))],
        "as it was written"
    );
}

#[test]
fn a_run_read_in_part_counts_the_rest_of_it_as_read_by_nothing_and_a_run_read_whole_counts_none() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("257.0.runs");
    let fresh = run(8 * BLOCK, 10 * BLOCK, 0);
    let rewritten = run(40 * BLOCK, 32 * BLOCK, 0);
    let mut parts = vec![partly(rewritten, 0, 8, 32), partly(rewritten, 16, 8, 32)];
    write(&path, None, &mut vec![fresh], &mut parts).unwrap();
    let tally = tallied(&[&path], &[1]);
    assert_eq!(
        tally.places[0].own,
        42 * BLOCK,
        "both runs are held whole, as before"
    );
    assert_eq!(
        tally.unread.places,
        [16 * BLOCK],
        "what the rewritten file's run keeps past the half of it still read, and nothing \
         of the fresh one's"
    );
    assert_eq!(
        tally.unread.classes,
        [0, 16 * BLOCK],
        "counted to its class"
    );
    assert_eq!(tally.unread.disk, 16 * BLOCK, "and to the disk");
}

#[test]
fn a_run_is_read_by_what_any_place_reads_of_it() {
    let dir = tempfile::tempdir().unwrap();
    let (one, other) = (dir.path().join("257.0.runs"), dir.path().join("260.0.runs"));
    let split = run(40 * BLOCK, 32 * BLOCK, 0);
    let kept_whole = run(80 * BLOCK, 8 * BLOCK, 0);
    let after = run(120 * BLOCK, 2 * BLOCK, 0);
    let mut parts = vec![partly(split, 0, 8, 32), partly(kept_whole, 0, 4, 8)];
    write(&one, None, &mut vec![after], &mut parts).unwrap();
    // The other place reads on from the middle of what the first reads
    // of the one run, and the whole of the second, as a snapshot taken
    // before a rewrite does.
    let mut parts = vec![partly(split, 4, 12, 32)];
    write(&other, None, &mut vec![kept_whole], &mut parts).unwrap();
    let tally = tallied(&[&one, &other], &[1, 2]);
    assert_eq!(
        tally.unread.disk,
        16 * BLOCK,
        "the half of the one run neither reads, once, and nothing of the run one reads whole"
    );
    assert_eq!(
        tally.unread.places,
        [16 * BLOCK, 16 * BLOCK],
        "said of each place that names the run, since neither gives it back alone"
    );
    assert_eq!(
        tally.unread.classes,
        [0, 16 * BLOCK, 16 * BLOCK],
        "and of each class"
    );
    // The files the other way about: the stretch that starts later is
    // met first, as where a snapshot's number is the lower, and the run
    // one reads whole is met before what the other reads of it, whose
    // stretches then stay in its file, with a run after them.
    let mirrored = tallied(&[&other, &one], &[1, 2]);
    assert_eq!(
        (mirrored.unread.disk, mirrored.runs, mirrored.bytes),
        (16 * BLOCK, 3, 42 * BLOCK),
        "what none reads of a run differs by the order its files are met in: {mirrored:?}"
    );
}

#[test]
fn a_run_kept_compressed_is_read_in_the_share_it_is_kept() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("257.0.runs");
    // Three blocks on the disk hold twelve once read, of which a file
    // reads four: a third, so two of the three blocks are read by
    // nothing.
    let squeezed = run(40 * BLOCK, 3 * BLOCK, 0);
    let mut parts = vec![partly(squeezed, 0, 4, 12)];
    write(&path, None, &mut Vec::new(), &mut parts).unwrap();
    let tally = tallied(&[&path], &[0]);
    assert_eq!(tally.unread.disk, 2 * BLOCK, "{tally:?}");
}

#[test]
fn a_part_said_to_read_past_its_runs_end_reads_no_more_than_the_run_holds() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("257.0.runs");
    // An item that says more than can be: twelve blocks read from the
    // fourth of a run eight long. What lies before the fourth is read
    // by nothing all the same.
    let short = run(40 * BLOCK, 8 * BLOCK, 0);
    let mut parts = vec![partly(short, 4, 12, 8)];
    write(&path, None, &mut Vec::new(), &mut parts).unwrap();
    let tally = tallied(&[&path], &[0]);
    assert_eq!(
        tally.unread.disk,
        4 * BLOCK,
        "the stretch past the run's end made up for what none reads: {tally:?}"
    );
    // One that starts past the run's end reads nothing of it.
    let mut parts = vec![partly(short, 10, 4, 8)];
    write(&path, None, &mut Vec::new(), &mut parts).unwrap();
    let tally = tallied(&[&path], &[0]);
    assert_eq!(
        tally.unread.disk,
        8 * BLOCK,
        "a stretch that starts past the run's end read some of it: {tally:?}"
    );
}

#[test]
fn a_file_of_runs_from_before_each_said_what_is_read_of_it_is_damage_and_so_is_this_to_that_guard()
{
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("257.0.runs");
    // As a guard from before wrote one run of two blocks at block 8.
    fs::write(
        &path,
        b"{\"unit\":4096,\"bytes\":2,\"places\":null}\n\x08\x02",
    )
    .unwrap();
    assert!(
        Kept::open(&path).is_err(),
        "a run's length there is its length, and here it is doubled: read as it stands it \
         would count half of every run"
    );
    write(
        &path,
        None,
        &mut vec![run(8 * BLOCK, 2 * BLOCK, 0)],
        &mut Vec::new(),
    )
    .unwrap();
    let all = fs::read_to_string(&path).unwrap();
    let opening: serde_json::Value = serde_json::from_str(all.lines().next().unwrap()).unwrap();
    assert_eq!(
        opening.get("bytes"),
        None,
        "that guard reads no file whose opening line says no `bytes`: {opening}"
    );
}

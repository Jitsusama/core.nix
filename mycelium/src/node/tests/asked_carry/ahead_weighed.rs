//! The disk read before a pass ahead is laid on the machine a
//! session would land on: skiff is the landing, tern the machine
//! that asks, and a `pi-carry` the test writes stands in for the
//! harness's. How full skiff's disk is, is said by a file beside its
//! scratch, so a case holds on any builder's disk; the parts lie
//! where the bulk road lays what tern sends.

use super::super::makers::MAKER;
use super::lay_ahead_asked::{DROPS, LAYS_THREE, asked_to_lay, of_harbour, skiff_landing};
use super::*;

/// What a pass that laid whole answers.
fn laid_three() -> Value {
    json!({"LaidAhead": {"pass": 3, "files": 12, "bytes": 4096}})
}

/// A stand-in that drops a landing and lays pass 3 whole of any
/// other ask.
fn lays_or_drops() -> String {
    format!("case \"$*\" in *--dropped) {DROPS}; exit $?;; esac\n{LAYS_THREE}")
}

/// Has the disk under skiff's scratch in `dir` read as `said`.
fn disk_reads(dir: &Path, said: &Value) {
    fs::write(dir.join("disk-said"), said.to_string()).expect("the disk is said");
}

/// Lays `bytes` bytes as the file `name` where the bulk road lays
/// what tern sends of HARBOR's hypha to skiff, all it keeps in
/// `dir`.
fn lies(dir: &Path, name: &str, bytes: usize) {
    let folder = dir.join("scratch").join(HARBOUR).join("bulk").join(MAKER);
    fs::create_dir_all(&folder).expect("the folder parts land in");
    fs::write(folder.join(name), vec![0; bytes]).expect("a part lies there");
}

/// What skiff, all it keeps in `dir`, keeps of the passes it laid
/// ahead, as its book's text; nothing where it was never written.
fn book(dir: &Path) -> String {
    fs::read_to_string(dir.join("laid-ahead-work.json")).unwrap_or_default()
}

// A pass sent ahead is counted against the disk's line before its
// first part lands, but its parts may lie a while before the lay is
// asked, and a disk fills meanwhile: a lay that read no disk could
// take one past the line its keeper holds it under.
// The landing's node reads it as the lay is asked, and lays nothing
// where one part more, the largest of that session's lying there,
// would take it a byte past 63 hundredths. The asker is told so in
// a sentence, nothing runs and nothing is kept as laid. A drop only
// takes away, and is honoured however full the disk.
#[tokio::test]
async fn no_pass_is_laid_where_one_part_more_would_take_the_disk_past_its_line() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_landing(dir.path(), &lays_or_drops());
    disk_reads(dir.path(), &json!({"used": 620, "size": 1000}));
    lies(dir.path(), "s-harbour.ahead.3.1.tar", 11);
    assert_eq!(
        asked_to_lay(&machine, of_harbour("fence")).await,
        Err(
            "skiff's disk is 62% used, and the 11 bytes one part of a pass ahead adds \
             would take it past 63%; drop that pass ahead and send it to another machine, \
             or carry the session with no pass"
                .to_owned()
        ),
        "a part that takes the disk a byte past its line is not laid"
    );
    assert_eq!(given(dir.path()), Vec::<String>::new(), "nothing ran");
    assert_eq!(book(dir.path()), "[]", "and no pass is kept as laid");

    lies(dir.path(), "s-harbour.ahead.3.1.tar", 10);
    assert_eq!(
        asked_to_lay(&machine, of_harbour("fence")).await,
        Ok(laid_three()),
        "a part that takes the disk to its line and no byte past is laid"
    );

    disk_reads(dir.path(), &json!({"used": 990, "size": 1000}));
    lies(dir.path(), "s-harbour.ahead.4.1.tar", 500);
    let mut drops = of_harbour("fence");
    drops["drop"] = json!(true);
    assert_eq!(
        asked_to_lay(&machine, drops).await,
        Ok(json!({"LaidAhead": {"dropped": true}})),
        "a drop is honoured on a disk past its line"
    );
}

// What is counted is the largest part of that session's passes sent
// ahead, and no other file lying beside them: not another session's
// part, a part of a carry's own scratch, or a name that is no part's.
// Where none of its own lies, as for a pass that stands asked laid
// again, the lay adds nothing and no disk refuses it.
#[tokio::test]
async fn the_largest_part_of_that_sessions_passes_is_what_a_lay_is_weighed_by() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_landing(dir.path(), &lays_or_drops());
    disk_reads(dir.path(), &json!({"used": 900, "size": 1000}));
    for other in [
        "s-gull.ahead.3.1.tar",
        "s-harbour.scratch.1.tar",
        "s-harbour.ahead.3.tar",
        "s-harbour.ahead.3.x.tar",
        "s-harbour.ahead.3.1.tar.part",
    ] {
        lies(dir.path(), other, 700);
    }
    assert_eq!(
        asked_to_lay(&machine, of_harbour("fence")).await,
        Ok(laid_three()),
        "no part of its own lies here, so the disk refuses nothing"
    );

    disk_reads(dir.path(), &json!({"used": 600, "size": 1000}));
    lies(dir.path(), "s-harbour.ahead.3.1.tar", 4);
    lies(dir.path(), "s-harbour.ahead.3.2.tar", 31);
    lies(dir.path(), "s-harbour.ahead.4.1.tar", 9);
    assert_eq!(
        asked_to_lay(&machine, of_harbour("fence")).await,
        Err(
            "skiff's disk is 60% used, and the 31 bytes one part of a pass ahead adds \
             would take it past 63%; drop that pass ahead and send it to another machine, \
             or carry the session with no pass"
                .to_owned()
        ),
        "the largest of its own parts is what is counted"
    );
    assert_eq!(given(dir.path()).len(), 1, "only the first ask ran");
}

// A disk that can't be read lays no part: the node can't say the
// lay keeps it under its line, and says why in a sentence that ends
// on asking again.
#[tokio::test]
async fn a_disk_that_cant_be_read_lays_no_part() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_landing(dir.path(), &lays_or_drops());
    disk_reads(dir.path(), &json!({"unread": "the disk is away"}));
    lies(dir.path(), "s-harbour.ahead.3.1.tar", 1);
    assert_eq!(
        asked_to_lay(&machine, of_harbour("fence")).await,
        Err(
            "skiff lays no pass ahead, since how full its disk is couldn't be read; ask \
             for it again, or carry the session with no pass: the disk is away"
                .to_owned()
        ),
        "the asker is told why, and to ask again"
    );
    assert_eq!(given(dir.path()), Vec::<String>::new(), "nothing ran");
}

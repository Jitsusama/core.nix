//! Which taints keep a machine up no more once its keeper released
//! it, in cases: what root's file must say to tolerate one, that a
//! machine declaring a tolerated taint asks where the same machine
//! at a look does not and every other taint keeps it up, what the
//! log is told of them, and that a node weighs by them at each
//! reading.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

use jiff::Timestamp;
use tokio::time::Instant;

use super::super::armed::{lay, me};
use super::super::stops_itself::{declaring, skiff};
use super::{arming, keepers, nothing, reading, word};
use crate::node::rests::Seen;
use crate::node::stops_starts::released::{Count, Word, kept, read_tolerating};
use crate::node::stops_starts::stops_itself::{self, Arms, arms_as};
use crate::node::tests::holding_skiff;
use crate::node::tests::rests::lacking;
use crate::node::{Processes, Shared};
use crate::store::memory::Memory;

/// Each of `keys`, owned.
fn keys(keys: &[&str]) -> Vec<String> {
    keys.iter().map(|&key| key.to_owned()).collect()
}

// Root's file names the taints a released machine tolerates, a line
// a key: the word, a space and the key, beside the lines that name
// machines and the place. They are read only where the file names
// the node's own machine and a place; a file that tolerates a taint
// and names no place isn't taken, by a look either, the word alone
// on a line is a machine's name as any, and a file that tolerates
// one arms the node's looks as it did.
#[test]
fn roots_file_names_the_taints_a_released_machine_tolerates_a_line_a_key() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let file = arming(dir.path());
    let read = || read_tolerating((&file, me()), "skiff", |_, _| Word::None);
    let place = PathBuf::from("/kept-runs/released");
    let named = (Ok(Some(place)), Some(Word::None));
    for (said, tolerates) in [
        (
            "stops-itself\nskiff\nreleased /kept-runs/released\ntolerates stepping\n",
            keys(&["stepping"]),
        ),
        (
            "stops-itself\ntolerates stepping\nskiff\ntolerates on-loan\nreleased /kept-runs/released",
            keys(&["on-loan", "stepping"]),
        ),
        (
            "stops-itself\nskiff\nreleased /kept-runs/released\ntolerates stepping\ntolerates stepping\n",
            keys(&["stepping"]),
        ),
        (
            "stops-itself\nskiff\nreleased /kept-runs/released\n",
            keys(&[]),
        ),
    ] {
        lay(&file, said);
        assert_eq!(read(), (named.clone(), tolerates), "{said:?}");
    }
    lay(
        &file,
        "stops-itself\nosprey\nreleased /kept-runs/released\ntolerates stepping\n",
    );
    assert_eq!(read(), ((Ok(None), None), keys(&[])), "another machine's");
    fs::remove_file(&file).expect("the file gone");
    assert_eq!(read(), ((Ok(None), None), keys(&[])), "no file");

    for (said, why) in [
        (
            "stops-itself\nskiff\ntolerates stepping\n",
            "it names a taint to tolerate and no place for a keeper's word",
        ),
        (
            "stops-itself\nskiff\nreleased /kept-runs/released\ntolerates two words\n",
            "a line of it could be no machine's name",
        ),
        (
            "stops-itself\nskiff\nreleased /kept-runs/released\ntolerates \n",
            "a line of it could be no machine's name",
        ),
    ] {
        lay(&file, said);
        assert_eq!(read(), ((Err(why.to_owned()), None), keys(&[])), "{said:?}");
        assert_eq!(
            arms_as(&file, me(), "skiff"),
            Arms::Untaken(why.to_owned()),
            "{said:?}, by its looks too"
        );
    }
    lay(
        &file,
        "stops-itself\nskiff\nreleased /kept-runs/released\ntolerates stepping\n",
    );
    assert_eq!(
        arms_as(&file, me(), "skiff"),
        Arms::On,
        "a file that tolerates a taint arms the node's looks as before"
    );
    lay(&file, "stops-itself\ntolerates\n");
    assert_eq!(
        arms_as(&file, me(), "tolerates"),
        Arms::On,
        "the word alone names a machine"
    );
}

// A machine its keeper released is kept up by no taint it declares
// under a key root's file tolerates, with nothing on it: so one that
// declares `stepping`, which keeps sessions off a machine that takes
// runs, asks. The same machine at a look is kept up by that taint as
// before, and so is a released one whose file tolerates nothing or
// another key. Every other taint that refuses for good keeps a
// released machine up beside a tolerated one, and so does what is
// on it.
#[test]
fn a_released_machine_is_kept_up_by_no_taint_its_file_tolerates() {
    let now = Timestamp::now();
    let idle = || skiff(Some(0), 0, 0);
    let steps = [("stepping", "never")];
    let stepping = keys(&["stepping"]);
    let refuses = keys(&["refuses"]);
    for (own, how) in [
        (declaring(idle(), &steps), "it declares stepping"),
        (
            declaring(lacking(idle(), Some(&["atoll"])), &steps),
            "it declares stepping and says a session would lack a thing",
        ),
    ] {
        assert_eq!(
            kept(Seen::default(), &own, &stepping, now),
            nothing(),
            "{how}, released, its file tolerating stepping"
        );
        assert_eq!(
            stops_itself::kept(Seen::default(), &own, now),
            refuses,
            "{how}, at a look"
        );
        assert_eq!(
            kept(Seen::default(), &own, &[], now),
            refuses,
            "{how}, released, its file tolerating nothing"
        );
        assert_eq!(
            kept(Seen::default(), &own, &keys(&["on-loan"]), now),
            refuses,
            "{how}, released, its file tolerating another"
        );
    }
    let cordoned = [("stepping", "never"), ("cordoned", "never")];
    assert_eq!(
        kept(
            Seen::default(),
            &declaring(idle(), &cordoned),
            &stepping,
            now
        ),
        refuses,
        "another taint that refuses for good keeps it up"
    );
    let busy = declaring(skiff(Some(0), 1, 0), &steps);
    assert_eq!(
        kept(Seen::default(), &busy, &stepping, now),
        keys(&["runs"]),
        "a run in hand keeps it up"
    );
}

// The node's log is told which taints keep the machine up no more as
// root's file arms it, and anew as they change, the count beginning
// again with them; a file that tolerates none is said as before.
#[test]
fn the_log_says_which_taints_a_released_machine_tolerates_as_they_change() {
    let place = Path::new("/kept-runs/released");
    let began = Instant::now();
    let after = |seconds: u64| began + Duration::from_secs(seconds);
    let mut count = Count::default();
    let mut read = |tolerates: &[&str], at: Instant| {
        count.tolerating(keys(tolerates));
        count.takes(reading(place, word()), nothing, at)
    };
    let armed = "asks for its own machine to be stopped once its keeper releases it: root armed \
                 it, by the file at /etc/mycelium/stops-itself, to ask so where its keeper's \
                 released word lies at /kept-runs/released and nothing is on it for 300 s \
                 together";
    let released = "its keeper released this machine, by the word at /kept-runs/released";
    let both = |armed: String| vec![armed, released.to_owned()];
    assert_eq!(
        read(&["stepping"], after(0)),
        (
            false,
            both(format!(
                "{armed}; a taint under stepping doesn't keep it up"
            ))
        ),
        "one key"
    );
    assert_eq!(read(&["stepping"], after(300)), (true, vec![]), "the same");
    assert_eq!(
        read(&["on-loan", "stepping"], after(330)),
        (
            false,
            both(format!(
                "{armed}; a taint under on-loan or stepping doesn't keep it up"
            ))
        ),
        "two keys, and the count begins again"
    );
    assert_eq!(
        read(&["key-held", "on-loan", "stepping"], after(360)).1,
        both(format!(
            "{armed}; a taint under key-held, on-loan or stepping doesn't keep it up"
        )),
        "three keys"
    );
    assert_eq!(
        read(&[], after(390)),
        (false, both(armed.to_owned())),
        "none tolerated"
    );
    assert_eq!(read(&[], after(690)), (true, vec![]), "300 s from then");
}

// A node weighs what keeps its machine up by the taints its root's
// file tolerates, read with the place at each reading, and asks at
// 300 s as it does with none.
#[tokio::test(start_paused = true)]
async fn a_node_weighs_its_machine_by_the_taints_its_file_tolerates() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let processes = Processes::Folder("/nowhere/proc".into());
    let skiff = holding_skiff(dir.path(), Memory::default(), None, processes);
    let file = arming(dir.path());
    let place = keepers(dir.path());
    fs::write(&place, "released skiff\nby its keeper\n").expect("the word");
    lay(
        &file,
        &format!(
            "stops-itself\nskiff\nreleased {}\ntolerates stepping\n",
            place.display()
        ),
    );
    let weighed = Mutex::new(Vec::new());
    let mut count = Count::default();
    for (wait, laid) in [(0, false), (299, false), (1, true)] {
        tokio::time::advance(Duration::from_secs(wait)).await;
        let keeps = |_: &Shared<Memory>, tolerates: &[String]| {
            (weighed.lock().expect("what was weighed")).push(tolerates.to_vec());
            nothing()
        };
        skiff
            .released_tolerating((&file, me()), keeps, &mut count, dir.path())
            .await;
        assert_eq!(
            dir.path().join("stops-itself").join("request").exists(),
            laid,
            "{wait} s on"
        );
    }
    assert_eq!(
        *weighed.lock().expect("what was weighed"),
        vec![keys(&["stepping"]); 3],
        "each reading weighs by what the file tolerates"
    );
}

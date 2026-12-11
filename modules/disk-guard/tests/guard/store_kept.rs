//! The store's holders as the machine's guard reads them of Nix and
//! keeps them, over a stand-in `nix-store` that prints what a test
//! wrote for it.

use crate::garbage::script;
use crate::waiting::SetOnLeaving;
use disk_guard::store_holders::{Declaration, Declared, Held, Holder, OTHER};
use disk_guard::store_kept::{FILE, Kept, LISTED, STOOD_DOWN, Said, keep, load, read};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

/// What `nix-store --dump-db` prints of a system and a shell that share
/// a library, and a path nothing keeps.
pub(crate) const DUMPED: &str = "/nix/store/system\n0f\n100\n\n1\n/nix/store/libc\n\
                      /nix/store/libc\n0a\n30\n\n0\n\
                      /nix/store/shell\n0b\n7\n\n1\n/nix/store/libc\n\
                      /nix/store/left\n0c\n11\n\n0\n";

/// A `nix` under `dir` beside a `nix-store` that prints the file `dump`
/// there for `--dump-db` and `roots` for `--gc --print-roots`, failing
/// either while a file named for it with `-fails` stands, in its words,
/// the dump once more for a file `dump-fails-once` it removes, and
/// waiting ten minutes in either while one with `-waits` stands. Each
/// dump asked for adds a line to the file `dumps`, and a listing of the
/// roots that waits makes `roots-began` first. The `nix` says that Nix
/// keeps no derivations, and outputs only while `keeps-outputs` stands.
pub(crate) fn nix(dir: &Path, dump: &str, roots: &str) -> PathBuf {
    fs::write(dir.join("dump"), dump).unwrap();
    fs::write(dir.join("roots"), roots).unwrap();
    let at = dir.display();
    script(
        &dir.join("nix-store"),
        &format!(
            "case \"$*\" in\n\
             '--dump-db') echo asked >> {at}/dumps\n\
               [ -e {at}/dump-fails-once ] && {{ rm {at}/dump-fails-once\n\
                 echo 'error: path is not valid' >&2; exit 1; }}\n\
               [ -e {at}/dump-fails ] && {{ cat {at}/dump-fails >&2; exit 1; }}\n\
               [ -e {at}/dump-waits ] && exec sleep 600\n\
               cat {at}/dump ;;\n\
             '--gc --print-roots') [ -e {at}/roots-fails ] && {{ cat {at}/roots-fails >&2; exit 1; }}\n\
               [ -e {at}/roots-waits ] && {{ : > {at}/roots-began; exec sleep 600; }}\n\
               cat {at}/roots ;;\n\
             *) exit 9 ;;\n\
             esac\n"
        ),
    );
    script(
        &dir.join("nix"),
        &format!(
            "[ \"$3 $4\" = 'config show' ] || exit 9\n\
             case \"$5\" in\n\
             keep-derivations) echo false ;;\n\
             keep-outputs) [ -e {at}/keeps-outputs ] && echo true || echo false ;;\n\
             *) exit 9 ;;\n\
             esac\n"
        ),
    );
    dir.join("nix")
}

/// A machine that declares its system, with who makes it and what for.
pub(crate) fn declares() -> Declared {
    let system = Declaration {
        links: vec!["^/run/current-system$".to_owned()],
        made_by: "a switch".to_owned(),
        what_for: "the system that runs".to_owned(),
        ..Declaration::default()
    };
    Declared {
        holders: [("the system".to_owned(), system)].into(),
    }
}

/// The store's holders read through the stand-in `nix`, never stopped.
fn reading(nix: &Path) -> Result<Kept, String> {
    stopped_by(nix, &AtomicBool::new(false))
}

/// The store's holders read through the stand-in `nix`, until `stop`.
fn stopped_by(nix: &Path, stop: &AtomicBool) -> Result<Kept, String> {
    read(
        nix,
        Path::new("/nix/store"),
        &declares(),
        (false, stop),
        5.0,
    )
}

/// How many dumps the stand-in under `dir` was asked for.
pub(crate) fn dumps(dir: &Path) -> usize {
    // None asked for yet leaves no file.
    fs::read_to_string(dir.join("dumps")).map_or(0, |asked| asked.lines().count())
}

#[test]
fn the_stores_holders_are_read_of_nix_and_kept_for_every_account() {
    let dir = tempfile::tempdir().unwrap();
    let roots = "/run/current-system -> /nix/store/system\n\
                 \"/home/u/src/result\" -> /nix/store/shell\n";
    let kept = reading(&nix(dir.path(), DUMPED, roots)).unwrap();
    let system = Said {
        name: "the system".to_owned(),
        roots: 1,
        alone_bytes: 100,
        shared_bytes: 30,
        made_by: "a switch".to_owned(),
        what_for: "the system that runs".to_owned(),
    };
    let result = |name: &str| Said {
        name: name.to_owned(),
        roots: 1,
        alone_bytes: 7,
        shared_bytes: 30,
        ..Said::default()
    };
    assert_eq!(kept.kinds, [system, result(OTHER)]);
    assert_eq!(kept.other_roots, [result("/home/u/src/result")]);
    assert_eq!((kept.paths, kept.bytes), (4, 148));
    assert_eq!((kept.unrooted_paths, kept.unrooted_bytes), (1, 11));
    assert_eq!((kept.more_roots, kept.more_alone_bytes), (0, 0));
    assert!((kept.at - 5.0).abs() < f64::EPSILON, "{}", kept.at);
    assert_eq!(kept.store, Path::new("/nix/store"));

    let state = dir.path().join("state");
    fs::create_dir(&state).unwrap();
    assert_eq!(load(&state), None, "none kept yet");
    keep(&state, &kept).unwrap();
    assert_eq!(load(&state), Some(kept));
    let mode = fs::metadata(state.join(FILE)).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o644, "every account reads it");
    disk_guard::state::private(&state).unwrap();
    let mode = fs::metadata(state.join(FILE)).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o644, "and it stays theirs to read");
    let said = fs::read_to_string(state.join(FILE)).unwrap();
    assert!(said.contains("\"for\":"), "{said}");
    assert!(
        !said.contains("keeps_outputs"),
        "said only where so: {said}"
    );
    assert_eq!(dumps(dir.path()), 1, "one dump answers a reading");
    // A file that isn't what the guard keeps is as none kept.
    fs::write(state.join(FILE), "{\"at\": \"never\"}").unwrap();
    assert_eq!(load(&state), None, "a file that can't be read");
}

#[test]
fn a_paths_derivation_is_kept_as_nix_says_its_collector_keeps_it() {
    let dump = "/nix/store/system\n0f\n100\n/nix/store/system.drv\n0\n\
                /nix/store/system.drv\n0d\n2\n\n0\n";
    let roots = "/run/current-system -> /nix/store/system\n";
    let dir = tempfile::tempdir().unwrap();
    let nix = nix(dir.path(), dump, roots);
    let kept = reading(&nix).unwrap();
    assert_eq!(
        (kept.unrooted_paths, kept.unrooted_bytes),
        (1, 2),
        "Nix said it keeps no derivations, so the system's is no root's"
    );
    for says in ["echo true", "exit 1"] {
        script(&nix, says);
        let kept = reading(&nix).unwrap();
        assert_eq!(
            (kept.unrooted_paths, kept.kinds[0].alone_bytes),
            (0, 102),
            "where Nix says it keeps them, or can't say ({says}), the system keeps its own"
        );
    }
}

#[test]
fn what_a_kept_derivation_built_is_kept_where_nix_says_it_keeps_outputs() {
    // A root on a derivation alone, as a build's own root is.
    let dump = "/nix/store/system\n0f\n100\n/nix/store/system.drv\n0\n\
                /nix/store/system.drv\n0d\n2\n\n0\n";
    let roots = "/home/u/.cache/build -> /nix/store/system.drv\n";
    let dir = tempfile::tempdir().unwrap();
    let nix = nix(dir.path(), dump, roots);
    let kept = reading(&nix).unwrap();
    assert_eq!(
        (kept.unrooted_paths, kept.unrooted_bytes, kept.keeps_outputs),
        (1, 100, false),
        "Nix said it keeps no outputs, so what the derivation built is no root's"
    );
    fs::write(dir.path().join("keeps-outputs"), "").unwrap();
    let kept = reading(&nix).unwrap();
    assert_eq!(
        (kept.unrooted_paths, kept.unrooted_bytes, kept.keeps_outputs),
        (0, 0, true),
        "where it says it does, the derivation keeps it, and the reading says so"
    );
    let state = dir.path().join("state");
    fs::create_dir(&state).unwrap();
    keep(&state, &kept).unwrap();
    assert_eq!(load(&state), Some(kept), "kept and read back as it was");
}

#[test]
fn a_store_whose_roots_name_none_of_its_paths_is_refused() {
    // As when another Nix answers than the one whose store was dumped:
    // kept, it would say a collection takes the whole store.
    let dir = tempfile::tempdir().unwrap();
    let refused = reading(&nix(dir.path(), DUMPED, "/proc/1/exe -> /usr/bin/init\n"));
    let why = refused.unwrap_err();
    assert!(why.contains("named no root in /nix/store"), "{why}");
    // A store with no path keeps nothing, and says so.
    let dir = tempfile::tempdir().unwrap();
    let empty = reading(&nix(dir.path(), "", "")).unwrap();
    assert_eq!((empty.paths, empty.unrooted_paths), (0, 0));
}

#[test]
fn a_listing_nix_fails_is_said_in_nixs_last_words() {
    let dir = tempfile::tempdir().unwrap();
    let nix = nix(
        dir.path(),
        DUMPED,
        "/run/current-system -> /nix/store/system\n",
    );
    fs::write(
        dir.path().join("roots-fails"),
        "warning: x\nerror: no daemon\n",
    )
    .unwrap();
    assert_eq!(
        reading(&nix).unwrap_err(),
        "nix-store --gc --print-roots failed: error: no daemon",
        "by the listing that failed, since one program gives both"
    );
    fs::remove_file(dir.path().join("roots-fails")).unwrap();
    fs::write(dir.path().join("dump-fails"), "error: database is locked\n").unwrap();
    let asked = dumps(dir.path());
    assert_eq!(
        reading(&nix).unwrap_err(),
        "nix-store --dump-db failed: error: database is locked"
    );
    assert_eq!(dumps(dir.path()) - asked, 2, "asked once more, and no more");
    fs::remove_file(dir.path().join("dump-fails")).unwrap();
    // A dump cut short is refused rather than read as a smaller store.
    fs::write(dir.path().join("dump"), "/nix/store/system\n0f\n100\n").unwrap();
    let cut = reading(&nix).unwrap_err();
    assert!(
        cut.contains("nix-store --dump-db") && cut.contains("within a path's lines"),
        "{cut}"
    );
}

#[test]
fn a_dump_that_fails_once_is_asked_for_once_more_and_read() {
    // As where a collection deletes a path Nix was about to describe.
    let dir = tempfile::tempdir().unwrap();
    let roots = "/run/current-system -> /nix/store/system\n";
    let nix = nix(dir.path(), DUMPED, roots);
    fs::write(dir.path().join("dump-fails-once"), "").unwrap();
    let kept = reading(&nix).expect("the second dump is read");
    assert_eq!((kept.paths, dumps(dir.path())), (4, 2));
}

#[test]
fn a_read_stood_down_asks_nothing_more_and_says_it_was_stood_down() {
    let dir = tempfile::tempdir().unwrap();
    let roots = "/run/current-system -> /nix/store/system\n";
    let nix = nix(dir.path(), DUMPED, roots);
    // Stood down before it began: the stand-in's dump would wait ten
    // minutes, and a dump that failed so is not asked for again.
    fs::write(dir.path().join("dump-waits"), "").unwrap();
    let stopped = AtomicBool::new(true);
    assert_eq!(stopped_by(&nix, &stopped).unwrap_err(), STOOD_DOWN);
    let asked = dumps(dir.path());
    assert!(asked <= 1, "{asked} dumps were asked for");
    fs::remove_file(dir.path().join("dump-waits")).unwrap();

    // Stood down once the roots are being listed, which would wait too.
    fs::write(dir.path().join("roots-waits"), "").unwrap();
    let stop = AtomicBool::new(false);
    let began = dir.path().join("roots-began");
    let bound = Duration::from_secs(30);
    let over = AtomicBool::new(false);
    // Timed from the ask: how long the stand-in takes to reach its
    // roots is the machine's, and no part of how soon a read stands
    // down.
    let asked = std::sync::Mutex::new(None);
    let ended = std::thread::scope(|scope| {
        scope.spawn(|| {
            // Asked to stand down however this leaves, so a wait taken
            // as hung doesn't leave the read to its stand-in's ten
            // minutes.
            let _stop = SetOnLeaving(&stop);
            // Until the roots are being listed, or the read ended with
            // none listed, which the asserts below then say.
            crate::waiting::until("the roots to be being listed", || {
                began.exists() || over.load(Ordering::Relaxed)
            });
            *asked.lock().unwrap() = Some(test_pace::Timed::start());
        });
        let _over = SetOnLeaving(&over);
        stopped_by(&nix, &stop)
    });
    if let Some(asked) = asked.lock().unwrap().as_ref() {
        assert!(asked.within(bound), "it read on: {}", asked.said(bound));
    }
    assert!(began.exists(), "the roots were being listed");
    assert_eq!(ended.unwrap_err(), STOOD_DOWN);
}

#[test]
fn only_the_roots_keeping_most_alone_are_kept_by_their_links() {
    let other = |at: usize| Holder {
        name: format!("/home/u/{at}/result"),
        roots: 1,
        alone: 1000 - at as u64,
        shared: 1,
    };
    let held = Held {
        others: (0..LISTED + 3).map(other).collect(),
        ..Held::default()
    };
    let kept = Kept::of(&held, &declares(), Path::new("/nix/store"), 1.0);
    assert_eq!(kept.other_roots.len(), LISTED);
    assert_eq!(kept.other_roots[0].name, "/home/u/0/result");
    let rest = LISTED as u64;
    assert_eq!(
        (kept.more_roots, kept.more_alone_bytes),
        (3, 3000 - 3 * rest - 3),
        "the rest are told as how many and what they keep alone together"
    );
}

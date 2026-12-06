//! That Nix's prefetch is asked with a fetcher cache of its own. On 6
//! December nix 2.35.6 was shown to give, for a commit, the hash of
//! another source: a lock naming the commit with that source's hash had
//! been evaluated, which ties the two in the user's fetcher cache, and
//! every prefetch after gave the tie, `--refresh` or not. Asked with an
//! empty folder for its cache it fetched the commit and gave its own,
//! unless `NIX_CACHE_HOME` named the user's, which Nix reads first: then
//! it gave the tie and left the folder empty.

use std::cell::Cell;
use std::env;
use std::ffi::OsStr;
use std::fs::File;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::PathBuf;

use super::*;

const REPO: &str = "Jitsusama/mycelium";
const REV: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

/// An empty folder of `name`'s own to make caches under.
fn parent(name: &str) -> PathBuf {
    let parent = env::temp_dir().join(format!("merge-net-cache-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&parent);
    fs::create_dir_all(&parent).unwrap();
    parent
}

/// The fetcher cache Nix 2.35.6 keeps in its cache on every prefetch.
fn used(cache: &Path) {
    fs::create_dir(cache.join("nix")).unwrap();
    fs::write(cache.join("nix/fetcher-cache-v4.sqlite"), "tied").unwrap();
}

/// Whether a mode that shuts a folder stops this user, as it stops any
/// but root. A refusal built on one isn't shown where it doesn't, and
/// the case says so rather than fail for no fault of the code.
fn modes_stop_this_user(parent: &Path) -> bool {
    let probe = parent.join("probe");
    fs::create_dir(&probe).unwrap();
    let shut = Shut::at(&probe);
    let stopped = fs::write(probe.join("file"), "").is_err();
    drop(shut);
    fs::remove_dir_all(&probe).unwrap();
    if !stopped {
        eprintln!(
            "a folder's mode stops nothing this user does, so no refusal built on one is shown"
        );
    }
    stopped
}

/// A folder shut to its user until this goes, so a case that fails
/// midway leaves nothing behind that can't be removed.
struct Shut(PathBuf);

impl Shut {
    fn at(folder: &Path) -> Self {
        fs::set_permissions(folder, fs::Permissions::from_mode(0o500)).unwrap();
        Self(folder.to_owned())
    }
}

impl Drop for Shut {
    fn drop(&mut self) {
        let _ = fs::set_permissions(&self.0, fs::Permissions::from_mode(0o700));
    }
}

/// The bits of `folder`'s mode that say who may do what in it.
fn mode(folder: &Path) -> u32 {
    fs::symlink_metadata(folder).unwrap().permissions().mode() & 0o777
}

/// The variables `command` sets or drops for its child, in their order.
fn envs(command: &Command) -> Vec<(&OsStr, Option<&OsStr>)> {
    command.get_envs().collect()
}

#[test]
fn nix_is_asked_with_the_fetcher_cache_its_given_and_no_other() {
    let cache = Path::new("/a/cache/of/its/own");
    let asked = prefetch(REPO, REV, Duration::from_secs(90), cache);
    let args: Vec<&OsStr> = asked.get_args().collect();
    let flake = format!("github:{REPO}/{REV}");
    // The global registry isn't fetched: with an empty cache Nix would
    // otherwise ask another host for it each time.
    let words = ["90", "nix", "flake", "prefetch", "--json"];
    let registry = ["--option", "flake-registry", ""];
    assert_eq!(
        args,
        [&words[..], &registry[..], &[flake.as_str()]].concat(),
        "Nix's prefetch was asked otherwise"
    );
    assert_eq!(
        envs(&asked),
        [
            (OsStr::new("NIX_CACHE_HOME"), None),
            (OsStr::new("XDG_CACHE_HOME"), Some(cache.as_os_str())),
        ],
        "Nix's prefetch wasn't held to the cache made for it: it reads NIX_CACHE_HOME before \
         XDG_CACHE_HOME, so one left set sends it to the user's cache, which a lock evaluated \
         here can have tied to another source"
    );
}

// Where the folder made meets the command run: undone, every other case
// here would pass with Nix asked from the user's cache. The folder is
// made in one of merge-net's own in its state folder: made in the
// temporary folder, a sweep read whichever one the shell `ready` ran
// from named, and never what an ask from another shell left.
#[test]
fn the_command_nix_is_run_as_carries_the_folder_made_for_that_ask() {
    let state = parent("joined");
    let parent = state.join("pin-caches");
    let seen = Cell::new(None);
    let said = asked(&state, REPO, REV, Duration::from_secs(90), |command| {
        let envs = envs(&command);
        assert_eq!(
            envs[0],
            (OsStr::new("NIX_CACHE_HOME"), None),
            "Nix was run with another cache it reads first"
        );
        let (name, cache) = envs[1];
        let cache = PathBuf::from(cache.expect("Nix was run with XDG_CACHE_HOME dropped"));
        assert_eq!(name, "XDG_CACHE_HOME", "Nix was run with no cache named");
        assert!(
            cache.parent() == Some(&parent) && cache.is_dir(),
            "Nix was run with the cache {}, no folder made under {}",
            cache.display(),
            parent.display()
        );
        assert_eq!(
            fs::read_dir(&cache).unwrap().count(),
            0,
            "Nix was run with a cache that held something"
        );
        assert_eq!(
            fs::metadata(&cache).unwrap().permissions().mode() & 0o777,
            0o700,
            "the cache made for Nix was open to others than its user"
        );
        assert_eq!(
            command.get_args().last(),
            Some(OsStr::new(format!("github:{REPO}/{REV}").as_str())),
            "Nix was asked for another commit"
        );
        used(&cache);
        seen.set(Some(cache));
        Ok("said".to_owned())
    });
    assert_eq!(said, Ok("said".to_owned()), "what Nix said wasn't given");
    let cache = seen.take().expect("Nix was never run");
    assert!(!cache.exists(), "the cache made for Nix outlived the ask");
    fs::remove_dir_all(&state).unwrap();
}

#[test]
fn an_ask_is_given_an_empty_folder_of_its_own_that_is_gone_after() {
    let parent = parent("own");
    let mut seen = Vec::new();
    for said in [Ok("said".to_owned()), Err("failed".to_owned())] {
        let given = with_its_own_cache(&parent, |cache| {
            assert!(
                cache.parent() == Some(&parent) && cache.is_dir(),
                "an ask's cache was {}, no folder made under {}",
                cache.display(),
                parent.display()
            );
            assert_eq!(
                fs::read_dir(cache).unwrap().count(),
                0,
                "an ask's cache held something before it asked"
            );
            used(cache);
            seen.push(cache.to_owned());
            said.clone()
        });
        assert_eq!(given, said, "an ask's answer wasn't given as it was said");
    }
    assert_ne!(seen[0], seen[1], "two asks were given one cache");
    assert_eq!(
        fs::read_dir(&parent).unwrap().count(),
        0,
        "an ask's cache outlived it, whatever it said"
    );
    fs::remove_dir_all(&parent).unwrap();
}

// Nix keeps its fetcher cache in its cache folder on every prefetch, so
// a folder it left without one is one it never read: it kept that cache
// elsewhere, by a variable it reads first or one a later Nix names, and
// answered from there. Something else left in the folder, by Nix or by
// whatever ran beside it, says nothing of where the fetcher cache was.
#[test]
fn an_answer_that_left_no_fetcher_cache_in_its_folder_is_refused() {
    let parent = parent("unused");
    let leavings: [fn(&Path); 4] = [
        |_| (),
        |cache| fs::create_dir(cache.join("nix")).unwrap(),
        |cache| fs::write(cache.join("fetcher-cache-v4.sqlite"), "beside").unwrap(),
        |cache| {
            fs::create_dir_all(cache.join("nix/tarball-cache-v2")).unwrap();
            fs::write(cache.join("nix/flake-registry.json"), "{}").unwrap();
        },
    ];
    for leave in leavings {
        let unused = with_its_own_cache(&parent, |cache| {
            leave(cache);
            Ok("said".to_owned())
        });
        assert!(
            matches!(
                &unused,
                Err(why) if why.contains("Nix answered without using the cache made for it")
                    && why.contains("it kept no fetcher cache there, no `nix/fetcher-cache-*`")
            ),
            "an answer Nix gave with no fetcher cache in its folder was given as {unused:?}"
        );
    }
    assert_eq!(
        fs::read_dir(&parent).unwrap().count(),
        0,
        "a cache Nix left unused outlived its ask"
    );
    fs::remove_dir_all(&parent).unwrap();
}

// Without a cache of its own the answer may be the user's cache's, so
// there is none: nothing is asked, and an answer got isn't given.
#[test]
fn a_cache_that_cant_be_made_or_removed_is_a_refusal_that_says_why() {
    let parent = parent("refused");
    let asked = Cell::new(false);
    // A folder that can't be made, as one under a file can't, and a
    // folder nothing can be made in.
    let file = parent.join("file");
    fs::write(&file, "").unwrap();
    let shut = parent.join("shut");
    fs::create_dir(&shut).unwrap();
    let stopped = modes_stop_this_user(&parent);
    let unmade = with_its_own_cache(&file.join("under"), |_| {
        asked.set(true);
        Ok("said".to_owned())
    });
    assert!(
        matches!(
            &unmade,
            Err(why) if why.contains("the folder its fetcher caches are made in couldn't be made")
        ),
        "an ask whose caches' folder couldn't be made gave {unmade:?}"
    );
    if stopped {
        let closed = Shut::at(&shut);
        let unmade = with_its_own_cache(&shut, |_| {
            asked.set(true);
            Ok("said".to_owned())
        });
        drop(closed);
        assert!(
            matches!(
                &unmade,
                Err(why) if why.contains("a fetcher cache of its own couldn't be made")
            ),
            "an ask whose cache couldn't be made gave {unmade:?}"
        );
    }
    assert!(!asked.get(), "Nix was asked with no cache of its own");
    fs::remove_file(&file).unwrap();
    fs::remove_dir(&shut).unwrap();
    // A cache Nix used and left a folder in that can't be emptied: the
    // copy of the pinned repo stays, which is what the refusal is for.
    for said in [
        Ok("said".to_owned()),
        Err("nix didn't answer within 90 s".to_owned()),
    ]
    .into_iter()
    .filter(|_| stopped)
    {
        let kept = Cell::new(None);
        let unremoved = with_its_own_cache(&parent, |cache| {
            used(cache);
            let held = cache.join("held");
            fs::create_dir(&held).unwrap();
            fs::write(held.join("file"), "kept").unwrap();
            kept.set(Some(Shut::at(&held)));
            said.clone()
        });
        // Opened again before anything is judged, so a case that fails
        // here leaves nothing its user can't remove.
        let closed = kept.take().expect("Nix was never asked");
        let held = closed.0.clone();
        drop(closed);
        assert!(
            matches!(
                &unremoved,
                Err(why) if why.contains("its own fetcher cache")
                    && why.contains("couldn't be removed")
                    && said.as_ref().err().is_none_or(|failed| why.contains(failed))
            ),
            "an ask that said {said:?} and whose cache couldn't be removed gave {unremoved:?}"
        );
        assert!(held.join("file").is_file(), "the cache wasn't left");
    }
    fs::remove_dir_all(&parent).unwrap();
}

// On a machine the net has run on the folder is there already, and
// nothing this ask does made it: one open to others is closed to them,
// since whoever can write in it can move an ask's cache aside and put
// one of the same name in its place, and a link or a file there is
// never taken for it, nor is what a link leads to read or swept.
#[test]
fn a_folder_for_the_caches_already_there_is_closed_to_others_and_a_link_refused() {
    let parent = parent("there");
    let open = parent.join("open");
    fs::create_dir(&open).unwrap();
    fs::set_permissions(&open, fs::Permissions::from_mode(0o755)).unwrap();
    let said = with_its_own_cache(&open, |cache| {
        assert_eq!(
            mode(&open),
            0o700,
            "Nix was asked with its cache in a folder open to others than its user"
        );
        used(cache);
        Ok("said".to_owned())
    });
    assert_eq!(
        said,
        Ok("said".to_owned()),
        "an ask whose caches' folder was there, open to others, wasn't answered"
    );
    // What a link leads to holds a leftover the sweep would remove.
    let aside = parent.join("aside");
    fs::create_dir(&aside).unwrap();
    let theirs = left(&aside, "merge-net-prefetch-1-0-1", Duration::from_hours(3));
    let link = parent.join("link");
    symlink(&aside, &link).unwrap();
    let file = parent.join("file");
    fs::write(&file, "").unwrap();
    for at in [&link, &file] {
        let asked = Cell::new(false);
        let refused = with_its_own_cache(at, |_| {
            asked.set(true);
            Ok("said".to_owned())
        });
        assert!(
            matches!(
                &refused,
                Err(why) if why.contains("the folder its fetcher caches are made in")
                    && why.contains("is a link or a file, no folder of merge-net's own")
            ),
            "an ask whose caches' folder was a link or a file at {} gave {refused:?}",
            at.display()
        );
        assert!(
            !asked.get(),
            "Nix was asked with its cache where a link led"
        );
    }
    assert!(
        link.is_symlink() && theirs.is_dir() && fs::read_dir(&aside).unwrap().count() == 1,
        "what a link at the caches' folder leads to was swept or written in"
    );
    fs::remove_dir_all(&parent).unwrap();
}

// The first ask on a machine finds no folder for its caches, nor
// perhaps the state folder it is in. What it makes holds copies of the
// repos pinned, so it is its user's alone; the folders above it aren't
// merge-net's to close, and are made as whatever else makes them does.
#[test]
fn the_folder_caches_are_made_in_is_made_by_the_first_ask_for_its_user_alone() {
    let parent = parent("first");
    let kept = parent.join("state/pin-caches");
    let beside = parent.join("beside");
    fs::create_dir_all(&beside).unwrap();
    for ask in ["the first", "the next"] {
        let said = with_its_own_cache(&kept, |cache| {
            assert_eq!(cache.parent(), Some(kept.as_path()));
            used(cache);
            Ok("said".to_owned())
        });
        assert_eq!(
            said,
            Ok("said".to_owned()),
            "{ask} ask, its caches' folder not made before the first, wasn't answered"
        );
    }
    assert_eq!(
        mode(&kept),
        0o700,
        "the folder caches are made in was open to others than its user"
    );
    assert_eq!(
        mode(&parent.join("state")),
        mode(&beside),
        "the folder above the caches' wasn't made as any other folder is"
    );
    assert_eq!(
        fs::read_dir(&kept).unwrap().count(),
        0,
        "an ask's cache outlived it"
    );
    fs::remove_dir_all(&parent).unwrap();
}

// An ask stopped or asleep past the hour a leftover is given has its
// folder swept by the next ask. It is refused, as it kept no cache it
// can be held to, and told what happened and that asking again cures
// it, not that a folder that is gone couldn't be removed.
#[test]
fn a_cache_gone_before_its_ask_ends_says_it_may_have_been_swept() {
    let parent = parent("gone");
    for said in [
        Ok("said".to_owned()),
        Err("nix didn't answer within 90 s".to_owned()),
    ] {
        let gone = with_its_own_cache(&parent, |cache| {
            fs::remove_dir(cache).unwrap();
            said.clone()
        });
        assert!(
            matches!(
                &gone,
                Err(why) if why.contains("was gone before its ask ended")
                    && why.contains("sweep may have done, as it removes one")
                    && why.contains("ask again")
                    && !why.contains("couldn't be removed")
                    && said.as_ref().err().is_none_or(|failed| why.contains(failed))
            ),
            "an ask that said {said:?} and whose cache was gone at its end gave {gone:?}"
        );
    }
    fs::remove_dir_all(&parent).unwrap();
}

// A folder already at the name, or a link planted there, could hold a
// cache that ties a commit to another source, so it is never taken up.
#[test]
fn a_folder_or_link_already_at_a_caches_name_is_refused_and_left_as_it_was() {
    let parent = parent("planted");
    let planted = parent.join("planted");
    fs::create_dir(&planted).unwrap();
    used(&planted);
    let link = parent.join("link");
    symlink(&planted, &link).unwrap();
    for at in [&planted, &link] {
        let asked = Cell::new(false);
        let refused = in_a_cache_at(at, |_| {
            asked.set(true);
            Ok("said".to_owned())
        });
        assert!(
            matches!(
                &refused,
                Err(why) if why.contains("a fetcher cache of its own couldn't be made")
            ),
            "an ask whose cache's name was taken at {} gave {refused:?}",
            at.display()
        );
        assert!(
            !asked.get(),
            "Nix was asked with a cache that was there before"
        );
        assert!(
            planted.join("nix/fetcher-cache-v4.sqlite").is_file() && link.is_symlink(),
            "what was at a cache's name was removed or followed"
        );
    }
    fs::remove_dir_all(&parent).unwrap();
}

/// A folder under `parent` named `name`, holding a cache, last changed
/// `ago` before now.
fn left(parent: &Path, name: &str, ago: Duration) -> PathBuf {
    let folder = parent.join(name);
    fs::create_dir(&folder).unwrap();
    used(&folder);
    File::open(&folder)
        .unwrap()
        .set_modified(SystemTime::now() - ago)
        .unwrap();
    folder
}

// A `ready` ended while Nix fetches leaves its folder, a copy of the
// pinned repo in it. Each ask downloads now, so that is where a run is
// most often ended, and nothing else would ever remove what it left.
#[test]
fn a_cache_a_killed_ask_left_long_ago_goes_at_the_next_ask_and_nothing_else_does() {
    let parent = parent("swept");
    let hours = Duration::from_hours(3);
    let old = left(&parent, "merge-net-prefetch-1-0-1", hours);
    let young = left(&parent, "merge-net-prefetch-2-0-2", Duration::from_mins(3));
    let other = left(&parent, "merge-net-cache-of-another-name", hours);
    let aside = left(&parent, "aside", hours);
    let link = parent.join("merge-net-prefetch-3-0-3");
    symlink(&aside, &link).unwrap();
    // The link's own time, which std can't set, is made old too, so it
    // is spared for being a link and not for being new.
    let aged = Command::new("touch")
        .args(["-h", "-t", "200001010000"])
        .arg(&link)
        .status();
    let age = fs::symlink_metadata(&link)
        .and_then(|own| own.modified())
        .ok()
        .and_then(|at| at.elapsed().ok());
    assert!(
        aged.is_ok_and(|ended| ended.success()) && age.is_some_and(|ago| ago > hours),
        "the link's own time couldn't be made old"
    );
    let said = with_its_own_cache(&parent, |cache| {
        used(cache);
        Ok("said".to_owned())
    });
    assert_eq!(said, Ok("said".to_owned()));
    assert!(
        !old.exists(),
        "a cache left three hours ago stayed past the next ask"
    );
    assert!(
        young.is_dir(),
        "a cache three minutes old, as an ask beside this one has, was removed"
    );
    assert!(
        other.is_dir() && link.is_symlink() && aside.join("nix").is_dir(),
        "a folder of another name, or a link of a cache's name or what it leads to, was removed"
    );
    fs::remove_dir_all(&parent).unwrap();
}

// A leftover that can't be removed is every later ask's to meet. It
// stops none of them, as each is given a folder of another name, but it
// is a copy of the pinned repo nothing else would ever show, so the
// sweep says where it is and why it stayed. What a try at removing it
// took out of it makes it new again, so it is made old once more for
// the ask's own sweep to meet.
#[test]
fn a_leftover_the_sweep_cant_remove_is_said_and_stops_no_ask() {
    let parent = parent("stuck");
    if !modes_stop_this_user(&parent) {
        fs::remove_dir_all(&parent).unwrap();
        return;
    }
    let hours = Duration::from_hours(3);
    let stuck = left(&parent, "merge-net-prefetch-1-0-1", hours);
    let held = stuck.join("held");
    fs::create_dir(&held).unwrap();
    fs::write(held.join("file"), "kept").unwrap();
    let closed = Shut::at(&held);
    let aged = || {
        File::open(&stuck)
            .unwrap()
            .set_modified(SystemTime::now() - hours)
            .unwrap();
    };
    aged();
    let again = sweep(&parent);
    aged();
    let said = with_its_own_cache(&parent, |cache| {
        used(cache);
        Ok("said".to_owned())
    });
    drop(closed);
    assert_eq!(
        said,
        Ok("said".to_owned()),
        "an ask beside a leftover that couldn't be removed wasn't answered"
    );
    assert!(
        held.join("file").is_file(),
        "the leftover wasn't one the sweep couldn't remove"
    );
    assert_eq!(
        again.removed, 0,
        "a leftover that stayed was counted as gone"
    );
    assert!(
        matches!(
            again.stuck.as_slice(),
            [why] if why.contains(&stuck.display().to_string())
                && why.contains("couldn't be removed")
        ),
        "a leftover the sweep couldn't remove was said as {:?}",
        again.stuck
    );
    fs::remove_dir_all(&parent).unwrap();
}

// A pin ask may be days after the one that was killed, and nothing
// else ages the state folder, so the watch's round sweeps it too and
// counts what went. A state folder no ask has kept a cache in is left
// as it is.
#[test]
fn the_watchs_round_removes_what_a_killed_ask_left_and_counts_it() {
    let state = parent("round");
    assert_eq!(
        swept(&state),
        Swept::default(),
        "a state folder with no caches' folder was said to be swept"
    );
    assert!(
        !state.join("pin-caches").exists(),
        "the watch's round made a folder for caches no ask has made"
    );
    let kept = state.join("pin-caches");
    fs::create_dir(&kept).unwrap();
    let old = left(&kept, "merge-net-prefetch-1-0-1", Duration::from_hours(3));
    let young = left(&kept, "merge-net-prefetch-2-0-2", Duration::from_mins(3));
    assert_eq!(
        swept(&state),
        Swept {
            removed: 1,
            stuck: Vec::new()
        },
        "the watch's round didn't remove the one leftover over an hour old and count it"
    );
    assert!(
        !old.exists() && young.is_dir(),
        "the watch's round left an old cache or removed a young one"
    );
    // A link where the caches' folder would be leads to another's.
    let linked = parent("round-linked");
    let old = left(&kept, "merge-net-prefetch-3-0-3", Duration::from_hours(3));
    symlink(&kept, linked.join("pin-caches")).unwrap();
    assert_eq!(
        swept(&linked),
        Swept::default(),
        "the watch's round swept what a link at the caches' folder leads to"
    );
    assert!(old.is_dir(), "what a link leads to was swept");
    fs::remove_dir_all(&linked).unwrap();
    fs::remove_dir_all(&state).unwrap();
}

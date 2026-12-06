//! That Nix's prefetch is asked with a fetcher cache of its own. On 6
//! December nix 2.35.6 was shown to give, for a commit, the hash of
//! another source: a lock naming the commit with that source's hash had
//! been evaluated, which ties the two in the user's fetcher cache, and
//! every prefetch after gave the tie, `--refresh` or not. Asked with an
//! empty folder for its cache it fetched the commit and gave its own,
//! unless `NIX_CACHE_HOME` named the user's, which Nix reads first: then
//! it gave the tie and left the folder empty.

use std::cell::Cell;
use std::ffi::OsStr;
use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::PathBuf;

use super::*;

/// An empty folder of `name`'s own to make caches under.
fn parent(name: &str) -> PathBuf {
    let parent = env::temp_dir().join(format!("merge-net-cache-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&parent);
    fs::create_dir_all(&parent).unwrap();
    parent
}

/// What Nix leaves in its cache on every prefetch, written as it does.
fn used(cache: &Path) {
    fs::create_dir(cache.join("nix")).unwrap();
    fs::write(cache.join("nix/fetcher-cache-v4.sqlite"), "tied").unwrap();
}

/// The variables `command` sets or drops for its child, in their order.
fn envs(command: &Command) -> Vec<(&OsStr, Option<&OsStr>)> {
    command.get_envs().collect()
}

#[test]
fn nix_is_asked_with_the_fetcher_cache_its_given_and_no_other() {
    let cache = Path::new("/a/cache/of/its/own");
    let asked = prefetch(MYCELIUM, B, Duration::from_secs(90), cache);
    let args: Vec<&OsStr> = asked.get_args().collect();
    let flake = format!("github:{MYCELIUM}/{B}");
    // No registry is fetched for a ref that names its repo: with an
    // empty cache Nix would otherwise ask another host for one each time.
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

// The one place the folder made meets the command run: undone, every
// other case here would pass with Nix asked from the user's cache.
#[test]
fn the_command_nix_is_run_as_carries_the_folder_made_for_that_ask() {
    let parent = parent("joined");
    let seen = Cell::new(None);
    let said = asked_afresh(&parent, MYCELIUM, B, Duration::from_secs(90), |command| {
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
            Some(OsStr::new(format!("github:{MYCELIUM}/{B}").as_str())),
            "Nix was asked for another commit"
        );
        used(&cache);
        seen.set(Some(cache));
        Ok("said".to_owned())
    });
    assert_eq!(said, Ok("said".to_owned()), "what Nix said wasn't given");
    let cache = seen.take().expect("Nix was never run");
    assert!(!cache.exists(), "the cache made for Nix outlived the ask");
    fs::remove_dir_all(&parent).unwrap();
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

// Nix writes its fetcher cache on every prefetch, so a folder it left
// empty is one it never read: it kept its cache elsewhere, by a variable
// it reads first or one a later Nix names, and answered from there.
#[test]
fn an_answer_that_left_its_cache_empty_is_refused() {
    let parent = parent("unused");
    let unused = with_its_own_cache(&parent, |_| Ok("said".to_owned()));
    assert!(
        matches!(
            &unused,
            Err(why) if why.contains("Nix answered without using the cache made for it")
        ),
        "an answer Nix gave with its cache left empty was given as {unused:?}"
    );
    assert_eq!(
        fs::read_dir(&parent).unwrap().count(),
        0,
        "a cache Nix left empty outlived its ask"
    );
    fs::remove_dir_all(&parent).unwrap();
}

// Without a cache of its own the answer may be the user's cache's, so
// there is none: nothing is asked, and an answer got isn't given.
#[test]
fn a_cache_that_cant_be_made_or_removed_is_a_refusal_that_says_why() {
    let parent = parent("refused");
    let asked = Cell::new(false);
    let unmade = with_its_own_cache(&parent.join("missing"), |_| {
        asked.set(true);
        Ok("said".to_owned())
    });
    assert!(
        matches!(&unmade, Err(why) if why.contains("a fetcher cache of its own couldn't be made")),
        "an ask whose cache couldn't be made gave {unmade:?}"
    );
    assert!(!asked.get(), "Nix was asked with no cache of its own");
    let unremoved = with_its_own_cache(&parent, |cache| {
        fs::remove_dir(cache).unwrap();
        Ok("said".to_owned())
    });
    assert!(
        matches!(
            &unremoved,
            Err(why) if why.contains("its own fetcher cache") && why.contains("couldn't be removed")
        ),
        "an ask whose cache couldn't be removed gave {unremoved:?}"
    );
    // An ask that failed says so, and that its cache was left, both.
    let neither = with_its_own_cache(&parent, |cache| {
        fs::remove_dir(cache).unwrap();
        Err("nix didn't answer within 90 s".to_owned())
    });
    assert!(
        matches!(
            &neither,
            Err(why) if why.contains("didn't answer within 90 s")
                && why.contains("couldn't be removed")
        ),
        "an ask that failed and whose cache couldn't be removed gave {neither:?}"
    );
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

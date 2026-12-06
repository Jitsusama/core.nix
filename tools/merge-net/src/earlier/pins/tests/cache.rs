//! That Nix's prefetch is asked with a fetcher cache of its own. On 6
//! December nix 2.35.6 was shown to give, for a commit, the hash of
//! another source: a lock naming the commit with that source's hash had
//! been evaluated, which ties the two in the user's fetcher cache, and
//! every prefetch after gave the tie, `--refresh` or not. Asked with an
//! empty folder for its cache it fetched the commit and gave its own.

use std::cell::Cell;
use std::ffi::OsStr;
use std::fs;
use std::path::PathBuf;

use super::*;

/// An empty folder of `name`'s own to make caches under.
fn parent(name: &str) -> PathBuf {
    let parent = env::temp_dir().join(format!("merge-net-cache-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&parent);
    fs::create_dir_all(&parent).unwrap();
    parent
}

#[test]
fn nix_is_asked_with_the_fetcher_cache_its_given() {
    let cache = Path::new("/a/cache/of/its/own");
    let asked = prefetch(MYCELIUM, B, Duration::from_secs(90), cache);
    let args: Vec<&OsStr> = asked.get_args().collect();
    let flake = format!("github:{MYCELIUM}/{B}");
    assert_eq!(
        args,
        ["90", "nix", "flake", "prefetch", "--json", flake.as_str()],
        "Nix's prefetch was asked otherwise"
    );
    let envs: Vec<(&OsStr, Option<&OsStr>)> = asked.get_envs().collect();
    assert_eq!(
        envs,
        [(OsStr::new("XDG_CACHE_HOME"), Some(cache.as_os_str()))],
        "Nix's prefetch wasn't given the cache made for it, so it would answer from the \
         user's, which a lock evaluated here can have tied to another source"
    );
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
            fs::create_dir(cache.join("nix")).unwrap();
            fs::write(cache.join("nix/fetcher-cache-v4.sqlite"), "tied").unwrap();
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
    fs::remove_dir_all(&parent).unwrap();
}

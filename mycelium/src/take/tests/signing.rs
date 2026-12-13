//! A build of mycelium is taken only where a key the node was given
//! signed it: a key nix trusts for what a build needs, a public
//! cache's among them, signs no build the node would run as itself.

use super::*;

/// The key a test's node was given, as nix writes one.
pub(super) const KEY: &str = "house-1:a2V5";

/// What nix is asked of `path` alone: whether the node's one key signed
/// it, with no key trusted for being the machine's own to sign by,
/// which its stand-in writes as the empty word it is.
pub(super) fn asked_by_key(path: &Path) -> String {
    format!(
        "nix store verify --sigs-needed 1 --option trusted-public-keys {KEY} --option \
         secret-key-files  {}",
        path.display()
    )
}

#[tokio::test]
async fn a_build_signed_by_another_key_nix_trusts_isnt_taken_as_mycelium() {
    let tern = stood();
    let path = tern.build("jjj-stranger-mycelium", true);
    assert_eq!(
        here(&tern.given, &mycelium_at(&path)).await,
        Err(format!(
            "nix couldn't find a signature of house-1 on {0}: error: path '{0}' is untrusted",
            path.display()
        )),
        "nix's own words say why"
    );
    assert_eq!(
        tern.asked_of_nix(),
        [
            format!(
                "nix-store --add-root {} --realise {}",
                tern.given.links.join("mycelium.fetched").display(),
                path.display()
            ),
            asked_by_key(&path),
        ],
        "the build alone is asked of the node's own key alone, before what it needs is \
         asked of every key nix trusts"
    );
    assert_eq!(tern.linked(), None, "no link is pointed");
    assert_eq!(tern.restarts.load(Ordering::SeqCst), 0);
}

// What the keys are for: nix is asked of a build alone with each key
// the node was given trusted and no other, so a build any one of them
// signed is taken, and one none of them signed is refused in words
// naming them all.
#[tokio::test]
async fn a_take_tells_nix_every_key_its_node_was_given_and_no_other() {
    let mut tern = stood();
    tern.given.keys.push("one-1:a2V5".to_owned());
    let path = tern.build("jjj-stranger-mycelium", true);
    assert_eq!(
        here(&tern.given, &mycelium_at(&path)).await,
        Err(format!(
            "nix couldn't find a signature of house-1 or one-1 on {0}: error: path '{0}' is \
             untrusted",
            path.display()
        )),
        "the refusal names each key the build could have been signed by"
    );
    let asked = format!(
        "nix store verify --sigs-needed 1 --option trusted-public-keys {KEY} one-1:a2V5 \
         --option secret-key-files  {}",
        path.display()
    );
    assert_eq!(
        tern.asked_of_nix().last(),
        Some(&asked),
        "nix is told to trust the node's keys and no other"
    );
}

#[tokio::test]
async fn a_node_given_no_key_takes_no_mycelium() {
    let mut tern = stood();
    tern.given.keys = Vec::new();
    let path = tern.build("kkk-mycelium", true);
    assert_eq!(
        here(&tern.given, &mycelium_at(&path)).await,
        Err(format!(
            "this node was given no key a build of mycelium must be signed by, as `mycelium \
             node --take-key` gives it one, so {} isn't taken",
            path.display()
        ))
    );
    assert_eq!(tern.asked_of_nix(), [""; 0], "nix is asked nothing");
    assert_eq!(tern.linked(), None, "no link is pointed");
}

#[test]
fn a_key_is_one_name_a_colon_and_the_key_as_nix_writes_it() {
    assert_eq!(key("house-1:a2V5"), Ok("house-1:a2V5".to_owned()));
    assert_eq!(
        key("cache.example.org-1:a2V5+/Zm9v="),
        Ok("cache.example.org-1:a2V5+/Zm9v=".to_owned())
    );
    for other in [
        "",
        "house-1",
        ":a2V5",
        "house-1:",
        // Nix would read two keys, and trust either.
        "house-1:a2V5 other-1:a2V5",
        "house-1:a2 V5",
        "ho use:a2V5",
        "house-1:a2V5\n",
        "house-1:a2V5:a2V5",
    ] {
        assert_eq!(
            key(other),
            Err(format!(
                "{other:?} is no key as nix writes one: a name, a colon and the key itself, \
                 and nothing else"
            )),
            "{other:?}"
        );
    }
}

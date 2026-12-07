//! The keeps a machine's configuration declares, beside those made by hand.

use disk_guard::config::Config;
use disk_guard::keeps::{declare, keep, load, unkeep};
use std::collections::BTreeMap;
use std::fs;

#[test]
fn a_declared_keep_follows_the_configuration_and_leaves_a_hand_keep_be() {
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().join("state");
    let (image, photos) = (dir.path().join("image"), dir.path().join("photos"));
    fs::create_dir_all(&image).unwrap();
    fs::create_dir_all(&photos).unwrap();
    let (image, photos) = (
        image.canonicalize().unwrap(),
        photos.canonicalize().unwrap(),
    );
    fs::create_dir_all(&state).unwrap();
    keep(&state, &photos, "the only copies", 1.0).unwrap();
    let declared = BTreeMap::from([
        (image.clone(), "the restore image".to_owned()),
        (photos.clone(), "what the machine says".to_owned()),
    ]);
    declare(&state, &declared, 2.0).unwrap();
    let keeps = load(&state).unwrap();
    assert_eq!(
        (keeps[&image].reason.as_str(), keeps[&image].declared),
        ("the restore image", true),
        "the configuration's keep is written"
    );
    assert_eq!(
        (keeps[&photos].reason.as_str(), keeps[&photos].declared),
        ("the only copies", false),
        "Joel's own reason stands"
    );
    let refused = unkeep(&state, &image).unwrap_err();
    assert!(
        refused.to_string().contains("configuration keeps it"),
        "{refused}"
    );
    declare(&state, &BTreeMap::new(), 3.0).unwrap();
    let keeps = load(&state).unwrap();
    assert!(!keeps.contains_key(&image), "named no longer, it goes");
    assert!(
        keeps.contains_key(&photos),
        "a hand keep never goes with it"
    );
}

// A folder named in another encoding was refused by `keeps FOLDER add`
// and by `clear FOLDER`, each naming serde's reason and neither the
// folder: the two things a person does about a holder so named.
#[test]
fn a_folder_whose_name_isnt_utf8_is_kept_and_asked_cleared_by_its_name() {
    use disk_guard::clears::{ask, asked};
    use disk_guard::keeps::covering;
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().join("state");
    fs::create_dir_all(&state).unwrap();
    let (odd, plain) = (crate::odd(b"/home/u/caf\xe9"), dir.path().join("plain"));
    keep(&state, &plain, "mine", 1.0).unwrap();
    keep(&state, &odd, "the only copies", 2.0)
        .unwrap_or_else(|error| panic!("the keep was refused: {error}"));
    let keeps = load(&state).unwrap();
    assert_eq!(
        (
            covering(&keeps, &odd.join("deep/file")).map(|keep| keep.reason.as_str()),
            covering(&keeps, &plain).map(|keep| keep.reason.as_str()),
            covering(&keeps, &crate::odd(b"/home/u/caf\xe8")),
        ),
        (Some("the only copies"), Some("mine"), None),
        "a keep wasn't found again by its folder, or covered a sibling read alike"
    );
    assert!(unkeep(&state, &odd).unwrap(), "its keep wasn't let go");
    ask(&state, &odd, 3.0).unwrap_or_else(|error| panic!("the ask was refused: {error}"));
    let asks: Vec<_> = asked(&state)
        .unwrap()
        .into_iter()
        .map(|(_, ask)| ask.path)
        .collect();
    assert_eq!(
        asks,
        [odd],
        "the ask didn't name the folder it was made for"
    );
}

#[test]
fn a_declared_keep_needs_a_plain_path_and_a_reason() {
    let base = r#"{ "version": 1, "scope": "user", "sources": {}, "keep": "#;
    for (kept, refusal) in [
        (
            r#"{ "backups": "the restore image" }"#,
            "not a plain absolute path",
        ),
        (r#"{ "/home/u/backups": " " }"#, "kept without a reason"),
    ] {
        let refused = Config::parse(&format!("{base}{kept} }}")).unwrap_err();
        assert!(refused.contains(refusal), "{refused}");
    }
}

/// What clearing a folder would take from is every keep on it, around
/// it or inside it, in the order of their names, and none beside it: a
/// command held off names the first, and one that leaves some of its
/// folder alone is held by the first outside that.
#[test]
fn a_folder_touches_the_keeps_on_it_around_it_and_inside_it() {
    use disk_guard::keeps::{Keep, Keeps, touching};
    use std::path::Path;
    let keeps: Keeps = ["/a", "/a/b/c", "/a/b/d", "/a/e", "/a/bb"]
        .into_iter()
        .map(|kept| {
            let keep = Keep {
                reason: "the only copies".to_owned(),
                at: 0.0,
                declared: false,
            };
            (kept.into(), keep)
        })
        .collect();
    let touched =
        |path: &'static str| -> Vec<&Path> { touching(&keeps, Path::new(path)).collect() };
    let paths = |kept: &[&'static str]| -> Vec<&'static Path> {
        kept.iter().map(|kept| Path::new(*kept)).collect()
    };
    assert_eq!(
        (
            touched("/a/b"),
            touched("/a/b/c"),
            touched("/a/b/c/deep"),
            touched("/f")
        ),
        (
            paths(&["/a", "/a/b/c", "/a/b/d"]),
            paths(&["/a", "/a/b/c"]),
            paths(&["/a", "/a/b/c"]),
            paths(&[])
        ),
        "a folder was said to take from a keep beside it, or not from one on, around or \
         inside it"
    );
}

//! A sprout into a place by a name no manifest says. A zone's path
//! that holds zones, or that stands as a folder in the one checkout
//! naming zones, begins there; and a name that names no place is told
//! the places near it, in its words and as a list, and never a command.

use super::*;

/// Where the manifest of the checkout at [`BASIN`] is kept.
const MANIFEST: &str = "/home/kestrel/basin/trees/root/src/.meta/manifest.json";

/// Four zones, two of them wrens and two of them trees of the world,
/// for a name to be near.
const WRENS_AND_TREES: [&str; 4] = [
    "//areas/kit/wren",
    "//areas/tools/wren",
    "//system/scm/worldtree",
    "//system/scm/worldtrees",
];

/// A manifest naming `zones`, each saying nothing of itself.
fn manifest(zones: &[&str]) -> String {
    let named = zones
        .iter()
        .map(|zone| ((*zone).to_owned(), serde_json::json!({})));
    serde_json::Value::Object(named.collect()).to_string()
}

/// A home whose one checkout, the trunk's tree at [`BASIN`] of a bare
/// repository, names `zones` in its manifest and has a folder at each
/// of `standing`, a path from its top.
fn basin(zones: &[&str], standing: &[&str]) -> Held {
    let mut folders = vec![
        "/home/kestrel/basin".to_owned(),
        "/home/kestrel/basin/git".to_owned(),
        BASIN.to_owned(),
    ];
    folders.extend(standing.iter().map(|path| format!("{BASIN}/{path}")));
    let folders: Vec<&str> = folders.iter().map(String::as_str).collect();
    Held::of(&folders, &[BASIN])
        .bare("/home/kestrel/basin/git", BASIN)
        .holding(MANIFEST, &manifest(zones))
}

/// Where a sprout asked into `place` from home begins on `disk`, or
/// its refusal.
fn into(disk: &Held, place: &str) -> Result<Begins, Refusal> {
    let home = Path::new("/home/kestrel");
    begins(asked(Some(Path::new(place)), home), &words("x"), disk)
}

/// Where a sprout asked into `place` on `disk` begins, which it must.
fn begun(disk: &Held, place: &str) -> Begins {
    into(disk, place).unwrap_or_else(|refused| panic!("{place} begins there: {refused:?}"))
}

/// The refusal of a sprout asked into `place` on `disk`, which must
/// name no place there: its words, and the list it carries.
fn refused(disk: &Held, place: &str) -> (String, Vec<String>) {
    let Err(refused) = into(disk, place) else {
        panic!("{place} names no place there, so it is refused");
    };
    assert_eq!(
        refused.code,
        Code::NoSuchPlace,
        "{place} is refused as naming no place"
    );
    (refused.why, refused.nearest)
}

// What stays refused, so no work begins where nobody meant: a path
// in a checkout that names no zone, since a path from the top names
// a place only where a manifest names places so; one that stands in
// two checkouts naming zones, since which was meant can't be told;
// and a last step cut short, which is no path zones lie under.
#[test]
fn a_zones_path_no_one_checkout_of_zones_has_names_no_place() {
    let plain = Held::of(
        &[
            "/home/kestrel/src",
            "/home/kestrel/src/skiff",
            "/home/kestrel/src/skiff/docs",
        ],
        &["/home/kestrel/src/skiff"],
    );
    let two = Held::of(
        &[
            "/home/kestrel/src",
            "/home/kestrel/src/skiff",
            "/home/kestrel/src/skiff/docs",
            "/home/kestrel/src/tern",
            "/home/kestrel/src/tern/docs",
        ],
        &["/home/kestrel/src/skiff", "/home/kestrel/src/tern"],
    )
    .holding(
        "/home/kestrel/src/skiff/.meta/manifest.json",
        &manifest(&["//system/reef"]),
    )
    .holding(
        "/home/kestrel/src/tern/.meta/manifest.json",
        &manifest(&["//areas/reef"]),
    );
    let short = basin(&["//areas/incubating/aquifer/api"], &[]);
    for (disk, place, why) in [
        (&plain, "//docs", "its checkout names no zone"),
        (&two, "//docs", "two checkouts naming zones have it"),
        (&short, "//areas/incubating/aqui", "no zone lies under it"),
    ] {
        let refused = into(disk, place).err().map(|refused| refused.code);
        assert_eq!(
            refused,
            Some(Code::NoSuchPlace),
            "{place} is refused as naming no place where {why}"
        );
    }
}

// What is near stops somewhere, or every name would be offered some
// other: a last step of fewer than four letters is held in too many
// names to be near the ones that hold it, two edits make most short
// names of each other, and three make any.
#[test]
fn a_name_past_the_bound_from_every_place_is_told_no_place() {
    let disk = basin(&WRENS_AND_TREES, &[]);
    for (place, why) in [
        ("//gone/ree", "three letters, which worldtree holds"),
        ("//gone/wr", "two edits from wren, a name of four letters"),
        ("//gone/wxyn", "two edits from wren, both of four letters"),
        ("//system/scm/wurldtriy", "three edits from worldtree"),
        ("//gone/far", "near nothing"),
    ] {
        let (_, nearest) = refused(&disk, place);
        assert_eq!(
            nearest,
            Vec::<String>::new(),
            "{place} is told no place: {why}"
        );
    }
}

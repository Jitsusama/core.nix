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

// A path from a checkout's top that holds zones is where their work
// lies, though no manifest names the path itself. Refused, its asker
// was offered zones elsewhere that end as it does, and found the
// folder by hand. It begins as a zone does: in the folder where one
// stands at it; and where none does, at its checkout's top, its path
// kept for a rule that moves the work out.
#[test]
fn a_zones_path_that_holds_zones_begins_there_as_a_zone_does() {
    let zones = [
        "//areas/incubating/aquifer/api",
        "//areas/incubating/aquifer/cli",
        "//areas/tools/aquifer",
    ];
    let place = "//areas/incubating/aquifer";
    let within = Path::new("areas/incubating/aquifer");

    let began = begun(&basin(&zones, &["areas/incubating/aquifer"]), place);
    assert_eq!(
        began.folder,
        Path::new(BASIN).join(within),
        "it begins in the folder standing at the path"
    );
    assert_eq!(
        (&began.note, &began.out, &began.took),
        (&None, &None, &None),
        "as asked: its session told nothing, no path kept and no place taken for it"
    );

    let began = begun(&basin(&zones, &[]), place);
    assert_eq!(
        began.folder,
        Path::new(BASIN),
        "not checked out, it begins at its checkout's top"
    );
    assert_eq!(
        began.out.as_deref(),
        Some(within),
        "its path from the top kept, for a rule that moves the work out"
    );
    let told = began.note.unwrap_or_default();
    assert!(
        told.contains("//areas/incubating/aquifer, which isn't checked out in"),
        "and its session is told why it begins at the top: {told}"
    );
}

// A zone's path is a path from a checkout's top, so one that stands
// as a folder in the one checkout naming zones is the place meant,
// whatever that manifest lists; and it is that folder, never another
// place that happens to end as it does.
#[test]
fn a_zones_path_standing_in_the_one_checkout_naming_zones_begins_in_that_folder() {
    let disk = basin(&["//areas/tools/wren"], &["docs", "system/tools/wren"]);
    for (place, stands) in [
        ("//docs", "docs"),
        ("//system/tools/wren", "system/tools/wren"),
    ] {
        let began = begun(&disk, place);
        assert_eq!(
            began.folder,
            Path::new(BASIN).join(stands),
            "{place} begins in the folder standing at it"
        );
        assert_eq!(
            began.took, None,
            "{place} is the place asked, so none is said to be taken for it"
        );
    }
}

// A name whose last step no place's is was answered with a command
// listing every place, for its asker to search. The node names the
// near ones itself: those whose last step holds the one asked or is
// held in it, however many letters apart and whatever their case,
// the fewest apart alone, and only those under the steps said before
// it where any is.
#[test]
fn a_name_no_place_ends_as_is_told_those_whose_last_step_holds_it_or_is_held() {
    let disk = basin(&WRENS_AND_TREES, &[]);
    for (place, near) in [
        ("//system/scm/modworldtree", vec!["//system/scm/worldtree"]),
        ("ModWorldTree", vec!["//system/scm/worldtree"]),
        ("//gone/world", vec!["//system/scm/worldtree"]),
        ("//gone/worldtrees-kit", vec!["//system/scm/worldtrees"]),
        ("//areas/tools/wrens", vec!["//areas/tools/wren"]),
        (
            "//gone/wrens",
            vec!["//areas/kit/wren", "//areas/tools/wren"],
        ),
        (
            "//gone/Wren",
            vec!["//areas/kit/wren", "//areas/tools/wren"],
        ),
        (
            "//gone/wren-kit",
            vec!["//areas/kit/wren", "//areas/tools/wren"],
        ),
    ] {
        let (_, nearest) = refused(&disk, place);
        assert_eq!(
            nearest, near,
            "{place} is told the places nearest it by its last step"
        );
    }
}

// A slip of the hand is near too, where neither last step holds the
// other: a place within two edits of the name's last step, and
// within one where either has fewer than five letters, the fewest
// edits away alone. One measure ranks both kinds, so a place a
// letter longer and one a letter changed are both told.
#[test]
fn a_name_an_edit_or_two_from_a_places_last_step_is_told_that_place() {
    let disk = basin(&WRENS_AND_TREES, &[]);
    for (place, near) in [
        ("//system/scm/wroldtree", vec!["//system/scm/worldtree"]),
        ("//system/scm/worldtrea", vec!["//system/scm/worldtree"]),
        ("//gone/wre", vec!["//areas/kit/wren", "//areas/tools/wren"]),
        (
            "//gone/worldtreez",
            vec!["//system/scm/worldtree", "//system/scm/worldtrees"],
        ),
    ] {
        let (_, nearest) = refused(&disk, place);
        assert_eq!(
            nearest, near,
            "{place} is told the places the fewest edits from its last step"
        );
    }
    let (_, nearest) = refused(&basin(&["//areas/kit/heron"], &[]), "//gone/herno");
    assert_eq!(
        nearest,
        ["//areas/kit/heron"],
        "five letters are not short, so a name two edits from heron is told it"
    );
}

// The person is handed no command to run: each arm of the refusal
// ends on the names to pick from, or on there being none near.
#[test]
fn a_refusal_of_a_name_that_names_no_place_ends_on_names_and_never_on_a_command() {
    let disk = basin(&WRENS_AND_TREES, &[]);
    for (place, wanted) in [
        (
            "//gone/far",
            "no checkout or zone here is named //gone/far, and none here is named near it",
        ),
        (
            "//system/scm/modworldtree",
            "no checkout or zone here is named //system/scm/modworldtree: the nearest is \
             //system/scm/worldtree",
        ),
        (
            "//gone/wrens",
            "no checkout or zone here is named //gone/wrens; the nearest are \
             //areas/kit/wren, //areas/tools/wren, so say which",
        ),
        (
            "//gone/wren",
            "no checkout or zone here is named //gone/wren, and several end as it does, so \
             say which: //areas/kit/wren, //areas/tools/wren",
        ),
    ] {
        let (why, _) = refused(&disk, place);
        assert_eq!(why, wanted, "{place} is refused in these words whole");
    }
}

// One plain name that several places share was refused naming them
// in its words alone, so a surface that offers names to pick from
// had a sentence to take apart. It lists them beside its words, as
// the refusal of a name that names none does.
#[test]
fn a_name_several_places_share_lists_them_beside_its_words() {
    let Err(refused) = named("reef") else {
        panic!("reef names two zones, so it is refused");
    };
    assert_eq!(
        refused.code,
        Code::SeveralPlaces,
        "reef is refused as naming several places"
    );
    assert_eq!(
        refused.nearest,
        ["//areas/reef", "//system/reef"],
        "each place it names is listed, by its whole name"
    );
}

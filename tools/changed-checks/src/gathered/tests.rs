use super::*;
use crate::reads::Touched;

#[test]
fn code_keeps_what_a_string_interpolates_and_nothing_a_comment_says() {
    let text = "a = \"x ../.. ${./b.sh} y\"; # ../c\nd = ''\n  ''${./e} ${../f}\n'';\n/* ./g */ h";

    assert_eq!(
        code(text),
        "a =  ${./b.sh}  ; \nd =  ${../f}  ;\n h",
        "a string's text, an escaped interpolation or a comment was kept as code"
    );
}

/// Each path `paths` finds in a file's `text`, as written.
fn written(text: &str) -> Vec<String> {
    paths(&code(text))
        .into_iter()
        .map(|named| named.path)
        .collect()
}

#[test]
fn paths_are_the_literals_that_copy_or_read() {
    let text = "src = ../..; f = ./x.nix; g = lib.fileset.toSource {\n  root = ../.;\n  \
                fileset = ./.;\n}; h = lib.path.removePrefix ./. file; i = a./b; \
                j = ./${name}.nix;";

    assert_eq!(
        written(text),
        ["../..", "./x.nix", "./.", "./"],
        "a fileset's root, a path taken from, or a name with a slash counted as a path"
    );
}

#[test]
fn a_folder_filtered_for_files_of_another_kind_than_nix_names_none() {
    let text = "a = lib.fileset.fileFilter (file: file.hasExt \"qml\") ../.; \
                b = fileFilter (f: f.hasExt \"nix\") ../y; \
                c = fileFilter (f: g.hasExt \"qml\") ../z; \
                d = fileFilter (f: f.hasExt \"q${x}\") ../w; e = toString ../.;";

    assert_eq!(
        written(text),
        ["../y", "../z", "../w", "../."],
        "a folder filtered for QML counted, or one filtered for Nix, for another's \
         kind, for a kind said by interpolation or used otherwise did not"
    );
}

#[test]
fn a_path_after_any_text_is_found() {
    let text = format!("a = [ {} ]; b = ../x;", "é ".repeat(300));

    assert_eq!(
        written(&text),
        ["../x"],
        "a path after other letters went unseen"
    );
}

#[test]
fn a_path_resolves_from_its_folder_and_never_above_the_root() {
    assert_eq!(
        resolved("modules/x", "../..").as_deref(),
        Some(""),
        "../.. from modules/x"
    );
    assert_eq!(
        resolved("modules/x", "./checks.nix").as_deref(),
        Some("modules/x/checks.nix"),
        "a file beside it"
    );
    assert_eq!(
        resolved("modules/x", "../y/.").as_deref(),
        Some("modules/y"),
        "a sibling"
    );
    assert_eq!(resolved("", "../x"), None, "a path above the root");
}

#[test]
fn the_whole_source_is_used_as_a_path_or_for_the_outputs_holding_every_check() {
    for text in [
        "\"${self}/x\"",
        "src = self;",
        "core + \"/x\"",
        "toString self",
        "self.outPath",
        "lib.attrNames self.checks.x86_64-linux",
        "core.legacyPackages.x",
        "self.${system}",
    ] {
        assert!(
            takes_whole(&code(text), false),
            "{text} uses the source or every check"
        );
    }
    for text in ["\"${self}/x\"", "src = self;", "self.outPath"] {
        assert!(
            takes_whole(&code(text), true),
            "{text} uses the source in a file making the outputs"
        );
    }
    for text in [
        "self.checks.${system}",
        "self.legacyPackages.x",
        "self.${system}",
    ] {
        assert!(
            !takes_whole(&code(text), true),
            "{text} makes another output in a file making them"
        );
    }
    for text in [
        "core = self;",
        "self.nixosModules.x",
        "self.checksum",
        "{ self, ... }:",
        "itself",
        "inherit core;",
    ] {
        assert!(
            !takes_whole(&code(text), false),
            "{text} uses no path of the source"
        );
    }
}

/// A source whose files are `written`, each with its text, in a folder of
/// its own named for `test`.
fn source(test: &str, written: &[(&str, &str)]) -> std::path::PathBuf {
    let folder = std::env::temp_dir().join(format!("gathered-{}-{test}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    for (file, text) in written {
        let path = folder.join(file);
        fs::create_dir_all(path.parent().expect("a folder")).expect("made");
        fs::write(path, text).expect("written");
    }
    folder
}

/// The files each check of the tests reads, every gathered file among them.
const READ: [&str; 4] = ["flake.nix", "checks.nix", "x/checks.nix", "y/checks.nix"];

/// What each of the checks `files` names read, each of `read`, narrowed
/// from the source `at`.
fn narrowed(at: &Path, files: &[(&str, &str)], read: &[&str]) -> BTreeMap<String, Vec<String>> {
    let files: BTreeMap<String, String> = files
        .iter()
        .map(|(name, file)| ((*name).to_owned(), (*file).to_owned()))
        .collect();
    let read: BTreeSet<String> = read.iter().map(|file| (*file).to_owned()).collect();
    let mut each: BTreeMap<&str, Reads> = files
        .keys()
        .map(|name| {
            let reads = Reads {
                read: read.clone(),
                ..Reads::default()
            };
            (name.as_str(), reads)
        })
        .collect();
    narrow(at, &files, &mut each);
    each.into_iter()
        .map(|(name, reads)| (name.to_owned(), reads.read.into_iter().collect()))
        .collect()
}

#[test]
fn a_file_a_gathered_one_imports_for_every_check_is_kept_only_by_its_own() {
    // modules/quickshell/checks.nix imports 39 files of its checks, which
    // every check then read, so a change to one reached all 882.
    let at = source(
        "sub-gathered",
        &[
            ("flake.nix", "{ }"),
            (
                "checks.nix",
                "given = import ./given.nix; folders = [ ./x/checks.nix ./q/checks.nix ];",
            ),
            ("given.nix", "{ }"),
            ("x/checks.nix", "{ }: { a = 1; }"),
            ("q/checks.nix", "{ }: map import [ ./one.nix ./two.nix ]"),
            ("q/one.nix", "{ q = 1; }"),
            ("q/two.nix", "{ r = 1; }"),
        ],
    );
    let read = [
        "checks.nix",
        "flake.nix",
        "given.nix",
        "q/checks.nix",
        "q/one.nix",
        "q/two.nix",
        "x/checks.nix",
    ];

    let each = narrowed(&at, &[("a", "x/checks.nix"), ("q", "q/checks.nix")], &read);

    let _ = fs::remove_dir_all(&at);
    assert_eq!(
        each["a"],
        ["checks.nix", "flake.nix", "given.nix", "x/checks.nix"],
        "a kept a file only another folder's checks import, or lost one checks.nix does"
    );
    assert_eq!(
        each["q"],
        [
            "checks.nix",
            "flake.nix",
            "given.nix",
            "q/checks.nix",
            "q/one.nix",
            "q/two.nix"
        ],
        "q lost a file its own checks import"
    );
}

#[test]
fn a_check_a_folders_own_file_gives_keeps_only_that_place_and_what_it_names() {
    // modules/quickshell/checks.nix gathers 39 files under checks/, each a
    // place's checks, and from 13 November a change to any of them reached
    // all 338 of quickshell's, since the flake said only the folder's file.
    let at = source(
        "places",
        &[
            ("flake.nix", "{ }"),
            ("checks.nix", "folders = [ ./x/checks.nix ./q/checks.nix ];"),
            ("x/checks.nix", "{ }: { a = 1; }"),
            (
                "q/checks.nix",
                "{ }: let given = import ./checks/helpers.nix; in map (file: import file given) \
                 [ ./checks/one.nix ./checks/two.nix ./checks/three.nix ]",
            ),
            ("q/checks/helpers.nix", "{ }"),
            ("q/checks/one.nix", "{ }: { o = 1; }"),
            ("q/checks/two.nix", "{ }: { t = import ./one.nix; }"),
            (
                "q/checks/three.nix",
                "{ }: { h = builtins.readFile ../../w/place.qml; }",
            ),
        ],
    );
    let read = [
        "checks.nix",
        "flake.nix",
        "q/checks.nix",
        "q/checks/helpers.nix",
        "q/checks/one.nix",
        "q/checks/three.nix",
        "q/checks/two.nix",
        "w/place.qml",
        "x/checks.nix",
    ];
    let files = [
        ("a", "x/checks.nix"),
        ("o", "q/checks/one.nix"),
        ("t", "q/checks/two.nix"),
        ("h", "q/checks/three.nix"),
    ];

    let each = narrowed(&at, &files, &read);

    let _ = fs::remove_dir_all(&at);
    assert_eq!(
        each["a"],
        ["checks.nix", "flake.nix", "w/place.qml", "x/checks.nix"],
        "a kept another folder's gathering, what it gives or what it imports for all"
    );
    let place = [
        "checks.nix",
        "flake.nix",
        "q/checks.nix",
        "q/checks/helpers.nix",
    ];
    let with = |these: &[&str]| {
        let mut all: Vec<String> = place
            .iter()
            .chain(these)
            .map(|it| (*it).to_owned())
            .collect();
        all.sort();
        all
    };
    assert_eq!(
        each["o"],
        with(&["q/checks/one.nix", "w/place.qml"]),
        "o kept a place's file it doesn't name, or lost its own, its gathering or what that imports"
    );
    assert_eq!(
        each["t"],
        with(&["q/checks/one.nix", "q/checks/two.nix", "w/place.qml"]),
        "t lost the place's file its own imports"
    );
    assert_eq!(
        each["h"],
        with(&["q/checks/three.nix", "w/place.qml"]),
        "h lost the file of another place it copies, or kept a place's it doesn't name"
    );
}

#[test]
fn a_place_its_folders_file_names_again_or_by_a_folder_is_kept_by_every_place() {
    let at = source(
        "places-named-again",
        &[
            ("flake.nix", "{ }"),
            ("checks.nix", "folders = [ ./p/checks.nix ./q/checks.nix ];"),
            (
                "p/checks.nix",
                "{ }: map import [ ./checks/one.nix ./checks/two.nix ] \
                 // { s = builtins.readFile ./checks/two.nix; }",
            ),
            ("p/checks/one.nix", "{ o = 1; }"),
            ("p/checks/two.nix", "{ t = 1; }"),
            (
                "q/checks.nix",
                "{ x }: map import [ ./checks/one.nix ./checks/${x}.nix ]",
            ),
            ("q/checks/one.nix", "{ u = 1; }"),
            ("q/checks/two.nix", "{ v = 1; }"),
        ],
    );
    let read = [
        "checks.nix",
        "flake.nix",
        "p/checks.nix",
        "p/checks/one.nix",
        "p/checks/two.nix",
        "q/checks.nix",
        "q/checks/one.nix",
        "q/checks/two.nix",
    ];
    let files = [
        ("o", "p/checks/one.nix"),
        ("t", "p/checks/two.nix"),
        ("u", "q/checks/one.nix"),
        ("v", "q/checks/two.nix"),
    ];

    let each = narrowed(&at, &files, &read);

    let _ = fs::remove_dir_all(&at);
    assert_eq!(
        each["o"],
        [
            "checks.nix",
            "flake.nix",
            "p/checks.nix",
            "p/checks/one.nix",
            "p/checks/two.nix"
        ],
        "o lost a place its folder's file reads beside importing it"
    );
    assert_eq!(
        each["u"],
        [
            "checks.nix",
            "flake.nix",
            "q/checks.nix",
            "q/checks/one.nix",
            "q/checks/two.nix"
        ],
        "u lost a place its folder's file names by interpolation"
    );
}

#[test]
fn a_check_keeps_only_the_gathered_files_its_own_names() {
    let at = source(
        "narrowed",
        &[
            // The flake makes other outputs of its checks, which every
            // check reads, and from 13 November each kept every file.
            (
                "flake.nix",
                "{ devShells = { checks = self.checks.${system}; }; }",
            ),
            (
                "checks.nix",
                "{ self }: folders = [ ./x/checks.nix ./y/checks.nix ]; r = removePrefix ./. f; \
                 s = self.checks;",
            ),
            (
                "x/checks.nix",
                "{ }: { a = 1; b = lib.fileset.toSource { root = ../.; fileset = ./.; }; }",
            ),
            ("y/checks.nix", "{ }: { c = \"${../x}\"; }"),
        ],
    );

    let each = narrowed(
        &at,
        &[
            ("a", "x/checks.nix"),
            ("c", "y/checks.nix"),
            ("inline", "checks.nix"),
        ],
        &READ,
    );

    let _ = fs::remove_dir_all(&at);
    assert_eq!(
        each["a"],
        ["checks.nix", "flake.nix", "x/checks.nix"],
        "a kept a gathered file its own file doesn't name"
    );
    assert_eq!(
        each["c"],
        ["checks.nix", "flake.nix", "x/checks.nix", "y/checks.nix"],
        "c lost the folder its own file copies"
    );
    assert_eq!(
        each["inline"],
        ["checks.nix", "flake.nix", "x/checks.nix", "y/checks.nix"],
        "a check checks.nix gives lost a gathered file"
    );
}

#[test]
fn a_check_filtering_a_folder_for_qml_keeps_none_of_its_nix_files() {
    // Quickshell's checks found every QML file under modules/, so from 13
    // November each of its 336 kept every folder's checks.nix.
    let filtered = "lib.fileset.fileFilter (file: file.hasExt \"qml\") ../.";
    let at = source(
        "filtered",
        &[
            ("flake.nix", "{ }"),
            ("checks.nix", "folders = [ ./x/checks.nix ./y/checks.nix ];"),
            (
                "x/checks.nix",
                &format!("{{ }}: {{ a = lib.fileset.toList ({filtered}); }}"),
            ),
            (
                "z/checks.nix",
                &format!("{{ }}: {{ b = map (f: readFile (dir + f)) ({filtered}); dir = ../.; }}"),
            ),
            ("y/checks.nix", "{ }: { c = 1; }"),
        ],
    );
    let read = [
        "flake.nix",
        "checks.nix",
        "x/checks.nix",
        "y/checks.nix",
        "z/checks.nix",
    ];

    let mut each = narrowed(
        &at,
        &[
            ("a", "x/checks.nix"),
            ("b", "z/checks.nix"),
            ("c", "y/checks.nix"),
        ],
        &read,
    );

    let _ = fs::remove_dir_all(&at);
    assert_eq!(
        each["a"],
        ["checks.nix", "flake.nix", "x/checks.nix"],
        "a check filtering a folder for QML kept a checks.nix under it"
    );
    assert_eq!(
        each["b"],
        [
            "checks.nix",
            "flake.nix",
            "x/checks.nix",
            "y/checks.nix",
            "z/checks.nix"
        ],
        "a check also using the folder another way lost a checks.nix under it"
    );
    // The filter's folders are listed, so a file added to one still
    // reaches the check, as the filter may take it.
    let reads = Reads {
        read: each.remove("a").expect("a").into_iter().collect(),
        listed: BTreeSet::from(["y".to_owned()]),
        ..Reads::default()
    };
    assert!(
        !reads.reached_by("y/checks.nix", Touched::Changed, &|_| false),
        "a change to a checks.nix the filter can't take reached the check"
    );
    assert!(
        reads.reached_by("y/new.qml", Touched::Added, &|_| true),
        "a file added where the filter looks didn't reach the check"
    );
}

#[test]
fn a_check_whose_files_use_the_whole_source_or_cant_be_read_keeps_them_all() {
    let at = source(
        "whole",
        &[
            ("flake.nix", "{ }"),
            ("checks.nix", "folders = [ ./x/checks.nix ];"),
            ("x/checks.nix", "{ core }: { a = \"${core}/y\"; }"),
            (
                "y/checks.nix",
                "{ self }: { c = attrNames self.checks.x86_64-linux; }",
            ),
        ],
    );

    let each = narrowed(
        &at,
        &[
            ("a", "x/checks.nix"),
            ("b", "z/checks.nix"),
            ("c", "y/checks.nix"),
        ],
        &READ,
    );

    let _ = fs::remove_dir_all(&at);
    let all = ["checks.nix", "flake.nix", "x/checks.nix", "y/checks.nix"];
    assert_eq!(
        each["a"], all,
        "a check using the whole source lost a gathered file"
    );
    assert_eq!(
        each["b"], all,
        "a check whose own file can't be read lost a gathered file"
    );
    assert_eq!(
        each["c"], all,
        "a check of which checks exist lost a gathered file"
    );
}

/// The files each check of the folder tests reads: every gathered file.
const READ_OF_THREE: [&str; 5] = [
    "flake.nix",
    "checks.nix",
    "x/checks.nix",
    "y/checks.nix",
    "z/checks.nix",
];

/// `READ_OF_THREE`, in the order a check's reads are kept.
const READ_OF_THREE_SORTED: [&str; 5] = [
    "checks.nix",
    "flake.nix",
    "x/checks.nix",
    "y/checks.nix",
    "z/checks.nix",
];

/// What the three folders' checks keep when `x/checks.nix` holds `own`,
/// `y/checks.nix` imports `z/checks.nix` and every check reads all five.
fn three_folders(test: &str, own: &str) -> BTreeMap<String, Vec<String>> {
    let at = source(
        test,
        &[
            ("flake.nix", "{ }"),
            (
                "checks.nix",
                "folders = [ ./x/checks.nix ./y/checks.nix ./z/checks.nix ];",
            ),
            ("x/checks.nix", own),
            ("y/checks.nix", "{ }: { b = import ../z/checks.nix { }; }"),
            ("z/checks.nix", "{ }: { c = 1; }"),
        ],
    );
    let each = narrowed(
        &at,
        &[
            ("a", "x/checks.nix"),
            ("b", "y/checks.nix"),
            ("c", "z/checks.nix"),
        ],
        &READ_OF_THREE,
    );
    let _ = fs::remove_dir_all(&at);
    each
}

#[test]
fn a_gathered_file_under_a_folder_a_check_copies_is_kept_and_not_followed() {
    // On 16 December 781 of 1639 checks kept all 303 gathered files: the
    // shell's home.nix names its own folder, a file of whose checks names
    // modules/, a file under which uses the whole source. A folder gives
    // its files' text, and none of what they would name if evaluated.
    let each = three_folders("folder-copied", "{ }: { a = \"${../y}\"; }");

    assert_eq!(
        each["a"],
        ["checks.nix", "flake.nix", "x/checks.nix", "y/checks.nix"],
        "a lost the file under the folder it copies, or kept what that file imports"
    );
    assert_eq!(
        each["b"],
        ["checks.nix", "flake.nix", "y/checks.nix", "z/checks.nix"],
        "b lost the file its own imports"
    );
}

#[test]
fn a_gathered_file_a_check_may_evaluate_is_followed() {
    // A file named whole, a path a string or a name is added to, and the
    // default.nix of a folder imported may each be evaluated, so what
    // they name is kept too.
    for own in [
        "{ }: { a = import ../y/checks.nix { }; }",
        "{ }: { a = import (../y + \"/checks.nix\") { }; }",
        "{ }: { a = import ../y/${name}.nix { }; }",
    ] {
        let each = three_folders("folder-evaluated", own);

        assert_eq!(
            each["a"], READ_OF_THREE_SORTED,
            "a lost what a file it may evaluate names: {own}"
        );
    }
}

#[test]
fn a_path_more_is_added_to_is_told_from_one_that_ends() {
    let text = "a = ./x + \"/y\"; b = ./${name}.nix; c = ./z; d = [ ./v ./w ]; e = ./u\n  + f;";

    let added_to: Vec<(String, bool)> = paths(&code(text))
        .into_iter()
        .map(|named| (named.path, named.added_to))
        .collect();

    let told = [
        ("./x", true),
        ("./", true),
        ("./z", false),
        ("./v", false),
        ("./w", false),
        ("./u", true),
    ];
    assert_eq!(
        added_to,
        told.map(|(path, added_to)| (path.to_owned(), added_to)),
        "a path a string, a name or an interpolation is added to read as one that \
         ends, or one that ends as added to"
    );
}

#[test]
fn a_folders_default_file_is_followed_as_one_imported() {
    // `import ./lib` evaluates lib/default.nix, so where that is a file
    // every check read, which a gathered file names, what it names counts.
    let at = source(
        "default-imported",
        &[
            ("flake.nix", "{ }"),
            (
                "checks.nix",
                "folders = [ ./x/checks.nix ./y/checks.nix ./z/checks.nix ];",
            ),
            ("x/checks.nix", "{ }: { a = import ../lib; }"),
            ("y/checks.nix", "{ }: { b = import ../lib/default.nix; }"),
            ("z/checks.nix", "{ }: { c = 1; }"),
            ("lib/default.nix", "import ../z/checks.nix"),
        ],
    );
    let read = [
        "checks.nix",
        "flake.nix",
        "lib/default.nix",
        "x/checks.nix",
        "y/checks.nix",
        "z/checks.nix",
    ];

    let each = narrowed(
        &at,
        &[
            ("a", "x/checks.nix"),
            ("b", "y/checks.nix"),
            ("c", "z/checks.nix"),
        ],
        &read,
    );

    let _ = fs::remove_dir_all(&at);
    assert_eq!(
        each["a"],
        [
            "checks.nix",
            "flake.nix",
            "lib/default.nix",
            "x/checks.nix",
            "z/checks.nix"
        ],
        "a lost what the default file of the folder it imports names"
    );
    assert_eq!(
        each["c"],
        ["checks.nix", "flake.nix", "z/checks.nix"],
        "c kept a default file its own never names"
    );
}

#[test]
fn a_folder_filtered_for_several_kinds_other_than_nix_names_none() {
    // The shell's Qt checks take QML and JavaScript from modules/ in one
    // filter, which named every folder's checks.nix under it.
    let text = "a = fileFilter (file: file.hasExt \"qml\" || file.hasExt \"js\") ../.; \
                b = fileFilter (f: f.hasExt \"qml\" || f.hasExt \"nix\") ../y; \
                c = fileFilter (f: f.hasExt \"qml\" || g.hasExt \"js\") ../z; \
                d = fileFilter (f: f.hasExt \"qml\" && f.hasExt \"js\") ../w;";

    assert_eq!(
        written(text),
        ["../y", "../z", "../w"],
        "a folder filtered for QML or JavaScript counted, or one whose filter may \
         take Nix's did not"
    );
}

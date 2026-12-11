//! What keeps the Nix store, by holder: the closures and the sorting,
//! over stores made up here.

use disk_guard::store_holders::{
    self, Declaration, Declared, Dump, Held, Holder, KINDS, Kind, Listing, NO_ROOT, OTHER, RUNNING,
    Root, STOOD_DOWN, Store,
};
use regex_lite::Regex;
use std::cell::Cell;

/// What keeps `store`, with nothing standing its sums down.
fn held(store: &Store, roots: &[Root], kinds: &[Kind]) -> Held {
    store_holders::held(store, roots, kinds, &|| false).expect("nothing stood it down")
}

/// The roots Nix `listed` that keep a path in `store`, handed over in
/// pieces of `piece` bytes.
fn listed(listed: &[u8], store: &str, piece: usize) -> Result<Vec<Root>, String> {
    let mut listing = Listing::new(store);
    for piece in listed.chunks(piece) {
        listing.take(piece)?;
    }
    listing.end()
}

/// The roots Nix `listed` in text that keep a path in `store`.
fn roots(text: &str, store: &str) -> Vec<Root> {
    listed(text.as_bytes(), store, text.len().max(1)).expect("a listing as Nix prints it")
}

/// A store of the paths given, each as its name, its size and what it
/// refers to, read as Nix would dump it.
fn store(paths: &[(&str, u64, &[&str])]) -> Store {
    let mut dump = Dump::new(false);
    for (name, size, references) in paths {
        let mut lines = format!("{}\nff\n{size}\n\n{}\n", at(name), references.len());
        for reference in *references {
            lines.push_str(&at(reference));
            lines.push('\n');
        }
        dump.take(lines.as_bytes()).unwrap();
    }
    dump.end().unwrap()
}

/// The store path named `name`.
fn at(name: &str) -> String {
    format!("/nix/store/{name}")
}

/// A root at `link` keeping the path named `name`.
fn root(link: &str, name: &str) -> Root {
    Root {
        link: link.to_owned(),
        path: at(name),
    }
}

/// A kind named `name` for links holding `pattern`.
fn kind(name: &str, pattern: &str) -> Kind {
    Kind {
        name: name.to_owned(),
        links: vec![Regex::new(pattern).unwrap()],
    }
}

/// A holder's name, its roots, what it keeps alone and what with another.
fn said(holders: &[Holder]) -> Vec<(&str, usize, u64, u64)> {
    holders
        .iter()
        .map(|holder| (&*holder.name, holder.roots, holder.alone, holder.shared))
        .collect()
}

/// A system and a shell that share a library, a tool of the shell's
/// alone, and a path nothing keeps.
fn machine() -> Store {
    store(&[
        ("system", 100, &["libc", "kernel"]),
        ("kernel", 50, &[]),
        ("libc", 30, &[]),
        ("shell", 7, &["libc", "tool"]),
        ("tool", 5, &[]),
        ("left", 11, &[]),
    ])
}

#[test]
fn each_kind_keeps_alone_what_no_other_kind_reaches_and_shares_the_rest() {
    let kinds = [
        kind("the system", "^/run/current-system$"),
        kind("direnv", r"/\.direnv/"),
    ];
    let named = [
        root("/run/current-system", "system"),
        root("/home/u/src/a/.direnv/flake-profile", "shell"),
    ];
    let held = held(&machine(), &named, &kinds);
    assert_eq!(
        said(&held.kinds),
        [("the system", 1, 150, 30), ("direnv", 1, 12, 30)],
        "the library both reach is each one's to share, and alone to neither"
    );
    assert_eq!((held.paths, held.bytes), (6, 203));
    assert_eq!((held.unrooted_paths, held.unrooted), (1, 11));
    assert_eq!(held.by_many, 30);
    assert_eq!(held.others, []);
}

#[test]
fn a_root_goes_to_the_first_kind_that_names_it_and_is_counted_once() {
    let kinds = [
        kind("results", "/result$"),
        kind("anything in src", "/src/"),
    ];
    let named = [
        root("/home/u/src/a/result", "tool"),
        root("/home/u/src/b/x", "kernel"),
    ];
    let held = held(&machine(), &named, &kinds);
    assert_eq!(
        said(&held.kinds),
        [("anything in src", 1, 50, 0), ("results", 1, 5, 0)],
        "the one keeping most alone first"
    );
}

#[test]
fn a_kind_with_no_root_is_left_out() {
    let kinds = [
        kind("direnv", r"/\.direnv/"),
        kind("the system", "^/run/current-system$"),
    ];
    let held = held(&machine(), &[root("/run/current-system", "system")], &kinds);
    assert_eq!(said(&held.kinds), [("the system", 1, 180, 0)]);
}

#[test]
fn what_a_running_program_holds_is_a_kind_of_its_own_whatever_a_pattern_says() {
    let kinds = [kind("everything", ".")];
    let named = [
        root("/proc/812/exe", "tool"),
        root("{temp:812}", "kernel"),
        root("/run/current-system", "system"),
    ];
    let held = held(&machine(), &named, &kinds);
    assert_eq!(
        said(&held.kinds),
        [("everything", 1, 130, 50), (RUNNING, 2, 5, 50)],
        "a process's file and a path a build has in hand are no link a pattern could name"
    );
}

#[test]
fn a_root_no_kind_names_is_said_by_its_own_link_with_what_it_alone_keeps() {
    let kinds = [kind("the system", "^/run/current-system$")];
    let named = [
        root("/run/current-system", "system"),
        root("/home/u/backups/one", "shell"),
        root("/home/u/backups/two", "tool"),
        root("/home/u/demo/kept", "left"),
    ];
    let held = held(&machine(), &named, &kinds);
    assert_eq!(
        said(&held.kinds),
        [("the system", 1, 150, 30), (OTHER, 3, 23, 30)],
        "together they are a kind"
    );
    assert_eq!(
        said(&held.others),
        [
            ("/home/u/demo/kept", 1, 11, 0),
            ("/home/u/backups/one", 1, 7, 35),
            ("/home/u/backups/two", 1, 0, 5),
        ],
        "the tool two of them keep is alone to neither, and the library the system keeps too \
         is alone to none"
    );
    assert_eq!(held.unrooted_paths, 0);
}

#[test]
fn two_roots_of_one_kind_keeping_one_path_count_it_once() {
    let kinds = [kind("results", "/result")];
    let named = [root("/a/result", "shell"), root("/b/result-dev", "shell")];
    let held = held(&machine(), &named, &kinds);
    assert_eq!(said(&held.kinds), [("results", 2, 42, 0)]);
    assert_eq!(held.by_many, 0);
}

#[test]
fn a_root_to_a_path_nix_doesnt_know_is_counted_and_keeps_nothing() {
    let kinds = [kind("results", "/result$")];
    let held = held(&machine(), &[root("/a/result", "gone")], &kinds);
    assert_eq!(said(&held.kinds), [("results", 1, 0, 0)]);
    assert_eq!((held.unrooted_paths, held.unrooted), (6, 203));
}

#[test]
fn a_path_only_referred_to_is_no_path_of_the_store() {
    let store = store(&[("shell", 7, &["never-built"])]);
    let held = held(&store, &[root("/a/result", "shell")], &[]);
    assert_eq!((held.paths, held.bytes), (1, 7));
    assert_eq!(said(&held.kinds), [(OTHER, 1, 7, 0)]);
}

#[test]
fn paths_that_refer_to_each_other_are_followed_once() {
    let store = store(&[("one", 1, &["two", "one"]), ("two", 2, &["one"])]);
    let held = held(&store, &[root("/a/result", "two")], &[]);
    assert_eq!(said(&held.others), [("/a/result", 1, 3, 0)]);
}

/// What `nix-store --dump-db` prints of a system that refers to libc
/// and to itself, and was built by a derivation Nix no longer holds.
const DUMPED: &str = "/nix/store/system\n\
                      0f0f\n\
                      100\n\
                      /nix/store/system.drv\n\
                      2\n\
                      /nix/store/libc\n\
                      /nix/store/system\n\
                      /nix/store/libc\n\
                      0a0a\n\
                      30\n\
                      \n\
                      0\n";

/// The store read from `dumped`, handed over in pieces of `piece` bytes.
fn dumped(dumped: &str, piece: usize, derivers: bool) -> Result<Store, String> {
    let mut dump = Dump::new(derivers);
    for piece in dumped.as_bytes().chunks(piece) {
        dump.take(piece)?;
    }
    dump.end()
}

#[test]
fn the_store_is_read_as_nix_dumps_it_however_its_pieces_are_cut() {
    for piece in [1, 2, 7, 64, DUMPED.len()] {
        let store = dumped(DUMPED, piece, false).unwrap();
        let held = held(&store, &[root("/run/current-system", "system")], &[]);
        assert_eq!((held.paths, held.bytes), (2, 130), "in pieces of {piece}");
        assert_eq!(
            said(&held.others),
            [("/run/current-system", 1, 130, 0)],
            "in pieces of {piece}"
        );
    }
}

#[test]
fn a_dump_that_isnt_nixs_or_is_cut_short_is_refused() {
    let cut = &DUMPED[..DUMPED.len() - 2];
    let within = &DUMPED[..DUMPED.find("30\n").unwrap()];
    let wordy = DUMPED.replace("\n100\n", "\nmany\n");
    let negative = DUMPED.replace("\n2\n", "\n-2\n");
    let long = format!("/{}", "a".repeat(5000));
    // A whole path's lines whose first names no path, and a path's
    // name begun after the last whole one and never ended.
    let relative = "store/system\n0f\n100\n\n0\n";
    let begun = format!("{DUMPED}/nix/store/par");
    let wrongs = [
        cut,
        within,
        &wordy,
        &negative,
        "no path\n",
        &long,
        relative,
        &begun,
    ];
    for wrong in wrongs {
        let refused = dumped(wrong, 16, false).expect_err("no store is read from it");
        assert!(
            refused.contains("nix-store --dump-db"),
            "it names what gave it: {refused}"
        );
    }
    let refused = Dump::new(false)
        .take(b"/a\n\xff\n")
        .expect_err("a hash that isn't text");
    assert!(refused.contains("isn't text"), "{refused}");
    // A line with no end is refused as it grows, before it is all held,
    // and one that ends is refused however much of it came at once.
    for long in [long.clone(), format!("{long}\n")] {
        let refused = Dump::new(false)
            .take(long.as_bytes())
            .expect_err("a line longer than any path");
        assert!(refused.contains("longer than any path"), "{refused}");
    }
    // And nothing at all is a store with nothing in it.
    assert_eq!(
        dumped("", 16, false).unwrap().whole(),
        (0, 0),
        "an empty store"
    );
}

#[test]
fn roots_are_read_a_line_each_and_only_those_into_the_store() {
    let listed = "/run/current-system -> /nix/store/abc-system\n\
                  /home/u/a -> b/result -> /nix/store/def-shell/bin/sh\n\
                  {censored} -> /nix/store/ghi-tool\n\
                  /proc/9/cwd -> /home/u\n\
                  /somewhere -> /nix/store/\n\
                  \"/home/u/quoted\" -> /nix/store/jkl-quoted\n\
                  \"/home/u/a \\\"b\\\" \\\\ c\" -> /nix/store/mno-escaped\n\
                  \"{censored}\" -> /nix/store/pqr-running\n\
                  no arrow here\n\
                  \n";
    assert_eq!(
        roots(listed, "/nix/store"),
        [
            root("/run/current-system", "abc-system"),
            root("/home/u/a -> b/result", "def-shell"),
            root("{censored}", "ghi-tool"),
            root("/home/u/quoted", "jkl-quoted"),
            root(r#"/home/u/a "b" \ c"#, "mno-escaped"),
            root("{censored}", "pqr-running"),
        ],
        "a root within a path keeps the path, and one outside the store keeps nothing"
    );
}

#[test]
fn a_link_holding_a_line_break_is_one_root_and_forges_no_other() {
    // Nix from 2.35.6 prints a link's own line break as it is, within
    // its quotes: cut at every break, the second half would read as the
    // system's own link keeping a path of the account's choosing.
    let forged = "\"/home/m/x\n/run/current-system\" -> /nix/store/abc-mine\n\
                  \"/run/current-system\" -> /nix/store/def-system\n";
    for piece in [1, 7, forged.len()] {
        assert_eq!(
            listed(forged.as_bytes(), "/nix/store", piece).unwrap(),
            [
                root("/home/m/x\n/run/current-system", "abc-mine"),
                root("/run/current-system", "def-system"),
            ],
            "in pieces of {piece}"
        );
    }
    // A quote of the link's own, which Nix says after a backslash,
    // ends no quotes: the break after it is the link's still.
    let quoted = "\"/home/m/q\\\"\n/run/current-system\" -> /nix/store/abc-mine\n";
    assert_eq!(
        roots(quoted, "/nix/store"),
        [root("/home/m/q\"\n/run/current-system", "abc-mine")]
    );
    let kinds = [kind("the system", "^/run/current-system$")];
    let store = store(&[("abc-mine", 9, &[]), ("def-system", 100, &[])]);
    let held = held(&store, &roots(forged, "/nix/store"), &kinds);
    assert_eq!(
        said(&held.kinds),
        [("the system", 1, 100, 0), (OTHER, 1, 9, 0)],
        "the link with a break in it is no kind's"
    );
}

#[test]
fn a_link_that_isnt_text_is_one_root_like_any_and_a_listing_cut_short_is_refused() {
    let odd = b"\"/home/u/caf\xe9/result\" -> /nix/store/abc-shell\n\
                /run/current-system -> /nix/store/def-system\n";
    assert_eq!(
        listed(odd, "/nix/store", 5).unwrap(),
        [
            root("/home/u/caf\u{fffd}/result", "abc-shell"),
            root("/run/current-system", "def-system"),
        ],
        "one link in another encoding costs no other root its place"
    );
    for cut in [
        &b"/run/current-system -> /nix/store/def-sys"[..],
        b"\"/home/u/half -> /nix/store/abc-shell\n",
    ] {
        let refused = listed(cut, "/nix/store", 16).expect_err("fewer roots than there are");
        assert!(
            refused.contains("--print-roots") && refused.contains("within a root's line"),
            "{refused}"
        );
    }
    let long = format!("/{} -> /nix/store/abc-shell\n", "a".repeat(20_000));
    let refused = listed(long.as_bytes(), "/nix/store", 4096).expect_err("no root's line");
    assert!(refused.contains("longer than any root's"), "{refused}");
}

#[test]
fn the_sums_end_where_they_are_stood_down_and_roots_of_one_path_cost_one_walk() {
    let store = machine();
    // With no kind declared the sums ask before running programs,
    // before the roots no kind names, before each path those name,
    // and before each owner of theirs.
    let asks = |roots: &[Root], most: usize| {
        let asked = Cell::new(0);
        let stop = || {
            asked.set(asked.get() + 1);
            asked.get() > most
        };
        let held = store_holders::held(&store, roots, &[], &stop);
        (held.err(), asked.get())
    };
    let stood_down = Some(STOOD_DOWN.to_owned());
    let two = [root("/a/result", "shell"), root("/b/result", "system")];
    let stood = |most: usize| (stood_down.clone(), most + 1);
    assert_eq!(asks(&two, 0), stood(0), "stood down before any sum");
    assert_eq!(asks(&two, 3), stood(3), "and between two roots' walks");
    assert_eq!(asks(&two, 4), stood(4), "and before their owners' walks");
    assert_eq!(asks(&two, 5), stood(5), "and between two owners' walks");
    assert_eq!(asks(&two, 6), (None, 6), "and not once the last is walked");
    let same = [root("/a/result", "shell"), root("/b/result", "shell")];
    assert_eq!(asks(&same, 5), (None, 5), "two roots of one path, one walk");
    let owned = [root("/a/one", "shell"), root("/a/two", "system")];
    assert_eq!(
        asks(&owned, 5),
        (None, 5),
        "two roots of one owner, one walk"
    );
    assert_eq!(
        said(&held(&store, &same, &[]).others),
        [("/a/result", 1, 0, 42), ("/b/result", 1, 0, 42)],
        "and neither keeps alone what the other keeps too"
    );
}

#[test]
fn a_derivation_keeps_what_it_built_only_where_nix_keeps_outputs() {
    let tool = "/nix/store/tool\nff\n5\n/nix/store/tool.drv\n0\n";
    let derivation = "/nix/store/tool.drv\nff\n2\n\n0\n";
    // Whichever of the two Nix describes first.
    for dump in [format!("{tool}{derivation}"), format!("{derivation}{tool}")] {
        let kept = |outputs, rooted| {
            let mut read = Dump::new(false).keeping_outputs(outputs);
            read.take(dump.as_bytes()).unwrap();
            let store = read.end().unwrap();
            held(&store, &[root("/a/result", rooted)], &[]).unrooted
        };
        assert_eq!(kept(false, "tool.drv"), 5, "what it built is no root's");
        assert_eq!(kept(true, "tool.drv"), 0, "what it built is kept with it");
        // Each setting is Nix's own: outputs kept keep no derivation.
        assert_eq!(
            kept(true, "tool"),
            2,
            "what was built kept its derivation where Nix keeps none"
        );
    }
}

#[test]
fn holders_keeping_as_much_alone_are_ordered_by_what_they_share() {
    let store = store(&[
        ("first", 10, &["common"]),
        ("second", 10, &["common", "rare"]),
        ("third", 3, &["rare"]),
        ("common", 30, &[]),
        ("rare", 5, &[]),
    ]);
    let roots = [
        root("/a/first", "first"),
        root("/a/second", "second"),
        root("/a/third", "third"),
    ];
    let kinds = [
        kind("a kind", "/first$"),
        kind("b kind", "/second$"),
        kind("c kind", "/third$"),
    ];
    assert_eq!(
        said(&held(&store, &roots, &kinds).kinds),
        [
            ("b kind", 1, 10, 35),
            ("a kind", 1, 10, 30),
            ("c kind", 1, 3, 5)
        ],
        "the one sharing more comes first, whatever its name"
    );
}

#[test]
fn kinds_past_those_told_apart_name_no_root() {
    let store = store(&[("shell", 7, &[])]);
    let kinds: Vec<Kind> = (0..KINDS + 8)
        .map(|at| kind(&format!("kind {at:02}"), &format!("/result-{at:02}$")))
        .collect();
    let last = format!("/a/result-{}", KINDS + 7);
    let held = held(&store, &[root(&last, "shell")], &kinds);
    assert_eq!(
        said(&held.kinds),
        [(OTHER, 1, 7, 0)],
        "a root only a kind past the most names is no kind's"
    );
    assert_eq!(said(&held.others), [(&*last, 1, 7, 0)], "said by its link");
}

#[test]
fn nothing_keeps_nothing() {
    assert_eq!(held(&Store::default(), &[], &[]), Held::default());
}

#[test]
fn a_path_keeps_its_deriver_only_where_nix_keeps_derivations() {
    let dump = "/nix/store/tool\nff\n5\n/nix/store/tool.drv\n0\n\
                /nix/store/tool.drv\nff\n2\n\n1\n/nix/store/source\n\
                /nix/store/source\nff\n9\n\n0\n";
    let kept = |derivers| {
        let store = dumped(dump, 9, derivers).unwrap();
        let held = held(&store, &[root("/a/result", "tool")], &[]);
        (said(&held.others)[0].2, held.unrooted)
    };
    assert_eq!(
        kept(false),
        (5, 11),
        "the derivation and its source are no root's"
    );
    assert_eq!(
        kept(true),
        (16, 0),
        "the derivation is kept, and what it keeps in turn"
    );
}

/// A kind declared with the links `links`.
fn declared(links: &[&str], anywhere: bool) -> Declaration {
    Declaration {
        links: links.iter().map(|link| (*link).to_owned()).collect(),
        anywhere,
        ..Declaration::default()
    }
}

/// The kinds declared as `holders`, each by its name.
fn machine_declares(holders: &[(&str, Declaration)]) -> Declared {
    Declared {
        holders: holders
            .iter()
            .map(|(name, kind)| ((*name).to_owned(), kind.clone()))
            .collect(),
    }
}

#[test]
fn a_kind_bound_to_a_place_is_asked_before_one_naming_a_link_anywhere() {
    let declares = machine_declares(&[
        ("a result link", declared(&["/result$"], true)),
        ("direnv", declared(&[r"/\.direnv/"], true)),
        ("quests' scratch", declared(&["^/home/u/scratch/"], false)),
        ("the system", declared(&["^/run/current-system$"], false)),
    ]);
    assert_eq!(declares.check(), Ok(()));
    let kinds = declares.kinds();
    let names: Vec<&str> = kinds.iter().map(|kind| &*kind.name).collect();
    assert_eq!(
        names,
        ["quests' scratch", "the system", "a result link", "direnv"]
    );
    let rooted = [
        root("/home/u/scratch/q/result", "tool"),
        root("/home/u/src/result", "kernel"),
    ];
    let held = held(&machine(), &rooted, &kinds);
    assert_eq!(
        said(&held.kinds),
        [("a result link", 1, 50, 0), ("quests' scratch", 1, 5, 0)],
        "a result link in a quest's scratch is the quest's"
    );
}

#[test]
fn a_kind_the_account_couldnt_tell_apart_is_refused() {
    let one = |name: &str, kind: Declaration| machine_declares(&[(name, kind)]).check();
    let plain = declared(&["/result$"], false);
    for name in ["", "  ", RUNNING, OTHER, NO_ROOT] {
        let refused = one(name, plain.clone()).expect_err("a name the account says by itself");
        assert!(refused.contains("can't be named"), "{name:?}: {refused}");
    }
    let refused = one("results", declared(&[], false)).expect_err("a kind of no link");
    assert!(refused.contains("names no link"), "{refused}");
    let refused = one("results", declared(&["/result$", "(unclosed"], false))
        .expect_err("a pattern that isn't one");
    assert!(
        refused.contains("\"results\"") && refused.contains("(unclosed"),
        "it names the kind and the pattern: {refused}"
    );
}

#[test]
fn more_kinds_than_are_told_apart_are_refused_and_as_many_are_taken() {
    let numbered = |count: usize| Declared {
        holders: (0..count)
            .map(|at| (format!("kind {at:02}"), declared(&["/result$"], false)))
            .collect(),
    };
    assert_eq!(numbered(KINDS).check(), Ok(()));
    let refused = numbered(KINDS + 1)
        .check()
        .expect_err("one more than is told apart");
    assert!(refused.contains("at most 62"), "{refused}");
}

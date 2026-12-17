//! What a node keeps of a person's arrangement with an author: read
//! as a socket's client reads one, from its text, whole or not at all.

use serde_json::{Value, json};

use crate::record::arrangement::{Arrangement, Mode, State};

/// An arrangement to post for wren's requests under two folders of a
/// repository, made by a press at a launcher, as a node writes one.
fn arranged() -> Value {
    json!({"person": "person", "host": "harbour.example", "author": "wren",
        "repository": "harbour/tide", "paths": ["docs", "src/net"],
        "mode": "post", "state": "stands", "by": "press", "surface": "launcher",
        "at": "2026-12-14T15:00:00Z"})
}

/// `arranged`, with `word` put in place of what it says under `key`.
fn arranging(key: &str, word: Value) -> Value {
    let mut said = arranged();
    said[key] = word;
    said
}

/// `arranged` without what it says under `key`.
fn lacking(key: &str) -> Value {
    let mut said = arranged();
    said.as_object_mut().expect("an object").remove(key);
    said
}

/// What a client reads of `said` from its text, where it is an
/// arrangement.
fn taken(said: &Value) -> Option<Arrangement> {
    serde_json::from_str(&said.to_string()).ok()
}

/// `arranged` with each of `pairs` put in its place, as read.
fn with(pairs: &[(&str, Value)]) -> Arrangement {
    let mut said = arranged();
    for (key, word) in pairs {
        said[*key] = word.clone();
    }
    taken(&said).expect("an arrangement reads")
}

#[test]
fn an_arrangement_reads_and_is_written_as_it_was_said() {
    let read = taken(&arranged()).expect("an arrangement said whole reads");
    assert_eq!(read.mode, Mode::Post, "it bids what it said");
    assert_eq!(read.state, State::Stands, "it stands as it said");
    assert_eq!(
        serde_json::to_value(&read).expect("an arrangement writes"),
        arranged(),
        "an arrangement is written again as it was said, each field by its name"
    );
}

#[test]
fn an_arrangement_is_kept_by_its_person_and_its_hosts_names_whatever_their_case() {
    let small = taken(&arranged()).expect("an arrangement reads");
    let key = |part: &str| part.to_owned();
    assert_eq!(
        small.key(),
        (
            key("person"),
            key("harbour.example"),
            key("wren"),
            key("harbour/tide")
        ),
        "one arrangement of a person with an author for a repository is what a node holds"
    );
    let large = with(&[
        ("host", json!("Harbour.Example")),
        ("author", json!("Wren")),
        ("repository", json!("Harbour/TIDE")),
    ]);
    assert_eq!(
        large.key(),
        small.key(),
        "an arrangement ended as `Wren` would leave the one made as `wren` standing"
    );
    assert_eq!(
        serde_json::to_value(&large).expect("it writes")["author"],
        json!("Wren"),
        "the record says a name as its write said it"
    );
    assert_ne!(
        with(&[("person", json!("Joel"))]).key(),
        small.key(),
        "a person is who the node says, letter for letter"
    );
}

#[test]
fn an_arrangement_posts_or_shows_and_one_that_bids_another_word_is_none() {
    for (word, mode) in [("post", Mode::Post), ("show", Mode::Show)] {
        let read = taken(&arranging("mode", json!(word)));
        assert_eq!(
            read.map(|read| read.mode),
            Some(mode),
            "`{word}` is not read"
        );
    }
    for word in [json!("decline"), json!("Post"), json!(""), json!(null)] {
        assert_eq!(
            taken(&arranging("mode", word.clone())),
            None,
            "an arrangement whose mode is {word} was read: one this node doesn't know \
             would post where the person bid otherwise"
        );
    }
    assert_eq!(taken(&lacking("mode")), None, "an arrangement with no mode");
}

#[test]
fn an_arrangement_stands_or_is_ended_and_one_in_another_state_is_none() {
    for (word, state) in [("stands", State::Stands), ("ended", State::Ended)] {
        let read = taken(&arranging("state", json!(word)));
        assert_eq!(
            read.map(|read| read.state),
            Some(state),
            "`{word}` is not read"
        );
    }
    for word in [json!("paused"), json!("Ended"), json!(""), json!(true)] {
        assert_eq!(
            taken(&arranging("state", word.clone())),
            None,
            "an arrangement whose state is {word} was read as one that stands or ended"
        );
    }
    assert_eq!(
        taken(&lacking("state")),
        None,
        "an arrangement with no state"
    );
}

#[test]
fn an_arrangement_no_surface_was_proved_for_is_none() {
    for surface in [json!(null), json!(""), json!(7)] {
        assert_eq!(
            taken(&arranging("surface", surface.clone())),
            None,
            "an arrangement whose surface is {surface} was read as one a surface was proved for"
        );
    }
    assert_eq!(
        taken(&lacking("surface")),
        None,
        "an arrangement that names no surface was read: a login alone proves no person"
    );
}

#[test]
fn a_name_of_an_arrangement_past_its_bound_is_none_and_is_never_cut() {
    // Letters, not bytes: a person in another script is held to the same
    // count. A name on a host is ASCII, where the two are one.
    for (key, letter, most) in [
        ("person", "é", 100),
        ("host", "e", 100),
        ("author", "e", 100),
        ("repository", "e", 200),
    ] {
        let of = |letters: usize| letter.repeat(letters);
        let whole = taken(&arranging(key, json!(of(most)))).expect("one at its bound reads");
        assert_eq!(
            serde_json::to_value(&whole).expect("it writes")[key],
            json!(of(most)),
            "a {key} at its bound is kept whole"
        );
        assert_eq!(
            taken(&arranging(key, json!(of(most + 1)))),
            None,
            "a {key} a letter past its bound was read: cut, it would be keyed as another"
        );
        assert_eq!(taken(&arranging(key, json!(""))), None, "an empty {key}");
        assert_eq!(taken(&lacking(key)), None, "no {key}");
    }
}

#[test]
fn an_arrangement_with_no_paths_covers_its_repository_and_reads() {
    let whole = taken(&arranging("paths", json!([]))).expect("one with no paths reads");
    assert!(
        whole.paths.is_empty(),
        "it narrows its repository to nothing"
    );
    assert_eq!(
        taken(&lacking("paths")),
        None,
        "an arrangement that says no `paths` was read as one for a whole repository"
    );
    assert_eq!(
        taken(&arranging("paths", json!("docs/"))),
        None,
        "paths said as one word, not a list"
    );
}

#[test]
fn an_arrangements_paths_are_few_and_each_lies_inside_its_repository() {
    let many = |count: usize| json!((0..count).map(|at| format!("src/{at}")).collect::<Vec<_>>());
    assert_eq!(
        taken(&arranging("paths", many(32))).map(|read| read.paths.len()),
        Some(32),
        "thirty-two paths, the most, are read"
    );
    assert_eq!(
        taken(&arranging("paths", many(33))),
        None,
        "a path past the most was read"
    );
    for inside in ["docs/a..b.md", "src/...", &"é".repeat(300)] {
        assert!(
            taken(&arranging("paths", json!([inside]))).is_some(),
            "`{inside}` lies inside a repository and is not read"
        );
    }
    for outside in [
        "",
        "/etc",
        "../oars",
        "docs/../../oars",
        "docs/..",
        &"é".repeat(301),
    ] {
        assert_eq!(
            taken(&arranging("paths", json!(["docs", outside]))),
            None,
            "`{outside}` was read as a path from a repository's top"
        );
    }
    assert_eq!(
        taken(&arranging("paths", json!(["docs", 7]))),
        None,
        "a path that is no word"
    );
}

#[test]
fn an_arrangements_word_is_kept_as_said_and_one_past_its_bound_is_none() {
    for key in ["by", "surface"] {
        let newer = taken(&arranging(key, json!("tide-pool"))).expect("a newer word reads");
        assert_eq!(
            serde_json::to_value(&newer).expect("it writes")[key],
            json!("tide-pool"),
            "a {key} not known here is kept"
        );
        let whole = "a".repeat(64);
        assert!(
            taken(&arranging(key, json!(whole))).is_some(),
            "a {key} of 64 letters is not read"
        );
        assert_eq!(
            taken(&arranging(key, json!(format!("{whole}a")))),
            None,
            "a {key} of 65 letters was read as a word"
        );
    }
}

#[test]
fn an_arrangement_that_says_more_than_this_node_reads_or_no_instant_is_none() {
    assert_eq!(
        taken(&arranging("until", json!("2027-01-01T00:00:00Z"))),
        None,
        "an arrangement a newer writer narrowed was read without what narrows it"
    );
    for at in [json!("yesterday"), json!(1_796_000_000), json!(null)] {
        assert_eq!(
            taken(&arranging("at", at.clone())),
            None,
            "an arrangement made at {at} was read as made at an instant"
        );
    }
    assert_eq!(taken(&lacking("at")), None, "an arrangement with no `at`");
    assert_eq!(taken(&json!("stands")), None, "a word is no arrangement");
}

#[test]
fn an_arrangement_is_replaced_only_by_one_made_later() {
    let held = with(&[("at", json!("2026-12-14T15:00:00Z"))]);
    let later = with(&[("at", json!("2026-12-14T15:00:00.001Z"))]);
    let earlier = with(&[
        ("at", json!("2026-12-14T14:59:59Z")),
        ("state", json!("ended")),
    ]);
    let offset = with(&[("at", json!("2026-12-14T17:00:00.001+02:00"))]);
    assert!(
        later.replaces(&held),
        "one made later doesn't replace the one held"
    );
    assert!(
        !earlier.replaces(&held),
        "one made earlier, heard late, replaced the one held, and ended it"
    );
    assert!(
        !held.replaces(&later),
        "the one held replaced one made later"
    );
    assert!(
        offset.replaces(&held) && !offset.replaces(&later) && !later.replaces(&offset),
        "an instant said by another offset is not read as the instant it is"
    );
    assert!(
        !held.replaces(&held.clone()),
        "an arrangement replaced itself"
    );
}

#[test]
fn of_two_arrangements_made_at_one_instant_the_same_one_stands_whichever_is_heard_first() {
    // Each is greater than the one before it. A capital letter is the lesser byte, and
    // the names weigh least.
    let rising = [
        with(&[("host", json!("Harbour.example"))]),
        with(&[("author", json!("Wren"))]),
        with(&[("repository", json!("Harbour/tide"))]),
        with(&[]),
        with(&[("paths", json!(["docs", "src/oars"]))]),
        with(&[("surface", json!("portal"))]),
        with(&[("by", json!("saying"))]),
        with(&[("mode", json!("show"))]),
        with(&[("state", json!("ended"))]),
    ];
    for (at, lesser) in rising.iter().enumerate() {
        for greater in &rising[at + 1..] {
            assert_eq!(lesser.key(), greater.key(), "the two are kept by one key");
            assert!(
                greater.replaces(lesser) && !lesser.replaces(greater),
                "{greater:?} and {lesser:?}, made at one instant, don't settle the same way \
                 whichever a node hears first"
            );
        }
    }
}

#[test]
fn a_host_an_author_and_a_repository_are_ascii_letters_that_show() {
    for key in ["host", "author", "repository"] {
        for said in ["wr en", "wr\u{e9}n", "wren\n", "wre\u{7f}n", "wren\u{200b}"] {
            assert_eq!(
                taken(&arranging(key, json!(said))),
                None,
                "a {key} said as {said:?} was read: its key folds ASCII case alone"
            );
        }
        assert!(
            taken(&arranging(key, json!("Wren-2/tide_x.y"))).is_some(),
            "a {key} of ASCII letters that show is not read"
        );
    }
    assert_eq!(
        taken(&arranging("host", json!("harbour.example."))),
        None,
        "a host that ends with a dot was read, keyed apart from itself"
    );
    assert!(
        taken(&arranging("repository", json!("harbour/tide."))).is_some(),
        "a repository may end with a dot"
    );
}

// A host, an author, a repository and how one was made are handed
// to tools by whatever reads an arrangement, and one begun by `-`
// reads there as other than a name. How it was made is shown too,
// so it holds no letter that doesn't show and no blank at an end.
#[test]
fn a_name_or_a_by_begun_by_a_dash_is_none_and_a_by_is_letters_that_show() {
    for key in ["host", "author", "repository", "by"] {
        assert_eq!(
            refused(&arranging(key, json!("-wren"))),
            format!("`{key}` begins with `-`, which a tool handed it reads as other than a name"),
            "why a {key} begun by a dash is none"
        );
        assert!(
            taken(&arranging(key, json!("w-ren"))).is_some(),
            "a {key} that holds a dash past its start is not read"
        );
    }
    for (said, wrong) in [
        ("pre\u{200b}ss", "`by` holds a letter that doesn't show"),
        ("press\n", "`by` holds a letter that doesn't show"),
        (" press", "`by` begins or ends with a blank"),
    ] {
        assert_eq!(
            refused(&arranging("by", json!(said))),
            wrong,
            "why a by said as {said:?} is none"
        );
    }
}

#[test]
fn a_path_is_whole_steps_none_empty_a_dot_or_begun_by_a_dash_or_a_colon() {
    for inside in [
        "docs",
        ".github/workflows",
        "docs/a-b",
        "a:b",
        "docs/my guide.md",
    ] {
        assert!(
            taken(&arranging("paths", json!([inside]))).is_some(),
            "`{inside}` is steps from a repository's top and is not read"
        );
    }
    for outside in [
        "docs/",
        "docs//guide",
        "a/./b",
        ".",
        "-rf",
        "docs/-x",
        ":top",
        "docs/:x",
        "docs/\u{200b}x",
        "docs\n",
    ] {
        assert_eq!(
            taken(&arranging("paths", json!(["docs", outside]))),
            None,
            "{outside:?} was read as a path of whole steps"
        );
    }
}

/// Why `said` reads as no arrangement, the place in its text taken off.
fn refused(said: &Value) -> String {
    let why = serde_json::from_str::<Arrangement>(&said.to_string());
    let why = why.expect_err("wanted no arrangement").to_string();
    let (why, _) = why.split_once(" at line ").expect("a place in the text");
    why.to_owned()
}

#[test]
fn what_an_arrangement_refuses_names_its_field_or_a_path_by_its_place() {
    let top = "isn't said from its repository's top: a path is steps a slash parts, none of \
               them empty, `.` or `..` and none begun by `-` or `:`";
    let names = "holds a letter no name on a host does; a name is ASCII letters that show";
    let many: Vec<String> = (0..33).map(|nth| format!("src/{nth}")).collect();
    let long = "\u{e9}".repeat(301);
    for (key, word, wrong) in [
        ("host", json!("harbour example"), format!("`host` {names}")),
        ("author", json!("wr\u{e9}n"), format!("`author` {names}")),
        (
            "repository",
            json!("tide\n"),
            format!("`repository` {names}"),
        ),
        (
            "host",
            json!("harbour.example."),
            "`host` ends with a dot".to_owned(),
        ),
        (
            "paths",
            json!(many),
            "`paths` are 32 at the most".to_owned(),
        ),
        (
            "paths",
            json!(["docs", long]),
            "path 2 of `paths` is 1 to 300 letters".to_owned(),
        ),
        (
            "paths",
            json!([""]),
            "path 1 of `paths` is 1 to 300 letters".to_owned(),
        ),
        (
            "paths",
            json!(["a", "b", "/etc"]),
            format!("path 3 of `paths` {top}"),
        ),
        (
            "paths",
            json!(["a/../b"]),
            format!("path 1 of `paths` {top}"),
        ),
        (
            "paths",
            json!(["a", "b\u{200b}"]),
            "path 2 of `paths` holds a letter that draws nothing".to_owned(),
        ),
    ] {
        let why = refused(&arranging(key, word.clone()));
        assert_eq!(why, wrong, "of {key} said as {word}");
        assert!(
            "no arrangement is kept: ".len() + why.len() < 240,
            "a refusal that opens as the node's does runs long: {why}"
        );
    }
}

#[test]
fn of_two_made_at_one_instant_the_narrowed_one_stands_over_the_whole_repositorys() {
    let whole = with(&[
        ("paths", json!([])),
        ("by", json!("zz")),
        ("surface", json!("zz")),
    ]);
    let narrowed = with(&[("paths", json!(["docs"])), ("by", json!("aa"))]);
    assert!(
        narrowed.replaces(&whole),
        "the whole repository's stood over the one that holds more back"
    );
    assert!(
        !whole.replaces(&narrowed),
        "the whole repository's took the narrowed one's place"
    );
    let shown = with(&[("paths", json!([])), ("mode", json!("show"))]);
    assert!(
        shown.replaces(&narrowed) && !narrowed.replaces(&shown),
        "a show doesn't stand over a post, narrowed or not"
    );
}

#[test]
fn an_arrangement_posts_only_where_it_stands_and_bids_a_post() {
    for (mode, state, posts) in [
        ("post", "stands", true),
        ("show", "stands", false),
        ("post", "ended", false),
        ("show", "ended", false),
    ] {
        let one = with(&[("mode", json!(mode)), ("state", json!(state))]);
        assert_eq!(one.posts(), posts, "of one that says {mode}, {state}");
    }
}

// A node keeps one a link brought with the machine that told it, in
// its file and as it serves it, so a reader can tell whose clock
// stamped it. One made at the node says no machine, and what is said
// under the name is a machine's name or the whole is no arrangement.
#[test]
fn an_arrangement_a_link_brought_says_the_machine_it_came_from_and_one_made_here_none() {
    let brought = arranging("from", json!("tern"));
    let read = taken(&brought).expect("one that says the machine it came from reads");
    assert_eq!(
        serde_json::to_value(&read).expect("an arrangement writes"),
        brought,
        "one a link brought is written again as it was said, its machine with it"
    );
    let here = taken(&arranged()).expect("one made here reads");
    assert_eq!(
        serde_json::to_value(&here).expect("an arrangement writes"),
        arranged(),
        "one made here is written with no machine"
    );
    let long = "o".repeat(256);
    for from in [
        json!(""),
        json!(long),
        json!("../tern"),
        json!(7),
        json!(null),
    ] {
        assert_eq!(
            taken(&arranging("from", from.clone())),
            None,
            "one whose `from` is {from} read as an arrangement"
        );
    }
    let longest = arranging("from", json!("o".repeat(255)));
    assert!(
        taken(&longest).is_some(),
        "a name of 255 letters is no machine's"
    );
}

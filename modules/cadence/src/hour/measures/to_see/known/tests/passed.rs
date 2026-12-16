//! The cases of the looks passed over for naming an opener this
//! cadence doesn't know: which openers the line gives and in what
//! order, what a written file can still make it say, in what order
//! the looks are handed over, how an opener that is no name is said,
//! and that the hour's journal is told of them.

use std::fs;

use serde_json::json;

use super::super::*;
use super::{landing, never, ten};

/// What the line ends with, however it says the looks.
const ENDS: &str = ". An opener the harness's source writes is cadence's to learn, and a \
    file that gives any other names the session to ask whether it wrote it. For each \
    look it passes over when it is run, cadence landed --format json gives the id, the \
    session and the opener as the file holds them";

/// The look `look` of `by`, passed over for what its file gives as
/// the `opener`.
fn passed(look: &str, by: &str, opener: Value) -> Passed {
    Passed {
        look: look.to_owned(),
        by: by.to_owned(),
        opener,
    }
}

/// What is said of `passed`, after the words that open the line.
fn said(passed: &[Passed]) -> String {
    let said = passed_over(Path::new("/looks"), passed).unwrap_or_default();
    let counted = said.rsplit("see no landing: ").next();
    counted.unwrap_or_default().to_owned()
}

#[test]
fn the_looks_passed_over_are_said_by_each_opener_they_give_the_most_given_first() {
    // One odd file whose id and whose word come first, among looks a
    // later harness wrote another way: the odd one neither hides what
    // they give nor is taken for them, and is said after them, and
    // the first of them is the first by its id.
    let odd = passed("0", "FORGER1", json!("a"));
    let later = |look: &str| passed(look, "GATE\n01", json!("press"));
    assert_eq!(
        said(&[odd.clone(), later("c"), later("b")]),
        format!(
            "3, their files giving 2 openers: the name press, given by 2 of the looks, \
             the first of those the look b of GATE?01; the name a, given by 1 of the \
             looks, the look 0 of FORGER1{ENDS}"
        ),
        "the looks passed over weren't said by each opener they give with how many \
         give it, the most given first whatever its word, as what their files give \
         and not as who opened them, or the first of those that give one wasn't the \
         first by its id, or its session wasn't said as one short word, or what to \
         do of them wasn't said, as a sentence of its own"
    );
    assert_eq!(
        [said(&[odd]), said(&[later("c"), later("b")])],
        [
            format!("1, the look 0 of FORGER1, whose file gives the name a as the opener{ENDS}"),
            format!(
                "2, all of them giving the name press as the opener, the first of them the \
                 look b of GATE?01{ENDS}"
            ),
        ],
        "one look passed over wasn't said by its id, the session its file names and \
         the opener it gives, or looks that all give one opener weren't said as \
         giving it with the first of them, each with what to do of it"
    );
    assert_eq!(
        passed_over(Path::new("/looks"), &[]),
        None,
        "with no look passed over something was said of them"
    );
    // Two looks of one id that give one opener: the first is the one
    // whose session comes first, whatever the order they come in. One
    // folder's read never hands over two of one id, since a look's
    // file is named for its id; this holds the order whole for any
    // other caller.
    let same = |by: &str| passed("b", by, json!("press"));
    for looks in [
        [same("WRITER1"), same("GATE01")],
        [same("GATE01"), same("WRITER1")],
    ] {
        assert_eq!(
            said(&looks),
            format!(
                "2, all of them giving the name press as the opener, the first of them the \
                 look b of GATE01{ENDS}"
            ),
            "of two looks of one id, the first wasn't the one whose session comes first"
        );
    }
}

#[test]
fn openers_are_said_alike_whether_one_leads_or_several_are_given_by_as_many() {
    let odd = passed("0", "FORGER1", json!("x"));
    let real = passed("b", "GATE01", json!("press"));
    // One written file against one real look: each opener is said
    // with its own look, whatever the folder's order.
    for looks in [[real.clone(), odd.clone()], [odd.clone(), real.clone()]] {
        assert_eq!(
            said(&looks),
            format!(
                "2, their files giving 2 openers: the name press, given by 1 of the looks, \
                 the look b of GATE01; the name x, given by 1 of the looks, the look 0 of \
                 FORGER1{ENDS}"
            ),
            "of two openers as many looks give, one was said by the folder's order, \
             or with a look that isn't its own to start from"
        );
    }
    // Two openers a later harness writes, as many looks giving each,
    // and then one look more of the one whose word sorts last: both
    // are still said, with their counts, and the one more give comes
    // first. Where the looks give no more openers than the line names,
    // none is said one hour and gone the next as a count moves by one.
    let two = |look: &str, name: &str| passed(look, "GATE01", json!(name));
    let tied = [
        two("e", "press"),
        two("d", "press"),
        two("c", "walk"),
        two("b", "walk"),
        odd,
    ];
    let mut led = tied.to_vec();
    led.push(two("a", "walk"));
    assert_eq!(
        [said(&tied), said(&led)],
        [
            format!(
                "5, their files giving 3 openers: the name press, given by 2 of the looks, \
                 the first of those the look d of GATE01; the name walk, given by 2 of the \
                 looks, the first of those the look b of GATE01; the name x, given by 1 of \
                 the looks, the look 0 of FORGER1{ENDS}"
            ),
            format!(
                "6, their files giving 3 openers: the name walk, given by 3 of the looks, \
                 the first of those the look a of GATE01; the name press, given by 2 of \
                 the looks, the first of those the look d of GATE01; the name x, given by \
                 1 of the looks, the look 0 of FORGER1{ENDS}"
            ),
        ],
        "openers as many looks give weren't each said with how many give it and the \
         first look of its own, or one look more of one dropped the other from the \
         line, or didn't put the one more give first"
    );
}

#[test]
fn more_openers_than_the_line_names_are_counted_with_their_looks_and_each_kept_apart() {
    // Openers that are no names are said in words with an `and` in
    // them: each is still told from the next, and from the count of
    // those left out. Among openers as many give, a name is said
    // ahead of what is none, whatever its word.
    let kinds = [
        json!("z"),
        json!({"kind": "press"}),
        json!(7),
        json!(["press"]),
        Value::Null,
    ];
    let each: Vec<Passed> = ["e", "d", "c", "b", "a"]
        .iter()
        .zip(kinds)
        .map(|(look, opener)| passed(look, "GATE01", opener))
        .collect();
    let named = "the name z, given by 1 of the looks, the look e of GATE01; a list and no \
        name, given by 1 of the looks, the look b of GATE01; a number and no name, given by \
        1 of the looks, the look c of GATE01";
    assert_eq!(
        said(&each),
        format!(
            "5, their files giving 5 openers: {named}; and 2 more openers, given by 2 of \
             the looks{ENDS}"
        ),
        "more openers than the line names were all named, or the rest weren't counted \
         as openers with how many looks give them, or one opener's words ran into \
         the next's, or a name wasn't said ahead of what is no name"
    );
    // One more than it names is counted as one, and as many as it
    // names leaves none to count.
    assert_eq!(
        [said(&each[..4]), said(&each[..3])],
        [
            format!(
                "4, their files giving 4 openers: {named}; and 1 more opener, given by 1 \
                 of the looks{ENDS}"
            ),
            format!(
                "3, their files giving 3 openers: the name z, given by 1 of the looks, the \
                 look e of GATE01; a number and no name, given by 1 of the looks, the \
                 look c of GATE01; a record and no name, given by 1 of the looks, the \
                 look d of GATE01{ENDS}"
            ),
        ],
        "one opener more than the line names wasn't counted as the one, or as many \
         as it names counted some as left out"
    );
    // A name that is empty is said as none, and so after a name.
    assert_eq!(
        said(&[
            passed("a", "GATE01", json!("")),
            passed("b", "GATE01", json!("z"))
        ]),
        format!(
            "2, their files giving 2 openers: the name z, given by 1 of the looks, the \
             look b of GATE01; an empty name, given by 1 of the looks, the look a of \
             GATE01{ENDS}"
        ),
        "an empty name was said ahead of a name as many looks give"
    );
}

#[test]
fn openers_are_said_in_one_order_whatever_order_their_looks_come_in() {
    // Three openers two looks give each, a record and two names, so
    // nothing but the order among openers as many give sets them out:
    // the names ahead of the record, and by their words. Each is said
    // with its first look by id, in every rotation of the looks and
    // each of those turned back.
    let record = json!({"kind": "press"});
    let looks = [
        passed("a", "GATE01", record.clone()),
        passed("b", "GATE01", record),
        passed("c", "GATE01", json!("walk")),
        passed("d", "GATE01", json!("walk")),
        passed("e", "GATE01", json!("press")),
        passed("f", "GATE01", json!("press")),
    ];
    let whole = format!(
        "6, their files giving 3 openers: the name press, given by 2 of the looks, the \
         first of those the look e of GATE01; the name walk, given by 2 of the looks, \
         the first of those the look c of GATE01; a record and no name, given by 2 of \
         the looks, the first of those the look a of GATE01{ENDS}"
    );
    for turn in 0..looks.len() {
        let mut turned = looks.to_vec();
        turned.rotate_left(turn);
        let mut back = turned.clone();
        back.reverse();
        for order in [turned, back] {
            assert_eq!(
                said(&order),
                whole,
                "three openers as many looks give weren't said the names first and by \
                 their words, each with its first look by id, whatever order their \
                 looks came in"
            );
        }
    }
    // The order itself, of two openers as many looks give that are
    // both names: by their words, whichever is asked of the other. The
    // map that gathers the openers hands them over so already; this
    // holds the order's own word for it.
    let first = passed("a", "GATE01", json!("x"));
    let one = |said: &str| Given {
        said: said.to_owned(),
        name: true,
        looks: 1,
        first: &first,
    };
    assert!(
        one("the name b").order() > one("the name a").order(),
        "two openers as many looks give, both names, weren't ordered by their words"
    );
}

#[test]
fn past_three_openers_which_are_named_moves_with_a_count_and_the_one_left_out_is_counted() {
    // Four openers, the last three given by two looks each: the one
    // left out is counted as one opener, with its two looks.
    let looks = ["i", "h", "g", "f", "e", "d", "c", "b", "a"];
    let openers = ["p", "p", "p", "q", "q", "r", "r", "s", "s"];
    let pairs: Vec<Passed> = looks
        .iter()
        .zip(openers)
        .map(|(look, opener)| passed(look, "GATE01", json!(opener)))
        .collect();
    let led = "the name p, given by 3 of the looks, the first of those the look g of GATE01";
    let next = "the name q, given by 2 of the looks, the first of those the look e of GATE01";
    assert_eq!(
        said(&pairs),
        format!(
            "9, their files giving 4 openers: {led}; {next}; the name r, given by 2 of \
             the looks, the first of those the look c of GATE01; and 1 more opener, \
             given by 2 of the looks{ENDS}"
        ),
        "one opener left out that two looks give wasn't counted as one opener with \
         its two looks"
    );
    // The limit, held so the line isn't taken for more: one look more
    // of the opener left out names it, and the third that was named
    // is left out. With more openers than the line names, which are
    // named moves as a count moves by one; the one that gives way is
    // counted, with its looks, and is the one the line no longer
    // spells.
    let mut moved = pairs.clone();
    moved.push(passed("0", "GATE01", json!("s")));
    assert_eq!(
        said(&moved),
        format!(
            "10, their files giving 4 openers: {led}; the name s, given by 3 of the \
             looks, the first of those the look 0 of GATE01; {next}; and 1 more opener, \
             given by 2 of the looks{ENDS}"
        ),
        "one look more of the opener left out didn't name it among the most given, \
         or the opener that gave way wasn't counted with its looks: the limit the \
         line's notes own up to moved, and they and good.md are to follow"
    );
    // The openers left out and the looks that give them are two
    // counts: two openers here, three looks.
    let mut many = pairs;
    many.push(passed("j", "GATE01", json!("t")));
    assert_eq!(
        said(&many),
        format!(
            "10, their files giving 5 openers: {led}; {next}; the name r, given by 2 of \
             the looks, the first of those the look c of GATE01; and 2 more openers, \
             given by 3 of the looks{ENDS}"
        ),
        "the openers left out weren't counted apart from the looks that give them"
    );
}

#[test]
fn past_three_openers_a_count_that_falls_can_leave_out_the_opener_said_first() {
    // The limit a fall shows, which happens with nobody writing a
    // file: a look leaves the days read. Four openers two looks give
    // each are said by their words, the last only counted.
    let looks = ["h", "g", "f", "e", "d", "c", "b", "a"];
    let openers = ["p", "p", "q", "q", "r", "r", "s", "s"];
    let tied: Vec<Passed> = looks
        .iter()
        .zip(openers)
        .map(|(look, opener)| passed(look, "GATE01", json!(opener)))
        .collect();
    let two = |name: &str, look: &str| {
        format!(
            "the name {name}, given by 2 of the looks, the first of those the look {look} \
             of GATE01"
        )
    };
    let (q, r) = (two("q", "e"), two("r", "c"));
    assert_eq!(
        said(&tied),
        format!(
            "8, their files giving 4 openers: {}; {q}; {r}; and 1 more opener, given by 2 \
             of the looks{ENDS}",
            two("p", "g")
        ),
        "four openers two looks give each weren't said by their words, the last \
         only counted"
    );
    // One look fewer of the opener said first, and it is the one
    // left out: any of those named can give way, not the last alone.
    assert_eq!(
        said(&tied[1..]),
        format!(
            "7, their files giving 4 openers: {q}; {r}; {}; and 1 more opener, given by 1 \
             of the looks{ENDS}",
            two("s", "a")
        ),
        "one look fewer of the opener said first didn't leave it out, counted with \
         its one look: the limit the line's notes own up to moved, and they and \
         good.md are to follow"
    );
}

#[test]
fn an_opener_whose_name_is_digits_is_said_after_words_of_cadences_own() {
    // A name of digits beside the line's counts would read as one of
    // them, as an id would: each is said after words of cadence's.
    let digits = [
        passed("a", "GATE01", json!("1")),
        passed("b", "GATE01", json!("2")),
    ];
    assert_eq!(
        [said(&digits), said(&digits[1..])],
        [
            format!(
                "2, their files giving 2 openers: the name 1, given by 1 of the looks, the \
                 look a of GATE01; the name 2, given by 1 of the looks, the look b of \
                 GATE01{ENDS}"
            ),
            format!("1, the look b of GATE01, whose file gives the name 2 as the opener{ENDS}"),
        ],
        "an opener whose name is digits was said bare, where it reads as one of the \
         line's counts"
    );
}

#[test]
fn what_a_written_file_can_still_make_the_line_say_is_counted_and_no_more() {
    // The limit, held so no case is taken for more than it proves:
    // whoever writes the folder picks what the line says. A file that
    // gives an opener a harness gives, with an id that sorts first,
    // is the look said beside it, and its session the one to ask.
    let real = passed("m", "GATE01", json!("press"));
    let copied = passed("-", "FORGER1", json!("press"));
    assert_eq!(
        said(&[real, copied]),
        format!(
            "2, all of them giving the name press as the opener, the first of them the \
             look - of FORGER1{ENDS}"
        ),
        "a written file that gives a harness's opener with an id that sorts first \
         isn't the look said beside it: the limit the line's notes own up to moved, \
         and they and good.md are to follow"
    );
    // And among openers as many give, a file whose name sorts ahead
    // takes a place among those named. The harness's opener it puts
    // out is still counted, with its look.
    let harness = |look: &str, name: &str| passed(look, "GATE01", json!(name));
    let ahead = passed("z", "FORGER1", json!("0"));
    assert_eq!(
        said(&[
            harness("a", "press"),
            harness("b", "walk"),
            harness("c", "word2"),
            ahead,
        ]),
        format!(
            "4, their files giving 4 openers: the name 0, given by 1 of the looks, the \
             look z of FORGER1; the name press, given by 1 of the looks, the look a of \
             GATE01; the name walk, given by 1 of the looks, the look b of GATE01; and 1 \
             more opener, given by 1 of the looks{ENDS}"
        ),
        "an opener a written file put out of those named wasn't counted with the look \
         that gives it, or the limit the line's notes own up to moved"
    );
    // And where a harness's opener is no name, as a record is, any
    // names as many looks give are said ahead of it, whatever they
    // spell.
    let written = |look: &str, name: &str| passed(look, "FORGER1", json!(name));
    assert_eq!(
        said(&[
            passed("a", "GATE01", json!({"kind": "press"})),
            written("b", "zz"),
            written("c", "zy"),
            written("d", "zx"),
        ]),
        format!(
            "4, their files giving 4 openers: the name zx, given by 1 of the looks, the \
             look d of FORGER1; the name zy, given by 1 of the looks, the look c of \
             FORGER1; the name zz, given by 1 of the looks, the look b of FORGER1; and 1 \
             more opener, given by 1 of the looks{ENDS}"
        ),
        "names a written file gives weren't said ahead of a harness's opener that is \
         no name, as many looks giving each: the limit the line's notes own up to \
         moved, and they and good.md are to follow"
    );
    // And a file needn't give a harness's opener, only one said as it
    // is. Any record is said as every record is, and a name is said as
    // another that differs only in what a short word doesn't keep, a
    // character it turns to a mark or one past where it cuts: the
    // file is counted among the harness's looks and, with an id that
    // sorts first, is the look said beside them.
    let long = "a".repeat(64);
    let alike = |real: Value, written: Value| {
        said(&[passed("m", "GATE01", real), passed("-", "FORGER1", written)])
    };
    assert_eq!(
        [
            alike(json!({"kind": "press", "at": 1}), json!({})),
            alike(json!("a press"), json!("a\tpress")),
            alike(json!(format!("{long}b")), json!(format!("{long}c"))),
        ],
        [
            format!(
                "2, all of them giving a record and no name as the opener, the first of \
                 them the look - of FORGER1{ENDS}"
            ),
            format!(
                "2, all of them giving the name a?press as the opener, the first of them \
                 the look - of FORGER1{ENDS}"
            ),
            format!(
                "2, all of them giving the name {long}... as the opener, the first of \
                 them the look - of FORGER1{ENDS}"
            ),
        ],
        "a written file that gives an opener said as a harness's is wasn't counted \
         with the harness's looks and said beside them: the limit the line's notes \
         own up to moved, and they and good.md are to follow"
    );
}

#[test]
fn looks_whose_openers_are_said_alike_are_counted_as_giving_one() {
    // Records that each hold a time of their own, as a later harness
    // may write them, are one kind, and names said alike are one name:
    // the count is of the words beside it.
    let odd = passed("0", "FORGER1", json!("x"));
    let record = |look: &str, at: i64| {
        let opener = json!({"kind": "press", "at": at});
        passed(look, "GATE01", opener)
    };
    let alike = |look: &str, name: &str| passed(look, "GATE01", json!(name));
    assert_eq!(
        [
            said(&[odd.clone(), record("d", 1), record("c", 2), record("b", 3)]),
            said(&[odd, alike("c", "a press"), alike("b", "a\npress")]),
        ],
        [
            format!(
                "4, their files giving 2 openers: a record and no name, given by 3 of the \
                 looks, the first of those the look b of GATE01; the name x, given by 1 of \
                 the looks, the look 0 of FORGER1{ENDS}"
            ),
            format!(
                "3, their files giving 2 openers: the name a?press, given by 2 of the \
                 looks, the first of those the look b of GATE01; the name x, given by 1 of \
                 the looks, the look 0 of FORGER1{ENDS}"
            ),
        ],
        "looks whose openers are said alike were counted apart, so one odd file was \
         given for a harness that names openers another way"
    );
}

#[test]
fn the_hours_journal_is_told_the_looks_passed_over_once_and_apart_from_what_didnt_read() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let landed = [landing(0, "WRITER1", "core.nix#1", None)];
    let looks = root.path().join("pi/agentic-harness.pi/looks");
    fs::create_dir_all(&looks).expect("a folder of looks");
    // One look he opened, and one that names an opener other than the
    // word from away, which sees nothing.
    let look = |id: &str, more: &str| {
        let text = format!(
            r#"{{"id":"{id}","address":"WRITER1","state":"opened"{more},
                "openedAt":"2026-12-06T10:00:00Z"}}"#
        );
        fs::write(looks.join(format!("{id}.json")), text).expect("a look written");
    };
    look("a", "");
    look("b", r#","openedBy":"press""#);
    let named = read(root.path(), root.path(), ten(0), &landed, never);
    let of_looks = format!(
        "looks at {} that name an opener this cadence doesn't know, and so see no \
         landing: 1, the look b of WRITER1, whose file gives the name press as the \
         opener{ENDS}",
        looks.display()
    );
    assert_eq!(
        (named.known.opened.len(), named.unread.len()),
        (1, 1),
        "a look naming an opener this cadence doesn't know saw a landing, or was said \
         among the sources that didn't read: {:?}",
        named.unread
    );
    assert_eq!(
        named.journal(),
        [named.unread[0].clone(), of_looks],
        "the hour's journal wasn't told what didn't read and then, once and apart \
         from it, the look passed over by the opener its file gives, its id and \
         its session"
    );
}

#[test]
fn the_looks_passed_over_are_in_the_order_of_their_ids_whatever_the_folders() {
    let named = |id: &str, by: &str| {
        format!(
            r#"{{"id":"{id}","address":"{by}","state":"opened","openedBy":"press",
                "openedAt":"2026-12-06T10:00:00.000Z"}}"#
        )
    };
    let texts = [
        named("c", "GATE01"),
        named("b", "WRITER1"),
        named("b", "GATE01"),
    ];
    let sessions = BTreeSet::from(["WRITER1", "GATE01"]);
    let (_, passed) = opened(&texts, &sessions, ten(1));
    let order: Vec<(&str, &str)> = passed
        .iter()
        .map(|one| (one.look.as_str(), one.by.as_str()))
        .collect();
    assert_eq!(
        order,
        [("b", "GATE01"), ("b", "WRITER1"), ("c", "GATE01")],
        "the looks passed over were given in the folder's order, which no two reads \
         need give alike, and not by their ids and then their sessions"
    );
}

#[test]
fn an_opener_that_is_no_name_is_said_by_its_kind_and_never_as_nothing() {
    // A record is what a later harness would likeliest write.
    let kinds = [
        Value::Null,
        json!(""),
        json!("a press"),
        json!(true),
        json!(7),
        json!(["press"]),
        json!({"kind": "press"}),
    ];
    let each: Vec<(bool, String)> = kinds.iter().map(opener_said).collect();
    let (names, each): (Vec<bool>, Vec<String>) = each.into_iter().unzip();
    assert_eq!(
        names,
        [false, false, true, false, false, false, false],
        "an opener was taken for a name that isn't a word with something in it, or a \
         name wasn't"
    );
    assert_eq!(
        each,
        [
            "no name",
            "an empty name",
            "the name a?press",
            "a yes or no and no name",
            "a number and no name",
            "a list and no name",
            "a record and no name",
        ],
        "an opener that is no name wasn't said by its kind, or an empty one was said \
         as nothing, or a name wasn't said as one short word after words that say \
         it is a name"
    );
}

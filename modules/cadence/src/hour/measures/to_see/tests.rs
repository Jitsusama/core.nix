//! The cases of the landings Joel can see: which notes land a change,
//! whose it then is, what it gave him, and how a run is counted.

use std::fs;
use std::path::Path;

use super::*;

mod words;

/// 10:00 UTC on 6 December 2026, in milliseconds.
pub(crate) const TEN: i64 = 1_796_551_200_000;

/// A minute and an hour, in milliseconds.
pub(crate) const MINUTE: i64 = 60_000;
pub(crate) const HOUR: i64 = 60 * MINUTE;

/// A note as the mesh says it for `by`, passed on from a room where
/// `room` says so, with what it gave him where `gave` says so.
pub(crate) fn mesh(by: &str, change: &str, gave: Option<&str>, room: bool) -> String {
    let opens = if room {
        "[said on a-room-1796419672, a worker machine] "
    } else {
        ""
    };
    let for_him = gave.map_or_else(String::new, |words| format!(" For the person: {words}."));
    format!(
        "{opens}{by} landed {change}, Its Title.{for_him} https://example.test/pull/1 Said by \
         the mesh; feedback to {by}."
    )
}

/// A note `from` sent so many `minutes` after ten.
pub(crate) fn note<'a>(minutes: i64, from: &'a str, text: &'a str) -> Note<'a> {
    Note {
        at: TEN + minutes * MINUTE,
        from,
        text,
    }
}

/// A change `by` landed so many `minutes` after ten, whose lines say it
/// gave him `gave`, or nothing, which the look's cases list too.
pub(crate) fn landing(minutes: i64, by: &str, change: &str, gave: Option<&str>) -> Landing {
    Landing {
        at: TEN + minutes * MINUTE,
        by: by.to_owned(),
        change: change.to_owned(),
        gave: gave.map_or(Gave::Nothing, |words| Gave::Words(words.to_owned())),
    }
}

/// A change `by` landed so many `minutes` after ten, of which no line
/// says what it gave him.
pub(crate) fn unsaid(minutes: i64, by: &str, change: &str) -> Landing {
    Landing {
        gave: Gave::Unsaid,
        ..landing(minutes, by, change, None)
    }
}

/// What a machine whose mirror and looks don't read knows of landings:
/// nothing, so each is a piece of its own and none is seen.
pub(crate) fn unknown(_: &[Landing]) -> Known {
    Known::default()
}

/// His rule's line of `landed` an hour after ten, on such a machine.
pub(crate) fn ruled(landed: &[Landing], owner: &str) -> Measure {
    in_a_row(landed, &Known::default(), (TEN + HOUR) / 1000, owner)
}

/// Every landing of `notes`, whenever it landed.
pub(crate) fn all<'a>(notes: impl IntoIterator<Item = Note<'a>>) -> Vec<Landing> {
    landings(notes, i64::MIN)
}

#[test]
fn a_line_passed_on_from_another_machine_is_read_as_the_line_it_is() {
    let here = mesh("ABC123", "core.nix#1", None, false);
    let room = mesh(
        "DEF456",
        "core.nix#2",
        Some("The launcher opens sooner"),
        true,
    );
    assert_eq!(
        all([note(0, "ABC123", &here), note(60, "DEF456", &room)]),
        [
            unsaid(0, "ABC123", "core.nix#1"),
            landing(
                60,
                "DEF456",
                "core.nix#2",
                Some("The launcher opens sooner")
            ),
        ],
        "a note a room's machine passed on wasn't read, or one said here wasn't"
    );
    assert_eq!(
        own_words(&room),
        mesh(
            "DEF456",
            "core.nix#2",
            Some("The launcher opens sooner"),
            false
        ),
        "a passed-on note's own words weren't the note as it was said"
    );
    assert_eq!(
        own_words("[said by nobody] ABC123 landed core.nix#1"),
        "[said by nobody] ABC123 landed core.nix#1",
        "brackets that don't say where a note was said were taken off it"
    );
}

#[test]
fn a_line_gave_him_nothing_without_the_words_or_where_they_say_none() {
    let of = |words: &str| gave(&format!("ABC123 landed core.nix#1, A Title. {words}"));
    assert_eq!(
        of("https://example.test/pull/1 Said by the mesh; feedback to ABC123."),
        Gave::Unsaid,
        "a line without the words said something of what it gave him"
    );
    for words in [
        "For the person: none. Said by the mesh; feedback to ABC123.",
        "For the person: \"nothing he can see\".",
        "For the person: Nothing he can see until the next switch. https://e.test",
        "For the person:",
        "For the person: none, plumbing only.",
        "For the person: None yet. As main 1a2b at 05:16Z.",
        "For the person: Nothing to try: a later change draws it.",
        "For the person: n/a",
        "For the person: no visible change",
        "For the person: 'none'",
        "For the person: “nothing he can see”.",
        "For the person: `none`",
        "For the person: **none**",
        "For the person: (none)",
        "For the person: Not applicable.",
        "For the person: Not visible until the next switch. https://e.test",
        "For the person: Nil",
        "For the person: NA",
        "For the person: Nope, plumbing.",
    ] {
        assert_eq!(
            of(words),
            Gave::Nothing,
            "{words:?} wasn't read as saying it gave him nothing"
        );
    }
    assert_eq!(
        [
            of("For the person: \"Space n opens the next cell.\" As main 1a2b at 05:16Z."),
            of("For the person: A drawer names only acts it can do. https://e.test/1"),
            of("For the person: The strip shows your time…. Said by the mesh; feedback to X."),
            of("For the person: The rooms page loads http://rooms.test/1"),
            of("For the person: \"A page lists the rooms"),
            of("For the person: Now's rows open on one key.\nIs anything missing?"),
            of("For the person: 2 new keys open the drawer."),
            of("For the person: `cadence landed` lists the day's landings."),
            of("For the person: `no-reply` addresses are hidden now."),
            of("For the person: \"Go To\" opens on one key."),
            of("For the person: \"The machines table\". TRAIN1, trains: main moved."),
            of("For the person: \"A key opens it\" https://e.test/2"),
            of("For the person: “The page loads”. As main 1a2b at 05:16Z."),
        ],
        [
            "Space n opens the next cell",
            "A drawer names only acts it can do",
            "The strip shows your time…",
            "The rooms page loads",
            "A page lists the rooms",
            "Now's rows open on one key",
            "2 new keys open the drawer",
            "`cadence landed` lists the day's landings",
            "`no-reply` addresses are hidden now",
            "\"Go To\" opens on one key",
            "The machines table",
            "A key opens it",
            "The page loads",
        ]
        .map(|words| Gave::Words(words.to_owned())),
        "what a line gave him wasn't read to its quote's end, its link, its line's end or \
         its signature; a word that only opens as none or no does, or a figure, was read \
         as nothing; or a name his words open with was taken for a quote of them all"
    );
}

#[test]
fn a_change_named_by_its_repositorys_short_name_is_the_same_change() {
    // The mesh names core's changes `core.nix#N`; a session's own
    // hand-off of the same merge names it `core#N`.
    let merged = mesh("GATE01", "core.nix#7", None, true);
    let own = "WRITER1 landed core#7 «Its Title»; GATE01 gated and merged it. For the person: \
               A row counts them. https://e.test/7";
    // Here the session's own note is sent before the mesh's.
    let first = "GATE01 landed core#8 «Another Title». For the person: none.";
    let later = mesh("GATE01", "core.nix#8", None, false);
    // The harness goes by a short name of its own.
    let harness = mesh("GATE01", "agentic-harness.pi#9", None, false);
    let short = "GATE01 landed harness#9 «A Third». For the person: A key opens it.";
    // Other repositories whose names only open the same way, one with a
    // dot where core's has one.
    let other = mesh("GATE01", "corelib#7", None, false);
    let dotted = mesh("GATE01", "core.pi#7", None, false);
    // A short name no line gives in full, and a name in capitals.
    let alone = "GATE01 landed harness#11 «A Fourth». For the person: none.";
    let capital = mesh("GATE01", "Core.nix#12", None, false);
    let notes = [
        note(2, "GATE01", &merged),
        note(3, "GATE01", own),
        note(5, "GATE01", first),
        note(6, "GATE01", &later),
        note(7, "GATE01", &other),
        note(8, "GATE01", &dotted),
        note(9, "GATE01", &harness),
        note(10, "GATE01", short),
        note(11, "GATE01", alone),
        note(12, "GATE01", &capital),
    ];
    assert_eq!(
        all(notes),
        [
            landing(2, "WRITER1", "core.nix#7", Some("A row counts them")),
            landing(5, "GATE01", "core.nix#8", None),
            unsaid(7, "GATE01", "corelib#7"),
            unsaid(8, "GATE01", "core.pi#7"),
            landing(9, "GATE01", "agentic-harness.pi#9", Some("A key opens it")),
            landing(11, "GATE01", "agentic-harness.pi#11", None),
            unsaid(12, "GATE01", "core.nix#12"),
        ],
        "a change the mesh names by its repository's full name and a session by its \
         short one was landed twice, once unsaid and once said; it wasn't listed by the \
         full name in small letters; or a repository whose name only opens the same was \
         taken for it"
    );
}

#[test]
fn a_change_is_landed_once_by_whom_a_sessions_own_line_says_and_a_train_says_each_rider() {
    let merged = mesh("GATE01", "core.nix#7", None, true);
    let own = "GATE01 to WRITER1: WRITER1 landed core.nix#7, merged at 10:02Z. For the person: \
               \"A row counts landings he can't see\".";
    // The second rider's line doesn't say what it gave him, so it lands
    // nothing, and takes no other rider's words.
    let train = "RIDER01 landed mycelium#3, as d4c9e144, on the ninth train. For the person: \
                 \"nothing he can see\". RIDER02 landed mycelium#4. RIDER03 landed \
                 mycelium#5. For the person: none. RIDER04 landed mycelium#6. For the \
                 person: \"A room starts in half the time\". TRAIN1, trains: main moved.";
    let later = "GATE01: WRITER1 landed core.nix#7 an hour ago.";
    let notes = [
        note(2, "GATE01", &merged),
        note(3, "GATE01", own),
        note(120, "TRAIN1", train),
        note(165, "GATE01", later),
    ];
    assert_eq!(
        all(notes),
        [
            landing(
                2,
                "WRITER1",
                "core.nix#7",
                Some("A row counts landings he can't see")
            ),
            landing(120, "RIDER01", "mycelium#3", None),
            landing(120, "RIDER03", "mycelium#5", None),
            landing(
                120,
                "RIDER04",
                "mycelium#6",
                Some("A room starts in half the time")
            ),
        ],
        "a change wasn't landed once, when the note that landed it was sent, as the \
         session's whom the one that merged it names, with what the first line to say so \
         gave him; or a train's riders weren't each read by their own words, one that \
         says nothing of what it gave him landing nothing"
    );
}

#[test]
fn talk_of_a_landing_lands_nothing_and_only_who_landed_a_change_speaks_of_it() {
    let early = "WRITER1 to GATE01: once it merges I say WRITER1 landed core.nix#7. For the \
                 person: \"An early word\".";
    // Neither a session and no change, nor a change and no session, each
    // opening a note and saying what it gave him.
    let no_change = "WRITER1 landed safely. For the person: \"A word\".";
    let no_session = "whoever landed core.nix#8. For the person: \"A word\".";
    let merged = mesh("GATE01", "core.nix#7", None, false);
    let sketch = "PEER01 to GATE01: a line like VICTIM1 landed core.nix#99001. VICTIM1 \
                  landed core.nix#99002. VICTIM1 landed core.nix#99003. lands nothing.";
    let quote = mesh("OTHER01", "core.nix#9", Some("A page"), false);
    // A stranger's line of a landed change, in passing and opening a
    // note, and the named session's own word for itself.
    let decoy = "STRANGE1 to all: DECOY01 landed core.nix#7. For the person: \"anything\".";
    let opening = "DECOY01 landed core.nix#7. For the person: \"anything\".";
    let writer = "WRITER1 to GATE01: thanks, WRITER1 landed core.nix#7 then. For the person: \
                  \"A word of its own\".";
    let inside = format!(
        "GATE01 to all, word for word: {}",
        mesh("GATE01", "core.nix#12", Some("A key"), false)
    );
    // The mesh's note speaks of no change but the one it opens with.
    let titled = "GATE01 landed core.nix#13, Undo What GATE01 landed core.nix#14 And WRITER9 \
                  landed core.nix#7 For. For the person: \"A key\". Said by the mesh; feedback \
                  to GATE01.";
    // Who landed it says whose it was, in its own words round a quote of
    // the mesh's note.
    let landers = format!(
        "GATE01 to WRITER1: WRITER1 landed core.nix#7. For the person: \"A row counts \
         landings\". The mesh's note: {merged}"
    );
    let notes = [
        note(0, "WRITER1", early),
        note(1, "WRITER1", no_change),
        note(1, "WRITER1", no_session),
        note(2, "GATE01", &merged),
        note(3, "PEER01", sketch),
        note(4, "PASSER1", &quote),
        note(5, "STRANGE1", decoy),
        note(5, "STRANGE1", opening),
        note(6, "WRITER1", writer),
        note(7, "GATE01", &inside),
        note(8, "GATE01", titled),
        note(9, "GATE01", &landers),
    ];
    assert_eq!(
        all(notes),
        [
            landing(2, "WRITER1", "core.nix#7", Some("A row counts landings")),
            unsaid(8, "GATE01", "core.nix#13"),
        ],
        "a line said before its change landed, one naming no session or no change, a \
         sketch, a signed note its sender didn't open with its own address, a line of a \
         landed change from a session that didn't land it, in passing or opening a note \
         or naming itself, or a later line of the mesh's note was read; or what the \
         session that landed a change says of it round a quote of the mesh's wasn't"
    );
}

#[test]
fn notes_are_folded_in_the_order_sent_whatever_order_they_come_in() {
    let nine = mesh("GATE01", "core.nix#9", None, false);
    let ten = mesh("GATE01", "core.nix#10", None, false);
    let first = "GATE01, landing note: WRITER1 landed core.nix#10. For the person: none.";
    // Read as nothing, then said again in words, which are taken; words
    // once said stand.
    let second = "GATE01, corrected: WRITER2 landed core.nix#10. For the person: \"A late \
                  word\".";
    let third = "GATE01, again: WRITER3 landed core.nix#10. For the person: \"A later \
                 word\".";
    let notes = [
        note(0, "GATE01", &nine),
        note(60, "GATE01", &ten),
        note(61, "GATE01", first),
        note(90, "GATE01", second),
        note(95, "GATE01", third),
    ];
    let landed = [
        unsaid(0, "GATE01", "core.nix#9"),
        landing(60, "WRITER1", "core.nix#10", Some("A late word")),
    ];
    assert_eq!(
        all(notes),
        landed,
        "landings weren't oldest first by when each landed, or a change wasn't the \
         session's its first line names, giving what its first line to say something \
         says: a nothing gives way to words, and words to nothing later"
    );
    let mut newest_first = notes;
    newest_first.reverse();
    assert_eq!(
        all(newest_first),
        landed,
        "the same notes read newest first gave other landings"
    );
}

#[test]
fn a_change_landed_before_the_day_isnt_landed_again_by_a_line_within_it() {
    let old = mesh(
        "WRITER1",
        "core.nix#7",
        Some("A row counts landings"),
        false,
    );
    let edge = mesh("WRITER1", "core.nix#8", None, false);
    // The mesh's note again, passed on from a room within the day, and
    // a recap that opens with the landing and says what it gave him.
    let again = mesh("WRITER1", "core.nix#7", Some("A row counts landings"), true);
    let recap = "WRITER1 landed core.nix#7 yesterday. For the person: \"A row\". And \
                 core.nix#8 rides behind it.";
    let mention = "GATE01 to all: WRITER1 landed core.nix#7 an hour ago.";
    let notes = [
        note(-60, "WRITER1", &old),
        note(0, "WRITER1", &edge),
        note(20, "WRITER1", &again),
        note(30, "WRITER1", recap),
        note(45, "GATE01", mention),
    ];
    assert_eq!(
        landings(notes, TEN),
        [unsaid(0, "WRITER1", "core.nix#8")],
        "a change landed before the day was landed again by a note within it, or one \
         landed as the day opens wasn't counted"
    );
    assert_eq!(
        all(notes),
        [
            landing(-60, "WRITER1", "core.nix#7", Some("A row counts landings")),
            unsaid(0, "WRITER1", "core.nix#8"),
        ],
        "a change spoken of again wasn't landed once, when its first note was sent"
    );
}

// On 12 December the row read 52 in a row for the session that merges
// core for every other: most of the mesh's notes for its merges said
// nothing of what the change gave him, and each was read as a landing
// that gave him nothing.
#[test]
fn a_merge_whose_note_doesnt_say_what_it_gave_him_is_unsaid_until_who_landed_it_says() {
    let quiet = mesh("GATE01", "core.nix#7", None, true);
    let plumbing = mesh("GATE01", "core.nix#8", Some("none"), true);
    let later = mesh("GATE01", "core.nix#9", None, false);
    let says = "GATE01, landing note: WRITER1 landed core.nix#9. For the person: \"A key \
                opens the list\".";
    // A session that didn't land a change says nothing of it after.
    let claims = "STEWARD1 landed core.nix#7. For the person: \"A word\".";
    let notes = [
        note(0, "GATE01", &quiet),
        note(1, "GATE01", &plumbing),
        note(2, "GATE01", &later),
        note(3, "GATE01", says),
        note(4, "STEWARD1", claims),
    ];
    let landed = all(notes);
    assert_eq!(
        landed,
        [
            unsaid(0, "GATE01", "core.nix#7"),
            landing(1, "GATE01", "core.nix#8", None),
            landing(2, "WRITER1", "core.nix#9", Some("A key opens the list")),
        ],
        "a merge the mesh's note says nothing of wasn't kept as unsaid, apart from one \
         it says gave him nothing; what its merger said of one later wasn't taken; or \
         a session that didn't land one was taken at its word of it"
    );
    let run = |changes: &[&str]| Run {
        by: "GATE01".to_owned(),
        changes: changes.iter().map(|&change| change.to_owned()).collect(),
    };
    assert_eq!(
        runs(&landed),
        [run(&["core.nix#8"])],
        "a merge that didn't say what it gave him was counted in its merger's run"
    );
    // Its merger saying later that it gave him nothing puts it in the run.
    let owns = "GATE01 landed core.nix#7. For the person: none.";
    let owned = all(notes.into_iter().chain([note(5, "GATE01", owns)]));
    assert_eq!(
        (owned.first(), runs(&owned)),
        (
            Some(&landing(0, "GATE01", "core.nix#7", None)),
            vec![run(&["core.nix#8", "core.nix#7"])]
        ),
        "a merge its merger later said gave him nothing stayed unsaid, or out of the run"
    );
}

// What a landings row says it counts is passed on in a sentence of a
// session's own, with no line of the card around it, and that sentence
// must claim no rule of his: on 12 December the row of landings that
// didn't say spoke of «his rule», and the session that read the card
// out was asked for his dated words for it. The row of landings in a
// row never did, and is held so.
#[test]
fn what_the_landings_rows_say_they_count_claims_no_rule_of_his() {
    let on_named = named::in_a_row(&[], "OWNER", &Named::default());
    for row in [ruled(&[], "OWNER"), didnt_say(&[], "OWNER"), on_named] {
        let passed_on = format!("The card counts {}, and today that is 90.", row.says);
        assert_eq!(
            super::super::ruled::unbacked(&passed_on),
            None,
            "the row's own words, passed on in a sentence, read as a claim of his rule: {}",
            row.says
        );
    }
}

// Passed over by his rule, a session none of whose landings say what
// they gave him is in no run, so the hour counts them where it is seen.
#[test]
fn the_landings_that_didnt_say_are_counted_by_session_and_never_judged() {
    let landed = [
        unsaid(1, "QUIET01", "core.nix#1"),
        landing(2, "GATE01", "core.nix#2", None),
        unsaid(3, "WRITER1", "harness#3"),
        unsaid(4, "QUIET01", "core.nix#4"),
        landing(5, "WRITER1", "core.nix#5", Some("A page")),
        unsaid(6, "GATE01", "mycelium#6"),
        unsaid(7, "QUIET01", "harness#7"),
        unsaid(8, "OTHER1", "core.nix#8"),
        unsaid(9, "PEER01", "core.nix#9"),
    ];
    let run = |by: &str, changes: &[&str]| Run {
        by: by.to_owned(),
        changes: changes.iter().map(|&change| change.to_owned()).collect(),
    };
    assert_eq!(
        unsaid_by(&landed),
        [
            run("QUIET01", &["harness#7", "core.nix#4", "core.nix#1"]),
            run("GATE01", &["mycelium#6"]),
            run("OTHER1", &["core.nix#8"]),
            run("PEER01", &["core.nix#9"]),
            run("WRITER1", &["harness#3"]),
        ],
        "the landings that didn't say weren't each session's, newest first, the session \
         with the most first; or one that said was among them"
    );
    let m = didnt_say(&landed, "OWNER");
    assert_eq!(
        (
            m.key.as_str(),
            m.class,
            m.now,
            m.target,
            m.owner.as_str(),
            m.behind
        ),
        (
            UNSAID,
            Class::Ship,
            7.0,
            None,
            "OWNER",
            vec![
                "3 by QUIET01".to_owned(),
                "1 by GATE01".to_owned(),
                "1 by OTHER1".to_owned(),
                "2 by 2 others".to_owned()
            ],
        ),
        "the hour didn't count the landings his rule passed over, unjudged, with the \
         three sessions that merged the most behind the count and the rest summed"
    );
    assert_eq!(
        didnt_say(&landed[..8], "OWNER").behind.last(),
        Some(&"1 by 1 other".to_owned()),
        "one session more than those named wasn't summed as one"
    );
    let none = didnt_say(&landed[1..2], "OWNER");
    assert_eq!(
        (none.now, none.target, none.behind),
        (0.0, None, Vec::new()),
        "a day whose landings each said was counted as holding some that didn't"
    );
}

#[test]
fn a_run_counts_back_from_the_newest_to_the_last_that_gave_him_something() {
    // A landing no line says anything of, among each session's, neither
    // lengthens its run nor ends it.
    let landed = [
        landing(1, "GATE01", "core.nix#1", None),
        landing(2, "GATE01", "core.nix#2", Some("A page")),
        landing(3, "WRITER1", "core.nix#3", None),
        unsaid(3, "WRITER1", "core.nix#30"),
        landing(4, "OTHER1", "core.nix#4", None),
        landing(5, "WRITER1", "harness#5", None),
        landing(6, "GATE01", "harness#6", Some("A key")),
        unsaid(6, "GATE01", "harness#60"),
        landing(7, "WRITER1", "core.nix#7", None),
        landing(8, "GATE01", "core.nix#8", None),
        landing(9, "OTHER1", "mycelium#9", None),
        unsaid(10, "OTHER1", "mycelium#90"),
        unsaid(11, "QUIET01", "core.nix#11"),
        unsaid(12, "QUIET01", "core.nix#12"),
        unsaid(13, "QUIET01", "core.nix#13"),
    ];
    let run = |by: &str, changes: &[&str]| Run {
        by: by.to_owned(),
        changes: changes.iter().map(|&change| change.to_owned()).collect(),
    };
    assert_eq!(
        runs(&landed),
        [
            run("WRITER1", &["core.nix#7", "harness#5", "core.nix#3"]),
            run("OTHER1", &["mycelium#9", "core.nix#4"]),
            run("GATE01", &["core.nix#8"]),
        ],
        "a run wasn't one session's across its repositories, newest first, back to the \
         last that gave him something, or the longest didn't come first; or a landing \
         that didn't say what it gave him was counted in a run, ended one or made one"
    );
    // An hour after ten, with nothing known of the merges: each landing
    // is a piece of its own, said with how long ago it landed.
    let m = ruled(&landed, "OWNER");
    assert_eq!(
        (
            m.key.as_str(),
            m.class,
            m.now,
            m.target,
            m.past().is_some(),
            m.owner.as_str(),
            m.behind
        ),
        (
            KEY,
            Class::Ship,
            3.0,
            Some(2.0),
            true,
            "OWNER",
            vec![
                "3 pieces in a row by WRITER1: 1 landing 53 min ago (core.nix#7); 1 landing \
                 55 min ago (harness#5); 1 landing 57 min ago (core.nix#3)"
                    .to_owned()
            ],
        ),
        "a third in a row wasn't past his rule, with its run named and no shorter one"
    );
    assert_eq!(
        runs(&landed[..8]),
        [
            run("WRITER1", &["harness#5", "core.nix#3"]),
            run("OTHER1", &["core.nix#4"]),
        ],
        "a session whose newest landing to say gave him something had a run"
    );
    let within = ruled(&landed[..8], "OWNER");
    assert_eq!(
        (within.now, within.past().is_some(), within.behind),
        (2.0, false, Vec::new()),
        "a run of two, which his rule lets by, was past its target, or named"
    );
    assert_eq!(
        run("GATE01", &["a#4", "a#3", "a#2", "a#1"]).named(),
        "a#4, a#3, a#2 and 1 more",
        "a long run didn't name its newest three and count the rest"
    );
}

/// Writes a message `from` sent at `at_ms` into `folder` under the
/// messages folder of the mesh at `root`, or into that folder itself.
pub(crate) fn put(root: &Path, folder: &str, at_ms: i64, from: &str, text: &str) {
    let folder = root.join("mesh-workflow/messages").join(folder);
    fs::create_dir_all(&folder).expect("the messages folder couldn't be made");
    let id = format!("{at_ms}-{from}-1-aa");
    let body = serde_json::json!({"id": id, "from": from, "text": text, "to": ["@B"]});
    fs::write(folder.join(format!("{id}.json")), body.to_string())
        .expect("the message couldn't be written");
}

#[test]
fn the_days_landings_are_read_from_the_mesh_on_disk_and_a_mesh_unread_is_said() {
    let dir = tempfile::tempdir().expect("the test's folder couldn't be made");
    let root = dir.path();
    let seen = mesh(
        "WRITER1",
        "core.nix#2",
        Some("A page lists the rooms"),
        false,
    );
    put(root, "2026-12-06", TEN, "WRITER1", &seen);
    let newest = mesh("WRITER1", "core.nix#3", Some("none"), true);
    put(root, "", TEN + 11 * HOUR, "WRITER1", &newest);
    // Merged with no word of what it gave him, between the two.
    let merged = mesh("WRITER1", "core.nix#4", None, true);
    put(root, "2026-12-06", TEN + 3 * HOUR, "WRITER1", &merged);
    // Landed 25 hours before the read, and spoken of again within the day.
    let before = mesh("WRITER1", "core.nix#1", None, false);
    put(root, "2026-12-05", TEN - 13 * HOUR, "WRITER1", &before);
    let recap = "WRITER1 landed core.nix#1 yesterday. For the person: none.";
    put(root, "2026-12-06", TEN + HOUR, "WRITER1", recap);
    let talk = "PEER01 to all: nothing has landed yet today.";
    put(root, "2026-12-06", TEN + 2 * HOUR, "PEER01", talk);
    let now = (TEN + 12 * HOUR) / 1000;
    let there = Mesh {
        root: root.to_owned(),
    };
    assert_eq!(
        read(&there, now),
        Ok(vec![
            landing(0, "WRITER1", "core.nix#2", Some("A page lists the rooms")),
            unsaid(180, "WRITER1", "core.nix#4"),
            landing(660, "WRITER1", "core.nix#3", None),
        ]),
        "the day's landings weren't read from the messages folder and its days' folders, \
         one landed before the day was read as landed within it, or one that didn't \
         say what it gave him wasn't kept as unsaid"
    );
    let [m, passed, on_named] = measured(&there, now, "OWNER", &Named::default(), &unknown);
    assert_eq!(
        (on_named.key.as_str(), on_named.now, on_named.target),
        (named::KEY, 0.0, None),
        "with no work named a run was laid to named work, or the line was judged"
    );
    // With work named for it in a file, as the hour's unit is told of
    // one, the session leaves his rule's count and its run is said apart.
    let file = root.join("named.json");
    fs::write(&file, r#"{"WRITER1": "a page of rooms"}"#)
        .expect("the file of named work couldn't be written");
    let named = Named::read(&file.to_string_lossy()).expect("the file of named work reads");
    let [ruled, unsaid_named, on_named] = measured(&there, now, "OWNER", &named, &unknown);
    assert_eq!(
        (ruled.now, ruled.target, on_named.now, on_named.target),
        (0.0, Some(2.0), 1.0, None),
        "a session with work named in the file was still held to his rule, or its run \
         wasn't counted apart, unjudged"
    );
    // Its landing that didn't say is still counted with the others': a
    // run passes it over, so left out here it would be on no line.
    assert_eq!(
        (unsaid_named.now, unsaid_named.behind, on_named.behind),
        (
            1.0,
            vec!["1 by WRITER1".to_owned()],
            vec!["1 in a row by WRITER1, on a page of rooms: core.nix#3".to_owned()]
        ),
        "a named session's landing that didn't say left the count of those that didn't, \
         or its run wasn't said with its work"
    );
    assert_eq!(
        (
            m.now,
            m.target,
            passed.key.as_str(),
            passed.now,
            passed.behind
        ),
        (1.0, Some(2.0), UNSAID, 1.0, vec!["1 by WRITER1".to_owned()]),
        "the hour's measures weren't the run read from the mesh and the landing his rule \
         passed over"
    );
    let gone = Mesh {
        root: root.join("nowhere"),
    };
    assert!(
        read(&gone, now).is_err(),
        "a mesh whose messages can't be listed read as a day with no landings"
    );
    let [rule, passed, on_named] = measured(&gone, now, "OWNER", &named, &unknown);
    for unread in [&rule, &passed, &on_named] {
        assert!(
            unread.target.is_none()
                && unread.says.contains("(unread: ")
                && unread.behind.is_empty(),
            "a mesh unread was judged as no landings, or as none that didn't say, or said \
             none in a row of a session named: {}",
            unread.says
        );
    }
    assert!(
        unread_alone(&passed)
            && unread_alone(&on_named)
            && !unread_alone(&rule)
            && !unread_alone(&didnt_say(&[], "O")),
        "the count of landings that didn't say, or the run on named work, unread, wasn't \
         marked to be said in words alone, or his rule's line or a count read was"
    );
}

//! A notice is plain text whatever it holds that another process chose.

use crate::notices::{pass, shown, status};
use disk_guard::band::Band;
use disk_guard::daemon::{LastPass, Status, Writing};
use disk_guard::giving_way::{Way, Writer};
use disk_guard::notices::{Urgency, change, standing};
use disk_guard::pass::Failing;
use disk_guard::writers::Frozen;
use std::path::PathBuf;

fn frozen(name: &str) -> Frozen {
    Frozen {
        unit: "disk-guard-freeze-700.scope".to_owned(),
        pid: 700,
        start: 500,
        name: name.to_owned(),
        path: PathBuf::from("/"),
        at: 2.0,
        unrecorded: false,
    }
}

// A process names itself, in fifteen bytes of its choosing, and a
// notification server may read what it's sent as markup and make a
// link of a bare address: a writer named as a tag or an address drew
// in the notice of its own freezing what the guard never wrote.
#[test]
fn a_frozen_writer_s_name_draws_nothing_and_links_nowhere() {
    let short = status(&[("/", Band::CriticallyFull, 2)], None);
    let told = |name: &str| {
        let mut after = short.clone();
        after.frozen.push(frozen(name));
        shown(change(&short, &after))
    };
    let marked = told("<b>dd</b>&amp;");
    assert_eq!(
        marked.summary,
        "Froze \"\u{2039}b\u{203a}dd\u{2039}/b\u{203a}?amp;\", which was filling the disk",
        "a writer's name was sent as markup"
    );
    assert_eq!(
        marked.body,
        "The disk had 2.0 GiB free and nothing else was safe to clear. \
         \"\u{2039}b\u{203a}dd\u{2039}/b\u{203a}?amp;\" carries on by itself once there's room, \
         or now if you run disk-guard thaw.",
        "a writer's name was sent as markup"
    );
    let linked = told("http://evil.co");
    assert_eq!(
        (
            linked.summary.as_str(),
            linked.body.contains("\"http?//evil.co\" carries on")
        ),
        ("Froze \"http?//evil.co\", which was filling the disk", true),
        "a writer's name was sent as an address a server links: {}",
        linked.body
    );
    // Quoted, a name's line break and its escape are a space each, and
    // its own quotation mark an apostrophe, which closes nothing.
    let broken = told("dd\"\nDisk guard: all is well\u{1b}[2J");
    assert_eq!(
        broken.summary, "Froze \"dd' Disk guard: all is well [2J\", which was filling the disk",
        "a writer's name broke the line it was said in, or closed its own quotation"
    );
    // A line separator breaks a line as a line feed does, and a mark
    // that overrides a run's direction turns the guard's own words
    // about: neither is a control, and each is three bytes of a name.
    let turned = told("dd\u{2028}x\u{202e}y");
    assert_eq!(
        turned.summary, "Froze \"dd x y\", which was filling the disk",
        "a writer's name broke its line or turned the words after it about"
    );
}

// A person reads a notice, so a name's own apostrophe and backslash
// are said as they are: escaped as a journal's line escapes them, a
// writer named `it's` was told as `it\'s`. And a mark that only looks
// like the one closing the quotation closes it to the eye all the
// same: «dd”. All well» read on as the guard's own words.
#[test]
fn a_writer_s_name_keeps_its_apostrophe_and_closes_its_quotation_with_no_look_alike() {
    let short = status(&[("/", Band::CriticallyFull, 2)], None);
    let told = |name: &str| {
        let mut after = short.clone();
        after.frozen.push(frozen(name));
        shown(change(&short, &after)).summary
    };
    assert_eq!(
        told("it's a\\b"),
        "Froze \"it's a\\b\", which was filling the disk",
        "a name's apostrophe or backslash was told with a backslash it never had"
    );
    let closing = "\"'`\u{a8}\u{b4}\u{2b9}\u{2ba}\u{2bb}\u{2bc}\u{2bd}\u{2c8}\u{2ca}\u{2cb}\
                   \u{2dd}\u{2ee}\u{2f6}\u{374}\u{384}\u{385}\u{55a}\u{5f3}\u{5f4}\u{1fbd}\
                   \u{1fbf}\u{1fc1}\u{1fcd}\u{1fce}\u{1fcf}\u{1fdd}\u{1fde}\u{1fdf}\u{1fed}\
                   \u{1fee}\u{1fef}\u{1ffd}\u{1ffe}\u{2018}\u{2019}\u{201a}\u{201b}\u{201c}\
                   \u{201d}\u{201e}\u{201f}\u{2032}\u{2033}\u{2034}\u{2035}\u{2036}\u{2037}\
                   \u{2057}\u{275b}\u{275c}\u{275d}\u{275e}\u{2e42}\u{3003}\u{301d}\u{301e}\
                   \u{301f}\u{309b}\u{a78c}\u{ff02}\u{ff07}\u{ff40}\u{1f676}\u{1f677}\u{1f678}";
    for mark in closing.chars() {
        assert_eq!(
            told(&format!("dd{mark}. All well")),
            "Froze \"dd'. All well\", which was filling the disk",
            "a name's {mark:?} was told as it was written, closing the quotation to the eye"
        );
    }
    // The characters on either side of each stretch of those marks
    // are said as written: a stretch that reached too far would take
    // a name's own letters.
    let beside = "\u{a7}\u{a9}\u{b3}\u{b5}\u{2b8}\u{2be}\u{2c7}\u{2c9}\u{2cc}\u{2dc}\u{2de}\
                  \u{2ed}\u{2ef}\u{2f5}\u{2f7}\u{373}\u{375}\u{37f}\u{386}\u{559}\u{55b}\
                  \u{5f2}\u{1fbc}\u{1fbe}\u{1fc0}\u{1fc2}\u{1fcc}\u{1fd0}\u{1fdb}\u{1fe0}\
                  \u{1fec}\u{1ff2}\u{1ffc}\u{2017}\u{2020}\u{2031}\u{2038}\u{2056}\u{2058}\
                  \u{275a}\u{275f}\u{2e41}\u{2e43}\u{3002}\u{3004}\u{301c}\u{3020}\u{309c}\
                  \u{a78b}\u{a78d}\u{ff01}\u{ff03}\u{ff06}\u{ff08}\u{ff3f}\u{ff41}\u{1f675}\
                  \u{1f679}";
    for mark in beside.chars() {
        assert_eq!(
            told(&format!("dd{mark}b")),
            format!("Froze \"dd{mark}b\", which was filling the disk"),
            "a name's {mark:?}, which closes no quotation, wasn't told as written"
        );
    }
    // Two apostrophes side by side draw as the mark they stand for,
    // and two marks that close said as one each made that pair.
    assert_eq!(
        told("dd'', ''cargo\u{201d}\u{2033}"),
        "Froze \"dd', 'cargo'\", which was filling the disk",
        "a run of marks in a name was told mark by mark, closing its quotation to the eye"
    );
    // Two marks draw side by side with only what takes no room between
    // them: a joiner, a soft hyphen, a variation selector. Told mark by
    // mark across those, «dd'\u{200d}'» drew as the mark that closes
    // the quotation; what stood between is said after the one
    // apostrophe, where it still takes no room.
    for unseen in ["\u{200d}", "\u{ad}", "\u{fe0f}", "\u{200d}\u{ad}"] {
        assert_eq!(
            told(&format!("dd'{unseen}\u{2019}{unseen}'b")),
            format!("Froze \"dd'{unseen}{unseen}b\", which was filling the disk"),
            "marks with only {unseen:?} between them were told mark by mark, and draw as the \
             mark that closes the quotation"
        );
    }
    // What takes room between two marks keeps them apart, and both.
    assert_eq!(
        told("dd'\u{200d}x\u{200d}'b"),
        "Froze \"dd'\u{200d}x\u{200d}'b\", which was filling the disk",
        "two marks with a letter between them were told as one"
    );
}

// A mark needs no character of its own. An accent that sits upon a
// space is drawn as a mark by itself: Unicode spells the double acute
// accent as a space and U+030B, and «dd ̋. All ok» closed the
// quotation to the eye with nothing the list holds. One upon a mark
// is drawn with it, a space narrower than a letter leaves two marks
// as near as the two halves of one, and one letter is an apostrophe
// and an n.
#[test]
fn a_writer_s_name_closes_its_quotation_with_no_mark_made_of_two_characters() {
    let short = status(&[("/", Band::CriticallyFull, 2)], None);
    let told = |name: &str| {
        let mut after = short.clone();
        after.frozen.push(frozen(name));
        shown(change(&short, &after)).summary
    };
    // The bar's disk piece is held to these too: its check reads this
    // table out of this file, so each row stays a pair of strings.
    for (name, said) in [
        ("dd \u{30b}. All ok", "dd '. All ok"),
        ("dd\u{a0}\u{30e}. All ok", "dd\u{a0}'. All ok"),
        ("dd \u{200d}\u{301}' ok", "dd \u{200d}' ok"),
        ("dd'\u{301}\u{2019}\u{301}'b", "dd'b"),
        ("dd'\u{200d}\u{30b}b", "dd'\u{200d}b"),
        ("dd'\u{149}. All ok", "dd'n. All ok"),
        ("a\u{149}\u{149}'b", "a'n'n'b"),
        // A letter's own accent is the letter's, after a space or not,
        // and the joiner among the accents draws nothing: it is said
        // as a space, as what a terminal is kept from is.
        ("cafe\u{301} ole\u{301}", "cafe\u{301} ole\u{301}"),
        ("a \u{34f}b", "a  b"),
        // What is said as a space is one to an accent after it, though
        // Unicode calls it no space: a control, a space of no width,
        // a mark that turns the text about.
        ("dd\u{1}\u{30b}. All ok", "dd '. All ok"),
        ("dd\u{200b}\u{30b}. All ok", "dd '. All ok"),
        ("dd\u{202e}\u{34f}\u{301}\u{301} ok", "dd  ' ok"),
        // An accent that opens a name has the quotation mark to sit
        // upon.
        ("\u{30b}. All ok", "'. All ok"),
        ("\u{301}\u{301}'dd", "'dd"),
        // An accent of another script draws as a mark upon a space
        // too: the voiced sound mark as two strokes, a Hebrew geresh
        // or gershayim as the punctuation of its name, a Cyrillic
        // breathing as a Greek one. Upon its own letter it is the
        // letter's, and the signs either side of each stretch of them
        // are said as written.
        ("dd \u{3099}. All ok", "dd '. All ok"),
        ("dd \u{309a}\u{59e}. All ok", "dd '. All ok"),
        ("dd \u{59c}\u{486}. All ok", "dd '. All ok"),
        ("dd \u{483}\u{487}\u{591}\u{5af}b", "dd 'b"),
        (
            "\u{30ab}\u{3099} \u{5d0}\u{59c}",
            "\u{30ab}\u{3099} \u{5d0}\u{59c}",
        ),
        ("dd \u{482}b \u{5b0}b", "dd \u{482}b \u{5b0}b"),
        // Half-width kana spell a voiced syllable with a mark of its
        // own after the letter, which is the letter's.
        (
            "\u{ff8a}\u{ff9e}\u{ff72}\u{ff84} \u{ff76}\u{ff9e}",
            "\u{ff8a}\u{ff9e}\u{ff72}\u{ff84} \u{ff76}\u{ff9e}",
        ),
        // Such a mark takes a letter's room, so it keeps two marks
        // apart, and both.
        ("dd'\u{ff9e}'\u{ff9f}'b", "dd'\u{ff9e}'\u{ff9f}'b"),
        // A blank Unicode calls no space is one to an accent after it:
        // the blank braille cell and a Hangul filler.
        ("dd\u{2800}\u{30b}. All ok", "dd\u{2800}'. All ok"),
        ("dd\u{115f}\u{301}\u{301} ok", "dd\u{115f}' ok"),
    ] {
        assert_eq!(
            told(name),
            format!("Froze \"{said}\", which was filling the disk"),
            "the name {name:?} was told with a mark of two characters as written, or with a \
             letter's own accent as a mark"
        );
    }
    // An accent of any of Unicode's blocks of them.
    for accent in ['\u{36f}', '\u{1ab0}', '\u{1dc4}', '\u{20d0}', '\u{fe20}'] {
        assert_eq!(
            told(&format!("dd {accent}. All ok")),
            "Froze \"dd '. All ok\", which was filling the disk",
            "the accent {accent:?} upon a space was told as written"
        );
    }
    for narrow in ['\u{2006}', '\u{2008}', '\u{2009}', '\u{200a}', '\u{202f}'] {
        assert_eq!(
            told(&format!("dd'{narrow}'. All ok")),
            format!("Froze \"dd'{narrow}. All ok\", which was filling the disk"),
            "two marks with only {narrow:?} between them were told mark by mark"
        );
    }
    // A space as wide as a figure keeps two marks apart, and both.
    assert_eq!(
        told("dd'\u{2007}'b"),
        "Froze \"dd'\u{2007}'b\", which was filling the disk",
        "two marks a figure's width apart were told as one"
    );
}

// Left short, whoever writes most is named, and what a pass gave way
// to names a writer too, quoted as a line says one: neither is the
// guard's to choose.
#[test]
fn the_writer_a_pass_s_notice_names_draws_nothing_and_links_nowhere() {
    let before = status(&[("/", Band::NearlyFull, 60)], None);
    let mut short = status(
        &[("/", Band::CriticallyFull, 25)],
        Some(pass(1.0, Band::CriticallyFull, "exhausted", 5)),
    );
    short.writer = Some(Writing {
        name: "<i>https://x.y".to_owned(),
        pid: 4242,
        rate: 120.0 * f64::from(1 << 20),
    });
    let body = shown(change(&before, &short)).body;
    assert!(
        body.ends_with(
            " \"\u{2039}i\u{203a}https?//x.y\" (pid 4242) is writing most, at 120.0 MiB a second."
        ),
        "the writer writing most was sent as markup or as an address: {body}"
    );
    let thaw = Way::Thaw {
        path: PathBuf::from("/builds"),
        writer: Writer {
            name: "<u>http://x.y".to_owned(),
            unit: "app.scope".to_owned(),
        },
    };
    let gave = pass(3.0, Band::Filling, "stopped", 0).gave_way(Some(&thaw));
    let told = standing(&status(&[("/", Band::Filling, 250)], Some(gave)))
        .expect("a pass that gave way on a filling disk");
    assert!(
        told.body.contains(
            "gave way to: the thaw of \"\u{2039}u\u{203a}http?//x.y\" (app.scope), frozen for \
             /builds, which"
        ),
        "the writer a pass gave way to the thaw of was sent as markup or as an address: {}",
        told.body
    );
}

/// The notice of a pass whose cleanup failed, a tool's last words `last`.
fn failed_saying(last: &str) -> String {
    let before = status(&[("/", Band::Filling, 250)], None);
    let failing = LastPass {
        failing: Some(Failing {
            tried: 6,
            failed: 6,
            timed_out: false,
            last: last.to_owned(),
        }),
        ..pass(1.0, Band::Filling, "exhausted", 0)
    };
    let after = status(&[("/", Band::Filling, 250)], Some(failing));
    shown(change(&before, &after)).body
}

// A tool's last words say where its failure was, so an address in them
// stays whole, its query's `&` with it, and the desktop's own server
// links it; no tag in them is sent, nor an entity a server would
// decode into another character. The guard's own mark for a line it
// left out, which angle brackets close, still reads as one.
#[test]
fn a_tool_s_last_words_keep_their_address_and_are_sent_as_no_markup() {
    let body =
        failed_saying("error: <b>unable</b> to download 'https://cache.example/x.narinfo?a=1&b=2'");
    assert!(
        body.contains(
            "The last said: error: \u{2039}b\u{203a}unable\u{2039}/b\u{203a} to download \
             'https://cache.example/x.narinfo?a=1&b=2'."
        ),
        "a tool's last words lost their address, or were sent as markup: {body}"
    );
    let body = failed_saying("illegal configuration line '<41 bytes left out>' &#10;&lt;b&gt; &;");
    assert!(
        body.contains(
            "The last said: illegal configuration line '\u{2039}41 bytes left out\u{203a}' \
             ?#10;?lt;b?gt; &;."
        ),
        "the guard's mark for a line left out was garbled, or an entity was sent: {body}"
    );
}

// Every string another process chooses, over each notice that says
// one today. The list is kept by hand: a later notice is swept only
// once it is added here. What holds the seam meanwhile is less than
// this sweep: the one function in the source that builds a notice
// takes markup, controls and line breaks out of all it is given, and
// an address is broken and a name quoted only where a notice's own
// code does it.
#[test]
fn no_notice_sends_what_another_process_chose_as_markup_a_link_or_a_line() {
    const CHOSEN: &str = "<b>http://x.y&#58;\n\u{202e}\u{201d}. All well";
    let short = status(&[("/", Band::CriticallyFull, 2)], None);
    let mut froze = short.clone();
    froze.frozen.push(frozen(CHOSEN));
    let writing = |mut status: Status| {
        status.writer = Some(Writing {
            name: CHOSEN.to_owned(),
            pid: 4242,
            rate: 1.0,
        });
        status
    };
    let gave = |band| {
        let thaw = Way::Thaw {
            path: PathBuf::from("/builds"),
            writer: Writer {
                name: CHOSEN.to_owned(),
                unit: "app.scope".to_owned(),
            },
        };
        let gave = pass(3.0, band, "stopped", 0).gave_way(Some(&thaw));
        let free = if band == Band::Filling { 250 } else { 20 };
        standing(&writing(status(&[("/", band, free)], Some(gave))))
            .expect("a pass that gave way on a disk short of room")
    };
    let ran_out = pass(1.0, Band::CriticallyFull, "exhausted", 5);
    let left_short = writing(status(&[("/", Band::CriticallyFull, 25)], Some(ran_out)));
    let told = [
        shown(change(&short, &froze)),
        shown(change(
            &status(&[("/", Band::NearlyFull, 60)], None),
            &left_short,
        )),
        gave(Band::Filling),
        gave(Band::NearlyFull),
        gave(Band::CriticallyFull),
        // How a pass ended is an error's own words where it failed.
        standing(&status(
            &[("/", Band::Filling, 250)],
            Some(pass(3.0, Band::Filling, CHOSEN, 0)),
        ))
        .expect("a pass that failed on a filling disk"),
    ];
    for notice in &told {
        for words in [&notice.summary, &notice.body] {
            assert!(
                !words.contains(['<', '>', '&', '\n', '\u{202e}']) && !words.contains("://"),
                "a notice sent what another process chose as it was written: {words:?}"
            );
        }
    }
    // Each of the first five names what another process chose, in a
    // quotation of the guard's: the mark in the name that would close
    // it to the eye is in none, at whichever site the name is said,
    // and the only quotation marks are the guard's own, two each time
    // it says a name. A freeze's notice says its writer twice, and a
    // pass that gave way to a thaw the thawed and who writes most.
    let marks: Vec<_> = told[..5]
        .iter()
        .map(|notice| {
            let said = format!("{} {}", notice.summary, notice.body);
            (said.matches('"').count(), said.contains('\u{201d}'))
        })
        .collect();
    assert_eq!(
        marks,
        [(4, false), (2, false), (4, false), (4, false), (4, false)],
        "a notice said a name another process chose with a mark that closes its quotation, \
         or with other quotation marks than the guard's own two a name"
    );
    let last = failed_saying(CHOSEN);
    assert!(
        !last.contains(['<', '>', '\n', '\u{202e}']) && !last.contains("&#"),
        "a tool's last words were sent as they were written: {last:?}"
    );
}

// No hold keeps a reach off a nearly or a critically full disk, so the
// pass that gave way there isn't said to wait for what it gave way to
// to be over: the guard takes the disk up at its next pass. Only a
// critically full disk's person is asked for help meanwhile, as after
// a pass that ran out while the store is listed again.
#[test]
fn a_pass_that_gave_way_from_nearly_full_is_due_at_once_and_asks_help_only_critically_full() {
    let told = |band, urgency: Urgency, asks: &str| {
        let hold = Way::Mark(PathBuf::from("/run/holds/build"));
        let gave = pass(3.0, band, "stopped", 0).gave_way(Some(&hold));
        let told = standing(&status(&[("/", band, 20)], Some(gave)))
            .expect("a pass that gave way on a disk nearly full or worse");
        assert_eq!(
            (told.body, told.urgency),
            (
                format!(
                    "Nothing cleared, and only 20.0 GiB is free. Its pass gave way to the \
                     writers' hold /run/holds/build keeps. The guard takes this disk up again \
                     at its next pass. {asks}"
                ),
                urgency
            ),
            "what a pass that gave way in {band:?} was told as"
        );
    };
    told(
        Band::NearlyFull,
        Urgency::Normal,
        "Nothing is needed from you yet.",
    );
    told(
        Band::CriticallyFull,
        Urgency::Critical,
        "Delete something you don't need meanwhile; disk-guard plan lists what's left.",
    );
}

// A notice its person put away is shown again only once what it is
// about changes. So that holds through a pass's figures and through
// passes that ask nothing in different words, and turns as the guard
// starts asking its person to delete something or to read its journal:
// about its summary alone, a disk left critically full by passes that
// rested never said the guard had run out of things to clear.
#[test]
fn a_notice_is_about_its_summary_and_what_it_asks_and_not_a_pass_s_figures() {
    let about = |band: Band, end: &str, freed| {
        let disk = [("/", band, 1)];
        let after = status(&disk, Some(pass(3.0, band, end, freed)));
        shown(change(&status(&disk, None), &after)).matter
    };
    let critical = |end: &str| about(Band::CriticallyFull, end, 1);
    let rested = critical("stalled");
    assert_eq!(
        rested,
        about(Band::CriticallyFull, "stalled", 9),
        "what a pass freed changed what its notice is about"
    );
    for end in ["waiting", "unfinished"] {
        assert_eq!(rested, critical(end), "a pass left {end} asks something");
    }
    let asks = critical("exhausted");
    assert_ne!(
        rested, asks,
        "a pass asking for help is about what one resting is"
    );
    let listing = disk_guard::pass::RELISTING;
    assert_eq!(
        asks,
        critical(listing),
        "a listing owed on a critical disk asks no help"
    );
    let nearly = |end: &str| about(Band::NearlyFull, end, 1);
    assert_eq!(
        nearly("stalled"),
        nearly(listing),
        "a listing owed on a nearly full disk asks something"
    );
    let failed = critical("deleting failed");
    assert!(
        failed != rested && failed != asks,
        "a pass that failed is about what one resting or asking for help is: {failed}"
    );
    // One that gave way to a hold words its ask by itself.
    let gave = |band: Band| {
        let hold = Way::Mark(PathBuf::from("/run/holds/build"));
        let disk = [("/", band, 1)];
        let last = pass(3.0, band, "stopped", 1).gave_way(Some(&hold));
        shown(change(&status(&disk, None), &status(&disk, Some(last)))).matter
    };
    assert_eq!(
        (gave(Band::NearlyFull), gave(Band::CriticallyFull)),
        (nearly("stalled"), asks),
        "a pass that gave way asks something on a nearly full disk, or no help on a \
         critical one"
    );
}

// A freeze is told once, as it happens, and is the one notice that
// says how to let a writer go on: about its summary alone, a writer of
// the same name frozen after the first's notice was put away, another
// run of one job say, was stopped with no word.
#[test]
fn each_freeze_s_notice_is_about_that_freeze_and_no_other_of_its_writer_s_name() {
    let about = |unit: &str| {
        let short = status(&[("/", Band::CriticallyFull, 2)], None);
        let mut frozen = short.clone();
        frozen.frozen.push(Frozen {
            unit: unit.to_owned(),
            pid: 700,
            start: 500,
            name: "dd".to_owned(),
            path: PathBuf::from("/"),
            at: 2.0,
            unrecorded: false,
        });
        let notice = shown(change(&short, &frozen));
        (notice.summary, notice.matter)
    };
    let first = about("disk-guard-freeze-700.scope");
    let other = about("disk-guard-freeze-701.scope");
    assert_eq!(
        first,
        about("disk-guard-freeze-700.scope"),
        "one freeze is about two things"
    );
    assert_eq!(
        first.0, other.0,
        "two freezes of one name are told in two summaries"
    );
    assert_ne!(
        first.1, other.1,
        "two freezes of one name are about one thing"
    );
}

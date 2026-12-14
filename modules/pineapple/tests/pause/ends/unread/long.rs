//! How the line of a resume names the machines owed a stop's record
//! back where the line is long: what gives way, what is counted and
//! what is said whole.

use pineapple::pause::{self, Took};

use super::HOLDS_ON;

/// How `machine` took the undo of `stop`: whole, or `failed` where
/// that says something.
fn row(machine: &str, failed: String, stop: &str) -> Took {
    Took {
        machine: machine.to_owned(),
        recorded: failed.is_empty(),
        failed: Some(failed)
            .filter(|why| !why.is_empty())
            .into_iter()
            .collect(),
        reached: true,
        realm: None,
        stop: stop.to_owned(),
    }
}

/// `name` as the line says one holding a letter from outside ASCII,
/// which may not be drawn as it is: marked, and in quotes.
fn perhaps(name: &str) -> String {
    format!("(perhaps not to the letter) '{name}'")
}

/// The line of a resume whose steps before the machines `owed` a
/// record hold `fill` characters that are no ASCII, so a line counted
/// in bytes is told from one counted in characters.
fn said(fill: usize, owed: &[Took]) -> String {
    let mut took = vec![
        row("here", String::new(), "one"),
        row("far", "\u{e9}".repeat(fill), "one"),
    ];
    took.extend_from_slice(owed);
    pause::said("resuming", &took, None)
}

#[test]
fn the_machines_owed_a_stops_record_stay_ahead_of_what_a_long_line_cuts() {
    let mac = [
        row("m\u{e9}c", HOLDS_ON.to_owned(), "one"),
        row("m\u{e9}c", HOLDS_ON.to_owned(), "two"),
    ];
    let owed = format!("; {} (for one, two) {HOLDS_ON}", perhaps("m\u{e9}c"));
    // What the steps before the machines owed a record may hold whole.
    let room = pause::LINE_MOST - owed.chars().count();
    let fill = room - (said(1, &[]).chars().count() - 1);
    let (whole, cut) = (said(fill, &mac), said(fill + 1, &mac));
    assert!(
        whole.chars().count() == pause::LINE_MOST
            && !whole.contains(" ... ")
            && whole.ends_with(&owed)
            && cut.chars().count() == pause::LINE_MOST
            && cut.contains("\u{e9} ... ")
            && cut.ends_with(&owed),
        "steps that leave room for the machines owed a record are said whole, to \
         the line's last character as characters count; one more is cut out of the \
         steps, the machine and its two stops still said whole after them: {} {}",
        whole.chars().count(),
        cut.chars().count()
    );
    let long = "\u{e9}".repeat(pause::SAID_MOST - 2);
    let many = |machines: std::ops::Range<usize>| -> Vec<Took> {
        machines
            .map(|at| row(&format!("{at}{long}"), HOLDS_ON.to_owned(), "one"))
            .collect()
    };
    let named = |at: usize| format!("{} (for one)", perhaps(&format!("{at}{long}")));
    let line = said(2 * pause::LINE_MOST, &many(10..40));
    let half = pause::LINE_MOST / 2;
    let opens = "; (perhaps not to the letter) '10\u{e9}\u{e9}";
    let kept: String = line
        .chars()
        .skip(half)
        .take(opens.chars().count())
        .collect();
    assert!(
        line.chars().count() <= pause::LINE_MOST
            && line.starts_with("resuming every session on here; far \u{e9}\u{e9}")
            && line.matches(" ... ").count() == 1
            && kept == opens
            && line.contains(&format!("; {}, {}, (perhaps", named(10), named(11)))
            && line.ends_with(&format!(", {} and 23 more machines {HOLDS_ON}", named(16))),
        "where the machines owed a record would fill the line themselves, the steps \
         before them are cut to half of it and nothing else is: the first of those \
         machines are named with the stop each is owed, as many as fit, the rest are \
         counted, and what they are owed and what ends the wait is said whole: {} \
         {kept:?}",
        line.chars().count()
    );
    // Eight machines owed a record that, with the words after them,
    // take one character more than half the line: the last one's realm
    // is sized to make it so. Each of the seven before it takes its
    // name, marked and in quotes, and " (for one)" on the line, and the
    // last its name, " (in ", its realm and ", for one)".
    let entry = perhaps(&long).chars().count() + 2 + 10;
    let last = half + 1 - (3 + HOLDS_ON.chars().count()) - (7 * entry + 6 * 2 + 5 + 15);
    let mut eight = many(10..17);
    eight.push(Took {
        realm: Some("r".repeat(last - 200)),
        ..row(&"z".repeat(200), HOLDS_ON.to_owned(), "one")
    });
    let before = said(1, &[]).chars().count() - 1;
    let (fits, over) = (said(half - 1 - before, &eight), said(half - before, &eight));
    assert!(
        fits.chars().count() == pause::LINE_MOST
            && fits.contains(" and zz")
            && fits.ends_with(&format!(
                "z (in {}, for one) {HOLDS_ON}",
                "r".repeat(last - 200)
            ))
            && over.chars().count() < pause::LINE_MOST
            && !over.contains(" ... ")
            && over.contains("\u{e9}, tried again each minute; (perhaps not to the letter) '10")
            && over.ends_with(&format!(", {} and 1 more machine {HOLDS_ON}", named(16))),
        "steps a character under half the line, beside machines that take the rest, \
         are said whole with every machine; at half the line the steps are still \
         whole, since they give way no further than that, and the last machine is \
         counted where its name would pass the bound: {} {}",
        fits.chars().count(),
        over.chars().count()
    );
}

#[test]
fn a_machine_owed_more_stops_records_than_a_line_names_has_the_rest_counted() {
    let took: Vec<Took> = (0..41)
        .map(|at| Took {
            machine: "mac".to_owned(),
            recorded: false,
            failed: vec![HOLDS_ON.to_owned()],
            reached: true,
            realm: None,
            stop: format!("stop-all-{at}"),
        })
        .collect();
    let line = pause::said("resuming", &took, None);
    let named: Vec<String> = (0..40).map(|at| format!("stop-all-{at}")).collect();
    assert_eq!(
        line,
        format!(
            "resuming nothing fully; mac (for {} and 1 more) {HOLDS_ON}",
            named.join(", ")
        ),
        "a machine owed more stops' records than a line names units has the first \
         forty named and the rest counted, as units are, so one machine's stops \
         can't fill the line"
    );
}

#[test]
fn machines_counted_on_a_long_line_have_the_stops_only_they_are_owed_named() {
    let long = "\u{e9}".repeat(pause::SAID_MOST - 2);
    let owed: Vec<Took> = (10..40)
        .map(|at| {
            let stop = if at < 35 { "one" } else { "two" };
            row(&format!("{at}{long}"), HOLDS_ON.to_owned(), stop)
        })
        .collect();
    let line = said(2 * pause::LINE_MOST, &owed);
    assert!(
        line.chars().count() <= pause::LINE_MOST
            && line.ends_with(&format!(
                ", {} (for one) and 23 more machines (also for two) {HOLDS_ON}",
                perhaps(&format!("16{long}"))
            )),
        "where a line has no room to name every machine owed a record, a stop only \
         the machines it counts are owed is named by their count, so the record to \
         bring back for them is still on the line: {}",
        line.chars().count()
    );
}

#[test]
fn the_first_machine_owed_gives_way_where_it_has_no_room_and_every_one_is_counted() {
    let past = "n".repeat(pause::SAID_MOST + 100);
    // What a line keeps of a name that long: its start and its end.
    let cut = |said: &str| {
        let (opens, ends) = (&said[..300], &said[said.len() - 100..]);
        format!("(not to the letter) '{opens} ... {ends}'")
    };
    let ids = |of: &str| -> Vec<String> {
        (10..51)
            .map(|at| format!("{of}{at}{}", "i".repeat(395)))
            .collect()
    };
    let named = |stem: &str, machine: &str, ids: &[String]| -> Vec<Took> {
        let one = |id: &String| Took {
            realm: Some(stem.to_owned()),
            ..row(&format!("{stem}{machine}"), HOLDS_ON.to_owned(), id)
        };
        ids.iter().map(one).collect()
    };
    let owed = |machine: &str, ids: &[String]| named(&past, machine, ids);
    let (ours, theirs) = (ids("a"), ids("b"));
    // A name and a realm of quotes alone, or of backslashes, each
    // said in four characters.
    let wide = |of: &str| {
        let all = of.repeat(pause::SAID_MOST);
        let took = [named(&all, "1", &ours), named(&all, "2", &ours)].concat();
        said(2 * pause::LINE_MOST, &took)
    };
    let first = format!(
        "{} (in {}, for {} and 36 more)",
        cut(&format!("{past}1")),
        cut(&past),
        ours[..5].join(", ")
    );
    let same = said(
        2 * pause::LINE_MOST,
        &[owed("1", &ours), owed("2", &ours)].concat(),
    );
    let other = said(
        2 * pause::LINE_MOST,
        &[owed("1", &ours), owed("2", &theirs)].concat(),
    );
    let wide = ["'", "\\"].map(wide);
    assert!(
        same.chars().count() <= pause::LINE_MOST
            && same.ends_with(&format!("; {first} and 1 more machine {HOLDS_ON}"))
            && other.chars().count() <= pause::LINE_MOST
            && other.ends_with(&format!(
                "; 2 machines (for {} and 77 more) {HOLDS_ON}",
                ours[..5].join(", ")
            ))
            && wide
                .iter()
                .all(|wide| wide.chars().count() <= pause::LINE_MOST
                    && wide.ends_with(&format!(
                        "; 2 machines (for {} and 36 more) {HOLDS_ON}",
                        ours[..5].join(", ")
                    ))),
        "half a line has room for the first machine owed a record however long its \
         name, its realm and its stops' ids, beside a bare count of the rest, who \
         are owed the same stops; where the rest are owed other stops that fill \
         what a line names of them it gives way, and so it does where its own \
         name and realm are of quotes or of backslashes, each said in four \
         characters, and then \
         every machine is counted with the stops named as far as a line names \
         them, which half a line always has room for: {} {} {:?}",
        same.chars().count(),
        other.chars().count(),
        wide.each_ref().map(|wide| wide.chars().count())
    );
}

#[test]
fn a_first_machine_of_forty_characters_keeps_its_name_unless_a_mark_takes_what_is_left() {
    let forty = |of: &str| format!("{of}{}", "s".repeat(40 - of.chars().count()));
    let ids =
        |of: &str| -> Vec<String> { (1000..2100).map(|at| forty(&format!("{of}{at}"))).collect() };
    let owed = |(machine, realm): (&str, &str), ids: &[String]| -> Vec<Took> {
        let one = |id: &String| Took {
            realm: Some(forty(realm)),
            ..row(&forty(machine), HOLDS_ON.to_owned(), id)
        };
        ids.iter().map(one).collect()
    };
    let (ours, theirs, others) = (ids("a"), ids("b"), ids("c"));
    // The line where the first machine owed and its realm open as
    // `first` has them.
    let lined = |first: (&str, &str)| {
        let mut took = [owed(first, &ours), owed(("2", "realm"), &theirs)].concat();
        for (machine, other) in others.iter().enumerate().take(999) {
            took.extend(owed(
                (&(machine + 3).to_string(), "realm"),
                std::slice::from_ref(other),
            ));
        }
        said(2 * pause::LINE_MOST, &took)
    };
    let line = lined(("1", "realm"));
    // A letter from outside ASCII, marked as perhaps not to the
    // letter, and a character never drawn, marked as not, which is
    // the narrower mark; each of them in the realm; and six never
    // drawn between a name's letters, which one blank stands for.
    let marked = [
        ("\u{e9}", "realm"),
        ("\u{ad}", "realm"),
        ("1", "\u{e9}"),
        ("1", "\u{ad}"),
        ("s\u{ad}\u{ad}\u{ad}\u{ad}\u{ad}\u{ad}", "realm"),
    ]
    .map(lined);
    // Six characters never drawn at a name's start, which it is
    // shown without, in thirty-four.
    let short = lined((&"\u{ad}".repeat(6), "realm"));
    // A name and a realm of digits alone, each said in quotes.
    let quoted = lined((&"1".repeat(40), &"7".repeat(40)));
    assert!(
        line.chars().count() == pause::LINE_MOST - 16
            && line.ends_with(&format!(
                "; {} (in {}, for {} and 1060 more) and 1000 more machines (also for {} and \
                 2059 more) {HOLDS_ON}",
                forty("1"),
                forty("realm"),
                ours[..40].join(", "),
                theirs[..40].join(", ")
            ))
            && marked
                .iter()
                .all(|marked| marked.chars().count() <= pause::LINE_MOST
                    && marked.ends_with(&format!(
                        "; 1001 machines (for {} and 3159 more) {HOLDS_ON}",
                        ours[..40].join(", ")
                    )))
            && short.chars().count() == pause::LINE_MOST
            && short.contains(&format!(
                "; (not to the letter) '{}' (in {}, for ",
                "s".repeat(34),
                forty("realm")
            ))
            && quoted.chars().count() == pause::LINE_MOST - 12
            && quoted.contains(&format!(
                "; '{}' (in '{}', for ",
                "1".repeat(40),
                "7".repeat(40)
            )),
        "a first machine whose name, realm and stops' ids are forty characters each \
         keeps its name on a line long before it, where no second machine fits \
         beside it and a thousand are counted with stops only they are owed, though \
         it and they are owed more stops than a line names and each count runs to \
         four figures; 16 characters are left of what the line may hold, which \
         either mark on that name or its realm passes, so a first machine of \
         forty characters with a letter from outside ASCII, or a character \
         never drawn, in it or its realm is counted with the rest, as is one \
         with six never drawn between its letters, shown in thirty-five; one \
         shown in thirty-four, its first six never drawn, has room for its \
         mark to the character and keeps its name; and a name and a realm \
         of digits alone, each said in quotes, take four of the 16 and keep \
         the name: \
         {} {:?} {} {}",
        line.chars().count(),
        marked.each_ref().map(|marked| marked.chars().count()),
        short.chars().count(),
        quoted.chars().count()
    );
}

#[test]
fn a_stop_whose_id_says_nothing_is_said_as_one_beside_its_machine() {
    let took = [
        row("mac", HOLDS_ON.to_owned(), ""),
        row("mac", HOLDS_ON.to_owned(), "\u{200b} "),
        row("mac", HOLDS_ON.to_owned(), "\u{ad}\u{fe0f}"),
        row(
            "mac",
            HOLDS_ON.to_owned(),
            &" ".repeat(pause::SAID_MOST + 1),
        ),
        row("mac", HOLDS_ON.to_owned(), "stop-all-3"),
    ];
    assert_eq!(
        pause::said("resuming", &took, None),
        format!(
            "resuming nothing fully; mac (for a stop with no id, a stop with no id, \
             a stop with no id, a stop with no id, stop-all-3) {HOLDS_ON}"
        ),
        "an id that says nothing once made plain leaves no empty brackets by the \
         machine: each such stop is said as one with no id, beside those that have \
         one"
    );
}

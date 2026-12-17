//! The realm's balance drawn for a person, at each width it keeps to.
//!
//! Long because each sentence under the table is said in cases of its
//! own, and they share the readings and the widths its helpers make.

use super::super::{Flag, Pack, Runs, Verdict, VerdictHeld};
use super::*;

mod band;
#[test]
fn wide_words_wrap_by_the_cells_they_take() {
    // Each word takes four cells, so three after `held:` fill twenty,
    // where counted by character five would.
    assert_eq!(
        wrapped("held", "held", &["港湾"; 6].join(" "), 20),
        "held: 港湾 港湾 港湾\n      港湾 港湾 港湾\n"
    );
}

fn machine(name: &str, load: f64, busy: usize, per_core: f64) -> Load {
    Load {
        machine: name.to_owned(),
        ready: true,
        stopped: None,
        memory: Some(0.5),
        stall: Some(0.1),
        processor: Some(load),
        load: Some(load),
        over: false,
        past: Vec::new(),
        lively: None,
        cordoned: None,
        refuses: None,
        refuses_by: None,
        takes_runs: Runs::Unsaid,
        room: false,
        busy,
        idle: 3,
        busy_per_core: Some(per_core),
        age: Some(20),
        would_move: None,
    }
}

fn reading(machines: Vec<Load>, imbalance: Option<f64>, flags: Vec<Flag>) -> Reading {
    Reading {
        measures: super::super::MEASURES.to_owned(),
        at: "2026-11-16T12:30:00Z".to_owned(),
        machines,
        imbalance,
        paid: None,
        pack: None,
        flags,
        held: None,
    }
}

#[test]
fn an_imbalanced_realm_says_who_carries_more_and_what_follows() {
    let shown = said(
        &reading(
            vec![
                machine("kestrel", 0.9, 28, 1.75),
                machine("osprey", 0.4, 13, 1.08),
            ],
            Some(0.25),
            vec![Flag::Imbalanced],
        ),
        "work",
        100,
        false,
    );
    let lines: Vec<&str> = shown.lines().collect();
    assert_eq!(lines[0], "work · 2 machines · loads spread 0.25, past 0.20");
    assert!(
        lines.iter().any(|line| line.starts_with("  kestrel")
            && line.contains("90%")
            && line.contains("1.75")),
        "{shown}"
    );
    assert!(
        shown.contains(
            "imbalanced: kestrel carries 90% and 1.75 busy sessions a core, \
             osprey 40% and 1.08;"
        ),
        "{shown}"
    );
    assert!(shown.contains("new work leans to osprey"), "{shown}");
    assert!(!shown.contains('\x1b'), "{shown}");
}

// Council 000120: the whole of what follows where nothing holds the
// lean, to its end; council 000121: unwrapped, so only its words are
// held and not where a width breaks them.
#[test]
fn an_imbalanced_realm_with_no_cordon_says_the_plain_lean_to_its_end() {
    let machines = vec![
        machine("kestrel", 0.9, 28, 1.75),
        machine("osprey", 0.4, 13, 1.08),
    ];
    let read = reading(machines, Some(0.25), vec![Flag::Imbalanced]);
    let shown = said(&read, "work", crate::swarm::WHOLE, false);
    let plain = "osprey 40% and 1.08; place weighs headroom, so new work leans to osprey until \
                 the two even out\n";
    assert!(shown.contains(plain), "{shown}");
}

#[test]
fn a_realm_with_nothing_wrong_says_so() {
    let shown = said(
        &reading(
            vec![
                machine("kestrel", 0.3, 2, 0.25),
                machine("osprey", 0.35, 3, 0.4),
            ],
            Some(0.03),
            vec![],
        ),
        "home",
        100,
        false,
    );
    assert!(
        shown.starts_with("home · 2 machines · loads spread 0.03"),
        "{shown}"
    );
    assert!(
        shown.trim_end().ends_with(
            "nothing wrong: no machine over while another has room, none stranded, \
             every machine's facts fresh"
        ),
        "{shown}"
    );
}

#[test]
fn a_machine_not_ready_is_counted_apart_and_said_so() {
    let mut resting = machine("osprey", 0.6, 0, 0.0);
    resting.ready = false;
    let shown = said(
        &reading(
            vec![machine("kestrel", 0.9, 28, 1.75), resting],
            None,
            vec![],
        ),
        "work",
        100,
        false,
    );
    assert!(shown.starts_with("work · 2 machines, 1 ready\n"), "{shown}");
    assert!(
        shown
            .lines()
            .any(|line| line.starts_with("  osprey   not ready")),
        "{shown}"
    );
}

#[test]
fn each_flag_is_a_sentence_saying_what_follows() {
    let mut hot = machine("kestrel", 1.0, 30, 2.0);
    hot.over = true;
    let mut cool = machine("osprey", 0.2, 1, 0.1);
    cool.room = true;
    let shown = said(
        &reading(
            vec![hot, cool],
            Some(0.4),
            vec![
                Flag::HotWhileCool {
                    hot: "kestrel".to_owned(),
                    cool: "osprey".to_owned(),
                },
                Flag::Stranded {
                    machine: "kestrel".to_owned(),
                    spent: "processor".to_owned(),
                },
                Flag::Stale {
                    machine: "osprey".to_owned(),
                },
            ],
        ),
        "work",
        200,
        false,
    );
    for said in [
        "hot while cool: kestrel is over while osprey has room;",
        "stranded: kestrel's processors are spent while half its memory or more is free;",
        "stale: osprey's facts are 20 s old, too old to place by;",
    ] {
        assert!(shown.contains(said), "{said} in:\n{shown}");
    }
}

#[test]
fn a_long_sentence_wraps_to_the_width_under_its_word() {
    let shown = said(
        &reading(
            vec![
                machine("kestrel", 0.9, 28, 1.75),
                machine("osprey", 0.4, 13, 1.08),
            ],
            Some(0.25),
            vec![Flag::Imbalanced],
        ),
        "work",
        60,
        false,
    );
    let sentences = shown
        .split("\n\n")
        .nth(2)
        .expect("sentences after the table");
    for line in sentences.lines() {
        assert!(drawn_width(line) <= 60, "{line:?} in:\n{shown}");
    }
    assert!(
        sentences.lines().nth(1).is_some_and(
            |line| line.starts_with("            ") && !line.starts_with("             ")
        ),
        "a sentence's later lines sit under its first word:\n{shown}"
    );
}

#[test]
fn in_colour_the_headers_are_faint_and_the_flags_strong() {
    let shown = said(
        &reading(vec![machine("kestrel", 0.3, 2, 0.25)], None, vec![]),
        "home",
        100,
        true,
    );
    assert!(shown.contains("\x1b[2m"), "{shown:?}");
    assert!(shown.contains("home · 1 machine"), "{shown}");
}

fn two() -> Reading {
    reading(
        vec![
            machine("kestrel", 0.9, 28, 1.75),
            machine("osprey", 0.4, 13, 1.08),
        ],
        Some(0.03),
        vec![],
    )
}

#[test]
fn at_eighty_columns_the_table_keeps_whole_columns_and_names_the_rest() {
    let shown = said(&two(), "work", 80, false);
    let long: Vec<&str> = shown
        .lines()
        .filter(|line| drawn_width(line) > 80)
        .collect();
    assert!(long.is_empty(), "lines past 80 columns: {long:?}\n{shown}");
    let lines: Vec<&str> = shown.lines().collect();
    assert_eq!(
        lines[2..5],
        [
            "                      LOAD  MEMORY  PROCESSORS  STALL  BUSY  IDLE  PER CORE",
            "  kestrel  no room     90%     50%         90%    10%    28     3      1.75",
            "  osprey   no room     40%     50%         40%    10%    13     3      1.08",
        ],
        "the facts column, which would pass 80, is left out whole:\n{shown}"
    );
    assert_eq!(
        lines[5], "  left out to fit: facts",
        "and the line under the table says so:\n{shown}"
    );
}

#[test]
fn a_column_is_kept_while_it_reaches_the_edge_and_no_further() {
    let at = |width| said(&two(), "work", width, false);
    assert!(
        at(82)
            .lines()
            .nth(2)
            .is_some_and(|line| line.ends_with("PER CORE  FACTS"))
            && !at(82).contains("left out"),
        "at 82 the facts reach the edge, so they stay:\n{}",
        at(82)
    );
    assert!(
        at(81)
            .lines()
            .any(|line| line == "  left out to fit: facts"),
        "at 81 they'd pass it, so they're left out:\n{}",
        at(81)
    );
}

#[test]
fn with_no_column_fitting_no_blank_header_is_drawn() {
    // At 45 the name and how it stands fit, 43 cells, and no column
    // does, as the first takes 6 more.
    let long = "a-machine-named-thirty-letters";
    let shown = said(
        &reading(vec![machine(long, 0.9, 28, 1.75)], None, vec![]),
        "work",
        45,
        false,
    );
    let lines: Vec<&str> = shown.lines().collect();
    assert!(
        lines[1].is_empty() && lines[2].starts_with(&format!("  {long}")),
        "a header with no column drew a blank line under the head:\n{shown}"
    );
}

#[test]
fn a_machine_s_name_reaches_the_table_and_sentences_as_one_line() {
    // Every sentence and the held line name each machine, so each
    // place a name is drawn is handed the dirty one.
    let realm = |hot: &str, cool: &str| {
        let flags = vec![
            Flag::HotWhileCool {
                hot: hot.to_owned(),
                cool: cool.to_owned(),
            },
            Flag::Stranded {
                machine: hot.to_owned(),
                spent: "memory".to_owned(),
            },
            Flag::Stranded {
                machine: cool.to_owned(),
                spent: "processors".to_owned(),
            },
            Flag::Stale {
                machine: cool.to_owned(),
            },
            Flag::Imbalanced,
        ];
        let mut realm = reading(
            vec![machine(hot, 0.9, 28, 1.75), machine(cool, 0.4, 13, 1.08)],
            Some(0.25),
            flags.clone(),
        );
        realm.held = Some(flags);
        realm
    };
    let pages = |hot: &str, cool: &str| {
        [40, 80, crate::swarm::WHOLE].map(|width| said(&realm(hot, cool), "work", width, false))
    };
    assert_eq!(
        pages("kes\u{200B}trel\u{fdd0}", "osp\u{200B}rey\u{fdd0}"),
        pages("kestrel", "osprey"),
        "what draws nothing, or a mark, in a machine's name moved a column"
    );
    let (dirty, cool) = ("kestrel\u{1b}]0;x\u{7}\r\nlater", "osprey\u{1b}[2J");
    let drawn = pages(dirty, cool);
    assert!(
        !drawn
            .iter()
            .any(|page| page.contains(['\u{1b}', '\u{7}', '\r'])),
        "a machine's escape reached the page: {drawn:?}"
    );
    assert_eq!(
        drawn,
        pages(
            &crate::forage::one_line(dirty),
            &crate::forage::one_line(cool)
        ),
        "a machine's escape or break drew otherwise than its name on one line"
    );
}

#[test]
fn in_a_narrow_terminal_a_wide_spread_s_head_wraps_within_its_edge() {
    let shown = said(
        &reading(
            vec![
                machine("kestrel", 0.9, 28, 1.75),
                machine("osprey", 0.4, 13, 1.08),
            ],
            Some(0.25),
            vec![],
        ),
        "work",
        40,
        false,
    );
    let lines: Vec<&str> = shown.lines().collect();
    assert_eq!(
        lines[..3],
        ["work · 2 machines · loads spread 0.25,", "  past 0.20", ""],
        "the head passed 40 columns, or hung its rest otherwise:\n{shown}"
    );
}

/// Names that fit, so none is cut.
#[test]
fn in_a_narrow_terminal_no_line_passes_its_edge() {
    let shown = said(&two(), "work", 40, false);
    let long: Vec<&str> = shown
        .lines()
        .filter(|line| drawn_width(line) > 40)
        .collect();
    assert!(long.is_empty(), "lines past 40 columns: {long:?}\n{shown}");
    let lines: Vec<&str> = shown.lines().collect();
    let at = lines
        .iter()
        .position(|line| line.starts_with("  left out to fit: "))
        .expect("a line says what was left out");
    assert_eq!(
        lines[at..at + 3],
        [
            "  left out to fit: processors, stall,",
            "                   busy, idle, per core,",
            "                   facts",
        ],
        "the columns left out wrap under the first one named:\n{shown}"
    );
}

#[test]
fn drawn_whole_every_column_is_there_and_none_is_said_left_out() {
    let shown = said(&two(), "work", crate::swarm::WHOLE, false);
    assert!(
        shown
            .lines()
            .nth(2)
            .is_some_and(|line| line.ends_with("PER CORE  FACTS"))
            && shown
                .lines()
                .nth(3)
                .is_some_and(|line| line.ends_with("1.75   20 s")),
        "every column, the facts' age under its header:\n{shown}"
    );
    assert!(!shown.contains("left out"), "{shown}");
}

#[test]
fn drawn_whole_each_sentence_is_one_line() {
    let flagged = reading(
        vec![
            machine("kestrel", 0.9, 28, 1.75),
            machine("osprey", 0.4, 13, 1.08),
        ],
        Some(0.25),
        vec![
            Flag::Imbalanced,
            Flag::HotWhileCool {
                hot: "kestrel".to_owned(),
                cool: "osprey".to_owned(),
            },
            Flag::Stranded {
                machine: "kestrel".to_owned(),
                spent: "processor".to_owned(),
            },
        ],
    );
    // The sentences follow the table's blank line, the second.
    let sentences = |width: usize| -> Vec<String> {
        said(&flagged, "work", width, false)
            .split("\n\n")
            .skip(2)
            .flat_map(str::lines)
            .map(str::to_owned)
            .collect()
    };
    assert!(
        sentences(40).iter().any(|line| line.starts_with(' ')),
        "at 40 a sentence wraps: {:?}",
        sentences(40)
    );
    let whole = sentences(crate::swarm::WHOLE);
    assert!(
        whole.len() == 3 && whole.iter().all(|line| !line.starts_with(' ')),
        "whole, each of the three sentences is one line: {whole:?}"
    );
}

#[test]
fn a_wide_name_keeps_the_columns_in_line_and_within_the_edge() {
    // Twelve characters, each two cells wide, as a name in Han takes.
    let wide = "港湾港湾港湾港湾港湾港湾";
    let shown = said(
        &reading(
            vec![
                machine(wide, 0.9, 28, 1.75),
                machine("osprey", 0.4, 13, 1.08),
            ],
            None,
            vec![],
        ),
        "work",
        80,
        false,
    );
    // Measured by Unicode's widths directly, not by the code under test,
    // as nothing here is coloured.
    let cells = <str as unicode_width::UnicodeWidthStr>::width;
    let long: Vec<&str> = shown.lines().filter(|line| cells(line) > 80).collect();
    assert!(long.is_empty(), "lines past 80 cells: {long:?}\n{shown}");
    let stands = |name: &str| {
        shown
            .lines()
            .find(|line| line.starts_with(&format!("  {name}")))
            .and_then(|line| line.find("no room").map(|at| cells(&line[..at])))
    };
    assert!(
        stands(wide).is_some() && stands(wide) == stands("osprey"),
        "a wide name moved the columns after it:\n{shown}"
    );
    // The name takes 24 cells, so busy ends at 76 and idle would end
    // at 82; counted as 12 characters, idle and per core would fit.
    assert!(
        shown
            .lines()
            .any(|line| line.trim_end().ends_with(" STALL  BUSY"))
            && shown
                .lines()
                .any(|line| line == "  left out to fit: idle, per core, facts"),
        "the columns kept were not those 80 cells hold:\n{shown}"
    );
}

#[test]
fn a_wide_name_in_a_flag_s_sentence_wraps_within_the_edge() {
    // Six characters, each two cells wide: counted as characters, each
    // naming would leave the line six cells longer than it was judged.
    let wide = "港湾港湾港湾";
    let flagged = reading(
        vec![
            machine(wide, 0.9, 28, 1.75),
            machine("osprey", 0.4, 13, 1.08),
        ],
        None,
        vec![
            Flag::HotWhileCool {
                hot: wide.to_owned(),
                cool: "osprey".to_owned(),
            },
            Flag::Stranded {
                machine: wide.to_owned(),
                spent: "memory".to_owned(),
            },
        ],
    );
    let cells = <str as unicode_width::UnicodeWidthStr>::width;
    for width in [40, 60, 80] {
        let shown = said(&flagged, "work", width, false);
        let long: Vec<&str> = shown.lines().filter(|line| cells(line) > width).collect();
        assert!(
            long.is_empty() && shown.contains(&format!("{wide}'s memory")),
            "lines past {width} cells, or the sentence lost its name: {long:?}\n{shown}"
        );
    }
}

#[test]
fn a_long_name_is_cut_in_its_row_and_broken_in_its_sentence() {
    // A machine names itself, as long as it likes, and is named in
    // full wherever it is drawn whole.
    let long = format!("kestrel-{}", "x".repeat(92));
    let flagged = reading(
        vec![
            machine(&long, 0.9, 28, 1.75),
            machine("osprey", 0.4, 13, 1.08),
        ],
        None,
        vec![Flag::Stale {
            machine: long.clone(),
        }],
    );
    for width in [40, 80] {
        let shown = said(&flagged, "work", width, false);
        let long_lines: Vec<&str> = shown
            .lines()
            .filter(|line| drawn_width(line) > width)
            .collect();
        let row = shown
            .lines()
            .find(|line| line.starts_with("  kestrel-"))
            .unwrap_or_default();
        assert!(
            long_lines.is_empty()
                && row.contains("…  no room")
                && shown.lines().filter(|line| line.contains("xxxx")).count() > 2,
            "a long name passed {width} columns, hid how it stands, or went \
             unsaid: {long_lines:?}\n{shown}"
        );
    }
    let whole = said(&flagged, "work", crate::swarm::WHOLE, false);
    assert!(
        whole.lines().filter(|line| line.contains(&long)).count() == 2,
        "drawn whole, the name was cut in its row or its sentence:\n{whole}"
    );
}

#[test]
fn a_figure_wider_than_its_header_widens_its_column() {
    let mut many = machine("kestrel", 0.9, 12_345, 1.75);
    many.idle = 7;
    let shown = said(
        &reading(vec![many, machine("osprey", 0.4, 13, 1.08)], None, vec![]),
        "work",
        crate::swarm::WHOLE,
        false,
    );
    let lines: Vec<&str> = shown.lines().collect();
    let busy = |line: &str| line.find("BUSY").map(|at| at + "BUSY".len());
    assert!(
        lines[2].contains(" BUSY  IDLE")
            && lines[3].contains("12345     7")
            && lines[4].contains("   13     3")
            && busy(lines[2]) == lines[3].find("12345").map(|at| at + 5),
        "busy right-aligned over its widest figure, idle still under its own:\n{shown}"
    );
}

/// The row `shown` draws for `name`, failing with the whole table where
/// it draws none.
fn row<'a>(shown: &'a str, name: &str) -> &'a str {
    let named = format!("  {name} ");
    shown
        .lines()
        .find(|line| line.starts_with(&named))
        .unwrap_or_else(|| panic!("no row for {name}:\n{shown}"))
}

/// `load` as a line kept of it says it, with `why` new work is kept
/// off it.
fn cordoned(load: &Load, why: &str) -> Load {
    let mut said = serde_json::to_value(load).expect("a load");
    said["cordoned"] = why.into();
    serde_json::from_value(said).expect("a load")
}

/// `load` as a line kept of it says it, with `why` it refuses new
/// work by the cordon's key.
fn refusing(load: &Load, why: &str) -> Load {
    let mut said = serde_json::to_value(load).expect("a load");
    said["refuses"] = why.into();
    serde_json::from_value(said).expect("a load")
}

// Council 000121: a machine that refuses by the cordon's key had no
// sentence, and the others said new work leans to it or should go to
// it, which placement never does.
#[test]
fn a_machine_that_refuses_by_the_cordons_key_is_said_and_no_work_leans_to_it() {
    let mut hot = machine("kestrel", 0.9, 28, 1.75);
    hot.over = true;
    let mut cool = machine("osprey", 0.4, 13, 1.08);
    cool.room = true;
    let flags = vec![
        Flag::HotWhileCool {
            hot: "kestrel".to_owned(),
            cool: "osprey".to_owned(),
        },
        Flag::Imbalanced,
    ];
    let machines = vec![hot, refusing(&cool, "its disk is being replaced")];
    let read = reading(machines, Some(0.25), flags);
    let shown = said(&read, "work", crate::swarm::WHOLE, false);
    for sentence in [
        "refuses: osprey takes only work that tolerates `cordoned`, since its disk is being \
         replaced\n",
        "hot while cool: kestrel is over while osprey has room, but osprey takes only work \
         that tolerates `cordoned`\n",
        "osprey 40% and 1.08; place weighs headroom, which would lean new work to osprey, but \
         it takes only work that tolerates `cordoned`\n",
    ] {
        assert!(shown.contains(sentence), "it says {sentence:?}:\n{shown}");
    }
    assert!(
        !shown.contains("leans to osprey") && !shown.contains("should go to osprey"),
        "no work is said to go to it:\n{shown}"
    );
    // A why that draws nothing is no reason.
    let read = reading(vec![refusing(&cool, "\u{fdd0}")], Some(0.03), vec![]);
    let shown = said(&read, "work", crate::swarm::WHOLE, false);
    let plain = "refuses: osprey takes only work that tolerates `cordoned`\n";
    assert!(shown.contains(plain), "{shown}");
}

// KP0L6A's third condition for the packer's loop switching on at home
// (2026-12-07): the balance says which machine new work is kept off
// and why, in a sentence of its own.
#[test]
fn a_machine_new_work_is_kept_off_is_said_with_why_before_the_pack() {
    let plain = vec![
        machine("kestrel", 0.3, 2, 0.25),
        machine("tern", 0.1, 0, 0.0),
    ];
    let mut read = reading(plain.clone(), Some(0.03), vec![]);
    read.pack = Some(Box::new(three_packing()));
    let shown = said(&read, "work", crate::swarm::WHOLE, false);
    assert!(
        !shown.contains("cordoned"),
        "nothing is said of a cordon where no machine is cordoned:\n{shown}"
    );

    read.machines = vec![
        plain[0].clone(),
        cordoned(&plain[1], "it is being emptied"),
        cordoned(
            &machine("te\u{1b}[31mrn", 0.1, 0, 0.0),
            "it said \u{1b}[31mso",
        ),
    ];
    let shown = said(&read, "work", crate::swarm::WHOLE, false);
    let kept_off = "cordoned: new work is kept off tern while another machine fits as well, \
                    since it is being emptied\n";
    let (at, pack) = (shown.find(kept_off), shown.find("pack: this minute"));
    assert!(
        at.is_some() && at < pack,
        "the machine and why are said, before whether the machines pack:\n{shown}"
    );
    // A machine may say a taint by the cordon's key of itself, so the
    // name is drawn as the pack's sentence draws one and the why with
    // nothing a terminal would act on.
    let odd = "cordoned: new work is kept off \"te\\u{1b}[31mrn\" while another machine fits \
               as well, since it said [31mso\n";
    assert!(
        shown.contains(odd) && !shown.contains('\u{1b}'),
        "an odd name is quoted as it was said and the why is cleaned:\n{shown}"
    );
}

// Council 000119: a row may hold any why, a line another build kept
// among them, so the sentence bounds it again, and says no `since`
// where there is none.
#[test]
fn a_cordons_why_is_drawn_bounded_and_an_empty_one_isnt_said() {
    let tern = machine("tern", 0.1, 0, 0.0);
    let shown = |why: &str| {
        let read = reading(vec![cordoned(&tern, why)], Some(0.03), vec![]);
        said(&read, "work", crate::swarm::WHOLE, false)
    };
    let long = shown(&"x".repeat(500));
    let drawn = format!("fits as well, since {}\u{2026}\n", "x".repeat(120));
    assert!(
        long.contains(&drawn),
        "120 characters of the why are drawn, and that it was cut:\n{long}"
    );
    // Council 000120: a why that draws nothing is no reason either.
    for none in ["", "  ", "\u{fdd0}\u{fdd1}"] {
        let shown = shown(none);
        let plain = "cordoned: new work is kept off tern while another machine fits as well\n";
        assert!(
            shown.contains(plain),
            "a why of {none:?} is no reason, so none is said:\n{shown}"
        );
    }
}

// Council 000119: a machine being emptied is soon the least loaded,
// so the imbalanced sentence said new work leans to the very machine
// the next sentence says it is kept off.
#[test]
fn an_imbalanced_realm_whose_least_loaded_is_cordoned_says_no_lean_to_it() {
    let osprey = machine("osprey", 0.4, 13, 1.08);
    let machines = vec![
        machine("kestrel", 0.9, 28, 1.75),
        cordoned(&osprey, "it is being emptied"),
    ];
    let read = reading(machines, Some(0.25), vec![Flag::Imbalanced]);
    let shown = said(&read, "work", crate::swarm::WHOLE, false);
    // Council 000120: "held" was more than placement keeps where the
    // other machine is over or unheard, so it says what a cordon is.
    let held = "osprey 40% and 1.08; place weighs headroom, which would lean new work to \
                osprey, but it is cordoned, so new work goes there only where no other \
                machine fits as well\n";
    assert!(
        shown.contains(held) && !shown.contains("new work leans to osprey"),
        "the lean is said as a cordon keeps it:\n{shown}"
    );
}

// Council 000121: placement sends new work to a cordoned machine with
// room before one that is over, so beside the hot machine the cordon
// keeps nothing off the cool one. It keeps work off it only for a
// machine with room that isn't cordoned, which the pair doesn't name.
#[test]
fn a_hot_machine_beside_a_cordoned_cool_one_says_who_takes_the_work() {
    let mut hot = machine("kestrel", 0.9, 28, 1.75);
    hot.over = true;
    let mut cool = machine("osprey", 0.2, 1, 0.1);
    cool.room = true;
    let cool = cordoned(&cool, "it is being emptied");
    let flags = vec![Flag::HotWhileCool {
        hot: "kestrel".to_owned(),
        cool: "osprey".to_owned(),
    }];
    // With no machine beside them, or none within its limits that
    // isn't cordoned or refusing, the work still goes to the cordoned
    // one. Council 000123: placement puts a cordoned machine after any
    // that isn't and is neither over nor unheard, whatever room it
    // has, so one with no room takes the work before it too.
    let mut full = machine("tern", 0.7, 9, 0.9);
    let mut over_too = machine("tern", 0.95, 9, 0.9);
    over_too.over = true;
    let mut cordoned_too = machine("wren", 0.2, 1, 0.1);
    cordoned_too.room = true;
    let cordoned_too = cordoned(&cordoned_too, "its own word");
    let mut refuser = machine("skiff", 0.2, 1, 0.1);
    refuser.room = true;
    let refuser = refusing(&refuser, "its own word");
    let mut unready = machine("harbour", 0.2, 1, 0.1);
    unready.room = true;
    unready.ready = false;
    let still = "hot while cool: kestrel is over while osprey has room; new work should go to \
                 osprey, cordoned as it is, since no machine that isn't cordoned is within its \
                 limits, and each minute of this counts against place's weights\n";
    for beside in [vec![], vec![over_too, cordoned_too, refuser, unready]] {
        let mut machines = vec![hot.clone(), cool.clone()];
        machines.extend(beside);
        let read = reading(machines, Some(0.4), flags.clone());
        let shown = said(&read, "work", crate::swarm::WHOLE, false);
        assert!(shown.contains(still), "the work still goes to it:\n{shown}");
    }
    // With one within its limits and no cordon, the cordon is why.
    let kept = "hot while cool: kestrel is over while osprey has room, but osprey is cordoned, \
                so new work goes there only where no other machine fits as well\n";
    for room in [false, true] {
        full.room = room;
        let machines = vec![hot.clone(), cool.clone(), full.clone()];
        let read = reading(machines, Some(0.4), flags.clone());
        let shown = said(&read, "work", crate::swarm::WHOLE, false);
        assert!(
            shown.contains(kept) && !shown.contains("should go to osprey"),
            "the cordon keeps the work for the one that isn't:\n{shown}"
        );
    }
}

/// `load` as a line kept of it says it, refusing new work by `key`
/// for `why`.
fn refusing_by(load: &Load, key: &str, why: &str) -> Load {
    let mut said = serde_json::to_value(load).expect("a load");
    said["refuses"] = why.into();
    said["refuses_by"] = key.into();
    serde_json::from_value(said).expect("a load")
}

/// A machine with room that carries `load`.
fn cool(name: &str, load: f64) -> Load {
    let mut one = machine(name, load, 1, 0.1);
    one.room = true;
    one
}

/// `hot` over while each of `cools` has room, as a reading flags it.
fn hot_while(hot: &str, cools: &[&str]) -> Vec<Flag> {
    cools
        .iter()
        .map(|cool| Flag::HotWhileCool {
            hot: hot.to_owned(),
            cool: (*cool).to_owned(),
        })
        .collect()
}

/// `machines` under `flags`, drawn whole.
fn whole(machines: Vec<Load>, flags: Vec<Flag>) -> String {
    said(
        &reading(machines, Some(0.3), flags),
        "work",
        crate::swarm::WHOLE,
        false,
    )
}

// WCJQSG's look at home (2026-12-07): one machine over beside 27 with
// room was the same sentence 27 times, a wall over the three that
// mattered.
#[test]
fn a_hot_machine_beside_many_with_room_is_one_sentence_naming_the_best() {
    let mut hot = machine("kestrel", 0.9, 28, 1.75);
    hot.over = true;
    let four = vec![
        hot.clone(),
        cool("osprey", 0.3),
        cool("tern", 0.1),
        cool("wren", 0.2),
        cool("skiff", 0.4),
    ];
    let flags = hot_while("kestrel", &["osprey", "tern", "wren", "skiff"]);
    let shown = whole(four, flags);
    let one = "hot while cool: kestrel is over while 4 machines have room; new work should go \
               to tern or wren, the least loaded of them, and each minute of this counts \
               against place's weights\n";
    assert!(shown.contains(one), "the two least loaded named:\n{shown}");
    assert_eq!(shown.matches("hot while cool:").count(), 1, "{shown}");
    // Two with room are both named, the less loaded first.
    let two = vec![hot.clone(), cool("osprey", 0.3), cool("tern", 0.1)];
    let shown = whole(two, hot_while("kestrel", &["osprey", "tern"]));
    let both = "hot while cool: kestrel is over while 2 machines have room; new work should go \
                to tern or osprey, and each minute of this counts against place's weights\n";
    assert!(shown.contains(both), "{shown}");
    // Each machine that is over has a sentence of its own.
    let mut second = machine("skiff", 0.95, 9, 1.0);
    second.over = true;
    let cools = ["osprey", "tern", "wren"];
    let realm = vec![
        hot,
        second,
        cool("osprey", 0.3),
        cool("tern", 0.1),
        cool("wren", 0.2),
    ];
    let mut flags = hot_while("kestrel", &cools);
    flags.extend(hot_while("skiff", &cools));
    let shown = whole(realm, flags);
    assert_eq!(shown.matches("hot while cool:").count(), 2, "{shown}");
    let its_own = "hot while cool: skiff is over while 3 machines have room; new work should go \
                   to tern or wren, the least loaded of them, and each minute";
    assert!(shown.contains(its_own), "{shown}");
}

// A cordoned machine with room goes after one that isn't, so the
// machines named are those not cordoned; with none, the work goes to
// the cordoned still, as it does beside one alone.
#[test]
fn many_with_room_beside_a_hot_machine_say_which_are_cordoned() {
    let mut hot = machine("kestrel", 0.9, 28, 1.75);
    hot.over = true;
    let loads = [
        ("osprey", 0.3),
        ("tern", 0.1),
        ("wren", 0.2),
        ("skiff", 0.4),
    ];
    // The four with room, those named in `off` cordoned.
    let shown = |off: &[&str]| {
        let mut machines = vec![hot.clone()];
        machines.extend(loads.iter().map(|(name, load)| {
            let one = cool(name, *load);
            if off.contains(name) {
                cordoned(&one, "it is being emptied")
            } else {
                one
            }
        }));
        let flags = hot_while("kestrel", &["osprey", "tern", "wren", "skiff"]);
        whole(machines, flags)
    };
    for (off, sentence) in [
        (
            &["tern"][..],
            "hot while cool: kestrel is over while 4 machines have room, 1 of them cordoned; \
             new work should go to wren or osprey, the least loaded of those that aren't, and \
             each minute of this counts against place's weights\n",
        ),
        (
            &["tern", "wren"][..],
            "hot while cool: kestrel is over while 4 machines have room, 2 of them cordoned; \
             new work should go to osprey or skiff, which aren't, and each minute of this \
             counts against place's weights\n",
        ),
        (
            &["tern", "wren", "osprey"][..],
            "hot while cool: kestrel is over while 4 machines have room, 3 of them cordoned; \
             new work should go to skiff, which isn't, and each minute of this counts against \
             place's weights\n",
        ),
        (
            &["tern", "wren", "osprey", "skiff"][..],
            "hot while cool: kestrel is over while 4 machines have room, each of them \
             cordoned; new work should go to tern or wren still, the least loaded of them, \
             since no machine that isn't cordoned is within its limits, and each minute of \
             this counts against place's weights\n",
        ),
    ] {
        let shown = shown(off);
        assert!(shown.contains(sentence), "with {off:?} cordoned:\n{shown}");
        assert_eq!(shown.matches("hot while cool:").count(), 1, "{shown}");
    }
    // One within its limits that isn't cordoned takes the work before
    // any of them, though it has no room.
    let three = ["osprey", "tern", "wren"];
    let mut machines = vec![hot.clone(), machine("skiff", 0.7, 9, 0.9)];
    machines.extend(
        three
            .iter()
            .map(|name| cordoned(&cool(name, 0.2), "it is being emptied")),
    );
    let kept_off = whole(machines, hot_while("kestrel", &three));
    let kept = "hot while cool: kestrel is over while 3 machines have room, each of them \
                cordoned, so new work goes to them only where no other machine fits as well\n";
    assert!(
        kept_off.contains(kept) && !kept_off.contains("should go to"),
        "{kept_off}"
    );
}

// A flag names each machine with room, one that refuses among them:
// it is no place for new work, so it is neither counted nor named.
#[test]
fn a_machine_with_room_that_refuses_is_left_out_of_the_sentence() {
    let mut hot = machine("kestrel", 0.9, 28, 1.75);
    hot.over = true;
    let held = |name: &str| refusing_by(&cool(name, 0.1), "key-held", "it holds a key");
    let machines = vec![
        hot.clone(),
        cool("osprey", 0.3),
        held("tern"),
        cool("wren", 0.2),
    ];
    let shown = whole(machines, hot_while("kestrel", &["osprey", "tern", "wren"]));
    let left_out = "hot while cool: kestrel is over while 2 machines have room; new work should \
                    go to wren or osprey, and each minute of this counts against place's \
                    weights\n";
    assert!(shown.contains(left_out), "{shown}");
    // Where each one flagged refuses, none is a place for it.
    let machines = vec![hot, held("tern"), held("wren")];
    let shown = whole(machines, hot_while("kestrel", &["tern", "wren"]));
    let none = "hot while cool: kestrel is over while 2 machines have room, but each takes only \
                work that tolerates what it refuses by\n";
    assert!(
        shown.contains(none) && !shown.contains("should go to"),
        "{shown}"
    );
}

// WCJQSG's look at home (2026-12-07): machines that refuse read as
// machines with room. One that refuses by any key stands as refusing in its row,
// and those that refuse by one key share a sentence.
#[test]
fn machines_that_refuse_by_any_key_stand_as_refusing_and_share_a_sentence() {
    let keyed = "not yet keyed and at main";
    let step = |name: &str, why: &str| refusing_by(&cool(name, 0.1), "stepping", why);
    let realm = |others: Vec<Load>| {
        let mut machines = vec![machine("kestrel", 0.9, 28, 1.75), cool("osprey", 0.4)];
        machines.extend(others);
        whole(machines, vec![])
    };
    let shown = realm(vec![
        step("skiff", keyed),
        step("tern", keyed),
        step("wren", keyed),
    ]);
    assert!(row(&shown, "tern").contains("refuses"), "{shown}");
    assert!(row(&shown, "osprey").contains("room"), "{shown}");
    let three = "refuses: skiff, tern and wren take only work that tolerates `stepping`, since \
                 not yet keyed and at main\n";
    assert!(shown.contains(three), "{shown}");
    assert_eq!(shown.matches("refuses:").count(), 1, "{shown}");
    // Past three, the rest are counted.
    let mut most = step("kestrel", keyed);
    most.room = false;
    let four = vec![
        most,
        cool("osprey", 0.4),
        step("skiff", keyed),
        step("tern", keyed),
        step("wren", keyed),
    ];
    let shown = whole(four, vec![]);
    let more = "refuses: kestrel, skiff, tern and 1 more take only work that tolerates \
                `stepping`, since not yet keyed and at main\n";
    assert!(shown.contains(more), "{shown}");
    // Whys that differ are each machine's own, so none is said, and a
    // machine not ready is said as that and no more.
    let mut away = step("wren", keyed);
    away.ready = false;
    let shown = realm(vec![
        step("skiff", keyed),
        step("tern", "its own word"),
        away,
    ]);
    let two = "refuses: skiff and tern take only work that tolerates `stepping`\n";
    assert!(shown.contains(two), "{shown}");
    assert!(row(&shown, "wren").contains("not ready"), "{shown}");
    // Each key has its sentence, and one machine alone is named so.
    let alone = refusing_by(&cool("skiff", 0.1), "key-held", "it holds a key");
    let shown = realm(vec![alone, step("tern", keyed), step("wren", keyed)]);
    for sentence in [
        "refuses: skiff takes only work that tolerates `key-held`, since it holds a key\n",
        "refuses: tern and wren take only work that tolerates `stepping`, since not yet keyed \
         and at main\n",
    ] {
        assert!(shown.contains(sentence), "it says {sentence:?}:\n{shown}");
    }
}

// Our council on what a room lacks (2026-12-07): a room that says a
// session there would lack a thing was said to take only work that
// tolerates its key, though every run still goes there.
#[test]
fn a_machine_that_lacks_a_thing_is_said_to_take_runs_and_refuse_sessions() {
    let mut hot = machine("kestrel", 0.9, 28, 1.75);
    hot.over = true;
    let flags = vec![
        Flag::HotWhileCool {
            hot: "kestrel".to_owned(),
            cool: "osprey".to_owned(),
        },
        Flag::Imbalanced,
    ];
    let shown = whole(vec![hot, lacking("osprey")], flags);
    for sentence in [
        "refuses: osprey takes runs, and of sessions only those that tolerate `lacks-delta`, \
         since its own record says a session there would lack delta (key lacks-delta); no run is \
         kept off\n",
        "hot while cool: kestrel is over while osprey has room, but osprey takes runs, and of \
         sessions only those that tolerate `lacks-delta`\n",
        "place weighs headroom, which would lean new work to osprey, but it takes runs, and \
         of sessions only those that tolerate `lacks-delta`\n",
    ] {
        assert!(shown.contains(sentence), "it says {sentence:?}:\n{shown}");
    }
    // Two that take runs are said together.
    let shown = whole(vec![lacking("osprey"), lacking("tern")], vec![]);
    let both = "refuses: osprey and tern take runs, and of sessions only those that tolerate \
                `lacks-delta`, since";
    assert!(shown.contains(both), "{shown}");
}

/// A machine with room whose room says a session there would lack
/// Delta's token, as a line kept of it says it: runs still go there.
fn lacking(name: &str) -> Load {
    let why = "its own record says a session there would lack delta (key lacks-delta); no run is \
               kept off";
    let mut one = refusing_by(&cool(name, 0.4), "lacks-delta", why);
    one.takes_runs = Runs::Still;
    one
}

// Our council on what a room lacks (2026-12-07): a room that takes
// runs and a machine that declares the same key, and takes none, were
// one sentence, which said the room takes no run. In the same answer
// the room's own row and its other sentences said it does.
#[test]
fn a_machine_that_takes_runs_is_said_apart_from_one_under_its_key_that_takes_none() {
    let declares = refusing_by(&cool("wren", 0.4), "lacks-delta", "its keeper's word");
    let shown = whole(vec![lacking("osprey"), declares, lacking("tern")], vec![]);
    for sentence in [
        "refuses: osprey and tern take runs, and of sessions only those that tolerate \
         `lacks-delta`, since its own record says",
        "refuses: wren takes only work that tolerates `lacks-delta`, since its keeper's word\n",
    ] {
        assert!(shown.contains(sentence), "it says {sentence:?}:\n{shown}");
    }
    assert!(
        !shown.contains("osprey, wren") && !shown.contains("wren and"),
        "and no sentence says the three as one:\n{shown}"
    );
}

// Our council on what a room lacks (2026-12-07): several rooms that
// lost one token together, each with room beside a machine that is
// over, is what a room's lack looks like, and that sentence and the
// flags held still said each takes only work that tolerates its key.
#[test]
fn worker_machines_that_lack_a_thing_beside_a_hot_machine_are_said_to_take_runs() {
    let mut hot = machine("kestrel", 0.9, 28, 1.75);
    hot.over = true;
    let flags = hot_while("kestrel", &["osprey", "tern"]);
    let rows = vec![hot.clone(), lacking("osprey"), lacking("tern")];
    let shown = whole(rows.clone(), flags.clone());
    let each = "hot while cool: kestrel is over while 2 machines have room, but each takes \
                runs, and of sessions only those that tolerate what it refuses by\n";
    assert!(shown.contains(each), "{shown}");
    let mut read = reading(rows, None, vec![]);
    read.held = Some(flags.clone());
    let shown = said(&read, "work", crate::swarm::WHOLE, false);
    let held = "held: kestrel hot while each with room refuses sessions, in most of";
    assert!(shown.contains(held), "{shown}");
    // Beside one that takes no run, how many still take runs is said,
    // and the flags held say no more than that each refuses.
    let stepping = refusing_by(&cool("tern", 0.1), "stepping", "not yet keyed");
    let rows = vec![hot, lacking("osprey"), stepping];
    let shown = whole(rows.clone(), flags.clone());
    let some = "hot while cool: kestrel is over while 2 machines have room, but each takes \
                only work that tolerates what it refuses by, though runs still go to 1 of \
                them\n";
    assert!(shown.contains(some), "{shown}");
    let mut read = reading(rows, None, vec![]);
    read.held = Some(flags);
    let shown = said(&read, "work", crate::swarm::WHOLE, false);
    let held = "held: kestrel hot while each with room refuses, in most of";
    assert!(shown.contains(held), "{shown}");
}

// Council 000124: a key is a machine's own word, and between
// backticks it could close them and write on as the sentence's own
// advice. One that isn't a plain word is quoted as an odd name is,
// in each sentence that says it.
#[test]
fn a_key_that_isnt_a_plain_word_is_quoted_wherever_it_is_said() {
    let mut hot = machine("kestrel", 0.9, 28, 1.75);
    hot.over = true;
    let odd = "cordoned`; new work should go to tern";
    let lightest = refusing_by(&cool("osprey", 0.05), odd, "");
    let mut flags = hot_while("kestrel", &["osprey"]);
    flags.push(Flag::Imbalanced);
    let shown = whole(vec![hot, lightest], flags);
    let quoted = "only work that tolerates \"cordoned`; new work should go to tern\"";
    for word in ["refuses: ", "hot while cool: ", "imbalanced: "] {
        let sentence = (shown
            .lines()
            .find(|line| line.trim_start().starts_with(word)))
        .unwrap_or_else(|| panic!("no sentence of {word:?}:\n{shown}"));
        assert!(sentence.ends_with(quoted), "{sentence}");
    }
    assert!(!shown.contains("tolerates `"), "{shown}");
}

// Council 000124: a flag may name a machine the reading holds no row
// of, as a line another build kept can. Nothing shows such a machine
// takes work, so it is neither counted among those with room nor
// named as where new work should go.
#[test]
fn a_machine_a_flag_names_with_no_row_is_no_place_for_new_work() {
    let mut hot = machine("kestrel", 0.9, 28, 1.75);
    hot.over = true;
    let machines = vec![hot.clone(), cool("osprey", 0.3), cool("wren", 0.2)];
    let shown = whole(machines, hot_while("kestrel", &["osprey", "tern", "wren"]));
    let rest = "hot while cool: kestrel is over while 2 machines have room; new work should go \
                to wren or osprey, and each minute of this counts against place's weights\n";
    assert!(shown.contains(rest), "{shown}");
    let shown = whole(vec![hot.clone()], hot_while("kestrel", &["tern"]));
    let unread = "hot while cool: kestrel is over while tern has room, but nothing here shows \
                  tern takes new work\n";
    assert!(
        shown.contains(unread) && !shown.contains("should go to"),
        "{shown}"
    );
    // With no row of any flagged, and beside one that refuses.
    let held = refusing_by(&cool("wren", 0.1), "key-held", "it holds a key");
    for machines in [vec![hot.clone()], vec![hot.clone(), held]] {
        let shown = whole(machines, hot_while("kestrel", &["tern", "wren"]));
        let none = "hot while cool: kestrel is over while 2 machines have room, but nothing \
                    here shows any of them takes new work\n";
        assert!(
            shown.contains(none) && !shown.contains("should go to"),
            "{shown}"
        );
    }
}

// Our council on a move's target (8 December 2026): facts dated
// ahead are flagged stale now, and "-200 s old" says nothing.
#[test]
fn facts_dated_too_far_ahead_are_said_as_ahead_and_not_as_old() {
    let mut ahead = cool("osprey", 0.2);
    ahead.age = Some(-200);
    let stale = Flag::Stale {
        machine: "osprey".to_owned(),
    };
    let read = reading(vec![ahead], None, vec![stale]);
    let shown = said(&read, "work", crate::swarm::WHOLE, false);
    assert!(
        shown.contains(
            "stale: osprey's facts are dated 3 min ahead, too far from now to place by; its \
             clock or this machine's may be wrong, and placing there is placing blind\n"
        ),
        "{shown}"
    );
}

// Our council on a reading's one freshness (8 December 2026): a
// machine flagged stale was still named as where new work should go,
// a line above the one saying that placing there is placing blind.
#[test]
fn a_machine_with_room_and_no_fresh_facts_is_no_place_new_work_should_go() {
    use super::super::STALE_SECONDS;
    let old = |name: &str| {
        let mut one = cool(name, 0.2);
        one.age = Some(STALE_SECONDS + 1);
        one
    };
    let step = |name: &str| refusing_by(&cool(name, 0.1), "stepping", "not yet keyed");
    let drawn = |others: Vec<Load>| {
        let names: Vec<String> = others.iter().map(|one| one.machine.clone()).collect();
        let cools: Vec<&str> = names.iter().map(String::as_str).collect();
        let mut machines = vec![machine("kestrel", 0.9, 28, 1.75)];
        machines.extend(others);
        whole(machines, hot_while("kestrel", &cools))
    };
    let shown = drawn(vec![old("osprey")]);
    assert!(
        shown.contains(
            "hot while cool: kestrel is over while osprey last said it had room, but osprey's \
             facts aren't fresh enough to place by, so no new work should go there by them\n"
        ),
        "{shown}"
    );
    let shown = drawn(vec![old("osprey"), cool("tern", 0.3)]);
    assert!(
        shown.contains(
            "hot while cool: kestrel is over while tern has room; new work should go to tern,"
        ),
        "the one with fresh facts is the place:\n{shown}"
    );
    let shown = drawn(vec![old("osprey"), old("tern")]);
    assert!(
        shown.contains(
            "hot while cool: kestrel is over while 2 machines last said they had room, but \
             none of them says facts fresh enough to place by\n"
        ),
        "{shown}"
    );
    let shown = drawn(vec![old("osprey"), step("tern"), step("wren")]);
    assert!(
        shown.contains(
            "hot while cool: kestrel is over while 3 machines have room, but 1 of them says \
             no fresh facts, and of the rest each takes only work that tolerates what it \
             refuses by\n"
        ),
        "{shown}"
    );
    let shown = drawn(vec![old("osprey"), old("skiff"), step("tern")]);
    assert!(
        shown.contains(
            "hot while cool: kestrel is over while 3 machines have room, but 2 of them say \
             no fresh facts, and tern takes only work that tolerates `stepping`\n"
        ),
        "{shown}"
    );
}

// Our council on a reading's one freshness (8 December 2026): a
// machine that says no time read "unknown old" with a link to blame,
// and one dated ahead still showed an age below nothing in its row.
#[test]
fn facts_that_say_no_time_are_said_so_and_not_as_unknown_old() {
    let mut undated = cool("osprey", 0.2);
    undated.age = None;
    let stale = Flag::Stale {
        machine: "osprey".to_owned(),
    };
    let read = reading(vec![undated], None, vec![stale]);
    let shown = said(&read, "work", crate::swarm::WHOLE, false);
    assert!(
        shown.contains(
            "stale: osprey's facts say no time that can be read for when they were \
             measured, so they can't be placed by; placing there is placing blind\n"
        ),
        "{shown}"
    );
}

#[test]
fn a_row_says_facts_dated_ahead_as_ahead_and_never_as_an_age_below_nothing() {
    let mut ahead = cool("osprey", 0.2);
    ahead.age = Some(-200);
    let mut near = cool("tern", 0.2);
    near.age = Some(-40);
    let read = reading(vec![ahead, near], None, vec![]);
    let shown = said(&read, "work", crate::swarm::WHOLE, false);
    assert!(
        shown.contains("  +3 min\n") && shown.contains("   +40 s\n"),
        "{shown}"
    );
    assert!(
        !shown.contains("-200 s") && !shown.contains("-40 s"),
        "{shown}"
    );
}

// Council 000124: a machine that says no load, or whose facts are
// too old to place by, isn't shown within its limits, and placement
// ranks one it hasn't heard after a cordoned machine with room. So
// beside a hot machine it keeps no work off the cordoned one.
#[test]
fn a_machine_whose_load_isnt_known_keeps_no_work_off_a_cordoned_one() {
    use super::super::STALE_SECONDS;
    let mut hot = machine("kestrel", 0.9, 28, 1.75);
    hot.over = true;
    let off = |name: &str| cordoned(&cool(name, 0.2), "it is being emptied");
    let mut unsaid = machine("tern", 0.0, 0, 0.0);
    (unsaid.load, unsaid.stall, unsaid.processor) = (None, None, None);
    let mut old = machine("tern", 0.3, 1, 0.1);
    old.age = Some(STALE_SECONDS + 1);
    let mut ageless = machine("tern", 0.3, 1, 0.1);
    ageless.age = None;
    let mut ahead = machine("tern", 0.3, 1, 0.1);
    ahead.age = Some(-STALE_SECONDS - 1);
    let still = "hot while cool: kestrel is over while osprey has room; new work should go to \
                 osprey, cordoned as it is, since no machine that isn't cordoned is within its \
                 limits, and each minute of this counts against place's weights\n";
    let both = "hot while cool: kestrel is over while 2 machines have room, each of them \
                cordoned; new work should go to osprey or wren still, since no machine that \
                isn't cordoned is within its limits, and each minute of this counts against \
                place's weights\n";
    for beside in [unsaid, old, ageless, ahead] {
        let one = vec![hot.clone(), off("osprey"), beside.clone()];
        let shown = whole(one, hot_while("kestrel", &["osprey"]));
        assert!(shown.contains(still), "beside {beside:?}:\n{shown}");
        let two = vec![hot.clone(), off("osprey"), off("wren"), beside.clone()];
        let shown = whole(two, hot_while("kestrel", &["osprey", "wren"]));
        assert!(shown.contains(both), "beside {beside:?}:\n{shown}");
    }
    // One whose facts are as old as may be placed by still goes first.
    let mut edge = machine("tern", 0.7, 9, 0.9);
    edge.age = Some(STALE_SECONDS);
    let shown = whole(
        vec![hot, off("osprey"), edge],
        hot_while("kestrel", &["osprey"]),
    );
    let kept = "hot while cool: kestrel is over while osprey has room, but osprey is cordoned, \
                so new work goes there only where no other machine fits as well\n";
    assert!(shown.contains(kept), "{shown}");
}

// New work leans to the least loaded machine that takes it, so one
// that refuses is passed over for the next, and named only where no
// other is left.
#[test]
fn an_imbalanced_realm_leans_to_the_least_loaded_that_doesnt_refuse() {
    let most = machine("kestrel", 0.9, 28, 1.75);
    let mut next = machine("osprey", 0.4, 13, 1.08);
    next.room = true;
    let lightest = refusing_by(&cool("tern", 0.05), "stepping", "not yet keyed");
    let shown = whole(
        vec![most.clone(), next, lightest.clone()],
        vec![Flag::Imbalanced],
    );
    let leans = "imbalanced: kestrel carries 90% and 1.75 busy sessions a core, osprey 40% and \
                 1.08; place weighs headroom, so new work leans to osprey until the two even \
                 out\n";
    assert!(shown.contains(leans), "{shown}");
    let shown = whole(vec![most, lightest], vec![Flag::Imbalanced]);
    let none = "imbalanced: kestrel carries 90% and 1.75 busy sessions a core, tern 5% and \
                0.10; place weighs headroom, which would lean new work to tern, but it takes \
                only work that tolerates `stepping`\n";
    assert!(shown.contains(none), "{shown}");
}

// Our council on a reading's one freshness (8 December 2026): the
// imbalanced sentence still said new work leans to a machine whose
// facts are too old to place by, a line from the one saying no new
// work should go there. Such a one is passed over for the next, as
// one that refuses is, and named only where no other that doesn't
// refuse is left, saying why nothing leans there.
#[test]
fn an_imbalanced_realm_leans_to_the_least_loaded_whose_facts_are_fresh() {
    let most = machine("kestrel", 0.9, 28, 1.75);
    let mut next = machine("osprey", 0.4, 13, 1.08);
    next.room = true;
    let mut lightest = cool("tern", 0.05);
    lightest.age = Some(super::super::STALE_SECONDS + 1);
    let shown = whole(
        vec![most.clone(), next, lightest.clone()],
        vec![Flag::Imbalanced],
    );
    let leans = "imbalanced: kestrel carries 90% and 1.75 busy sessions a core, osprey 40% and \
                 1.08; place weighs headroom, so new work leans to osprey until the two even \
                 out\n";
    assert!(shown.contains(leans), "{shown}");
    let shown = whole(vec![most.clone(), lightest.clone()], vec![Flag::Imbalanced]);
    let none = "imbalanced: kestrel carries 90% and 1.75 busy sessions a core, tern 5% and \
                0.10; place weighs headroom, which would lean new work to tern, but its \
                facts can't be placed by\n";
    assert!(shown.contains(none), "{shown}");
    // One that refuses goes before one with old facts: what it
    // refuses is its own word, and holds whatever its facts' age.
    let both = refusing_by(&lightest, "stepping", "not yet keyed");
    let shown = whole(vec![most, both], vec![Flag::Imbalanced]);
    let refuses = "which would lean new work to tern, but it takes only work that tolerates \
                   `stepping`\n";
    assert!(shown.contains(refuses), "{shown}");
}

// Our council on that cut (000200, 000201): with a lighter machine
// that refuses beside it, the stale one is still the one named, as it
// is the least loaded that doesn't refuse.
#[test]
fn a_stale_machine_is_named_past_a_lighter_one_that_refuses() {
    let mut stale = cool("tern", 0.05);
    stale.age = Some(super::super::STALE_SECONDS + 1);
    let lighter = refusing_by(&cool("wren", 0.02), "stepping", "not yet keyed");
    let shown = whole(
        vec![machine("kestrel", 0.9, 28, 1.75), stale, lighter],
        vec![Flag::Imbalanced],
    );
    let named = "which would lean new work to tern, but its facts can't be placed by\n";
    assert!(shown.contains(named), "{shown}");
}

/// A machine with room whose facts are a second too old to place by.
fn old(name: &str) -> Load {
    let mut one = cool(name, 0.2);
    one.age = Some(super::super::STALE_SECONDS + 1);
    one
}

/// What is said of a reading where kestrel is over, `others` are the
/// rows beside it, and it is held hot while each of `cools` is cool.
fn held_beside(cools: &[&str], others: Vec<Load>) -> String {
    let held = hot_while("kestrel", cools);
    let mut rows = vec![machine("kestrel", 0.9, 28, 1.75)];
    rows.extend(others);
    let mut read = reading(rows, None, held.clone());
    read.held = Some(held);
    said(&read, "work", crate::swarm::WHOLE, false)
}

/// The line of flags held saying `what`.
fn held_line(what: &str) -> String {
    format!("held: {what}, in most of the last ten minutes\n")
}

// And the flags held counted such a machine as cool still, so the two
// lines of one reading said different counts. It is counted out, as
// its sentence leaves it out.
#[test]
fn the_flags_held_count_out_a_machine_whose_facts_arent_fresh() {
    let shown = held_beside(
        &["osprey", "tern", "wren"],
        vec![old("osprey"), cool("tern", 0.1), cool("wren", 0.1)],
    );
    assert!(
        shown.contains("kestrel is over while 2 machines have room"),
        "{shown}"
    );
    let fewer = held_line("kestrel hot while 2 cool");
    assert!(
        shown.contains(&fewer),
        "as its sentence counts them: {shown}"
    );
}

// Our council on that cut (000201): one fresh beside one stale is the
// one named, which no drawing reached.
#[test]
fn the_flags_held_name_the_one_fresh_machine_beside_a_stale_one() {
    let shown = held_beside(&["osprey", "tern"], vec![old("osprey"), cool("tern", 0.1)]);
    let one = held_line("kestrel hot while tern cool");
    assert!(shown.contains(&one), "{shown}");
}

// A hot machine with none left beside it says so, whether three are
// stale or the one pair a small realm holds.
#[test]
fn the_flags_held_say_where_none_with_room_has_fresh_facts() {
    let none = held_line("kestrel hot while none with room has fresh facts");
    let shown = held_beside(
        &["osprey", "tern", "wren"],
        vec![old("osprey"), old("tern"), old("wren")],
    );
    assert!(shown.contains(&none), "{shown}");
    let shown = held_beside(&["osprey"], vec![old("osprey")]);
    assert!(shown.contains(&none), "of the one pair: {shown}");
    // One that is stale and refuses is said as refusing, as in the
    // sentence above: what it refuses is its own word.
    let both = refusing_by(&old("osprey"), "stepping", "not yet keyed");
    let shown = held_beside(&["osprey"], vec![both]);
    let refuses = held_line("kestrel hot while each with room refuses");
    assert!(shown.contains(&refuses), "{shown}");
}

// Our council on two cuts of this (000200, 000201): where a machine
// with fresh facts refused beside the stale ones, the line first said
// none with room had fresh facts, and then that none takes new work,
// though a room that lacks a thing still takes runs and the sentence
// above says so. It says what is true of each: it refuses, by its
// row's own word, or has no fresh facts.
#[test]
fn the_flags_held_say_both_where_some_are_stale_and_the_rest_refuse() {
    let either = held_line("kestrel hot while each with room refuses or has no fresh facts");
    let step = refusing_by(&cool("wren", 0.1), "stepping", "not yet keyed");
    let shown = held_beside(
        &["osprey", "tern", "wren"],
        vec![old("osprey"), old("tern"), step],
    );
    let above = "kestrel is over while 3 machines have room, but 2 of them say no fresh facts";
    assert!(shown.contains(above), "{shown}");
    assert!(shown.contains(&either), "as its sentence says: {shown}");
    let shown = held_beside(&["osprey", "tern"], vec![old("osprey"), lacking("tern")]);
    assert!(shown.contains("and tern takes runs"), "{shown}");
    assert!(shown.contains(&either), "{shown}");
    assert!(!shown.contains("takes new work"), "{shown}");
}

// The flags held said each pair too, 27 of them in a line.
#[test]
fn the_flags_held_count_the_machines_with_room_beside_a_hot_one() {
    let mut held = hot_while("kestrel", &["osprey", "tern", "wren"]);
    held.push(Flag::Imbalanced);
    held.extend(hot_while("skiff", &["osprey"]));
    let mut read = reading(vec![machine("kestrel", 0.9, 28, 1.75)], None, vec![]);
    read.held = Some(held.clone());
    let shown = said(&read, "work", crate::swarm::WHOLE, false);
    let folded = "held: kestrel hot while 3 cool, imbalanced, skiff hot while osprey cool, in \
                  most of the last ten minutes\n";
    assert!(shown.contains(folded), "{shown}");
    // One that refuses now is counted out, as the sentence leaves it
    // out, and a machine with none left beside it says so.
    let stepping = |name: &str| refusing_by(&cool(name, 0.1), "stepping", "not yet keyed");
    let rows = vec![machine("kestrel", 0.9, 28, 1.75), stepping("tern")];
    let mut read = reading(rows, None, vec![]);
    read.held = Some(held.clone());
    let shown = said(&read, "work", crate::swarm::WHOLE, false);
    let fewer = "held: kestrel hot while 2 cool, imbalanced, skiff hot while osprey cool, in \
                 most of the last ten minutes\n";
    assert!(shown.contains(fewer), "{shown}");
    let rows = vec![stepping("osprey"), stepping("tern"), stepping("wren")];
    let mut read = reading(rows, None, vec![]);
    read.held = Some(held);
    let shown = said(&read, "work", crate::swarm::WHOLE, false);
    let none = "held: kestrel hot while each with room refuses, imbalanced, skiff hot while \
                each with room refuses, in most of the last ten minutes\n";
    assert!(shown.contains(none), "{shown}");
}

#[test]
fn a_machine_over_by_its_lively_ceiling_alone_says_so_and_why() {
    let mut queued = machine("kestrel", 0.9, 28, 1.75);
    queued.over = true;
    queued.past = vec![crate::room::Limit::Cpu];
    let mut lively = machine("tern", 0.45, 4, 0.25);
    lively.over = true;
    lively.lively = Some(
        "it is kept lively, at processor pressure 30 at most, and is at 45 over ten seconds"
            .to_owned(),
    );
    // Kept lively and stalled on its processors, so past its queue's
    // limit and its ceiling both.
    let mut both = machine("skiff", 0.95, 30, 1.9);
    both.over = true;
    both.past = vec![crate::room::Limit::Cpu];
    both.lively = Some(
        "it is kept lively, at processor pressure 30 at most, and is at 86 over ten seconds"
            .to_owned(),
    );
    let mut machines = vec![queued, lively, both];
    let shown = said(
        &reading(machines.clone(), None, vec![]),
        "work",
        crate::swarm::WHOLE,
        false,
    );
    assert!(
        row(&shown, "kestrel").starts_with("  kestrel  over ")
            && row(&shown, "skiff").starts_with("  skiff    over ")
            && row(&shown, "tern").starts_with("  tern     lively "),
        "past its queue's limit it stands over, whatever its ceiling:\n{shown}"
    );
    assert!(
        shown.contains(
            "lively: tern is over though its queue names no limit it is past, since it \
             is kept lively, at processor pressure 30 at most, and is at 45 over ten \
             seconds"
        ),
        "the line under the table says why:\n{shown}"
    );
    assert!(
        !shown.contains("lively: kestrel") && !shown.contains("lively: skiff"),
        "one past its queue's limit needs no word on its ceiling:\n{shown}"
    );
    // One not ready stands by the column's longest word: were the column
    // as wide as the words it holds, the loads after it would move.
    let mut resting = machine("osprey", 0.3, 2, 0.5);
    resting.ready = false;
    machines.push(resting);
    let unready = said(
        &reading(machines, None, vec![]),
        "work",
        crate::swarm::WHOLE,
        false,
    );
    let load = |table: &str, name: &str| row(table, name).find('%');
    assert!(
        ["kestrel", "skiff", "tern", "osprey"]
            .into_iter()
            .all(|name| load(&unready, name) == load(&unready, "kestrel")),
        "every load sits in one column, beside a machine not ready too:\n{unready}"
    );
    assert_eq!(
        load(&shown, "kestrel"),
        load(&unready, "kestrel"),
        "the column is as wide as its longest word, though none stands so:\n{shown}\n{unready}"
    );
}

/// A reading of one machine whose machines that cost money and take
/// work are weighed as `pack` says, each sentence drawn on one line.
fn packing(pack: Pack) -> String {
    let mut read = reading(vec![machine("kestrel", 0.3, 2, 0.25)], Some(0.03), vec![]);
    read.pack = Some(Box::new(pack));
    said(&read, "work", crate::swarm::WHOLE, false)
}

/// Three machines weighed whose work fits on one fewer, tern the one
/// to go first.
fn three_packing() -> Pack {
    use super::super::{Emptiest, Pack, Verdict};
    Pack {
        machines: 3,
        weighed: ["kestrel", "osprey", "tern"].map(str::to_owned).to_vec(),
        roomy: 2,
        overhead_cores: Some(96),
        cores: Some(288),
        cores_taken: Some(41.4),
        emptiest: Some(Emptiest {
            machine: "tern".to_owned(),
            sessions: 2,
            cores: 96,
            cores_taken: 4.0,
            in_hand: Some(0),
        }),
        verdict: Some(Verdict::OneFewer),
        ..Pack::default()
    }
}

/// Those three as a watch holding `verdict` of them reads them, their
/// verdict said in `readings` of its last ones, `taken` as it says.
fn watched(verdict: Option<Verdict>, readings: usize, taken: Option<usize>) -> String {
    let mut followed = three_packing();
    followed.held = Some(VerdictHeld {
        verdict,
        machine: None,
        readings,
        taken,
    });
    packing(followed)
}

/// Those three, as a sentence names them.
const THOSE: &str = "the 3 machines that cost money and take work";

// Joel, 5 December 2026: "We need to get way better at bin-packing
// these machines ... keeping only minimal overhead." Each reading
// weighs whether the machines that cost money would carry their work
// on one fewer or want one more, and only its JSON line said so. The
// reading a person looks at says it under the table, with the figures
// it stands on, so he sees how tightly his rooms are packed without
// reading a line of JSON.
#[test]
fn the_machines_that_cost_money_say_whether_they_pack() {
    use super::super::{Pack, Verdict};
    let three = three_packing();
    let shown = packing(three.clone());
    let fewer = format!(
        "pack: this minute {THOSE} fit on one fewer, tern going first with its 2 sessions; \
         41 of their 288 cores are taken, with 96 kept free"
    );
    assert!(
        shown.trim_end().ends_with(&fewer),
        "said last, of this minute alone where no watch looked:\n{shown}"
    );
    let mut flagged = reading(
        vec![machine("kestrel", 0.3, 2, 0.25)],
        Some(0.25),
        vec![Flag::Imbalanced],
    );
    flagged.held = Some(vec![Flag::Imbalanced]);
    flagged.pack = Some(Box::new(three.clone()));
    let shown = said(&flagged, "work", crate::swarm::WHOLE, false);
    let (flags, pack) = (shown.find("\nheld: "), shown.find("\npack: "));
    assert!(
        flags.is_some() && flags < pack && shown.trim_end().ends_with(&fewer),
        "after the flags and those held too:\n{shown}"
    );
    // One session is one, and a name that couldn't be a machine's is
    // said in quotes, with nothing a terminal would act on.
    let mut one_held = three.clone();
    let tern = one_held.emptiest.as_mut().expect("an emptiest");
    (tern.machine, tern.sessions, tern.cores_taken) = ("te\x1b[31mrn".to_owned(), 1, 4.2);
    let shown = packing(one_held);
    assert!(
        shown.contains(r#", "te\u{1b}[31mrn" going first with its 1 session;"#)
            && !shown.contains('\x1b'),
        "{shown}"
    );
    // One more is wanted where more is taken than may be filled, which
    // is said first, or where none of them has room.
    let mut tight = three.clone();
    tight.verdict = Some(Verdict::OneMore);
    tight.cores_taken = Some(250.0);
    let shown = packing(tight.clone());
    let wanted = format!(
        "pack: this minute {THOSE} want one more, since 250 of their 288 cores are taken, \
         more than 96, half of those left with 96 set aside"
    );
    assert!(shown.trim_end().ends_with(&wanted), "{shown}");
    tight.cores_taken = Some(41.4);
    tight.roomy = 0;
    let shown = packing(tight);
    let roomless = format!(
        "pack: this minute {THOSE} want one more, since none of them has room; \
         41 of their 288 cores are taken, with 96 kept free"
    );
    assert!(shown.trim_end().ends_with(&roomless), "{shown}");
    let mut steady = three;
    steady.verdict = Some(Verdict::AsIs);
    steady.cores_taken = Some(150.0);
    let shown = packing(steady);
    let stays = format!(
        "pack: this minute {THOSE} stay as they are; \
         150 of their 288 cores are taken, with 96 kept free"
    );
    assert!(shown.trim_end().ends_with(&stays), "{shown}");
    // One machine alone is said as one.
    let alone = Pack {
        machines: 1,
        weighed: vec!["kestrel".to_owned()],
        roomy: 1,
        overhead_cores: Some(96),
        cores: Some(96),
        cores_taken: Some(6.0),
        verdict: Some(Verdict::OneMore),
        ..Pack::default()
    };
    let shown = packing(alone);
    assert!(
        shown.trim_end().ends_with(
            "pack: this minute the 1 machine that costs money and takes work wants one more, \
             since 6 of its 96 cores are taken, more than 0, half of those left with 96 set aside"
        ),
        "{shown}"
    );
}

// The same reading: a verdict is of its minute alone, so what a
// follower's watch holds of it is said after it: held, not held, or
// not yet, a watch new to its run naming no machine.
#[test]
fn what_a_watch_holds_of_the_pack_is_said_after_its_verdict() {
    use super::super::Verdict;
    for (shown, after) in [
        (
            watched(Some(Verdict::OneFewer), 9, None),
            "with 96 kept free; held: the watch counts 9 of its last readings saying the same",
        ),
        (
            watched(None, 8, Some(9)),
            "with 96 kept free; not held yet: the watch counts 8 of its last readings \
             saying the same, and has taken 9 of the 10 it holds one fewer on \
             since its count began",
        ),
        (
            watched(None, 0, None),
            "with 96 kept free; not held: the watch couldn't tell when this was read, \
             so it counts none and its count begins again",
        ),
        // No watch says so, and one that did would hold its verdict.
        (
            watched(Some(Verdict::OneFewer), 0, None),
            "with 96 kept free; held: the watch counts 0 of its last readings saying the same",
        ),
    ] {
        assert!(
            shown.contains("pack: this minute") && shown.trim_end().ends_with(after),
            "{after}:\n{shown}"
        );
    }
}

// The same reading: never a guess. While a machine weighed doesn't
// say its figures there is no verdict, and each is named with what it
// lacks; and a reading that weighs none says nothing of it.
#[test]
fn machines_that_dont_say_their_figures_are_named_for_no_verdict() {
    use super::super::{Lacks, Pack, Unsaid};
    let unsaid = Pack {
        machines: 3,
        weighed: ["kestrel", "osprey", "tern"].map(str::to_owned).to_vec(),
        roomy: 2,
        overhead_cores: Some(96),
        unsaid: vec![
            Unsaid {
                machine: "kestrel".to_owned(),
                lacks: vec![Lacks::FreshFacts, Lacks::Room],
            },
            Unsaid {
                machine: "tern".to_owned(),
                lacks: vec![
                    Lacks::BusyShare,
                    Lacks::Cores,
                    Lacks::RunsInHand,
                    Lacks::Memory,
                ],
            },
        ],
        ..Pack::default()
    };
    let shown = packing(unsaid);
    let lacking = format!(
        "pack: no verdict this minute on {THOSE}, since kestrel doesn't say fresh facts, \
         a room; tern doesn't say how busy its cores are, its cores, \
         what its runs in hand take, its memory{RUNS_SAID}"
    );
    assert!(shown.trim_end().ends_with(&lacking), "{shown}");
    // A name that couldn't be a machine's is quoted here too.
    let marked = Pack {
        machines: 1,
        unsaid: vec![Unsaid {
            machine: "te\x1b[31mrn".to_owned(),
            lacks: vec![Lacks::Cores],
        }],
        ..Pack::default()
    };
    let shown = packing(marked);
    assert!(
        shown.contains(r#"since "te\u{1b}[31mrn" doesn't say its cores"#)
            && !shown.contains('\x1b'),
        "{shown}"
    );
    let none = said(
        &reading(vec![machine("kestrel", 0.3, 2, 0.25)], Some(0.03), vec![]),
        "work",
        crate::swarm::WHOLE,
        false,
    );
    let empty = packing(Pack::default());
    assert!(
        !none.contains("pack:") && !empty.contains("pack:"),
        "{none}\n{empty}"
    );
}

// 7 December 2026: one fewer may be said of those that say their
// figures while others are silent. The sentence says how many it is
// of and still names each silent one with what it lacks, so nobody
// reads a part's verdict as the whole's.
#[test]
fn one_fewer_said_of_a_part_says_how_many_it_is_of_and_who_is_silent() {
    use super::super::Unsaid;
    let mut part = three_packing();
    part.cores = Some(192);
    part.unsaid = vec![Unsaid {
        machine: "kestrel".to_owned(),
        lacks: vec![Lacks::RunsInHand],
    }];
    let shown = packing(part.clone());
    let said = format!(
        "pack: this minute the 2 that say their figures, of {THOSE}, fit on one fewer, \
         tern going first with its 2 sessions; 41 of their 192 cores are taken, with 96 \
         kept free; kestrel doesn't say what its runs in hand take{RUNS_SAID}"
    );
    assert!(shown.trim_end().ends_with(&said), "{shown}");
    // What a watch holds of it stays beside the figures.
    part.held = Some(VerdictHeld {
        verdict: Some(Verdict::OneFewer),
        machine: None,
        readings: 9,
        taken: None,
    });
    let shown = packing(part);
    assert!(
        shown.contains(
            "kept free; held: the watch counts 9 of its last readings saying the same; \
             kestrel doesn't say"
        ),
        "{shown}"
    );
}

// Our council 000155, 7 December 2026: with a machine silent, a
// minute that fit on one fewer and the next that didn't both gave
// the silent machine as the whole reason. Where those that say are
// short of the overhead among themselves, the sentence says so.
#[test]
fn no_verdict_of_a_part_short_of_the_overhead_says_it_is_short() {
    let plain = unsaid_of(3, &[("kestrel", &[Lacks::RunsInHand])]);
    let shown = packing(plain.clone());
    assert!(!shown.contains("among themselves"), "{shown}");
    let mut line = serde_json::to_value(&plain).expect("a pack");
    line["short"] = true.into();
    let short: Pack = serde_json::from_value(line).expect("a pack");
    let shown = packing(short);
    let said = format!(
        "pack: no verdict this minute on {THOSE}, since kestrel doesn't say what its runs \
         in hand take{RUNS_SAID}; those that say hold more than they may fill among themselves"
    );
    assert!(shown.trim_end().ends_with(&said), "{shown}");
}

/// What ends a sentence where a machine doesn't say what its runs in
/// hand take: each way they stay unsaid, as README says them. A
/// council (2026-12-07) found the words before sent a reader to
/// `--queue-record` alone, which names one of the three records a
/// node reads them from and mends none of the passing causes.
const RUNS_SAID: &str = "; runs in hand stay unsaid for good where a machine's node reads no \
                         queue's record or is too old to pass them on, or its harness is too \
                         old to say them, and otherwise until its room is heard again, the \
                         record its node reads is kept again, or no run in hand is left whose \
                         cores nothing says or covers";

/// A pack of `machines` weighed with no verdict, each of `unsaid`
/// lacking what it is beside.
fn unsaid_of(machines: usize, unsaid: &[(&str, &[Lacks])]) -> Pack {
    use super::super::Unsaid;
    Pack {
        machines,
        unsaid: unsaid
            .iter()
            .map(|(machine, lacks)| Unsaid {
                machine: (*machine).to_owned(),
                lacks: lacks.to_vec(),
            })
            .collect(),
        ..Pack::default()
    }
}

// Council 000126: with every machine that costs money refusing, the
// pack's sentence was left out, as where none costs money, so nothing
// said why no verdict came.
#[test]
fn a_pack_that_weighs_none_says_who_refuses() {
    let none = |names: &[&str]| {
        packing(Pack {
            refusing: names.iter().map(|name| (*name).to_owned()).collect(),
            ..Pack::default()
        })
    };
    let one = none(&["wren"]);
    assert!(
        one.trim_end().ends_with(
            "pack: no machine that costs money takes work: wren refuses work and isn't weighed"
        ),
        "{one}"
    );
    let three = none(&["osprey", "tern", "wren"]);
    assert!(
        three.trim_end().ends_with(
            "pack: no machine that costs money takes work: 3 refuse work and aren't weighed \
             (osprey, tern and wren)"
        ),
        "{three}"
    );
    // One that weighs none and names none says nothing, as before.
    assert!(!packing(Pack::default()).contains("pack:"));
}

// WCJQSG's look at home (2026-12-07): with no verdict the pack's line
// named every machine and what it lacked, one after the other, so 34
// that lacked the same thing were one line of 2,634 characters with no
// count. Those that lack the same are counted, three of them named,
// and each way runs in hand stay unsaid is said once.
#[test]
fn many_that_lack_the_same_are_counted_with_three_named() {
    use super::super::Lacks;
    let runs: &[Lacks] = &[Lacks::RunsInHand];
    let five = unsaid_of(
        6,
        &["kestrel", "osprey", "skiff", "tern", "wren"].map(|name| (name, runs)),
    );
    let shown = packing(five);
    let counted = format!(
        "pack: no verdict this minute on the 6 machines that cost money and take work, since 5 \
         don't say what their runs in hand take (kestrel, osprey, skiff and 2 more){RUNS_SAID}\n"
    );
    assert!(shown.ends_with(&counted), "{shown}");
    // Three are all named, and two are joined as two.
    let three = packing(unsaid_of(
        3,
        &["kestrel", "osprey", "skiff"].map(|name| (name, runs)),
    ));
    let named = format!(
        "since 3 don't say what their runs in hand take (kestrel, osprey and skiff){RUNS_SAID}\n"
    );
    assert!(three.ends_with(&named), "{three}");
    let two = packing(unsaid_of(
        3,
        &["kestrel", "osprey"].map(|name| (name, runs)),
    ));
    let both =
        format!("since 2 don't say what their runs in hand take (kestrel and osprey){RUNS_SAID}\n");
    assert!(two.ends_with(&both), "{two}");
    // One alone is named as it was, and what makes it say so follows.
    let one = packing(unsaid_of(3, &[("kestrel", runs)]));
    let alone = format!("since kestrel doesn't say what its runs in hand take{RUNS_SAID}\n");
    assert!(one.ends_with(&alone), "{one}");
}

// The same line: machines are counted together only where they lack
// the very same things, the most of them first and those as many in
// the order they were weighed; each thing lacked is said of them all,
// and each way runs in hand stay unsaid only where one lacks them.
#[test]
fn machines_are_counted_by_what_they_lack_the_most_first() {
    use super::super::Lacks;
    let facts: &[Lacks] = &[Lacks::FreshFacts, Lacks::Room];
    let all: &[Lacks] = &[Lacks::BusyShare, Lacks::Cores, Lacks::Memory];
    let cores: &[Lacks] = &[Lacks::Cores];
    let shown = packing(unsaid_of(
        7,
        &[
            ("kestrel", facts),
            ("osprey", all),
            ("skiff", all),
            ("tern", cores),
            ("wren", all),
            ("harbour", facts),
        ],
    ));
    let grouped = "since 3 don't say how busy their cores are, their cores, their memory \
                   (osprey, skiff and wren); 2 don't say fresh facts, a room (kestrel and \
                   harbour); tern doesn't say its cores\n";
    assert!(shown.ends_with(grouped), "{shown}");
    // A name that couldn't be a machine's is quoted among the named.
    let odd = packing(unsaid_of(2, &[("te\x1b[31mrn", facts), ("wren", facts)]));
    assert!(
        odd.ends_with("since 2 don't say fresh facts, a room (\"te\\u{1b}[31mrn\" and wren)\n")
            && !odd.contains('\x1b'),
        "{odd}"
    );
}

// Groups as many keep the order the first of each was weighed in,
// whatever their names.
#[test]
fn groups_as_many_keep_the_order_they_were_weighed_in() {
    use super::super::Lacks;
    let facts: &[Lacks] = &[Lacks::FreshFacts, Lacks::Room];
    let cores: &[Lacks] = &[Lacks::Cores];
    let shown = packing(unsaid_of(
        5,
        &[
            ("wren", facts),
            ("kestrel", cores),
            ("osprey", facts),
            ("skiff", cores),
        ],
    ));
    let tied = "since 2 don't say fresh facts, a room (wren and osprey); 2 don't say their cores \
                (kestrel and skiff)\n";
    assert!(shown.ends_with(tied), "{shown}");
}

// A row whose way in said no more than that it is stopped stands
// `stopped` too, and a row that takes work stands by its load,
// whatever it says of being stopped.
#[test]
fn a_stopped_row_with_no_words_stands_stopped_and_one_that_takes_work_never() {
    let with = |name: &str, ready: bool, words: &str| {
        let mut said = serde_json::to_value(machine(name, 0.3, 0, 0.0)).expect("a load");
        said["ready"] = ready.into();
        said["stopped"] = words.into();
        serde_json::from_value::<Load>(said).expect("a load")
    };
    let shown = whole(
        vec![with("osprey", false, ""), with("tern", true, "TERMINATED")],
        vec![],
    );
    assert!(
        row(&shown, "osprey").starts_with("  osprey  stopped  "),
        "{shown}"
    );
    assert!(!row(&shown, "tern").contains("stopped"), "{shown}");
}

// Machines that cost money and refuse work aren't weighed, and the
// pack's sentence ends by saying so: one by name, more counted with
// three named, after a verdict and after none.
#[test]
fn machines_that_refuse_are_said_as_not_weighed() {
    let refusing = |pack: Pack, names: &[&str]| {
        let mut said = serde_json::to_value(pack).expect("a pack");
        said["refusing"] = names.into();
        let pack: Pack = serde_json::from_value(said).expect("a pack");
        packing(pack)
    };
    let plain = packing(three_packing());
    let one = refusing(three_packing(), &["wren"]);
    assert_eq!(
        one.trim_end(),
        format!("{}; wren refuses work and isn't weighed", plain.trim_end())
    );
    let four = refusing(three_packing(), &["harbour", "osprey", "skiff", "wren"]);
    assert_eq!(
        four.trim_end(),
        format!(
            "{}; 4 refuse work and aren't weighed (harbour, osprey, skiff and 1 more)",
            plain.trim_end()
        )
    );
    // With no verdict it follows what the machines weighed lack.
    let runs: &[Lacks] = &[Lacks::RunsInHand];
    let unsaid = refusing(unsaid_of(3, &[("kestrel", runs)]), &["tern", "wren"]);
    let after = format!(
        "since kestrel doesn't say what its runs in hand take{RUNS_SAID}; 2 refuse work and \
         aren't weighed (tern and wren)\n"
    );
    assert!(unsaid.ends_with(&after), "{unsaid}");
    // A name that couldn't be a machine's is quoted.
    let odd = refusing(three_packing(), &["wr\x1b[31men"]);
    assert!(
        odd.trim_end()
            .ends_with("; \"wr\\u{1b}[31men\" refuses work and isn't weighed")
            && !odd.contains('\x1b'),
        "{odd}"
    );
}

// WCJQSG's look at home (2026-12-07): three machines someone had
// stopped stood "not ready" with facts days old, as one out of reach
// does. A row kept of a stopped machine says so and it stands
// `stopped`; one out of reach, or kept before a row said it, stands
// as it did.
#[test]
fn a_machine_someone_stopped_stands_stopped_in_its_row() {
    let mut away = machine("osprey", 0.6, 0, 0.0);
    away.ready = false;
    let mut stopped = serde_json::to_value(&away).expect("a load");
    stopped["machine"] = "tern".into();
    stopped["stopped"] = "TERMINATED".into();
    let stopped: Load = serde_json::from_value(stopped).expect("a load");
    let shown = whole(
        vec![machine("kestrel", 0.3, 2, 0.25), away, stopped],
        vec![],
    );
    assert!(
        shown.starts_with("work · 3 machines, 1 ready"),
        "neither is counted ready: {shown}"
    );
    assert!(
        row(&shown, "tern").starts_with("  tern     stopped  "),
        "{shown}"
    );
    assert!(
        row(&shown, "osprey").starts_with("  osprey   not ready"),
        "{shown}"
    );
}

// The same reading: a verdict not held says why, in what its watch
// counts: the readings among its last that said the same verdict of
// the same machines with the same one to go. Until 7 December 2026
// one said too seldom read "8 of the last 10 hold it", which a watch
// new to its run doesn't hold one fewer on; one spared read "one of
// them having wanted one more", as if one of those that said so; and
// each named ten readings a watch may not have taken. A watch never
// counts all ten where another of them spared it, so none is drawn.
#[test]
fn a_verdict_not_held_says_why_it_isnt() {
    for counted in [8, 9] {
        let shown = watched(None, counted, None);
        let spared = format!(
            "with 96 kept free; not held, though the watch counts {counted} of its last \
             readings saying the same: another of them wanted one more or kept the machine to go"
        );
        assert!(shown.trim_end().ends_with(&spared), "{spared}:\n{shown}");
    }
    for counted in [1, 7] {
        let shown = watched(None, counted, None);
        let seldom = format!(
            "with 96 kept free; not held: the watch counts {counted} of its last readings \
             saying the same, and holds nothing on fewer than 8"
        );
        assert!(shown.trim_end().ends_with(&seldom), "{seldom}:\n{shown}");
    }
}

// The same reading: one more wanted for too few cores free says the
// memory in use as the other verdicts do, which until 7 December 2026
// it left out; a figure the pack doesn't hold is said under no
// verdict; and a name holding the sentence's own marks is quoted, so
// it never reads as the sentence's words.
#[test]
fn one_more_short_of_cores_says_the_memory_and_no_figure_is_guessed() {
    use super::super::Verdict;
    let mut short = three_packing();
    short.verdict = Some(Verdict::OneMore);
    short.cores_taken = Some(250.4);
    short.memory = Some(300 << 30);
    short.memory_used = Some(183 << 30);
    let shown = packing(short);
    let said = format!(
        "pack: this minute {THOSE} want one more, since 251 of their 288 cores are taken, \
         more than 96, half of those left with 96 set aside; 61% of their memory is in use"
    );
    assert!(shown.trim_end().ends_with(&said), "{shown}");
    for (verdict, bare) in [
        (
            Verdict::OneMore,
            format!("pack: this minute {THOSE} want one more"),
        ),
        (
            Verdict::OneFewer,
            format!(
                "pack: this minute {THOSE} fit on one fewer, tern going first with its 2 sessions"
            ),
        ),
    ] {
        for lacking in ["cores", "cores taken", "overhead"] {
            let mut pack = three_packing();
            pack.verdict = Some(verdict);
            pack.cores_taken = Some(250.4);
            match lacking {
                "cores" => pack.cores = None,
                "cores taken" => pack.cores_taken = None,
                _ => pack.overhead_cores = None,
            }
            let shown = packing(pack);
            assert!(
                shown.trim_end().ends_with(&bare),
                "without its {lacking} no figure is said:\n{shown}"
            );
        }
    }
    let mut odd = three_packing();
    if let Some(one) = odd.emptiest.as_mut() {
        "tern; held".clone_into(&mut one.machine);
    }
    let shown = packing(odd);
    assert!(
        shown.contains("fit on one fewer, \"tern; held\" going first with its 2 sessions; 41 of"),
        "{shown}"
    );
}

/// The pack's sentence of three machines fitting on one fewer, the
/// one to go named `machine`, from its verdict to that name's end.
fn going_first(machine: &str) -> String {
    let mut odd = three_packing();
    if let Some(one) = odd.emptiest.as_mut() {
        machine.clone_into(&mut one.machine);
    }
    let shown = packing(odd);
    let from = shown.find("fit on one fewer, ").expect("its verdict");
    let to = shown.find(" going first with its ").expect("the one to go");
    shown[from + "fit on one fewer, ".len()..to].to_owned()
}

// The same reading: a quoted name stays inside its quotes. Until 7
// December 2026 no case named a machine holding a quote or a
// backslash, so the escaping that keeps one from closing its own
// quotes could go with every test green; one of only dots or dashes
// was said bare, as the sentence's own marks; and a long one ran on
// with no end.
#[test]
fn a_quoted_name_stays_inside_its_quotes_and_ends() {
    for (machine, said) in [
        ("tern", "tern"),
        ("te\"rn\\", r#""te\"rn\\""#),
        ("...", r#""...""#),
        ("-", r#""-""#),
        ("", r#""""#),
    ] {
        assert_eq!(going_first(machine), said, "{machine:?}");
    }
    let long = "a".repeat(64);
    assert_eq!(going_first(&long), long, "the longest a machine's may be");
    assert_eq!(
        going_first(&format!("{long}b; held")),
        format!("\"{long}\" (cut short)"),
        "one longer is cut to as many"
    );
}

// The same reading: a quoted name was cleaned before it was quoted,
// so its quotes said it was odd and hid how: one with a space before
// it, or a bell after, read as the machine's own name in quotes. A
// quote that only looks like the sentence's was drawn as itself, so
// a name could look as if it closed its quotes. And the cut counted
// characters before their escapes, so a name "cut to 64" could be
// drawn several times as long, and one cut at a backslash is safe
// only while the cut is made before the escaping. So a quoted name
// is drawn as it was said, in plain ASCII, every other character as
// its escape, and cut by what is drawn, never through an escape.
#[test]
fn a_quoted_name_is_drawn_plain_as_it_was_said_and_cut_as_drawn() {
    for (machine, said) in [
        ("tern\u{7}", r#""tern\u{7}""#),
        (" tern", r#"" tern""#),
        ("tern ", r#""tern ""#),
        ("te\nrn", r#""te\nrn""#),
        ("te\x1b[31mrn", r#""te\u{1b}[31mrn""#),
        ("t\u{e9}rn", r#""t\u{e9}rn""#),
        ("te\u{201d}rn", r#""te\u{201d}rn""#),
        ("te\u{202e}rn", r#""te\u{202e}rn""#),
        ("te\u{ffff}rn", r#""te\u{ffff}rn""#),
    ] {
        let drawn = going_first(machine);
        assert_eq!(drawn, said, "{machine:?}");
        assert!(drawn.is_ascii(), "{machine:?} is drawn plain");
    }
    let most = "a".repeat(63);
    for (last, which) in [
        ('"', "a quote"),
        ('\\', "a backslash"),
        ('\u{e9}', "a letter"),
    ] {
        assert_eq!(
            going_first(&format!("{most}{last}b")),
            format!("\"{most}\" (cut short)"),
            "{which} whose escape would pass the cut is left out whole"
        );
    }
    assert_eq!(
        going_first(&"\u{e9}".repeat(70)),
        format!("\"{}\" (cut short)", r"\u{e9}".repeat(10)),
        "as many escapes as fit whole"
    );
    assert_eq!(
        going_first(&format!("{}\"", "a".repeat(62))),
        format!("\"{}\\\"\"", "a".repeat(62)),
        "an escape that ends at the cut is drawn whole and nothing is cut"
    );
}

// The same reading: what turns a name bare or quoted was held only at
// its two ends, a plain word and marks alone. Digits alone are a
// machine's name, an underscore alone is marks, a word may mix its
// letters with a dash, a dot and a digit, a quote that closes nothing
// is said as itself, and a quoted name of exactly as many characters
// as are drawn isn't cut.
#[test]
fn a_names_wording_is_held_at_each_edge() {
    for (machine, said) in [
        ("42", "42"),
        ("_", r#""_""#),
        ("te-rn.2", "te-rn.2"),
        ("-9", "-9"),
        ("te'rn", r#""te'rn""#),
    ] {
        assert_eq!(going_first(machine), said, "{machine:?}");
    }
    let whole = format!("{};", "a".repeat(63));
    assert_eq!(
        going_first(&whole),
        format!("\"{whole}\""),
        "one of exactly as many is said whole"
    );
}

// The same reading: one more for no room is drawn with the memory in
// use, as a reading makes it; the memory alone is no figure to say
// where the cores aren't held; and a part of a core taken is said to
// the nearest whole.
#[test]
fn the_memory_follows_the_cores_or_isnt_said() {
    use super::super::Verdict;
    let mut roomless = three_packing();
    roomless.verdict = Some(Verdict::OneMore);
    roomless.roomy = 0;
    roomless.cores_taken = Some(41.6);
    roomless.memory = Some(300 << 30);
    roomless.memory_used = Some(183 << 30);
    let shown = packing(roomless.clone());
    let said = format!(
        "pack: this minute {THOSE} want one more, since none of them has room; \
         42 of their 288 cores are taken, with 96 kept free, and 61% of their memory is in use"
    );
    assert!(shown.trim_end().ends_with(&said), "{shown}");
    roomless.cores = None;
    let shown = packing(roomless);
    let bare = format!("pack: this minute {THOSE} want one more, since none of them has room");
    assert!(
        shown.trim_end().ends_with(&bare),
        "no memory is said where the cores aren't:\n{shown}"
    );
}

// The same reading: only what the pack holds is said. Until 7 December
// 2026 one more wanted for neither reason read as none having room,
// a free core short of the overhead by a part read as "96 of its 96
// cores are free, fewer than the 96 kept free", a verdict with no
// figures read as none of none taken, and what kept an idle realm as
// it is, its memory or each machine's own word, wasn't said at all.
#[test]
fn the_pack_says_only_the_reasons_and_figures_it_holds() {
    use super::super::Verdict;
    let mut more = three_packing();
    more.verdict = Some(Verdict::OneMore);
    let shown = packing(more.clone());
    let plain = format!(
        "pack: this minute {THOSE} want one more; \
         41 of their 288 cores are taken, with 96 kept free"
    );
    assert!(
        shown.trim_end().ends_with(&plain),
        "no reason is made up:\n{shown}"
    );
    more.cores_taken = Some(96.5);
    let shown = packing(more);
    let short = format!(
        "pack: this minute {THOSE} want one more, since 97 of their 288 cores are taken, \
         more than 96, half of those left with 96 set aside"
    );
    assert!(
        shown.trim_end().ends_with(&short),
        "a part of a core taken is a core taken:\n{shown}"
    );
    let mut steady = three_packing();
    steady.verdict = Some(Verdict::AsIs);
    steady.memory = Some(300 << 30);
    steady.memory_used = Some(183 << 30);
    let shown = packing(steady.clone());
    let full = format!(
        "pack: this minute {THOSE} stay as they are; \
         41 of their 288 cores are taken, with 96 kept free, and 61% of their memory is in use"
    );
    assert!(
        shown.trim_end().ends_with(&full),
        "the memory a verdict stands on is said:\n{shown}"
    );
    steady.memory = Some(0);
    let shown = packing(steady.clone());
    assert!(
        shown
            .trim_end()
            .ends_with("stay as they are; 41 of their 288 cores are taken, with 96 kept free"),
        "a share of no memory isn't said:\n{shown}"
    );
    steady.memory = None;
    steady.emptiest = None;
    steady.kept = steady.weighed.clone();
    let shown = packing(steady.clone());
    let kept = format!(
        "pack: this minute {THOSE} stay as they are, each of them kept by its own word; \
         41 of their 288 cores are taken, with 96 kept free"
    );
    assert!(shown.trim_end().ends_with(&kept), "{shown}");
    steady.cores = None;
    let shown = packing(steady);
    let bare =
        format!("pack: this minute {THOSE} stay as they are, each of them kept by its own word");
    assert!(
        shown.trim_end().ends_with(&bare),
        "figures it doesn't hold aren't said as none:\n{shown}"
    );
}

// The same reading: one machine alone is said as one whatever its
// verdict, and two as many. As many cores taken as may be filled
// aren't more, so no reason is given, never that it has no room,
// and more taken than there are is said as the pack holds it.
#[test]
fn one_machine_alone_and_two_are_said_as_they_are() {
    use super::super::{Pack, Verdict};
    let mut alone = Pack {
        machines: 1,
        weighed: vec!["kestrel".to_owned()],
        roomy: 1,
        overhead_cores: Some(96),
        cores: Some(192),
        cores_taken: Some(6.0),
        verdict: Some(Verdict::AsIs),
        ..Pack::default()
    };
    let shown = packing(alone.clone());
    assert!(
        shown.trim_end().ends_with(
            "pack: this minute the 1 machine that costs money and takes work stays as it is; \
             6 of its 192 cores are taken, with 96 kept free"
        ),
        "{shown}"
    );
    // One alone its own word keeps is no "each of them".
    let mut kept = alone.clone();
    kept.kept = kept.weighed.clone();
    let shown = packing(kept);
    assert!(
        shown
            .trim_end()
            .ends_with("stays as it is; 6 of its 192 cores are taken, with 96 kept free"),
        "{shown}"
    );
    // As many taken as may be filled aren't more, whatever is taken.
    alone.verdict = Some(Verdict::OneMore);
    alone.cores_taken = Some(48.0);
    let shown = packing(alone.clone());
    assert!(
        shown
            .trim_end()
            .ends_with("wants one more; 48 of its 192 cores are taken, with 96 kept free"),
        "{shown}"
    );
    alone.cores_taken = Some(200.0);
    let shown = packing(alone.clone());
    assert!(
        shown.trim_end().ends_with(
            "200 of its 192 cores are taken, more than 48, half of those left with 96 set aside"
        ),
        "{shown}"
    );
    // Two are said as many.
    let mut a_pair = alone.clone();
    a_pair.machines = 2;
    a_pair.verdict = Some(Verdict::AsIs);
    a_pair.cores_taken = Some(6.0);
    let shown = packing(a_pair);
    assert!(
        shown.trim_end().ends_with(
            "pack: this minute the 2 machines that cost money and take work stay as they are; \
             6 of their 192 cores are taken, with 96 kept free"
        ),
        "{shown}"
    );
    alone.cores_taken = Some(6.0);
    alone.roomy = 0;
    let shown = packing(alone);
    assert!(
        shown.trim_end().ends_with(
            "pack: this minute the 1 machine that costs money and takes work wants one more, \
             since it has no room; 6 of its 192 cores are taken, with 96 kept free"
        ),
        "{shown}"
    );
}

// Only a machine that takes work and has room is passed over: one
// that is full, or takes none, is no place whatever else it says.
#[test]
fn a_move_names_no_machine_as_passed_over_that_has_no_room_or_takes_no_work() {
    use serde_json::json;
    let mut unready = cool("kestrel", 0.2);
    unready.ready = false;
    unready.age = None;
    let mut full = refusing_by(&machine("wren", 0.5, 3, 0.2), "stepping", "not yet keyed");
    full.age = None;
    let machines = vec![
        moving(&machine("osprey", 0.9, 28, 1.75), &json!({"session": "C"})),
        unready,
        full,
    ];
    let shown = said(
        &reading(machines, None, vec![]),
        "work",
        crate::swarm::WHOLE,
        false,
    );
    assert!(
        shown.contains("would move: C, idle on osprey, but no machine has room to take it\n"),
        "{shown}"
    );
}

// Our council on the turns by name (8 December 2026): the sentence
// said no machine had room where one had room and was passed over,
// for refusing work or for facts too old to place by.
#[test]
fn a_move_with_nowhere_to_go_names_each_machine_with_room_passed_over_and_why() {
    use super::super::STALE_SECONDS;
    use serde_json::json;
    let shown = |would: &serde_json::Value, others: Vec<Load>| {
        let mut machines = vec![moving(&machine("osprey", 0.9, 28, 1.75), would)];
        machines.extend(others);
        said(
            &reading(machines, None, vec![]),
            "work",
            crate::swarm::WHOLE,
            false,
        )
    };
    let aged = |name: &str, age: Option<i64>| {
        let mut one = cool(name, 0.2);
        one.age = age;
        one
    };
    let refuser = |name: &str| refusing_by(&cool(name, 0.1), "stepping", "not yet keyed");
    let full = || machine("wren", 0.5, 3, 0.2);
    let moved = json!({"session": "C"});
    let passed = vec![
        aged("kestrel", Some(STALE_SECONDS + 1)),
        aged("skiff", None),
        refuser("tern"),
        full(),
    ];
    let said_of = shown(&moved, passed);
    assert!(
        said_of.contains(
            "would move: C, idle on osprey, but it would go to no machine with room: kestrel \
             and skiff say no fresh facts; tern takes of sessions only those that tolerate \
             what it refuses by\n"
        ),
        "{said_of}"
    );
    let ahead = vec![aged("kestrel", Some(-STALE_SECONDS - 1))];
    let said_of = shown(&moved, ahead);
    assert!(
        said_of.contains("it would go to no machine with room: kestrel says no fresh facts\n"),
        "one dated ahead:\n{said_of}"
    );
    // With nothing to move the same is said, of a session and not of
    // work: a machine with no fresh facts still takes work.
    let said_of = shown(&json!({}), vec![aged("kestrel", None), full()]);
    assert!(
        said_of.contains(
            "would move: nothing off osprey: none of its sessions is idle and leads no \
             other, and a session would go to no machine with room: kestrel says no fresh \
             facts\n"
        ),
        "{said_of}"
    );
    // One that refuses and whose facts are old is said once, as
    // refusing, as its row stands; several are listed as machines are.
    let mut both = refuser("tern");
    both.age = None;
    let said_of = shown(&moved, vec![both]);
    assert!(
        said_of.contains(
            "no machine with room: tern takes of sessions only those that tolerate what it \
             refuses by\n"
        ),
        "{said_of}"
    );
    let several = ["kestrel", "skiff", "tern", "wren"].map(refuser).to_vec();
    let said_of = shown(&moved, several);
    assert!(
        said_of.contains(
            "no machine with room: kestrel, skiff, tern and 1 more take of sessions only \
             those that tolerate what they refuse by\n"
        ),
        "{said_of}"
    );
    // One runs still go to is said the same: the words are of
    // sessions, and none says it takes nothing but them.
    let said_of = shown(&moved, vec![lacking("tern")]);
    assert!(
        said_of.contains(
            "no machine with room: tern takes of sessions only those that tolerate what it \
             refuses by\n"
        ),
        "{said_of}"
    );
}

/// `load` as a line kept of it says it, over, with what it `would`
/// move.
fn moving(load: &Load, would: &serde_json::Value) -> Load {
    let mut said = serde_json::to_value(load).expect("a load");
    said["over"] = true.into();
    said["would_move"] = would.clone();
    serde_json::from_value(said).expect("a load")
}

// Joel, 8 December 2026: "do we not have cloud rebalancing working
// yet?" What a reading would move is said as a sentence a person
// reads, with that nothing carries it, since nothing does yet.
#[test]
fn a_machine_over_says_what_it_would_move_and_that_nothing_carries_it() {
    use serde_json::json;
    let shown = |would: &serde_json::Value| {
        let hot = moving(&machine("osprey", 0.9, 28, 1.75), would);
        // Kestrel has room only where it is named, as a reading says
        // it: one that names no machine holds none with room.
        let beside = if would.get("to").is_some() {
            cool("kestrel", 0.2)
        } else {
            machine("kestrel", 0.2, 1, 0.1)
        };
        let read = reading(vec![hot, beside], None, vec![]);
        said(&read, "work", crate::swarm::WHOLE, false)
    };
    for (would, sentence) in [
        (
            json!({"session": "C", "to": "kestrel"}),
            "would move: C, idle on osprey, to kestrel, which has room; said only, nothing \
             carries it\n",
        ),
        (
            json!({"session": "C"}),
            "would move: C, idle on osprey, but no machine has room to take it\n",
        ),
        (
            json!({"to": "kestrel"}),
            "would move: nothing off osprey, though kestrel has room: none of its sessions \
             is idle and leads no other\n",
        ),
        (
            json!({}),
            "would move: nothing off osprey: none of its sessions is idle and leads no \
             other, and no machine has room\n",
        ),
        (
            json!({"session": "C\u{1b}[31m", "to": "kestrel"}),
            "would move: \"C\\u{1b}[31m\", idle on osprey, to kestrel, which has room; said \
             only, nothing carries it\n",
        ),
    ] {
        let shown = shown(&would);
        assert!(shown.contains(sentence), "{would}:\n{shown}");
    }
    let mut older = machine("osprey", 0.9, 28, 1.75);
    older.over = true;
    let read = reading(vec![older, cool("kestrel", 0.2)], None, vec![]);
    let shown = said(&read, "work", crate::swarm::WHOLE, false);
    assert!(
        !shown.contains("would move"),
        "a row kept before it was said says nothing of it:\n{shown}"
    );
}

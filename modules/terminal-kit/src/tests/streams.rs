//! What a command's lines wear on the stream they're said on: a mark
//! on a terminal and wherever ink was asked for, and their words alone
//! into a pipe (docs/commands.md, Colour and Marks), and an answer, a
//! stream's line or a failure asked for as JSON written so nothing in
//! its words moves a terminal.

use super::*;

/// Words from outside: the one-character CSI, DEL, a direction override,
/// a language tag past the BMP and a next-line, then a quote and a
/// backslash, which JSON escapes itself, the backslash right before a
/// character the kit escapes, among letters that stay as they are.
const OUTSIDE: &str = "a\u{9b}31m\u{7f}b\u{202e}c\u{e0001} \"\\\u{85} \u{e9}\u{1f600}";
/// Those words as the kit writes them in JSON.
const WRITTEN: &str =
    "\"a\\u009b31m\\u007fb\\u202ec\\udb40\\udc01 \\\"\\\\\\u0085 \u{e9}\u{1f600}\"";

/// Whether any character of `OUTSIDE` the kit keeps from a terminal is
/// in `written` as it came.
fn came_through(written: &str) -> bool {
    written
        .chars()
        .any(|c| matches!(c, '\u{7f}'..='\u{9f}' | '\u{202e}' | '\u{e0001}'))
}

#[test]
fn a_note_into_a_pipe_is_its_words_from_the_first_column() {
    let note = |pen: &Pen| {
        told(
            pen,
            Room::Unbounded,
            "done",
            "success",
            "switched to 3f8d72a",
        )
    };
    assert_eq!(note(&Pen::plain().onto(false)), "switched to 3f8d72a");
    assert_eq!(
        note(&Pen::plain().onto(true)),
        "\u{2713} switched to 3f8d72a"
    );
}

#[test]
fn a_command_s_lines_wear_marks_on_a_terminal_and_where_ink_is_asked_for() {
    for (terminals, vars, lead) in [
        ([false; 3], &[][..], 0),
        ([false, false, true], &[][..], 2),
        ([false; 3], &[("FORCE_COLOR", "1")][..], 2),
        ([false, false, true], &[("NO_COLOR", "1")][..], 2),
    ] {
        let mut leads = None;
        let ending = run(
            &help(),
            "1.0",
            &Environment::of(terminals, vars),
            vec!["go".to_owned()],
            |context| {
                leads = Some((context.out.lead(), context.err.lead()));
                Ok(())
            },
        );
        assert_eq!(ending.exit, Exit::Done, "{}", ending.stderr);
        // Each stream is decided on its own: stdout is a pipe in each.
        let out = if vars.iter().any(|(name, _)| *name == "FORCE_COLOR") {
            2
        } else {
            0
        };
        assert_eq!(
            leads,
            Some((out, lead)),
            "with stderr a terminal {} and {vars:?}",
            terminals[2]
        );
    }
}

#[test]
fn a_failure_as_json_writes_what_the_kit_keeps_from_a_terminal_as_escapes() {
    // In each part a failure holds, and into a pipe as into a terminal:
    // what reads the pipe may show it on one.
    let failure = || {
        Failure::new(Exit::Failed, OUTSIDE)
            .because(OUTSIDE)
            .try_this(OUTSIDE)
            .caused_by(OUTSIDE)
    };
    for (terminals, form) in [
        ([false, false, true], "--json"),
        ([false; 3], "--json"),
        ([false, false, true], "--format jsonl"),
    ] {
        let ending = run(
            &help(),
            "1.0",
            &Environment::of(terminals, &[]),
            format!("{form} --verbose go")
                .split(' ')
                .map(str::to_owned)
                .collect(),
            |_| Err(failure()),
        );
        assert_eq!(
            ending.stderr.matches(WRITTEN).count(),
            4,
            "what, why, try or a cause came as it was under {form}: {:?}",
            ending.stderr
        );
        assert!(
            !came_through(&ending.stderr),
            "a kept character came through under {form}: {:?}",
            ending.stderr
        );
        assert_eq!(
            serde_json::from_str::<Value>(&ending.stderr).ok(),
            Some(failure().json(true)),
            "a program read other words than the failure held under {form}"
        );
    }
}

#[test]
fn an_answer_as_json_writes_what_the_kit_keeps_from_a_terminal_as_escapes() {
    // As a command lists a page's title or a device's name: a value, a
    // key and a list's item, laid out for a terminal, on one line for a
    // pipe, and as a stream's lines.
    let answer = json!({"schema": "thing/1", "title": OUTSIDE, OUTSIDE: [OUTSIDE]});
    for (terminals, form, lines, objects) in [
        ([false, true, false], "--json", 7, 1),
        ([false; 3], "--json", 1, 1),
        ([false, true, false], "--format jsonl", 2, 2),
    ] {
        let mut written = Vec::new();
        let ending = run(
            &help(),
            "1.0",
            &Environment::of(terminals, &[]),
            format!("{form} go").split(' ').map(str::to_owned).collect(),
            |context| {
                // Writing to a Vec can't fail.
                if *context.format() == Format::Jsonl {
                    let _ = context.line_to(&mut written, "row", &answer);
                }
                let _ = context.answer_to(&mut written, &answer);
                Ok(())
            },
        );
        assert_eq!(ending.exit, Exit::Done, "{}", ending.stderr);
        let written = String::from_utf8(written).unwrap_or_default();
        assert_eq!(
            written.lines().count(),
            lines,
            "the answer's lines under {form}: {written:?}"
        );
        assert_eq!(
            written.matches(WRITTEN).count(),
            3 * objects,
            "a value, a key or an item came as it was under {form}: {written:?}"
        );
        assert!(
            !came_through(&written),
            "a kept character came through under {form}: {written:?}"
        );
        let read: Vec<Value> = if form == "--json" {
            serde_json::from_str(&written).into_iter().collect()
        } else {
            written
                .lines()
                .filter_map(|line| serde_json::from_str(line).ok())
                .collect()
        };
        assert!(
            read.len() == objects
                && read
                    .iter()
                    .all(|object| object["title"] == OUTSIDE && object[OUTSIDE] == json!([OUTSIDE])),
            "a program read other words than the answer held under {form}: {read:?}"
        );
    }
}

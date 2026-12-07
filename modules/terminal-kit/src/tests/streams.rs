//! What a command's lines wear on the stream they're said on: a mark
//! on a terminal and wherever ink was asked for, and their words alone
//! into a pipe (docs/commands.md, Colour and Marks), and a failure asked
//! for as JSON written so nothing in its words moves a terminal.

use super::*;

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
    // The one-character CSI, DEL, a direction override and a language tag
    // past the BMP, among letters that stay as they are, in each part a
    // failure holds.
    let words = "a\u{9b}31m\u{7f}b\u{202e}c\u{e0001} \u{e9}\u{1f600}";
    let failure = || {
        Failure::new(Exit::Failed, words)
            .because(words)
            .try_this(words)
            .caused_by(words)
    };
    let ending = run(
        &help(),
        "1.0",
        &Environment::of([false, false, true], &[]),
        vec!["--json".to_owned(), "--verbose".to_owned(), "go".to_owned()],
        |_| Err(failure()),
    );
    let written = "\"a\\u009b31m\\u007fb\\u202ec\\udb40\\udc01 \u{e9}\u{1f600}\"";
    assert_eq!(
        ending.stderr.matches(written).count(),
        4,
        "what, why, try or a cause reached a terminal as it came: {:?}",
        ending.stderr
    );
    assert_eq!(
        serde_json::from_str::<Value>(&ending.stderr).ok(),
        Some(failure().json(true)),
        "a program read other words than the failure held"
    );
}

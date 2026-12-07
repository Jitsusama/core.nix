use super::*;

fn osaka_jade() -> Value {
    serde_json::from_str(include_str!("../../tests/osaka-jade.json")).expect("the theme parses")
}

fn decided(terminal: bool, asked: Colour, vars: &[(&str, &str)]) -> Colours {
    Ink::decide(terminal, asked, &Environment::of([false; 3], vars)).colours
}

#[test]
fn a_terminal_is_inked_and_a_pipe_isnt() {
    assert_eq!(decided(true, Colour::Auto, &[]), Colours::Sixteen);
    assert_eq!(decided(false, Colour::Auto, &[]), Colours::None);
    assert_eq!(
        decided(true, Colour::Auto, &[("TERM", "dumb")]),
        Colours::None
    );
}

#[test]
fn the_flag_wins_then_no_color_then_force_color() {
    let both = [("NO_COLOR", "1"), ("FORCE_COLOR", "1")];
    assert_eq!(decided(false, Colour::Always, &both), Colours::Sixteen);
    assert_eq!(decided(true, Colour::Never, &[]), Colours::None);
    assert_eq!(decided(true, Colour::Auto, &both), Colours::None);
    assert_eq!(
        decided(false, Colour::Auto, &[("FORCE_COLOR", "1")]),
        Colours::Sixteen
    );
    assert_eq!(
        decided(false, Colour::Auto, &[("FORCE_COLOR", "")]),
        Colours::None
    );
}

#[test]
fn truecolour_only_where_colorterm_says_so() {
    let true_colour = [("COLORTERM", "truecolor")];
    assert_eq!(
        decided(true, Colour::Auto, &true_colour),
        Colours::Truecolour
    );
    assert_eq!(
        decided(true, Colour::Auto, &[("COLORTERM", "24bit")]),
        Colours::Truecolour
    );
}

#[test]
fn each_role_takes_the_terminal_colour_holding_its_pigment() {
    let pen = Pen::new(Ink::sixteen(), Some(&osaka_jade()));
    // Osaka Jade's warning is gold, in bright yellow, and its yellow is
    // a green; its alert is vermilion nudged to read, near its red.
    assert_eq!(pen.role("warning", "w"), "\u{1b}[93mw\u{1b}[0m");
    assert_eq!(pen.role("alert", "a"), "\u{1b}[31ma\u{1b}[0m");
    assert_eq!(pen.title("T"), "\u{1b}[1;97mT\u{1b}[0m");
    // Its muted is nearest its white, and its rule, a dark green, is
    // nearest the yellow slot, not the green one its name suggests.
    assert_eq!(pen.role("muted", "m"), "\u{1b}[37mm\u{1b}[0m");
    assert_eq!(pen.faint("rule", "r"), "\u{1b}[2;33mr\u{1b}[0m");
    // Its text is the terminal's own foreground, so it's left as it is.
    assert_eq!(pen.role("text", "t"), "t");
}

#[test]
fn words_from_outside_reach_the_terminal_without_its_controls() {
    // A device's or a network's name is anyone's to set, and one
    // holding the terminal's escapes would retitle the window, clear
    // the screen or ring the bell as it's drawn.
    let named = "eero\u{1b}]0;owned\u{7}\u{1b}[2J \u{9b}31mhall\u{8}\u{7f}";
    let plain = Pen::plain();
    assert_eq!(plain.role("text", named), "eero]0;owned[2J 31mhall");
    let inked = Pen::new(Ink::sixteen(), Some(&osaka_jade()));
    assert_eq!(
        inked.role("alert", named),
        "\u{1b}[31meero]0;owned[2J 31mhall\u{1b}[0m",
        "an inked word kept a control of its own"
    );
    assert_eq!(
        plain.title("a\rb"),
        "ab",
        "a return would draw over the line"
    );
}

#[test]
fn words_keep_their_lines_and_a_tab_is_a_space() {
    let pen = Pen::plain();
    assert_eq!(pen.role("text", "one\ntwo\tthree"), "one\ntwo three");
}

#[test]
fn a_link_cant_be_ended_early_by_its_target_or_its_words() {
    let pen = Pen::new(Ink::sixteen(), None);
    assert_eq!(
        pen.link("https://a\u{1b}\\b", "see\u{1b}]8;;x\u{7}"),
        "\u{1b}]8;;https://a\\b\u{1b}\\see]8;;x\u{1b}]8;;\u{1b}\\"
    );
    assert_eq!(Pen::plain().link("t", "see\u{7}"), "see");
    assert_eq!(
        pen.link("https://a\nb", "see\nthis"),
        "\u{1b}]8;;https://a b\u{1b}\\see this\u{1b}]8;;\u{1b}\\",
        "a link's line break would draw a record of its own"
    );
}

#[test]
fn a_link_keeps_the_ink_its_words_were_drawn_in_and_nothing_else() {
    let pen = Pen::new(Ink::sixteen(), None);
    assert_eq!(
        pen.link("t", &pen.role("alert", "hall")),
        "\u{1b}]8;;t\u{1b}\\\u{1b}[31mhall\u{1b}[0m\u{1b}]8;;\u{1b}\\",
        "a link stripped the colour its words were drawn in"
    );
    assert_eq!(
        pen.link("t", "\u{1b}[31mhall\u{1b}[2J\u{1b}[0m"),
        "\u{1b}]8;;t\u{1b}\\\u{1b}[31mhall[2J\u{1b}[0m\u{1b}]8;;\u{1b}\\",
        "a link kept an escape that isn't a colour"
    );
    assert_eq!(
        pen.link("t", "\u{1b}[31mhall"),
        "\u{1b}]8;;t\u{1b}\\\u{1b}[31mhall\u{1b}[0m\u{1b}]8;;\u{1b}\\",
        "a colour its words left open ran on past the link"
    );
    for hiding in ["8", "5", "7", "31;8", "38;5", "38;9;1"] {
        assert_eq!(
            pen.link("t", &format!("\u{1b}[{hiding}mhall")),
            format!("\u{1b}]8;;t\u{1b}\\[{hiding}mhall\u{1b}]8;;\u{1b}\\"),
            "a link kept {hiding:?}, which no pen inks with"
        );
    }
    for inked in ["1;97", "2;33", "3;90", "38;5;8", "38;2;247;232;178", ""] {
        let words = format!("\u{1b}[{inked}mhall\u{1b}[0m");
        assert_eq!(
            pen.link("t", &words),
            format!("\u{1b}]8;;t\u{1b}\\{words}\u{1b}]8;;\u{1b}\\"),
            "a link dropped {inked:?}, which a pen inks with"
        );
    }
    assert_eq!(
        Pen::plain().link("t", "\u{1b}[31mhall"),
        "[31mhall",
        "a pen without ink drew a colour in a link's words"
    );
    // Tags no flag spells go from an inked link's words as from any
    // others, a colour between a flag and its tags parting them, and a
    // flag's own stay.
    let flag = "\u{1f3f4}\u{e0067}\u{e0062}\u{e0073}\u{e0063}\u{e0074}\u{e007f}";
    let parted =
        "\u{1f3f4}\u{1b}[31m\u{e0067}\u{e0062}\u{e0073}\u{e0063}\u{e0074}\u{e007f}\u{1b}[0m";
    let linked = |words: &str| format!("\u{1b}]8;;t\u{1b}\\{words}\u{1b}]8;;\u{1b}\\");
    assert_eq!(
        pen.link("t", &format!("ha\u{e0072}ll\u{e007f} {flag} {parted}")),
        linked(&format!("hall {flag} \u{1f3f4}\u{1b}[31m\u{1b}[0m")),
        "a link's words drew a tag no flag spells, or a flag lost its own"
    );
}

#[test]
fn words_lose_the_marks_that_reorder_them_and_draw_unicode_lines_as_spaces() {
    let plain = Pen::plain();
    assert_eq!(
        plain.role("text", "hall\u{202e}gnp.exe\u{2066}x\u{2069}"),
        "hallgnp.exex",
        "a mark that reorders text reached the terminal"
    );
    assert_eq!(
        plain.role("text", "one\u{2028}two"),
        "one two",
        "a Unicode separator made a break no filter upstream saw"
    );
    assert_eq!(
        plain.title("one\ntwo"),
        "one two",
        "a title drew a second line"
    );
}

#[test]
fn truecolour_draws_the_pigment_itself() {
    let ink = Ink {
        colours: Colours::Truecolour,
        console: false,
    };
    let pen = Pen::new(ink, Some(&osaka_jade()));
    assert_eq!(
        pen.role("strong", "s"),
        "\u{1b}[38;2;247;232;178ms\u{1b}[0m"
    );
    assert_eq!(pen.role("text", "t"), "t");
}

#[test]
fn a_label_keeps_a_units_case_after_its_name() {
    let pen = Pen::new(Ink::plain(), Some(&osaka_jade()));
    // Spelled out rather than read from LOWER_UNITS, so a unit dropped
    // from the list goes up here and fails.
    let lower = ["ms", "µs", "ns", "s", "b/s", "kb/s", "bit/s", "kbit/s"];
    for unit in lower {
        assert_eq!(
            pen.label(&format!("took {unit}")),
            format!("TOOK {unit}"),
            "{unit} went up after a label's name"
        );
    }
    assert_eq!(
        ["power dBm", "speed Mb/s", "linked to", "from UniFi"].map(|words| pen.label(words)),
        ["POWER dBm", "SPEED Mb/s", "LINKED TO", "FROM UniFi"],
        "a word holding a capital went up, or a plain word didn't"
    );
    // The first word is the label's name, so it goes up even when it
    // is a unit: a column is named before its unit.
    assert_eq!(pen.label("ms"), "MS", "a label's first word stayed down");
}

#[test]
fn a_pen_with_no_ink_draws_plain_words_and_its_marks() {
    let pen = Pen::new(Ink::plain(), Some(&osaka_jade()));
    assert_eq!(pen.title("Disk"), "Disk");
    assert_eq!(pen.label("Examples"), "EXAMPLES");
    assert_eq!(pen.marked("done", "success"), "\u{2713} ");
    assert_eq!(pen.link("https://example.com", "page"), "page");
}

#[test]
fn a_coded_pen_draws_each_role_in_the_code_it_was_given_and_no_other() {
    // Muted's code differs from the agreed one, so a pen that kept the
    // agreed colours under the given ones would be seen.
    let roles = [("strong", "1;37"), ("muted", "2;35")];
    for colours in [Colours::Sixteen, Colours::Truecolour] {
        let pen = Pen::coded(
            Ink {
                colours,
                console: false,
            },
            roles,
        );
        assert_eq!(
            [
                pen.role("strong", "a"),
                pen.role("muted", "b"),
                pen.role("alert", "c")
            ],
            ["\u{1b}[1;37ma\u{1b}[0m", "\u{1b}[2;35mb\u{1b}[0m", "c"],
            "in {colours:?}, a role isn't drawn in the code it was given, or one it wasn't \
             given is inked"
        );
    }
    let plain = Pen::coded(Ink::plain(), [("strong", "1")]);
    assert_eq!(plain.role("strong", "a"), "a", "a pen with no ink inked");
}

#[test]
fn a_coded_pen_draws_plainly_a_code_that_is_more_than_numbers() {
    let pen = Pen::coded(Ink::sixteen(), [("strong", "1m\u{1b}]0;x\u{7}")]);
    assert_eq!(
        pen.role("strong", "a"),
        "a",
        "a code carrying other control bytes reached the terminal"
    );
}

#[test]
fn the_console_draws_each_marks_stand_in() {
    let console = Ink {
        colours: Colours::Sixteen,
        console: true,
    };
    assert_eq!(Pen::new(console, Some(&osaka_jade())).mark("failed"), "x");
    assert_eq!(Pen::new(console, None).mark("caution"), "!");
    assert!(
        Ink::decide(
            true,
            Colour::Auto,
            &Environment::of([false; 3], &[("TERM", "linux")])
        )
        .console,
        "the Linux console draws the stand-ins"
    );
}

#[test]
fn a_mark_the_theme_lacks_keeps_its_cells() {
    assert_eq!(Pen::plain().marked("nothing-by-this-name", "muted"), "  ");
}

#[test]
fn with_no_theme_the_agreed_colours_ink_the_states() {
    let pen = Pen::new(Ink::sixteen(), None);
    assert_eq!(pen.role("alert", "a"), "\u{1b}[31ma\u{1b}[0m");
    assert_eq!(pen.title("T"), "\u{1b}[1mT\u{1b}[0m");
    assert_eq!(pen.voice("v"), "\u{1b}[3;90mv\u{1b}[0m");
    assert_eq!(
        pen.faint("rule", "r"),
        "\u{1b}[2;90mr\u{1b}[0m",
        "a track or a rule is the agreed grey, faint, as every command's is"
    );
}

#[test]
fn a_line_wears_its_mark_on_a_terminal_and_none_into_a_pipe() {
    let pen = |ink: Ink, terminal: bool| Pen::new(ink, None).onto(terminal);
    // On a terminal with no ink, as under NO_COLOR, the mark is what
    // says the state, so it stays.
    let terminal = pen(Ink::plain(), true);
    assert_eq!(terminal.marked("done", "success"), "\u{2713} ");
    assert_eq!(terminal.lead(), 2, "a terminal's mark takes its cells");
    // Into a pipe a line is its words, and holds no cells for a mark,
    // whether the theme has the mark or not.
    let piped = pen(Ink::plain(), false);
    assert_eq!(piped.marked("done", "success"), "");
    assert_eq!(piped.marked("nothing-by-this-name", "muted"), "");
    assert_eq!(
        piped.lead(),
        0,
        "a pipe held cells for a mark it never draws"
    );
    // Ink asked for into a pipe asks for what a terminal shows.
    let forced = pen(Ink::sixteen(), false);
    assert!(
        forced.marked("done", "success").contains('\u{2713}'),
        "a pipe asked for ink lost its marks"
    );
    assert_eq!(forced.lead(), 2, "a pipe asked for ink lost a mark's cells");
    // A mark looked up is the theme's on any stream, as a separator
    // between two fields is, and a failure's is stamped on any.
    assert_eq!(piped.mark("separator"), "\u{b7}");
    assert_eq!(piped.stamped("failed", "alert"), "\u{2715} ");
}

#[test]
fn the_theme_is_found_under_the_config_home() {
    let environment = Environment::of([false; 3], &[("HOME", "/home/someone")]);
    assert_eq!(
        theme_file(&environment),
        Some(PathBuf::from("/home/someone/.config/jitsusama/theme.json"))
    );
    let environment = Environment::of([false; 3], &[("XDG_CONFIG_HOME", "/c"), ("HOME", "/h")]);
    assert_eq!(
        theme_file(&environment),
        Some(PathBuf::from("/c/jitsusama/theme.json"))
    );
}

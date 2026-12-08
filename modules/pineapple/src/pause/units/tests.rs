//! How a unit's name is read in what systemctl said, which line of it
//! is told of work left, and where unit names go among its options.

use super::{of_one, says_of, user};

#[test]
fn a_unit_is_named_only_whole_whatever_is_set_around_its_name() {
    for (said, named) in [
        (
            "Failed to freeze unit a.scope: Device or resource busy",
            true,
        ),
        ("Unit a.scope not found.", true),
        ("Failed to add reference to unit a.scope.", true),
        ("a.scope", true),
        ("Failed to freeze 'a.scope'", true),
        ("Failed to freeze (a.scope), b.scope", true),
        ("Failed to freeze b.scope, a.scope, c.scope", true),
        (
            "Failed to freeze unit x-a.scope: busy\nFailed to freeze unit a.scope: busy",
            true,
        ),
        ("Failed to freeze x-a.scope, a.scope", true),
        (
            "Failed to freeze unit \u{1b}[1ma.scope\u{1b}[0m: busy",
            true,
        ),
        ("Failed to freeze unit a.scope:\u{1b}[0mbusy", true),
        // Only the reading without sequences names this one, and
        // only while a title left open stops at its line's end.
        (
            "Failed to freeze unit b.scope\u{1b}]0;\n\
             busy\u{7}\u{1b}[1ma.scope\u{1b}[0m: busy",
            true,
        ),
        // Both are drawn as one longer name. The first is named as
        // it stands, where a mark ends the sequence, which is the
        // telling too much that is taken; the second is named by
        // neither reading, and would be were a sequence taken out
        // to leave a blank.
        ("Failed to freeze unit b\u{1b}[2~a.scope: busy", true),
        ("\u{1b}[0;1;31mFailed to freeze b\u{1b}[0ma.scope", false),
        (
            "\u{1b}]8;;file:///run/a.scope\u{7}b.scope\u{1b}]8;;\u{7}",
            true,
        ),
        (
            "Failed to freeze unit x-a.scope: Device or resource busy",
            false,
        ),
        (
            "Failed to freeze unit a.scope.d: Device or resource busy",
            false,
        ),
        (
            "Failed to freeze unit a.scope:b: Device or resource busy",
            false,
        ),
        ("Failed to freeze unit b@a.scope", false),
        ("Failed to freeze unit x_a.scope", false),
        ("Failed to freeze unit b:a.scope", false),
        ("Failed to freeze unit b.a.scope", false),
        ("Failed to freeze unit b\\a.scope", false),
        ("Failed to freeze unit a.scope..", false),
        ("Failed to freeze unit a.scope::", false),
        ("Failed to freeze unit a.scopes", false),
        ("Failed to freeze unit b.scope", false),
    ] {
        assert_eq!(
            says_of(said, "a.scope"),
            named,
            "a unit is named where its whole name stands with nothing of a name \
             around it, a colon or a full stop that ends it apart, read as it \
             stands or without its terminal sequences: {said}"
        );
    }
    assert!(
        !says_of("Failed to freeze a.scope, b.scope", ""),
        "and a unit with no name is named by nothing, though nothing of a name \
         stands either side of a comma's blank"
    );
}

#[test]
fn the_line_told_of_a_unit_is_the_first_that_names_it_and_says_something() {
    let busy = "Failed to freeze unit a.scope: Device or resource busy";
    let joined = "Failed to freeze unit a.scope:\u{1b}[0mDevice or resource busy";
    let coloured = "Failed to freeze unit \u{1b}[1ma.scope\u{1b}[0m: busy";
    let linked = "\u{1b}]8;;file:///run/a.scope\u{7}see the unit\u{1b}]8;;\u{7}";
    let title = "\u{1b}]0;freeze a.scope\u{7}";
    let unnamed = "Failed to freeze: Connection timed out";
    let other = "Failed to freeze unit b.scope: busy";
    let rows = [
        (
            format!("{busy}\nSee \"systemctl status a.scope\" for details."),
            Some(busy),
            "of two lines that name it and say something, the first is told",
        ),
        (
            format!("{title}\n{busy}"),
            Some(busy),
            "a line naming it in a title alone says nothing once plain, and is passed over",
        ),
        (
            format!("{joined}\nSee \"systemctl status a.scope\" for details."),
            Some(joined),
            "a line naming it only as it stands that says why is told ahead of a later one",
        ),
        (
            format!("warning: b.scope\n{coloured}"),
            Some(coloured),
            "a line naming it in colour is found, past one of other work that was asked",
        ),
        (
            format!("\u{1b}[0m\n{linked}"),
            Some(linked),
            "one naming it in a link's address alone is told for what it draws",
        ),
        (
            format!("\u{1b}[0m\n  {unnamed}\n{title}\nlater"),
            Some(unnamed),
            "where only a line that says nothing names it, the first line that says \
             something and names none of the work asked is told, though it stands \
             ahead of that line",
        ),
        (
            format!("{other}\n{title}\n{unnamed}"),
            Some(unnamed),
            "a line of other work that was asked is passed over there, not told of this",
        ),
        (
            format!("{}\n{title}\n{unnamed}", coloured.replace("a.s", "b.s")),
            Some(unnamed),
            "as is one naming that work in colour",
        ),
        (
            format!("{other}\n{title}"),
            Some(""),
            "where each line that says a thing names work asked, a line of nothing is told",
        ),
        (
            other.to_owned(),
            None,
            "where no line names it, none is told of it",
        ),
    ];
    let asked = ["a.scope", "b.scope"].map(str::to_owned);
    for (why, line, holds) in rows {
        assert_eq!(of_one(&why, &asked[..1], &asked), line, "{holds}");
    }
}

#[test]
fn unit_names_follow_the_word_that_ends_systemctls_options() {
    let names = ["-x.service".to_owned(), "work-1-2.scope".to_owned()];
    assert_eq!(
        user(&["freeze"], &names),
        ["--user", "freeze", "--", "-x.service", "work-1-2.scope"],
        "a unit named like an option is read as a name, as systemd 262 says to: \
         without the word it answers `invalid option`"
    );
    assert_eq!(
        user(&["list-units", "--no-pager"], &[]),
        ["--user", "list-units", "--no-pager"],
        "and with no names nothing ends the options"
    );
}

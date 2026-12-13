// What the Marked Away piece says of its mark and of a press on its row,
// as pieces/AwayMark.js works each out, run in Qt's own JavaScript
// engine, the one the shell runs it in. The
// `marked-away-says-a-mark-and-a-press` check copies pieces/AwayMark.js,
// with the When.js it reads, beside this file and runs `qml -platform
// offscreen away-mark.qml`: the row's side and its drawer's day for a
// mark, why a day can't be said, which time a mark is read against, the
// words and the drawer's sentences the piece says for a vocabulary that
// leaves one out, what a press became by the door's exit, and the row's
// note through one. The cases stood in tests/piece-drawers.qml until
// that file had room for no more; the drawer drawn from what is worked
// out here is still held there. It exits 0 once every case holds, and
// otherwise 1, saying which didn't.
import QtQuick
import "Expect.js" as Expect
import "pieces/AwayMark.js" as AwayMark

QtObject {
    Component.onCompleted: Expect.run(cases)

    // The piece's side says since when as the launcher says a moment
    // (When.js): its time alone today, then yesterday, its weekday within
    // six days, and its date, so a mark a week old never reads as last
    // night's; the drawer's fact says the whole day, with the year once
    // it isn't this one. A time that is none, or one more than a minute
    // ahead of now, as a wrong clock leaves, says only that it is on.
    function awayLines() {
        const words = {
            on: "on",
            since: "since {when}",
            yesterday: "yesterday",
            date: (date, format) => Qt.formatDate(date, format)
        };
        const at = (year, month, day, hour, minute) =>
            new Date(year, month, day, hour, minute).getTime();
        const now = at(2026, 11, 12, 9, 0);
        const line = since => {
            const one = AwayMark.line(since, now, words);
            return `${one.value} | ${one.whole}`;
        };
        Expect.same("marked away says since when by how long ago it was, and the whole day beside",
            [line(at(2026, 11, 12, 7, 5)), line(at(2026, 11, 11, 22, 10)),
                line(at(2026, 11, 7, 22, 10)), line(at(2026, 11, 4, 22, 10)),
                line(at(2025, 11, 31, 23, 59)), line(0), line(-5), line(NaN),
                line(now + 30000), line(now + 60000), line(now + 60001)], [
                "since 07:05 | Saturday 12 December, 07:05",
                "since yesterday 22:10 | Friday 11 December, 22:10",
                "since Monday 22:10 | Monday 7 December, 22:10",
                "since 4 Dec 22:10 | Friday 4 December, 22:10",
                "since 31 Dec 2025 23:59 | Wednesday 31 December 2025, 23:59",
                "on | ", "on | ", "on | ",
                "since 09:00 | Saturday 12 December, 09:00",
                "since 09:00 | Saturday 12 December, 09:00", "on | "
            ]);
        awayFaults(words, at);
    }

    // What a council found the line said wrongly (2026-12-12). A time
    // inside the minute's allowance, across midnight, read as tomorrow's
    // weekday, "since Sunday" on a Saturday night; a now that is no
    // number let any time through; a vocabulary without the words, as one
    // a machine sets whole may be, read yesterday's mark as today's and
    // gave a mark with no time no side; and a word with "$&" in it was
    // read as a pattern.
    function awayFaults(words, at) {
        const late = at(2026, 11, 12, 23, 59) + 30000;
        const night = at(2026, 11, 11, 22, 10);
        const now = at(2026, 11, 12, 9, 0);
        const line = (since, read, said) => {
            const one = AwayMark.line(since, read, said);
            return `${one.value} | ${one.whole}`;
        };
        const own = said => Object.assign(AwayMark.words(said), { date: words.date });
        Expect.same("a mark's time a moment ahead across midnight is said as now, one read "
            + "against no time at all only as on, and the piece's own words stand where "
            + "the vocabulary gives none, an empty one or none at all, a word with a "
            + "pattern's marks in it said as it is",
            [line(late + 40000, late, words), line(night, NaN, words),
                line(night, now, own({})), line(night, now, own({ yesterday: "" })),
                line(night, now, own(undefined)), line(0, now, own({ on: "" })),
                line(night, now, own({ yesterday: "$&", since: "from {when}" }))], [
                "since 23:59 | Saturday 12 December, 23:59", "on | ",
                "since yesterday 22:10 | Friday 11 December, 22:10",
                "since yesterday 22:10 | Friday 11 December, 22:10",
                "since yesterday 22:10 | Friday 11 December, 22:10", "on | ",
                "from $& 22:10 | Friday 11 December, 22:10"
            ]);
        // "On" alone had five causes and no trail (a council, 2026-12-12):
        // why the day can't be said is the journal's, with the time borne.
        const none = "the mark bears no time the shell takes: none, no number, or one from "
            + "before 2020";
        Expect.same("why a mark's day can't be said is none where it can, that it bears no time "
            + "where it bears none, its time where that is ahead of the clock by more than "
            + "the allowance, and that the clock gave none where it did",
            [AwayMark.undated(night, now), AwayMark.undated(now + 60000, now),
                AwayMark.undated(0, now), AwayMark.undated(NaN, now),
                AwayMark.undated(now + 60001, now), AwayMark.undated(Infinity, now),
                AwayMark.undated(night, NaN)], ["", "", none, none,
                `the mark's time, ${new Date(now + 60001).toISOString()}, is more than a `
                    + "minute ahead of this clock's",
                "the mark's time, Infinity, is more than a minute ahead of this clock's",
                "this shell's clock gave no time to read the mark's against"]);
        // The side and its reason were worked out apart, and the clock's
        // minute alone was what a mark was read against (two councils,
        // 2026-12-12).
        const read = (clock, made) => line(now + 90000, AwayMark.reading(clock, made), words);
        const dated = "since 09:01 | Saturday 12 December, 09:01";
        Expect.same("a line bears why it says only on, and none where it says the day; and a "
            + "mark is read against the later of the clock's minute and the time its line "
            + "is made, or the second alone where the clock gave none",
            [AwayMark.line(0, now, words).undated, AwayMark.line(night, now, words).undated,
                read(now, now + 90000), read(now, now), read(NaN, now + 90000),
                AwayMark.reading(now + 5, now)], [none, "", dated, "on | ", dated, now + 5]);
    }

    // A press on the row says he is back (pieces/MarkedAway.qml). What it
    // became is read from the door's exit, an older door's 1 and 3 only
    // under its name, since node ends so too; its line is the last the
    // door said on the stream it answers by, and a fault's all its program
    // left, for the journal; the note says a press being asked and what
    // one became before what the mark holds. What the drawer says of a
    // press is tests/piece-drawers.qml's.
    function awayPress() {
        const pressed = (code, out, err, signalled) => {
            const one = AwayMark.pressed(code, out, err, signalled);
            return `${one.kind} | ${one.line}`;
        };
        Expect.same("what a press became is read from the door's exit, and its line is the last "
            + "the door said on its own stream, without the program's name, on one line and cut",
            [pressed(0, "pi-here: marked here at 2026\n", "say-back: couldn't mark"),
                pressed(20, "out", "say-back: couldn't mark\npi-here: nothing was marked\n\n"),
                pressed(21, "", "pi-here: this is a cloud machine"),
                pressed(20, "say-back: only here", ""), pressed(0, "", "pi-here: marked"),
                pressed(20, "", "pi-here: a\tb\u0007c"), pressed(69, "", "say-back: no door"),
                pressed(20, "", `pi-here: ${"x".repeat(600)}`).length,
                pressed(20, "", ""), pressed(0, undefined, undefined)], [
                "back | marked here at 2026", "refused | nothing was marked",
                "never | this is a cloud machine", "refused | only here", "back | marked",
                "refused | a b c", "refused | no door", 490, "refused | ", "back | "]);
        // The row's own filter let through what a terminal or a line of
        // text takes as more than a character: the second set of
        // controls, the separators that break a line, the marks that
        // turn the way text reads and the ones with no width (a council
        // and HBZALA, 2026-12-13).
        Expect.same("a line is said in plain characters: a control of either set, a line or "
            + "paragraph separator, a mark that turns the direction and one of no width "
            + "are each said as a space",
            pressed(20, "", "pi-here: a\u009bb\u2028c\u2029d\u202ee\u2066f\u200bg\ufeffh\u007fi"),
            "refused | a b c d e f g h i");
        Expect.same("an older door's 1 and 3 are its word only where stderr's last line bears its "
            + "name; any other exit is a fault, whose line is all stderr bore, names kept, "
            + "or all stdout did, and cut with its whole length said",
            [pressed(1, "", "say-back: couldn't mark\npi-here: an older door refused"),
                pressed(3, "out", "pi-here: an older door's cloud"),
                pressed(1, "pi-here: on stdout", "SyntaxError: stood\tin\n\nNode.js v22\n"),
                pressed(1, "", "pi-here: first\nsay-back: last"),
                pressed(1, "", "Error: pi-here: threw"),
                pressed(2, "out", "pi-here: back takes nothing"),
                pressed(64, "", "say-back needs the door's path\n  try  say-back --help"),
                pressed(127, "only stdout\nsaid this", ""), pressed("constructor", "", "x"),
                pressed("constructor", "", "pi-here: x"),
                pressed(9, "", "y".repeat(2400)).slice(2004)], [
                "refused | an older door refused", "never | an older door's cloud",
                "fault | SyntaxError: stood in | Node.js v22",
                "fault | pi-here: first | say-back: last", "fault | Error: pi-here: threw",
                "fault | pi-here: back takes nothing",
                "fault | say-back needs the door's path | try  say-back --help",
                "fault | only stdout | said this", "fault | x", "fault | pi-here: x",
                "yyyy (cut, of 2400 characters)"]);
        // The cut was held over one line alone, so one that bounded each
        // line and never the whole passed; a fault that left nothing was
        // written with nothing after the colon; and a program a signal
        // ended read as one that couldn't be started (a council,
        // 2026-12-13).
        const stack = Array(60).fill("z".repeat(80)).join("\n");
        const silent = "fault | it left nothing on stderr or stdout";
        Expect.same("a fault's lines are cut as a whole, at two thousand characters and not "
            + "one before; one that left nothing says so; and one a signal ended says that "
            + "first, whatever it exited with and whatever it left",
            [pressed(9, "", stack).slice(1997), pressed(9, "", "y".repeat(2000)).length,
                pressed(9, "", "y".repeat(2001)).slice(2004),
                pressed(3, "", ""), pressed(1, undefined, undefined),
                pressed(20, "", "pi-here: nothing was marked", true),
                pressed(-1, "", "", true)], [
                " | zzzzzzzz (cut, of 4977 characters)", 2008, "yyyy (cut, of 2001 characters)",
                silent, silent, "fault | a signal ended it; pi-here: nothing was marked",
                "fault | a signal ended it; it left nothing on stderr or stdout"]);
        // The door's every exit passes through say-back, and 69 is any
        // command's for what it needs not answering: read by the number
        // alone, a door that ended so had the row forget a door that
        // stood there (a council, 2026-12-13).
        const doorless = (code, err, signalled) => {
            const one = AwayMark.pressed(code, "", err, signalled);
            return `${one.kind} | ${one.doorless === true}`;
        };
        Expect.same("a press found no door to ask only where it ended 69 under say-back's "
            + "name on stderr's last line: the same exit under the door's name, under none, "
            + "with say-back's line not the last or its name not first, or by a signal, is a "
            + "fault, and no other exit under say-back's name says so",
            [doorless(69, "say-back: no door here"), doorless(69, "pi-here: no node"),
                doorless(69, ""), doorless(69, "say-back: no door here\nNode.js v22"),
                doorless(69, "say-back: no door here", true),
                doorless(20, "say-back: no door here"), doorless("69", "say-back: no door"),
                doorless(69, "pi-here: it said say-back: no door")],
            ["refused | true", "fault | false", "fault | false", "fault | false",
                "fault | false", "refused | false", "fault | false", "fault | false"]);
        const words = {
            holds: "holds", soundless: "soundless", asking: "asking", told: "told",
            refused: "refused"
        };
        const note = (press, knocks, said) => AwayMark.note(press, said ?? words, knocks);
        const unsounded = "no bell rings, and this machine has no knock sound set, so not even "
            + "your safe word knocks";
        const became = kind => ({ asking: false, kind });
        Expect.same("the row's note says a press being asked, then what it became, and otherwise "
            + "what the mark holds, in the piece's own words where the vocabulary gives none",
            [note(null, true), note(null, false), note({ asking: true, kind: "refused" }, true),
                note(became("back"), true), note(became("refused"), true),
                note(became("never"), false), note(became("fault"), true),
                note(became(""), true), note({ asking: true, kind: "" }, true, {}),
                note(became("back"), true, {}), note(became("fault"), true, { refused: "" }),
                note(null, true, {}), note(null, false, { soundless: "" }),
                AwayMark.note(null, undefined, false)], [
                "holds", "soundless", "asking", "told", "refused", "refused", "refused", "holds",
                "saying you're back", "said back, waiting for this machine's node to say so",
                "still on: the press didn't take it off",
                "no bell rings and no message knocks, but for your safe word", unsounded, unsounded
            ]);
    }

    // The drawer's sentences are the vocabulary's where it has one, and
    // the piece's own for each it leaves out, leaves empty or gives as no
    // words. Only the piece's own were ever run, so a piece that said its
    // own whatever a machine had set held every case, and so did one that
    // said its own for all four once any was missing, as a vocabulary
    // written before the node's sentence would have it (a council,
    // 2026-12-13).
    function awayTells() {
        const own = AwayMark.tells(undefined);
        Expect.same("the drawer's sentences are the vocabulary's where it has one, and the "
            + "piece's own, all four, for one it leaves out, leaves empty or gives as no "
            + "words", [AwayMark.tells({ off: "Theirs.", unheard: "", press: 5 }),
                AwayMark.tells({ fault: "Their fault." }), AwayMark.tells({}),
                Object.keys(own).sort(), Object.keys(own).every(name => own[name].length > 20)],
            [Object.assign({}, own, { off: "Theirs." }),
                Object.assign({}, own, { fault: "Their fault." }), own,
                ["fault", "off", "press", "unheard"], true]);
    }

    function cases() {
        awayLines();
        awayPress();
        awayTells();
    }
}

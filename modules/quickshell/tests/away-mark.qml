// What the Marked Away piece says of its mark and of a press on its row,
// as pieces/AwayMark.js works each out, and of his keys back in use, as
// pieces/AwayKeys.js does, run in Qt's own JavaScript engine, the one
// the shell runs them in. The `marked-away-says-a-mark-and-a-press`
// check copies the two, with the When.js the first reads, beside this
// file and runs `qml -platform
// offscreen away-mark.qml`: the row's side and its drawer's day for a
// mark, why a day can't be said, which time a mark is read against, the
// words and the drawer's sentences the piece says for a vocabulary that
// leaves one out, what a press became by the door's exit, the row's
// note through one, and when his keys back in use say him back. The
// cases stood in tests/piece-drawers.qml until that file had room for
// no more; the drawer drawn from what is worked out here is still held
// there. It exits 0 once every case holds, and
// otherwise 1, saying which didn't.
import QtQuick
import "Expect.js" as Expect
import "pieces/AwayKeys.js" as AwayKeys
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
        // How say-back's line of a door that isn't there opens, which is
        // what its 69 is known by (tests/say-back-marks-first.sh holds the
        // line whole).
        const absent = "say-back: this machine's pi has no door";
        // The last two are what stays wrong, held so a mend meets them
        // knowingly: a door that ended 0 or 20 and said nothing is
        // believed by its exit alone (a council, 2026-12-13).
        Expect.same("what a press became is read from the door's exit, and its line is the last "
            + "the door said on its own stream, without the program's name, on one line and cut",
            [pressed(0, "pi-here: marked here at 2026\n", "say-back: couldn't mark"),
                pressed(20, "out", "say-back: couldn't mark\npi-here: nothing was marked\n\n"),
                pressed(21, "", "pi-here: this is a cloud machine"),
                pressed(20, "say-back: only here", ""), pressed(0, "", "pi-here: marked"),
                pressed(20, "", "pi-here: a\tb\u0007c"), pressed(69, "", absent),
                pressed(20, "", `pi-here: ${"x".repeat(600)}`).length,
                pressed(20, "", ""), pressed(0, undefined, undefined)], [
                "back | marked here at 2026", "refused | nothing was marked",
                "never | this is a cloud machine", "refused | only here", "back | marked",
                "refused | a b c", "refused | this machine's pi has no door", 490, "refused | ",
                "back | "]);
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
        // That case took one character of each range the filter named,
        // so it held the filter to itself: a direction mark, several
        // marks of no width and every character past the first plane
        // went through, read by half of its pair (a council,
        // 2026-12-13). Each range is held at both its edges, from the
        // inside and the outside.
        const inside = ["\u0000", "\u001f", "\u007f", "\u009f", "\u00ad", "\u034f", "\u061c",
            "\u115f", "\u1160", "\u17b4", "\u17b5", "\u180b", "\u180f", "\u200b", "\u200f",
            "\u2028", "\u202e", "\u2060", "\u206f", "\u2800", "\u3164", "\ud800", "\udfff",
            "\ufdd0", "\ufdef", "\ufe00", "\ufe0f", "\ufeff", "\uffa0", "\ufff0", "\ufffb",
            "\ufffe", "\uffff", "\ud80d\udc30", "\ud80d\udc3f", "\ud82f\udca0", "\ud82f\udca3",
            "\ud834\udd73", "\ud834\udd7a", "\udb40\udc00", "\udb43\udfff"];
        const outside = ["~", "\u00a0", "\u00ac", "\u00ae", "\u034e", "\u0350", "\u061b", "\u061d",
            "\u115e", "\u1161", "\u17b3", "\u17b6", "\u180a", "\u1810", "\u200a", "\u2010",
            "\u2027", "\u202f", "\u205f", "\u2070", "\u27ff", "\u2801", "\u3163", "\u3165",
            "\ud7ff", "\ue000", "\ufdcf", "\ufdf0", "\ufdff", "\ufe10", "\ufefe", "\uff00",
            "\uff9f", "\uffa1", "\uffef", "\ufffc", "\ufffd", "\ud800\udc00", "\ud80d\udc2f",
            "\ud80d\udc40", "\ud82f\udc9f", "\ud82f\udca4", "\ud834\udd72", "\ud834\udd7b",
            "\udb3f\udfff", "\udb44\udc00"];
        Expect.same("each character no line says as written is said as a space, to the first "
            + "and the last of its range, half a pair and a character past the first plane "
            + "among them, and the characters beside each range are kept",
            [pressed(20, "", `pi-here: x${inside.join("x")}x`),
                pressed(20, "", `pi-here: x${outside.join("x")}x`)],
            [`refused | ${Array(inside.length + 1).fill("x").join(" ")}`,
                `refused | x${outside.join("x")}x`]);
        // Those edges are the table's own, so they can't see a range it
        // lacks: the fillers, drawn as a blank, went through, and a
        // last line of one alone hid the door's own again. These are
        // one from within each range of what Unicode says is ignored
        // where it can't be drawn (Default_Ignorable_Code_Point), as
        // the standard lists them, and the blank the braille cells
        // open with, which that leaves out (a council, 2026-12-13).
        const ignored = ["\u00ad", "\u034f", "\u061c", "\u1160", "\u17b5", "\u180d", "\u200d",
            "\u202c", "\u2064", "\u3164", "\ufe05", "\ufeff", "\uffa0", "\ufff4", "\ud82f\udca2",
            "\ud834\udd75", "\udb40\udc41", "\u2800"];
        Expect.same("a character from each range Unicode says is ignored where it can't be "
            + "drawn is said as a space, and the blank braille cell with them; a last line "
            + "of one alone is passed by",
            [pressed(20, "", `pi-here: x${ignored.join("x")}x`),
                pressed(20, "", "pi-here: nothing was marked\n\u3164"),
                pressed(20, "", "pi-here: nothing was marked\n\u2800")],
            [`refused | ${Array(ignored.length + 1).fill("x").join(" ")}`,
                "refused | nothing was marked", "refused | nothing was marked"]);
        // The last line was taken as written, so one of nothing but a
        // bell, after the door's own, left the drawer the usual way and
        // the journal a colon; and a line cut inside a pair kept half
        // of it (a council, 2026-12-13).
        Expect.same("a press's line is the last that says anything once made plain, on the "
            + "other stream where its own says nothing, and a pair the cut would split "
            + "is left out whole",
            [pressed(20, "", "pi-here: nothing was marked\n\u0007"),
                pressed(0, "pi-here: marked\npi-here: \u200b", ""),
                pressed(0, "\u0007", "pi-here: marked"),
                pressed(20, "pi-here: only here", "\u0007"),
                pressed(20, "", `pi-here: ${"x".repeat(479)}\ud83d\ude00`).length],
            ["refused | nothing was marked", "back | marked", "back | marked",
                "refused | only here", 489]);
        // The kind was read from stderr's last line as written and the
        // words from the last that said anything, so they could be two
        // lines: a crash's stack line above a door's bare name was said
        // in the drawer as the door's refusal, and a bell after
        // say-back's line kept the row offering a door that was gone.
        // A name with nothing after it counted as a line that said
        // something, its colon the journal's last (a council,
        // 2026-12-13).
        const kinded = (code, err) => {
            const one = AwayMark.pressed(code, "", err);
            return `${one.kind} | ${one.line} | ${one.doorless === true}`;
        };
        Expect.same("the kind and the words of a press are read from one line, the last "
            + "that says anything once its program's name is off, so a name alone says "
            + "nothing and what no line says after the door's own line is passed by",
            [kinded(1, "TypeError: boom\n    at file:///x.ts:3\npi-here: \u200b"),
                kinded(1, "pi-here: an older door refused\n\u0007"),
                kinded(69, `${absent} here\n\u0007`),
                kinded(20, "pi-here: real\npi-here: "), kinded(20, "pi-here: real\npi-here:\u00a0"),
                kinded(20, "pi-here: "), kinded(1, "pi-here:"),
                kinded(1, "pi-here: older\npi-here:")],
            ["fault | TypeError: boom | at file:///x.ts:3 | pi-here: | false",
                "refused | an older door refused | false",
                "refused | this machine's pi has no door here | true",
                "refused | real | false", "refused | real | false", "refused |  | false",
                "fault | pi-here: | false", "refused | older | false"]);
        // A door that ended 0 or 20 after lines without end that say
        // nothing had each of them walked, back from the last (a
        // council, 2026-12-13): the line is looked for forty lines back
        // and no further, and the press says which silence it met.
        const unsaidBy = (out, err) => AwayMark.pressed(20, out, err).unsaid === true;
        Expect.same("a press's line is looked for no further back than forty lines, and a "
            + "press whose last lines say nothing says so, as one that left no line doesn't",
            [pressed(20, "", `pi-here: real\n${"\u0007\n".repeat(39)}`),
                pressed(20, "", `pi-here: real\n${"\u0007\n".repeat(40)}`),
                unsaidBy("", "\u0007"), unsaidBy("\u0007", ""), unsaidBy("", ""),
                unsaidBy("", "pi-here: x")],
            ["refused | real", "refused | ", true, true, false, false]);
        Expect.same("an older door's 1 and 3 are its word only where stderr's last line bears its "
            + "name and a space or a tab after it; any other exit is a fault, whose line is "
            + "all stderr bore, names kept, then all stdout did, said as stdout's, and cut "
            + "with its whole length said",
            [pressed(1, "", "say-back: couldn't mark\npi-here: an older door refused"),
                pressed(3, "out", "pi-here: an older door's cloud"),
                pressed(1, "pi-here: on stdout", "SyntaxError: stood\tin\n\nNode.js v22\n"),
                pressed(1, "", "pi-here: first\nsay-back: last"),
                pressed(1, "", "Error: pi-here: threw"),
                pressed(1, "", "pi-here:\tan older door's tab"),
                pressed(2, "out", "pi-here: back takes nothing"),
                pressed(64, "", "say-back needs the door's path\n  try  say-back --help"),
                pressed(127, "only stdout\nsaid this", ""), pressed("constructor", "", "x"),
                pressed("constructor", "", "pi-here: x"), pressed(1, "", "pi-here:older"),
                pressed(9, "", "y".repeat(2400)).slice(2004)], [
                "refused | an older door refused", "never | an older door's cloud",
                "fault | SyntaxError: stood in | Node.js v22; stdout: pi-here: on stdout",
                "fault | pi-here: first | say-back: last", "fault | Error: pi-here: threw",
                "refused | an older door's tab",
                "fault | pi-here: back takes nothing; stdout: out",
                "fault | say-back needs the door's path | try  say-back --help",
                "fault | only stdout | said this", "fault | x", "fault | pi-here: x",
                "fault | pi-here:older", "yyyy (cut, of 2400 characters)"]);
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
        // Silence was judged on the lines counted, and a line of nothing
        // but a bell is a line: such a fault was written with nothing
        // after its colon, the line this was to end (a council,
        // 2026-12-13). The cut is of what the program wrote, as written,
        // so a control past it is counted among what was cut.
        // The stream was chosen by its count of lines, so stderr of a
        // bell alone had stdout's words dropped and the journal told
        // nothing was said; and a fault whose words lay past the two
        // thousand read was told the same of all it left (a council,
        // 2026-12-13). Then one stream was said and the other dropped:
        // a fault that spoke on both lost stdout's words, and a stream
        // passed over for saying nothing was dropped though the cut
        // left most of it unread (a later council, that day).
        const unsaid = "no character a line says in what it left";
        const unread = "no character a line says in the first two thousand it left";
        Expect.same("a fault that left only what no line says is told so, on either stream "
            + "and after a signal; a line of it among others is passed by; the cut counts "
            + "what the program wrote; stdout's words are said where stderr's lines say "
            + "nothing; past the cut only what was read is said to say nothing; and a "
            + "stream that said nothing as far as it was read is said so beside the other",
            [pressed(1, "", "\u0007"), pressed(9, "\u200b\n\u0000", ""),
                pressed(-1, "", "\u009b", true), pressed(9, "", "\u0007\nreal\n\u0007"),
                pressed(9, "", "\u0007".repeat(5000)),
                pressed(9, "", `\u0007${"y".repeat(1999)}\u0007`).slice(2003),
                pressed(9, "node: bad option: --x", "\u0007"),
                pressed(9, "real", "\u0007".repeat(5000)),
                pressed(9, "", `${"\u0007".repeat(2001)}\nError: real`),
                pressed(9, "\u0007".repeat(5000), "Error: real"),
                pressed(9, "\u0007".repeat(5000), "\u0007".repeat(2001)),
                pressed(9, "\u0007".repeat(5000), "\u0007")],
            [`fault | ${unsaid}`, `fault | ${unsaid}`, `fault | a signal ended it; ${unsaid}`,
                "fault | real", `fault | ${unread} (cut, of 5000 characters)`,
                "yyyy (cut, of 2001 characters)", "fault | node: bad option: --x",
                `fault | ${unread} (cut, of 5000 characters); stdout: real`,
                `fault | ${unread} (cut, of 2015 characters)`,
                `fault | Error: real; stdout: ${unread} (cut, of 5000 characters)`,
                `fault | ${unread} (cut, of 2001 characters); stdout: ${unread} (cut, of 5000 `
                + "characters)",
                `fault | ${unread} (cut, of 5000 characters)`]);
        // What bounds the walk is that it stops at the cut, which no
        // case saw without a clock: lines stood in count what is asked
        // of each, and sixty of eighty are asked for twenty-five.
        let asked = 0;
        const stood = () => ({
            length: 80,
            slice: (from, to) => {
                asked += 1;
                return "z".repeat(80).slice(from, to);
            }
        });
        AwayMark.faulted(Array.from({ length: 60 }, stood), [], false);
        Expect.same("a fault's lines are made plain only as far as the two thousand reach",
            asked, 25);
        // The journal's line for a door that said nothing ended at its
        // colon, for a press said back as for one refused (a council,
        // 2026-12-13).
        const written = (code, kind, line, unsaid) => {
            const one = AwayMark.written(code, { kind, line, unsaid });
            return `${one.warns} | ${one.text}`;
        };
        const ended = "launcher: the press to say he's back ended";
        const wordless = "its last lines hold no character a line says";
        Expect.same("what the journal says of a press never ends at the colon after its "
            + "exit: a door that said no line is said so, one whose last lines say nothing "
            + "is told apart from it, and a fault is said as one",
            [written(0, "back", "marked here"), written(0, "back", ""),
                written(20, "refused", ""), written(9, "fault", "x"),
                written(20, "refused", "", true), written(0, "back", "", true),
                written(20, "refused", "x", true)],
            ["false | launcher: said back at the desk: marked here",
                "false | launcher: said back at the desk: it said no line",
                `true | ${ended} 20: it said no line`, `true | ${ended} 9 by a fault: x`,
                `true | ${ended} 20: ${wordless}`,
                `false | launcher: said back at the desk: ${wordless}`, `true | ${ended} 20: x`]);
        // The door's every exit passes through say-back, and 69 is any
        // command's for what it needs not answering: read by the number
        // alone, a door that ended so had the row forget a door that
        // stood there (a council, 2026-12-13).
        const doorless = (code, err, signalled) => {
            const one = AwayMark.pressed(code, "", err, signalled);
            return `${one.kind} | ${one.doorless === true}`;
        };
        // say-back writes a second line under its name, before it runs the
        // door: that it couldn't mark someone at the keys. A door that
        // then ended 69 in silence left that line the last, and the row
        // forgot a door that stood there (a later council, that day).
        const unmarked = "say-back: couldn't mark someone at the keys (/run/user/1000/someone-at-"
            + "the-machine), so the door may say nobody is there";
        Expect.same("a press found no door to ask only where it ended 69 and the last line "
            + "stderr bore opens as say-back's line of a door that isn't there does, a tab "
            + "after its name or a space or two: the same exit under the door's name, under none, "
            + "under say-back's other line, with say-back's line not the last or its name "
            + "not first, or by a signal, is a fault, as it is under a line that opens as "
            + "that one does and goes on otherwise, and no other exit under that line "
            + "says so",
            [doorless(69, `${absent} for a press yet`), doorless(69, "pi-here: no node"),
                doorless(69, ""), doorless(69, `${absent}\nNode.js v22`),
                doorless(69, absent, true), doorless(20, absent), doorless("69", absent),
                doorless(69, `pi-here: it said ${absent}`), doorless(69, unmarked),
                doorless(69, "say-back: no door here"),
                doorless(69, "say-back:\tthis machine's pi has no door"),
                doorless(69, "say-back: this machine's pi has no doorbell"),
                doorless(69, "say-back: this machine's pi has a door"),
                doorless(69, "say-back:this machine's pi has no door"),
                doorless(69, "say-back:  this machine's pi has no door")],
            ["refused | true", "fault | false", "fault | false", "fault | false",
                "fault | false", "refused | false", "fault | false", "fault | false",
                "fault | false", "fault | false", "refused | true", "fault | false",
                "fault | false", "fault | false", "refused | true"]);
        // What the journal says of a 69 under say-back's other line was
        // held by no case, and it left out what the door said on stdout
        // (a later council, that day).
        const journalled = (out, err) =>
            AwayMark.written(69, AwayMark.pressed(69, out, err)).text;
        Expect.same("a 69 under say-back's other line is written as a fault with that line "
            + "whole, its name kept, and what the door said on stdout after it",
            [journalled("", unmarked), journalled("the door's reason", unmarked)],
            [`${ended} 69 by a fault: ${unmarked}`,
                `${ended} 69 by a fault: ${unmarked}; stdout: the door's reason`]);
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
            + "piece's own, all five, for one it leaves out, leaves empty or gives as no "
            + "words", [AwayMark.tells({ off: "Theirs.", unheard: "", press: 5 }),
                AwayMark.tells({ fault: "Their fault." }), AwayMark.tells({}),
                Object.keys(own).sort(), Object.keys(own).every(name => own[name].length > 20)],
            [Object.assign({}, own, { off: "Theirs." }),
                Object.assign({}, own, { fault: "Their fault." }), own,
                ["fault", "off", "press", "pressAlone", "unheard"], true]);
    }

    // His keys say him back by themselves (Joel, 2026-12-11: "we need to
    // have logic to auto-discover when i am back, and it can't be tied
    // simply to agentic use"). A mark said one night stood through most
    // of his first hour at the desk the next day, the bell held with it,
    // until he had typed to a session for ten minutes (2026-12-13). What
    // the shell keeps of his keys (Stillness.js) says since when they have
    // been back in use after ten minutes still; ten minutes on, with no
    // such stillness between, a key says him back over a mark said before
    // they came back. Keys in use from before he said it never do, since
    // saying he's away and typing on is no coming back.
    function awayKeys() {
        const minute = 60000;
        const said = Date.UTC(2026, 11, 13, 5, 25, 36);
        const came = Date.UTC(2026, 11, 13, 19, 19, 0);
        const here = { word: "here", since: came, stillFrom: said + 10 * minute };
        const hour = came + 60 * minute;
        // A tally of keys heard in minutes that lie so many (`ago`) before
        // `now`, and a key heard in each of the five up to `now` unless a
        // case says another tally.
        const minuteOf = at => Math.floor(at / minute);
        const keyedAgo = (since, now, ago) => ({ since,
            keyed: (ago ?? [4, 3, 2, 1, 0]).map(one => minuteOf(now) - one) });
        const back = (still, marked, now, tally) => AwayKeys.back(still,
            tally === undefined ? keyedAgo(still?.since, now) : tally, marked, now);
        Expect.same("keys back in use ten minutes after a stillness say him back over a "
            + "mark said before they came back, from the tenth minute on and not before",
            [back(here, said, came + 10 * minute - 1), back(here, said, came + 10 * minute),
                back(here, said, came + 300 * minute)], [0, came, came]);
        Expect.same("keys still, keys in use from before he said he's away or from as he "
            + "said it, and a coming back that bears no time say nothing of him back",
            [back({ word: "still", since: came, stillFrom: 0 }, said, came + 60 * minute),
                back({ word: "here", since: said - minute, stillFrom: said - 30 * minute }, said,
                    came),
                back({ word: "here", since: said, stillFrom: said - 30 * minute }, said, came),
                back({ word: "here", since: 0, stillFrom: 0 }, said, came)], [0, 0, 0, 0]);
        Expect.same("a mark that bears no time, a word of his keys that is none, and a time "
            + "that is none or is written as words say nothing of him back",
            [back(here, 0, came + 60 * minute), back(here, Number.NaN, came + 60 * minute),
                back(here, undefined, came + 60 * minute), back(null, said, came + 60 * minute),
                back(undefined, said, came + 60 * minute), back({}, said, came + 60 * minute),
                back({ word: "here", since: "soon" }, said, came + 60 * minute),
                back(here, said, Number.NaN), back(here, said, undefined),
                back(here, String(said), came + 60 * minute),
                back({ word: "here", since: String(came) }, said, came + 60 * minute),
                back(here, said, String(came + 60 * minute))],
            [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        // A shell that found no line kept says him here from its start
        // with no stillness beside it. It was taken for a coming back
        // whenever it came after the mark, so a machine started again
        // five minutes after he said he's away, and ten more minutes of
        // finishing up, took the mark off as he left (a council,
        // 2026-12-14). A stillness the shell saw needs no such wait.
        const started = at => ({ word: "here", since: at, stillFrom: 0 });
        const soon = said + 10 * minute - 1;
        Expect.same("a start that found no line kept is a coming back only where it came "
            + "ten minutes or more after the mark, a coming back with a stillness seen "
            + "beside it from any time after the mark, and one that says no stillness at "
            + "all as a start does",
            [back(started(soon), said, soon + 60 * minute),
                back(started(soon + 1), said, soon + 60 * minute),
                back({ word: "here", since: said + 1, stillFrom: said - minute }, said, hour),
                back({ word: "here", since: soon }, said, soon + 60 * minute),
                back({ word: "here", since: soon + 1 }, said, soon + 60 * minute)],
            [0, soon + 1, said + 1, 0, soon + 1]);
        // "Here since" ten minutes old is no ten minutes of keys: one touch
        // after a stillness, one inside ten minutes of it and one past the
        // tenth minute made it, so a mouse nudged three times in a night
        // took the mark off, and every bell rang until morning (HBZALA,
        // 2026-12-13). So a key must have come in five minutes, which hands
        // at the keys give and a nudge doesn't. How the five must lie is
        // the next case's.
        Expect.same("keys heard in fewer than five minutes up to this one, or heard only "
            + "of another coming back or of none, say nothing of him back",
            [back(here, said, hour, keyedAgo(came, hour, [3, 2, 1, 0])),
                back(here, said, hour, keyedAgo(came, hour, [3, 2, 1, 0, -1])),
                back(here, said, hour, keyedAgo(came - minute, hour)),
                back(here, said, hour, { since: came, keyed: 5 }),
                back(here, said, hour, { since: came, minutes: 5, last: 0 }),
                back(here, said, hour, null), back(here, said, hour, {})],
            [0, 0, 0, 0, 0, 0, 0]);
        // Counted over all the minutes since they came back, six touches
        // nine minutes apart gave five, and so did five minutes of his
        // own keys with one stray touch ten minutes after he left (a
        // council, 2026-12-13).
        // The key that asks is itself one of the five, so five minutes of
        // his own keys and one stray touch five or six minutes after he
        // left still took the mark off (a council, 2026-12-14). Asked for
        // one more key in the two minutes before the newest, two touches
        // a minute or two apart did the same, six or seven minutes after
        // three of his own (the council on that). So the five newest
        // minutes with a key in them must follow one another, each within
        // two of the next, and the newest be this minute or, as a tick
        // counts, the last. Minutes older than those five weigh nothing.
        Expect.same("keys say him back only where the five newest minutes with a key in "
            + "them follow one another, each within two of the next, and the newest is "
            + "this minute or the one before",
            [back(here, said, hour, keyedAgo(came, hour, [9, 8, 7, 6, 5, 0])),
                back(here, said, hour, keyedAgo(came, hour, [9, 8, 7, 6, 3, 0])),
                back(here, said, hour, keyedAgo(came, hour, [9, 8, 7, 6, 2, 0])),
                back(here, said, hour, keyedAgo(came, hour, [9, 8, 7, 6, 1, 0])),
                back(here, said, hour, keyedAgo(came, hour, [9, 8, 7, 1, 0])),
                back(here, said, hour, keyedAgo(came, hour, [9, 7, 5, 2, 0])),
                back(here, said, hour, keyedAgo(came, hour, [7, 6, 5, 3, 1])),
                back(here, said, hour, keyedAgo(came, hour, [9, 4, 3, 2, 1, 0])),
                back(here, said, hour, keyedAgo(came, hour, [5, 4, 3, 2, 1])),
                back(here, said, hour, keyedAgo(came, hour, [8, 7, 6, 5, 4, 1])),
                back(here, said, hour, keyedAgo(came, hour, [6, 5, 4, 3, 2])),
                back(here, said, hour, keyedAgo(came, hour, [8, 6, 4, 2, 0])),
                back(here, said, hour, keyedAgo(came, hour, [10, 6, 4, 2, 0])),
                back(here, said, hour, keyedAgo(came, hour, [45, 36, 27, 18, 9, 0])),
                back(here, said, hour, keyedAgo(came, hour, [15, 14, 13, 12, 11, 0]))],
            [0, 0, 0, 0, 0, 0, came, came, came, 0, 0, came, 0, 0, 0]);
        // A clock set back leaves the minutes kept reading nearer than
        // they were: eight minutes of his keys, the clock set back seven,
        // and one touch eight minutes after he left followed them as
        // the tenth minute (a council, 2026-12-14). So the tally is
        // dropped whole whenever the clock reads behind the last time it
        // was read at, by a millisecond as by an hour. A time that is
        // none drops it too: kept through one, as it was, the guard that
        // decides whether a tally stands was the one of this file that
        // didn't default shut (a council, 2026-12-14). One that is null
        // is held apart, since it compares as no time at all would not:
        // as 0, which every clock reads on from.
        const kept = keyedAgo(came, hour);
        Expect.same("a tally is kept while the clock reads on from the last time it was "
            + "read at, or the same, and is none once it reads behind it, or where "
            + "either time is none",
            [AwayKeys.clocked(kept, hour, hour + 1), AwayKeys.clocked(kept, hour, hour),
                AwayKeys.clocked(kept, 0, hour), AwayKeys.clocked(kept, hour, hour - 1),
                AwayKeys.clocked(kept, hour, hour - 60 * minute),
                AwayKeys.clocked(null, hour, hour + 1),
                AwayKeys.clocked(kept, hour, Number.NaN),
                AwayKeys.clocked(kept, Number.NaN, hour),
                AwayKeys.clocked(kept, undefined, hour),
                AwayKeys.clocked(kept, null, hour)],
            [kept, kept, kept, null, null, null, null, null, null, null]);
        // A tally dropped so was told to nobody, so a mark that stood
        // longer had no line saying why, where every other place his
        // keys are held back writes one (a council, 2026-12-14). Only
        // a tally that holds minutes is told of. The line promises no
        // count of minutes: it said five more were waited for, where a
        // clock set back an hour holds his keys off about an hour, the
        // coming back's own time staying under the old reading (a
        // council, 2026-12-14). A last reading that is words is held
        // apart: the two that are no number compare as behind nothing
        // whatever guards them, so no case told the guard from none.
        const behind = "launcher: the clock reads behind where it was last read, so the "
            + "minutes his keys were heard in count for nothing and are asked for anew, "
            + "the longer the further it was set back: Say You're Back takes the mark off";
        Expect.same("the journal is told where a tally that holds minutes is dropped for a "
            + "clock read behind, ending on what takes the mark off, and nothing where "
            + "the clock reads on, where either time is none and so reads behind "
            + "nothing, where no tally stands or where it holds no minute",
            [AwayKeys.behind(kept, hour, hour - 1), AwayKeys.behind(kept, hour, hour),
                AwayKeys.behind(kept, hour, Number.NaN), AwayKeys.behind(kept, hour, null),
                AwayKeys.behind(kept, undefined, hour), AwayKeys.behind(null, hour, hour - 1),
                AwayKeys.behind({ since: came, keyed: [] }, hour, hour - 1),
                AwayKeys.behind({ since: came }, hour, hour - 1),
                AwayKeys.behind(kept, String(hour), hour - 1)],
            [behind, "", "", "", "", "", "", "", ""]);
        // The line is for a tally that could have said him back: of the
        // coming back that stands, which came after the mark. Told of
        // any tally that held a minute, it said minutes were asked for
        // anew where keys in use from before the mark, or those of an
        // older coming back, were never going to count (a council,
        // 2026-12-14).
        const counting = (tally, still, marked) => AwayKeys.counting(tally, still, marked);
        Expect.same("a tally counts for the coming back that stands, where it is of that "
            + "one and that one came after the mark, and for none where it is of "
            + "another, where his keys came back before the mark or as it was said, "
            + "where they are still, where the mark bears no time or one that is none, "
            + "or where no tally or no word of his keys stands",
            [counting(kept, here, said), counting(keyedAgo(came - minute, hour), here, said),
                counting(kept, here, came + 1), counting(kept, here, came),
                counting(kept, { word: "still", since: came }, said), counting(kept, here, 0),
                counting(kept, here, Number.NaN), counting(null, here, said),
                counting(kept, null, said)],
            [came, 0, 0, 0, 0, 0, 0, 0, 0]);
        // And only while his keys may yet ask the door for it: one the
        // door answered waits on no minutes of theirs.
        Expect.same("his keys may yet ask the door for a coming back not asked for, or "
            + "for one left to ask again, and no more for one the door answered, or for "
            + "none",
            [AwayKeys.yet(came, 0, 0), AwayKeys.yet(came, came, hour),
                AwayKeys.yet(came, came, 0), AwayKeys.yet(0, came, hour)],
            [true, true, false, false]);
        const heard = (before, still, now) => AwayKeys.heard(before, still, now);
        const first = heard(null, here, came + minute);
        const second = heard(first, here, came + 2 * minute);
        const none = { since: 0, keyed: [] };
        // A minute after the one heard is one a clock since set back
        // left. Kept, it counted again with no key once the clock reached
        // it (a council, 2026-12-14).
        Expect.same("a key is counted once for the minute it comes in, from the first since "
            + "his keys came back, only the minutes of the last ten are kept and none "
            + "after the one heard, and all begin anew once they come back again",
            [first, heard(first, here, came + minute + 59999), second.keyed,
                heard(second, here, came + minute + 30000), heard(second, here, came).keyed,
                heard(second, here, came + 11 * minute).keyed,
                heard(second, here, came + 12 * minute).keyed,
                heard(second, { word: "here", since: came + 90 * minute }, came + 91 * minute)],
            [{ since: came, keyed: [minuteOf(came + minute)] }, first,
                [minuteOf(came + minute), minuteOf(came + 2 * minute)], first,
                [minuteOf(came)],
                [minuteOf(came + 2 * minute), minuteOf(came + 11 * minute)],
                [minuteOf(came + 12 * minute)],
                { since: came + 90 * minute, keyed: [minuteOf(came + 91 * minute)] }]);
        // Which minute a tick counts and whether a coming back asks again
        // stood in the piece, where only a door stood in and three waits
        // reached their edges (a council, 2026-12-14).
        const at = came + 10 * minute;
        Expect.same("a key come is counted at its own time, and a tick a second before "
            + "its own, only for keys in use by then",
            [AwayKeys.counts(false, at, at), AwayKeys.counts(undefined, 0, at),
                AwayKeys.counts(true, at - 1000, at), AwayKeys.counts(true, at - 999, at),
                AwayKeys.counts(true, 0, at)],
            [at, at, at - 1000, 0, at - 1000]);
        Expect.same("his keys ask the door once for each coming back, and again for the "
            + "same one only from the time it was left to, never where they don't say "
            + "him back",
            [AwayKeys.asks(came, 0, 0, at), AwayKeys.asks(came, came - minute, 0, at),
                AwayKeys.asks(came, came, 0, at), AwayKeys.asks(came, came, at + 1, at),
                AwayKeys.asks(came, came, at, at), AwayKeys.asks(0, 0, 0, at),
                AwayKeys.asks(0, came, at, at)],
            [true, true, false, false, true, false, false]);
        // What his keys tell the door beyond a press's words, which of the
        // door's ends lets a coming back ask again, and how long each ask
        // in a row that ended so leaves it: a mark said since came off
        // by keys back before it, the door's two later refusals read as
        // faults and were asked again, and a door broken for good was
        // asked each minute (a council, 2026-12-14).
        const became = (code, err) => AwayMark.pressed(code, "", err, false);
        const ends = [became(23, "pi-here: nobody is at the keys"),
            became(22, "pi-here: a mark said since stands"), became(20, "pi-here: nobody"),
            became(1, "Node.js v22"),
            became(69, "say-back: this machine's pi has no door for a press yet"),
            became(0, ""), became(21, "pi-here: a cloud machine")];
        const press = ["say-back", "door"];
        Expect.same("his keys' ask says a press's words and then the time of the mark "
            + "they were read over, whole milliseconds as digits alone, and changes "
            + "nothing of the press's own",
            [AwayKeys.over(press, 1797139536000.7), press, AwayKeys.over([], 5)],
            [["say-back", "door", "--marked", "1797139536000"], ["say-back", "door"],
                ["--marked", "5"]]);
        Expect.same("a door that found nobody at the keys, or a mark said since, is a "
            + "refusal whose line is the door's; and only a program that failed and a "
            + "door gone let the same coming back ask again",
            [ends.map(one => `${one.kind} | ${one.line}`).slice(0, 2),
                ends.map(one => AwayKeys.retries(one))],
            [["refused | nobody is at the keys", "refused | a mark said since stands"],
                [false, false, false, true, true, false, false]]);
        // A 2 the door says under its name is the door asked wrongly: a
        // fault of ours, and one that asking again doesn't change. Read
        // as any fault it was asked again by the same coming back, a
        // minute on and then later, for as long as he typed (a council,
        // 2026-12-14).
        const wrong = [became(2, "pi-here: that time is none this door knows"),
            became(2, "bash: no such option"), became(2, ""),
            AwayMark.pressed(2, "", "pi-here: asked wrongly", true),
            became(9, "pi-here: asked wrongly")];
        Expect.same("a 2 the door says under its name is a fault that lets the same coming "
            + "back ask no more; a 2 under no name of the door's, one a signal ended, or "
            + "another exit under its name is a program that failed, and may",
            wrong.map(one => `${one.kind} | ${AwayKeys.retries(one)}`),
            ["fault | false", "fault | true", "fault | true", "fault | true", "fault | true"]);
        Expect.same("the same coming back may ask again a minute after the minute its "
            + "ask ended in began, then two, four and so on, an hour at most, however "
            + "many ended so",
            [1, 2, 3, 6, 7, 8, 5000, 0].map(tries => AwayKeys.leftTo(at + 30, tries) - at),
            [minute, 2 * minute, 4 * minute, 32 * minute, 60 * minute, 60 * minute,
                60 * minute, minute]);
        // The time it is left runs from the start of the minute the ask
        // ended in. Run from the ask to the millisecond, a tick's ask
        // was asked again at the next tick only where that one was
        // handled no sooner in its minute, and a door slower to fail
        // than it was left was asked again the moment it ended (a
        // council, 2026-12-14).
        Expect.same("an ask that ended thirty milliseconds into a minute, or one short "
            + "of its end, is left to that minute's start and a minute on; one that "
            + "ended five minutes after it was asked, the second in a row, is left two "
            + "minutes from the minute it ended in, not from its ask",
            [AwayKeys.leftTo(at + 30, 1) - at, AwayKeys.leftTo(at + minute - 1, 1) - at,
                AwayKeys.leftTo(at + 5 * minute + 5, 2) - at],
            [minute, minute, 7 * minute]);
        // Another coming back starts the count of asks that ended so
        // anew, which only the order of the piece's cases held (a
        // council, 2026-12-14).
        Expect.same("the asks in a row that ended by a fault or a door gone are counted "
            + "on for the coming back last asked for, and from none for another",
            [AwayKeys.tried(3, came, came), AwayKeys.tried(3, came + minute, came),
                AwayKeys.tried(0, came, 0)],
            [3, 0, 0]);
        Expect.same("a key while his keys are said still, with a coming back that bears "
            + "no time, or at a time that is none is counted for no coming back",
            [heard(first, { word: "still", since: came, stillFrom: 0 }, came + minute),
                heard(first, { word: "here", since: 0, stillFrom: 0 }, came + minute),
                heard(first, null, came + minute), heard(first, here, Number.NaN)],
            [none, none, none, none]);
        // His keys' word is written apart from a press's, so the journal
        // tells which took a mark off, and a door that refused his keys is
        // never said as a press that he didn't make.
        const written = (code, kind, line) => {
            const one = AwayMark.written(code, { kind, line }, true);
            return `${one.warns} | ${one.text}`;
        };
        const ended = "launcher: saying he's back by his keys ended";
        Expect.same("what the journal says of his keys saying him back names them, and "
            + "never a press",
            [written(0, "back", "marked here"), written(0, "back", ""),
                written(20, "refused", "nobody is there"), written(9, "fault", "x")],
            ["false | launcher: said back by keys in use ten minutes: marked here",
                "false | launcher: said back by keys in use ten minutes: it said no line",
                `true | ${ended} 20: nobody is there`, `true | ${ended} 9 by a fault: x`]);
        // say-back says under its name that a door took no mark's time
        // and was asked as a press asks (../say-back.sh): the journal's
        // line for a mark taken off so read as one a weighed ask left,
        // so nothing told afterwards which it had been (a council,
        // 2026-12-14). The journal says it beside the exit, whatever the
        // door then answered.
        const bare = "say-back: this door takes no mark's time, so it is asked as a press asks";
        const noted = "(the door takes no mark's time, so it was asked as a press asks)";
        const barely = (code, out, err) => AwayMark.written(code,
            AwayMark.pressed(code, out, err, false), true, AwayKeys.bare(err)).text;
        Expect.same("the journal says his keys' ask was asked bare where say-back's line of "
            + "that stands on stderr, a tab after its name or a space or two, or under "
            + "a line say-back said before it, whatever "
            + "the door then answered, and never where it doesn't, under say-back's other "
            + "line, a line that opens otherwise, one whose word runs on past the "
            + "mark's time or one that only holds it",
            [barely(0, "pi-here: marked here", bare),
                barely(20, "", `${bare}\npi-here: nobody is there`),
                barely(1, "", `${bare}\nNode.js v22`),
                barely(0, "pi-here: marked here", bare.replace(": ", ":\t")),
                barely(0, "pi-here: marked here", bare.replace(": ", ":  ")),
                barely(0, "pi-here: marked here", `say-back: couldn't mark\n${bare}`),
                barely(0, "pi-here: marked here", "say-back: couldn't mark"),
                barely(0, "pi-here: marked here", "say-back: this door takes no marks"),
                barely(0, "pi-here: marked here", bare.replace("time,", "timetable,")),
                barely(0, "pi-here: marked here", `pi-here: it said ${bare}`),
                barely(0, "pi-here: marked here", undefined)],
            [`launcher: said back by keys in use ten minutes ${noted}: marked here`,
                `${ended} 20 ${noted}: nobody is there`,
                `${ended} 1 by a fault ${noted}: ${bare} | Node.js v22`,
                `launcher: said back by keys in use ten minutes ${noted}: marked here`,
                `launcher: said back by keys in use ten minutes ${noted}: marked here`,
                `launcher: said back by keys in use ten minutes ${noted}: marked here`,
                "launcher: said back by keys in use ten minutes: marked here",
                "launcher: said back by keys in use ten minutes: marked here",
                "launcher: said back by keys in use ten minutes: marked here",
                "launcher: said back by keys in use ten minutes: marked here",
                "launcher: said back by keys in use ten minutes: marked here"]);
    }

    function cases() {
        awayLines();
        awayPress();
        awayTells();
        awayKeys();
    }
}

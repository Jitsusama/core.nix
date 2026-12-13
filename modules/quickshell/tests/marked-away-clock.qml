// Builds the Marked Away piece (modules/quickshell/pieces/MarkedAway.qml)
// through Quickshell itself, as tests/marked-away.qml does, for what it
// reads a mark's time against: its clock's minute, and the time as its
// line is made. A mark just said, lighting the piece anew, is dated, and
// the clock then reads its minute's start and runs while the piece is
// lit and only then. No case can set the clock, so the rest stand a
// reading in beside it, which the piece reads in the clock's place and
// can't be cut from the clock by: over the time a line is made as
// shipped, a mark a second old is dated though the reading stands an
// hour old; and with that time stood in too, a mark inside the
// allowance of the time its line is made is dated however old the
// clock's minute; the line is made again as the clock's reading moves,
// this morning's mark said as yesterday's once the clock reads tomorrow;
// and the side and why a day can't be said come from one asking of the
// time, held over a time that steps two minutes each time it is asked.
// That Quickshell's clock ticks at the minute is read, not run. It exits
// 0 once every case holds, and otherwise 1, saying which didn't.
import qs
import Quickshell
import QtQuick
import "Expect.js" as Expect
import "pieces"
import "When.js" as When

ShellRoot {
    id: root

    MarkedAway {
        id: piece
    }

    // Nine in the morning of a day the cases name, in the machine's own
    // zone, so what is said of it is the same wherever the case runs.
    readonly property real nine: new Date(2026, 11, 12, 9, 0).getTime()
    readonly property var days: ({
        yesterday: "yesterday",
        date: (date, format) => Qt.formatDate(date, format)
    })

    // The piece as shipped: its clock read, and the time a line is made
    // its own. Each case that needs it so asks, and each that stands one
    // in sets what it needs, so none leans on the one before it. Both
    // are kept as the piece was made with them: with no reading written
    // here as stood in, a piece shipped with one stood in held every
    // case (a hand fault, 2026-12-13).
    property var shipped: null
    function unstood() {
        piece.stoodAt = root.shipped.stoodAt;
        piece.madeAt = root.shipped.madeAt;
    }

    // The mark stood in, and the row's side of it.
    function lit(away, since) {
        Sessions.markedAway = away;
        Sessions.markedSince = since;
        return piece.value;
    }

    // A mark said a second ago that lights the piece anew, as a mark
    // does on a desktop, where the piece has stood unlit for hours: its
    // clock is read as it is lit. That reading is the minute's start, the
    // grain the piece's clock is set to, and no time of the shell's own
    // taken as the piece was made (a council, 2026-12-12). Its side is
    // read at a time taken before the piece was asked or at now, after
    // it: the piece reads its line between the two, so a day that turns
    // there fails nothing.
    function fresh() {
        unstood();
        lit(false, 0);
        const before = Date.now();
        const said = lit(true, before - 1000);
        const sides = [before, Date.now()].map(now =>
            `since ${When.moment(before - 1000, now, root.days)}`);
        const starts = [before, Date.now()].map(now => now - now % 60000);
        const read = piece.readAt;
        const ran = piece.ticking;
        lit(false, 0);
        Expect.same("a mark just said that lights the piece is dated, and the piece's "
            + "clock reads its minute's start and runs while the piece is lit and only then",
            [sides.includes(said) ? "dated" : said,
                starts.includes(read) ? "the minute's start" : read, ran, piece.active,
                piece.ticking], ["dated", "the minute's start", true, false, false]);
    }

    // The time a line is made, as shipped, was run by no case once the
    // cases below stood it in: made the clock's reading, or no time at
    // all, every case held, and a mark said before a late tick said only
    // "on" again (a council, 2026-12-13). The clock's reading is stood an
    // hour old, as a clock's that hasn't ticked since, so a mark said a
    // second ago is an hour ahead of it and dated only by the time its
    // line is made, at any second of the minute.
    function late() {
        unstood();
        lit(false, 0);
        const before = Date.now();
        piece.stoodAt = before - 3600000;
        const said = lit(true, before - 1000);
        const sides = [before, Date.now()].map(now =>
            `since ${When.moment(before - 1000, now, root.days)}`);
        Expect.same("a mark said a second ago is dated by the time its line is made, as the "
            + "piece ships it, and bears no reason, though the clock's reading stands an "
            + "hour old", [sides.includes(said) ? "dated" : said, piece.undated],
            ["dated", ""]);
    }

    // A mark stamped under a minute ahead of the time its line is made,
    // and more than a minute ahead of the clock's minute: read against
    // the minute alone it said only "on", with a reason for the journal
    // (a council, 2026-12-12). The case that first held it stamped the
    // mark by the time of day it ran at, and so could not fail in the
    // first second of a minute (a council, 2026-12-13); both readings are
    // stood in for here, so it holds the same whenever it runs.
    function ahead() {
        piece.stoodAt = root.nine;
        piece.madeAt = () => root.nine + 30000;
        Expect.same("a mark under a minute ahead of the time its line is made is dated, "
            + "though more than a minute ahead of the clock's minute, and bears no reason "
            + "for the journal", [lit(true, root.nine + 89000), piece.undated],
            ["since 09:00", ""]);
    }

    // The clock's reading is what makes the line again at the tick, and
    // on a desktop that is all it does: the time the line is made is the
    // later one but for a clock stepped back. With it taken out of the
    // line every case held, and last night's mark read "since 22:10" all
    // the next day (a council, 2026-12-13).
    function ticks() {
        piece.stoodAt = root.nine;
        piece.madeAt = () => root.nine + 30000;
        const today = lit(true, root.nine - 300000);
        piece.stoodAt = root.nine + 86400000;
        Expect.same("the line is made again as the clock's reading moves, and read against "
            + "it where it is the later: this morning's mark is yesterday's once the clock "
            + "reads tomorrow", [today, piece.value], ["since 08:55", "since yesterday 08:55"]);
    }

    // The side and why a day can't be said were once worked out apart,
    // each from an asking of its own, so a row could say "on" with no
    // reason written (a council, 2026-12-12), and no case failed where
    // they were put apart again (a council, 2026-12-13). The time stood
    // in steps two minutes each time it is asked, and each mark is a
    // minute and a half past the next asking: one asking says "on" with
    // a reason, and a second, for either, would say the day or no reason.
    function apart() {
        let asked = 0;
        piece.stoodAt = root.nine;
        piece.madeAt = () => root.nine + 120000 * asked++;
        const marks = [1, 2, 3].map(() =>
            [lit(true, root.nine + 120000 * asked + 90000), piece.undated !== ""]);
        Expect.same("a mark's side and why its day can't be said come from one asking of "
            + "the time, over a time that moves on between askings: only on, with a reason, "
            + "for each of three marks", marks, [["on", true], ["on", true], ["on", true]]);
    }

    function cases() {
        ahead();
        late();
        ticks();
        fresh();
        apart();
        unstood();
        lit(false, 0);
    }

    // Quickshell hears an exit only once its shell is made, so the cases
    // wait for the event loop.
    Component.onCompleted: {
        PiSource.markKind = { state: "answering", answeredThisWatch: true };
        root.shipped = { stoodAt: piece.stoodAt, madeAt: piece.madeAt };
        Qt.callLater(() => Expect.run(root.cases));
    }
}

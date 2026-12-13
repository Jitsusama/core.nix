// What Now's own pieces say in their drawers, run in Qt's own JavaScript
// engine, the one the shell runs it in. The `a-piece-says-all-it-knows`
// check copies pieces/Drawers.js, with the launcher/Program.js it reads,
// beside this file and runs `qml -platform offscreen piece-drawers.qml`
// over what the disk guards, Notices, lag-watch, niri, the recorder,
// Quiet and the mark of away say, shaped as each piece hands it over, and
// holds what the Marked Away piece says at its side, and of a press on
// its row (pieces/AwayMark.js).
import QtQuick
import "pieces/AwayMark.js" as AwayMark
import "pieces/Drawers.js" as Drawers

QtObject {
    // A test that throws ends as a failure, rather than leaving qml running.
    Component.onCompleted: {
        try {
            run();
        } catch (error) {
            console.warn(`the test threw: ${error}`);
            Qt.exit(1);
        }
    }

    // Each fact named by its id, so a fact's order is read off.
    function named(id) {
        return `[${id}]`;
    }

    // A drawer's facts, each as its name and value, to compare at once.
    function said(drawer) {
        return drawer.facts.map(fact => `${fact.label} ${fact.value}`);
    }

    property var failures: []
    property int asked: 0

    function expect(what, got, wanted) {
        asked += 1;
        if (JSON.stringify(got) !== JSON.stringify(wanted))
            failures.push(`${what}: got ${JSON.stringify(got)}, wanted ${JSON.stringify(wanted)}`);
    }

    function disks() {
        const told = {
            now: 1000,
            named,
            said: {
                eyebrow: "on this machine \u00b7 disk",
                hourly: "{amount} an hour",
                grew: "{path} +{amount}",
                cleared: "{amount} from {path} at {time}"
            },
            shown: bytes => `${bytes} B`,
            duration: seconds => `${seconds} s`,
            within: path => path.replace("/home/joel", "~"),
            time: at => `@${at}`
        };
        const worst = {
            path: "/home",
            free: 40,
            size: 500,
            full_at: 4600,
            fill_per_hour: 12,
            says: "Nix's cache is filling it."
        };
        const holders = [
            { path: "/home/joel/src", grew: { bytes: 5 } },
            { path: "/home/joel/.cache/nix", grew: { bytes: 90 } },
            { path: "/home/joel/.local/share", grew: { bytes: 30 } },
            { path: "/home/joel/Music", grew: { bytes: 0 } },
            { path: "/home/joel/Videos", grew: { bytes: 2 } }
        ];
        const cleared = [{ at: 900, path: "/home/joel/.cache/nix", bytes: 70 }];
        const drawer = Drawers.disk({ worst, holders, cleared }, told);
        expect("a disk is named by its path, says what moves first, its room left to the row",
            [drawer.title, drawer.eyebrow].concat(said(drawer), drawer.body), [
                "/home", "on this machine \u00b7 disk",
                "[machine:disk:full-in] 3600 s",
                "[on:disk:filling] 12 B an hour",
                "[on:disk:growing] ~/.cache/nix +90 B \u00b7 ~/.local/share +30 B \u00b7 "
                    + "~/src +5 B",
                "[machine:disk:size] 500 B",
                "[on:disk:cleared] 70 B from ~/.cache/nix at @900",
                "Nix's cache is filling it."
            ]);
        expect("each holder growing is an item the drawer wraps between, its path apart",
            drawer.facts[2].valueItems.slice(0, 2), [
                { said: "~/.cache/nix +90 B", path: "~/.cache/nix" },
                { said: "~/.local/share +30 B", path: "~/.local/share" }
            ]);
        const steady = Drawers.disk({
            worst: { path: "/", free: 7, total: 9, full_at: 600, fill_per_hour: -3 },
            holders: [{ path: "/nix", grew: { bytes: 0 } }]
        }, told);
        expect("a disk emptying, full in the past or growing nowhere says none of it",
            said(steady), ["[machine:disk:size] 9 B"]);
        expect("no disk the guards name, no drawer", Drawers.disk({ worst: null }, told), null);
    }

    function waiting() {
        const drawer = Drawers.notices([
            { app: "Slack", at: 5 },
            { app: "Calendar", at: 4 },
            { app: "Slack", at: 3 },
            { app: "Slack", at: 1 }
        ], { eyebrow: "on this desktop \u00b7 notices" });
        expect("each sender is a fact with its count, the last to send first, the total unsaid",
            [drawer.eyebrow].concat(said(drawer)),
            ["on this desktop \u00b7 notices", "Slack 3", "Calendar 1"]);
    }

    function lagged() {
        const told = {
            named,
            said: {
                eyebrow: "on this machine \u00b7 lag",
                over: "{share} of the last {seconds} s",
                "stall:cpu": "processor",
                "stall:memory": "memory",
                "stall:io": "disk"
            },
            tells: {
                desktop: "The desktop waited on {what}.",
                programs: "Programs waited on {what}."
            }
        };
        const window = {
            seconds: 10.02,
            stalls: {
                session: { cpu_some: 0, memory_some: 12.345, io_some: 3 },
                app: { cpu_some: 41.06, memory_some: 0.5, io_some: 100 },
                jobs: { cpu_some: 0.04, memory_some: 0, io_some: 0 }
            },
            memory: { session: { swap_mib: 1024 }, app: { swap_mib: 120 } },
            worst: "memory",
            who: "apps",
            trouble: ["apps stalled on memory 0.20% of the time"]
        };
        const drawer = Drawers.lag(window, "memory", told);
        expect("lag says how long the most any slice waited, of what window, each slice's"
            + " stalls to three figures, too little to say giving way, the swap, then who"
            + " waited on what in our own sentence",
            [drawer.eyebrow].concat(said(drawer), drawer.body), [
                "on this machine \u00b7 lag",
                "[on:lag:waited] 12.3% of the last 10 s",
                "[on:lag:session] memory 12.3% \u00b7 disk 3.00%",
                "[on:lag:app] processor 41.1% \u00b7 memory 0.500% \u00b7 disk 100%",
                "[on:lag:swap] 1.20\u00a0GB",
                "Programs waited on memory."
            ]);
        expect("the desktop waiting says so", Drawers.lag(Object.assign({}, window,
            { who: "desktop" }), "memory", told).body, "The desktop waited on memory.");
        const days = { day: "a day", days: "{count} days" };
        expect("how long is said in its two largest units to the minute, never as a clock",
            [21_420, 2_400, 7_200, 30, 86_400, 3 * 86_400].map(seconds => Drawers.span(seconds,
                days)), ["5 h 57 min", "40 min", "2 h", "1 min", "a day", "3 days"]);
        expect("nothing waiting long and no swap says only the slices lag-watch watched",
            said(Drawers.lag({ stalls: { build: { cpu_some: 1, memory_some: 2, io_some: 0 } } },
                "", told)),
            ["[on:lag:build] processor 1.00% \u00b7 memory 2.00%"]);
    }

    function shared() {
        const told = {
            named,
            held: true,
            said: {
                eyebrow: "on this desktop \u00b7 screen share",
                several: "{count} things",
                held: "held",
                shown: "still show",
                window: "window",
                screen: "screen"
            }
        };
        const window = Drawers.sharing([{ target: { Window: { id: 4 } }, stream_id: 61 }],
            ["Pull request #12"], told);
        expect("one share is its title, then the notices, its kind and its stream, last",
            [window.eyebrow, window.title].concat(said(window)), [
                "on this desktop \u00b7 screen share", "Pull request #12",
                "[on:sharing:notices] held", "[on:sharing:kind] window",
                "[on:sharing:stream] 61"
            ]);
        expect("the stream is an identifier", window.facts[2].identifies, true);
        const screen = Drawers.sharing([{ target: { Output: { name: "eDP-1" } } }],
            ["the whole screen"], Object.assign({}, told, { held: false }));
        expect("the whole screen, its notices showing, with no stream yet, says no stream",
            [screen.title].concat(said(screen)),
            ["the whole screen", "[on:sharing:notices] still show", "[on:sharing:kind] screen"]);
        const several = Drawers.sharing([{ target: {} }, { target: {} }],
            ["the whole screen", "Notes"], told);
        expect("several shares say how many, then each",
            [several.title].concat(said(several)),
            ["2 things", "[on:sharing:what] the whole screen", "[on:sharing:what] Notes"]);
    }

    function recorded() {
        const drawer = Drawers.recording("3:41", "a window", {
            named,
            said: { eyebrow: "in {where} \u00b7 recording" },
            where: "~/Videos/Recordings"
        });
        expect("a recording is where it lands, then how long and what it shows",
            [drawer.eyebrow].concat(said(drawer)), [
                "in ~/Videos/Recordings \u00b7 recording", "[capture:length] 3:41",
                "[on:recording:showing] a window"
            ]);
    }

    function quieted() {
        const told = {
            named,
            said: {
                eyebrow: "on this desktop \u00b7 do not disturb",
                one: "1 notice",
                many: "{count} notices"
            },
            tells: {
                kept: "Turned on by hand.",
                shared: "On while the screen is shared.",
                unheard: "On until the desktop hears whom the screen is shown to.",
                off: "New notices wait in the notices list rather than showing."
            }
        };
        told.said.until = "until {time}";
        told.said.sharing = "comes on by itself";
        told.said.unshared = "stays off";
        const kept = Drawers.quiet({ since: "13:05", held: 1, kept: true }, told);
        expect("do not disturb says since when and what it held, why last, never until when",
            [kept.eyebrow].concat(said(kept), kept.body), [
                "on this desktop \u00b7 do not disturb", "[on:quiet:since] 13:05",
                "[on:quiet:held] 1 notice", "Turned on by hand."
            ]);
        const sharing = Drawers.quiet({ since: "", held: 4, kept: false }, told);
        expect("on for a share, with no start known, says what it held and why",
            said(sharing).concat(sharing.body),
            ["[on:quiet:held] 4 notices", "On while the screen is shared."]);
        const unheard = Drawers.quiet({ since: "", held: 0, kept: false, unheard: true }, told);
        expect("on before niri said who sees the screen, it says it waits to hear",
            unheard.body, "On until the desktop hears whom the screen is shown to.");
        // Off, Desktop's row says what Return would do and until when, and whether a
        // share turns it on, so it says more than its line (Joel, 2026-11-11: every row
        // has a drawer).
        const off = Drawers.quiet({ off: true, hour: "14:05", whileSharing: true }, told);
        expect("off, it says until when Return holds them, what a share does, and what it does",
            [off.eyebrow].concat(said(off), off.body), [
                "on this desktop \u00b7 do not disturb", "[session:quiet:60] until 14:05",
                "[on:quiet:sharing] comes on by itself",
                "New notices wait in the notices list rather than showing."
            ]);
        const unshared = Drawers.quiet({ off: true, hour: "14:05", whileSharing: false }, told);
        expect("off, with a share left to Joel, it says a share leaves it off",
            said(unshared), ["[session:quiet:60] until 14:05", "[on:quiet:sharing] stays off"]);
    }

    // Marked away holds the bell and the knock, which its row's note
    // says, so its drawer says the whole day it has stood since, which
    // its line has no room for, and how the mark comes off: a line in
    // Now gives more than itself (Joel, 2026-11-15). Where the node that
    // says the mark isn't answering, that comes first, since the mark
    // may have come off since it was read.
    function markedAway() {
        const told = {
            named,
            said: { eyebrow: "on this desktop \u00b7 marked away" },
            tells: { off: "Say you're back to take it off.", unheard: "The node is quiet." }
        };
        const marked = Drawers.away({ since: "Friday 11 December, 22:10", unheard: false }, told);
        expect("marked away says the day it has stood since, then how it comes off",
            [marked.eyebrow].concat(said(marked), marked.body), [
                "on this desktop \u00b7 marked away",
                "[on:away:since] Friday 11 December, 22:10", "Say you're back to take it off."
            ]);
        const undated = Drawers.away({ since: "", unheard: true }, told);
        expect("a mark with no time, its node not answering, says that and how it comes off",
            said(undated).concat(undated.body),
            ["The node is quiet. Say you're back to take it off."]);
        // With no sentence of its own the drawer of a mark whose node
        // hadn't answered said nothing, and so vouched for a mark that
        // may have come off (a council, 2026-12-12).
        const wordless = Drawers.away({ since: "", unheard: true },
            { named, said: {}, tells: AwayMark.tells(undefined) });
        expect("over a vocabulary with no sentence for it the drawer says the piece's own, "
            + "first that the node hasn't answered", said(wordless).concat(wordless.body),
            ["This machine's node hasn't answered, so the mark is as it was last read and "
                + "may have come off since. The usual way to take the mark off is to tell a "
                + "session on this machine you're back."]);
    }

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
        expect("marked away says since when by how long ago it was, and the whole day beside",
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
        expect("a mark's time a moment ahead across midnight is said as now, one read "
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
        expect("why a mark's day can't be said is none where it can, that it bears no time "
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
        expect("a line bears why it says only on, and none where it says the day; and a "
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
    // one became before what the mark holds; and the drawer says the
    // door's own line where it refused, which names the other way back.
    function awayPress() {
        const pressed = (code, out, err) => {
            const one = AwayMark.pressed(code, out, err);
            return `${one.kind} | ${one.line}`;
        };
        expect("what a press became is read from the door's exit, and its line is the last "
            + "the door said on its own stream, without the program's name, on one line and cut",
            [pressed(0, "pi-here: marked here at 2026\n", "say-back: couldn't mark"),
                pressed(20, "out", "say-back: couldn't mark\npi-here: nothing was marked\n\n"),
                pressed(21, "", "pi-here: this is a cloud machine"),
                pressed(20, "say-back: only here", ""), pressed(0, "", "pi-here: marked"),
                pressed(20, "", "pi-here: a\tb\u0007c"), pressed(69, "", "say-back: no door"),
                pressed(20, "", `pi-here: ${"x".repeat(600)}`).length], [
                "back | marked here at 2026", "refused | nothing was marked",
                "never | this is a cloud machine", "refused | only here", "back | marked",
                "refused | a b c", "refused | no door", 490]);
        expect("an older door's 1 and 3 are its word only where stderr's last line bears its "
            + "name; any other exit is a fault, whose line is all stderr bore, names kept, "
            + "or all stdout did, and cut with its whole length said",
            [pressed(1, "", "say-back: couldn't mark\npi-here: an older door refused"),
                pressed(3, "out", "pi-here: an older door's cloud"),
                pressed(1, "pi-here: on stdout", "SyntaxError: stood\tin\n\nNode.js v22\n"),
                pressed(3, "", ""), pressed(1, "", "pi-here: first\nsay-back: last"),
                pressed(1, undefined, undefined),
                pressed(2, "out", "pi-here: back takes nothing"),
                pressed(64, "", "say-back needs the door's path\n  try  say-back --help"),
                pressed(127, "only stdout\nsaid this", ""), pressed("constructor", "", "x"),
                pressed(9, "", "y".repeat(2400)).slice(2004)], [
                "refused | an older door refused", "never | an older door's cloud",
                "fault | SyntaxError: stood in | Node.js v22", "fault | ",
                "fault | pi-here: first | say-back: last", "fault | ",
                "fault | pi-here: back takes nothing",
                "fault | say-back needs the door's path | try  say-back --help",
                "fault | only stdout | said this", "fault | x", "yyyy (cut, of 2400 characters)"]);
        const words = {
            holds: "holds", soundless: "soundless", asking: "asking", told: "told",
            refused: "refused"
        };
        const note = (press, knocks, said) => AwayMark.note(press, said ?? words, knocks);
        const unsounded = "no bell rings, and this machine has no knock sound set, so not even "
            + "your safe word knocks";
        const became = kind => ({ asking: false, kind });
        expect("the row's note says a press being asked, then what it became, and otherwise "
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
        awayPressDrawn();
    }

    function awayPressDrawn() {
        const told = {
            named,
            said: { eyebrow: "on this desktop \u00b7 marked away" },
            tells: {
                off: "Tell a session.", unheard: "The node is quiet.",
                press: "Say You're Back takes it off.", fault: "The launcher asked wrongly."
            }
        };
        const body = state => Drawers.away(Object.assign({ since: "", unheard: false }, state),
            told).body;
        expect("a mark whose press is offered says the press takes it off, and one with none "
            + "the usual way",
            [body({ offered: true }), body({ offered: false }), body({})],
            ["Say You're Back takes it off.", "Tell a session.", "Tell a session."]);
        const refused = { kind: "refused", line: "nothing was marked: nobody is there" };
        expect("a press refused says the door's line as a sentence where how it comes off "
            + "stood, after the node's; a door that said nothing leaves the usual way; a "
            + "fault says it is the launcher's, then the usual way; and a press that said he "
            + "is back says no way more",
            [body({ offered: true, press: refused }),
                body({ unheard: true, press: { kind: "never", line: "this is a cloud machine." } }),
                body({ offered: true, press: { kind: "refused", line: "" } }),
                body({ offered: true, press: { kind: "fault", line: "Node.js v22" } }),
                body({ offered: false, press: { kind: "back", line: "marked here" } })], [
                "Nothing was marked: nobody is there.",
                "The node is quiet. This is a cloud machine.", "Tell a session.",
                "The launcher asked wrongly. Tell a session.", ""
            ]);
    }

    function run() {
        disks();
        waiting();
        lagged();
        shared();
        recorded();
        quieted();
        markedAway();
        awayLines();
        awayPress();

        // Said as warnings, since Qt keeps ordinary logging quiet.
        for (const failure of failures)
            console.warn(failure);
        console.warn(failures.length > 0 ? `${failures.length} went wrong of ${asked}`
            : `all ${asked} held`);
        Qt.exit(failures.length > 0 ? 1 : 0);
    }
}

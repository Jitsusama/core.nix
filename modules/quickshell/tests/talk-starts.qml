// A line of Super+S's that begins a start, run in Qt's own JavaScript engine, the one the
// shell runs it in: which lines begin one and which go to the void as they always did,
// the place one starts at, how it stands as Agents says it, what the void is told of it,
// and how it shows under the line while it starts. The
// `the-talk-line-says-what-became-of-its-words` check copies modules/quickshell/TalkStarts.js,
// the TalkLine.js the last cases read it through and tests/lib/Expect.js beside this file and
// runs `qml -platform offscreen talk-starts.qml` after talk-thread.qml.
import QtQuick
import "Expect.js" as Expect
import "TalkLine.js" as Said
import "TalkStarts.js" as Starts

QtObject {
    Component.onCompleted: Expect.run(() => {
        // Joel's own line of 9 December, and the ways one is begun: only how it begins is read.
        const begun = ["startup a cell to holistically review this change",
            "start a cell to review the launcher", "Start a session on the net page",
            "please spin up a cloud cell to look at the gate", "start up a cell: tidy the rows",
            "sprout a cell for this", "spawn two cells, one for each", "START-UP a new cell",
            "  start   a\tcell  now", "start a fresh cloud pi session for it",
            "start 3 cells", "start 12 cells", "start me another cell",
            "start a cell: is the gate red?", "start a cell to ask: why is the gate red?"];
        Expect.same("a line that begins by starting a cell or a session begins a start",
            begun.filter(line => !Starts.begins(line)), []);
        // Any other line goes to the void as it always did: one that only mentions a cell,
        // one whose cell comes too late, a verb that only looks like one, a polite word twice.
        const voids = ["is this the right fix for the cut title?", "the cell you started is stuck",
            "why did the start of that cell fail", "start the review of the launcher",
            "start a really very thorough and long cell", "restart a cell", "starting a cell",
            "can you start a cell", "please please start a cell", "start", "", "   ",
            "spin a cell up", "started a cell yesterday", "cell start", "start upcell"];
        // A line that names a cell or a session among its first words for another reason
        // is the void's too, each of these started as a cloud cell of his own before: one
        // that forbids, one about a session there already, one that asks.
        const turned = ["start no cells until I say so", "start by reviewing the cell layout",
            "start with session TERN02: ask it why it stalled", "start the session over",
            "start a cell? or wait", "spawn nothing, the cells are fine",
            "please start without a session", "start 300 cells",
            // A count of none forbids, and a question asks however its mark is set:
            // rounded by more, standing alone, or ending a line that is only its beginning.
            "start 0 cells until I say so", "start 00 cells", "start a cell ?",
            "start a cell ? or wait for the gate to end", "start a cell?!", "start a cell?\"",
            "start a cell now?", "start a cell for this?", "please start a session (now)?"];
        Expect.same("a line whose start verb turns elsewhere before its cell is the void's",
            turned.filter(line => Starts.begins(line)), []);
        Expect.same("a line that doesn't begin by starting one is the void's",
            voids.filter(line => Starts.begins(line)), []);
        Expect.same("nothing typed, or no words at all, begins nothing",
            [Starts.begins(undefined), Starts.begins(null), Starts.begins(7)],
            [false, false, false]);

        // The place it starts at: where the session it's said over works, by the deepest
        // place holding its folder, else the one its repository names; else the place of
        // his last start from Start New Work; else none.
        const wheres = [{ folder: "/home/j/src/core.nix", name: "core.nix", start: "core.nix" },
            { folder: "/home/j/world", name: "world", start: "world" },
            { folder: "/home/j/world/areas/reef", name: "reef", start: "//areas/reef" },
            { folder: "/home/j/src/tidepool", name: "tidepool", start: "tidepool" }];
        const made = [
            { key: "verb:agents:start-new-work:cloud:/home/j/src/tidepool", words: "a" },
            { key: "verb:agents:start-new-work:link", words: "b" },
            { key: "verb:agents:start-new-work:in:/home/j/gone", words: "c" }];
        const at = (session, starts) => Starts.placeOf(session, starts, wheres);
        Expect.same("a start said over a pi session begins where that session works",
            [at({ cwd: "/home/j/src/core.nix" }, made),
                at({ cwd: "/home/j/world/areas/reef/src" }, made),
                at({ cwd: "/home/j/world/tools" }, made),
                at({ cwd: "/home/j/src/core.nix-old" }, made)],
            ["core.nix", "//areas/reef", "world", "tidepool"]);
        Expect.same("a session working in no place listed begins where its repository names",
            [at({ cwd: "/tmp/trees/t1", repo: "core.nix" }, []),
                at({ cwd: "/tmp/trees/t1", repo: "elsewhere" }, []), at({ repo: "world" }, [])],
            ["core.nix", "", "world"]);
        Expect.same("over no session it begins where he last started work from a row still listed",
            [at(null, made), at(null, made.slice(1)), at(null, []), at(null, undefined),
                at(null, [{ key: "verb:agents:start-new-work:in:/home/j/world" }].concat(made))],
            ["tidepool", "", "", "", "tidepool"]);
        Expect.same("with no places listed it begins nowhere",
            [Starts.placeOf({ cwd: "/home/j/src/core.nix", repo: "core.nix" }, made, []),
                Starts.placeOf({ cwd: "/home/j/src/core.nix" }, made, undefined)], ["", ""]);

        // The place the foot named as he pressed is the one asked for, and only where it
        // named none is it the one worked out once the places are heard.
        Expect.same("a start begins where the foot said it would, whatever is worked out later",
            [Starts.placeAsked("core.nix", "tidepool"), Starts.placeAsked("core.nix", ""),
                Starts.placeAsked("", "tidepool"), Starts.placeAsked("", ""),
                Starts.placeAsked(undefined, undefined)],
            ["core.nix", "core.nix", "tidepool", "", ""]);

        // Every start typed on the line is asked on one key, so what Agents says on it is
        // the line's only where it's of the start asked: how the ask ended while the line
        // holds none yet, and a session up or lost only by the hold it started under.
        const up = held => ({ started: true, up: true, address: "TERN02", machine: "osprey",
            held });
        const lost = held => ({ started: false, why: "it wasn't up in time", held });
        Expect.same("how the ask ended is the line's while it holds no start yet",
            [Starts.mine({ started: true, machine: "osprey", held: "h2" }, ""),
                Starts.mine({ started: false, why: "no provider" }, ""),
                Starts.mine({ started: false, unanswered: true, why: "nothing" }, ""),
                Starts.mine(null, ""), Starts.mine({ started: true, machine: "osprey" }, "h2")],
            [true, true, true, true, false]);
        Expect.same("an earlier start's session, up or lost late, is never the line's",
            [Starts.mine(up("h1"), ""), Starts.mine(lost("h1"), ""), Starts.mine(up("h1"), "h2"),
                Starts.mine(lost("h1"), "h2"), Starts.mine(up(undefined), "h2"),
                Starts.mine(up(""), "")],
            [false, false, false, false, false, false]);
        Expect.same("the session of the start the line holds, up or lost, is the line's",
            [Starts.mine(up("h2"), "h2"), Starts.mine(lost("h2"), "h2")], [true, true]);

        // The seed is the opening words of a cell that stands as him, so a row a window
        // or a page wrote goes in by its lines, each read plain, and is otherwise as it was.
        Expect.same("each row of a start's seed sends its lines read plain, and is else as it was",
            Starts.seedRows([{ kind: "window", text: "kitty \u200b\u00b7 logs" },
                { kind: "selection", text: "2 lines", sent: "one\u200b\ntwo\u0007" },
                { kind: "tab" }]),
            [{ kind: "window", text: "kitty \u200b\u00b7 logs", sent: "kitty \u00b7 logs" },
                { kind: "selection", text: "2 lines", sent: "one\ntwo" },
                { kind: "tab", sent: "" }]);
        Expect.same("no rows, or none in a list, seed none",
            [Starts.seedRows(undefined), Starts.seedRows(null), Starts.seedRows([])],
            [[], [], []]);
        // What parts two words stays a space, where a tab went with the control characters
        // and joined them, and a separator nothing here ends a line at never breaks one
        // in the cell.
        const parted = "name\tstate\u2028start a cell\u2029now\u0085x\u200b";
        Expect.same("a seed's line keeps its words apart across a tab or a separator",
            Starts.seedRows([{ kind: "window", text: "logs", sent: "kitty\t\u00b7 logs\u202e" },
                { kind: "selection", text: "2 lines", sent: `\tif (red)\treturn;\n${parted}` }])
                .map(row => row.sent),
            ["kitty \u00b7 logs", " if (red) return;\nname state start a cell now x"]);
        Expect.same("a line that's no words is read as none",
            [Starts.seedLine(undefined), Starts.seedLine(null), Starts.seedLine(""),
                Starts.seedLine("\u0007\u200b")], ["", "", "", ""]);

        // Ahead of his Return the foot names the place, which he never typed: said over
        // no session it's the one he last started work in, and that went unsaid.
        const feet = { starts: "starts", startsIn: "starts in {place}",
            startsNowhere: "starts nothing: no session", startsUnlisted: "starts nothing: no list" };
        const ahead = (place, coming, listed) => Starts.saidAhead(place, { coming, listed }, feet);
        Expect.same("the foot names the place a start begins at, whatever the places' state",
            [ahead("core.nix", false, true), ahead("//areas/reef", true, false),
                ahead("$& tidepool", false, true)],
            ["starts in core.nix", "starts in //areas/reef", "starts in $& tidepool"]);
        Expect.same("with no place it says it starts only while the places are coming",
            [ahead("", true, false), ahead("", true, true)], ["starts", "starts"]);
        Expect.same("with none to begin at it says nothing would, and for want of which",
            [ahead("", false, true), ahead("", false, false)],
            ["starts nothing: no session", "starts nothing: no list"]);
        Expect.same("words it wasn't given say nothing",
            [Starts.saidAhead("core.nix", { coming: false, listed: true }, undefined),
                Starts.saidAhead("", { coming: false, listed: false }, {})], ["", ""]);
        // Said over a session that works in no place listed, as a hosted one whose folder
        // is his home, it was told to say it over a session's window, which he had.
        const unread = Object.assign({ startsUnread: "starts nothing: its session's unlisted" },
            feet);
        const over = (coming, listed) => Starts.saidAhead("", { coming, listed, over: true },
            unread);
        Expect.same("over a session working in no place listed it says that, not to find one",
            [over(false, true), over(false, false), over(true, true),
                Starts.saidAhead("core.nix", { coming: false, listed: true, over: true }, unread)],
            ["starts nothing: its session's unlisted", "starts nothing: no list", "starts",
                "starts in core.nix"]);
        const whys = { startUnplaced: "say it over a session",
            startUnread: "its session's unlisted", startUnlisted: "not listed: {why}" };
        Expect.same("the void is told the same of a start with no place to begin at",
            [Starts.whyNowhere({ over: true, unlisted: "" }, whys),
                Starts.whyNowhere({ over: false, unlisted: "" }, whys),
                Starts.whyNowhere({ over: true, unlisted: "$& none answers" }, whys),
                Starts.whyNowhere({ over: false }, whys), Starts.whyNowhere({ over: true }, {})],
            ["its session's unlisted", "say it over a session", "not listed: $& none answers",
                "say it over a session", ""]);

        // How it stands as Agents says it: nothing yet while a started one's session comes
        // up, since the node's answer names a hold and a machine but no address.
        const words = { startUnnamed: "it started on {machine}, but can't be found" };
        const stands = how => Starts.stood(how, words);
        Expect.same("a start still coming up stands as nothing yet",
            stands({ started: true, machine: "osprey", held: "h1" }), null);
        Expect.same("a start whose session is up stands started, by the address it goes by",
            stands({ started: true, up: true, address: "TERN02", machine: "osprey" }),
            { started: true, address: "TERN02" });
        Expect.same("a start refused, unanswered or lost stands failed by its why",
            [stands({ started: false, why: "no provider offers a machine" }),
                stands({ started: false, unanswered: true, why: "nothing answered" }),
                stands({ started: false }), stands(null)],
            [{ started: false, why: "no provider offers a machine" },
                { started: false, why: "nothing answered" },
                { started: false, why: "" }, { started: false, why: "" }]);
        Expect.same("a start with nothing to find its session by stands failed, saying where",
            [stands({ started: true, machine: "osprey", held: "" }),
                stands({ started: true, up: true, address: "", machine: "$& osprey" })],
            [{ started: false, why: "it started on osprey, but can't be found" },
                { started: false, why: "it started on $& osprey, but can't be found" }]);
        // The void reads the address on a line of its own under his name, so one that
        // isn't an address's shape is never said, least of all one holding a line.
        Expect.same("an address in no address's shape is never told: it stands failed",
            ["TERN02\nstarted GULL01", "tern02", "TERN 02", "ABCDEFGHIJKLM", 7, ["TERN02"]]
                .map(address => stands({ started: true, up: true, address, machine: "osprey" })
                    .started), [false, false, false, false, false, false]);

        // What the void is told: one first line of its own, then his words as he typed
        // them and what went with them, never changed.
        const sent = Said.said("  startup a cell to   review this\tchange ", [
            { kind: "window", text: "Tune the launcher", note: "kitty",
                sent: "kitty \u00b7 Tune the launcher" },
            { kind: "selection", text: "first", note: "", sent: "first\n  second" }]);
        Expect.same("the void is told it started and the cell's address, then his line whole",
            Starts.told({ started: true, address: "TERN02" }, sent), `started TERN02\n${sent}`);
        Expect.same("his words and what went with them follow the first line byte for byte",
            Starts.told({ started: true, address: "TERN02" }, sent).split("\n").slice(1),
            ["startup a cell to   review this\tchange", "", "Attached:",
                "- window: kitty \u00b7 Tune the launcher", "- selection:", "  first",
                "    second"]);
        Expect.same("the void is told it failed and why on one line, then his line whole",
            Starts.told({ started: false, why: " the node refused it:\n  say which " }, sent),
            `start failed: the node refused it: say which\n${sent}`);
        const long = Starts.told({ started: false, why: "why ".repeat(100) }, "start a cell");
        Expect.same("a long why is cut to a few words, and his words still follow",
            [long.split("\n")[0].length, long.split("\n")[0].endsWith("\u2026"),
                long.split("\n")[1]],
            ["start failed: ".length + 200, true, "start a cell"]);

        // Under the line: starting while it's asked, an open line that leads the list, and
        // the void's own line once told, shown once.
        const said = { starting: "starting a cell of your own", sent: "sent",
            waiting: "waiting on {who}", void: "the void" };
        const since = new Date(2026, 11, 9, 16, 30).getTime();
        const starting = Object.assign(Said.begun("VOID", "start a cell to review", sent, since),
            { said: Starts.STARTING });
        Expect.same("a line being started says so under his words",
            Said.exchange(starting, [], said).stands, "starting a cell of your own");
        const older = Said.begun("VOID", "an older line", "an older line", since - 60000);
        Expect.same("a line being started is open, so it leads the list",
            [Said.open(starting, [], {}), Said.gathered([older, starting], [], [])
                .map(one => one.line)],
            [true, ["start a cell to review", "an older line"]]);
        const told = Starts.told({ started: true, address: "TERN02" }, sent);
        const kept = Said.fromServed("VOID", { id: `talk-${since + 5000}`, words: told });
        Expect.same("once told, the line is the one the void keeps, its first line leading",
            [kept.line.split("\n")[0], kept.sent === told, kept.said], ["started TERN02", true,
                "sent"]);
        Expect.same("the void's keeping of it shows once beside the line told here",
            Said.gathered([kept], [Said.fromServed("VOID", { id: `talk-${since + 6000}`,
                words: told })], []).length, 1);
    })
}

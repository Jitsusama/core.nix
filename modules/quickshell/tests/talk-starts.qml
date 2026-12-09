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
            "  start   a\tcell  now", "start a fresh cloud pi session for it"];
        Expect.same("a line that begins by starting a cell or a session begins a start",
            begun.filter(line => !Starts.begins(line)), []);
        // Any other line goes to the void as it always did: one that only mentions a cell,
        // one whose cell comes too late, a verb that only looks like one, a polite word twice.
        const voids = ["is this the right fix for the cut title?", "the cell you started is stuck",
            "why did the start of that cell fail", "start the review of the launcher",
            "start a really very thorough and long cell", "restart a cell", "starting a cell",
            "can you start a cell", "please please start a cell", "start", "", "   ",
            "spin a cell up", "started a cell yesterday", "cell start", "start upcell"];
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

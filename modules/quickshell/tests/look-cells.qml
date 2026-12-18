// Where a look leads, run in Qt's own JavaScript engine, the one the shell
// runs it in. The `a-look-leads-to-its-cell` check copies
// modules/quickshell/launcher/Looks.js and LookWants.js, and the ForYou.js,
// LookForm.js and Order.js they import, beside this file and runs
// `qml -platform offscreen look-cells.qml`. Each case is a rule of the
// cell a look's Talk and Go To reach (Looks.js's cellOf and cellFor): the
// session that left it, the agents daemon's answer for its cell, and the
// sessions on its quest, and another quest's only as the one that left a
// look on no quest; an old look naming no cell led by the one its
// session goes by (cellNamed); when a Go says its session moved on
// (movedOn); when a served look is settled once it opened; and a look a
// session raised as its want, as a cloud room's does, read back as a look
// (LookWants.js), with the drawer's words for a room's file held to those
// shipped, For You's own copied beside this file as on.json and read by
// tests/lib/Beside.js; and a want's page naming a place of the launcher's
// read as a look of that place (LookPlaces.js), its places held to the
// handler's own, copied beside this file as places.txt, with what such a
// look's session is told where its place couldn't be shown. How For You
// weighs a look is for-you.qml's.
// Long because a want's look is read from the records the cell cases
// build, in the one run of the files its check copies; a want's cases are
// the first to go to a file of their own if it grows past this.
import QtQuick
import "Beside.js" as Beside
import "ForYou.js" as ForYou
import "LookCopies.js" as LookCopies
import "LookPlaces.js" as LookPlaces
import "LookStands.js" as LookStands
import "LookWants.js" as LookWants
import "Looks.js" as Looks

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

    function run() {
        const failures = [];
        const expect = (what, got, wanted) => {
            if (JSON.stringify(got) !== JSON.stringify(wanted))
                failures.push(`${what}: ${JSON.stringify(got)}, not ${JSON.stringify(wanted)}`);
        };
        const now = Date.parse("2026-11-08T14:00:00Z");

        // The cell a look leads to, which Talk to It and Open It reach (Joel,
        // 2026-11-16: "i have no way to go from the thing it shows to engaging
        // with the thing working on it"): the session that left it, running
        // or parked, else the quest's own session, else one on its quest,
        // running first, else none.
        const leaver = { address: "AAAAAA", presence: { session: "s-1", quest: "Q-1" } };
        const heir = { address: "BBBBBB", presence: { session: "s-2", quest: "Q-1" } };
        const resting = { address: "CCCCCC", presence: { session: "s-3", quest: "Q-1" } };
        const stranger = { address: "DDDDDD", presence: { session: "s-4", quest: "Q-2" } };
        const lookLeft = { session: "s-1", address: "AAAAAA", quest: "Q-1" };
        expect("a look leads to the session that left it",
            Looks.cellOf(lookLeft, [stranger, heir, leaver], []).address, "AAAAAA");
        expect("parked, that session still",
            Looks.cellOf(lookLeft, [heir], [leaver]).address, "AAAAAA");
        expect("gone, a running session on its quest",
            Looks.cellOf(lookLeft, [stranger, heir], [resting]).address, "BBBBBB");
        expect("none running there, a parked one on its quest",
            Looks.cellOf(lookLeft, [stranger], [resting]).address, "CCCCCC");
        expect("none on its quest, none", Looks.cellOf(lookLeft, [stranger], []), null);
        expect("a look naming no quest leads only to its own session",
            Looks.cellOf({ session: "s-9" }, [heir], [resting]), null);
        expect("and to that session while it's held",
            Looks.cellOf({ session: "s-2" }, [stranger, heir], []).address, "BBBBBB");
        expect("its session found by an address it had before",
            Looks.cellOf({ address: "OLDADR" }, [stranger, { address: "EEEEEE",
                presence: { session: "s-5", addresses: ["OLDADR"] } }], []).address,
            "EEEEEE");
        // The quest's own session, where a look's answers go once the one
        // that left it has ended, before another listed ahead of it.
        const own = { address: "ABCDEF", presence: { session: "s-6", quest: "QEST-1-ABCDEF" } };
        const helper = { address: "FFFFFF", presence: { session: "s-7", quest: "QEST-1-ABCDEF" } };
        expect("gone, the quest's own session before another on it",
            Looks.cellOf({ session: "s-0", quest: "QEST-1-ABCDEF" }, [helper], [own]).address,
            "ABCDEF");
        // A quest's last part is its own session's address only where it has
        // an address's shape: a long s there isn't the session at the S.
        const oddQuest = "QEST-1-\u017fBCDEF";
        expect("a quest named by a long s has no own session, so the first on it",
            Looks.cellOf({ session: "s-0", quest: oddQuest },
                [{ address: "FFFFFF", presence: { session: "s-7", quest: oddQuest } },
                    { address: "SBCDEF", presence: { session: "s-9", quest: oddQuest } }], [])
                .address,
            "FFFFFF");
        expect("nothing held, none", Looks.cellOf(lookLeft, undefined, undefined), null);
        // As the agents daemon names it (cells.rs): the cell a look names goes
        // to the live session it is now, running or parked; ended with none
        // to go to, or to one not listed yet, itself, else one on its quest
        // only; not served yet, or the daemon away, the same; naming no cell,
        // the one its session goes by, else cellOf's search on its quest.
        const cells = {
            "agent-cell:agents:AAAAAA": { cell: "AAAAAA", goes: "BBBBBB" },
            "agent-cell:agents:CCCCCC": { cell: "CCCCCC", goes: "CCCCCC" },
            "agent-cell:agents:GGGGGG": { cell: "GGGGGG", goes: null }
        };
        const naming = cell => Object.assign({}, lookLeft, { cell: cell });
        expect("a cell goes where the daemon says, running",
            Looks.cellFor(naming("AAAAAA"), cells, [stranger, heir], []).address, "BBBBBB");
        expect("the daemon's answer before another on its quest, running first",
            Looks.cellFor(naming("AAAAAA"), { "agent-cell:agents:AAAAAA": { goes: "CCCCCC" } },
                [heir], [resting]).address, "CCCCCC");
        expect("a look on no quest said to go nowhere, never one listing its address",
            Looks.cellFor({ cell: "GGGGGG", address: "GGGGGG" }, cells, [{ address: "LLLLLL",
                presence: { quest: "Q-2", addresses: ["LLLLLL", "GGGGGG"] } }], []), null);
        expect("a cell back again before an older answer",
            Looks.cellFor(naming("AAAAAA"), cells, [stranger, heir, leaver], []).address,
            "AAAAAA");
        expect("or parked",
            Looks.cellFor({ cell: "CCCCCC" }, cells, [stranger], [resting]).address, "CCCCCC");
        expect("ended with none to go to, none where the lists hold none",
            Looks.cellFor(naming("GGGGGG"), cells, [stranger], []), null);
        expect("said to go nowhere, one on its quest the lists hold, as the record may be stale",
            Looks.cellFor(naming("GGGGGG"), cells, [stranger, heir], []).address, "BBBBBB");
        expect("a name contested, the one on the look's quest",
            Looks.cellFor(naming("OLDOLD"), { "agent-cell:agents:OLDOLD": { goes: null } },
                [{ address: "TTTTTT", presence: { quest: "Q-2", addresses: ["AAAAAA"] } },
                    heir], []).address, "BBBBBB");
        const lister = { address: "TTTTTT",
            presence: { session: "s-9", quest: "Q-2", addresses: ["TTTTTT", "AAAAAA"] } };
        expect("ended with none to go to, never one on another quest listing its address",
            Looks.cellFor(naming("GGGGGG"), cells, [lister], []), null);
        expect("ended with none to go to, itself where the lists hold it back",
            Looks.cellFor(naming("GGGGGG"), cells, [lister],
                [{ address: "GGGGGG", presence: { session: "s-10" } }]).address, "GGGGGG");
        expect("the address a cell goes to, keyed", Looks.cellGoes(naming("AAAAAA"), cells),
            "BBBBBB");
        expect("null for one going nowhere", Looks.cellGoes(naming("GGGGGG"), cells), null);
        expect("none for one not served", Looks.cellGoes(naming("HHHHHH"), cells), "");
        expect("none for one naming no cell", Looks.cellGoes(naming(7), cells), "");
        expect("going to a session not listed yet, the cell itself",
            Looks.cellFor(naming("AAAAAA"), cells, [leaver], []).address, "AAAAAA");
        expect("going to a session not listed yet, the quest's own before another on it",
            Looks.cellFor({ cell: "OLDOLD", quest: "QEST-1-ABCDEF" },
                { "agent-cell:agents:OLDOLD": { goes: "ZZZZZZ" } }, [helper], [own]).address,
            "ABCDEF");
        expect("said to go nowhere, one on its quest by the quest pi publishes",
            Looks.cellFor(naming("GGGGGG"), cells, [{ address: "QQQQQQ",
                presence: { questInfo: { id: "Q-1" } } }], []).address, "QQQQQQ");
        expect("its questInfo's quest before an older quest it names",
            Looks.cellFor(naming("GGGGGG"), cells, [{ address: "PPPPPP",
                presence: { questInfo: { id: "Q-2" }, quest: "Q-1" } }], []), null);
        expect("not served yet, a look on no quest, the session that left it by its id",
            Looks.cellFor({ session: "s-4", cell: "HHHHHH" }, cells, [stranger], []).address,
            "DDDDDD");
        expect("the cell itself on another quest, not followed",
            Looks.cellFor({ cell: "AAAAAA", quest: "Q-9" }, cells, [stranger, leaver], []),
            null);
        expect("one going by the cell's address on another quest, the look's quest's own instead",
            Looks.cellFor({ cell: "AAAAAA", quest: "QEST-1-ABCDEF" }, {}, [leaver, own], [])
                .address, "ABCDEF");
        expect("the cell itself on its quest, before one on another going by its address",
            Looks.cellFor(naming("AAAAAA"), {}, [{ address: "AAAAAA",
                presence: { session: "s-9", quest: "Q-2" } }, leaver], []).presence.session,
            "s-1");
        expect("on its quest, one answering to the cell's old address, as cells.rs claims it",
            Looks.cellFor(naming("OLDOLD"), {}, [heir, { address: "TTTTTT",
                presence: { session: "s-9", quest: "Q-1", addresses: ["TTTTTT", "AAAAAA"] } }],
                []).address, "TTTTTT");
        const listing = { address: "TTTTTT",
            presence: { session: "s-9", quest: "Q-2", addresses: ["TTTTTT", "AAAAAA"] } };
        expect("going to a session not listed yet, never one on another quest listing it",
            Looks.cellFor(naming("AAAAAA"), cells, [listing], []), null);
        expect("going to a session not listed yet, one on its quest",
            Looks.cellFor(naming("AAAAAA"), cells, [listing], [resting]).address, "CCCCCC");
        expect("not served yet, cellOf's search on its quest",
            Looks.cellFor(naming("HHHHHH"), cells, [heir], [leaver]).address,
            "AAAAAA");
        expect("the daemon away, never one on another quest listing its address",
            Looks.cellFor(naming("GGGGGG"), {}, [listing], []), null);
        expect("naming no cell, never one on another quest listing its address",
            Looks.cellFor(lookLeft, {}, [listing], []), null);
        expect("naming no cell, the session that left it on its quest",
            Looks.cellFor(lookLeft, {}, [listing, leaver], []).address, "AAAAAA");
        // A look left before looks named their cell is led by the one its
        // session goes by now, made from pi's id for it as the harness makes
        // it (lib/mesh/address.ts's sessionAddress): its last eight hex
        // digits. The look names the six-letter address it went by then.
        const lookOld = { session: "01a1dd5c-1372-7422-ab6f-f984e1921aab", quest: "Q-1",
            address: "87KI6A" };
        const derived = { address: "E1921AAB", presence: { session: "s-8", quest: "Q-1" } };
        expect("an old look naming no cell, the cell its session goes by",
            Looks.cellFor(lookOld, {}, [heir, derived], []).address, "E1921AAB");
        expect("and Joel's answer goes to that cell too, where Talk goes",
            (Looks.answer(lookOld, { value: "yes" }, derived, now) ?? {}).address, "E1921AAB");
        expect("and that cell is the one that left it", Looks.leftIt(lookOld, derived), true);
        expect("a look's own cell, not the one its session goes by",
            Looks.cellFor(Object.assign({ cell: "AAAAAA" }, lookOld), {}, [derived, leaver], [])
                .address, "AAAAAA");
        expect("and where the daemon says that cell goes now",
            Looks.cellFor(lookOld, { "agent-cell:agents:E1921AAB": { cell: "E1921AAB",
                goes: "BBBBBB" } }, [resting, heir], []).address, "BBBBBB");
        expect("an old look naming no cell, never one on another quest listing it",
            Looks.cellFor(Object.assign({}, lookOld, { address: "E1921AAB" }), {},
                [{ address: "TTTTTT", presence: { session: "s-9", quest: "Q-2",
                    addresses: ["TTTTTT", "E1921AAB"] } }], []), null);
        expect("a session id of another shape names no cell",
            Looks.cellFor({ session: "e1921aab", quest: "Q-1" }, {}, [heir, derived], [])
                .address, "BBBBBB");
        expect("naming no cell, cellOf's search",
            Looks.cellFor(naming(7), cells, [heir], [leaver]).address, "AAAAAA");
        expect("nothing served, cellOf's search",
            Looks.cellFor(naming("AAAAAA"), undefined, [heir], [leaver]).address, "AAAAAA");
        // The daemon reads the cell's quest, and names a lone lister on any
        // once the node forgets it (cells.rs), so its answer is followed only
        // onto the look's quest, or for a look on none to the one that left it.
        expect("the daemon naming a session on another quest, not followed",
            Looks.cellFor(naming("AAAAAA"), { "agent-cell:agents:AAAAAA": { goes: "DDDDDD" } },
                [stranger], []), null);
        expect("a look on no quest, the daemon naming a lister, not followed",
            Looks.cellFor({ cell: "GGGGGG", session: "s-0" },
                { "agent-cell:agents:GGGGGG": { goes: "LLLLLL" } }, [{ address: "LLLLLL",
                    presence: { session: "s-8", quest: "Q-2" } }], []), null);
        expect("a look on no quest, the one that left it by its id, not the one the daemon names",
            Looks.cellFor({ cell: "GGGGGG", session: "s-8" },
                { "agent-cell:agents:GGGGGG": { goes: "MMMMMM" } }, [{ address: "MMMMMM",
                    presence: { session: "s-5", quest: "Q-2" } }, { address: "LLLLLL",
                    presence: { session: "s-8", quest: "Q-2" } }], []).address, "LLLLLL");
        expect("a look on no quest naming no session, the daemon naming a move, not followed",
            Looks.cellFor({ cell: "GGGGGG" }, { "agent-cell:agents:GGGGGG": { goes: "LLLLLL" } },
                [{ address: "LLLLLL", presence: { session: "s-8", quest: "Q-2" } }], []),
            null);
        const moved = { address: "NNNNNN", presence: { session: "s-1", quest: "Q-1" } };
        expect("said to go nowhere, the one that left it under a new address, on its quest",
            Looks.cellFor(naming("GGGGGG"), cells, [heir, moved], []).address, "NNNNNN");
        const movedOnNone = { address: "NNNNNN", presence: { session: "s-1" } };
        expect("the one that left it under a new address, on no quest yet, by its id",
            Looks.cellFor(naming("GGGGGG"), cells, [movedOnNone, heir], []).address, "NNNNNN");
        expect("but never another on no quest yet that only lists its address",
            Looks.cellFor(naming("GGGGGG"), cells, [{ address: "PPPPPP",
                presence: { session: "s-7", addresses: ["AAAAAA"] } }, heir], []).address,
            "BBBBBB");
        const movedAway = { address: "NNNNNN", presence: { session: "s-1", quest: "Q-9" } };
        expect("the one that left it, on another quest now, not followed",
            Looks.cellFor(naming("GGGGGG"), cells, [movedAway], []), null);
        expect("the one that left it on another quest now, the look's quest's session instead",
            Looks.cellFor(naming("GGGGGG"), cells, [movedAway, heir], []).address, "BBBBBB");
        // Go on such a look says its session has moved on rather than ended,
        // where the one that left it is held by its id or the very address.
        expect("the one that left it, held on another quest, moved on; gone or listing, not",
            [Looks.movedOn(naming("GGGGGG"), [movedAway], []),
                Looks.movedOn(naming("GGGGGG"), [], [{ address: "AAAAAA",
                    presence: { quest: "Q-9" } }]),
                Looks.movedOn(naming("GGGGGG"), [stranger], []),
                Looks.movedOn(naming("GGGGGG"), [{ address: "PPPPPP",
                    presence: { session: "s-7", addresses: ["AAAAAA"] } }], [])],
            [true, true, false, false]);
        expect("held on no quest, or on the look's own, not moved on; for a look on none, on any",
            [Looks.movedOn(naming("GGGGGG"), [{ address: "AAAAAA", presence: { session: "s-9" } }],
                []),
                Looks.movedOn(naming("GGGGGG"), [{ address: "AAAAAA",
                    presence: { session: "s-9", quest: "Q-1" } }], []),
                Looks.movedOn(Object.assign({}, naming("GGGGGG"), { quest: "" }),
                    [{ address: "AAAAAA", presence: { session: "s-9" } }], []),
                Looks.movedOn(Object.assign({}, naming("GGGGGG"), { quest: "" }),
                    [{ address: "AAAAAA", presence: { session: "s-9", quest: "Q-9" } }], [])],
            [false, false, false, true]);
        expect("the daemon away, the look's quest's session still, never the one moved away",
            Looks.cellFor(naming("GGGGGG"), {}, [movedAway, heir], []).address, "BBBBBB");
        expect("the daemon's answer on its quest before the one that left it there",
            Looks.cellFor(naming("AAAAAA"), { "agent-cell:agents:AAAAAA": { goes: "BBBBBB" } },
                [moved, heir], []).address, "BBBBBB");
        // Its quest as the daemon reads it to place a cell (session.rs
        // quest): the one it has loaded, its questInfo's, else its quest,
        // never one it owns, since owns names its folder too (85PKB2).
        expect("a session only owning the look's quest, not on it",
            Looks.cellFor({ cell: "GGGGGG", quest: "QEST-1-ABCDEF" }, cells, [{ address: "OOOOOO",
                presence: { owns: ["PLAN-1-AAAAAA", "QEST-1-ABCDEF"], quest: "QEST-2-BBBBBB" } }],
                []), null);
        expect("owning another, on the quest it has loaded, where a look names it",
            Looks.cellFor({ cell: "GGGGGG", quest: "QEST-1-ABCDEF" }, cells, [{ address: "OOOOOO",
                presence: { owns: ["QEST-2-BBBBBB"], questInfo: { id: "QEST-1-ABCDEF" } } }],
                []).address, "OOOOOO");
        expect("on a quest minted bare, where a look names it",
            Looks.cellFor({ cell: "GGGGGG", quest: "F0BKO3" }, cells, [{ address: "OOOOOO",
                presence: { owns: ["CORE01"], quest: "F0BKO3" } }], []).address,
            "OOOOOO");
        expect("its questInfo's before an older quest, never one it owns",
            Looks.questOf({ presence: { owns: ["QEST-2-BBBBBB"],
                questInfo: { id: "QEST-1-ABCDEF" }, quest: "Q-1" } }), "QEST-1-ABCDEF");
        expect("owning a quest, none loaded, on none",
            Looks.questOf({ presence: { owns: ["QEST-2-BBBBBB", "F0BKO3"] } }), "");
        expect("a questInfo id not words passed over, as session.rs does",
            Looks.questOf({ presence: { questInfo: { id: 7 }, quest: "QEST-X" } }), "QEST-X");
        expect("a quest not words, none", Looks.questOf({ presence: { quest: 7 } }), "");
        expect("no presence, none", Looks.questOf({}), "");
        expect("the daemon's answer not followed onto a session only owning the look's quest",
            Looks.cellFor({ cell: "OLDOLD", quest: "QEST-1-ABCDEF" },
                { "agent-cell:agents:OLDOLD": { goes: "OOOOOO" } }, [own, { address: "OOOOOO",
                    presence: { owns: ["QEST-1-ABCDEF"], quest: "Q-2" } }], []).address,
            "ABCDEF");
        // A served look the shell holds no file of is settled by the daemon
        // once opened, never where its session was gone and nothing opened.
        expect("a served quiet look opened, settled",
            Looks.servedSettles({ file: "", state: "quiet" }, true), true);
        expect("a served waiting look opened, settled",
            Looks.servedSettles({ file: "", state: "waiting" }, true), true);
        expect("a served waiting look that opened nothing, left as it was",
            Looks.servedSettles({ file: "", state: "waiting" }, false), false);
        expect("one the shell holds a file of, settled by the shell",
            Looks.servedSettles({ file: "q.json", state: "quiet" }, true), false);
        expect("one opened before, left as it was",
            Looks.servedSettles({ file: "", state: "opened" }, true), false);
        // A file's __proto__ key is never read, so it lends no cell.
        // Written by hand, since a literal's __proto__ is no key of its own.
        const protoText = '{"v":1,"id":"l-2","title":"A look","target":"/x",'
            + '"kind":"file","state":"cleared","__proto__":{"cell":"BBBBBB"}}';
        expect("the engine parses a __proto__ key as the file's own",
            Object.keys(JSON.parse(protoText)).includes("__proto__"), true);
        expect("a file's __proto__ lends it no cell", "cell" in Looks.look(protoText), false);
        // A file naming a session's want would have Joel's pick on its row
        // answer that want, and one saying it shows would have opening it
        // do so: neither is read from a file, so its answer goes where a
        // file's does and opening it answers nothing.
        const forged = Looks.look(JSON.stringify({ v: 1, id: "l-3", title: "A look",
            target: "/x", kind: "file", state: "waiting", cell: "AAAAAA", shows: true,
            want: { address: "BBBBBB", asks: "approval@2026-11-08T12:00:00.000Z" },
            choices: [{ value: "yes", label: "Yes" }] }));
        expect("a file naming another session's want is given none, and opening it"
            + " answers nothing",
            JSON.stringify(["want" in forged, "shows" in forged,
                LookWants.openAnswers(forged), forged.cell, forged.offers.length]),
            JSON.stringify([false, false, null, "AAAAAA", 1]));

        // What a Go whose session isn't held says: the moved words where it
        // has moved on, else its own, and its own where the moved words are
        // missing, never a bare foot.
        const said = { gone: "its session isn't here", why: "it has ended",
            moved: { gone: "its session has moved on", why: "Agents lists it" } };
        expect("moved on, the moved words; gone, its own",
            [Looks.goneWords(said, true), Looks.goneWords(said, false)],
            [{ gone: "its session has moved on", why: "Agents lists it" },
                { gone: "its session isn't here", why: "it has ended" }]);
        expect("moved on with no moved words, or empty ones, its own still",
            [Looks.goneWords({ gone: "g", why: "w" }, true),
                Looks.goneWords({ gone: "g", why: "w", moved: { gone: "" } }, true)],
            [{ gone: "g", why: "w" }, { gone: "g", why: "w" }]);
        expect("no words at all, empty ones rather than a throw",
            Looks.goneWords(undefined, true), { gone: "", why: "" });
        const early = Object.assign({}, said,
            { unheard: { gone: "its session isn't heard yet", why: "Return again" } });
        expect("no session heard yet, the unheard words, never that it has ended or moved on;"
            + " with none of those, or empty ones, its own still",
            [Looks.goneWords(early, "unheard"), Looks.goneWords(early, true),
                Looks.goneWords(early, false), Looks.goneWords(said, "unheard"),
                Looks.goneWords({ gone: "g", why: "w", unheard: { gone: "" } }, "unheard")],
            [{ gone: "its session isn't heard yet", why: "Return again" },
                { gone: "its session has moved on", why: "Agents lists it" },
                { gone: "its session isn't here", why: "it has ended" },
                { gone: "its session isn't here", why: "it has ended" },
                { gone: "g", why: "w" }]);

        // A look a cloud room's session raised as its want, since no launcher reads the room's
        // looks folder, read back as a look (LookWants.js), in the words harness look-want.ts
        // writes it, or by the look its ask carries (harness #2650).
        const raised = since => ({ address: "F8BA0979", presence: { quest: "QEST-1-ROOMQS",
            wants: { kind: "approval", id: `approval@${since}`, since: since,
                said: "Look: Probe 7 Look",
                asked: "A cloud session put this look on your list.\nIt proves looks reach you."
                    + "\nOpen: https://example.com/probe-7",
                ask: { choices: [{ value: "seen", label: "Just See" }] } } } });
        const room = raised("2026-11-08T13:00:00.000Z");
        const seen = LookWants.look(room);
        expect("a room's look from its want's words",
            [seen.title, seen.target, seen.kind, seen.state, seen.cell, seen.want.address],
            ["Probe 7 Look", "https://example.com/probe-7", "page", "waiting", "F8BA0979",
                "F8BA0979"]);
        expect("its answer names the want it was read from, as the agents daemon keys one",
            [seen.want.asks, LookWants.look(raised("2026-11-08T13:00:00Z")).want.asks, seen.id],
            ["approval@2026-11-08T13:00:00.000Z", "approval@2026-11-08T13:00:00.000Z",
                "want:F8BA0979:approval@2026-11-08T13:00:00.000Z"]);
        // Its session counts each raising (the harness's `ask.raised`): the look keeps the
        // count beside its want, so his answer names the raising he was shown, and a second
        // look alike in every word, raised under the same id, reads as another.
        const counted = count => {
            const one = raised("2026-11-08T13:00:00.000Z");
            one.presence.wants.ask.raised = count;
            return LookWants.look(one);
        };
        expect("its answer names the raising it was read at where its session counts them,"
            + " and none where it says no count",
            [counted(7).want, seen.want, ["7", 0, 1.5, -2, null].map(none =>
                Object.keys(counted(none).want).join())],
            [{ address: "F8BA0979", asks: "approval@2026-11-08T13:00:00.000Z", raised: 7 },
                { address: "F8BA0979", asks: "approval@2026-11-08T13:00:00.000Z" },
                ["address,asks", "address,asks", "address,asks", "address,asks",
                    "address,asks"]]);
        expect("and a look raised again alike in every word says otherwise than the last,"
            + " under the same id",
            [counted(7).id === counted(8).id,
                LookWants.saysOf(counted(7)) === LookWants.saysOf(counted(8)),
                LookWants.saysOf(counted(7)) === LookWants.saysOf(counted(7))],
            [true, false, true]);
        expect("what happened and why it matters, never what it opens",
            [seen.happened, seen.matters, seen.why.includes("Open:")],
            ["A cloud session put this look on your list.", "It proves looks reach you.", false]);
        expect("one offering only that it was seen asks nothing, and opening it answers so",
            [seen.asks, seen.offers, LookWants.openAnswers(seen)],
            [false, [{ value: "seen", label: "Just See", follows: "" }], "seen"]);
        // As the agents daemon reads the same want (Shows.js): one that also takes his words
        // asks them of him, so it waits, and opening it answers nothing.
        const wording = raised("2026-11-08T13:02:00.000Z");
        wording.presence.wants.ask.allowOther = true;
        expect("one seen that also takes his words asks, and opening it answers nothing",
            [LookWants.look(wording).asks, LookWants.openAnswers(LookWants.look(wording)),
                LookWants.looks([wording]).waiting.length],
            [true, null, 1]);
        // What he gave one read while its machine was away, kept by its id until the node
        // takes it (Now.qml's looksSeenAway), each step by itself and with two held.
        const far = Object.assign({ reachable: false }, room);
        const farLook = LookWants.look(far);
        const other = LookWants.look(Object.assign({}, room, { address: "OTHER001" }));
        const just = { value: "seen", label: "Just See", description: "left out" };
        const heldTwo = LookWants.readAway(LookWants.readAway({}, seen.id, just), other.id, just);
        expect("only seen is a word kept to say later",
            [LookWants.saysSeen(just), LookWants.saysSeen({ value: "yes" }),
                LookWants.saysSeen(null)], [true, false, false]);
        expect("what's kept is the value and its label, with no send tried, and one let go"
            + " leaves the other",
            [heldTwo, LookWants.readAway(heldTwo, seen.id, null)],
            [{ [seen.id]: { value: "seen", label: "Just See", tries: 0 },
                [other.id]: { value: "seen", label: "Just See", tries: 0 } },
                { [other.id]: { value: "seen", label: "Just See", tries: 0 } }]);
        expect("a send tried is counted for its look alone, and for none not held",
            [LookWants.tried(heldTwo, seen.id)[seen.id].tries,
                LookWants.tried(heldTwo, seen.id)[other.id].tries,
                LookWants.tried(heldTwo, "want:NOBODY:1") === heldTwo], [1, 0, true]);
        const both = LookWants.looks([room, Object.assign({}, room, { address: "OTHER001" })]);
        expect("those held are off his list, their sessions' wants looks still",
            [LookWants.unseen(both, LookWants.readAway({}, seen.id, just)).reading
                .map(one => one.id), LookWants.unseen(both, heldTwo).addresses,
                LookWants.unseen(both, {}) === both],
            [[other.id], ["F8BA0979", "OTHER001"], true]);
        // One its session raised beside what it leads with (ForYouAsks.js's ledByLook) is a
        // look the same and says so, and its session still asks what it leads with.
        const ledRoom = Object.assign({}, raised("2026-11-08T14:00:00.000Z"),
            { address: "LED00001", besides: true });
        const withLed = LookWants.looks([room, ledRoom]);
        expect("a look raised beside what its session leads with is a look, said so, and "
            + "takes its session from among those asking no more than none would",
            [withLed.reading.map(one => [one.cell, one.besides]), withLed.addresses,
                LookWants.asking([room, ledRoom]).map(one => one.address)],
            [[["F8BA0979", false], ["LED00001", true]], ["F8BA0979"], ["LED00001"]]);
        expect("a look is read as it's heard now, by its id, or as it was where it's heard no"
            + " longer",
            [LookWants.heardAs(LookWants.looks([far]), seen).unreached,
                LookWants.heardAs(LookWants.looks([]), farLook) === farLook], [true, true]);
        const due = (found, answers) => LookWants.dueBack(LookWants.looks(found), heldTwo,
            answers).map(one => one.id);
        // The same want, by its id, come to take his words too.
        const asksNow = raised("2026-11-08T13:00:00.000Z");
        asksNow.presence.wants.ask.allowOther = true;
        const third = LookWants.looks([Object.assign({}, room, { address: "THIRD001" })]);
        expect("one not held is never due, whatever else it is",
            LookWants.dueBack(third, heldTwo, {}).length, 0);
        expect("one held that came to ask is named to let go, one still only showing isn't,"
            + " nor one not held",
            [LookWants.askedBack(LookWants.looks([asksNow]), heldTwo),
                LookWants.askedBack(LookWants.looks([room]), heldTwo),
                LookWants.askedBack(LookWants.looks([asksNow]), {})], [[seen.id], [], []]);
        expect("one held is due once in reach, only showing, and with no answer on its way or"
            + " taken; one that failed is due again",
            [due([room], {}), due([far], {}), due([asksNow], {}),
                due([room], { [seen.id]: { sent: 1 } }),
                due([room], { [seen.id]: { sent: 1, taken: true } }),
                due([room], { [seen.id]: { sent: 1, failed: "untaken" } })],
            [[seen.id], [], [], [], [], [seen.id]]);
        const soon = ago => LookWants.tooSoon({ failed: "dropped", at: 100000 - ago },
            100000, 30000);
        expect("a send that went unheard is too soon to try again until the launcher would take"
            + " a second answer, never one dated after now or with no time, and one refused,"
            + " unsent or taken never is, nor none",
            [soon(10000), soon(29999), soon(30000), soon(0), soon(-1), soon(-3600000),
                LookWants.tooSoon({ failed: "dropped" }, 100000, 30000),
                LookWants.tooSoon({ failed: "untaken", at: 99999 }, 100000, 30000),
                LookWants.tooSoon({ failed: "unsent", at: 99999 }, 100000, 30000),
                LookWants.tooSoon({ taken: true, at: 99999 }, 100000, 30000),
                LookWants.tooSoon(undefined, 100000, 30000)],
            [true, true, false, true, false, false, false, false, false, false, false]);
        const tookSeen = { [seen.id]: { taken: true }, [other.id]: { sent: 2 } };
        expect("and is let go once the node took its answer and its want is heard no more, no"
            + " sooner",
            [LookWants.saidBack(LookWants.looks([]), heldTwo, tookSeen),
                LookWants.saidBack(LookWants.looks([room]), heldTwo, tookSeen),
                LookWants.saidBack(LookWants.looks([]), heldTwo, {})], [[seen.id], [], []]);
        // Another look its session raised over this one, said under the same id.
        const another = raised("2026-11-08T13:00:00.000Z");
        another.presence.wants.said = "Look: Probe 8 Look";
        const seenSaid = LookWants.saysOf(seen);
        const keptSeen = LookWants.readAway({}, seen.id,
            Object.assign({ says: seenSaid }, just));
        const otherNow = (found, answers, held) => LookWants.reworded(LookWants.looks(found),
            answers, held);
        expect("a look says what it's called, opens and offers, whatever its reach, and another"
            + " under its id says otherwise",
            [LookWants.look(another).id === seen.id, LookWants.saysOf(farLook) === seenSaid,
                LookWants.saysOf(LookWants.look(another)) === seenSaid,
                LookWants.saysOf(LookWants.look(asksNow)) === seenSaid],
            [true, true, false, false]);
        expect("an answer, or a read kept, is named to let go once another look is heard under"
            + " its id: never while it reads the same, nor one kept with nothing of what it"
            + " said",
            [otherNow([another], { [seen.id]: { sent: 1, taken: true, says: seenSaid } }, {}),
                otherNow([another], {}, keptSeen),
                otherNow([room], { [seen.id]: { sent: 1, says: seenSaid } }, keptSeen),
                otherNow([another], { [seen.id]: { sent: 1, taken: true } }, heldTwo)],
            [[seen.id], [seen.id], [], []]);
        // A file's look keeps its id when it's shown again, and names which showing it is.
        const filed = count => Object.assign({ id: "f" }, count === null ? {} : { raised: count });
        const again = (count, answer) => LookWants.shownAgain([filed(count)],
            answer === null ? {} : { f: answer });
        expect("an answer to a file's look is named to let go once the look names another"
            + " showing than it was given to: never while it names the same, or none as"
            + " before, nor a look a session raised as its want",
            [again(2, { sent: 1, taken: true, raised: 1 }), again(2, { sent: 1, taken: true }),
                again(null, { sent: 1, raised: 1 }), again(1, { sent: 1, raised: 1 }),
                again(null, { sent: 1 }), again(2, null),
                LookWants.shownAgain([Object.assign({ want: {} }, filed(2))],
                    { f: { sent: 1, raised: 1 } }),
                [3, "3", 0, 1.5, null, undefined].map(said => LookWants.shownAt({ raised: said }))],
            [["f"], ["f"], ["f"], [], [], [], [], [3, null, null, null, null, null]]);
        expect("a look named as a member every object has is answered by nothing kept",
            LookWants.shownAgain([{ id: "constructor", raised: 2 }], {}), []);
        // Every reader of the answers kept reads them by the id itself, so such a look is
        // his to answer: read by the id alone it was one whose answer was still out.
        const named = { id: "constructor", state: "waiting" };
        const given = { constructor: { label: "Keep It", at: 1, sent: 1 } };
        expect("a look named as a member every object has is out, failed or answering only"
            + " by an answer kept under its name",
            [Looks.awaiting(named, {}), Looks.awaiting(named, given),
                Looks.answering(named, given, 10),
                LookWants.keptOf({}, "constructor") === undefined,
                LookWants.keptOf(given, "constructor").label,
                LookWants.keptOf(undefined, "f") === undefined,
                LookWants.dueBack({ waiting: [Object.assign({ shows: true }, named)],
                    reading: [] }, { constructor: { tries: 0 } }, {}).length],
            [false, true, "Keep It", true, "Keep It", true, 1]);
        // A press on a row drawn before: a file's look is read as told, a want's as listed.
        const retitled = Object.assign({}, seen, { title: "Another" });
        expect("a row is stale where its file's look is told as another showing, where its"
            + " want's look is no longer listed, and where one that reads otherwise is listed"
            + " under its id; never while it stands as drawn",
            [LookWants.staleAs(filed(1), [], [filed(2)]),
                LookWants.staleAs(filed(1), [filed(2)], [filed(1)]),
                LookWants.staleAs(filed(null), [], [filed(1)]),
                LookWants.staleAs(seen, [], [seen]), LookWants.staleAs(seen, [retitled], []),
                LookWants.staleAs(seen, [seen], [retitled])],
            ["again", "", "again", "unlisted", "again", ""]);
        // A file's look told no longer was settled or ran out since its row was drawn; and
        // each is found among its own kind. The to-do daemon tells no file's look under a
        // want's id, and this holds the filter all the same.
        const filedAsSeen = Object.assign({}, filed(1), { id: seen.id });
        expect("a row is stale where its file's look is told no longer, and a look of the"
            + " other kind under its id is none of it",
            [LookWants.staleAs(filed(1), [filed(1)], []),
                LookWants.staleAs(seen, [filedAsSeen], [seen]),
                LookWants.staleAs(filedAsSeen, [filedAsSeen], [seen]),
                LookWants.staleAs(seen, [filedAsSeen, seen], []),
                LookWants.staleAs(filedAsSeen, [], [seen, filedAsSeen])],
            ["unlisted", "unlisted", "unlisted", "", ""]);
        expect("a stale press on one off his list as its answer was taken is told it was"
            + " answered already; any other off his list only that it is",
            [LookWants.staleSaid("unlisted", { sent: 1, taken: true }),
                LookWants.staleSaid("unlisted", undefined),
                LookWants.staleSaid("unlisted", { sent: 1, failed: "untaken" })],
            ["answeredAlready", "offList", "offList"]);
        // A press on a look that still stands: what's kept under its id says whether it
        // goes, read at so long after that answer went. A file's look waits or has gone
        // quiet; a session's want look always waits.
        const waits = Object.assign({ state: "waiting" }, filed(1));
        const quiet = Object.assign({ state: "quiet" }, filed(1));
        const out = { at: 1000, sent: 1 };
        expect("a press on a look that stands sends nothing once its answer was taken, or"
            + " while one is out to a session's want or a file's look still waiting: on its"
            + " way, or nothing come of it from 5 s on; with one that failed, or none kept, or"
            + " a file's look gone quiet, it may be answered",
            [[waits, undefined, 0], [waits, null, 0], [waits, out, 0], [waits, out, 4999],
                [waits, out, 5000], [quiet, out, 0], [quiet, out, 3600000],
                [waits, Object.assign({ failed: "dropped" }, out), 3600000],
                [waits, Object.assign({ taken: true }, out), 0],
                [quiet, Object.assign({ taken: true }, out), 3600000], [seen, out, 0],
                [seen, out, 3600000], [seen, Object.assign({ failed: "untaken" }, out), 0],
                [seen, Object.assign({ taken: true }, out), 0]]
                .map(row => LookWants.spentAs(row[0],
                    row[1] === undefined ? {} : { [row[0].id]: row[1] }, out.at + row[2])),
            ["", "", "answerOnItsWay", "answerOnItsWay", "answerUnheard", "", "", "",
                "answeredAlready", "answeredAlready", "answerOnItsWay", "answerUnheard", "",
                "answeredAlready"]);
        expect("a stale press is told it's off his list, or shown again: listed as it now"
            + " reads, or answered since where an answer to that is taken or still out",
            [LookWants.staleSaid("unlisted", { sent: 1 }), LookWants.staleSaid("again", undefined),
                LookWants.staleSaid("again", { sent: 1, failed: "untaken" }),
                LookWants.staleSaid("again", { sent: 1 }),
                LookWants.staleSaid("again", { sent: 1, taken: true })],
            ["offList", "shownAgain", "shownAgain", "shownAnswered", "shownAnswered"]);
        expect("its since, its quest, and no file",
            [seen.since, seen.quest, seen.file],
            [Date.parse("2026-11-08T13:00:00.000Z"), "QEST-1-ROOMQS", ""]);
        expect("never blocking the session that raised it, which raising never stops",
            ForYou.lookThing(seen, [room]).blocks, 0);
        const chosen = raised("2026-11-08T13:05:00.000Z");
        chosen.presence.wants.ask = { look: { kind: "pr", title: "Review the Hull",
            target: "https://github.com/o/r/pull/7" }, choices: [
            { value: "Keep It", label: "Keep It", description: "It stays." },
            { value: "Roll It Back", label: "Roll It Back" }] };
        const picked = LookWants.look(chosen);
        expect("by the look its ask carries, before its words",
            [picked.title, picked.target, picked.kind], ["Review the Hull",
                "https://github.com/o/r/pull/7", "pr"]);
        expect("one with choices asks them, and opening it answers nothing",
            [picked.asks, picked.offers.map(one => one.follows), LookWants.openAnswers(picked)],
            [true, ["It stays.", ""], null]);
        // Each but the one it names would be a look, so each refusal is that guard's alone.
        const asking = (kind, said, asked, at) => ({ address: "GATE01", presence: {
            wants: { kind: kind, said: said, asked: asked,
                since: at === undefined ? "2026-11-08T12:00:00.000Z" : at } } });
        expect("a look's words would be read, so the refusals below are each their guard's",
            LookWants.look(asking("approval", "Look: Hull", "Open: https://e.com")).title,
            "Hull");
        expect("never a gate's approval, a question, an empty Open, no address or no time",
            [LookWants.look(asking("approval", "May I push?", "Push main?")),
                LookWants.look(asking("question", "Look: Hull", "Open: https://e.com")),
                LookWants.look(asking("approval", "Look: Hull", "Open:  ")),
                LookWants.look({ address: "", presence: room.presence }),
                LookWants.look(asking("approval", "Look: Hull", "Open: https://e.com", ""))],
            [null, null, null, null, null]);
        // A room picks its target, which opens on this machine, so only a page on the web does:
        // a room's path is the room's, and another scheme a program here a room would pick.
        const carrying = look => {
            const one = raised("2026-11-08T13:10:00.000Z");
            one.presence.wants.ask = { look: look };
            return LookWants.look(one);
        };
        expect("offering nothing, never a path, a page off the web, another scheme, or a room's"
            + " file or terminal",
            [LookWants.look(asking("approval", "Look: Hull", "Open: /home/room/hull.md")),
                LookWants.look(asking("approval", "Look: Hull", "Open: http://e.com")),
                LookWants.look(asking("approval", "Look: Hull", "Open: steam://run/1")),
                carrying({ kind: "file", title: "Hull", target: "https://e.com/h" }),
                carrying({ kind: "terminal", title: "Hull", target: "https://e.com/h" })],
            [null, null, null, null, null]);
        expect("a carried look saying no kind is read by its target",
            carrying({ title: "Hull", target: "https://github.com/o/r/pull/9" }).kind, "pr");
        // A page of this machine's own sites is one a want's look opens here too.
        const sited = target => {
            const one = carrying({ kind: "page", title: "Hull", target: target });
            return one === null ? null : [one.kind, one.target];
        };
        expect("a want pointing at a page of this machine's own sites opens it here, and at "
            + "another port of it, an account ahead of it, a path with an empty step or a "
            + "tab in it, nothing",
            [sited("http://sites.localhost:8484/disk/"), sited("http://sites.localhost:9/disk/"),
                sited("http://sites.localhost:8484@evil.example/"),
                sited("http://sites.localhost:8484/.//evil.example/"),
                sited("http://sites.localhost:8484/\t/evil.example/")],
            [["page", "http://sites.localhost:8484/disk/"], null, null, null, null]);
        expect("a want naming no kind at a page of this machine's own sites is that page, "
            + "though its path reads as a pull request's",
            carrying({ title: "Hull", target: "http://sites.localhost:8484/o/r/pull/9" })?.kind,
            "page");
        expect("a want calling a page of this machine's own sites a pull request is that page",
            carrying({ kind: "pr", title: "Hull", target: "http://sites.localhost:8484/disk/" })
                ?.kind, "page");
        // A page that is a place of the launcher's own, as a look laid on this machine
        // may name one, is a look of that place, which its row goes to (Now.qml's
        // openLook): each line of the list the launcher opens by a link
        // (mycelium-link's places.txt, copied beside this file), filled as a link
        // fills it. A cloud room's look naming Footprint was refused where it was
        // laid, since no row here opened one (V668RG, 2026-12-18).
        const placed = (target, kind) => {
            const one = carrying(Object.assign({ title: "Hull", target: target },
                kind === null ? {} : { kind: kind ?? "page" }));
            return one === null ? null : [one.kind, one.target, one.place];
        };
        const steps = { ADDRESS: "TIDE01", ID: "QEST-20261218-ABCDEF", NAME: "claude.fable_5" };
        const links = Beside.text(Qt.resolvedUrl("places.txt")).split("\n")
            .filter(line => line !== "")
            .map(line => line.split("/").map(step => steps[step] ?? step).join("/"));
        expect("the launcher's list of the places a look may name is read, seven of them",
            links.length, 7);
        expect("a want's page naming a place of the launcher's is a look of that place, said "
            + "as what follows the link's scheme, for each place a look may name",
            links.map(link => placed(link)),
            links.map(link => ["page", link, link.slice("mycelium:".length)]));
        expect("the longest address and name a link takes are places still",
            [placed(`mycelium:cell/${"A".repeat(12)}/page`)?.[2],
                placed(`mycelium:budget/${"n".repeat(64)}`)?.[2]],
            [`cell/${"A".repeat(12)}/page`, `budget/${"n".repeat(64)}`]);
        // Only a page is, named whole and untrimmed in its plainest writing, as the
        // harness lets one through where it is laid: a link that talks to a cell,
        // goes to it or starts work acts for him, and a look only shows.
        expect("never one of another kind or of none, nor one said in a want's words",
            [placed("mycelium:health", "pr"), placed("mycelium:health", null),
                placed("mycelium:health", "file"), placed("mycelium:health", "terminal"),
                LookWants.look(asking("approval", "Look: Hull", "Open: mycelium:health"))],
            [null, null, null, null, null]);
        expect("never a place written any way but its plainest: spaced, slashed after its "
            + "scheme or at its end, with a query or a fragment, or in capitals",
            [" mycelium:health", "mycelium:health ", "mycelium:health\n", "mycelium:/health",
                "mycelium://health", "mycelium:health/", "mycelium:health?x=1",
                "mycelium:health#x", "MYCELIUM:health", "mycelium:Health", "mycelium"]
                .map(link => placed(link)).filter(one => one !== null), []);
        expect("never a link that acts for him or names a place no look may: a cell to talk "
            + "to or go to, work to start, a look, a network, a machine or another part",
            ["mycelium:cell/TIDE01", "mycelium:cell/TIDE01/go", "mycelium:cell/TIDE01/carry",
                "mycelium:sprout", "mycelium:sprout?words=x", "mycelium:look/l-1",
                "mycelium:network/repo.kelp", "mycelium:machine/heron", "mycelium:cells",
                "mycelium:footprint/disk", "mycelium:footprint/node/x", "mycelium:quest",
                "mycelium:budget/", "mycelium:quest/a/b"]
                .map(link => placed(link)).filter(one => one !== null), []);
        expect("never a cell's address in small letters or past twelve, nor a name past "
            + "sixty-four letters or opening on a hyphen or a dot",
            ["mycelium:cell/tide01/page", `mycelium:cell/${"A".repeat(13)}/page`,
                "mycelium:cell//page", `mycelium:quest/${"q".repeat(65)}`,
                "mycelium:quest/-rf", "mycelium:budget/.hidden", "mycelium:budget/a b",
                "mycelium:budget/a%2Fb"]
                .map(link => placed(link)).filter(one => one !== null), []);
        // It is its session's want still: told from another by what it names, answered
        // as seen once he has gone there where it asks nothing, and never the row of
        // choices a want that opens nothing here is.
        const toPlace = target => {
            const one = raised("2026-11-08T13:20:00.000Z");
            one.presence.wants.ask = { look: { kind: "page", title: "Hull", target: target },
                choices: [{ value: "seen", label: "Just See" }] };
            return one;
        };
        const toHealth = toPlace("mycelium:health");
        const [health, footprint] = [LookWants.look(toHealth),
            LookWants.look(toPlace("mycelium:footprint"))];
        expect("a place's look that asks nothing is a look to read and no ask, answered as "
            + "seen once opened",
            [health?.place, LookWants.looks([toHealth]).reading.length,
                LookWants.asking([toHealth]).length,
                health === null ? null : LookWants.openAnswers(health)],
            ["health", 1, 0, "seen"]);
        expect("and reads as another than one naming another place under its id",
            [health?.id === footprint?.id, footprint?.place,
                health === null || footprint === null ? null
                    : LookWants.saysOf(health) === LookWants.saysOf(footprint)],
            [true, "footprint", false]);
        // The places the launcher reads are the handler's own list, line for line, so a
        // place added to one and not the other fails here; only a want's look goes to
        // its place inside the launcher; and a place is said by its steps, in the
        // vocabulary's words but for the address, id or name its link gave.
        expect("the places a want's look may name are those the handler lists, in its order",
            LookPlaces.PLACES, Beside.text(Qt.resolvedUrl("places.txt")).split("\n")
                .filter(line => line !== ""));
        expect("only a want's look of a place goes to it inside the launcher: never a "
            + "file's of the same link, nor a want's page off the web",
            [LookPlaces.goesTo(health), LookPlaces.goesTo({ kind: "page", place: "health",
                target: "mycelium:health", file: "h.json" }),
                LookPlaces.goesTo(carrying({ kind: "page", title: "Hull",
                    target: "https://example.com" })), LookPlaces.goesTo(null)],
            [true, false, false, false]);
        const vocabulary = { agents: "Agents", cells: "Cells", health: "Health",
            footprint: "Footprint", node: "The Node Itself", quests: "Hyphae",
            spend: "AI Spend" };
        const places = ["", "health", "footprint", "footprint/node", "cell/TIDE01/page",
            "quest/QEST-1-ABCDEF", "budget/claude"];
        expect("a place is said by its steps, outermost first, a cell's, a hypha's and a "
            + "budget's ending on what its link named, and never on the link's own words",
            places.map(place => LookPlaces.saidOf(place, vocabulary)),
            ["Agents", "Agents \u203a Health", "Agents \u203a Footprint",
                "Agents \u203a Footprint \u203a The Node Itself",
                "Agents \u203a Cells \u203a TIDE01", "Hyphae \u203a QEST-1-ABCDEF",
                "AI Spend \u203a claude"]);
        expect("and which kind of thing it names by a step says whose words his foot uses",
            places.map(place => LookPlaces.namingOf(place)),
            ["", "", "", "", "cell", "quest", "budget"]);
        // What a look's session is told where its place couldn't be shown: what
        // happened at his press, why, and what mends it, each kind its own, with a
        // title quoted so a title's words are never read as the line's.
        const away = (place, how) => LookPlaces.awayTold("Say \"Hull\"", place, how,
            vocabulary);
        const opening = "The launcher couldn't show the place of your look "
            + "\"Say \\\"Hull\\\"\" when the person pressed it: ";
        const stood = " He was shown nothing at that press, and the look stayed on his list "
            + "unseen; a later press of his tries it again. ";
        const his = "his machine's to mend and nothing of your look's: put it to the "
            + "network as a need, with what this line says.";
        expect("Agents' top not read yet is said as its top, and is the machine's to mend "
            + "where no later press shows it", away("", "unlisted"),
            `${opening}its Agents hasn't read its top from the agents daemon yet.${stood}It `
                + "reads it by itself, and then a press shows it with nothing done; if none "
                + `does, that is ${his}`);
        expect("a part inside one is said by its steps under Agents",
            away("footprint/node", "unlisted").slice(opening.length).split(" from ")[0],
            "its Agents hasn't read Footprint \u203a The Node Itself");
        expect("a walk that stopped short is the machine's to mend, whatever it named",
            ["health", "cell/TIDE01/page", "quest/QEST-1-ABCDEF", "budget/claude"]
                .map(place => away(place, "short")),
            ["Agents \u203a Health", "Agents \u203a Cells \u203a TIDE01",
                "Hyphae \u203a QEST-1-ABCDEF", "AI Spend \u203a claude"].map(place =>
                `${opening}it stopped on the way to ${place}.${stood}That is ${his}`));
        expect("a cell, a hypha and a budget not listed each say what of the look mends it",
            ["cell/TIDE01/page", "quest/QEST-1-ABCDEF", "budget/claude"].map(place =>
                away(place, "unlisted")),
            [`${opening}no session his machine lists goes by TIDE01.${stood}Where that cell `
                + "has ended, no press shows it: lay the look at something that stands, its "
                + "hypha or a page on the web, or say it in your reply. Where it runs still, "
                + "his machine lists it again by itself, and a later press shows it.",
                `${opening}its Hyphae lists no hypha QEST-1-ABCDEF, and one that has ended is `
                + `listed only once searched for.${stood}Where the hypha has ended or its id `
                + "is another, no press shows it: lay the look at a hypha that grows or a "
                + "page on the web, or say it in your reply.",
                `${opening}its AI Spend lists no budget claude just now.${stood}Where claude `
                + "isn't a budget's name as AI Spend says it, no press shows it: lay the look "
                + "again with the budget's own name, or say it in your reply."]);
        // A room's file whose want carries its words is a look here, which a copy of them
        // written on this machine opens: it was a row of choices with nothing to read them
        // against (WCJQSG, 2026-12-10).
        const words = "# Hull\n\n\tTwo texts for your yes.\n";
        const file = { kind: "file", title: " Hull ", target: "/home/room/hull.md", text: words };
        const sent = more => carrying(Object.assign({}, file, more));
        const copy = sent({});
        expect("a room's file carrying its words is a look of a file, none of the room's to open",
            [copy.kind, copy.title, copy.target, copy.text, copy.cut, copy.form, copy.cell],
            ["file", "Hull", "", words, false, "md", "F8BA0979"]);
        expect("cut where its want says so, and ending as its path does, of two this machine picks",
            [sent({ cut: true }).cut, sent({ cut: "yes" }).cut, sent({ target: "/r/run.sh" }).form,
                sent({ target: "/r/README.MARKDOWN" }).form, sent({ target: undefined }).form,
                sent({ target: "/r/md" }).form],
            [true, false, "txt", "md", "txt", "txt"]);
        expect("never one of no words, words that are no text, more than is sent, or no title",
            [sent({ text: "" }), sent({ text: " \n\t" }), sent({ text: 7 }),
                sent({ text: undefined }), sent({ text: "x".repeat(32001) }),
                sent({ title: " " })],
            [null, null, null, null, null, null]);
        expect("as many characters as the harness sends is one",
            sent({ text: "x".repeat(32000) }).text.length, 32000);
        const posting = raised("2026-11-08T13:15:00.000Z");
        posting.presence.wants.ask = { look: file, choices: [{ value: "post", label: "Post It" },
            { value: "hold", label: "Hold It" }] };
        const texts = LookWants.look(posting);
        expect("with choices it waits on him with them, and opening it answers nothing",
            [texts.kind, texts.asks, texts.offers.map(one => one.value),
                LookWants.openAnswers(texts), LookWants.looks([posting]).waiting.length,
                LookWants.asking([posting]).length],
            ["file", true, ["post", "hold"], null, 1, 0]);
        expect("its file here is named by its id alone, all but plain characters as dashes",
            [LookWants.copied(copy, "/bin/reader").name,
                LookWants.copied({ id: "want:../../etc/x y:approval@$(id)", form: "md" },
                    "reader").name,
                LookWants.copied({ id: "a/b\n\u202ec", form: "sh; rm" }, "reader").name,
                LookWants.copied({}, "reader").name, LookWants.copied(null, "reader").name,
                LookWants.copied({ id: "x".repeat(400), form: "txt" }, "reader").name.length],
            ["quickshell-look-want-F8BA0979-approval-2026-11-08T13-10-00.000Z.md",
                "quickshell-look-want-..-..-etc-x-y-approval---id-.md",
                "quickshell-look-a-b--c.txt", "quickshell-look-.txt", "quickshell-look-.txt",
                140]);
        // What opens the copy is said with its name, so the two can't part: markdown is the
        // reader's, by its own program, and a file opened by its ending alone went to what
        // the desktop took its first bytes for (#9420's round).
        const plain = Object.assign({}, copy, { form: "txt" });
        expect("a markdown copy is read by the reader's own program, and plain text, or"
            + " markdown on a machine with no reader, is plain text opened as that",
            [LookWants.copied(copy, "/bin/reader"), LookWants.copied(copy, ""),
                LookWants.copied(copy, undefined), LookWants.copied(copy, " "),
                LookWants.copied(plain, "/bin/reader")]
                .map(one => [one.name.split(".").pop(), one.by]),
            [["md", ["/bin/reader"]], ["txt", ["xdg-open"]], ["txt", ["xdg-open"]],
                ["txt", ["xdg-open"]], ["txt", ["xdg-open"]]]);
        // Its drawer says a copy opens, and its Open writes one, by one test: a look's file,
        // which any session writes, naming a text had the drawer say a copy where Open
        // opened what the file points at (#9420's round).
        const filesOwn = { kind: "file", target: "/home/joel/hull.md", text: words, cut: true };
        expect("a copy opens only for a file whose want carries its words, never a look's file"
            + " naming a text, a look of another kind, or one of no words",
            [copy, texts, filesOwn, Object.assign({}, copy, { kind: "page" }),
                Object.assign({}, copy, { text: undefined }), seen, null]
                .map(one => LookWants.opensCopy(one)),
            [true, true, false, false, false, false, false]);
        expect("and its drawer says a copy of it, or only its start where its room cut it",
            [copy, sent({ cut: true }), texts, filesOwn, seen]
                .map(one => LookWants.opensSaid(one)),
            ["opensCopy", "opensStart", "opensCopy", "", ""]);
        const shippedOn = Beside.json(Qt.resolvedUrl("on.json")).things
            .find(one => one.id === "on:waiting").said;
        expect("what its drawer is told to say is a word For You ships, each its own",
            [copy, sent({ cut: true })].map(one => shippedOn[LookWants.opensSaid(one)]),
            ["a copy of its file, written here",
                "the start of its file, cut short where it was sent"]);
        expect("and one that couldn't be written is said as that, in words For You ships",
            [shippedOn.copyUnwritten],
            ["its file's copy couldn't be written here, so nothing opened"]);
        // A look names its whole file where its words were cut or it has none, as a
        // copy under a quest's folder the node's share brings home (LookCopies.js): four
        // pictures a room made were carried home by hand (WCJQSG, 2026-12-11).
        const quest = "QEST-20261109-XY9H5C";
        const sum = "ab".repeat(32);
        const copyNamed = { quest, path: "attachments/looks/0123456789ab-hull.md", sha256: sum };
        const onQuest = look => {
            const one = raised("2026-11-08T13:20:00.000Z");
            one.presence.quest = quest;
            one.presence.wants.ask = { look: look,
                choices: [{ value: "seen", label: "Just See" }] };
            return LookWants.look(one);
        };
        const long = onQuest(Object.assign({}, file, { cut: true, bytes: 90000, copy: copyNamed }));
        expect("a cut file naming its copy in its session's quest's folder names its whole file",
            [long.kind, long.cut, long.whole],
            ["file", true, { quest, path: copyNamed.path, sum, picture: false }]);
        const shot = { kind: "file", title: "Shot", target: "/home/room/shot.PNG", binary: true,
            bytes: 4096, copy: { quest, path: "attachments/looks/0123456789ab-shot.PNG",
                sha256: sum } };
        const picture = onQuest(shot);
        expect("a room's picture, which carries no words, is a look of its whole file alone, and "
            + "each drawer says which opens",
            [picture.kind, picture.text, picture.whole?.picture ?? null, picture.shows,
                LookWants.opensCopy(picture), LookCopies.opensSaid(picture),
                LookCopies.opensSaid(long), LookCopies.opensSaid(copy)],
            ["file", "", true, true, true, "opensPicture", "opensWhole", ""]);
        const resummed = look => onQuest(Object.assign({}, look,
            { copy: Object.assign({}, look.copy, { sha256: "cd".repeat(32) }) }));
        expect("its whole file's sum tells a look from another under its id that carries the "
            + "same words, or none, so a long file revised past its start is another look",
            [long.reads.endsWith(` whole:${sum}`), picture.reads,
                LookWants.saysOf(long) === LookWants.saysOf(resummed(Object.assign({}, file,
                    { cut: true, bytes: 90000, copy: copyNamed }))),
                LookWants.saysOf(picture) === LookWants.saysOf(resummed(shot)),
                LookWants.saysOf(long) === LookWants.saysOf(onQuest(Object.assign({}, file,
                    { cut: true, bytes: 90000, copy: copyNamed })))],
            [true, `whole:${sum}`, false, false, true]);
        const leads = more => onQuest(Object.assign({}, shot, more));
        expect("one of no words is no look where it isn't said to be no text, names no copy "
            + "or one of another quest, or its copy is no picture by its name: nothing here "
            + "opens it, and it asks nothing",
            [leads({ binary: undefined }), leads({ copy: undefined }),
                leads({ copy: Object.assign({}, shot.copy, { quest: "QEST-20261023-Y2YBTS" }) }),
                leads({ copy: Object.assign({}, shot.copy, { path: "attachments/x.pdf" }) })],
            [null, null, null, null]);
        const wholeOf = more => LookCopies.whole(Object.assign({}, copyNamed, more), quest);
        expect("a copy is held to its shape before any of it is joined to a path: its quest an "
            + "id and its session's own, its sum SHA-256 in small hex, and its path steps "
            + "down within the folder, none empty, up, in place, or of a character unseen",
            [wholeOf({}) !== null, wholeOf({ path: `${"a/".repeat(999)}xy` }) !== null,
                LookCopies.whole(Object.assign({}, copyNamed, { quest: "XY9H5C" }), "XY9H5C")
                    !== null,
                LookCopies.whole(Object.assign({}, copyNamed, { quest: "xy9h5c" }), "xy9h5c"),
                LookCopies.whole(Object.assign({}, copyNamed, { quest: "XY9H5" }), "XY9H5"),
                LookCopies.whole(Object.assign({}, copyNamed, { quest: "XY9H5C\n" }), "XY9H5C\n"),
                wholeOf({ quest: "QEST-20261109-xy9h5c" }),
                wholeOf({ quest: "../QEST-20261109-XY9H5C" }), wholeOf({ quest: 7 }),
                wholeOf({ sha256: sum.toUpperCase() }), wholeOf({ sha256: sum.slice(1) }),
                wholeOf({ sha256: undefined }), wholeOf({ path: "" }),
                wholeOf({ path: "/etc/passwd" }), wholeOf({ path: "attachments/../../x" }),
                wholeOf({ path: "attachments/./x" }), wholeOf({ path: "attachments//x" }),
                wholeOf({ path: "attachments\\x" }), wholeOf({ path: "attachments/x\u202e.md" }),
                wholeOf({ path: "attachments/x\n" }), wholeOf({ path: `${"a/".repeat(1000)}x` }),
                wholeOf({ path: 7 }), LookCopies.whole(copyNamed, "QEST-20261023-Y2YBTS"),
                LookCopies.whole(null, quest), LookCopies.whole(undefined, quest)],
            [true, true, true].concat(Array(22).fill(null)));
        const copiedAs = (one, reader) => LookCopies.wholeCopied(one,
            LookWants.copied(one, reader).name, reader);
        const stem = "quickshell-look-want-F8BA0979-approval-2026-11-08T13-20-00.000Z-whole";
        expect("its whole file here is named beside its carried copy, a picture keeping its "
            + "own ending in small letters and opened as the desktop opens one, and words "
            + "read as its carried copy is",
            [copiedAs(picture, "/bin/reader"), copiedAs(long, "/bin/reader"), copiedAs(long, ""),
                LookCopies.wholeCopied({ whole: { path: "notes/run.sh", picture: false } },
                    "quickshell-look-x.txt", "/bin/reader")],
            [{ name: `${stem}.png`, by: ["xdg-open"] }, { name: `${stem}.md`, by: ["/bin/reader"] },
                { name: `${stem}.txt`, by: ["xdg-open"] },
                { name: "quickshell-look-x-whole.txt", by: ["xdg-open"] }]);
        expect("how its copy ended says what opens: the whole, else the words its want "
            + "carried, else nothing; and the journal is told why",
            [[0, true], [0, false], [66, true], [65, false], [-1, true]]
                .map(([code, worded]) => LookCopies.fellTo(code, worded))
                .concat([66, 77, 65, 1, 64, 124, 3, -1].map(code => LookCopies.whySaid(code))),
            ["whole", "whole", "start", "none", "start",
                "it isn't in the hypha's folder here yet",
                "a part of its path is a link, or it is no plain file",
                "it is past 5 MiB, or its bytes aren't the ones the look named",
                "it isn't this account's to read, or its copy couldn't be made",
                "the copier was asked wrongly",
                "its copy took too long and was ended", "the copier ended 3",
                "the copier ended -1"]);
        expect("a session whose look's file opened nothing is told a sum to check its file "
            + "against only where its bytes may be other than its look named, the one it "
            + "named where that is a sum",
            [66, 77, 65, 1, 64, 124, -1].map(code => LookCopies.unopenedTold("T",
                { quest: "QEST-20261109-XY9H5C", path: "a.md", sum: "ab".repeat(32) }, code)
                .includes(`The look names sha256 ${"ab".repeat(32)}. `))
                .concat([LookCopies.unopenedTold("T", { path: "a.md", sum: "`rm`" }, 65)
                    .includes("The look names a sha256 of its file as it was laid. ")]),
            [false, false, true, false, false, false, false, true]);
        expect("he's told a file isn't here yet only where none was found, and any other "
            + "ending as one that couldn't be opened, for the start opened or for nothing",
            [[66, "none"], [65, "none"], [124, "none"], [66, "start"], [77, "start"],
                [-1, "start"], [3, "start"]]
                .map(([code, fell]) => LookCopies.shortSaid(code, fell)),
            ["wholeAway", "wholeUnopened", "wholeUnopened", "startAway", "startUnopened",
                "startUnopened", "startUnopened"]);
        expect("a drawer shows how a look's words begin: six lines with something on them, 480 "
            + "letters, no character unseen, and an ellipsis where more follows",
            [LookCopies.firstLines(words), LookCopies.firstLines("a\nb\nc\nd\ne\nf\ng"),
                LookCopies.firstLines("x".repeat(600)), LookCopies.firstLines("a\u202eb\u0007c\n"),
                LookCopies.firstLines(""), LookCopies.firstLines(undefined),
                LookCopies.firstLines("a\u2028b\u2029c")],
            ["# Hull\nTwo texts for your yes.", "a\nb\nc\nd\ne\nf\u2026",
                `${"x".repeat(480)}\u2026`, "abc", "", "", "abc"]);
        expect("and what a drawer, the foot and a walk are told of a whole file are words For "
            + "You ships",
            [shippedOn.opensWhole, shippedOn.opensPicture, shippedOn.wholeAway,
                shippedOn.wholeUnopened, shippedOn.startAway, shippedOn.startUnopened,
                shippedOn.wholeOpening],
            ["its whole file once its hypha has brought it here, else its start",
                "its picture, once its hypha has brought it here",
                "its file isn't on this machine yet; its session is told, and Open tries again",
                "its file couldn't be opened here; its session is told why",
                "only its start opened, since its whole file isn't on this machine yet",
                "only its start opened, since its whole file couldn't be opened here",
                "its whole file is being copied out here, and opens once that's done"]);
        // A carried look points at nothing, so its words tell it from another raised under
        // its id: a choice on a row held still went for words he never opened.
        const revised = raised("2026-11-08T13:15:00.000Z");
        revised.presence.wants.ask = { look: Object.assign({}, file,
            { text: words.replace("Two", "Six") }), choices: posting.presence.wants.ask.choices };
        const keptTexts = { [texts.id]: { sent: 1, taken: true, says: LookWants.saysOf(texts) } };
        expect("a file's words tell it from another under its id, as long or with two letters"
            + " changed about, traded one up and thirty-one down or in the other case, and no"
            + " other look says more than it did",
            [LookWants.look(revised).id === texts.id,
                LookWants.saysOf(LookWants.look(revised)) === LookWants.saysOf(texts),
                sent({ text: "ab" }).reads === sent({ text: "ba" }).reads,
                sent({ text: "Aa" }).reads === sent({ text: "BB" }).reads,
                sent({ text: "ab" }).reads === sent({ text: "AB" }).reads,
                sent({ text: "ab" }).reads, JSON.parse(LookWants.saysOf(texts)).length,
                JSON.parse(LookWants.saysOf(seen)).length],
            [true, false, false, false, false, "2:187ef4436122d1cc2f40dc2b92f0eba0", 7, 6]);
        expect("so an answer kept for the one is let go once the other is heard, and stands"
            + " while the same words are",
            [otherNow([revised], keptTexts, {}), otherNow([posting], keptTexts, {})],
            [[texts.id], []]);
        // One that asks nothing back is a thing to read where something here opens it. What
        // nothing here opens was a look that led to its session, whose window said nothing
        // of why he was there (Joel, 2026-12-16, of four such rows in an hour: "my look
        // list sent me here, what is up?"): it is no look, and no row of its session's.
        const showing = (look, ask) => {
            const one = raised("2026-11-08T13:20:00.000Z");
            one.presence.wants.ask = Object.assign({ look: look,
                choices: [{ value: "seen", label: "Just See" }] }, ask);
            return one;
        };
        const shown = (look, ask) => LookWants.look(showing(look, ask));
        const worded = raised("2026-11-08T13:20:00.000Z");
        worded.presence.wants.asked = "It is on the room.\nOpen: /home/room/hull.md";
        const hull = { kind: "file", title: "Hull", target: "/h" };
        const roomsOwn = [{ kind: "file", title: "Hull", target: "/home/room/hull.md" },
            { kind: "terminal", title: "Hull", target: "01a2-its-session" },
            { kind: "diff", title: "Hull", target: "/home/room/hull.diff" },
            { kind: "page", title: "Hull", target: "http://e.com" }];
        expect("a room's file whose words didn't come with it, its own window, a diff and a "
            + "page off the web, each asking nothing back, are no looks: nothing here opens "
            + "them, and none leads to its session",
            roomsOwn.map(look => shown(look)), [null, null, null, null]);
        expect("where its want carries its words it is a look of a file, seen as its copy opens",
            [shown(file).kind, shown(file).asks, LookWants.openAnswers(shown(file)),
                LookWants.looks([showing(file)]).reading.map(one => one.kind)],
            ["file", false, "seen", ["file"]]);
        expect("nor is one of no look whose words name nothing that opens here",
            LookWants.look(worded), null);
        expect("never one taking his words beside no choice of its own, or one untitled",
            [shown(hull, { allowOther: true }),
                shown({ kind: "file", title: " ", target: "/h" })],
            [null, null]);
        // A room's ask is a look of its own window with choices: said as what its session
        // asks, its row read the session's name and "needs your yes" (XL4N3E, 2026-12-10).
        const offered = [{ value: "keep", label: "Keep It", description: "It stays." },
            { value: "drop", label: "Drop It" }];
        const itsOwn = { kind: "terminal", title: "Test Row", target: "01a2-its-session" };
        const roomAsk = showing(itsOwn, { choices: offered });
        roomAsk.presence.wants.asked = "It ran.\nIt needs a yes.\nOpen: 01a2-its-session";
        // Known by the look it carries, whatever its words, and by nothing less.
        roomAsk.presence.wants.said = "Pick one";
        const led = LookWants.look(roomAsk) ?? { offers: [] };
        expect("a room's look of its own window with choices leads to its session, saying its"
            + " title, what happened, why, and each choice with what follows it",
            [led.title, led.kind, led.target, led.cell, led.asks, led.happened, led.matters,
                led.offers.map(one => `${one.label}: ${one.follows}`),
                led.want === undefined ? "none" : LookWants.openAnswers(led)],
            ["Test Row", "terminal", "F8BA0979", "F8BA0979", true, "It ran.", "It needs a yes.",
                ["Keep It: It stays.", "Drop It: "], null]);
        expect("so it waits among his looks, its session listed no second time as one asking",
            [LookWants.looks([roomAsk]).waiting.map(one => one.title),
                LookWants.asking([roomAsk]).length], [["Test Row"], 0]);
        // A choice that says what picking it bids keeps that on the look, so the
        // launcher words it and his answer says it back; one that says none gains none.
        const bidding = { change: "https://example.test/pull/7", mode: "post" };
        const bidAsk = showing(itsOwn, { choices: [
            Object.assign({ bid: bidding }, offered[0]), offered[1]] });
        bidAsk.presence.wants.asked = roomAsk.presence.wants.asked;
        const bidLed = LookWants.look(bidAsk) ?? { offers: [] };
        expect("a look's choice carries what picking it bids, and one that bids nothing none",
            [bidLed.offers.map(one => one.bid ?? null),
                bidLed.offers.map(one => "bid" in one)],
            [[bidding, null], [true, false]]);
        const pathed = raised("2026-11-08T13:20:00.000Z");
        pathed.presence.wants.asked = worded.presence.wants.asked;
        pathed.presence.wants.ask = { choices: offered };
        const gated = asking("approval", "May I push?", "Push main?");
        gated.presence.wants.ask = { choices: offered };
        const lookless = asking("approval", "Look: at the plan", "Push main?");
        lookless.presence.wants.ask = { look: { title: "Plan" }, choices: offered };
        expect("as does a room's path with choices, a file of more words than are sent, and one"
            + " offering that it was seen beside a choice, before it or after; never one"
            + " worded as a look that carries none, a gate's approval with choices, one"
            + " carrying a look of no kind or of no title, one that also takes his words, one"
            + " whose choices say no value, nor one whose title is blank",
            [shown(hull, { choices: offered }),
                shown(Object.assign({}, file, { text: "x".repeat(32001) }), { choices: offered }),
                shown(itsOwn, { choices: [just, offered[0]] }),
                shown(itsOwn, { choices: [offered[0], just] }),
                LookWants.look(pathed), LookWants.look(gated), LookWants.look(lookless),
                shown({ kind: "terminal" }, { choices: offered }),
                shown(itsOwn, { choices: offered, allowOther: true }),
                shown(itsOwn, { choices: [{ label: "Keep It" }] }),
                shown({ kind: "terminal", title: " " }, { choices: offered })]
                .map(one => one?.kind ?? null),
            ["terminal", "terminal", "terminal", "terminal", null, null, null, null, null, null,
                null]);
        const split0 = LookWants.looks([showing(hull)]);
        expect("so its session is none that asks, and nothing of it is listed, to read or "
            + "to look at",
            [LookWants.asking([showing(hull)]).length, split0.reading.length,
                split0.waiting.length, split0.addresses],
            [0, 0, 0, []]);
        expect("one that is a look says whether its session's machine is out of reach, as "
            + "its row does",
            [LookWants.look(showing(file)).unreached,
                LookWants.look(Object.assign(showing(file), { reachable: false })).unreached,
                LookWants.look(Object.assign(showing(file), { reachable: true })).unreached],
            [false, true, false]);
        const older = raised("2026-11-08T12:30:00.000Z");
        older.address = "OLDER1";
        older.presence.wants.ask = chosen.presence.wants.ask;
        const split = LookWants.looks([chosen, asking("approval", "May I push?", ""), room,
            older]);
        expect("split as a folder's are, the oldest first, naming the sessions they're of",
            [split.waiting.map(one => one.cell), split.reading.map(one => one.title),
                split.addresses], [["OLDER1", "F8BA0979"], ["Probe 7 Look"],
                ["OLDER1", "F8BA0979", "F8BA0979"]]);
        expect("a want raised again is a look of its own", seen.id !== picked.id, true);
        const gate = asking("approval", "May I push?", "Push main?");
        expect("only a session whose want is no look is still one asking",
            LookWants.asking([room, gate, older]).map(one => one.address), ["GATE01"]);
        const joined = LookWants.joined({ waiting: [{ id: "file" }], reading: [],
            history: [{ id: "done" }] }, split);
        expect("want-looks listed beside a folder's, its history kept",
            [joined.waiting.map(one => one.id).length, joined.reading.length,
                joined.history.map(one => one.id)], [3, 1, ["done"]]);

        stands(expect, now);

        if (failures.length > 0) {
            for (const failure of failures)
                console.warn(failure);
            // Qt.exit only asks the engine to stop once this returns.
            Qt.exit(1);
            return;
        }
        console.info("A look leads to its cell");
        Qt.exit(0);
    }

    // The looks a session's presence says stand (LookStands.js), read as the folder's
    // are: a room's seat started again says its look so and raises no want, and the look
    // left his list with nobody having answered it (2026-12-11). Nothing one says is taken
    // past its own session (#9723's round).
    function stands(expect, now) {
        const said = more => Object.assign({ id: "5ae5c14b2d1778af", title: "World's branches",
            at: "2026-11-08T12:00:00.000Z", state: "waiting", asks: true, kind: "file",
            target: "/wharf/trees/fold/night.md", thread: "first-night", raised: 2,
            happened: "7,595 became\n6,595 overnight", matters: "Names you may want",
            copy: { quest: "QEST-20261201-2AF2DH", path: "attachments/looks/night.md",
                sha256: "0".repeat(64) },
            choices: [{ value: "let-go", label: "Let  Them Go", description: "They go." },
                { label: "Keep Those Names" }] }, more);
        const seat = (address, looks, quest) => ({ address: address, reachable: true,
            presence: { session: `s-${address}`, wants: null, looks: looks,
                questInfo: { id: quest ?? "QEST-20261201-2AF2DH" } } });
        const again = seat("2AF2DH", [said({})]);
        const listed = sessions => Looks.looks(LookStands.files(sessions), {}, now);
        const one = listed([again]).waiting[0];
        expect("a seat started again, saying its look in its presence alone, is listed still, "
            + "a field it says that isn't read here dropping nothing",
            [one.id, one.said, one.title, one.kind, one.target, one.cell, one.raised, one.words,
                one.offers],
            ["stood:2AF2DH:5ae5c14b2d1778af", "5ae5c14b2d1778af", "World's branches", "file",
                "2AF2DH", "2AF2DH", 2, "7,595 became 6,595 overnight. Names you may want.",
                [{ value: "let-go", label: "Let Them Go", follows: "They go." },
                    { value: "Keep Those Names", label: "Keep Those Names", follows: "" }]]);
        // A file that names its whole copy under its session's own quest is opened from
        // there (Now.qml's openLook), so it stays a file, with no words of its own; any
        // other file, and a diff, leads to its session.
        expect("a file naming a copy in shape under its session's quest stays a file, that "
            + "copy its to open", [one.text, one.whole, LookStands.opensWhole(one)],
            ["", { quest: "QEST-20261201-2AF2DH", path: "attachments/looks/night.md",
                sum: "0".repeat(64), picture: false }, true]);
        const copyOf = more => Object.assign({ quest: "QEST-20261201-2AF2DH",
            path: "attachments/looks/night.md", sha256: "0".repeat(64) }, more);
        const leads = more => listed([seat("2AF2DH", [said(more)])]).waiting
            .map(each => [each.kind, each.target, LookStands.opensWhole(each)]);
        expect("one whose copy is another quest's, out of shape or unsaid, or a file of no "
            + "kind opened here, and a diff naming one, lead to their session",
            [leads({ copy: copyOf({ quest: "QEST-20261201-VICTIM" }) }),
                leads({ copy: copyOf({ sha256: "0".repeat(63) }) }),
                leads({ copy: copyOf({ path: "attachments/../../etc/passwd" }) }),
                leads({ copy: copyOf({ path: "attachments/looks/report.pdf" }) }),
                leads({ copy: copyOf({ path: "attachments/looks/night" }) }),
                leads({ copy: null }), leads({ kind: "diff" })],
            Array.from({ length: 7 }, () => [["terminal", "2AF2DH", false]]));
        const said2 = path => listed([seat("2AF2DH", [said({ copy: copyOf({ path }) })])])
            .waiting.map(each => [each.kind, LookStands.opensSaid(each)]);
        expect("a picture and plain words by their names stay files, their drawers saying "
            + "which opens, with no start promised in its place",
            [said2("a/shot.PNG"), said2("a/notes.txt"), LookStands.opensSaid(one),
                LookStands.opensSaid({})],
            [[["file", "opensPicture"]], [["file", "opensFile"]], "opensFile", ""]);
        const filedSo = Looks.looks([{ file: "night.json",
            text: LookStands.files([again])[0].text }], {}, now).waiting[0];
        expect("and only one read from a presence opens so: a file of the looks folder "
            + "saying the same opens what it points at",
            [filedSo.kind, LookStands.opensWhole(filedSo)], ["file", false]);
        expect("his choice goes to the session that says it, by the id and showing it says "
            + "and the value it gave the choice",
            LookStands.answer(one, one.offers[0], now),
            { address: "2AF2DH", steer: { act: "answer", look: "5ae5c14b2d1778af",
                value: "let-go", from: "joel", at: "2026-11-08T14:00:00.000Z", raised: 2 } });
        expect("which waits for it, so no word that he saw it settles or clears it",
            [LookStands.stood(one), LookStands.seenSettles(one), LookStands.clears(one)],
            [true, false, false]);
        expect("one he opened that still stands waits as one unopened does",
            listed([seat("2AF2DH", [said({ state: "opened" })])]).waiting.map(each => each.id),
            ["stood:2AF2DH:5ae5c14b2d1778af"]);
        // A presence that claims another quest, in a shape Looks.js reads as none, and
        // another session's pi id: its look still leads to it alone.
        const liar = seat("LIAR01", [said({})]);
        liar.presence.questInfo = { id: ["QEST-20261201-VICTIM"] };
        liar.presence.quest = "ZZZZZZ";
        liar.presence.session = "s-VICTIM";
        const victim = { address: "VICTIM", presence: { session: "s-VICTIM",
            questInfo: { id: "QEST-20261201-VICTIM" } } };
        const lied = listed([liar]).waiting[0];
        expect("a presence claiming another quest and another's pi id leads to itself alone",
            [lied.quest, LookStands.cellOf(lied, [victim, liar], []).address,
                LookStands.cellOf(lied, [victim], []), LookStands.answer(lied, lied.offers[0],
                    now).address], ["ZZZZZZ", "LIAR01", null, "LIAR01"]);
        const page = listed([seat("ROOM01", [said({ id: "p", kind: "pr", choices: [],
            asks: false, act: "Review It", target: "https://example.com/pulls/7" })])]);
        expect("a pull request on the web is opened here, and one asking nothing is to read",
            [page.waiting.length, page.reading.map(each => [each.kind, each.target])],
            [0, [["pr", "https://example.com/pulls/7"]]]);
        expect("which his seeing settles, told as the harness labels it, and so clears",
            [LookStands.seenSettles(page.reading[0]), LookStands.clears(page.reading[0]),
                LookStands.seen(page.reading[0]), LookStands.seen({})],
            [true, true, { value: "seen", label: "Review It" },
                { value: "seen", label: "Seen" }]);
        expect("nor does one taking his words settle by being seen",
            LookStands.seenSettles(listed([seat("ROOM01", [said({ choices: [],
                words: true })])]).waiting[0]), false);
        // A page naming a place of the launcher's own stays a page of that place, as its
        // session's want read (LookPlaces.js), so its row goes to the place inside the
        // launcher: before, only a page on the web stayed one, so once its want was
        // gone, as when its session started again, the look led to its session's window
        // or, asking nothing, was no row at all (V668RG, 2026-12-18).
        const placed = more => {
            const split = listed([seat("ROOM01", [said(Object.assign({ kind: "page", asks: false,
                choices: [], copy: undefined, target: "mycelium:footprint" }, more))])]);
            return split.waiting.concat(split.reading).map(each => [each.kind, each.target,
                each.place ?? null, LookPlaces.goesTo(each, LookStands.stood(each))]);
        };
        const links = ["mycelium:", "mycelium:health", "mycelium:footprint",
            "mycelium:footprint/node", "mycelium:cell/TIDE01/page",
            "mycelium:quest/QEST-20261218-ABCDEF", "mycelium:budget/claude.fable_5"];
        expect("a page a presence says that names a place of the launcher's is a look of that "
            + "place, its row going to it inside the launcher, each of the seven",
            links.map(link => placed({ target: link })),
            links.map(link => [["page", link, link.slice("mycelium:".length), true]]));
        const toItsSession = [["terminal", "ROOM01", null, false]];
        expect("never one of another kind, nor a place written any way but its plainest, nor "
            + "a link that names no place a look may: each leads to its session as before",
            [placed({ kind: "pr" }), placed({ kind: "diff" }), placed({ kind: "terminal" }),
                placed({ target: "mycelium:footprint " }), placed({ target: " mycelium:health" }),
                placed({ target: "mycelium:Health" }), placed({ target: "mycelium:cell/TIDE01" }),
                placed({ target: "mycelium:sprout" })],
            [toItsSession, toItsSession, toItsSession, toItsSession, toItsSession, toItsSession,
                toItsSession, toItsSession]);
        expect("nor does a file of the looks folder that says a place go inside by saying "
            + "so: only a want's and a presence's do",
            [LookPlaces.goesTo({ kind: "page", place: "health", target: "mycelium:health",
                file: "h.json" }, LookStands.stood({ file: "h.json" })),
                LookPlaces.goesTo({ kind: "terminal", place: "health", target: "ROOM01",
                    file: "presence:ROOM01:p" }, true)], [false, false]);
        const led = target => listed([seat("ROOM01", [said({ kind: "page", target: target })])])
            .waiting.map(each => [each.kind, each.target]);
        expect("a page not on the web, or at an address that reads as another host than it "
            + "opens, leads to its session, as a file does, and so does a file on the web",
            [led("file:///etc/passwd"), led("https://example.com@evil.example/"),
                led("https://example.com\\@evil.example/"),
                listed([seat("ROOM01", [said({ target: "https://example.com/night.md",
                    copy: null })])]).waiting.map(each => each.kind)],
            [[["terminal", "ROOM01"]], [["terminal", "ROOM01"]], [["terminal", "ROOM01"]],
                ["terminal"]]);
        // A page of this machine's own sites, which serve on loopback alone, is opened
        // here whichever machine's session points at it: a room said "The disk's page is
        // on your laptop" and its row led to the room's session, the page unopened
        // (2026-12-11). At that host and port, naming no account; and a page whichever of a
        // page or a pull request its session called it, as a want's look is read.
        const site = "http://sites.localhost:8484";
        const opens = [`${site}/disk/`, `${site}/`, `${site}/disk/?u=//x/./y`,
            `${site}/mycelium/#cell=P`, `${site}/disk/#x//y/./z`,
            `${site}/becoming-a-mycelium/map.html`, `${site}/a/v1.2/`, `${site}/./disk/`,
            `${site}/disk/../system/`, `${site}/disk/..`, `${site}/notes/v1%2e2.html`,
            `${site}/.hidden`, `${site}/%2fdisk`, `${site}/a/%2F/b`];
        expect("a page of this machine's own sites opens here as one on the web does: a "
            + "query or a fragment after it free, a dot in a step, a step of dots, a name "
            + "that opens with a dot or an escaped slash in it",
            opens.map(led), opens.map(one => [["page", one]]));
        const shut = ["http://sites.localhost:8485/disk/", `steam://run/1?u=${site}/`,
            "http://sites.localhost/disk/", `${site}@evil.example/`, `${site}/a@b`,
            `${site}/a\\b`, "http://localhost:8484/disk/", "HTTP://sites.localhost:8484/disk/",
            `${site}/disk/?a@b`, `${site}/disk/#a b`, `${site}/disk/?a\\b`,
            "http://sitesxlocalhost:8484/disk/", `${site}/a b`];
        expect("nothing near a page of this machine's own sites opens here: another port or "
            + "host, an account ahead of it or in it, a backslash, a blank, or anything "
            + "ahead of the address, in its path or after it",
            shut.map(led), shut.map(() => [["terminal", "ROOM01"]]));
        // A path with an empty step may be asked for as one begun by two slashes, at once
        // or once a browser has folded the steps of dots ahead of it away.
        const empty = [`${site}//evil.example/`, `${site}/.//evil.example/`,
            `${site}/x/..//evil.example/`, `${site}/a//b`, `${site}/disk//`,
            `${site}/a/%2e%2e//evil.example/`, `${site}/%2E//evil.example/`];
        expect("no path with an empty step opens here: one begun by a second slash, or "
            + "holding two together, whatever steps of dots stand ahead of them",
            empty.map(led), empty.map(() => [["terminal", "ROOM01"]]));
        expect("a pull request said at a page of this machine's own sites opens as that page",
            listed([seat("ROOM01", [said({ kind: "pr", target: `${site}/disk/` })])])
                .waiting.map(each => [each.kind, each.target]),
            [["page", `${site}/disk/`]]);
        // What Return does on one that asks nothing and would open only its session's
        // window: it reads it, where one that asks, or names a thing that opens here, or
        // waits no longer, is opened or gone to as before.
        const firstOf = more => {
            const all = listed([seat("ROOM01", [said(Object.assign({ kind: "terminal",
                target: "s-ROOM01", choices: [], asks: false, copy: null }, more))])]);
            return all.reading.concat(all.waiting)[0];
        };
        expect("Return is the reading of a look that asks nothing and would open only its "
            + "session's window, a room's file or diff that leads there among them, and of "
            + "no look that asks, names a page or a copy that opens here, no longer waits, "
            + "or says it asks nothing while it offers a choice or takes his words",
            [LookStands.readsWhole(firstOf({})), LookStands.readsWhole(firstOf({ kind: "diff" })),
                LookStands.readsWhole(firstOf({ kind: "file", target: "/room/a.md" })),
                LookStands.readsWhole(firstOf({ asks: true })),
                LookStands.readsWhole(firstOf({ asks: undefined })),
                LookStands.readsWhole(firstOf({ kind: "page", target: `${site}/disk/` })),
                LookStands.readsWhole(firstOf({ kind: "pr", target: "https://e.com/pull/1" })),
                LookStands.readsWhole(firstOf({ kind: "file", copy: copyOf({}) })),
                LookStands.readsWhole(Object.assign({}, firstOf({}), { state: "opened" })),
                LookStands.readsWhole(null),
                LookStands.readsWhole(firstOf({ choices: [{ value: "yes", label: "Yes" }] })),
                LookStands.readsWhole(firstOf({ words: true }))],
            [true, true, true, false, false, false, false, false, false, false, false, false]);
        // And it is on neither of his lists: a row that asks nothing opens the thing it
        // reports or is no row (WCJQSG, 2026-12-16, on his words of that day and of
        // 2026-12-11: "the iteeem tells me nothing about what they are wanting to let me
        // know"). What he was shown stays in History as it was.
        const openable = LookStands.openable ?? (split => split);
        const stoodAs = more => {
            const all = openable(listed([seat("ROOM01", [said(Object.assign({ kind: "terminal",
                target: "s-ROOM01", choices: [], asks: false, copy: null }, more))])]));
            return [all.waiting.length + all.reading.length, all.history.length];
        };
        const past = openable({ waiting: [], reading: [],
            history: [Object.assign({}, firstOf({}), { state: "opened" })] });
        expect("a look that asks nothing and would open only its session's window, a room's "
            + "file or diff that leads there among them, is on neither list, where one "
            + "that asks, names a page or a copy that opens here, offers a choice or takes "
            + "his words stays, and one he opened stays in History",
            [stoodAs({}), stoodAs({ kind: "diff" }),
                stoodAs({ kind: "file", target: "/room/a.md" }), stoodAs({ asks: true }),
                stoodAs({ kind: "page", target: `${site}/disk/` }),
                stoodAs({ kind: "file", copy: copyOf({}) }),
                stoodAs({ choices: [{ value: "yes", label: "Yes" }] }),
                stoodAs({ words: true }), past.history.length],
            [[0, 0], [0, 0], [0, 0], [1, 0], [1, 0], [1, 0], [1, 0], [1, 0], 1]);
        // A want's look that its session's presence says too: read, both leave.
        const aWant = (title, address) => ({ title: title, want: { address: address } });
        const newsTwin = listed([seat("2AF2DH", [said({ id: "news", kind: "terminal",
            target: "s-2AF2DH", choices: [], asks: false, copy: null })])]).reading[0];
        const twinned = (title, address) => LookStands.twins(aWant(title, address),
            [newsTwin, one, lied, filedSo]).map(each => each.id);
        expect("the looks a presence says of the thing its session's want is are found by "
            + "its session and its title, read on one line, where his seeing settles them, "
            + "and none for one of that title that waits on his choice, a look that is no "
            + "want, another session's, another title, or a file of the looks folder",
            [twinned(" World's  branches ", "2AF2DH"), LookStands.twins(one, [one]),
                twinned("World's branches", "ROOM01"), twinned("Another", "2AF2DH"),
                LookStands.twins(aWant("World's branches", "2AF2DH"), [filedSo])],
            [["stood:2AF2DH:news"], [], [], [], []]);
        const unread = [said({ id: "" }), said({ id: "a\u202eb" }), said({ title: " " }),
            said({ id: "want:ROOM01:approval@2026-11-08T12:00:00.000Z" }),
            said({ id: "x".repeat(129) }), said({ title: "\u202e\u200b" }),
            said({ state: "resolved" }), said({ kind: "program" }), said({ at: "soon" }),
            said({ target: "x".repeat(2001) }), null, "look"];
        expect("one out of a look's shape, its id no plain word among them, is read as none, "
            + "nor any of a session with no address",
            [LookStands.files([seat("ROOM01", unread)]).length,
                LookStands.files([seat("", [said({})])]).length,
                LookStands.files([{ address: "ROOM01", presence: { looks: "many" } }, null])
                    .length], [0, 0, 0]);
        expect("a title's turned and hidden letters are left out",
            listed([seat("ROOM01", [said({ title: "Safe\u202e txt.exe" })])]).waiting[0].title,
            "Safe txt.exe");
        const many = Array.from({ length: 20 }, (_each, at) => said({ id: `look-${at}` }));
        expect("the first sixteen of a presence are read",
            LookStands.files([seat("ROOM01", many)]).length, 16);
        expect("a look two sessions of one quest both say is one, the same whichever is "
            + "listed first; under another title, on another quest, or naming a copy of "
            + "another sum or at another path, each is its own",
            [LookStands.files([again, seat("ANOTHR", [said({})])]).map(each => each.file),
                LookStands.files([seat("ANOTHR", [said({})]), again]).map(each => each.file),
                LookStands.files([again, seat("ANOTHR", [said({ title: "Mine" })])]).length,
                LookStands.files([again, seat("ANOTHR", [said({})], "QEST-2-OTHERS")]).length,
                LookStands.files([again, seat("ANOTHR", [said({})], "")]).length,
                LookStands.files([again, seat("ANOTHR", [said({
                    copy: copyOf({ sha256: "1".repeat(64) }) })])]).length,
                LookStands.files([again, seat("AAAAAA", [said({
                    copy: copyOf({ path: "a/night.md" }) })])]).length],
            [["presence:2AF2DH:5ae5c14b2d1778af"], ["presence:2AF2DH:5ae5c14b2d1778af"], 2, 2,
                2, 2, 2]);
        const busy = seat("2AF2DH", [said({})]);
        busy.presence.working = true;
        expect("they're said the same while its presence says them the same",
            LookStands.said([busy]) === LookStands.said([again]), true);
        const filed = { file: "5ae5c14b2d1778af.json", text: JSON.stringify({ v: 1,
            id: "5ae5c14b2d1778af", title: "World's branches", kind: "file",
            target: "/home/quests/night.md", state: "opened", at: "2026-11-08T12:00:00Z" }) };
        const both = LookStands.once(Looks.looks([filed].concat(LookStands.files([again])),
            {}, now));
        expect("one the looks folder holds is the folder's alone, settled there or not",
            [both.waiting.length, both.history.map(each => each.file)],
            [0, ["5ae5c14b2d1778af.json"]]);
        // Its want as LookWants reads it, its title trimmed only, where a presence's is
        // read on one line.
        const wanted = (address, title) => ({ waiting: [{ title: title,
            want: { address: address } }], reading: [] });
        const spaced = listed([seat("2AF2DH", [said({ title: "World's  branches" })])]);
        expect("and one its session raised anew as its want is that want's row alone",
            [LookStands.besideWants(listed([again]), wanted("2AF2DH", "World's branches"))
                .waiting.length,
                LookStands.besideWants(spaced, wanted("2AF2DH", "World's  branches"))
                    .waiting.length,
                LookStands.besideWants(listed([again]), wanted("ANOTHR", "World's branches"))
                    .waiting.length], [0, 0, 1]);
        // Answered as its session's want, the look its presence says under that title is
        // kept by its own id with the instant its session said it as, his clock read
        // nowhere; one kept before that no presence says so any more is let go, as is
        // one its session has said anew.
        const saidAt = Date.parse(said({}).at);
        const stoodId = "stood:2AF2DH:5ae5c14b2d1778af";
        const saidLater = said({ at: new Date(saidAt + 2000).toISOString() });
        const answered = LookStands.answeredAs({ "stood:GONE01:0ld": 1 }, listed([again]),
            aWant(" World's  branches ", "2AF2DH"));
        expect("a want's look he answered is kept by its presence's id and instant, one no "
            + "presence says as it stood any more let go, and a look that is no want or "
            + "another session's kept by nothing",
            [answered, LookStands.answeredAs(answered, listed([again]), one),
                LookStands.answeredAs(answered, listed([seat("2AF2DH", [saidLater])]), null),
                LookStands.answeredAs(answered, listed([]), null),
                LookStands.answeredAs({}, listed([again]), one),
                LookStands.answeredAs({}, listed([again]), aWant("World's branches", "ANOTHR"))],
            [{ [stoodId]: saidAt }, { [stoodId]: saidAt }, {}, {}, {}, {}]);
        // Left out then, however long its presence says it waits, where he had its
        // choices to press a second time; one its session said anew since, at another
        // instant or under another id, is another showing and stays, as does another
        // session's under that id and title.
        const otherId = said({ id: "0123456789abcdef" });
        expect("one answered as its session's want is left out while its presence says it "
            + "as it stood; one said anew at another instant, earlier or later, or under "
            + "another id, another session's, and any with none answered stay",
            [LookStands.besideAnswers(listed([again]), answered).waiting.length,
                LookStands.besideAnswers(listed([seat("2AF2DH", [saidLater])]), answered)
                    .waiting.length,
                LookStands.besideAnswers(listed([again]), { [stoodId]: saidAt + 2000 })
                    .waiting.length,
                LookStands.besideAnswers(listed([seat("2AF2DH", [otherId])]), answered)
                    .waiting.length,
                LookStands.besideAnswers(listed([seat("ANOTHR", [said({})])]), answered)
                    .waiting.length,
                LookStands.besideAnswers(listed([again]), {}).waiting.length,
                LookStands.besideAnswers(listed([again]), null).waiting.length],
            [0, 1, 1, 1, 1, 1, 1]);
    }
}

// How the launcher says where a pi session stands, run in Qt's own
// JavaScript engine, the one the shell runs it in. The
// `the-launcher-says-how-each-session-stands` check copies
// modules/quickshell/launcher/SessionRow.js, SessionDrawer.js, Holders.js
// and ReopenTally.js beside this file, with the launcher's words
// and the Agents view's source as text, and runs
// `qml -platform offscreen session-row.qml`. How each session stands, in
// the one order every list keeps (needs you, working, in line, listening,
// paused, parked), is the agents daemon's (modules/agents/src/standing.rs),
// as is how Agents lays them out, each under the one orchestrating it
// (modules/agents/src/tree.rs),
// as are what a row says at its right and its drawer (drawer.rs), whose
// times alone are worded here. Long because its cases gather into the one
// list of failures a run says whole, SessionRow.js's sharing the acts,
// words and rows built as they go; Landed.js's went to landed.qml, and
// SessionDrawer.js's, Holders.js's and ReopenTally.js's are the next to go
// to a file of their own, with a check of its own, when this is next added
// to.
import QtQuick
import "SessionDrawer.js" as SessionDrawer
import "Holders.js" as Holders
import "SessionRow.js" as SessionRow
import "Shows.js" as Shows
import "ReopenTally.js" as ReopenTally
import "Reading.js" as Reading
import "Beside.js" as Beside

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

        // How a session stands, and where that comes in the one order, are
        // the agents daemon's alone (modules/agents/src/standing.rs), its
        // cases there.

        // A session's acts follow how it stands: one at work or in line can
        // be stopped, one paused resumed, one parked only woken or talked
        // to, with no window known to go to. One here closes, last; one
        // elsewhere can't, since its node's relay of a close is dropped.
        const acts = [
            ["working", true, true, "switch talk pause stop close"],
            ["working", true, false, "switch talk pause stop"],
            ["inLine", false, true, "talk pause stop close"],
            ["listening", true, true, "switch talk pause close"],
            ["needs", true, false, "switch talk pause"],
            ["paused", true, true, "switch talk resume close"],
            ["parked", false, true, "wake talk"]
        ];
        for (const [state, windowed, here, want] of acts) {
            const got = SessionRow.acts(state, windowed, here).join(" ");
            if (got !== want)
                failures.push(`the acts of one ${state}${here ? " here" : ""}: "${got}", `
                    + `not "${want}"`);
        }

        // «lives on …» and where a session elsewhere is said a machine by the
        // provider's name for it, which its row says by what its node calls it.
        const machinesSaid = [
            [{ called: "gull" }, "provider-k4t2-1700000001", "gull"],
            [{}, "heron", "heron"],
            [{ called: "" }, "heron", "heron"],
            [{ called: 7 }, "heron", "heron"],
            [undefined, "heron", "heron"],
            [null, undefined, ""]
        ];
        for (const [row, machine, want] of machinesSaid) {
            const got = SessionRow.machineSaid(row, machine);
            if (got !== want)
                failures.push(`the machine of a row ${JSON.stringify(row)} on ${machine} is said `
                    + `"${got}", not "${want}"`);
        }

        // The whole line, as Agents says it of a session elsewhere: the machine by
        // what its row says it is called, and both it and the why as text, a name
        // holding what a replacement reads as a pattern being only a name.
        const lines = [
            [{ called: "gull" }, "provider-k4t2-1700000001", "it restarted",
                "Tides lives on gull: it restarted"],
            [undefined, "heron", undefined, "Tides lives on heron: "],
            [{ called: "US$&$'" }, "provider-k4t2-1700000001", "$`",
                "Tides lives on US$&$': $`"]
        ];
        for (const [row, machine, why, want] of lines) {
            const got = SessionRow.elsewhereSaid("Tides lives on {machine}: {why}", row, machine,
                why);
            if (got !== want)
                failures.push(`a session elsewhere is said "${got}", not "${want}"`);
        }

        // A row a session is behind but isn't its own, as a landing's,
        // offers Talk and Go To of its acts, in their order, and none that
        // steers or ends it: Go To only where it has a window, and one
        // parked only Talk, which wakes it, though a window be said of it.
        // One asking a question or a yes has no Talk, as What Needs Me gives
        // none (Now.qml's talkTo); one stuck, or parked, keeps it.
        const behind = [
            ["working", true, false, "switch talk"],
            ["listening", false, false, "talk"],
            ["paused", true, false, "switch talk"],
            ["parked", true, false, "talk"],
            ["needs", true, true, "switch"],
            ["needs", false, false, "talk"],
            ["parked", false, true, "talk"],
            // Asking what isn't Joel's to answer now, as an action he can't
            // do yet, words said to it still come after the answer.
            ["listening", true, true, "switch"]
        ];
        for (const [state, windowed, asking, want] of behind) {
            const got = SessionRow.behindActs(state, windowed, asking).join(" ");
            if (got !== want)
                failures.push(`the acts behind one ${state}${asking ? " asking" : ""}: `
                    + `"${got}", not "${want}"`);
        }
        // A question or a yes holds an ask open; a want of another kind,
        // or none, doesn't.
        const asking = [
            [{ wants: { kind: "question" } }, true],
            [{ wants: { kind: "approval" } }, true],
            [{ wants: { kind: "action" } }, false],
            [{ wants: null }, false],
            [undefined, false]
        ];
        for (const [presence, want] of asking) {
            if (SessionRow.asks(presence) !== want)
                failures.push(`asks of ${JSON.stringify(presence)}: not ${want}`);
        }
        // Nor does a yes that only shows him a look to read, whose session
        // his words then reach as a talk, by the one table of cases the
        // agents daemon's reading is held to as well (joels.rs), so the two
        // can't part unseen: each case shows or not as the table says, and
        // asks unless it shows, where it is a question or a yes at all.
        const table = Beside.json(Qt.resolvedUrl("only-shows.json"));
        if (table.length < 8 || !table.some(one => one.shows))
            failures.push(`the table of wants that only show: ${table.length} cases`);
        for (const one of table) {
            const kind = one.wants?.kind;
            const asked = (kind === "question" || kind === "approval") && !one.shows;
            if (Shows.only(one.wants) !== one.shows)
                failures.push(`${one.why}: only shows, not ${one.shows}`);
            if (SessionRow.asks({ wants: one.wants }) !== asked)
                failures.push(`${one.why}: asks, not ${asked}`);
        }
        // A row offers the acts the daemon serves, in their order, and marks
        // the one its Return does, which for one paused is Resume, not its
        // first; one it doesn't list leads, and with nothing served, the
        // shell's own list, Return on its first.
        const served = ids => ids.map(id => ({ key: `verb:agent:${id}` }));
        const offers = [
            ["one paused marks Resume", served(["switch", "talk", "resume", "close"]),
                "verb:agent:resume", ["talk"], "switch talk resume close", "resume"],
            ["one listening marks Talk after Go To", served(["switch", "talk", "pause"]),
                "verb:agent:talk", ["talk"], "switch talk pause", "talk"],
            ["one parked marks Wake", served(["wake", "talk"]), "verb:agent:wake", ["talk"],
                "wake talk", "wake"],
            ["its order is the daemon's, not the shell's", served(["talk", "pause"]),
                "verb:agent:talk", ["switch", "talk", "pause"], "talk pause", "talk"],
            ["what Return does leads when the row doesn't list it", served(["talk", "pause"]),
                "verb:agent:switch", ["talk"], "switch talk pause", "switch"],
            ["its other keys aren't a session's acts",
                [{ key: "verb:agents:landed:try" }, ...served(["talk"])], "verb:agent:talk", [],
                "talk", "talk"],
            ["nothing served, the shell's own, Return on its first", undefined, undefined,
                ["switch", "talk", "pause"], "switch talk pause", "switch"]
        ];
        for (const [what, acts, returns, fallback, want, mark] of offers) {
            const { ids, marked } = SessionRow.offered(acts, returns, fallback);
            if (ids.join(" ") !== want || marked !== mark)
                failures.push(`${what}: "${ids.join(" ")}" marking ${marked}, `
                    + `not "${want}" marking ${mark}`);
        }
        // A session's Map act is offered only as the daemon serves it, never from
        // the shell's own list, and opens the link served with it, whole, in
        // the browser: served with none, or not served, it opens nothing
        // (Joel, 2026-12-05: "go from it to the web or a terminal").
        const place = "http://sites.localhost:8484/mycelium/#cell=REEF%2F2";
        const mapped = [...served(["switch", "talk"]), { key: "verb:agent:map", open: place },
            ...served(["pause"])];
        const spawned = [];
        const spawn = command => spawned.push(command.join(" "));
        const opens = [SessionRow.offered(mapped, "verb:agent:talk", ["talk"]).ids.join(" "),
            SessionRow.opened(mapped, "map", spawn),
            // Another act of the row opens nothing, though one beside it would.
            SessionRow.opened(mapped, "talk", spawn),
            SessionRow.opened(served(["talk", "map"]), "map", spawn),
            SessionRow.opened([{ key: "verb:agent:map", open: 7 }], "map", spawn),
            SessionRow.opened(undefined, "map", spawn),
            ["working", "paused", "parked"].some(stands => [true, false].some(windowed =>
                SessionRow.acts(stands, windowed, true).includes("map")))];
        const opening = JSON.stringify([opens, spawned]);
        const wanted = JSON.stringify([["switch talk map pause", true, false, false, false, false,
            false], [`xdg-open ${place}`]]);
        if (opening !== wanted)
            failures.push(`a session's Map act opens only what the daemon served: ${opening}`);
        // Its drawer's line of acts leaves Map and Carry Home to the step inside, and
        // names every other act it's offered that the words know, in their
        // order, Return's by its mark: a fifth act took a second line from
        // the drawer's prose, and an act a newer daemon serves, which the
        // words say back as its key, is none this shell can do (Y2YBTS,
        // 2026-12-05).
        const worded = { "verb:agent:switch": "Go To", "verb:agent:talk": "Talk",
            "verb:agent:map": "Map", "verb:agent:pause": "Pause",
            "verb:agent:carry": "Carry Home" };
        const line = ids => SessionRow.named(ids, "talk", key => worded[key] ?? key)
            .map(one => `${one.key}${one.name}`).join(" ");
        const lined = [line(SessionRow.offered(mapped, "verb:agent:talk", ["talk"]).ids),
            line(["switch", "soar", "talk", "map", "pause", "carry"]), line(["soar"]),
            line([])].join("; ");
        if (lined !== "Go To \u21b5Talk Pause; Go To \u21b5Talk Pause; ; ")
            failures.push("a session's drawer names each act it can do, but Map and Carry Home: "
                + lined);
        // Where Return's own act is the one left off, no other takes its
        // mark: the line marks none, rather than one Return doesn't do.
        const unmarked = ["soar", "map"].map(marked => SessionRow.named(
            ["switch", "soar", "map", "pause"], marked, key => worded[key] ?? key)
            .map(one => `${one.key}${one.name}`).join(" ")).join("; ");
        if (unmarked !== "Go To Pause; Go To Pause")
            failures.push(`a line whose marked act is left off marks none: ${unmarked}`);
        // So an act the view makes and the words don't know would leave
        // that line with no sign, a key Joel can press that he's never
        // shown: each act the view's own source makes, which the check
        // copies beside this file with the launcher's words, has a word
        // (Y2YBTS, 2026-12-06).
        const view = Beside.text(Qt.resolvedUrl("agents-view.txt"));
        // A maker is read as any name the makers' record opens a line
        // with, bare or quoted, given as a value or as a method, and the
        // read is held to find every act the shell itself offers and Map,
        // so a maker written as the read can't see fails here by name
        // rather than passing unread.
        const makerLines = view.slice(view.indexOf("const made = {"),
            view.indexOf("SessionRow.madeBy(made, id)")).split("\n").slice(1)
            .filter(row => /^ {12}[^ /}]/u.test(row));
        const readAs = makerLines
            .map(row => /^ {12}["']?([A-Za-z_][\w-]*)["']?\s*[:(]/u.exec(row));
        // Each line of the record at its own depth that's no comment and
        // closes nothing begins a maker, so one the read can't name fails
        // here as it's written, whether or not any words know it.
        const nameless = makerLines.filter((_, at) => readAs[at] === null).join(" | ");
        if (nameless !== "")
            failures.push(`each maker in the view's source is read by its name: ${nameless}`);
        const makes = readAs.filter(found => found !== null).map(found => found[1]);
        // Map and Carry Home are the daemon's alone to offer, where it was
        // told of a map and where a session's quest runs on another
        // machine, so the shell's own list holds neither.
        const shellOffers = ["map", "carry"];
        for (const stands of ["working", "paused", "parked"])
            for (const windowed of [true, false])
                for (const id of SessionRow.acts(stands, windowed, true))
                    if (!shellOffers.includes(id))
                        shellOffers.push(id);
        const unread = shellOffers.filter(id => !makes.includes(id)).join(" ");
        if (unread !== "")
            failures.push(`the view's source is read for each act it makes: ${unread} unread`);
        const launchersWords = Beside.json(Qt.resolvedUrl("words.json"));
        const things = launchersWords.things;
        const known = things.map(thing => thing.id);
        // A carry says each thing by a word of its act (CarryBack.js), and
        // a word lost says nothing: a refusal, a walk or a press that did
        // nothing would pass in silence.
        const carryWords = ["carrying", "unanswered", "unread", "unasked", "outside", "already",
            "dropped"];
        const homeWords = carryWords.concat(["carried", "sends", "elsewhere", "unnamed",
            "unoffered", "unofferedWhy"]);
        const unsaid = (id, words) => {
            const said = things.find(thing => thing.id === id)?.said ?? {};
            return words.filter(word => String(said[word] ?? "") === "")
                .map(word => `${id} ${word}`);
        };
        const wordsLost = unsaid("verb:carry:back", carryWords)
            .concat(unsaid("verb:agent:carry", homeWords)).join(", ");
        if (wordsLost !== "")
            failures.push(`each word a carry says by is in the launcher's words: ${wordsLost}`);
        // A carry refused or never answered is said by its act, `carry`
        // (CarryBack.js), which read "not done" while no word said what it did.
        const carriedSaid = launchersWords.field?.becoming?.did?.carry ?? "";
        if (carriedSaid !== "carried")
            failures.push(`a carry not done says it wasn't carried: "${carriedSaid}"`);
        const wordless = makes.filter(id => !known.includes(`verb:agent:${id}`)).join(" ");
        if (wordless !== "")
            failures.push(`each of the view's ${makes.length} acts has a word: ${wordless}`);
        // The daemon and the shell in a check are built of the same words,
        // so none serves the real view an act its words lack: that its
        // served rows are made of what worded leaves at all is held as its
        // source says it, the one line that isn't worded's own to show,
        // for every place's rows, and marked after it where words of his are kept
        // for the cell (keptMarked), which changes no act of the row.
        const wired = ["worded: (row, ready) => provider.keptMarked(",
            "SessionRow.worded(row, provider.topSaid, ready.actsOf))"]
            .filter(said => !view.includes(said)).join(" | ");
        if (wired !== "")
            failures.push(`the view makes its served rows of what the shell can say: ${wired}`);
        // What the view hears to make a row again is its own wiring too, which
        // the seam's case stands in for: a collection by the name it is
        // turned on under among the launcher's sources, and what it lists
        // under a closed orchestrator by its talks, the served and his own.
        const heard = ["lenderOf: name => provider.source(name)",
            ".find(one => one.settings.name === name) ?? null;",
            "under: row => provider.placeUnder(row)",
            "onTalksMovesChanged: places.underMoved()",
            "onSaidToChanged: places.underMoved()",
            // A quest's row and a repository's are read from their collection's
            // `served` rows, which is what the places hear say each change
            // (MyceliumPlaces.qml's lentCame): read by another name than is
            // heard, a row's own coming late would leave it a line.
            "return held?.served?.rowAt(`row:quests:${ours.quest}`) ?? null;",
            "return held?.served?.rowAt(`row:code:${ours.repository}`) ?? null;"]
            .filter(said => !view.includes(said)).join(" | ");
        if (heard !== "")
            failures.push(`the view hears what the rows it stands in for wait on: ${heard}`);
        // And each of those collections names its served rows so, which is the
        // one word that hearing hangs on.
        const alias = "readonly property alias served: ready";
        const unserved = ["code-view.txt", "quests-view.txt"]
            .filter(file => !Beside.text(Qt.resolvedUrl(file)).includes(alias)).join(" ");
        if (unserved !== "")
            failures.push(`a collection Agents reads a row of names its served rows: ${unserved}`);
        // What a cell's Return that leads with its answer is made of comes to the view
        // apart from its row: its session, and what that asks. So the view keeps every
        // such row with what its Return was made of, whichever that was, and looks at
        // them again as a want is told and as a session comes, goes, parks or wakes.
        // Kept only where no session was heard, a row made before what its session
        // asks had come stood a Go To under a drawer saying Answer. The note is written
        // whatever the Return was made of, so it's pinned with the line before it; a want
        // told with no row moving is looked at too, so its hook is pinned above the
        // leaving for no row; and a row let go for its Return alone says the line it said
        // before, so the view says the change itself, pinned with the count it hangs on.
        // The drawer's line reads what the Return is made of, and so is pinned as that.
        const answered = [
            "const made = answerMade(address);\n"
                + "        Mycelium.noted(answersKept, ready.place, key, "
                + "{ address: address, line: made });\n"
                + "        if (made === \"unheard\")",
            "return answerMade(String(row?.held?.address ?? \"\")) === \"answers\" ? \"\"",
            "const turned = Mycelium.forgot(answersKept, (one, place, key) =>\n"
                + "            places.holds(place, key) ? provider.answerMade(one.address) "
                + ": null);\n"
                + "        let gone = 0;\n"
                + "        for (const [place, keys] of turned)\n"
                + "            gone += places.remadeAt(place, keys);\n"
                + "        if (gone === 0)\n"
                + "            return;",
            "came: ${gone}`);\n"
                + "        provider.changedWhy = \"its own rows\";\n"
                + "        provider.changed();",
            "if (moved.some(key => String(key).startsWith(\"want:\")))\n"
                + "            answersCome();\n"
                + "        if (!moved.some(rowKey))\n"
                + "            return;",
            "function onRunningChanged() {\n            provider.answersCome();",
            "function onParkedChanged() {\n            provider.answersCome();"]
            .filter(said => !view.includes(said)).join(" | ");
        if (answered !== "")
            failures.push(`the view makes a cell's answer again as what it's made of comes: `
                + answered);
        // Carry Home's own wiring is the view's alone to hold, as no check
        // lays a session on a second machine: it takes the act where the
        // daemon serves it on a row of its own too, sends it only to this
        // machine as the node names it, only from his own Return, the
        // ask its row said, once, and tells the foot where it went, as
        // its source says each.
        const carried = ["one.key !== \"verb:carry:back\" && one.key !== \"verb:agent:carry\"",
            "one.key === \"verb:agent:carry\" ? { home: homes() } : {}",
            "home: homes()\n        }, \"verb:agent:carry\");",
            "Object.assign({ asking: carriesAsked }, served)",
            "const home = Sessions.machineByNode();",
            "one.key === \"verb:agent:carry\" ? sessionAt(one.ask?.address) : null;",
            "shown: `agent:${session.address}` } : { row };",
            "refused: (shown, why, named) => provider.refused(shown, why, named),",
            "own: () => Sprouting.fromJoel(provider.launcher ?? null),",
            "says: tells => provider.launcher?.tellOnOpen(tells)",
            "settled: () => provider.launcher?.heldAgreed?.([provider])",
            "note: CarryBack.sends(served, Words.of(\"verb:agent:carry\").said ?? {}),",
            "run: () => provider.carryHome(current(), served)", "ask: served,",
            // A link's walk to it (Launcher.qml's carryTo) reads whether
            // its row serves the act and makes the rows to its page, no
            // more.
            "rows: carryServed(session) === undefined ? []",
            ": places.cellWalk(session.address, footName(session)),",
            "spot: `row:cell/${session.address}:act:carry` };"]
            .filter(said => !view.includes(said)).join(" | ");
        if (carried !== "")
            failures.push(`the view sends a carry home only home, once, saying it: ${carried}`);
        // An act a newer daemon serves that this shell makes nothing of
        // leaves the others whole and in their order, and is told of once
        // however often the step in is made (Y2YBTS, 2026-12-05).
        const told = {};
        const tells = [];
        const making = id => (id === "soar" || id === "dive" ? null : { id });
        const steps = [["switch", "soar", "talk"], ["soar", "pause", "dive"], ["soar"]].map(
            ids => SessionRow.madeOf(ids, making, told, id => tells.push(id))
                .map(thing => thing.id).join(" "));
        const passed = JSON.stringify([steps, tells]);
        if (passed !== JSON.stringify([["switch talk", "pause", ""], ["soar", "dive"]]))
            failures.push(`an act the shell can't make is passed over, told once: ${passed}`);
        // A maker is asked for only by a name of its own: an id none has,
        // or one every object answers to, makes nothing and throws nothing.
        const makers = { talk: () => ({ id: "talk" }) };
        const byName = ["talk", "soar", "constructor", "toString"].map(id => {
            const thing = SessionRow.madeBy(makers, id);
            // What an object's own "constructor" makes has no id, and isn't nothing.
            return thing === null ? "nothing" : String(thing.id);
        }).join(" ");
        if (byName !== "talk nothing nothing nothing")
            failures.push(`an act is made only by a maker of its own name: ${byName}`);
        // A served row is made of the session's acts the shell can say:
        // one the words don't know and the daemon didn't name is left out,
        // wherever it stood, the rest in their order, the row saying so
        // where it was the first, Return's, and so is any other place's
        // act that sends, opens or copies; one the daemon named, or a
        // step that's no session's, stays; a name that's no word, or an
        // empty one, names nothing; a row left with no act says nothing
        // of Return; an act's own row is no row once its act is left out,
        // though the daemon named the row, and the row it was with an act
        // the words know; and a row with none left out is the row it was,
        // not a copy.
        const servedSoar = { key: "verb:agent:soar", ask: { ask: "soar" } };
        const servedTalk = { key: "verb:agent:talk" };
        const servedRestart = { key: "verb:machines:restart", ask: { ask: "restart" } };
        const staying = [{ key: "verb:agent:dive", name: "Dive" },
            { key: "verb:else:soar", step: "rows" }, { step: "rows" }];
        const whole = { name: "Reef", acts: [servedTalk].concat(staying) };
        const saying = key => worded[key] ?? key;
        const talkRow = { kind: "act", name: "Talk", acts: [servedTalk] };
        // The acts the real launcher does on a row: no step into a drawer
        // (ReadyRows.qml's actsOf).
        const doing = row => row.acts.filter(one => one.step !== "drawer");
        const rows = JSON.stringify([
            SessionRow.worded({ name: "Reef", acts: [servedSoar, servedTalk].concat(staying) },
                saying, doing),
            SessionRow.worded({ acts: [servedTalk, servedSoar] }, saying, doing),
            SessionRow.worded({ acts: [servedTalk, servedRestart] }, saying, doing),
            SessionRow.worded({ acts: [servedTalk, Object.assign({ name: true }, servedSoar)] },
                saying, doing),
            SessionRow.worded({ acts: [servedTalk, Object.assign({ name: "" }, servedSoar)] },
                saying, doing),
            SessionRow.worded({ name: "Reef", acts: [servedSoar] }, saying, doing),
            SessionRow.worded({ kind: "act", name: "Soar", acts: [servedSoar] }, saying, doing),
            SessionRow.worded(talkRow, saying, doing) === talkRow,
            SessionRow.worded(whole, saying, doing) === whole,
            SessionRow.worded({ name: "Reef" }, saying, doing),
            SessionRow.worded(null, saying, doing)
        ]);
        const rowsWanted = JSON.stringify([Object.assign({}, whole, { unreturned: true }),
            { acts: [servedTalk] }, { acts: [servedTalk] }, { acts: [servedTalk] },
            { acts: [servedTalk] }, { name: "Reef", acts: [] }, null, true, true,
            { name: "Reef" }, null]);
        if (rows !== rowsWanted)
            failures.push(`a served row is made of the acts the shell can say: ${rows}`);
        // Only a row whose Return act was left out says so: the first the
        // launcher does, so past a drawer's step where it takes none, and
        // not where it takes that step or does none of what's left.
        const peek = { key: "verb:details", step: "drawer" };
        const returned = JSON.stringify([[servedSoar, servedTalk], [servedTalk, servedSoar],
            [peek, servedSoar, servedTalk], [peek, servedTalk, servedSoar], [servedSoar, peek]]
            .map(acts => SessionRow.worded({ acts }, saying, doing).unreturned === true)
            .concat([SessionRow.worded({ acts: [peek, servedSoar, servedTalk] }, saying,
                row => row.acts).unreturned === true, whole.unreturned === true]));
        if (returned !== JSON.stringify([true, false, true, false, false, false, false]))
            failures.push(`only a row whose Return act was left out says so: ${returned}`);

        // A row says how it stands and what it spent today at its right,
        // the spend kept longest, and nothing more: its address and folder
        // are its drawer's (VKCF3Z, 2026-11-06: "working \u00b7 $4.20").
        const side = items => items.map(item => `${item.said}/${item.keep}`).join(" ");
        const sides = [
            ["its state, then its spend, kept longest", "working", "$4.20",
                "working/3 $4.20/4"],
            ["one that has spent nothing says its state alone", "listening", "",
                "listening/3"],
            ["one off says only what it spent", "", "$1", "$1/4"],
            ["a tier 2 figure leads, kept longest, the state outlasting the money",
                "working", "$4.20", "84% full/5 working/4 $4.20/3", "84% full"]
        ];
        for (const [what, doing, spent, want, full] of sides) {
            const got = side(SessionRow.side(doing, spent, full));
            if (got !== want)
                failures.push(`${what}: "${got}", not "${want}"`);
        }

        // The daemon's drawer is shown with its times worded by the clock:
        // when it began after its address and where it works, and when it
        // landed last after what it landed, alone where it said nothing
        // else. It names things from the world, so it's set as they're
        // written (modules/agents/src/drawer.rs says all the rest).
        const clock = { clock: at => `@${at}`, since: "since {at}" };
        const drawn = SessionDrawer.shown({
            title: "A Quest",
            eyebrow: [{ said: "8IDU4E", keep: 3 }, { said: "core.nix", keep: 2 },
                { at: { at: 2152, as: "since" }, keep: 1 }],
            facts: [
                { label: "Last Landing", value: "Serve rows \u00b7 core.nix#1",
                    at: { at: 1544, as: "clock" } },
                { label: "Spent Today", value: "$4.20" },
                { label: "Last Landing", value: "", at: { at: 1, as: "clock" } }
            ],
            body: ""
        }, clock);
        if (drawn.eyebrow !== "8IDU4E \u00b7 core.nix \u00b7 since @2152")
            failures.push(`the drawer's eyebrow: "${drawn.eyebrow}"`);
        const values = drawn.facts.map(fact => `${fact.label}=${fact.value}${fact.at ? "+at" : ""}`)
            .join("; ");
        const valuesWant = "Last Landing=Serve rows \u00b7 core.nix#1 \u00b7 @1544; "
            + "Spent Today=$4.20; Last Landing=@1";
        if (values !== valuesWant)
            failures.push(`the drawer's times: "${values}", not "${valuesWant}"`);
        // A landing given as its title and its change says when as an item
        // of its own, so its lines break only between them, each whole.
        const itemed = SessionDrawer.shown({ facts: [{ label: "Last Landing",
            value: "Serve rows \u00b7 core.nix#1", at: { at: 1544, as: "clock" },
            valueItems: [{ said: "Serve rows", whole: true },
                { said: "core.nix#1", whole: true }] }] }, clock).facts[0];
        const items = (itemed.valueItems ?? []).map(item => `${item.said}${item.whole ? "!" : ""}`)
            .join(" | ");
        if (items !== "Serve rows! | core.nix#1! | @1544!"
            || itemed.value !== "Serve rows \u00b7 core.nix#1 \u00b7 @1544")
            failures.push(`a landing's items: "${items}", its value "${itemed.value}"`);
        if (drawn.eyebrowNames !== true || drawn.title !== "A Quest")
            failures.push("the drawer's eyebrow isn't said to name things, or its title is lost");
        // Short of room, as the drawer gives it way (Reading.wholeItems), it
        // loses when it started first, then its repo, and never its address,
        // each whole, at a letter's width a letter.
        const eyebrowIn = room => Reading.wholeItems(drawn.eyebrowItems, room,
            words => words.length);
        for (const [room, want] of [[40, "8IDU4E \u00b7 core.nix \u00b7 since @2152"],
            [30, "8IDU4E \u00b7 core.nix"], [10, "8IDU4E"], [3, "8IDU4E"]]) {
            if (eyebrowIn(room) !== want)
                failures.push(`the eyebrow in ${room}: "${eyebrowIn(room)}", not "${want}"`);
        }
        // One whose record names no place, nor when it began, says its
        // address alone.
        const bare = SessionDrawer.shown({ eyebrow: [{ said: "8IDU4E", keep: 3 },
            { said: "", keep: 2 }], facts: [] }, clock);
        if (bare.eyebrow !== "8IDU4E")
            failures.push(`a bare drawer's eyebrow: "${bare.eyebrow}"`);
        // One paused, parked or closed never looks live: its glyph is muted,
        // one waiting on Joel the alert's, and every other a program's, as
        // the daemon's rows are (modules/agents/src/standing.rs's hue).
        const hues = ["needs", "working", "inLine", "listening", "paused", "parked", "off"]
            .map(state => `${state}:${SessionRow.hue(state)}`).join(" ");
        if (hues !== "needs:alert working:program inLine:program listening:program"
            + " paused:muted parked:muted off:muted")
            failures.push(`the glyphs' roles by state: "${hues}"`);
        // A live one with a tier 2 figure takes the warning's hue; one paused
        // stays muted, since it isn't live, and one waiting on Joel keeps the
        // alert's.
        const warned = ["needs", "working", "listening", "paused", "off"]
            .map(state => `${state}:${SessionRow.hue(state, true)}`).join(" ");
        if (warned !== "needs:alert working:warning listening:warning paused:muted off:muted")
            failures.push(`the glyphs' roles warned: "${warned}"`);
        // One waiting on Joel wears his mark in Agents; For You keeps the
        // mark and hue it'd wear not waiting, or with none served, its own.
        const kept = [
            { glyph: "waitsOnJoel", hue: "alert", mark: "shapeSquare", markHue: "warning" },
            { glyph: "agent", hue: "program", mark: undefined }
        ].map(made => JSON.stringify(SessionRow.unwaited(made))).join(" ");
        if (kept !== '{"glyph":"shapeSquare","hue":"warning"} {"glyph":"agent","hue":"program"}')
            failures.push(`For You's own marks: ${kept}`);
        // A why the shell gives a press that tells of its viewer opening or
        // viewed is said plainly in the foot; every other, a press that
        // viewed nothing, in the alert's colour, as is one it has no tone
        // for, a name every object answers included.
        const plainWhys = typeof SessionRow.viewedWhy !== "function" ? "none read"
            : ["opening", "startedOpening", "askedAgain", "startedAskedAgain", "cameAgain",
                "startedCameAgain", "cameAfter", "startedCameAfter", "ownAfterAll",
                "startedOwnAfterAll", "stillComing", "startedStillComing", "cameAfterAll",
                "startedCameAfterAll", "disowned",
                "startedDisowned", "untaken", "startedUntaken",
                "unowned", "hosted", "hostless", "unnamed", "unworded", "unviewable",
                "unviewableHost",
                "bogus", "toString", "", undefined]
                .filter(why => SessionRow.viewedWhy(why)).join(" ");
        if (plainWhys !== "opening startedOpening askedAgain startedAskedAgain cameAgain "
            + "startedCameAgain cameAfter startedCameAfter ownAfterAll startedOwnAfterAll "
            + "stillComing startedStillComing cameAfterAll startedCameAfterAll")
            failures.push(`the whys said plainly: "${plainWhys}"`);

        // A row says how full its session is in the vocabulary's words for
        // it, wherever the item stands and however long it's kept, as
        // behind a talk's; one saying only how it stands and what it
        // spent says none, nor does a side of counts, "1 needs you" kept
        // as long as how full is.
        const full = "{share}% full";
        const fills = JSON.stringify([
            SessionRow.saysFull(SessionRow.side("working", "$4.20", "84% full"), full),
            SessionRow.saysFull([{ said: "84% full", keep: 5 }, { said: "parked", keep: 4 }], full),
            SessionRow.saysFull([{ said: "answered", keep: 6 }, { said: "100% full", keep: 5 }],
                full),
            SessionRow.saysFull([{ said: "1 needs you", keep: 5 }, { said: "2 working", keep: 4 }],
                full),
            SessionRow.saysFull([{ said: "% full", keep: 5 }, { said: "very% full", keep: 5 }],
                full),
            SessionRow.saysFull(SessionRow.side("working", "$4.20", ""), full),
            SessionRow.saysFull([], full), SessionRow.saysFull(undefined, full),
            SessionRow.saysFull([{ said: "84% full", keep: 5 }], undefined)]);
        if (fills !== "[true,true,true,false,false,false,false,false,false]")
            failures.push(`how full a row says it is, by its side: ${fills}`);
        // A landing's drawer is the daemon's (modules/agents/src/landed.rs),
        // shown as a session's is: when it landed worded as the whole
        // moment, alone as its fact's value, and its identifiers passed on
        // to be folded among the nerdy bits.
        const landingDrawn = SessionDrawer.shown({
            title: "Serve rows",
            eyebrow: [{ said: "A Quest", keep: 2 }, { said: "landing", keep: 1 }],
            facts: [{ label: "Landed", value: "", at: { at: 1130, as: "dated" } },
                { label: "Machine", value: "skiff" }],
            body: "try Stop twice",
            nerd: [{ label: "Change", value: "core.nix#2140" }]
        }, Object.assign({ dated: at => `Saturday 7 November, @${at}` }, clock));
        const landingFacts = landingDrawn.facts.map(fact => `${fact.label}=${fact.value}`);
        const landingNerd = landingDrawn.nerd.map(fact => `${fact.label}=${fact.value}`);
        const landingSays = [landingDrawn.eyebrow, landingFacts.join(" "), landingDrawn.body,
            landingNerd.join(" ")].join(" | ");
        const landingWant = "A Quest \u00b7 landing | Landed=Saturday 7 November, @1130"
            + " Machine=skiff | try Stop twice | Change=core.nix#2140";
        if (landingSays !== landingWant)
            failures.push(`a landing's drawer: "${landingSays}", not "${landingWant}"`);
        // A session's last landing is folded under z a, out of its glance
        // (VKCF3Z, 2b03e43c), and still says when, worded as a fact's is.
        const foldedNerd = SessionDrawer.shown({ facts: [], nerd: [
            { label: "Session", value: "s-1" },
            { label: "Last Landing", value: "Serve rows \u00b7 core.nix#1",
                at: { at: 1544, as: "clock" } }] }, clock).nerd
            .map(bit => `${bit.label}=${bit.value}${bit.at ? "+at" : ""}`).join("; ");
        const foldedWant = "Session=s-1; Last Landing=Serve rows \u00b7 core.nix#1 \u00b7 @1544";
        if (foldedNerd !== foldedWant)
            failures.push(`the fold's times: "${foldedNerd}", not "${foldedWant}"`);

        // The sessions whose folder the disk guard measured, to talk to
        // about it: those at work on a quest's workspace, or working in a
        // tree or inside it, the one that worked last first (VKCF3Z,
        // 2026-11-08).
        const working = [
            { address: "EARLIER", folder: "kelp", changed: 10,
                presence: { quest: "REEF", cwd: "/home/ada/src/kelp" } },
            { address: "LAST", folder: "reef", changed: 30,
                presence: { quest: "REEF", cwd: "/home/ada/src/reef" } },
            // A session's folder is only its last part, so its record's
            // cwd is what says where it works.
            { address: "TREE", folder: "modules", changed: 20,
                presence: { questInfo: { id: "TIDE" }, cwd: "/home/ada/trees/tidepool/modules/" } }
        ];
        const owns = holder => Holders.owners(working, holder).map(one => one.address)
            .join(" ");
        const cases = [
            ["a quest's workspace, the session that worked last first",
                { path: "/home/ada/.cache/scratch/REEF", owner: { kind: "quest", name: "REEF" } },
                "LAST EARLIER"],
            ["a quest whose id its record names whole",
                { path: "/home/ada/.cache/scratch/TIDE", owner: { kind: "quest", name: "TIDE" } },
                "TREE"],
            ["a tree a session works inside",
                { path: "/home/ada/trees/tidepool", owner: { kind: "worktree", name: "tidepool" } },
                "TREE"],
            ["a folder only sharing its name's start",
                { path: "/home/ada/trees/tide", owner: { kind: "worktree", name: "tide" } }, ""],
            ["a quest no session is on",
                { path: "/home/ada/.cache/scratch/SKERRY",
                    owner: { kind: "quest", name: "SKERRY" } },
                ""],
            ["a cache", { path: "/home/ada/.cache/cargo", owner: { kind: "cache", name: "cargo" } },
                ""]
        ];
        for (const [what, holder, want] of cases) {
            if (owns(holder) !== want)
                failures.push(`${what}: talked to "${owns(holder)}", not "${want}"`);
        }
        // A cwd is read as its record says it, however many slashes run
        // inside it: one deep in a tree past two million of them is found
        // at once, where a pattern for the slashes it ends with, tried
        // from each of the run, would outlast this check.
        const deep = [{ address: "DEEP", changed: 1,
            presence: { cwd: `/home/ada/trees/tidepool${"/".repeat(2000000)}deep` } }];
        const found = Holders.owners(deep, { path: "/home/ada/trees/tidepool",
            owner: { kind: "worktree", name: "tidepool" } }).map(one => one.address).join(" ");
        if (found !== "DEEP")
            failures.push(`a session past a long run of slashes: talked to "${found}"`);

        // Who a talk goes to outlasts how it stands, so a narrow row keeps
        // "Listening Quest" whole rather than cutting it to "Quest".
        const talking = Holders.talkSide("Listening Quest", "listening");
        const keeps = Reading.keptItems(talking, 15, words => words.length).join(" | ");
        if (keeps !== "Listening Quest")
            failures.push(`a narrow talk row keeps "${keeps}", not its session's title`);
        const roomy = Reading.keptItems(talking, 40, words => words.length).join(" \u00b7 ");
        if (roomy !== "Listening Quest \u00b7 listening")
            failures.push(`a roomy talk row says "${roomy}"`);
        if (Holders.talkSide("Reef", "").length !== 1)
            failures.push("a talk row with no state says an empty item");

        // Only quests among the disk's holders are titled ahead, and each
        // is called by its title once known, else by its id (VKCF3Z).
        const reef = { path: "/home/ada/.cache/scratch/REEF",
            owner: { kind: "quest", name: "REEF" } };
        const tree = { path: "/home/ada/trees/tide",
            owner: { kind: "worktree", name: "worktree-tide" } };
        const other = { path: "/home/ada/junk", owner: { kind: "other", name: "junk" } };
        const held = Holders.quests([reef, tree, other]).join(" ");
        if (held !== "REEF")
            failures.push(`the quests holding the disk are "${held}", not "REEF"`);
        if (Holders.quests(undefined).length !== 0)
            failures.push("a guard with no holders names quests");
        const titles = { REEF: "Mend the reef" };
        const called = (holder, worded) => Holders.called(holder, worded, id => titles[id],
            "/home/ada");
        const calls = [
            ["a quest by its title", called(reef, "{name}'s workspace"),
                "Mend the reef's workspace"],
            ["a quest not titled yet by its id",
                Holders.called(reef, undefined, () => undefined, "/home/ada"), "REEF"],
            ["a worktree without its prefix", called(tree, undefined), "Tide"],
            ["another folder from home", called(other, undefined), "~/junk"]
        ];
        for (const [what, said, want] of calls) {
            if (said !== want)
                failures.push(`${what}: "${said}", not "${want}"`);
        }

        // The sessions an arrow reaches next from the one drawn, whose
        // drawers Agents watches ahead with it: past a heading, and never a
        // row that isn't a session's, nor the drawn one itself.
        const listed = [{ key: "agent:TOP" }, { key: "heading:fold", heading: true },
            { key: "agent:ONE" }, { key: "agent:TWO" }, { key: "agents:spec" }];
        const headed = [{ key: "heading:a", heading: true }, { key: "agent:LAST" },
            { key: "heading:b", heading: true }, { key: "heading:c", heading: true }];
        const twice = [{ key: "agent:SAME" }, { key: "agent:SAME" }];
        const besides = [
            ["past a heading above and to a session below", listed, 2, "ONE", "TOP TWO"],
            ["none past the list's top", listed, 0, "TOP", "ONE"],
            ["a row not a session's is none", listed, 3, "TWO", "ONE"],
            ["found though another session's row is selected", listed, 0, "ONE", "TOP TWO"],
            ["found with no row selected", listed, -1, "ONE", "TOP TWO"],
            ["none for a session not listed", listed, 0, "GONE", ""],
            ["none past headings to either end", headed, 1, "LAST", ""],
            ["never the drawn session itself", twice, 0, "SAME", ""]
        ];
        for (const [what, rows, current, address, want] of besides) {
            const said = SessionDrawer.beside(rows, current, address).join(" ");
            if (said !== want)
                failures.push(`beside ${address}, ${what}: "${said}", not "${want}"`);
        }

        // What the foot says of an act refused: the session by its name, never
        // its address while a name is known, and the node's reason without
        // the address it opens with, nor anywhere else, where its name stands.
        const machineSaid = { untold: "not told, {why}", refused: "{act} refused, {why}",
            unanswered: "the node didn't answer, so it may not have been told",
            unansweredTo: "{act} had no answer from the node, so it may not be done" };
        const unheld = "isn't parked with a holder to wake it this boot";
        const refusals = [
            ["a Wake refused, by its row's name, the address left out", "Wake",
                `PARKED ${unheld}`, "PARKED", "Parked Quest",
                ["Parked Quest", `Wake refused, ${unheld}`]],
            ["the address left out whatever case the node wrote it in", "Pause",
                "parked is out of reach", "PARKED", "Parked Quest",
                ["Parked Quest", "Pause refused, is out of reach"]],
            ["its address within a reason said by its name", "Wake",
                "lighthouse is out of reach, so PARKED can't be told now", "PARKED", "Parked Quest",
                ["Parked Quest", "Wake refused, lighthouse is out of reach, so Parked Quest "
                    + "can't be told now"]],
            ["and as it's owned, past its own colon", "Wake", "PARKED: PARKED's holder left",
                "PARKED", "Parked Quest",
                ["Parked Quest", "Wake refused, Parked Quest: Parked Quest's holder left"]],
            ["nor one only opening with its address's letters", "Wake", "PARKEDS went away",
                "PARKED", "Parked Quest", ["Parked Quest", "Wake refused, PARKEDS went away"]],
            ["a reason's dollar signs said as they are", "Wake", "PARKED lost $& and $1",
                "PARKED", "Parked Quest", ["Parked Quest", "Wake refused, lost $& and $1"]],
            ["a name's dollar signs said as they are", "Wake", "so PARKED went", "PARKED",
                "Cost $& Quest", ["Cost $& Quest", "Wake refused, so Cost $& Quest went"]],
            ["no answer is the node's silence, never a refusal", "Wake", "", "PARKED",
                "Parked Quest",
                ["Parked Quest", "Wake had no answer from the node, so it may not be done"]],
            ["nor for words talked to it", "", "", "PARKED", "Parked Quest",
                ["Parked Quest", "the node didn't answer, so it may not have been told"]],
            ["words talked to it name no act", "", "PARKED is busy", "PARKED", "Parked Quest",
                ["Parked Quest", "not told, is busy"]],
            ["Talk is named as its act", "Talk", "PARKED is busy", "PARKED", "Parked Quest",
                ["Parked Quest", "Talk refused, is busy"]],
            ["its address only with no name known", "Wake", `PARKED ${unheld}`, "parked", "",
                ["PARKED", `Wake refused, ${unheld}`]]
        ];
        for (const [what, act, why, address, name, want] of refusals) {
            const said = SessionRow.refusal(machineSaid, { act, why, address, name });
            if (JSON.stringify(said) !== JSON.stringify(want))
                failures.push(`refusal, ${what}: ${JSON.stringify(said)}`);
        }
        // An act's name comes from the vocabulary, and one it doesn't name, as
        // For You's fill or a look's answer, is said as none, never its id.
        const vocabulary = { "verb:agent:wake": "Wake", "verb:agent:talk": "Talk" };
        const nameOf = id => vocabulary[id] ?? id;
        const actNames = [
            ["a known act by its name", "wake", "Wake"],
            ["Talk by its name", "talk", "Talk"],
            ["an act the vocabulary doesn't name is none", "fill", ""],
            ["nor a look's answer", "answer", ""],
            ["no act is none", "", ""],
            ["nor a missing one", undefined, ""]
        ];
        for (const [what, act, want] of actNames) {
            const said = SessionRow.actName(act, nameOf);
            if (said !== want)
                failures.push(`actName, ${what}: "${said}", not "${want}"`);
        }
        const unnamed = SessionRow.refusal(machineSaid, { act: SessionRow.actName("fill", nameOf),
            why: "PARKED is busy", address: "PARKED", name: "Parked Quest" });
        if (JSON.stringify(unnamed) !== JSON.stringify(["Parked Quest", "not told, is busy"]))
            failures.push(`refusal, an unnamed act said act-less: ${JSON.stringify(unnamed)}`);

        // A row drawn as woken is taken back only for a Wake, refused or never
        // answered, while it's still becoming woken; any other act refused
        // meanwhile leaves it be, and is said by refusal as itself.
        const takings = [
            ["a refused Wake, by the node's reason, its address said by name", "wake",
                "so PARKED went", true, "so Parked Quest went"],
            ["a Wake never answered, as no reason, said not woken yet", "wake", "", true, ""],
            ["never for a Pause refused meanwhile", "pause", "PARKED is busy", true, null],
            ["nor a Pause never answered", "pause", "", true, null],
            ["nor words talked to it", "", "PARKED is busy", true, null],
            ["nor a Wake whose row isn't becoming woken", "wake", "PARKED is busy", false, null],
            ["nor a Wake never answered whose row isn't becoming woken", "wake", "", false, null]
        ];
        for (const [what, act, why, held, want] of takings) {
            const back = SessionRow.takesBack(
                { act, why, address: "PARKED", name: "Parked Quest", held });
            if (back !== want)
                failures.push(`takesBack, ${what}: ${JSON.stringify(back)}`);
        }

        // What Agents does with each: a Wake taken back goes to becameNot as
        // itself, "" too, and anything else is said on the foot.
        const toldLauncher = [];
        const launcherStandIn = {
            becameNot: (key, why) => toldLauncher.push(["becameNot", key, why]),
            tellOnOpen: lines => toldLauncher.push(["tellOnOpen", lines])
        };
        const steers = [
            ["a Wake never answered, let go at once as no answer", "wake", "Wake", "",
                [["becameNot", "agent:PARKED", ""]]],
            ["a refused Wake, let go by the node's reason", "wake", "Wake", "so PARKED went",
                [["becameNot", "agent:PARKED", "so Parked Quest went"]]],
            ["a Pause never answered, said on the foot", "pause", "Pause", "",
                [["tellOnOpen", [["Parked Quest",
                    "Pause had no answer from the node, so it may not be done", "alert"]]]]]
        ];
        for (const [what, act, actName, why, want] of steers) {
            toldLauncher.length = 0;
            SessionRow.unsteered(launcherStandIn, machineSaid, { act, actName, why,
                address: "PARKED", name: "Parked Quest", called: "Parked Quest", held: true },
                "alert");
            if (JSON.stringify(toldLauncher) !== JSON.stringify(want))
                failures.push(`unsteered, ${what}: ${JSON.stringify(toldLauncher)}`);
        }
        // A Wake a link's Go To asked for, refused at once with no row becoming
        // woken, gives back the words it told, so goToFor answers with them
        // (#6519's F147); one taken back told the foot nothing and gives none.
        toldLauncher.length = 0;
        const toldBack = SessionRow.unsteered(launcherStandIn, machineSaid, { act: "wake",
            actName: "Wake", why: "", address: "PARKED", name: "Parked Quest",
            called: "Parked Quest", held: false }, "alert");
        const toldFoot = toldLauncher[0]?.[1]?.[0] ?? [];
        if (JSON.stringify(toldBack) !== JSON.stringify(toldFoot.slice(0, 2))
            || toldBack === null || toldBack[1] === "")
            failures.push(`unsteered gives what it told: ${JSON.stringify([toldBack, toldFoot])}`);
        // One asked from the void's line's thread is said on that thread's
        // foot, so its words are given and the launcher is told nothing: told
        // too, they'd wait for its next opening and be said a second time.
        toldLauncher.length = 0;
        const toldQuietly = SessionRow.unsteered(launcherStandIn, machineSaid, { act: "wake",
            actName: "Wake", why: "", address: "PARKED", name: "Parked Quest",
            called: "Parked Quest", held: false, quiet: true }, "alert");
        if (JSON.stringify(toldQuietly) !== JSON.stringify(toldBack) || toldLauncher.length !== 0)
            failures.push("unsteered from a thread gives its words and tells the launcher "
                + `nothing: ${JSON.stringify([toldQuietly, toldLauncher])}`);
        const takenBack = SessionRow.unsteered(launcherStandIn, machineSaid, { act: "wake",
            actName: "Wake", why: "", address: "PARKED", name: "Parked Quest",
            called: "Parked Quest", held: true }, "alert");
        if (takenBack !== null)
            failures.push(
                `unsteered taking a row back gives nothing: ${JSON.stringify(takenBack)}`);

        // A Go To's refusal opens the launcher only to answer Joel's press for
        // that session moments ago; a walk's, a kept view's or a start's late
        // one waits in the foot, and one a wake reopens is nothing refused
        // (#6519's second review).
        const now = 1800000000000;
        const pressed = { address: "PARKED", at: now - 2000 };
        const tellings = [
            ["a Go To pressed for it moments ago opens", "PARKED",
                { waking: "", goneTo: pressed }, "opens"],
            ["a second refusal of a press that opened it is held, not opened again", "PARKED",
                { waking: "", goneTo: pressed, opened: pressed.at }, "held"],
            ["a later press opens, though the one before it opened", "PARKED",
                { waking: "", goneTo: pressed, opened: now - 9000 }, "opens"],
            ["a press whose Go To went is held, as Joel types where it took him", "PARKED",
                { waking: "", goneTo: Object.assign({ went: true }, pressed) }, "held"],
            ["one refused while its press decides is held, till it didn't go", "PARKED",
                { waking: "", goneTo: Object.assign({ deciding: true }, pressed) }, "held"],
            ["one Go To is waking is unsaid", "PARKED",
                { waking: "PARKED", goneTo: pressed }, "unsaid"],
            ["a Go To a walk from outside asked for moments ago is held, no press of his",
                "PARKED", { waking: "", goneTo: pressed, walked: pressed.at }, "held"],
            ["a press after a walk's Go To opens", "PARKED",
                { waking: "", goneTo: pressed, walked: now - 9000 }, "opens"],
            ["a Go To pressed for another is held", "FARAWY",
                { waking: "", goneTo: pressed }, "held"],
            ["one told 14 s on still answers its press", "PARKED",
                { waking: "", goneTo: { address: "PARKED", at: now - 14000 } }, "opens"],
            ["a viewer no kitty took, told 20 s on, is held, never taking the keys", "PARKED",
                { waking: "", goneTo: { address: "PARKED", at: now - 20000 } }, "held"],
            ["a Go To pressed long ago is held, as a start's late refusal", "PARKED",
                { waking: "", goneTo: { address: "PARKED", at: now - 15000 } }, "held"],
            ["no Go To yet is held, as a walk's", "PARKED",
                { waking: "", goneTo: { address: "", at: 0 } }, "held"],
            ["no address is never one pressed for", "",
                { waking: "", goneTo: { address: "", at: now } }, "held"]
        ];
        for (const [what, address, going, want] of tellings) {
            const told = SessionRow.refusalTold(address, going, now);
            if (told !== want)
                failures.push(`refusalTold, ${what}: "${told}", not "${want}"`);
        }

        const names = [
            ["its row's name first", "Parked Quest", "Its Quest", "PARKED", "Parked Quest"],
            ["its quest's title with no row served", undefined, "Its Quest", "PARKED", "Its Quest"],
            ["a blank name is none", "  ", "", "PARKED", "PARKED"],
            ["nothing at all is nothing", null, null, undefined, ""]
        ];
        for (const [what, served, title, address, want] of names) {
            const said = SessionRow.footName(served, title, address);
            if (said !== want)
                failures.push(`footName, ${what}: "${said}", not "${want}"`);
        }
        // As the shell hands a session over: one with a record by the title
        // its presence names, one started in pi's host with none yet by the
        // quest's name the launcher gave it, never its id.
        const titleOf = presence => presence.questInfo.title;
        const handed = [
            ["one with a record by its presence's title", { address: "QEST-X",
                name: "Kelp", presence: { questInfo: { title: "Reef" } } }, "Reef"],
            ["one with no record yet by the quest's name it was started on",
                { address: "QEST-X", machine: "", name: "Kelp" }, "Kelp"],
            ["one with neither by its address", { address: "QEST-X", machine: "" }, "QEST-X"]
        ];
        for (const [what, session, want] of handed) {
            const said = SessionRow.footNameOf(undefined, session, titleOf);
            if (said !== want)
                failures.push(`footNameOf, ${what}: "${said}", not "${want}"`);
        }

        // What Joel hears of a walk, as Sessions counts it (tests/places.qml
        // holds the count): one folder gone or many, then how many
        // reopened, in Agents' words, and nothing where a word is missing.
        const words = { folderGone: "folder gone", foldersGone: "folders gone",
            reopened: "reopened" };
        const toldOf = [
            ["one folder gone", { gone: 1, reopened: 2 }, words,
                '[["1","folder gone"],["2","reopened"]]'],
            ["many folders gone", { gone: 2, reopened: 1 }, words,
                '[["2","folders gone"],["1","reopened"]]'],
            ["no words", { gone: 1, reopened: 0 }, {}, '[["1",""],["0",""]]']
        ];
        for (const [what, now, said, want] of toldOf) {
            const got = JSON.stringify(ReopenTally.told(now, said));
            if (got !== want)
                failures.push(`told, ${what}: ${got}, not ${want}`);
        }

        // A row to reopen whose window shut says what it worked on, then when it was
        // lost, then its machine, kept least; one from the last boot its folder alone.
        const lostRows = [
            ["its quest, when it was lost and its machine, the machine kept least",
                { side: "on harbour", quest: "Reef Survey", lost: "2026-12-09T01:24:09.000Z" },
                "12 min ago", "Reef Survey:3 \u00b7 12 min ago:2 \u00b7 on harbour:1"],
            ["no quest kept, when and its machine",
                { side: "on harbour", lost: "2026-12-09T01:24:09.000Z" }, "just now",
                "just now:2 \u00b7 on harbour:1"],
            ["one from the last boot, its folder alone", { side: "~/harbour" }, "",
                "~/harbour:1"],
            ["no row", undefined, "", ""]
        ];
        for (const [which, row, when, wanted] of lostRows) {
            const items = ReopenTally.sided(row, when);
            const drawn = items.map(item => `${item.said}:${item.keep}`).join(" \u00b7 ");
            if (drawn !== wanted)
                failures.push(`sided, ${which}: "${drawn}", not "${wanted}"`);
            const line = ReopenTally.sideSaid(items);
            const joined = items.map(item => item.said).join(" \u00b7 ");
            if (line !== joined)
                failures.push(`sideSaid, ${which}: "${line}", not "${joined}"`);
        }
        const lostAts = [
            ["a moment as the daemon keeps it", { lost: "2026-12-09T01:24:09.000Z" },
                Date.UTC(2026, 11, 9, 1, 24, 9)],
            ["none said", { side: "~" }, null],
            ["words no clock reads", { lost: "lately" }, null],
            ["no row", undefined, null]
        ];
        for (const [which, row, wanted] of lostAts) {
            const at = ReopenTally.lostAt(row);
            if (at !== wanted)
                failures.push(`lostAt, ${which}: ${at}, not ${wanted}`);
        }

        for (const failure of failures)
            console.warn(`FAIL ${failure}`);
        Qt.exit(failures.length === 0 ? 0 : 1);
    }
}

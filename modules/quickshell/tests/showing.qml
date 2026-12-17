// How the launcher tells a terminal what it shows
// (modules/quickshell/launcher/Showing.js), run in Qt's own JavaScript
// engine, the one the shell runs it in. The
// `the-launcher-shows-a-terminal-what-it-holds` check copies Showing.js
// beside this file and runs `qml -platform offscreen showing.qml`. Each
// case is a promise `launcher show` leans on: a step names its row by its
// name in any case or a unique start of it, a miss offers the names
// nearest it, and a row and its drawer reach the terminal as the words
// the launcher draws, with nothing it doesn't.
import QtQuick
import "Beside.js" as Beside
import "SearchStands.js" as SearchStands
import "Showing.js" as Showing

QtObject {
    id: cases

    Component.onCompleted: {
        try {
            run();
        } catch (error) {
            console.warn(`the test threw: ${error}`);
            Qt.exit(1);
        }
    }

    property int failed: 0

    // A ReadyRows as SearchStands reads one and the link it searches over, only
    // the properties a search's state says, and the report as the launcher binds
    // it with reports on, each making counted.
    property QtObject wired: QtObject {
        property int asked: 0
        property var awaited: ({})
        property var wire: null
        property int linesHeard: 0
    }
    property QtObject searched: QtObject {
        property string asking: "tada"
        property string reasked: ""
        property string lostTwice: ""
        property var found: ({ words: null, keys: [], found: 0 })
        property var lost: null
        property string typedAsking: ""
        property string typedReasked: ""
        property var typedLost: null
        property int searchesEnded: 0
        property bool searchless: false
        property QtObject link: cases.wired
    }
    readonly property var reports: ({ made: 0 })
    readonly property string report: {
        reports.made += 1;
        const held = [{ row: { from: { searchedThrough: cases.searched } } }];
        return JSON.stringify(SearchStands.placeTurns(held));
    }

    function expect(what, got, wanted) {
        if (JSON.stringify(got) !== JSON.stringify(wanted)) {
            const said = `got ${JSON.stringify(got)}, wanted ${JSON.stringify(wanted)}`;
            console.warn(`FAIL ${what}: ${said}`);
            failed += 1;
        }
    }

    function run() {
        const home = ["Now", "Agents", "Programs", "People", "Desktop", "Machine", "Network",
            "Keyboards"].map(name => ({ key: `category:${name.toLowerCase()}`, name }));
        const idOf = row => row.key;
        const named = found => found.row ? found.row.name : found;
        // Which row a step names.
        expect("by its name", named(Showing.step(home, "Machine", idOf)), "Machine");
        expect("in any case", named(Showing.step(home, "machine", idOf)), "Machine");
        expect("by its steady id", named(Showing.step(home, "category:people", idOf)), "People");
        expect("by the only name it starts", named(Showing.step(home, "mach", idOf)), "Machine");
        const inside = [{ key: "a", name: "Start a Session" }, { key: "b", name: "Sessions" },
            { key: "c", name: "Sessions to Reopen" }];
        expect("hyphens for spaces", named(Showing.step(inside, "start-a-session", idOf)),
            "Start a Session");
        expect("a whole name before a longer one it starts",
            named(Showing.step(inside, "sessions", idOf)), "Sessions");
        expect("a start of several offers each", Showing.step(home, "p", idOf),
            { near: ["Programs", "People"] });
        // A miss offers the names nearest it.
        expect("a swap is near", Showing.step(home, "mahcine", idOf), { near: ["Machine"] });
        expect("a letter dropped is near", Showing.step(home, "netwrk", idOf),
            { near: ["Network"] });
        expect("nothing near offers nothing", Showing.step(home, "zebra", idOf), { near: [] });
        expect("an empty step names nothing", Showing.step(home, "", idOf), { near: [] });
        expect("a row with no name is never named", Showing.step([{ key: "x", name: "" }],
            "x", idOf), { near: [] });
        // A row as the terminal reads it.
        expect("a figure", Showing.shaped({ key: "disk:space", name: "Space", side: "412 GB free",
            figure: true, glyph: "\u25c6", hue: "machine", run: () => {} },
            { id: "computer\u203adisk:space", kind: "action", verb: "copy", holds: false,
                drawer: null }),
            { id: "computer\u203adisk:space", name: "Space", kind: "figure", holds: false,
                key: "disk:space", glyph: "\u25c6", hue: "machine", side: "412 GB free",
                verb: "copy" });
        expect("a place that holds more, its getters left out",
            Showing.shaped({ key: "category:computer", name: "Machine", count: "Disk \u00b7 Power",
                side: () => "never", verbs: () => [] },
            { id: "category:computer", kind: "place", verb: "open", holds: true, drawer: null }),
            { id: "category:computer", name: "Machine", kind: "place", holds: true,
                key: "category:computer", count: "Disk \u00b7 Power", verb: "open" });
        // Now's row with three sessions wanting Joel read as nothing at its
        // right in a terminal on 2026-12-11, its side given way whole.
        // Each row is made as Launcher.qml's sidesOf makes Now's: its side
        // its items joined. What's read is the side beside its items, as
        // the terminal takes them (in-a-terminal's layout.rs, whose cases
        // lay the first of these rows), which fits a side by its items
        // only where they join to it.
        const rowOf = (side, items) => Showing.shaped({ key: "collection:on", name: "Now",
            side, sideItems: items },
            { id: "on", kind: "place", verb: "", holds: true, drawer: null });
        const sided = items => {
            const row = rowOf(items.map(item => item.said).join(" \u00b7 "), items);
            return [row.side, row.sideItems];
        };
        const reef = "Chart the Whole Reef needs you";
        expect("a side that stays is said item by item, each as much kept as the launcher "
            + "ranks it, and they join to the side",
            sided([{ said: reef, keep: 1, words: true, stays: true },
                { said: "2 min", keep: 2, stays: true }, { said: "1 more", keep: 3, stays: true }]),
            [`${reef} \u00b7 2 min \u00b7 1 more`,
                [{ said: reef, stays: true, words: true, keep: 1 },
                    { said: "2 min", stays: true, keep: 2 },
                    { said: "1 more", stays: true, keep: 3 }]]);
        expect("one that may go is said among those that stay, with no word that it stays",
            sided([{ said: "3 running" }, { said: "10:00", stays: true }]),
            ["3 running \u00b7 10:00", [{ said: "3 running" }, { said: "10:00", stays: true }]]);
        expect("a side whose every item may go is said by its string alone",
            sided([{ said: "Foot", keep: 2 }, { said: "workspace 2", keep: 1 }]),
            ["Foot \u00b7 workspace 2", undefined]);
        expect("items that aren't the side as it's said, as with an empty one among them or a "
            + "side of other words, are left out, so the terminal never fits by them",
            [sided([{ said: reef, words: true, stays: true }, { said: "", stays: true },
                { said: "1 more", stays: true }])[1],
                rowOf("Another thing", [{ said: reef, words: true, stays: true }]).sideItems],
            [undefined, undefined]);
        // Its drawer as the drawer draws it.
        expect("a drawer's facts, one not read yet null, a missing one gone",
            Showing.drawer({ title: "nvme0n1", eyebrow: "Disk", facts: [{ label: "Model",
                value: "PM9A1" }, null, { label: "Temperature", value: null },
            { heading: "Health" }, { label: "Wear", value: 3, qualifier: "%" }], body: "" }),
            { eyebrow: "Disk", title: "nvme0n1", facts: [{ label: "Model", value: "PM9A1" },
                { label: "Temperature", value: null }, { heading: "Health" },
                { label: "Wear", value: "3", qualifier: "%" }] });
        expect("a moment's groups, an empty one gone, its say the body",
            Showing.drawer({ now: true, eyebrow: "Saturday", say: "1 needs you",
                groups: [[{ label: "Next", value: "Standup" }], [null]] }),
            { eyebrow: "Saturday", body: "1 needs you",
                groups: [[{ label: "Next", value: "Standup" }]] });
        expect("its nerdy bits, one with no value gone, as Drawer.qml leaves it out",
            Showing.drawer({ title: "Work Network", nerd: [{ label: "Reason",
                value: "NetworkHealthy" }, { label: "Tunnel Mode", value: "" }, null] }),
            { title: "Work Network", nerd: [{ label: "Reason", value: "NetworkHealthy" }] });
        expect("a styled body said as words", Showing.drawer({ title: "Mail", styled: true,
            body: "<b>Joel</b> &amp; Ada<br>said hi" }),
            { title: "Mail", body: "Joel & Ada\nsaid hi" });
        expect("a drawer saying nothing is none", Showing.drawer({ title: "", body: " " }), null);
        // Whether it's shown at all: only while it says more than its row.
        const folder = { name: "drafts", side: "2 items \u00b7 just now" };
        expect("a folder's plate with only a preview opens", Showing.adds({ title: "drafts",
            eyebrow: "in ~/picked \u00b7 Folder", facts: [],
            preview: { lines: ["older", "one.md"], quiet: true } }, folder), true);
        expect("as one with only a picture in its preview does", Showing.adds({ title: "a.png",
            preview: { picture: "/n/a.png" } }, { name: "a.png" }), true);
        expect("a plate with only its kind beside its row's name doesn't",
            Showing.adds({ title: "archive.zip", eyebrow: "in ~/picked \u00b7 ZIP", facts: [] },
                { name: "archive.zip", side: "48.0 kB \u00b7 just now" }), false);
        expect("nor does one whose body is its row's side", Showing.adds({ title: "drafts",
            body: folder.side, preview: { lines: [] } }, folder), false);
        // The one drawer that repeats its row: its note whole, where the row cut it.
        const answer = { name: "Both Trips", note: "it counts in both totals" };
        const leads = { title: "Both Trips", body: "it counts in both totals", prose: true };
        expect("a drawer of its row's note says nothing the row doesn't, but is the note's "
            + "place where the row couldn't say it whole; not for a row that takes its note "
            + "off while its drawer is out, nor a drawer of other words, nor a row with none",
            [Showing.adds(leads, answer), Showing.saysCutNote(leads, answer, true),
                Showing.saysCutNote(leads, answer, false),
                Showing.saysCutNote(leads, Object.assign({ noteInDrawer: true }, answer), true),
                Showing.saysCutNote({ title: "Both Trips", body: "other" }, answer, true),
                Showing.saysCutNote({ title: "Both Trips" }, { name: "Both Trips" }, true)],
            [false, true, false, false, false, false]);
        expect("a fact, a picture or words the row doesn't say open it", [
            Showing.adds({ title: "drafts", facts: [null, { label: "Owner", value: "Ada" }] },
                folder),
            Showing.adds({ title: "drafts", picture: "/n/a.png" }, folder),
            Showing.adds({ title: "drafts", body: "Kept for later." }, folder),
            Showing.adds({ now: true }, folder)
        ], [true, true, true, true]);
        // A row with no drawer of its own has one made of its name and whole words, which a
        // row standing for it shows too, as a to-do's act for its quest: shown while the
        // quest's words say more than the act's name and side, and not where it has none.
        const questSaid = { key: "quest:QEST-E", name: "Quest E", reads: "What it is about." };
        const questAct = { name: "Open Its Hypha", side: "Quest E" };
        expect("a drawer made of a row is its name, whole words and picture",
            Showing.composed(questSaid),
            { title: "Quest E", body: "What it is about.", picture: "", across: 0, down: 0 });
        expect("a row standing for another shows the drawer made of that one while it says"
            + " more than its own name and side",
            [Showing.adds(Showing.composed(questSaid), questAct),
                Showing.adds(Showing.composed({ name: "Quest E" }), questAct)],
            [true, false]);
        // Its fold says what the row doesn't too, so a session whose glance has nothing yet
        // still opens on its quest and machine under z a; a fold of no value doesn't.
        expect("a fold the row doesn't say opens it", [
            Showing.adds({ title: "drafts", facts: [],
                nerd: [{ label: "Hypha", value: "QEST-1" }] }, folder),
            Showing.adds({ title: "drafts", facts: [], nerd: [{ label: "Hypha", value: "" }] },
                folder)
        ], [true, false]);
        // A drawer borrowed by another row leaves out what that row says.
        const keyboard = { title: "ErgoDox EZ", eyebrow: "on USB \u00b7 keyboard", facts: [
            { label: "Layer", value: "Numb \u00b7 locked" }, { label: "Locks", value: "none" },
            null, { heading: "Light" }] };
        expect("a borrowed drawer drops the fact its row's side says",
            Showing.besides(keyboard, { side: "Numb \u00b7 locked ", note: "" }).facts,
            [{ label: "Locks", value: "none" }, null, { heading: "Light" }]);
        expect("and keeps the rest of it, and every fact when the row says none", [
            Showing.besides(keyboard, { side: "Numb" }).facts.length,
            Showing.besides(keyboard, {}).eyebrow
        ], [4, "on USB \u00b7 keyboard"]);
        expect("none borrowed stays none", Showing.besides(null, { side: "on" }), null);
        // Which of a thing's rows are its acts, said apart for `launcher do`.
        const sure = () => [{ key: "sure", name: "Clear 3 GB?", sure: true }];
        const act = (one, verbs) => Showing.isAct(one, verbs, one.key);
        expect("Return's act and a plain verb are acts", [
            act({ key: "return:copy", name: "Copy" }, []),
            act({ key: "copy", name: "Copy" }, ["copy"])
        ], [true, true]);
        expect("a verb that asks first stays an act",
            act({ key: "clear", name: "Clear", verbs: sure, targets: sure }, ["clear"]), true);
        const pairing = () => [{ key: "pair", name: "Pair" }, { key: "trust", name: "Trust" }];
        expect("a verb that's a thing, a device heard, is a row",
            act({ key: "bluetooth:buds", name: "Buds", verbs: pairing }, ["bluetooth:buds"]),
            false);
        const insides = () => [{ key: "open", name: "Open" }, { key: "a.md", name: "a.md" }];
        expect("a folder inside a folder, holding its insides as its targets, is a row",
            act({ key: "drafts", name: "drafts", verbs: insides, targets: insides }, ["drafts"]),
            false);
        expect("a row that's none of the thing's verbs is a row",
            act({ key: "part", name: "Model" }, ["copy"]), false);
        // A row's note is said in its drawer, once, as a sentence.
        expect("a note becomes the drawer's sentence",
            Showing.noted(keyboard, "the layer lock key lets it go").body,
            "The layer lock key lets it go.");
        expect("its own words come first, the note after them, never unsaid",
            Showing.noted({ title: "Disks", body: "Filling fast." }, "full in 3 days").body,
            "Filling fast. Full in 3 days.");
        const sharing = { title: "Sharing", facts: [{ label: "Window", value: "Firefox" },
            { label: "Screen", value: "desktop \u00b7 2880x1800" }] };
        expect("a note its title or facts say, part by whole part, stays out", [
            Showing.noted(keyboard, "none \u00b7 ergodox ez").body,
            Showing.noted(sharing, "Firefox, desktop").body,
            Showing.noted(keyboard, "").body
        ], [undefined, undefined, undefined]);
        expect("a part found only inside a word is said",
            Showing.noted(keyboard, "on").body, "On.");
        expect("an address alone is said as written, and a path opening a sentence ends it", [
            Showing.noted(sharing, "portal.example/sign-in").body,
            Showing.noted(sharing, "/nix full in 6 h").body
        ], ["portal.example/sign-in", "/nix full in 6 h."]);
        expect("a note ending as a sentence keeps its end, and none stays none", [
            Showing.noted({ title: "Lag" }, "waiting on memory!").body,
            Showing.noted(null, "on")
        ], ["Waiting on memory!", null]);
        // The empty line says a place holds nothing, over its ways elsewhere too.
        const history = { name: "History", elsewhere: true };
        const none = "Nothing unread from the desktop.";
        expect("an empty place says so, and so does nothing found", [
            Showing.saysNothing("", [], ""),
            Showing.saysNothing("zz", [], none)
        ], [true, true]);
        expect("over only a way elsewhere it says so, the row still there",
            Showing.saysNothing("", [history], none), true);
        expect("but not with nothing to say it with, nor beside a row of its own", [
            Showing.saysNothing("", [history], ""),
            Showing.saysNothing("", [{ name: "Peter" }, history], none)
        ], [false, false]);
        expect("and with something typed, only when nothing answers",
            Showing.saysNothing("hist", [history], none), false);
        expect("the line saying nothing wears the mark its nothing means", [
            Showing.nothingMark("zz", null),
            Showing.nothingMark("zz", { key: "on:waiting:desktop" }),
            Showing.nothingMark("", { key: "on:waiting:desktop" }),
            Showing.nothingMark("", { key: "on:waitingOnYou" }),
            Showing.nothingMark("", { key: "capture:recent" }),
            Showing.nothingMark("", {})
        ], ["nothingFound", "nothingFound", "forYouEmpty", "forYouEmpty", "nothingHere",
            "nothingHere"]);
        expect("and with nothing typed and nothing stepped into, the greeting",
            Showing.nothingMark("", null), "greeting");
        // A drawer's acts are its row's verbs, Return's first by ↵ and the
        // rest by their own keys where they have one (the drawer spec's
        // part 6); a drawer giving its own keeps them, and a row of none
        // gives none.
        const verbs = [{ key: "verb:copy", name: "Copy It", actKey: "y" },
            { key: "verb:hour", name: "For an Hour", actKey: "a" },
            { key: "verb:peek", name: "Peek" }, { key: "verb:blank", name: "" }];
        expect("a drawer's acts are its row's verbs, Return's first",
            Showing.acted({ title: "Charge" }, { verbs: () => verbs }).acts, [
                { name: "Copy It", key: "\u21b5" }, { name: "For an Hour", key: "a" },
                { name: "Peek", key: "" }]);
        const own = { title: "Shot", acts: [{ name: "Take It", key: "\u21b5" }] };
        expect("a drawer's own acts stay, and a row of no verbs gives none", [
            Showing.acted(own, { verbs: () => verbs }),
            Showing.acted({ title: "Drafts" }, { name: "Drafts" }).acts,
            Showing.acted(null, { verbs: () => verbs })
        ], [own, undefined, null]);
        // One reached by the step inside alone is left off the line, first
        // or not, and where it leads, Return's mark goes with it: the next
        // isn't what Return does, so it keeps its own key.
        const stepped = { key: "verb:map", name: "Map", stepOnly: true };
        expect("a verb the step inside alone reaches is left off a drawer's acts", [
            Showing.acted({ title: "Charge" }, { verbs: () => [verbs[0], stepped, verbs[2]] }).acts,
            Showing.acted({ title: "Charge" }, { verbs: () => [stepped, verbs[1]] }).acts,
            Showing.acted({ title: "Charge" }, { verbs: () => [stepped] }).acts
        ], [[{ name: "Copy It", key: "\u21b5" }, { name: "Peek", key: "" }],
            [{ name: "For an Hour", key: "a" }], undefined]);
        // The showing report says how the held place's own search stands, so a
        // check whose rows never came inside a place says why: the turns of the
        // rows its source searches through, as ReadyRows says its own state.
        const rowsAsking = asking => ({ place: "emoji", asking, reasked: "", lostTwice: "",
            found: { words: "ta", keys: ["a", "b"], found: 5 }, lost: { words: "tad" },
            typedAsking: "", typedReasked: "", typedLost: { within: "row", words: "t" },
            searchesEnded: 1, searchless: false,
            link: { asked: 2, awaited: { 7: true }, wire: {}, linesHeard: 40 } });
        const stands = { asking: "tada", reasked: "", lostTwice: "", foundWords: "ta",
            keysHeld: 2, foundAll: 5, lost: "tad", typedAsking: "", typedReasked: "",
            typedLost: "row\nt", ended: 1, searchless: false };
        const linked = { asked: 2, awaiting: ["7"], wire: true, heard: 40 };
        expect("a search's turns and its link's counters are said apart",
            [SearchStands.turns(rowsAsking("tada")), SearchStands.link(rowsAsking("tada")),
                SearchStands.link(Object.assign(rowsAsking(""), { link: null }))],
            [stands, linked, { asked: null, awaiting: [], wire: false, heard: null }]);
        const emoji = { row: { name: "Emoji", from: { searchedThrough: rowsAsking("tada") } } };
        const above = { row: { name: "Programs", from: { searchedThrough:
            Object.assign(rowsAsking(""), { place: "applications" }) } } };
        const unasked = { row: { name: "Desktop", from: { searchedThrough: null } } };
        const sourceless = { row: { name: "Smileys" } };
        const placed = Object.assign({ place: "emoji" }, stands);
        expect("a held place says how its own search stands, and whose it is",
            SearchStands.placeTurns([emoji]), placed);
        expect("a step beneath it with no source says the place's still",
            SearchStands.placeTurns([unasked, emoji, sourceless]), placed);
        // What's typed goes to the deepest source held and to none above it.
        expect("but one beneath it whose own source searches none says none, not the place's",
            SearchStands.placeTurns([emoji, unasked]), null);
        expect("of two places held, each searching, the deeper's is said",
            [SearchStands.placeTurns([above, emoji]),
                SearchStands.placeTurns([emoji, above])?.place],
            [placed, "applications"]);
        expect("home says none, a place searching no daemon, and a step with no source",
            [SearchStands.placeTurns([]), SearchStands.placeTurns([unasked]),
                SearchStands.placeTurns([sourceless, { row: { from: {} } }]),
                SearchStands.placeTurns([null, {}])],
            [null, null, null, null]);
        // With reports on the report is a binding, made again when anything it read
        // moves, as `report` here is of the same turns: lines heard, asks sent and
        // finds awaited with no turn make none, and a turn makes exactly one.
        const before = reports.made;
        wired.linesHeard += 1;
        wired.linesHeard += 1;
        wired.asked += 1;
        wired.awaited = { 7: true };
        wired.wire = {};
        expect("lines heard, asks sent and finds awaited with no turn make no new report",
            [reports.made - before, JSON.parse(report).lost], [0, null]);
        searched.lost = { words: "tada" };
        expect("a loss with rows unchanged makes exactly one, saying it",
            [reports.made - before, JSON.parse(report).lost], [1, "tada"]);
        searched.searchless = true;
        expect("and a daemon that can't search one more",
            [reports.made - before, JSON.parse(report).searchless], [2, true]);
        // The launcher's own source, which the check copies beside this file, since
        // only the running launcher makes the report: it says the turns and reads
        // none of the link, whose counters the searching call alone says. And
        // ReadyRows' own, whose state is these two parts.
        const view = Beside.text(Qt.resolvedUrl("launcher-view.txt"));
        expect("the launcher's report says the held place's turns, only where reports are read",
            view.includes("\n            placeSearch: Options.reports "
                + "? SearchStands.placeTurns(root.held) : null,\n"), true);
        expect("and reads none of its link",
            ["link(", "turns("].filter(part => view.includes(`SearchStands.${part}`)), []);
        // Programs, Code, Taken and Tabs hold the words last searched past
        // the launcher's shut, so the call saying a source's search by its
        // name answers only where a test reads reports, never in Joel's
        // own session, and nothing else of the launcher reads that state.
        expect("the searching call says a source's search only where reports are read",
            view.includes("        function searching(name: string): string {\n"
                + "            if (!Options.reports) {\n")
                && view.includes("                return \"refused\";\n            }\n"
                    + "            return JSON.stringify("
                    + "root.sourcesNamed[name]?.searchState?.() ?? null);\n"), true);
        expect("and it alone reads a source's whole state",
            view.split(".searchState").length - 1, 1);
        // The made call says the last rows each source made by key or name,
        // which a search's answer makes too, so it says them only there as
        // well, and nothing else of the launcher says that list.
        expect("the made call says which rows were made lately only where reports are read",
            view.includes("                lately: Options.reports "
                + "? root.tallies(\"lately\") : {},\n"), true);
        expect("and it alone says them", view.split("tallies(\"lately\")").length - 1, 1);
        // The spans kept of each opening name the rows stepped into and
        // acted on, so the two calls that say them say none there either.
        expect("the traced calls say the spans kept only where reports are read",
            ["traced()", "tracedLatest()"].filter(call => !view.includes(
                `            return Options.reports ? traces.${call} : "[]";\n`)), []);
        expect("and they alone say them", view.split("traces.traced").length - 1, 2);
        expect("nor does the launcher read the spans kept another way",
            ["traces.spans", "traces.opening", "traces.waiting", "traces.unsent"]
                .filter(read => view.includes(read)), []);
        // A parting word held keeps the shut card drawn over the rows of
        // the place copied from, and home unkept, for as long as it's held,
        // so the call that holds one moves nothing but where a test reads
        // reports.
        expect("the call holding a parting word moves nothing where reports aren't read",
            view.includes("        function holdParting(held: bool): void {\n"
                + "            if (!Options.reports)\n                return;\n"
                + "            root.partingHeld = held;\n"), true);
        expect("and it alone holds one", view.split("partingHeld = ").length - 1, 1);
        expect("a ReadyRows says its search's state from the same two parts",
            Beside.text(Qt.resolvedUrl("source-ReadyRows.txt")).includes("        return "
                + "Object.assign(SearchStands.turns(ready), SearchStands.link(ready));\n"), true);
        // Each of these six searches its daemon by ReadyRows' search and names
        // those rows as what it searches through, or its place would say none
        // as home does. One that searches another way, as Meetings does by what's
        // typed inside a row and the notices by their own link, names none.
        expect("a source says the state of the rows it names as searched through",
            ["    property var searchedThrough: null\n",
                "        return searchedThrough?.searchState() ?? null;\n"].filter(line =>
                !Beside.text(Qt.resolvedUrl("source-Provider.txt")).includes(line)), []);
        const searching = ["Applications", "Capture", "Code", "Emoji", "Quests", "Tabs"];
        expect("Programs, Taken, Code, Emoji, Quests and Tabs each name the rows they search by",
            searching.filter(name => {
                const source = Beside.text(Qt.resolvedUrl(`source-${name}.txt`));
                return !source.includes("ready.search(")
                    || !source.includes("\n    id: provider\n    searchedThrough: ready\n");
            }), []);
        awaitedCases(view);
        stillReadCases(view);
        if (failed > 0) {
            console.warn(`${failed} failed`);
            Qt.exit(1);
        } else {
            Qt.exit(0);
        }
    }

    // Which collections a terminal's find is told it still awaits, and by
    // what name (Showing.awaited; council 000009 over #8548: only the
    // notices' were held, and only on niri). A source here says whether
    // its answer is coming and counts each asking, since asking one is
    // what sends its search.
    function awaitedCases(view) {
        const asked = [];
        const source = (name, fields, still) => Object.assign({
            settings: { name },
            findingStill: letters => {
                asked.push(`${name} ${letters}`);
                return still ?? true;
            }
        }, fields);
        const sources = [
            source("notices", { collection: { title: "Notices" } }),
            source("emoji", { collection: { title: "Emoji", searched: false } }),
            source("capture", { collection: { title: "Capture", searched: false },
                gathers: () => [] }),
            source("screen-text", { findingFor: "Capture" }),
            source("quests", { collection: { title: "Hyphae" } }, false),
            source("people", {}),
            { settings: { name: "clocks" }, collection: { title: "Clocks" } },
            source("late", { collection: { title: "Late" } }, "yes")
        ];
        expect("a find awaits those gathering asks, each once by the name the launcher shows",
            Showing.awaited(sources, "tada"), ["Notices", "Capture", "people"]);
        expect("and one found only in its own place is never asked, which would send its search",
            asked, ["notices tada", "capture tada", "screen-text tada", "quests tada",
                "people tada", "late tada"]);
        asked.length = 0;
        expect("under two letters, blanks aside, none is awaited or asked",
            [Showing.awaited(sources, "t"), Showing.awaited(sources, " t "), asked],
            [[], [], []]);
        expect("two letters apart are two", Showing.awaited(sources.slice(0, 1), "t a"),
            ["Notices"]);
        expect("and the launcher tells a terminal those and no others",
            view.includes("        const coming = Showing.awaited(sources, letters);\n")
                && !view.includes("findingStill"), true);
    }

    // What a terminal's show says is still being read (Showing.stillRead), so it asks
    // again: a row whose side waits for its first figure of a watch shows the figure of
    // the watch before, and a terminal that asked once took it for the one read (a
    // council over the first-read hold, 2026-12-15).
    function stillReadCases(view) {
        const reading = { stillReading: true };
        const read = { stillReading: false };
        const rows = (...fields) => fields.map((one, at) => Object.assign({ name: `r${at}` }, one));
        expect("a look is still read while a provider of a row in it reads on, the row live"
            + " from it or the collection it opens, and never for another's reading",
            [Showing.stillRead([reading, read], rows({ live: reading })),
                Showing.stillRead([reading, read], rows({}, { from: reading })),
                Showing.stillRead([reading, read], rows({ live: read }, { from: read })),
                Showing.stillRead([reading], rows({}, {}))],
            [true, true, false, false]);
        expect("and while a row's side waits for its first figure, whoever reads",
            [Showing.stillRead([read], rows({ live: read }, { sideWaits: true })),
                Showing.stillRead([], rows({ sideWaits: true })),
                Showing.stillRead([read], [{ sideWaits: false }, null])],
            [true, true, false]);
        expect("and the launcher reads the rows a terminal saw by that rule, holding none"
            + " of its own",
            [view.includes("        return Showing.stillRead(sources, trail.concat(listed));\n"),
                view.includes("stillReading === true")], [true, false]);
    }
}

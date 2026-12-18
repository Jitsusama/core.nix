// Where a step of Agents goes, by the place its row names, run in Qt's
// own JavaScript engine, the one the shell runs it in. The
// `a-step-of-agents-goes-where-its-place-says` check copies
// modules/quickshell/launcher/Mycelium.js, tests/lib/Expect.js and the
// seam's own rows (modules/agents/contract/places.json) beside this file
// and runs it offscreen. Every step the fixture serves is taken one of
// the three ways the seam names, so a place the daemon gains that the
// shell can't open fails here, before a row is drawn.
import QtQuick
import "Expect.js" as Expect
import "launcher/Mycelium.js" as Mycelium
import "launcher/MyceliumLens.js" as Lens

QtObject {
    Component.onCompleted: Expect.run(cases)

    // What a file the check copied beside this one says.
    function copied(name) {
        const request = new XMLHttpRequest();
        request.open("GET", Qt.resolvedUrl(name), false);
        request.send();
        return request.responseText;
    }

    // The fixture's records, read as the check copied them.
    function fixture() {
        return JSON.parse(copied("places.json"));
    }

    // The places a look may name, as mycelium-link lists them a line each
    // (its places.txt), with the scheme let go as the launcher's place hears them.
    function lookPlaces() {
        return copied("places.txt").split("\n").filter(line => line !== "")
            .map(line => line.slice(line.indexOf(":") + 1));
    }

    function cases() {
        Expect.same("a name is written with its colon and slash escaped",
            Mycelium.part("tree.kelp:jitsusama/tides"), "tree.kelp%3Ajitsusama%2Ftides");
        Expect.same("and read back as it was", Mycelium.unpart("tree.kelp%3Ajitsusama%2Ftides"),
            "tree.kelp:jitsusama/tides");
        Expect.same("a name that held an escape comes back whole",
            Mycelium.unpart(Mycelium.part("50%3A off")), "50%3A off");

        for (const place of ["mycelium", "cells", "cell/TIDE01", "lens/standing/moving",
            "lens/network/repo.kelp", "lens/network/repo.kelp/rest", "lens/heaviest", "networks",
            "networks/rest/group", "network/ties.reef02", "machines", "machines/idle",
            "machines/away", "machines/holding", "machine/heron", "machine/heron/networks",
            "machine/heron/machines", "network/ties.reef02/networks",
            "network/ties.reef02/machines", "cell/TIDE01/networks", "cell/TIDE01/started",
            "health", "footprint", "carried",
            "footprint/machines", "footprint/disk", "footprint/node",
            "lens/standing/moving/filter/heron kelp", "lens/costliest/sort/age!",
            "lens/network/repo.kelp/filter/heron/sort/spend/rest", "lens/network/rest",
            "lens/machine/filter/sort/age"])
            Expect.expect(`the daemon serves ${place}`, Mycelium.served(place), "not served");
        for (const place of ["", "cell", "cell/", "cell/TIDE01/page", "networks/rest", "spend",
            "machines/heron", "health/cells", "health/links", "quest/QEST-20261203-TIDE01",
            "cells/TIDE01",
            "lens", "lens/standing/moving/filter/heron/sort/age/rest/rest",
            "cell/TIDE01/machines", "machine/heron/cells",
            "network//machines"])
            Expect.expect(`the daemon serves no ${JSON.stringify(place)}`,
                !Mycelium.served(place), "served");

        Expect.same("a lens's name says its holder, then what it keeps, its order and its fold",
            Lens.of("lens/network/repo.kelp/filter/heron moving/sort/spend!/rest"),
            { base: "lens/network/repo.kelp", filter: ["heron", "moving"], order: "spend!",
                folds: true });
        Expect.same("and one asked nothing is its own base", Lens.of("lens/costliest"),
            { base: "lens/costliest", filter: [], order: "", folds: false });
        Expect.same("a network called rest is a holder, never a fold",
            Lens.of("lens/network/rest"),
            { base: "lens/network/rest", filter: [], order: "", folds: false });
        // Mycelium.js takes any name under `lens` of a lens's length as served, since the
        // daemon answers one that is no lens's with no row; what a lens is, is read here.
        for (const place of ["cells", "lens", "lens//moving", "lens/standing",
            "lens/costliest/filter", "lens/costliest/sort/age/filter/heron",
            "lens/costliest/rest/rest", "lens/costliest/heron"])
            Expect.same(`${JSON.stringify(place)} is no lens`, Lens.of(place), null);
        Expect.same("a machine called filter is a holder, never a filter with no words",
            Lens.of("lens/machine/filter/sort/age"),
            { base: "lens/machine/filter", filter: [], order: "age", folds: false });
        Expect.same("a lens asked for is named by its words in lower case, each once, then "
            + "its order", Lens.asked("lens/standing/moving", ["Heron", " kelp heron"],
                "age!"), "lens/standing/moving/filter/heron kelp/sort/age!");
        Expect.same("a word's colon and slash are written as a part writes them, and read "
            + "back", [Lens.asked("lens/costliest", ["tree.kelp:joel/lamps"], ""),
                Lens.of("lens/costliest/filter/tree.kelp%3Ajoel%2Flamps").filter],
            ["lens/costliest/filter/tree.kelp%3Ajoel%2Flamps", ["tree.kelp:joel/lamps"]]);
        Expect.same("and one asked for neither is the lens",
            Lens.asked("lens/costliest", [], ""), "lens/costliest");
        Expect.same(":sort with a word orders by it, with a ! the other way round; alone "
            + "it puts the lens's own order back; a ! alone turns the order asked round, "
            + "and back, and with none asked has nothing to turn",
            [Lens.ordered("", "Age", false), Lens.ordered("spend", "age", true),
                Lens.ordered("age!", "", false), Lens.ordered("age", "", true),
                Lens.ordered("age!", "", true), Lens.ordered("", "", true)],
            ["age", "age!", "", "age!", "age", null]);
        Expect.same("a lens asked for is its holder's, as the lens is",
            [Mycelium.thingOf("lens/network/repo.kelp/filter/heron/sort/age"),
                Mycelium.thingOf("lens/standing/moving/filter/heron"),
                Mycelium.catalogued("lens/costliest/sort/age")],
            ["network:repo.kelp", "", "list"]);

        Expect.same("AI Spend is the launcher's collection", Mycelium.ours("spend"),
            { collection: "spend" });
        Expect.same("Landed is Agents' own row", Mycelium.ours("landed"), { own: "landed" });
        Expect.same("the queue is the collection named for its jobs", Mycelium.ours("queue"),
            { collection: "jobs" });
        Expect.same("Spec is Agents' own row", Mycelium.ours("spec"), { own: "spec" });
        Expect.same("a collection whole names no one thing, and a quest does",
            ["spend", "spec", "quest/QEST-20261203-TIDE01", "budget/proxy", "repository/kelp"]
                .map(place => Mycelium.oneOf(Mycelium.ours(place))),
            [false, false, true, true, true]);
        Expect.same("a quest is found in Quests by its id",
            Mycelium.ours("quest/QEST-20261203-TIDE01"),
            { collection: "quests", quest: "QEST-20261203-TIDE01" });
        Expect.same("a repository in Code by its key", Mycelium.ours("repository/kelp"),
            { collection: "code", repository: "kelp" });
        Expect.same("a budget in AI Spend by its name, as it was written",
            Mycelium.ours("budget/proxy%3Aweek"), { collection: "spend", budget: "proxy:week" });
        Expect.same("a place of the daemon's is none of the launcher's",
            Mycelium.ours("cells"), null);
        Expect.same("nor is a quest with no id", Mycelium.ours("quest/"), null);
        Expect.same("every collection a place of the launcher's is held by, each once",
            Mycelium.lenders().slice().sort(),
            ["asked", "code", "jobs", "quests", "receptors", "spend"]);
        // Rows whose step holds only what the launcher has for them, each kept with
        // whether it was made a line, as one served no act that holds what Agents lists
        // under it and one that stands on the launcher's own row: those whose making no
        // longer says what they hold are named by place, one still said rightly left as it
        // is, and one its place serves no more named with them, to be forgotten.
        const bare = {
            "networks/rest": { moorings: { line: true, under: 0 }, pilings: { line: true,
                    under: 2 }, slipway: { line: false, under: 0 }, jetty: { line: false,
                    under: 1 } },
            health: { quay: { line: true, under: 0 } },
            mycelium: {}
        };
        const asked = [];
        Expect.same("the rows whose making no longer says what is under them, by place",
            [Mycelium.turned(bare, (one, place, key) => {
                    asked.push(`${place} ${key}`);
                    return one.under === 0;
                }), asked.length, asked[0], asked[asked.length - 1],
                Mycelium.turned(bare, one => one.line), Mycelium.turned({}, () => true)],
            [[["networks/rest", ["pilings", "slipway"]]], 5, "networks/rest moorings",
                "health quay", [], []]);
        Expect.same("and one its place serves no more is named with them",
            Mycelium.turned(bare, (one, place) => place === "health" ? null : one.line),
            [["health", ["quay"]]]);
        // A cell's Return that leads with its answer is made of its session and of what
        // it asks, each come to the shell apart from its row: noted with what it was made
        // of, a row is named once that reads otherwise and forgotten as it's named, since
        // let go it's made again and notes itself anew, a place left with none going too.
        Expect.same("a cell's answer is made of whether its session is heard and can be answered",
            [Mycelium.answerMade(false, false), Mycelium.answerMade(false, true),
                Mycelium.answerMade(true, false), Mycelium.answerMade(true, true)],
            ["unheard", "unheard", "goes", "answers"]);
        const kept = {};
        for (const [key, address, line] of [["reef", "REEF01", "unheard"],
            ["lamp", "LAMP01", "goes"], ["tide", "TIDE01", "answers"]])
            Mycelium.noted(kept, "cells", key, { address: address, line: line });
        Mycelium.noted(kept, "cell/KELP01", "kelp", { address: "KELP01", line: "goes" });
        const now = { REEF01: "unheard", LAMP01: "answers", TIDE01: "goes", KELP01: null };
        const made = one => now[one.address];
        Expect.same("the rows whose answer would be made of something else now are named and "
            + "forgotten, one its place holds no more with them, and named no second time",
            [Mycelium.forgot(kept, made), Object.keys(kept), Object.keys(kept.cells),
                Mycelium.forgot(kept, made)],
            [[["cells", ["lamp", "tide"]], ["cell/KELP01", ["kelp"]]], ["cells"], ["reef"], []]);
        // A key is the daemon's word, so one every object has is a row like any other.
        Mycelium.noted(kept, "cells", "__proto__", { address: "LAMP01", line: "goes" });
        Expect.same("a row keyed by a name every object has is noted and named as any is",
            Mycelium.forgot(kept, made), [["cells", ["__proto__"]]]);
        // A kind a newer daemon serves is no place this shell knows, whatever it is called:
        // by a name every object has, as these, one read as a page, a list and a place of
        // the launcher's, and a watch was looked for where a function stood.
        const everyObjects = ["constructor", "toString", "constructor/x", "toString/x",
            "constructor/x/valueOf", "hasOwnProperty/x"];
        Expect.same("a place by a name every object has is none served, and none of ours",
            everyObjects.map(place => [Mycelium.served(place), Mycelium.ours(place),
                Mycelium.taken("cells", "cell:TIDE01", place)]),
            everyObjects.map(() => [false, null, ""]));
        Expect.same("nor is a thing of such a kind on any page",
            [Mycelium.pageOf("constructor:x"), Mycelium.partOf("toString:x"),
                Mycelium.thingOf("constructor/x")], ["", "", ""]);

        Expect.same("a page is of its thing", Mycelium.thingOf("cell/TIDE01"), "cell:TIDE01");
        Expect.same("a network's lens is the network's",
            Mycelium.thingOf("lens/network/tree.kelp%3Atides/rest"), "network:tree.kelp:tides");
        Expect.same("a standing's lens is the whole's", Mycelium.thingOf("lens/standing/moving"),
            "");
        Expect.same("a page's list is its thing's", Mycelium.thingOf("machine/heron/networks"),
            "machine:heron");
        Expect.same("a thing's page is written from its name",
            Mycelium.pageOf("network:tree.kelp:jitsusama/tides"),
            "network/tree.kelp%3Ajitsusama%2Ftides");
        Expect.same("what has no page has none", Mycelium.pageOf("heat:fan"), "");
        Expect.same("a cell's page sits under Cells", Mycelium.partOf("cell:TIDE01"), "cells");
        Expect.same("a machine's under Machines", Mycelium.partOf("machine:heron"), "machines");

        Expect.same("a cell's page opens under its row in Cells",
            Mycelium.taken("cells", "cell:TIDE01", "cell/TIDE01"), "under");
        Expect.same("and under it in a standing's lens",
            Mycelium.taken("lens/standing/moving", "cell:TIDE01", "cell/TIDE01"), "under");
        Expect.same("a cell in a network's list is a door",
            Mycelium.taken("lens/network/repo.kelp", "cell:TIDE01", "cell/TIDE01"), "door");
        Expect.same("a machine on a cell's page is a door",
            Mycelium.taken("cell/TIDE01", "machine:heron", "machine/heron"), "door");
        Expect.same("a cell it talks with is a door too",
            Mycelium.taken("cell/TIDE01", "cell:REEF02", "cell/REEF02"), "door");
        Expect.same("a network among those another bridges to is a door",
            Mycelium.taken("network/ties.reef02/networks", "network:repo.kelp",
                "network/repo.kelp"), "door");
        Expect.same("a machine's list of machines opens under its page",
            Mycelium.taken("machine/heron", "", "machine/heron/machines"), "under");
        Expect.same("the rest of the networks holding a cell open under its page",
            Mycelium.taken("cell/TIDE01", "", "cell/TIDE01/networks"), "under");
        Expect.same("the rest of the cells a cell started open under its page",
            Mycelium.taken("cell/TIDE01", "", "cell/TIDE01/started"), "under");
        Expect.same("a network's own cells open under its page",
            Mycelium.taken("network/ties.reef02", "", "lens/network/ties.reef02"), "under");
        Expect.same("a carry's step to the cell carried is a door, the carry being no row of it",
            [Mycelium.taken("carried", "carry:s-kelp01:2026-12-14T09:30:00.000Z", "cell/KELP01"),
                Mycelium.taken("health", "", "carried"), Mycelium.ours("carried")],
            ["door", "under", null]);
        Expect.same("a quest is the launcher's",
            Mycelium.taken("cell/TIDE01", "", "quest/QEST-20261203-TIDE01"), "ours");
        Expect.same("a place nothing serves is no step",
            Mycelium.taken("cells", "", "tides/neap"), "");

        Expect.same("the first step naming a place is the one taken", Mycelium.stepTo([
            { key: "verb:agent:switch" }, { key: "verb:details", step: "drawer" },
            { key: "verb:more", step: "rows", to: "cell/TIDE01" }])?.to, "cell/TIDE01");
        Expect.same("a step into the rows under it names none",
            Mycelium.stepTo([{ key: "verb:more", step: "rows" }]), null);

        const words = { "verb:agent:switch": "Go To", "verb:agent:talk": "Talk",
            "verb:agent:pause": "Pause", "verb:agent:answer": "Answer", "verb:details": "Peek",
            "verb:more": "Open" };
        const nameOf = act => (act.wordState === "paused" ? "Resume" : words[act.key] ?? act.key);
        const page = { key: "verb:more", step: "rows", to: "cell/TIDE01" };
        const peek = { key: "verb:details", step: "drawer" };
        Expect.same("a cell's drawer names its row's acts, Return's first, and no step",
            Mycelium.drawerActs([{ key: "verb:agent:switch" }, { key: "verb:agent:talk" }, peek,
                page, { key: "verb:agent:pause", wordState: "paused" },
                { key: "verb:agent:unknown" }], nameOf),
            [{ name: "Go To", key: "\u21b5" }, { name: "Talk", key: "" },
                { name: "Resume", key: "" }]);
        Expect.same("an asking cell's Return is its answer, a step that is no page",
            Mycelium.drawerActs([{ key: "verb:agent:answer", step: "rows" },
                { key: "verb:agent:switch" }, page], nameOf),
            [{ name: "Answer", key: "\u21b5" }, { name: "Go To", key: "" }]);
        Expect.same("one gone to where it asks leads with Go To, and names no answer",
            [Mycelium.drawerActs([{ key: "verb:agent:answer", step: "rows" },
                { key: "verb:agent:talk" }, { key: "verb:agent:switch" }, page,
                { key: "verb:agent:pause" }], nameOf, "verb:agent:switch"),
                Mycelium.drawerActs([{ key: "verb:agent:switch" }, { key: "verb:agent:talk" }],
                    nameOf, "verb:agent:switch"),
                Mycelium.drawerActs([{ key: "verb:agent:answer", step: "rows" },
                    { key: "verb:agent:talk" }], nameOf, "verb:agent:switch")],
            [[{ name: "Go To", key: "\u21b5" }, { name: "Talk", key: "" },
                { name: "Pause", key: "" }],
                [{ name: "Go To", key: "\u21b5" }, { name: "Talk", key: "" }],
                [{ name: "Answer", key: "\u21b5" }, { name: "Talk", key: "" }]]);
        Expect.same("one whose Return is its page or its drawer marks none",
            [Mycelium.drawerActs([page, { key: "verb:agent:switch" }], nameOf),
                Mycelium.drawerActs([peek, page, { key: "verb:agent:talk" }], nameOf),
                Mycelium.drawerActs([], nameOf)],
            [[{ name: "Go To", key: "" }], [{ name: "Talk", key: "" }], []]);

        Expect.same("the places held open, once each, in order", Mycelium.opened([
            { key: "collection:agents", opens: "agents" }, { watches: "cells" },
            { watches: "cell/TIDE01" }, { watches: "cells" }, {}]), ["cells", "cell/TIDE01"]);

        Expect.same("the catalogue lists Cells whole, a lens as a place, the rest all the way",
            ["cells", "lens/standing/moving", "lens/network/repo.kelp", "networks",
                "cell/TIDE01", "health"].map(place => Mycelium.catalogued(place)),
            ["whole", "list", "list", "", "", ""]);
        // The place watched ahead of a row's step, while the selection rests on it.
        Expect.same("a row rested on names the place its step leads to, by Return or by l"
            + " where Return is an act of its own, and none where it steps nowhere or no row"
            + " is selected",
            [{ watches: "machines" }, { watches: "cell/TIDE01", returnsFirst: false },
                { watches: "cell/TIDE01", returnsFirst: true }, { name: "Landed" }, null,
                undefined].map(row => Mycelium.rested(row)),
            ["machines", "cell/TIDE01", "cell/TIDE01", "", "", ""]);
        // A place whose rows are held from before needs no watch ahead, and the one
        // watched ahead already stays so once its rows have come.
        Expect.same("a rest begins a watch ahead of a place none of whose rows is held, none"
            + " of one kept from before, and keeps the one it began though its rows came",
            [["machines", "", false], ["machines", "", true], ["machines", "machines", true],
                ["health", "machines", true], ["health", "machines", false],
                ["", "machines", false]].map(one => Mycelium.aheadOf(one[0], one[1], one[2])),
            ["machines", "", "machines", "", "health", ""]);
        Expect.same("a step says where its rows stood as it was taken",
            [[true, true], [true, false], [false, false], [false, true]]
                .map(one => Mycelium.stepSaid("machines", one[0], one[1])),
            ["launcher: a step into machines of agents: its rows were held ahead",
                "launcher: a step into machines of agents: its rows were kept from before",
                "launcher: a step into machines of agents: its rows were asked at the step",
                "launcher: a step into machines of agents: its rows were asked ahead and had not"
                    + " come"]);
        Expect.same("a place is named to the journal by its kind, never by the name a"
            + " network, a machine or a cell was given",
            ["network/ties.reef02", "machine/heron", "cell/TIDE01", "lens/network/repo.kelp",
                "networks"].map(place => [Mycelium.stepSaid(place, true, true),
                Mycelium.aheadSaid(place)].map(line => line.split(" of agents")[0])),
            [["launcher: a step into network", "launcher: network"],
                ["launcher: a step into machine", "launcher: machine"],
                ["launcher: a step into cell", "launcher: cell"],
                ["launcher: a step into lens", "launcher: lens"],
                ["launcher: a step into networks", "launcher: networks"]]);
        const ours = { name: "agents" };
        const theirs = { name: "sessions" };
        Expect.same("a place is watched ahead only while a step holds Agents, by its own row"
            + " from home, the keyless row of Agents opened straight into, or a row leading"
            + " to a place of its, never at home nor in another collection, where a rest on"
            + " a row his typing found would begin a watch",
            [[{ key: "collection:agents" }], [{ key: "", from: ours }],
                [{ key: "cell", watches: "cell/TIDE01" }],
                [{ key: "collection:agents" }, { key: "machines", watches: "machines" }], [],
                [{ key: "collection:sessions", from: theirs }], [{ key: "", from: theirs }],
                [null], undefined].map(rows => Mycelium.within(rows, ours)),
            [true, true, true, true, false, false, false, false, false]);
        Expect.same("with no provider said, a keyless row holds Agents for nobody",
            Mycelium.within([{ key: "" }], null), false);
        Expect.same("the places watched are the steps', then the one rested on, once",
            [[""], ["networks"], ["machines"], ["mycelium"]]
                .map(([ahead]) => Mycelium.watchedWith(["mycelium", "networks"], ahead)),
            [["mycelium", "networks"], ["mycelium", "networks"],
                ["mycelium", "networks", "machines"], ["mycelium", "networks"]]);

        // Which place held lately is let go: never one watched now, the longest since
        // held first, and none while a place is watched ahead.
        const lately = ["networks", "machines", "cell/TIDE01", "health"];
        Expect.same("the longest since held goes first; never one watched now; none where"
            + " all are; and none while a place is watched ahead, among them or not",
            [Mycelium.letGo(lately, [], ""),
                Mycelium.letGo(lately, ["networks"], ""),
                Mycelium.letGo(lately, ["networks", "machines"], ""),
                Mycelium.letGo(lately, lately, ""),
                Mycelium.letGo(lately, ["cell/TIDE01"], "cell/TIDE01"),
                Mycelium.letGo(lately, ["cell/REEF02"], "cell/REEF02")],
            ["networks", "machines", "cell/TIDE01", "", "", ""]);
        // Which place watched ahead is let go with all it holds as the watch moves off it.
        const heldNow = ["mycelium", "networks"];
        Expect.same("a place the watch ahead leaves is let go with what it holds: for another"
            + " place or for none; not while it stays the one watched, where a step holds it"
            + " now or held it before, nor where none was watched",
            [Mycelium.passedBy("cell/TIDE01", "cell/REEF02", heldNow, false),
                Mycelium.passedBy("cell/TIDE01", "", heldNow, false),
                Mycelium.passedBy("cell/TIDE01", "cell/TIDE01", heldNow, false),
                Mycelium.passedBy("networks", "", heldNow, false),
                Mycelium.passedBy("machines", "", heldNow, true),
                Mycelium.passedBy("", "machines", heldNow, false)],
            [true, true, false, false, false, false]);
        // What the launcher shows, as the daemon is told it (the seam's `shown`).
        const out = "drawer:cell:TIDE01";
        Expect.same("what is shown is said whole: the place the last step holds, Agents' top"
            + " where a step holds Agents and names none, no place where none does, and the"
            + " drawer out only where one is",
            [Mycelium.shownOf(true, ["cells", "cell/TIDE01"], ""),
                Mycelium.shownOf(true, ["cells"], out), Mycelium.shownOf(true, [], ""),
                Mycelium.shownOf(false, [], out), Mycelium.shownOf(false, [], "")],
            [{ ask: "shown", place: "cell/TIDE01" }, { ask: "shown", place: "cells", drawer: out },
                { ask: "shown", place: "mycelium" }, { ask: "shown", drawer: out },
                { ask: "shown" }]);

        Expect.same("a bare link is the top", Mycelium.linked(""), { place: "mycelium" });
        Expect.same("Health by its name", Mycelium.linked("health"), { place: "health" });
        Expect.same("Footprint by its", Mycelium.linked("footprint"), { place: "footprint" });
        Expect.same("a cell's page, its address in capitals", Mycelium.linked("cell/tide01/page"),
            { place: "cell/TIDE01" });
        Expect.same("a quest", Mycelium.linked("quest/QEST-20261203-TIDE01"),
            { place: "quest/QEST-20261203-TIDE01" });
        Expect.same("a budget", Mycelium.linked("budget/proxy"), { place: "budget/proxy" });
        Expect.same("a cell alone is Talk's, not a place", Mycelium.linked("cell/TIDE01"), null);
        Expect.same("a part with no page is none", Mycelium.linked("spend"), null);
        Expect.same("the node's own cost, under Footprint", Mycelium.linked("footprint/node"),
            { place: "footprint/node" });
        Expect.same("nothing else under a part is a link's, nor a step past the node's cost",
            ["footprint/disk", "footprint/node/machines", "health/node"]
                .map(said => Mycelium.linked(said)),
            [null, null, null]);
        // The door a link takes to the node's cost is the row the seam serves on
        // Footprint, by its key, and steps where that row does.
        const door = Mycelium.nodeCost();
        const part = fixture().find(record => record.key === door.key)?.row ?? null;
        Expect.same("the node's cost is keyed, placed and stepped to as the seam serves its row",
            [part?.place ?? "", Mycelium.stepTo(part?.acts)?.to ?? ""], [door.page, door.to]);
        // Every place the harness lets a look name is one a link opens, a name
        // standing in for each step that names which. The check
        // the-launcher-opens-each-place-a-look-may-name holds the list to the harness's.
        const standIn = { ADDRESS: "TIDE01", ID: "QEST-20261203-TIDE01", NAME: "proxy" };
        const places = lookPlaces();
        Expect.expect("the places a look may name are read", places.length > 0, "none is listed");
        for (const place of places) {
            const said = place.split("/").map(step => standIn[step] ?? step).join("/");
            Expect.expect(`a link to ${place === "" ? "the top" : place} opens a place`,
                Mycelium.linked(said) !== null, `${said} names none`);
        }

        // A network asked for by name (the seam's A Network by Its Name).
        const reef = "ties.reef02";
        Expect.same("a network the node says is its place",
            Mycelium.named({ network: reef, place: "network/ties.reef02" }, reef),
            "network/ties.reef02");
        Expect.same("a name no network has is none", Mycelium.named({ network: null }, reef), "");
        Expect.same("one asked before the node said any, or too slow, can't be told, as no answer",
            [{ network: reef, error: { code: "unread" } },
                { network: reef, error: { code: "unanswered" } }, null,
                { network: "another", place: "network/another" }]
                .map(answer => Mycelium.named(answer, reef)),
            [null, null, null, null]);

        // Every step the seam's rows serve is one the shell takes, from the
        // place its row stands in.
        let steps = 0;
        for (const record of fixture()) {
            const row = record.kind === "row" ? record.row : null;
            const step = row === null ? null : Mycelium.stepTo(row.acts);
            if (step === null)
                continue;
            steps += 1;
            Expect.expect(`${row.key} steps to ${step.to}`,
                Mycelium.taken(row.place, row.thing, step.to) !== "", "nothing serves it");
        }
        Expect.expect("the fixture serves steps", steps > 50, `${steps} steps`);
    }
}

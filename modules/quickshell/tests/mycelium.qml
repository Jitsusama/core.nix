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

QtObject {
    Component.onCompleted: Expect.run(cases)

    // The fixture's records, read as the check copied them.
    function fixture() {
        const request = new XMLHttpRequest();
        request.open("GET", Qt.resolvedUrl("places.json"), false);
        request.send();
        return JSON.parse(request.responseText);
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
            "footprint/machines", "footprint/disk"])
            Expect.expect(`the daemon serves ${place}`, Mycelium.served(place), "not served");
        for (const place of ["", "cell", "cell/", "cell/TIDE01/page", "networks/rest", "spend",
            "machines/heron", "health/cells", "health/links", "quest/QEST-20261203-TIDE01",
            "cells/TIDE01",
            "lens", "lens//moving", "cell/TIDE01/machines", "machine/heron/cells",
            "network//machines"])
            Expect.expect(`the daemon serves no ${JSON.stringify(place)}`,
                !Mycelium.served(place), "served");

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
        // Rows made lines for want of the launcher's own, by place and key: those it now
        // holds a row for are named by place, and a place with none is left out.
        const wanting = {
            health: { budgets: { ours: "plan" }, spec: { ours: "spec" } },
            "cell/TIDE01": { quest: { ours: "quest" } },
            mycelium: {}
        };
        Expect.same("the rows whose own has come since, by place, and no place with none",
            [Mycelium.came(wanting, one => one.ours === "spec" ? null : one.ours),
                Mycelium.came(wanting, () => null), Mycelium.came({}, () => true)],
            [[["health", ["budgets"]], ["cell/TIDE01", ["quest"]]], [], []]);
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

        // Which place held lately is let go: never one watched now, one only watched ahead
        // before one stepped into, the longest since held first.
        const lately = ["networks", "machines", "cell/TIDE01", "health"];
        const stepped = { networks: true, machines: true, health: true };
        Expect.same("one only watched ahead goes before any stepped into; with none, the"
            + " longest since held; never one watched now; and none where all are",
            [Mycelium.letGo(lately, [], stepped),
                Mycelium.letGo(lately, ["cell/TIDE01"], stepped),
                Mycelium.letGo(lately, ["networks", "cell/TIDE01"], stepped),
                Mycelium.letGo(lately, ["cell/TIDE01"], {}),
                Mycelium.letGo(lately, lately, stepped)],
            ["cell/TIDE01", "networks", "machines", "networks", ""]);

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

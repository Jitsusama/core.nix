// Where Start New Work's words can be said, its In rows, run in Qt's own
// JavaScript engine, the one the shell runs it in. The
// `start-new-work-finds-places` check copies
// modules/quickshell/launcher/Wheres.js and Cloud.js, what they import,
// Agents' own source as agents-view.txt, and tests/lib's Expect.js and
// Beside.js beside this file and runs it offscreen.
import QtQuick
import "Beside.js" as Beside
import "Expect.js" as Expect
import "launcher/Cloud.js" as Cloud
import "launcher/Wheres.js" as Wheres

QtObject {
    // A case that doesn't hold throws, and ends the test as a failure.
    Component.onCompleted: Expect.run(cases)

    function cases() {
        const quests = [{ folder: "/home/j/src/core", name: "~/src/core" }];
        const pond = { folder: "/home/j/big/src/areas/system/pond",
            name: "//strait/pond", kind: "zone", out: false };
        const unchecked = { folder: "/home/j/big/src/areas/system/reef",
            name: "//strait/reef", kind: "zone", out: true };
        const harness = { folder: "/home/j/src/harness", name: "~/src/harness",
            kind: "checkout", out: false };

        // Joel, 24 November: he wanted to start in a big repository's zone, and the
        // list offered only his quests' folders.
        Expect.same("the quests' folders, then the node's places, in its order",
            Wheres.wheres(quests, [pond, harness]), [
                { folder: "/home/j/src/core", name: "~/src/core", start: "/home/j/src/core" },
                { folder: pond.folder, name: "//strait/pond", start: "//strait/pond" },
                { folder: harness.folder, name: "~/src/harness", start: harness.folder }
            ]);
        Expect.same("a zone not checked out is listed, started by its name",
            Wheres.wheres([], [unchecked]),
            [{ folder: unchecked.folder, name: "//strait/reef", start: "//strait/reef" }]);
        Expect.same("a place at a quest's folder is listed once, as the quest's",
            Wheres.wheres(quests, [{ folder: "/home/j/src/core", name: "core checkout" }]),
            [{ folder: "/home/j/src/core", name: "~/src/core", start: "/home/j/src/core" }]);
        Expect.same("two places at one folder are listed once, the first",
            Wheres.wheres([], [harness, Object.assign({}, harness, { name: "harness" })])
                .map(one => one.name), ["~/src/harness"]);
        Expect.same("a quest's folder that is a zone is started by the zone's name",
            Wheres.wheres([{ folder: unchecked.folder, name: "~/big/reef" }], [unchecked]),
            [{ folder: unchecked.folder, name: "~/big/reef", start: "//strait/reef" }]);
        // Its act is keyed by its folder (Agents.qml's newWorkAct), so Joel stays on it
        // when a list landing changes how it starts.
        Expect.same("each row's folder is its own, however the places say to start",
            [[], [unchecked], [unchecked, Object.assign({}, unchecked, { name: "//strait/lake" })],
                [pond, Object.assign({}, pond, { folder: "/home/j/big2/src/areas/system/pond" })]]
                .map(places => Wheres.wheres(quests.concat([{ folder: unchecked.folder,
                    name: "~/big/reef" }]), places).map(one => one.folder))
                .map(folders => folders.length === new Set(folders).size
                    && folders.includes(unchecked.folder)), [true, true, true, true]);
        // An In row's field entered before the places landed starts at Return as its
        // row now says (Agents.qml's newWorkAct).
        // Rows picked by their own folder, the one holding the rest listed first so a
        // match by prefix shows, and made as other than they start, so keeping the
        // made start or falling back to the folder shows.
        const system = { folder: "/home/j/big/src/areas/system", name: "~/big/system" };
        const reefQuest = [system, { folder: unchecked.folder, name: "~/big/reef" },
            { folder: pond.folder, name: "~/big/pond" }];
        const madeAs = Wheres.wheres(reefQuest, []).find(one => one.folder === unchecked.folder)
            .start;
        Expect.same("before the places land, a quest's folder starts by its folder", madeAs,
            unchecked.folder);
        const landed = Wheres.wheres(reefQuest, [unchecked, pond]);
        Expect.same("a field entered before places land starts as its row says after",
            Wheres.startAt(landed, unchecked.folder, madeAs), "//strait/reef");
        Expect.same("and the other row as its own says",
            Wheres.startAt(landed, pond.folder, "made"), "//strait/pond");
        Expect.same("and the folder holding them as its own",
            Wheres.startAt(landed, system.folder, "made"), system.folder);
        Expect.same("and as its own where a row under it is listed first",
            Wheres.startAt(Wheres.wheres(reefQuest.slice(1).concat([system]), [unchecked]),
                system.folder, "made"), system.folder);
        // Listed around it but not at it, none starting as it was made: the folder
        // holding it, one under it, one sharing its last parts, one ending in its whole
        // folder, one its folder ends in, one named as it was made, and a zone last.
        const around = Wheres.wheres([system,
            { folder: unchecked.folder + "/deep", name: "~/big/reef/deep" },
            { folder: "/home/j/big2/src/areas/system/reef", name: "~/big2/reef" },
            { folder: `/mnt${unchecked.folder}`, name: "/mnt/reef" },
            { folder: "/areas/system/reef", name: "/areas/reef" },
            { folder: "/home/j/big/src/areas/system/lake", name: "//made/start" }], [pond]);
        Expect.same("none near it starts as it was made",
            around.filter(one => one.start === "//made/start"), []);
        Expect.same("and as made where its folder is no longer listed, whatever is near it",
            Wheres.startAt(around, unchecked.folder, "//made/start"), "//made/start");
        Expect.same("and its own folder's start where another row starts as it was made",
            Wheres.startAt(landed, pond.folder, "//strait/reef"), "//strait/pond");
        Expect.same("what the node calls it decides, not how its name opens",
            Wheres.wheres([], [Object.assign({}, pond, { kind: "checkout" }),
                Object.assign({}, harness, { kind: "zone" })])
                .map(one => one.start), [pond.folder, harness.folder]);
        Expect.same("a zone whose name the node would take as a folder is started by its folder",
            Wheres.wheres([], [Object.assign({}, harness, { name: "harness", kind: "zone" })])
                .map(one => one.start), [harness.folder]);
        const otherPond = Object.assign({}, pond, { folder: "/home/j/big2/src/areas/system/pond" });
        const big = { folder: "/home/j/big", name: "~/big", kind: "checkout", out: false };
        const big2 = { folder: "/home/j/big2", name: "~/big2", kind: "checkout", out: false };
        Expect.same("a zone two checkouts share is started by each one's folder, named by it",
            Wheres.wheres([], [big, pond, big2, otherPond])
                .filter(one => one.folder.endsWith("/pond"))
                .map(one => [one.name, one.start]), [
                ["~/big/src/areas/system/pond", pond.folder],
                ["~/big2/src/areas/system/pond", otherPond.folder]
            ]);
        // A row made to start by a zone's name starts by its folder once a second
        // checkout of that zone lands, so the node can't pick the other.
        const madeByName = Wheres.wheres([], [big, pond]).find(one => one.folder === pond.folder)
            .start;
        Expect.same("one checkout's zone starts by its name", madeByName, "//strait/pond");
        Expect.same("and by its folder at Return once another checkout holds it too",
            Wheres.startAt(Wheres.wheres([], [big, pond, big2, otherPond]), pond.folder,
                madeByName), pond.folder);
        Expect.same("and the other checkout's by its own folder",
            Wheres.startAt(Wheres.wheres([], [big, pond, big2, otherPond]), otherPond.folder,
                madeByName), otherPond.folder);
        Expect.same("one no checkout holds is named by its folder",
            Wheres.wheres([], [pond, otherPond]).map(one => one.name),
            [pond.folder, otherPond.folder]);
        Expect.same("a folder the node calls two zones is the first's, named and started alike",
            Wheres.wheres([], [pond, Object.assign({}, pond, { name: "//strait/lake" })]),
            [{ folder: pond.folder, name: "//strait/pond", start: "//strait/pond" }]);
        Expect.same("a checked-out zone's name padded by blanks is started by its folder",
            Wheres.wheres([], [Object.assign({}, pond, { name: " //strait/pond" })])
                .map(one => one.start), [pond.folder]);
        Expect.same("one not checked out that can't be started by its name isn't listed",
            Wheres.wheres([], [Object.assign({}, unchecked, { name: "//strait/reef now" }),
                Object.assign({}, unchecked, { name: "reef" })]), []);
        Expect.same("but a quest's folder there still is, as the quest's",
            Wheres.wheres([{ folder: unchecked.folder, name: "~/big/reef" }],
                [Object.assign({}, unchecked, { name: "reef" })]).map(one => one.start),
            [unchecked.folder]);
        const otherReef = Object.assign({}, unchecked,
            { folder: "/home/j/big2/src/areas/system/reef" });
        Expect.same("one not checked out that two share is one row, started by name",
            Wheres.wheres([], [unchecked, otherReef]).map(one => one.start),
            ["//strait/reef"]);
        Expect.same("a zone the node names twice at one folder is still started by its name",
            Wheres.wheres([], [pond, Object.assign({}, pond)]).map(one => one.start),
            ["//strait/pond"]);

        // The node's words are drawn, so only plain ones are.
        for (const [why, place] of [
            ["a folder that isn't a whole path", { folder: "src/core", name: "core" }],
            ["a nameless one", { folder: "/home/j/src/core", name: "" }],
            ["one named only blanks", { folder: "/home/j/src/core", name: "   " }],
            ["an escape in its name", { folder: "/home/j/a", name: "a\u001b[2Jb" }],
            ["a turn in its name", { folder: "/home/j/a", name: "a\u202eb" }],
            ["a line end in its folder", { folder: "/home/j/a\nb", name: "a" }],
            ["a name that isn't words", { folder: "/home/j/a", name: 7 }],
            ["a name of more than 200 characters", { folder: "/home/j/a", name: "a".repeat(201) }],
            ["none at all", null]
        ]) {
            Expect.same(`${why} is left out`, Wheres.listable([place]), []);
        }
        for (const [why, places] of [["no list", null], ["not a list", { folder: "/a" }],
            ["nothing said", undefined]]) {
            Expect.same(`${why} from the node lists the quests' folders alone`,
                Wheres.wheres(quests, Wheres.listable(places)).map(one => one.name),
                ["~/src/core"]);
        }
        Expect.same("a name of 200 characters is listed",
            Wheres.listable([{ folder: "/home/j/a", name: "a".repeat(200) }]).length, 1);

        // What each answer to the places ask changes, as Agents.qml's askPlaces keeps it.
        const listing = { places: [harness] };
        Expect.same("a list is listed and clears why the last went unlisted",
            Wheres.heard("no home", listing),
            { places: [harness], cut: false, unlisted: "", journal: null });
        // Counted as the node gave them: a list at its most with a row the shell can't
        // list is still one that may be cut short of a place, which the talk line
        // leaves to the node to judge (a council, 2026-12-10).
        const most = Array.from({ length: 2000 }, (_, at) => at === 7
            ? { folder: "not/whole", name: "left out" }
            : { folder: `/home/j/wharf/zone-${at}`, name: `//zone/${at}` });
        Expect.same("a list as long as any is read is cut, whatever of it can't be listed",
            [Wheres.heard("", { places: most }).cut,
                Wheres.heard("", { places: most }).places.length,
                Wheres.heard("", { places: most.slice(1) }).cut,
                Wheres.heard("", { places: most.concat(most) }).cut],
            [true, 1999, false, true]);
        Expect.same("a new why keeps the last list and is journalled, quoted as the daemon's",
            Wheres.heard("", { error: { code: "unlisted", message: "no home" } }),
            { places: null, cut: false, unlisted: "no home", journal: "\"no home\"" });
        Expect.same("a why holding a quote and a line's end is journalled whole, on one line",
            Wheres.heard("", { error: { message: "no \"home\"\nhere" } }).journal,
            "\"no \\\"home\\\"\\nhere\"");
        Expect.same("the same why again isn't journalled again",
            Wheres.heard("no home", { error: { message: "no home" } }).journal, null);
        Expect.same("a refusal giving no why still journals one",
            Wheres.heard("", { error: { message: "" } }).journal,
            "the agents daemon gave no reason");
        Expect.same("no answer at all keeps the last list, and says the daemon isn't answering",
            Wheres.heard("", null),
            { places: null, cut: false, unlisted: "the agents daemon isn't answering",
                journal: "the agents daemon isn't answering" });
        Expect.same("a list the same as the last changes nothing drawn",
            Wheres.differs([harness], Wheres.listable([Object.assign({}, harness)])), false);
        Expect.same("a list with a place more is drawn again",
            Wheres.differs([harness], [harness, pond]), true);
        Expect.same("the first list, after none, is drawn", Wheres.differs([], [harness]), true);
        Expect.same("a zone checked out since, the list as long, is drawn again",
            Wheres.differs([pond, unchecked], [pond, Object.assign({}, unchecked, { out: false })]),
            true);
        Expect.same("and so is a place renamed",
            Wheres.differs([pond], [Object.assign({}, pond, { name: "//strait/lake" })]), true);
        Expect.same("no quests' folders list the node's alone",
            Wheres.wheres(null, [harness]).map(one => one.name), ["~/src/harness"]);

        // A node naming thousands can't slow each letter typed.
        const many = Array.from({ length: 2005 },
            (_, at) => ({ folder: `/home/j/src/r${at}`, name: `~/src/r${at}` }));
        const listed = Wheres.wheres(quests, Wheres.listable(many));
        Expect.same("at most 2000 of the node's are listed, beside the quests'",
            [listed.length, listed[listed.length - 1].name], [2001, "~/src/r1999"]);
        Expect.same("and only the first 2000 are read",
            Wheres.listable([null].concat(many)).length, 1999);

        // Joel, 25 November: For You "takes forever to load". Its opening asked for the
        // places, and reading a node's 2000 a character at a time held the shell's thread 5 to
        // 7 s, by his journal; his node's run to 102 characters a place, as these do.
        const node = Array.from({ length: 2000 }, (_, at) => ({
            folder: `/home/j/big/src/areas/clients/team-${at}/service-${at}/components/main`,
            name: `//clients/team-${at}/service-${at}/main`, kind: "zone", out: false
        }));
        // The fastest of 5, so a builder busy with VM tests or a collection
        // in Qt's engine doesn't fail it; rounds stop only past 5 s, which
        // the old reading took on its first.
        const spans = [];
        for (let round = 0; round < 5 && !spans.some(span => span > 5000); round += 1) {
            const begun = Date.now();
            Wheres.differs(Wheres.heard("", { places: node }).places, node);
            spans.push(Date.now() - begun);
        }
        Expect.same("a node's 2000 places are read and weighed in under 50 ms, the fastest of 5",
            Math.min(...spans) < 50 ? "under 50 ms" : `${spans.join(", ")} ms`, "under 50 ms");
        Expect.same("and a place whose name holds a turn among them is still left out",
            Wheres.listable(node.slice(0, 9).concat([{ folder: "/home/j/a", name: "a\u202eb" }]))
                .length, 9);

        // Joel, 6 December: two drawers inside Start New Work took over 0.8 s to their
        // frame. Each session's move made all 2,144 acts anew and weighed each again, so
        // an act is kept while its place says the same, and one of a run is weighed.
        const words = { said: "words" };
        const made = [];
        const make = one => {
            made.push(one.folder);
            return { key: one.folder, name: one.name, keysAlike: Wheres.alike("in"),
                given: () => one.machine ?? "here" };
        };
        const kept = { rows: new Map(), parts: [] };
        const places = [quests[0], { folder: pond.folder, name: pond.name, start: pond.name },
            { folder: harness.folder, name: harness.name, start: harness.folder }];
        const again = () => places.map(one => Object.assign({ start: one.folder }, one));
        const first = Wheres.acts(kept, again(), [words, 1], make);
        Expect.same("each place's act is made, in the places' order",
            [made.join(" "), first.map(row => row.key).join(" ")],
            [places.map(one => one.folder).join(" "), places.map(one => one.folder).join(" ")]);
        const second = Wheres.acts(kept, again(), [words, 1], make);
        Expect.same("a list saying the same again makes none anew, each row the one it was",
            [made.length, second.every((row, at) => row === first[at])], [3, true]);
        Wheres.acts(kept, again().slice(0, 1), [words, 1], make);
        const back = Wheres.acts(kept, again(), [words, 1], make);
        Expect.same("a place gone is let go, so one listed again is made anew",
            [made.length, back[0] === first[0], back[1] === first[1]], [5, true, false]);
        const renamed = again();
        renamed[1].name = "//strait/lake";
        renamed[2].start = "//src/harness";
        const third = Wheres.acts(kept, renamed.slice().reverse(), [words, 1], make);
        Expect.same("a place renamed or started otherwise is made anew, the rest kept, in order",
            [made.slice(5).join(" "), third[2] === back[0], third[1] === back[1],
                third[0] === back[2], third[1].name],
            [`${harness.folder} ${pond.folder}`, true, false, false, "//strait/lake"]);
        // Whatever else a place comes to say, its act is made from it or reads it when
        // run, so one kept on its name and start alone would start where it used to.
        const elsewhere = renamed.slice().reverse();
        elsewhere[2] = Object.assign({ machine: "skiff" }, elsewhere[2]);
        const fourth = Wheres.acts(kept, elsewhere, [words, 1], make);
        Expect.same("a place saying anything else under the same name and start is made anew",
            [made.length, fourth[2] === third[2], third[2].given(), fourth[2].given(),
                fourth[0] === third[0], fourth[1] === third[1]],
            [8, false, "here", "skiff", true, true]);
        // The list is given as it's kept before each part moves, so only the part can
        // make an act anew; the other words say what the first did, so only which
        // they are tells them apart, as a vocabulary read again is told (Words.all).
        const settled = Wheres.acts(kept, again(), [words, 1], make);
        const reworded = Wheres.acts(kept, again(), [{ said: "words" }, 1], make);
        const reweighed = Wheres.acts(kept, again(), [kept.parts[0], 2], make);
        const steady = Wheres.acts(kept, again(), [kept.parts[0], 2], make);
        Expect.same("other words make each anew, and so does another weight, and neither none",
            [reworded.some((row, at) => row === settled[at]),
                reweighed.some((row, at) => row === reworded[at]),
                steady.every((row, at) => row === reweighed[at]), made.length],
            [false, false, true, 17]);
        // The places as the shell itself lists them, since a field that never says the
        // same twice would make every act anew at each line with nothing failing.
        const shown = () => Wheres.wheres(quests, [pond, harness]);
        const own = { rows: new Map(), parts: [] };
        const far = { rows: new Map(), parts: [] };
        const once = [Wheres.acts(own, shown(), [words, 1], make),
            Wheres.acts(far, Cloud.wheres(shown(), [pond, harness]), [words, 1], make)];
        const twice = [Wheres.acts(own, shown(), [words, 1], make),
            Wheres.acts(far, Cloud.wheres(shown(), [pond, harness]), [words, 1], make)];
        Expect.same("the places as wheres lists them, here and for the cloud, are kept again",
            [once.map(rows => rows.length), made.length,
                twice.map((rows, at) => rows.every((row, nth) => row === once[at][nth]))],
            [[3, 2], 22, [true, true]]);
        Expect.same("From a Link and With No Repository each stand alone; In's acts and the "
            + "cloud's each say a word",
            ["link", "words", "in", "cloud"].map(id => Wheres.alike(id)),
            ["", "", "start-new-work:in", "start-new-work:cloud"]);
        // The view's own source, which the check copies beside this file: no check
        // makes Agents' view with a node's places behind it short of a VM, so its
        // rows are read to be made through both, each kind in a keeper of its own,
        // by the words and the weight an act is made with. Read with each line's
        // indent taken off, so a line wrapped otherwise fails it and nothing else,
        // and with no comment's line, so one of these commented out isn't read as said.
        const view = Beside.text(Qt.resolvedUrl("agents-view.txt"));
        const flat = view.split("\n").map(line => line.trim())
            .filter(line => !line.startsWith("//")).join(" ");
        Expect.same("Agents' act says the word its kind's keys are alike by",
            flat.split("function newWorkAct(")[1].split("function newWorkFor(")[0]
                .includes(" keysAlike: Wheres.alike(id), "), true);
        const by = "[Words.all, provider.weight], one => newWorkAct(";
        Expect.same("Agents keeps In's acts and the cloud's apart, by its words and weight",
            [`.concat(Wheres.acts(provider.startKept, startWheres(), ${by}"in", one.folder,`,
                "() => Wheres.acts(provider.cloudKept, Cloud.wheres(startWheres(), startPlaces), "
                    + `${by}"cloud", one.folder,`]
                .map(call => flat.split(call).length - 1), [1, 1]);
    }
}

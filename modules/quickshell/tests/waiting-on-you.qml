// What only Joel can do, run in Qt's own JavaScript engine, the one the
// shell runs it in. The `needs-you-is-true` check copies Waiting.js, the
// Rides.js that says how long a want rides its machine's redial, the
// PiSource.js it compares by, launcher/NeedsYou.js and the Ago.js it says a
// span by beside this file, with the QuestId.js Waiting.js checks a quest's
// id by, and runs `qml -platform offscreen waiting-on-you.qml`.
// The files are those the agents kept on 2026-10-26, cut to what's read,
// when Waiting on You counted eleven things and three were Joel's to do,
// and one written as mesh_wait writes them since 2026-10-30 (v 2), each
// given as the mycelium node serves it.
import QtQuick
import "Rides.js" as Rides
import "Waiting.js" as Waiting
import "NeedsYou.js" as NeedsYou
import "QuestId.js" as QuestId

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

    // When Joel said his word on an item.
    readonly property real at: Date.parse("2026-10-26T20:30:00Z")

    readonly property var files: ({
        "/state/mission/waiting/19AMVE.json": {
            updated: "2026-10-26T20:26:12.665Z",
            quest: "QEST-20260924-19AMVE",
            items: [{ id: "publish-pp-1802", title: "Publish profiles-processor#1802",
                when: "now", minutes: 2, ready: true, window: "π - Cistern - karst" }]
        },
        "/state/mission/waiting/2HN63P.json": {
            updated: "2026-10-26T14:20:00Z",
            quest: "QEST-20261011-2HN63P",
            items: [{ id: "guest-mics", title: "The guest's microphones", ready: false,
                when: "a later sitting with the guest" }]
        },
        "/state/mission/waiting/M4RL61.json": {
            updated: "2026-10-26T14:20:37.793Z",
            quest: "QEST-20261025-M4RL61",
            items: [
                { id: "suspend-sitting", title: "Suspend sitting on battery", ready: false,
                    raisedAt: "2026-10-26T14:20:00.000Z" },
                { id: "reboot-sitting", title: "One laptop restart with the lid open",
                    ready: false, raisedAt: "2026-10-26T14:20:30.000Z" }
            ]
        },
        "/state/mission/waiting/QGB4ON.json": {
            updated: "2026-10-26T18:25:40.137Z",
            quest: "QEST-20261025-QGB4ON",
            items: [{ id: "tuple-pointer", title: "A Tuple call to the Mac", ready: false,
                when: "about 11:00" }]
        },
        "/state/mission/waiting/WJATIN.json": {
            v: 2,
            updated: "2026-10-30T19:40:00Z",
            quest: "QEST-20261030-WJATIN",
            items: [
                { id: "dispatch", quest: "QEST-20261030-WJATIN",
                    title: "Send the Dispatch Update", why: "It goes out in his name.",
                    minutes: 3, doneWhen: { by: "person" }, ready: true,
                    owner: { session: "s1", address: "WJATIN" },
                    raisedAt: "2026-10-30T19:30:00Z", steps: ["Read it", "Send it"] },
                { id: "keys", quest: "QEST-20261030-WJATIN", title: "Prove Each YubiKey",
                    why: "They're his to touch.", minutes: 10,
                    doneWhen: { check: "keys-proved" }, readyWhen: { signal: "device:dock" },
                    ready: false, owner: { session: "s1", address: "WJATIN" },
                    raisedAt: "2026-10-30T19:31:00Z" },
                { id: "call", quest: "QEST-20261030-WJATIN", title: "Join the Call",
                    why: "Only he can talk.", minutes: 30, at: "2026-10-30T20:00:00Z",
                    doneWhen: { signal: "switch" }, ready: true,
                    owner: { session: "s1", address: "WJATIN" },
                    raisedAt: "2026-10-30T19:32:00Z" }
            ]
        }
    })

    readonly property var active: ({
        "QEST-20260924-19AMVE": { status: "active", title: "Cistern" },
        "QEST-20261011-2HN63P": { status: "active", title: "Guests" },
        "QEST-20261025-M4RL61": { status: "active", title: "Hardware" },
        "QEST-20261025-QGB4ON": { status: "active", title: "Calls" },
        "QEST-20261030-WJATIN": { status: "active", title: "Deploys" }
    })
    // Joel has said nothing yet, and the to do daemon has found nothing.
    readonly property var unsaid: ({})
    readonly property var unfound: ({ v: 1, items: {} })

    // Files as the node serves them (mycelium's PROTOCOL.md, The Daemon
    // Interface): each item a record keyed `waiting:<quest>:<id>` by its
    // file's `quest`, saying its kind and when its file was heard, the
    // node's keys in order.
    function heldOf(files) {
        const held = {};
        for (const path in files) {
            for (const item of files[path].items) {
                const key = `waiting:${files[path].quest}:${item.id}`;
                held[key] = Object.assign({ key: key, kind: "waiting", heard: at }, item);
            }
        }
        return held;
    }
    function served(files) {
        return Waiting.served(heldOf(files));
    }

    function run() {
        const failures = [];
        const expect = (name, got, want) => {
            if (JSON.stringify(got) !== JSON.stringify(want))
                failures.push(`${name}: ${JSON.stringify(got)}, not ${JSON.stringify(want)}`);
        };
        const ids = list => list.map(item => item.id);
        const with_ = (base, more) => Object.assign({}, base, more);

        // Now holds only what Joel can do now, anything for a time first,
        // then the quickest; the rest wait under Later, the quickest first
        // and those that say nothing of how long last, as their files list
        // them.
        const today = Waiting.sorted(served(files), active, unsaid, unfound);
        expect("now is what Joel can do now, timed first, then quickest", ids(today.now),
            ["call", "publish-pp-1802", "dispatch"]);
        expect("later is what he can't yet, quickest first", ids(today.later),
            ["keys", "guest-mics", "suspend-sitting", "reboot-sitting", "tuple-pointer"]);
        expect("a when of now is ready where no ready is given",
            Waiting.sorted(served({ "/w/OLD.json": { quest: "QEST-X-OLDQA",
                items: [{ id: "x", title: "x", when: "now" }] } }), {}, unsaid, unfound)
                .now.length, 1);
        const publish = today.now[1];
        expect("an item is from who keeps it", publish.from, "19AMVE");
        expect("and its quest is its file's", publish.quest, "QEST-20260924-19AMVE");
        expect("its identity is its quest and id", Waiting.identity(publish),
            "QEST-20260924-19AMVE:publish-pp-1802");
        expect("one not of a quest is from its own name",
            Waiting.served({ "waiting:slack:sign-in": { id: "sign-in", title: "Sign In" } })[0]
                .from, "SLACK");
        expect("one an item names is its quest", Waiting.served({ "waiting:QEST-A-AAAAAA:x":
            { id: "x", title: "X", quest: "QEST-B-BBBBBB" } })[0].quest, "QEST-B-BBBBBB");
        expect("a record of another kind, or with no title, says nothing",
            Waiting.served({ "quest:QEST-A-AAAAAA": { title: "A" },
                "waiting:QEST-A-AAAAAA:y": { id: "y" } }), []);
        expect("a quest's are as its owner raised them, whatever their ids",
            ids(today.later).slice(2, 4), ["suspend-sitting", "reboot-sitting"]);

        // The to do daemon's word: a check that passed or a signal that came
        // takes an item away, and one found ready is for now.
        const found = { v: 1, items: {
            "QEST-20261030-WJATIN:keys": { state: "ready", at: at, how: { signal: "device:dock" } },
            "QEST-20261030-WJATIN:call": { state: "done", at: at, how: { signal: "switch" } }
        } };
        expect("as the node serves them", Waiting.verdictsOf(
            Object.keys(found.items).reduce((held, identity) => Object.assign(held, {
                [`verdict:${identity}`]: found.items[identity] }), { "quest:QEST-A": {} })),
            { items: found.items });
        const verdicted = Waiting.sorted(served(files), active, unsaid, found);
        expect("one found done is gone, one found ready is for now", ids(verdicted.now),
            ["publish-pp-1802", "dispatch", "keys"]);
        expect("and says what found it", verdicted.now[2].verdict.how, { signal: "device:dock" });

        // When the node heard a record is said by nothing here, so it's
        // left out, and a kind told again saying nothing else new is kept.
        const heardAt = heard => ({ "waiting:QEST-A-AAAAAA:x": { id: "x", title: "X",
            heard: heard } });
        expect("an item holds no heard", "heard" in Waiting.served(heardAt(1))[0], false);
        expect("nor does a verdict", "heard" in Waiting.verdictsOf({ "verdict:Q:x":
            { state: "ready", heard: 1 } }).items["Q:x"], false);
        expect("an item named as what every object inherits is one of its own",
            Object.keys(Waiting.verdictsOf({ "verdict:Q:x": { state: "done" },
                "verdict:__proto__": { state: "ready" } }).items), ["Q:x", "__proto__"]);
        const was = {};
        const kept = Waiting.kept(was, "asked", Waiting.served(heardAt(1)));
        expect("told again with only heard moved, it's the one kept",
            Waiting.kept(was, "asked", Waiting.served(heardAt(2))) === kept, true);
        expect("told something new, it's the new one", Waiting.kept(was, "asked",
            [Object.assign({}, kept[0], { title: "Y" })])[0].title, "Y");

        // What one not ready yet waits for, as its owner said.
        const waits = id => Waiting.waitsFor(today.later.find(item => item.id === id) ?? {});
        expect("a signal and its value", waits("keys"), { signal: "device", value: "dock" });
        expect("a signal with none",
            Waiting.waitsFor({ readyWhen: { signal: "switch" } }), { signal: "switch", value: "" });
        expect("a check", Waiting.waitsFor({ readyWhen: { check: "true" } }), { check: true });
        expect("an older file's words", waits("tuple-pointer"), { words: "about 11:00" });
        expect("or nothing", waits("suspend-sitting"), null);

        // How one will be known done, as its owner said.
        expect("done by a signal and its value",
            Waiting.doneBy({ doneWhen: { signal: "device:dock" } }), { signal: "device", value: "dock" });
        expect("done by a check", Waiting.doneBy({ doneWhen: { check: "true" } }), { check: true });
        expect("done only by Joel's word", Waiting.doneBy({ doneWhen: { by: "person" } }),
            { person: true });
        expect("or said nothing of", Waiting.doneBy({}), null);

        // Whether anything but Joel will see it done.
        const item = id => today.now.concat(today.later).find(one => one.id === id);
        expect("a check watches it", Waiting.watched(item("keys"), {}), true);
        expect("a signal does", Waiting.watched(item("call"), {}), true);
        expect("only Joel's word, with its session gone, nobody does",
            Waiting.watched(item("dispatch"), {}), false);
        expect("its session live does", Waiting.watched(item("dispatch"), { WJATIN: true }),
            true);
        expect("an older file's by its file's address",
            Waiting.watched(item("publish-pp-1802"), { "19AMVE": true }), true);

        // A quest that's ended, or gone from the index, keeps nothing
        // waiting; one not known yet keeps all it had.
        expect("a concluded quest's items go",
            ids(Waiting.sorted(served(files), with_(active,
                { "QEST-20261025-QGB4ON": { status: "concluded" } }), unsaid, unfound).later),
            ["keys", "guest-mics", "suspend-sitting", "reboot-sitting"]);
        expect("a retired one's too",
            ids(Waiting.sorted(served(files), with_(active,
                { "QEST-20260924-19AMVE": { status: "retired" } }), unsaid, unfound).now),
            ["call", "dispatch"]);
        expect("and one gone from the index",
            ids(Waiting.sorted(served(files), with_(active,
                { "QEST-20261011-2HN63P": null }), unsaid, unfound).later),
            ["keys", "suspend-sitting", "reboot-sitting", "tuple-pointer"]);
        expect("a quest not known yet keeps its items",
            Waiting.sorted(served(files), {}, unsaid, unfound).later.length, 5);
        expect("a quest minted bare that's ended keeps nothing waiting",
            ids(Waiting.sorted(served({ "/w/F0BKO3.json": { quest: "F0BKO3",
                items: [{ id: "bare", title: "Bare", ready: true }] } }),
                { F0BKO3: { status: "concluded" } }, unsaid, unfound).now), []);

        // The index's word on each quest named: its status and title while
        // it's open, null once it's gone, and nothing before the node has
        // answered.
        const index = { "quest:QEST-20261025-M4RL61": { key: "quest:QEST-20261025-M4RL61",
            kind: "quest", status: "active", title: "Hardware", address: "M4RL61" } };
        expect("an open quest's status and title, a gone one's null",
            Waiting.owners(index, ["QEST-20261025-M4RL61", "QEST-20261011-2HN63P"]),
            { "QEST-20261025-M4RL61": { status: "active", title: "Hardware" },
                "QEST-20261011-2HN63P": null });
        expect("nothing is known before the node answers",
            Waiting.owners(null, ["QEST-20261025-M4RL61"]), {});
        expect("a short id is found under the long key it ends, and one held nowhere is unknown",
            Waiting.owners(index, ["M4RL61", "TESTQA"]),
            { M4RL61: { status: "active", title: "Hardware" } });
        expect("a wait file named by six capitals the index doesn't hold keeps its items",
            ids(Waiting.sorted(served({ "/w/TESTQA.json": { quest: "TESTQA",
                items: [{ id: "kept", title: "Kept", ready: true }] } }),
                Waiting.owners(index, ["TESTQA"]), unsaid, unfound).now), ["kept"]);
        expect("each open quest's title, by its id, and none before the node answers",
            [Waiting.titles(Object.assign({ "look:x": { title: "Not a quest" } }, index)),
                Waiting.titles(null)],
            [{ "QEST-20261025-M4RL61": "Hardware" }, {}]);

        // Nothing goes by its age: a file not said again in days still
        // holds what it holds, until an event takes it.
        expect("an old file's ready item is still for now",
            ids(Waiting.sorted(served({ "/w/OLD.json": { quest: "QEST-X-OLDQA",
                updated: "2026-10-01T00:00:00Z",
                items: [{ id: "old", title: "Old", ready: true }] } }), {}, unsaid, unfound)
                .now), ["old"]);

        // Joel's word stays: one done is gone, one put off waits under
        // Later until its owner says something new of it.
        const finished = Waiting.settle(unsaid, publish, "done", at);
        expect("done is kept by its identity", finished.done,
            { "QEST-20260924-19AMVE:publish-pp-1802": at });
        expect("one done is gone",
            ids(Waiting.sorted(served(files), active, finished, unfound).now),
            ["call", "dispatch"]);
        expect("and stays gone when its file is said again",
            ids(Waiting.sorted(served(with_(files, { "/state/mission/waiting/19AMVE.json":
                with_(files["/state/mission/waiting/19AMVE.json"],
                    { updated: "2026-10-26T21:00:00Z" }) })), active, finished, unfound).now),
            ["call", "dispatch"]);
        const deploy = today.now[2];
        const putOff = Waiting.settle(finished, deploy, "notNow", at);
        expect("what's done before stays done", Object.keys(putOff.done).length, 1);
        const off = Waiting.sorted(served(files), active, putOff, unfound);
        expect("one put off leaves now", ids(off.now), ["call"]);
        expect("for Later, in its turn", ids(off.later).slice(0, 2), ["dispatch", "keys"]);
        expect("saying it was put off", off.later[0].putOff, true);
        const wjatin = "/state/mission/waiting/WJATIN.json";
        const resaid = with_(files, { [wjatin]: with_(files[wjatin], { items: [
            with_(files[wjatin].items[0], { steps: ["Read it", "Fix it", "Send it"] })
        ] }) });
        expect("and comes back when its owner asks something else of him",
            ids(Waiting.sorted(served(resaid), active, putOff, unfound).now), ["dispatch"]);

        // His word holds to what an item asks of him and to nothing else
        // it says: its title, its steps, the time it is for, its deadline
        // and how it is known done. The rest reworded brings nothing back.
        const dispatch = files[wjatin].items[0];
        const saying = more => served(with_(files, { [wjatin]: with_(files[wjatin],
            { items: [with_(dispatch, more)] }) }));
        const resaid_ = more => Waiting.sorted(saying(more), active, putOff, unfound);
        expect("his put-off keeps what the item said, whole, how it was known done and the"
            + " raising it was given on", putOff.notNow[Waiting.identity(deploy)],
            { said: Waiting.said(deploy), done: "person", at: at, raised: deploy.raisedAt });
        for (const [what, more] of [["why", { why: "Nobody else may send it." }],
            ["detail", { detail: "The second draft." }], ["when", { when: "tonight" }],
            ["minutes", { minutes: 9 }], ["window", { window: "π - Deploys - quay" }],
            ["whether he can do it now", { ready: false }],
            ["what it waits for", { readyWhen: { signal: "boot" } }]]) {
            const stood = resaid_(more);
            expect(`its ${what} said otherwise leaves his put-off standing, the row away`,
                [ids(stood.now), stood.later[0].id, stood.later[0].putOff, stood.later[0].back],
                [[], "dispatch", true, null]);
        }
        const backOf = more => resaid_(more).now.find(one => one.id === "dispatch")?.back;
        expect("one raised anew since his put-off is back, saying so",
            backOf({ raisedAt: "2026-10-30T22:00:00Z" }),
            { how: "notNow", at: at, anew: true, changed: [] });
        expect("one whose steps changed is back, saying whose word it is back under and what"
            + " changed", backOf({ steps: ["Read it", "Fix it", "Send it"] }),
            { how: "notNow", at: at, anew: false, changed: ["steps"] });
        expect("each thing it asks brings it back by name, and all that changed are named",
            [backOf({ title: "Send the Other Update" })?.changed,
                backOf({ at: "2026-10-30T21:00:00Z" })?.changed,
                backOf({ deadline: "2026-10-31T09:00:00Z" })?.changed,
                backOf({ doneWhen: { check: "sent" } })?.changed,
                backOf({ doneWhen: { signal: "device:dock" } })?.changed,
                backOf({ title: "Send It", steps: ["Send it"], why: "Other." })?.changed],
            [["title"], ["at"], ["deadline"], ["done"], ["done"], ["title", "steps"]]);
        // How it is known done is held as the one word a presence says it
        // by, never a check's command: a check its session runs and one
        // the daemon runs are one word, and a command mended is no news.
        const checked = Waiting.settle(unsaid, with_(deploy, { doneWhen: { check: "sent" } }),
            "notNow", at);
        expect("a check's command is never kept, only that it is a check",
            checked.notNow[Waiting.identity(deploy)].done, "check");
        expect("so a check said otherwise, or run by its session, leaves his put-off standing",
            [{ check: "sent --all" }, { by: "session" }].map(done => Waiting.sorted(
                saying({ doneWhen: done }), active, checked, unfound).later[0].putOff),
            [true, true]);

        // A put-off kept before his word held to the ask alone says
        // nothing of how the item was known done: it holds as before, by
        // what it asks, and how it is known done counts as unchanged.
        const older = with_(putOff, { notNow: {
            [Waiting.identity(deploy)]: { said: Waiting.said(deploy), at: at } } });
        const under = more => Waiting.sorted(saying(more), active, older, unfound);
        expect("a put-off kept before stands as it stood, and through a why reworded",
            [under({}).later[0].putOff, under({ why: "Other." }).later[0].putOff,
                ids(under({ why: "Other." }).now)], [true, true, []]);
        expect("it says nothing of how the item was known done, so that counts as unchanged",
            under({ doneWhen: { check: "sent" } }).later[0].putOff, true);
        expect("and it comes back for what it asks, saying what changed",
            under({ steps: ["Send it"] }).now.find(one => one.id === "dispatch")?.back?.changed,
            ["steps"]);
        expect("a put-off that can't be read holds nothing, its row back saying no more",
            Waiting.sorted(saying({}), active, with_(putOff, { notNow: {
                [Waiting.identity(deploy)]: { said: "{", at: at } } }), unfound)
                .now.find(one => one.id === "dispatch")?.back,
            { how: "notNow", at: at, anew: false, changed: [] });

        // One he said done stays gone while it asks the same under the
        // raising his done was given on, in whatever words it says the
        // rest: asking otherwise it is back saying what changed, and
        // raised anew it is an ask he has never seen.
        const sent = Waiting.settle(unsaid, deploy, "done", at);
        const under_ = (word, more) => Waiting.sorted(saying(more), active, word, unfound).now
            .find(one => one.id === "dispatch");
        expect("his done keeps what the item asked beside when, under the same moment",
            [sent.done[Waiting.identity(deploy)], sent.doneOn?.[Waiting.identity(deploy)]],
            [at, { said: Waiting.said(deploy), done: "person", at: at,
                raised: deploy.raisedAt }]);
        expect("one said done stays gone through a why reworded",
            under_(sent, { why: "Again." }), undefined);
        expect("one whose ask changed since his done is back, saying what changed",
            under_(sent, { why: "Again.", steps: ["Send it"] })?.back,
            { how: "done", at: at, anew: false, changed: ["steps"] });
        const anew = when => under_(sent, { raisedAt: when, why: "Again.", steps: ["Send it"] });
        expect("one raised anew after his done is back, saying so",
            anew("2026-10-26T21:00:00Z")?.back,
            { how: "done", at: at, anew: true, changed: [] });
        // A done kept before what its to-do asked was kept beside it, or
        // beside an older done of his, holds as it held: whatever the
        // to-do asks, until it is raised after that done.
        const bare = [{ done: sent.done, notNow: {} }, with_(sent, { doneOn: {
            [Waiting.identity(deploy)]: with_(sent.doneOn?.[Waiting.identity(deploy)],
                { at: at - 1 }) } })];
        expect("a done kept before stays gone though all it asks changed",
            bare.map(word => under_(word, { raisedAt: "2026-10-26T20:00:00Z", why: "Again.",
                steps: ["Send it"] })), [undefined, undefined]);
        expect("and is back once its to-do is raised after it",
            bare.map(word => under_(word, { raisedAt: "2026-10-26T21:00:00Z" })?.back?.anew),
            [true, true]);
        const offAgain = Waiting.settle(sent, with_(deploy, { raisedAt: "2026-10-26T21:00:00Z" }),
            "notNow", at + 7200000);
        expect("put off once it is back, it waits under Later, put off",
            Waiting.sorted(saying({ raisedAt: "2026-10-26T21:00:00Z" }), active, offAgain,
                unfound).later.filter(one => one.id === "dispatch")
                .map(one => [one.putOff, one.back]), [[true, null]]);
        expect("a put-off from before his done is his word no longer once it is raised anew",
            Waiting.sorted(saying({ raisedAt: "2026-10-26T21:00:00Z" }), active,
                Waiting.settle(putOff, deploy, "done", at + 1000), unfound).now
                .find(one => one.id === "dispatch")?.back?.how, "done");
        expect("nothing served is nothing waiting",
            Waiting.sorted(Waiting.served(null), active, null, null).now.length, 0);

        // The quests the items name, which the index says are open or not.
        expect("the quests named", Waiting.quests(served(with_(files, { "/w/slack.json":
            { quest: "slack", items: [{ id: "sign-in", title: "Sign In" }] } }))),
            ["QEST-20260924-19AMVE", "QEST-20261011-2HN63P", "QEST-20261025-M4RL61",
                "QEST-20261025-QGB4ON", "QEST-20261030-WJATIN"]);
        expect("a quest minted bare is named, and a document isn't",
            Waiting.quests(served({
                "/w/F0BKO3.json": { quest: "F0BKO3", items: [{ id: "a", title: "A" }] },
                "/w/PLAN.json": { quest: "PLAN-20261201-AAAAAA",
                    items: [{ id: "b", title: "B" }] } })),
            ["F0BKO3"]);

        // A quest's id, long or minted bare from 9 Dec 2026 (85PKB2), and
        // the quest a session has loaded, never one it only owns.
        expect("ids shaped as a quest's",
            ["QEST-20261023-Y2YBTS", "HYPH-20261023-Y2YBTS", "F0BKO3", "123456"]
                .map(QuestId.shaped),
            [true, true, true, true]);
        expect("ids that aren't",
            ["QEST-1", "f0bko3", "F0BKO", "F0BKO34", "PLAN-20261201-AAAAAA", "QEST-1 --all",
                "QEST-20261023-Y2YBTS\n", "", null, 7].map(QuestId.shaped),
            [false, false, false, false, false, false, false, false, false, false]);
        expect("its questInfo's before an older quest, never one it owns",
            QuestId.of({ presence: { owns: ["QEST-20261025-OTHERS", "CORE01"],
                questInfo: { id: "F0BKO3" }, quest: "QEST-20261001-OLDOLD" } }), "F0BKO3");
        expect("its older quest where no questInfo names one",
            QuestId.of({ presence: { questInfo: { id: 7 }, quest: "F0BKO3" } }), "F0BKO3");
        expect("owning a quest, none loaded, on none",
            QuestId.of({ presence: { owns: ["QEST-20261025-OTHERS"] } }), "");
        expect("no session, none", [QuestId.of(null), QuestId.of({})], ["", ""]);

        // A session's want is Joel's only while it's true. The presence
        // files as they stood: three quests mirrored items Joel can't do
        // yet, and 19AMVE's was a publish he could.
        const by = Waiting.standing(today.now);
        const presence = (address, kind, more) => with_({ addresses: [address],
            owns: [`QEST-X-${address}`], wants: { kind: kind } }, more ?? {});
        expect("an action whose quest has something ready is Joel's",
            Waiting.asksJoel(presence("19AMVE", "action"), by), true);
        expect("by its quest as well as its address",
            Waiting.asksJoel(presence("ZZZZZZ", "action",
                { owns: ["QEST-20260924-19AMVE"] }), by), true);
        expect("an action with nothing ready isn't",
            ["M4RL61", "QGB4ON", "2HN63P"].map(address =>
                Waiting.asksJoel(presence(address, "action"), by)), [false, false, false]);
        expect("an orchestrated session's question is Joel's all the same",
            Waiting.asksJoel(presence("20KSI7", "question", { orchestratedBy: "WCJQSG" }), by),
            true);
        expect("the orchestrator's own question is Joel's",
            Waiting.asksJoel(presence("WCJQSG", "question"), by), true);
        expect("as is a lone session's",
            Waiting.asksJoel(presence("N10TYF", "question", { orchestratedBy: null }), by), true);
        expect("a yes is always his",
            Waiting.asksJoel(presence("M4RL61", "approval", { orchestratedBy: "WCJQSG" }), by),
            true);
        expect("and a run stuck without him",
            Waiting.asksJoel(presence("M4RL61", "blocked", { orchestratedBy: "WCJQSG" }), by),
            true);
        expect("a secret asked for is put to him elsewhere, whoever asks it",
            [presence("WCJQSG", "secret-ask"),
                presence("19AMVE", "secret-ask", { orchestratedBy: "WCJQSG" })]
                .map(asking => Waiting.asksJoel(asking, by)), [false, false]);
        expect("a kind named nowhere, this one misspelt, is still his",
            Waiting.asksJoel(presence("WCJQSG", "secret_ask"), by), true);
        expect("no want is none", Waiting.asksJoel({ wants: null }, by), false);
        // A session elsewhere is his to answer only where he can act on it from here.
        const far = { here: false, attach: null };
        expect("a session here, one elsewhere he can join or go to, or whose want he can answer",
            [[{}], [{ here: true }], [{ here: false, attach: ["mycelium", "attach", "f9e1"] }],
                [{ here: false, attach: "mycelium attach r-far" }],
                [with_(far, { window: { id: 4 } })], [with_(far, { kitty: { window: "3" } })],
                [far, { offers: [{ label: "Yes" }] }]]
                .map(([session, answers]) => Waiting.reachable(session, answers)),
            [true, true, true, true, true, true, true]);
        expect("one elsewhere with no way in and nothing to answer he can't act on",
            [far, { here: false, attach: [] }, { here: false }, { here: false, attach: "" }]
                .map(session => Waiting.reachable(session, null)),
            [false, false, false, false]);
        expect("one whose machine is out of reach he can't act on, whatever it holds",
            Waiting.reachable({ here: false, reachable: false, attach: "mycelium attach r",
                window: { id: 4 }, kitty: { window: "3" } }, { offers: [{ label: "Yes" }] }),
            false);
        // A want rides out its machine's redial: for a minute from the mark it keeps its place,
        // the count said in tens, where he could act on it but for the mark; 59 s on it rides
        // still and 61 s on it rides no longer, the clock given, never read.
        // Its record says no words to join it once its machine is marked, as the node says
        // them only while a link reaches it; those it was joined by before are given apart.
        const marked = 1796000000000;
        const joined = "mycelium attach r";
        const before = { joined };
        const lost = more => Object.assign({ here: false, reachable: false, attach: null,
            presence: { unreachableSince: marked } }, more);
        expect("a want rides out a minute of its machine out of reach, said in tens",
            [0, 10000, 14999, 15000, 54999, 59000, 59999]
                .map(on => Rides.ridesOut(lost({}), null, marked + on, before)),
            [10, 10, 10, 20, 50, 60, 60]);
        expect("at the minute and past it, it rides no longer",
            [60000, 61000, 3600000]
                .map(on => Rides.ridesOut(lost({}), null, marked + on, before)),
            [0, 0, 0]);
        expect("a mark a little ahead of the clock rides, one a minute ahead or more doesn't",
            [-5000, -59000, -60000, -86400000]
                .map(on => Rides.ridesOut(lost({}), null, marked + on, before)),
            [10, 10, 0, 0]);
        expect("one in reach, one marked at no instant, and one with no way in rides nothing",
            [Rides.ridesOut({ here: false, attach: joined }, null, marked, before),
                Rides.ridesOut(lost({ presence: {} }), null, marked + 1000, before),
                Rides.ridesOut(lost({}), null, marked + 1000, null),
                Rides.ridesOut(lost({}), null, marked + 1000, { joined: [] })],
            [0, 0, 0, 0]);
        // A node that starts dates its mark from when the machine was last linked, up to a
        // minute before, and says beside it when this run of it first saw the machine gone:
        // the ride counts from that sight where the mark is under three minutes before it.
        const seen = (ago, more) => lost({ presence: Object.assign(
            { unreachableSince: marked - ago, unreachableSeen: marked }, more) });
        expect("a mark dated before its node's sight of the machine gone rides from the sight",
            [[55000, 1000], [55000, 59000], [55000, 60000], [179999, 59000], [1, 59999]]
                .map(([ago, on]) => Rides.ridesOut(seen(ago), null, marked + on, before)),
            [10, 60, 0, 60, 60]);
        expect("one unlinked three minutes or more before the sight rides from its mark: nothing",
            [[180000, 1000], [86400000, 1000]]
                .map(([ago, on]) => Rides.ridesOut(seen(ago), null, marked + on, before)),
            [0, 0]);
        expect("a sight no later than the mark, or one that is no number, leaves the mark",
            [[0, 59000], [-5000, 62000]]
                .map(([ago, on]) => Rides.ridesOut(seen(ago), null, marked + on, before))
                .concat([29000, 31000].map(on => Rides.ridesOut(
                    seen(30000, { unreachableSeen: "soon" }), null, marked + on, before)),
                [Rides.ridesOut(lost({ presence: { unreachableSeen: marked } }), null,
                    marked + 1000, before)]),
            [60, 60, 60, 0, 0]);
        // A ride had under one run of the node isn't had again at the next: its link dropped
        // 95 s before this run began, and earlier runs saw it gone for a minute or more.
        expect("a ride spent under an earlier run of the node is not had again from a new sight",
            [95000, 60000, 59999, -5, "long", 59999.5]
                .map(spent => Rides.ridesOut(seen(95000, { unreachableSeenFor: spent }), null,
                    marked + 1000, before)),
            [0, 0, 10, 10, 10, 10]);
        // A node that stops puts away, for a machine whose link stood until then, all the time
        // since that link's last keep: his node's restart of 2026-12-13 18:38Z, a session's
        // record as it read then, 1.1 s after the new run's sight. What the shell heard it in
        // reach for is taken from what was put away, to the millisecond.
        const stopped = { unreachableSince: 1797187006049, unreachableSeen: 1797187081770,
            unreachableSeenFor: 75092 };
        const after = (reached, more) => Rides.ridesOut(
            lost({ presence: Object.assign({}, stopped, more) }), null, 1797187082887,
            { joined, reached });
        expect("one heard in reach until its node stopped rides from the new run's sight",
            [75000, 15093, 15092, 0, -5000].map(on => after(stopped.unreachableSince + on)),
            [10, 10, 0, 0, 0]);
        expect("one last heard in reach before its mark has nothing taken from or added to it",
            [59999, 60000].map(spent => after(stopped.unreachableSince - 5000,
                { unreachableSeenFor: spent })),
            [10, 0]);
        expect("a shell that never heard it in reach, or kept no whole number, takes the figure",
            [undefined, null, stopped.unreachableSince + 75000.5,
                String(stopped.unreachableSince + 75000)].map(reached => after(reached))
                .concat([Rides.ridesOut(lost({ presence: stopped }), null, 1797187082887, before)]),
            [0, 0, 0, 0, 0]);
        // At a second restart the first run's sight is put away too: a minute of it is a ride had.
        expect("what a run saw it gone for after the shell last heard it counts against the ride",
            [30000, 59907, 59908, 70000].map(spent => after(stopped.unreachableSince + 75000,
                { unreachableSeenFor: stopped.unreachableSeenFor + spent })),
            [10, 10, 0, 0]);
        expect("and one unlinked three minutes before the sight rides nothing, heard or not",
            [Rides.ridesOut(seen(180000, { unreachableSeenFor: 0 }), null, marked + 1000,
                { joined, reached: marked - 1000 })],
            [0]);
        // The agents daemon takes only whole numbers for these (ride.rs): so does the list.
        expect("a mark or a sight that is a fraction or a string of digits is none",
            [{ unreachableSeen: marked + 0.5 }, { unreachableSeen: String(marked) }]
                .map(more => [1000, 6000].map(on =>
                    Rides.ridesOut(seen(55000, more), null, marked + on, before)))
                .concat([[marked + 0.5, String(marked)].map(mark => Rides.ridesOut(
                    lost({ presence: { unreachableSince: mark } }), null, marked + 1000,
                    before))]),
            [[60, 0], [60, 0], [0, 0]]);
        expect("a sight ahead of the clock rides as a mark ahead does: under a minute ahead",
            [30000, 59999, 60000, 90000].map(ahead => Rides.ridesOut(lost({ presence: {
                unreachableSince: marked - 10000, unreachableSeen: marked + ahead } }), null,
                marked, before)),
            [10, 10, 0, 0]);
        expect("answers the daemon serves, or a window here, are a way in to one riding",
            [Rides.ridesOut(lost({}), { offers: [{ label: "Yes" }] }, marked + 1000, null),
                Rides.ridesOut(lost({ window: { id: 4 } }), null, marked + 1000, null)],
            [10, 10]);
        // The words that joined a session elsewhere are kept as its records come: said anew
        // while its machine is in reach, held through the mark, and let go with its record.
        const heard = (address, more) => Object.assign({ here: false,
            presence: { addresses: [address] } }, more);
        const inReach = Rides.joinedStill({ GONE: "mycelium attach g" }, [
            heard("FAR", { attach: joined }), heard("LIST", { attach: ["ssh", "r"] }),
            heard("NONE", { attach: null }), heard("EMPTY", { attach: [] }),
            heard("HERE", { here: true, attach: joined })]);
        expect("words that join a session elsewhere are kept while its machine is in reach",
            inReach, { FAR: joined, LIST: ["ssh", "r"] });
        const markedSince = Rides.joinedStill(inReach, [
            heard("FAR", { reachable: false, attach: null }),
            heard("LIST", { attach: "mycelium attach l" }),
            heard("NEW", { reachable: false, attach: joined })]);
        expect("held through its mark, said anew in reach, and none taken from one marked",
            markedSince, { FAR: joined, LIST: "mycelium attach l" });
        // When each was last heard in reach is kept the same way, at the clock given.
        const reachedAt = Rides.reachedStill({ GONE: 5, FAR: 7 }, [heard("FAR", {}),
            heard("LIST", { attach: joined }), heard("HERE", { here: true }),
            { here: false, presence: {} }], marked);
        expect("when a session elsewhere was last heard in reach is the clock while it is",
            reachedAt, { FAR: marked, LIST: marked });
        // With its node silent the shell gives no clock: what it holds is no newer than the
        // node's last word, so each in reach keeps what it had, and one never stamped none.
        expect("with no clock given, one in reach keeps what was kept of it",
            Rides.reachedStill({ FAR: 7 }, [heard("FAR", {}), heard("LIST", {})], Number.NaN),
            { FAR: 7 });
        expect("where two go by one address the marked one is kept, or none where it kept none",
            Rides.reachedStill({ FAR: 7 }, [heard("FAR", { reachable: false }), heard("FAR", {}),
                heard("NEW", { reachable: false }), heard("NEW", {})], marked),
            { FAR: 7 });
        // Only time its node counted as gone can be taken back as in reach. A stop that put
        // the time away keeps what was known, and no more than it put away; a node that was
        // killed 40 s after the link's last keep puts none away, its next run dating the
        // mark from that keep, so what is kept is the mark alone.
        const through = (known, more) => Rides.reachedStill(
            { FAR: stopped.unreachableSince + known }, [heard("FAR", { reachable: false,
                presence: Object.assign({ addresses: ["FAR"],
                    unreachableSince: stopped.unreachableSince }, more) })], marked).FAR
            - stopped.unreachableSince;
        expect("what is kept of one marked is no later than its node put time away to",
            [through(74000, { unreachableSeenFor: 75092 }),
                through(90000, { unreachableSeenFor: 75092 }), through(40000, {}),
                through(40000, { unreachableSeenFor: 0 }),
                through(40000, { unreachableSeenFor: "75092" })],
            [74000, 75092, 0, 0, 0]);
        // That run saw it gone 80 s and was stopped; the next sees it gone 130 s after the
        // mark: a ride already had, which what was known unbounded gave back.
        expect("so a ride had after a kill isn't given back at the next clean stop",
            [0, 40000].map(known => Rides.ridesOut(lost({ presence: {
                unreachableSince: stopped.unreachableSince,
                unreachableSeen: stopped.unreachableSince + 130000, unreachableSeenFor: 80000 } }),
                null, stopped.unreachableSince + 131000,
                { joined, reached: stopped.unreachableSince + known })),
            [0, 10]);
        expect("held through its mark, moved on in reach, and none for one never heard in reach",
            Rides.reachedStill(reachedAt, [heard("FAR", { reachable: false }),
                heard("LIST", {}), heard("NEW", { reachable: false })], marked + 9000),
            { LIST: marked + 9000, FAR: marked });
        expect("the journal names only who was newly left off and who no longer is",
            [Waiting.moved("", "FAR"), Waiting.moved("FAR", "FAR SKIFF"),
                Waiting.moved("FAR SKIFF", "SKIFF"), Waiting.moved("SKIFF", ""),
                Waiting.moved("SKIFF", "SKIFF")],
            [{ left: ["FAR"], back: [] }, { left: ["SKIFF"], back: [] },
                { left: [], back: ["FAR"] }, { left: [], back: ["SKIFF"] },
                { left: [], back: [] }]);

        // Sessions asking at once are in one order however they're listed,
        // by address: those elsewhere are listed last-changed first, so a
        // turn of one would move it ahead of another asking since the same
        // moment, and For You would draw its rows again, swapped.
        const asking = (address, since) => ({ address: address,
            presence: { wants: { kind: "question", since: since } } });
        const noon = "2026-11-16T12:00:00.000Z";
        const order = sessions => sessions.slice().sort(Waiting.askedBefore)
            .map(session => session.address);
        expect("the oldest ask first, whatever its address", order([asking("NUDGER", noon),
            asking("TICKER", "2026-11-16T11:00:00.000Z")]), ["TICKER", "NUDGER"]);
        expect("those asking at once by address, listed either way",
            [order([asking("TICKER", noon), asking("NUDGER", noon)]),
                order([asking("NUDGER", noon), asking("TICKER", noon)])],
            [["NUDGER", "TICKER"], ["NUDGER", "TICKER"]]);
        expect("one asking since no moment told first", order([asking("TICKER", noon),
            { address: "SKIFF", presence: { wants: { kind: "question" } } }]),
            ["SKIFF", "TICKER"]);

        // What an item tells beyond its title (NeedsYou.js): its note leads
        // with its owner's when, unless its side says it, and ends with how
        // long it has waited (VKCF3Z, 2026-11-07); its times and machine
        // are its drawer's facts alone (Y2YBTS, 2026-11-08).
        const said = { nobody: "nobody's watching this", waitedFor: "waiting {span}" };
        const raised = Date.parse("2026-11-07T06:46:47.006Z");
        const cable = { v: 2, id: "dock-cable", title: "Swap the network cable",
            why: "Only Joel can swap a cable.", minutes: 2, when: "any time, outside a call",
            raisedAt: "2026-11-07T06:46:47.006Z" };
        const told = { watched: true, side: "2 min", ready: false,
            now: raised + 15 * 3600 * 1000 + 5000 };
        expect("a note leads with when and ends with how long it's waited",
            NeedsYou.note(cable, said, told), "any time, outside a call \u00b7 waiting 15 h");
        // Whose it is stands in its note, since no heading says so
        // (O3RDTN, 2026-12-18): after what brought it back or what it
        // asks otherwise, which is the last to give way, and before the
        // rest. One of his own names no owner.
        expect("a to-do with a session behind it names it first where nothing leads",
            NeedsYou.note(cable, said, with_(told, { whose: "Session K" })),
            "Session K \u00b7 any time, outside a call \u00b7 waiting 15 h");
        expect("and one of his own names nobody",
            NeedsYou.note(cable, said, with_(told, { whose: "" })),
            "any time, outside a call \u00b7 waiting 15 h");
        expect("when the side says when, the note doesn't",
            NeedsYou.note(cable, said, with_(told, { side: "any time, outside a call",
                watched: false })),
            "nobody's watching this \u00b7 waiting 15 h");
        expect("its times and machine are left to its drawer",
            NeedsYou.note(with_(cable, { at: "2026-11-07T20:00:00Z",
                deadline: "2026-11-07T22:00:00Z", where: { machine: "harbour" } }), said, told),
            "any time, outside a call \u00b7 waiting 15 h");
        expect("\"now\" is no reason for one ready now",
            NeedsYou.note(with_(cable, { when: "now" }), said, with_(told, { ready: true })),
            "waiting 15 h");
        expect("but is for one not ready yet",
            NeedsYou.note(with_(cable, { when: "now" }), said, told), "now \u00b7 waiting 15 h");
        expect("a wait shorter than a minute is a minute",
            NeedsYou.waited(cable.raisedAt, raised + 20_000), "1 min");
        expect("one of days says days", NeedsYou.waited(cable.raisedAt, raised + 3 * 86_400_000),
            "3 d");
        expect("one raised at no time says none", NeedsYou.waited(undefined, raised), "");
        expect("an older file's item that says nothing else says why",
            NeedsYou.note({ why: "It needs you." }, said, with_(told, { now: raised })),
            "It needs you.");
        expect("and how long it has waited after",
            NeedsYou.note({ why: "It needs you.", raisedAt: cable.raisedAt }, said, told),
            "It needs you. \u00b7 waiting 15 h");

        // Deal With It takes Joel to the session an item is from, which
        // most often has no window, since sessions start in none (Joel,
        // 2026-11-17 00:12: "when i hit deal with it when a window is not
        // loaded from the launcher, nothing happens"): one running with
        // no window, held or hosted, is found as one with a window is,
        // and one parked is found to be woken first.
        const heldPresence = { session: "s-held", addresses: ["HELD01"] };
        const hostedPresence = { session: "s-host", addresses: ["HOST01"], hosted: true };
        const restingPresence = { session: "s-rest", addresses: ["REST01", "OLD001"] };
        const windowed = { address: "OPEN01", window: { id: 4, title: "pi: open" },
            presence: { session: "s-open", addresses: ["OPEN01"] } };
        const heldNoWindow = { address: "HELD01", window: null, held: "held-1",
            presence: heldPresence };
        const hostedNoWindow = { address: "HOST01", window: null, presence: hostedPresence };
        const resting = { address: "REST01", window: null, held: "held-2",
            presence: restingPresence };
        const known = {
            windows: [{ id: 9, title: "Firefox: the form" }],
            running: [windowed, heldNoWindow, hostedNoWindow],
            parked: [resting],
            present: { HELD01: heldPresence, HOST01: hostedPresence }
        };
        const fromOwner = address => ({ quest: "QEST-X", owner: { address } });
        expect("one with a window is gone to there",
            Waiting.dealsIn(fromOwner("OPEN01"), known),
            { to: "session", session: windowed, wake: false });
        expect("one held in no window is found, for Go To to open one on it",
            Waiting.dealsIn(fromOwner("HELD01"), known),
            { to: "session", session: heldNoWindow, wake: false });
        expect("one hosted in no window is found, for Go To to view it",
            Waiting.dealsIn(fromOwner("HOST01"), known),
            { to: "session", session: hostedNoWindow, wake: false });
        expect("one parked is found, woken first",
            Waiting.dealsIn(fromOwner("REST01"), known),
            { to: "session", session: resting, wake: true });
        expect("one parked is found by any address it goes by, in either case",
            Waiting.dealsIn(fromOwner("old001"), known),
            { to: "session", session: resting, wake: true });
        expect("an item from an older file names its session as from",
            Waiting.dealsIn({ quest: "QEST-X", from: "HELD01" }, known),
            { to: "session", session: heldNoWindow, wake: false });
        expect("a window the item names by its title comes first",
            Waiting.dealsIn(Object.assign(fromOwner("HELD01"),
                { where: { window: "Firefox: the form" } }), known),
            { to: "window", window: { id: 9, title: "Firefox: the form" } });
        expect("a window it names that isn't open leaves its session",
            Waiting.dealsIn(Object.assign(fromOwner("HELD01"), { window: "gone" }), known),
            { to: "session", session: heldNoWindow, wake: false });
        // Joel's own, as he pressed it at 00:12: its window long shut.
        const pressed = { address: "WJATIN", window: null, held: "held-3",
            presence: { session: "s-wjatin", addresses: ["WJATIN"] } };
        const asked = { quest: "QEST-20261112-WJATIN", owner: { address: "WJATIN" },
            where: { window: "\u03c0 - Sail Every Ship From One Harbour - harbour" } };
        expect("a parked one whose named window isn't open is woken and gone to",
            Waiting.dealsIn(asked, Object.assign({}, known, { parked: [resting, pressed] })),
            { to: "session", session: pressed, wake: true });
        expect("and one running in no window is gone to as it is",
            Waiting.dealsIn(asked, Object.assign({}, known,
                { running: known.running.concat([pressed]) })),
            { to: "session", session: pressed, wake: false });
        expect("one running is never woken, though a record of it is parked too",
            Waiting.dealsIn(fromOwner("HELD01"), Object.assign({}, known,
                { parked: [Object.assign({}, heldNoWindow, { window: null })] })),
            { to: "session", session: heldNoWindow, wake: false });
        expect("one whose session is gone goes nowhere",
            Waiting.dealsIn(fromOwner("GONE01"), known), { to: "nobody" });
        expect("one from nobody goes nowhere",
            Waiting.dealsIn({ quest: "QEST-X" }, known), { to: "nobody" });
        expect("what the shell doesn't know yet finds nobody",
            Waiting.dealsIn(fromOwner("HELD01"), {}), { to: "nobody" });

        for (const failure of failures)
            console.warn(`FAIL ${failure}`);
        Qt.exit(failures.length === 0 ? 0 : 1);
    }
}

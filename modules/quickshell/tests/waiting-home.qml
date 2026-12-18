// This machine's folder's to-dos as the to-do daemon's records say them,
// as For You weighs them, run in Qt's own JavaScript engine, the one the
// shell runs it in. The `needs-you-is-true` check copies WaitingHome.js
// beside this file with the Waiting.js that weighs by it, and runs `qml
// -platform offscreen waiting-home.qml`. The to-do is as mesh_wait writes
// one and its record as the daemon lays it (modules/to-do's stream.rs),
// as folder-to-do.js beside this file gives both.
import QtQuick
import "Waiting.js" as Waiting
import "WaitingHome.js" as Home
import "NeedsYou.js" as NeedsYou
import "folder-to-do.js" as FolderToDo

QtObject {
    // A test that throws ends as a failure, rather than leaving qml
    // running; each case that had failed by then has said so.
    Component.onCompleted: {
        try {
            run();
        } catch (error) {
            console.warn(`the test threw: ${error}`);
            Qt.exit(1);
        }
    }

    // How many cases failed, each said as it is found, so every one
    // that fails is read in one run.
    property int failed: 0

    // When Joel gave his word, and the two raisings of the to-do.
    readonly property real at: Date.parse("2026-12-17T04:00:00Z")
    readonly property string first: "2026-12-16T18:00:00.000Z"
    readonly property string second: "2026-12-17T05:00:00.000Z"
    readonly property string key: "QEST-20261101-AAAAAA:cable"

    // The folder's to-do as the node serves it, kept by the session
    // AAAAAA: `item` laid over what it says.
    function asked(item) {
        return [Object.assign(FolderToDo.said(item), { from: "AAAAAA" })];
    }
    // What the daemon says of the folder's, from `records`, having
    // answered: `was` is what it said before.
    function told(records, items, was) {
        const held = {};
        for (const one of records)
            held[one.key] = one;
        return Home.served(held, items, was ?? null, true);
    }
    // What waits of `items`, the index holding their hypha open.
    function lists(items, settled, says) {
        return Home.sorted(items, {}, { settled: settled, verdicts: { items: {} } }, says);
    }

    function run() {
        const expect = (name, got, want) => {
            if (JSON.stringify(got) !== JSON.stringify(want)) {
                console.warn(`FAIL ${name}: ${JSON.stringify(got)}, not ${JSON.stringify(want)}`);
                failed += 1;
            }
        };
        const ids = list => list.map(item => item.id);
        const drawn = stood => [ids(stood.now), ids(stood.later)];
        const his = { said: "done", at: at };
        const done = more => FolderToDo.record({}, Object.assign({ state: "done", ready: false,
            joel: his }, more));

        // The term's case: he marked it done as first raised, its
        // session says it again asking the same, and the node tells
        // that raising before the daemon has moved his done to it in
        // settled.json. The record says done before the daemon reads
        // the raising and after.
        const settled = Waiting.settle({}, asked({})[0], "done", at);
        const again = asked({ raisedAt: second });
        expect("weighed from the files alone, a done to-do said again shows as raised anew",
            lists(again, settled, null).now.map(one => [one.id, one.back?.anew]),
            [["cable", true]]);
        expect("by the daemon's record it shows no row, before the daemon reads the raising",
            drawn(lists(again, settled, told([done({})], again))), [[], []]);
        expect("nor after, his done borne on to it",
            drawn(lists(again, settled,
                told([FolderToDo.record({ raisedAt: second }, { state: "done", ready: false,
                    joel: his, awaiting: { since: "2026-12-17T04:00:00.000Z" } })], again))),
            [[], []]);
        expect("his word on it is the record's, and stands",
            Home.wordNow(again, settled, told([done({})], again))[key],
            { at: at, stands: true });

        // Nothing is read from a daemon that has said nothing, and one
        // it tells no record of is weighed from the files as before.
        expect("a daemon that hasn't answered says nothing of the folder's",
            Home.served({}, again, null, false), null);
        expect("one the daemon tells no record of is weighed from the files",
            [told([], again), ids(lists(again, settled, told([], again)).now)],
            [{}, ["cable"]]);
        expect("a record marked far, or with no title, is none of the folder's",
            told([FolderToDo.record({}, { far: true })], asked({})),
            {});

        // One telling is one judgement: the row is the record's item,
        // with the hypha and the keeper the node gives.
        const renamed = lists(asked({}), {}, told([FolderToDo.record({ title: "Swap both cables" },
            { verdict: { state: "ready", at: "x", how: "check" } })], asked({})));
        expect("a row is drawn from the record's item, by the node's hypha and keeper",
            renamed.now.map(one => [one.title, one.quest, one.from, one.ready, one.verdict?.state,
                one.putOff, one.back]),
            [["Swap both cables", "QEST-20261101-AAAAAA", "AAAAAA", true, "ready", false, null]]);
        expect("one the record says he can't do yet waits under Later",
            drawn(lists(asked({}), {}, told([FolderToDo.record({ ready: false },
                { state: "later", ready: false })], asked({})))), [[], ["cable"]]);
        expect("one of a hypha the index holds no longer is gone, whatever its record says",
            drawn(Home.sorted(asked({}), { "QEST-20261101-AAAAAA": null },
                { settled: {}, verdicts: { items: {} } },
                told([FolderToDo.record({}, {})], asked({})))), [[], []]);
        // Those the daemon told a record of and those weighed from the
        // files stand in one order, two alike as the node lists them.
        const three = ["first", "cable", "last"].map(id => asked({ id: id })[0]);
        expect("one told and those weighed from the files keep the order they came in",
            ids(lists(three, {}, told([FolderToDo.record({}, {})], three)).now),
            ["first", "cable", "last"]);
        expect("and the quickest still leads, whichever says it",
            ids(lists(three, {}, told([FolderToDo.record({ minutes: 1 }, {})], three)).now),
            ["cable", "first", "last"]);

        // His word as the record says it.
        const put = lists(asked({}), {}, told([FolderToDo.record({}, { state: "later",
            joel: { said: "not now", at: at, current: true } })], asked({})));
        expect("one he put off waits under Later, saying so",
            put.later.map(one => [one.id, one.putOff, one.ready]), [["cable", true, true]]);
        const back = joel => lists(again, settled,
            told([FolderToDo.record({ raisedAt: second }, joel)], again)).now[0]?.back;
        expect("one its session took his done on and raised anew waits again, raised anew",
            back({ joel: { said: "done", at: at, anew: true } }),
            { how: "done", at: at, anew: true, changed: [] });
        expect("one raised anew after a done nobody could be told says so, by his word",
            back({ joel: { said: "done", at: at, anew: true, untold: true } }),
            { how: "done", at: at, anew: true, changed: [], untold: true });
        expect("and by why the row rose",
            back({ joel: { said: "done", at: at, anew: true },
                rose: { at: "r1", why: "again", untold: true } })?.untold, true);
        expect("one that asks otherwise says what of its ask changed",
            back({ joel: { said: "not now", at: at, current: false, changed: ["steps"] } }),
            { how: "notNow", at: at, anew: false, changed: ["steps"] });
        const turned = { at: "2026-12-17T04:10:00.000Z", last: "2026-12-17T04:20:00.000Z",
            why: "nothing here waits for it", times: 2 };
        expect("a done its session turned back, which has left the file, waits again under"
            + " it, when he gave it known no longer",
            back({ turnedBack: turned }),
            { how: "done", at: null, anew: false, changed: [],
                turned: { at: Date.parse(turned.at), why: turned.why, times: 2 } });
        expect("and his word on it is none",
            Home.wordNow(again, settled, told([FolderToDo.record({ raisedAt: second },
                { turnedBack: turned })], again))[key], undefined);
        expect("one he cleared is in no list, and one cleared that asks otherwise waits as"
            + " one never answered",
            [{ state: "cleared", ready: false, joel: { said: "cleared", at: at, current: true } },
                { joel: { said: "cleared", at: at, current: false, changed: ["title"] } }]
                .map(more => lists(asked({}), {}, told([FolderToDo.record({}, more)], asked({})))
                    .now.map(one => one.back)),
            [[], [null]]);

        // What its row says of one back untold (launcher/NeedsYou.js).
        const phrases = { backAnewDone: "asked again since you said done",
            backUntoldDone: "asked again, since its session couldn't be told you said done" };
        expect("a row back after a done nobody could be told says why it is back",
            [{ untold: true }, {}].map(more => NeedsYou.backWhy(Object.assign({ how: "done",
                at: at, anew: true, changed: [] }, more), phrases)),
            [phrases.backUntoldDone, phrases.backAnewDone]);

        // His word given here stands over the record until the daemon
        // tells it too, and never one no later than the record's.
        const plain = told([FolderToDo.record({}, {})], asked({}));
        expect("his done given here takes the row at once, the record not saying it yet",
            drawn(lists(asked({}), settled, plain)), [[], []]);
        expect("his put-off given here moves it under Later",
            lists(asked({}), Waiting.settle({}, asked({})[0], "notNow", at), plain)
                .later.map(one => [one.id, one.putOff]), [["cable", true]]);
        expect("his word given here is his word on it meanwhile",
            Home.wordNow(asked({}), settled, plain)[key], { at: at, stands: true });
        const older = Waiting.settle({}, asked({})[0], "done", at - 1000);
        expect("a done on file given before the record's word is not read over the record",
            ids(lists(again, older, told([FolderToDo.record({ raisedAt: second },
                { joel: { said: "done", at: at, anew: true } })], again)).now), ["cable"]);
        // The file's done and the record's are then one word: where the
        // record says it is asked again, the file's holding still on the
        // to-do as it is asked is not a later word of his.
        expect("nor is a done on file given at the record's own moment",
            ids(lists(asked({}), settled, told([FolderToDo.record({},
                { joel: { said: "done", at: at, anew: true } })], asked({}))).now), ["cable"]);

        // The daemon holds no record of a file it couldn't read for a
        // turn: what it said last stands while the node tells the to-do.
        const before = told([done({})], again);
        expect("one whose record a telling lacks keeps what was said of it",
            drawn(lists(again, settled, told([], again, before))), [[], []]);
        expect("and no longer once the node tells that to-do no more",
            told([], [], before), {});

        // Where his done stands, for History, as the record says it.
        const stands = more => Home.answered(told([done(more)], asked({})))[key];
        const since = { since: "2026-12-17T04:00:00.000Z" };
        expect("History reads where his done stands from the record",
            [stands({}), stands({ awaiting: since }), stands({ resting: since }),
                stands({ owed: since })],
            [{ at: at, stands: "" }, { at: at, stands: "handed" }, { at: at, stands: "resting" },
                { at: at, stands: "owed" }]);
        expect("one the daemon found done, or that waits, is no done of his",
            [FolderToDo.record({}, { state: "done", ready: false,
                verdict: { state: "done", at: "x", how: "check" } }), FolderToDo.record({}, {})]
                .map(one => Home.answered(told([one], asked({})))[key]),
            [null, null]);
        expect("a done still owed its session keeps its row away, however the record's"
            + " list reads",
            drawn(lists(asked({}), {}, told([FolderToDo.record({}, { owed: since })],
                asked({})))), [[], []]);

        Qt.exit(failed === 0 ? 0 : 1);
    }
}

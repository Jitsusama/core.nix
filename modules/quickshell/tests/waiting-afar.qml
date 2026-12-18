// The to-dos sessions on other machines say, as For You weighs them, run
// in Qt's own JavaScript engine, the one the shell runs it in. The
// `needs-you-is-true` check copies WaitingAfar.js beside this file with
// the Waiting.js it weighs by and WaitingAfarBack.js, and runs `qml -platform offscreen
// waiting-afar.qml`. Each record is as the to-do daemon lays one a
// session on another machine said (modules/to-do's far.rs, stream.rs and
// acts.rs): its item whole, `far`, who says it, and its acts' asks, as
// far-record.js beside this file gives it.
import QtQuick
import "Waiting.js" as Waiting
import "WaitingAfar.js" as Afar
import "WaitingAfarBack.js" as Back
import "far-record.js" as FarRecord

QtObject {
    // A test that throws ends as a failure, rather than leaving qml
    // running, and says first each case that had failed by then.
    Component.onCompleted: {
        try {
            run();
        } catch (error) {
            said();
            console.warn(`the test threw: ${error}`);
            Qt.exit(1);
        }
    }

    // Each case that failed, as it is found. Plain, so adding one
    // notifies nothing.
    readonly property var failures: []
    function said() {
        for (const failure of failures)
            console.warn(`FAIL ${failure}`);
    }

    // When Joel gave his word, and a week and a second after it.
    readonly property real at: Date.parse("2026-12-17T04:00:00Z")
    readonly property real week: 7 * 24 * 3600 * 1000

    // One to-do of a session on a cloud machine, as the daemon's record
    // says it: `item` laid over what it says, `more` over its record.
    function record(id, item, more) {
        return FarRecord.record("QEST-20261215-KTT752", id, item, more);
    }
    // The records held, by key, as Daemon.qml holds them.
    function heldOf(records) {
        const held = {};
        for (const one of records)
            held[one.key] = one;
        return held;
    }
    function servedOf(records) {
        return Afar.served(heldOf(records));
    }

    function run() {
        const expect = (name, got, want) => {
            if (JSON.stringify(got) !== JSON.stringify(want))
                failures.push(`${name}: ${JSON.stringify(got)}, not ${JSON.stringify(want)}`);
        };
        const ids = list => list.map(item => item.id);
        const none = { now: [], later: [] };

        // Only what a session on another machine said is read, each with
        // what a far one alone has.
        const sign = record("sign", {});
        const folders = { key: "to-do:QEST-20261101-AAAAAA:mine", kind: "to-do", state: "now",
            ready: true, item: { id: "mine", quest: "QEST-20261101-AAAAAA", title: "Mine" } };
        const served = servedOf([sign, folders,
            { key: "waiting:summary", kind: "waiting", to_dos: { now: 2 } },
            record("untitled", { title: "" }), { key: "look:a", kind: "look", far: true }]);
        expect("only a titled to-do marked far is read", ids(served), ["sign"]);
        expect("its key is the identity For You names every item by",
            served[0].far.key, Waiting.identity(served[0]));
        expect("it is from its session, by address", served[0].from, "KTT752");
        expect("it says who says it and each act's ask as the daemon laid them",
            [served[0].far.of, served[0].far.asks.done, served[0].far.asks.notNow],
            ["KTT752/s-ktt", sign.acts[0].ask, sign.acts[1].ask]);
        expect("one whose session gives no address is from its quest's",
            servedOf([record("bare", { owner: { session: "s", address: "" } })])[0].from,
            "KTT752");
        expect("one that bears no done offers none, one with no acts neither",
            [servedOf([record("mute", {}, { acts: [sign.acts[1]] })])[0].far.asks.done,
                servedOf([record("plain", {}, { acts: undefined })])[0].far.asks],
            [null, { done: null, notNow: null }]);
        expect("they're listed by quest, then as raised, then by key",
            ids(servedOf([record("b", {}), record("a", { raisedAt: "2026-12-16T00:00:00Z" }),
                record("c", { quest: "QEST-20261201-AAAAAA" }), record("0", {})])),
            ["c", "0", "b", "a"]);

        // The daemon's record alone says where one stands, never the
        // index of quests, which holds no quest a cloud machine keeps.
        const index = Waiting.owners({}, ["QEST-20261215-KTT752"]);
        expect("the index reads a cloud machine's quest as ended",
            Waiting.ended(index, "QEST-20261215-KTT752"), true);
        const waits = servedOf([sign,
            record("later", { ready: false }, { state: "later", ready: false }),
            record("found", { ready: false }, { state: "now", ready: true }),
            record("gone", {}, { state: "done", ready: false }),
            record("put", {}, { state: "later", ready: true,
                joel: { said: "not now", at: at, current: true } }),
            record("anew", {}, { state: "now", ready: true,
                joel: { said: "not now", at: at, current: false } })]);
        const stood = Afar.weighed(none, [], waits, {});
        expect("one ready and not put off is for now, though its quest reads ended",
            ids(stood.now), ["anew", "found", "sign"]);
        expect("one not ready or put off waits under Later, one done is gone",
            ids(stood.later), ["later", "put"]);
        expect("one the daemon found ready is ready, one he put off says so",
            [stood.now[1].ready, stood.later[1].putOff, stood.later[0].putOff],
            [true, true, false]);

        // Among the folder's own, in the order he does them, and never
        // twice under one key.
        const home = Waiting.sorted([
            { id: "quick", quest: "slack", title: "Quick", ready: true, minutes: 1 },
            { id: "slow", quest: "slack", title: "Slow", ready: true, minutes: 30 }], {}, {},
            { items: {} });
        const asked = home.now;
        expect("they stand among the folder's own, the quickest first",
            ids(Afar.weighed(home, asked, servedOf([sign]), {}).now), ["quick", "sign", "slow"]);
        const taken = { id: "sign", quest: "QEST-20261215-KTT752", title: "The folder's" };
        expect("a key the folder holds is the folder's, whatever became of its item",
            ids(Afar.weighed(home, asked.concat([taken]), servedOf([sign]), {}).now),
            ["quick", "slow"]);

        // His word is kept by the saying it was given on, and stands over
        // what the daemon tells for as long as the record is that saying.
        const item = servedOf([sign])[0];
        const done = Afar.worded({}, item, "done", at);
        const put = Afar.worded({}, item, "notNow", at);
        expect("his word names the saying: when it was first raised, what it says and how it"
            + " is known done", done[item.far.key],
            { how: "done", raised: "2026-12-15T18:00:00.000Z",
                steady: Waiting.said(Object.assign({}, item, { ready: null })),
                done: "person", at: at });
        expect("one he said done is gone, though the daemon tells it as waiting",
            Afar.weighed(none, [], [item], done), none);
        expect("one he put off waits under Later, put off",
            Afar.weighed(none, [], [item], put).later.map(one => [one.id, one.putOff]),
            [["sign", true]]);
        const carried = servedOf([record("sign", { said: 9, ready: false,
            owner: { session: "s-new", address: "NEW001" } }, { ready: false })])[0];
        expect("it holds as its session says it again, another counts it or it turns unready",
            [Afar.stands(done[item.far.key], carried),
                Afar.weighed(none, [], [carried], done)], [true, none]);
        // It holds to what the to-do asks of him and to nothing else it
        // says, as the folder's does (WaitingWord.js): its
        // session's count moves each time it says the to-do, so only when
        // it was first raised tells one raised anew.
        const otherWords = servedOf([record("sign", { said: 4, why: "Nobody else may.",
            when: "tonight", minutes: 9, detail: "More.", window: "π - Signs" })])[0];
        expect("said again in other words that ask the same, his word stands and the row is away",
            [Afar.stands(done[item.far.key], otherWords),
                Afar.stands(put[item.far.key], otherWords),
                Afar.weighed(none, [], [otherWords], done),
                Afar.weighed(none, [], [otherWords], put).later.map(one => one.putOff)],
            [true, true, none, [true]]);
        const reworded = servedOf([record("sign", { title: "Do Something Else" })])[0];
        const raisedAnew = servedOf([record("sign", { raisedAt: "2026-12-17T05:00:00.000Z" })])[0];
        expect("one that asks something else, or settled and raised anew, waits on him again",
            [ids(Afar.weighed(none, [], [reworded], done).now),
                ids(Afar.weighed(none, [], [raisedAnew], put).now)], [["sign"], ["sign"]]);
        expect("and says whose word it is back under, and what of its ask changed",
            [Afar.weighed(none, [], [reworded], done).now[0].back,
                Afar.weighed(none, [], servedOf([record("sign", { steps: ["Open it", "Sign"],
                    deadline: "2026-12-18T00:00:00.000Z" })]), put).now[0].back],
            [{ how: "done", at: at, anew: false, changed: ["title"] },
                { how: "notNow", at: at, anew: false, changed: ["steps", "deadline"] }]);
        expect("one raised anew says that, and nothing of what changed",
            Afar.weighed(none, [], servedOf([record("sign", { title: "Other",
                raisedAt: "2026-12-17T05:00:00.000Z" })]), done).now[0].back,
            { how: "done", at: at, anew: true, changed: [] });
        expect("one under his word, or with no word of his, is not back",
            [Afar.weighed(none, [], [item], put).later[0].back,
                Afar.weighed(none, [], [item], {}).now[0].back], [null, null]);
        const older = { [item.far.key]: { how: "notNow", raised: "2026-12-15T18:00:00.000Z",
            steady: Waiting.said(Object.assign({}, item, { ready: null })), at: at } };
        expect("a word kept before it named how the to-do was known done holds as it held",
            [Afar.stands(older[item.far.key], item), Afar.stands(older[item.far.key], otherWords),
                Afar.stands(older[item.far.key],
                    servedOf([record("sign", { doneWhen: { by: "session" } })])[0]),
                Afar.stands(done[item.far.key],
                    servedOf([record("sign", { doneWhen: { by: "session" } })])[0])],
            [true, true, true, false]);
        expect("a word taken back leaves the rest",
            Object.keys(Afar.unworded(Afar.worded(done, carried, "done", at), "nobody:x")),
            [item.far.key]);

        // The daemon keeps his word in memory alone, so it is asked for
        // each word its record doesn't say, with the record's own ask.
        expect("a word the daemon's record doesn't say is asked of it, by its own ask",
            Afar.owed(done, [item], {}).map(one => [one.key, one.how, one.ask, one.at]),
            [[item.far.key, "done", sign.acts[0].ask, at]]);
        expect("a put-off is asked by its own",
            Afar.owed(put, [item], {}).map(one => one.ask), [sign.acts[1].ask]);
        expect("as another session says the same saying, it's asked by that record's ask",
            Afar.owed(done, [carried], {}).map(one => one.ask.of), ["NEW001/s-new"]);
        const toldDone = servedOf([record("sign", {}, { state: "done", ready: false })]);
        const toldPut = servedOf([record("sign", {}, { state: "later",
            joel: { said: "not now", at: at, current: true } })]);
        expect("nothing is asked once the daemon tells his word",
            [Afar.owed(done, toldDone, {}), Afar.owed(put, toldPut, {})], [[], []]);
        expect("nor of another saying, nor where the record bears no such act",
            [Afar.owed(done, [reworded], {}),
                Afar.owed(done, servedOf([record("sign", {}, { acts: [sign.acts[1]] })]), {})],
            [[], []]);
        const refused = { [item.far.key]: sign.acts[0].ask.said };
        expect("an ask the daemon refused as its record stood isn't asked again as it stands",
            [Afar.owed(done, [item], refused).length, Afar.owed(done, [carried], refused).length],
            [0, 1]);

        // A put-off he takes back leaves his words at that press, so the
        // to-do waits on him at once; the daemon is asked to drop its own
        // by the ask its record gives, and the word that he took it back
        // goes once the record bears it out.
        const backAsk = { ask: "act", act: "notNowBack", item: item.far.key, of: "KTT752/s-ktt",
            said: sign.acts[1].ask.said };
        const heldBack = heldOf([record("sign", {}, { state: "later",
            joel: { said: "not now", at: at, current: true }, back: { ask: backAsk } })]);
        const toldBack = Afar.served(heldBack);
        const took = Afar.worded(put, toldBack[0], "back", at + 5);
        expect("a record his put-off stands on gives the ask that takes it back, whole",
            [Back.askOf(heldBack, item.far.key), Back.askOf({}, item.far.key),
                Back.askOf(undefined, item.far.key)], [backAsk, null, null]);
        expect("one whose put-off he took back waits on him now, under no word, though the "
            + "daemon tells it put off still",
            [Afar.weighed(none, [], toldBack, took).now.map(one => [one.id, one.putOff, one.back]),
                ids(Afar.weighed(none, [], toldBack, put).later)],
            [[["sign", false, null]], ["sign"]]);
        expect("the daemon is asked to drop its put-off by that ask while its record says it, "
            + "never once it doesn't, nor as refused as it stands",
            [Back.owed(took, toldBack, {}, heldBack).map(one => [one.how, one.ask, one.at]),
                Back.owed(took, [item], {}, heldBack),
                Back.owed(took, toldBack, { [item.far.key]: backAsk.said }, heldBack),
                Back.owed(took, toldBack, {}, {}), Back.owed(put, toldBack, {}, heldBack),
                Afar.owed(took, toldBack, {})],
            [[["back", backAsk, at + 5]], [], [], [], [], []]);
        expect("the taking back is kept while the record says the put-off or isn't told, and "
            + "goes once the record bears it out or is another saying; no other word goes",
            [Back.unbacked(took, toldBack) === took, Back.unbacked(took, []) === took,
                Back.unbacked(took, [item]), Back.unbacked(took, [reworded]),
                Back.unbacked(put, [item]) === put],
            [true, true, {}, {}, true]);
        expect("a taking back is no word a row stands under, as any other word of his is",
            Back.rowWords([{ id: "a", how: "back" }, { id: "b", how: "notNow" },
                { id: "c", how: "done" }]).map(one => one.id), ["b", "c"]);

        // His words as the daemon's are heard: one on another saying is
        // let go, and one told no longer is kept a week, should it come back.
        const kept = Afar.tended(done, [item], true, at + 1000);
        expect("a word whose to-do still asks the same is left as it was",
            [kept.words === done, kept.left], [true, []]);
        const anew = Afar.tended(put, [reworded], true, at + 1000);
        expect("a word its to-do no longer asks the same as is kept, so its row says it is back",
            [anew.words === put, anew.left], [true, []]);
        expect("a word whose to-do isn't told is kept while the daemon's answer isn't whole",
            Afar.tended(done, [], false, at + 1000).words === done, true);
        const left = Afar.tended(done, [], true, at + 4000);
        expect("told no longer in a whole answer, it is marked gone since then",
            [left.words[item.far.key].gone, left.left],
            [at + 4000, [{ key: item.far.key, how: "done", after: 4000 }]]);
        expect("and kept a week from then, saying it left only once",
            [Afar.tended(left.words, [], true, at + week).words === left.words,
                Afar.tended(left.words, [], true, at + week).left], [true, []]);
        expect("and forgotten after it",
            Afar.tended(left.words, [], true, at + 4000 + week + 1).words, {});
        expect("back in that week, it is his word again, as it was given",
            Afar.tended(left.words, [item], true, at + 9000).words, done);

        // What the journal is told: how many are served and drawn, who
        // said one that went, never a session's own words.
        expect("those drawn are counted apart from those served",
            Afar.counted(waits, Afar.weighed(home, asked, waits, put)),
            { served: 6, now: 2, later: 3 });
        expect("the counts are said in words that agree at one and at more",
            [Afar.countedSaid({ served: 1, now: 1, later: 0 }),
                Afar.countedSaid({ served: 6, now: 2, later: 3 })],
            ["the to-do daemon serves 1 to-do said on other machines, and For You draws 1 of"
                + " them, 1 now and 0 later",
                "the to-do daemon serves 6 to-dos said on other machines, and For You draws 5 of"
                + " them, 2 now and 3 later"]);
        expect("those standing at the first hearing are said so too",
            [Afar.firstSaid(1), Afar.firstSaid(0), Afar.firstSaid(3)],
            ["to-dos said on other machines were heard here for the first time, and the 1 that"
                + " stood is remembered as said with no notice",
                "to-dos said on other machines were heard here for the first time, and the 0 that"
                + " stood are remembered as said with no notice",
                "to-dos said on other machines were heard here for the first time, and the 3 that"
                + " stood are remembered as said with no notice"]);
        const drawn = Afar.drawnBy(stood);
        expect("each drawn is named by who said it", drawn[item.far.key], "the session KTT752");
        expect("one drawn and served no longer, with no word of his, is said as gone",
            Afar.gone(drawn, waits.filter(one => one.id !== "sign" && one.id !== "found"), {}),
            ["the session KTT752", "the session KTT752"]);
        expect("one under his word is not, nor one still served",
            Afar.gone(drawn, [], Object.keys(drawn).reduce((words, key) =>
                Object.assign(words, { [key]: {} }), {})), []);
        expect("a sayer whose address has no address's shape is named as none",
            [Afar.sayer({ far: { of: "not an address/s" } }), Afar.sayer({ far: { of: "" } }),
                Afar.sayer({ far: { of: "ABCDEFGHIJKLM/s" } })],
            ["a session", "a session", "a session"]);

        // The daemon is told each one drawn, once a saying, by the
        // record's own ask under the name `drawn`.
        const drawnAsk = given => ({ ask: "drawn", item: given.item, of: given.of,
            said: given.said });
        const lists = Afar.weighed(home, asked, waits, put);
        expect("each one drawn, now or later, is to be said as drawn, and none of the folder's",
            Afar.shown(lists, {}).map(one => one.key).sort(),
            ["anew", "found", "later", "put", "sign"].map(id => `QEST-20261215-KTT752:${id}`));
        expect("by the record's own ask: its item, who says it and what it says, as given",
            Afar.shown({ now: [item], later: [] }, {}),
            [{ key: item.far.key, ask: drawnAsk(sign.acts[0].ask) }]);
        expect("one said as drawn at this saying isn't said again, and at another it is",
            [Afar.shown({ now: [item], later: [] }, { [item.far.key]: sign.acts[0].ask.said }),
                Afar.shown({ now: [item], later: [] }, { [item.far.key]: "2 before" }).length],
            [[], 1]);
        expect("one that bears the put-off alone is said by that ask, one with no act not at all",
            [Afar.shown({ now: servedOf([record("mute", {}, { acts: [sign.acts[1]] })]),
                later: [] }, {}).map(one => one.ask),
                Afar.shown({ now: servedOf([record("plain", {}, { acts: undefined })]),
                    later: [] }, {})],
            [[drawnAsk(sign.acts[1].ask)], []]);

        // An end hold its session asks him itself is one hold: held back
        // while the agents daemon serves a want of that session.
        const ends = servedOf([sign, record("ends-unfinished-KTT752", {}),
            record("ends-unfinished-bare", { owner: { session: "s", address: "" } }),
            record("ends-unfinished-other", { owner: { session: "s-ze2", address: "ze2dmz" } })]);
        const heldBy = wanted => {
            const parted = Afar.parted(ends, wanted);
            return [ids(Afar.weighed(none, [], parted.stand, {}).now), ids(parted.held)];
        };
        expect("an end hold is held back while a want of its session is served, by address",
            heldBy(["KTT752"]), [["ends-unfinished-bare", "ends-unfinished-other", "sign"],
                ["ends-unfinished-KTT752"]]);
        expect("whatever case its address is said in, and no other to-do of that session",
            heldBy(["KTT752", "ZE2DMZ"]), [["ends-unfinished-bare", "sign"],
                ["ends-unfinished-KTT752", "ends-unfinished-other"]]);
        expect("it stands as any other once no want of its session is served",
            heldBy([]), [["ends-unfinished-KTT752", "ends-unfinished-bare",
                "ends-unfinished-other", "sign"], []]);
        expect("until the wants are heard every end hold that names a session is held back",
            heldBy(null), [["ends-unfinished-bare", "sign"],
                ["ends-unfinished-KTT752", "ends-unfinished-other"]]);
        const back = Afar.parted(ends, ["KTT752"]);
        const stand = Afar.weighed(none, [], back.stand, {});
        expect("one held back is not said as drawn, nor counted as drawn",
            [Afar.shown(stand, {}).map(one => one.key)
                .includes("QEST-20261215-KTT752:ends-unfinished-KTT752"),
                Afar.counted(ends, stand)],
            [false, { served: 4, now: 3, later: 0 }]);
        expect("one the daemon tells as done is held back for nothing",
            Afar.parted(servedOf([record("ends-unfinished-KTT752", {}, { state: "done" })]),
                ["KTT752"]).held, []);
        const told = Afar.heldTold({ held: {}, hushed: {} }, back.held, stand, ends);
        const named = "a to-do QEST-20261215-KTT752:ends-unfinished-KTT752 of the session KTT752";
        expect("the journal is told of one as it is held back, by its key and its session",
            [told.lines, told.held], [[`${named}, an end left unfinished, is held back from For`
                + " You while that session's ask stands there"],
                { "QEST-20261215-KTT752:ends-unfinished-KTT752": named }]);
        // The ask was that hold's one notice: once it was seen to stand
        // while the to-do was held back (`hushed`), the to-do rises with
        // none of its own (VV0WMB, 2026-12-17).
        const hushed = { "QEST-20261215-KTT752:ends-unfinished-KTT752": true };
        const still = Afar.heldTold({ held: told.held, hushed }, back.held, stand, ends);
        expect("and not again while it is, its hush kept for as long",
            [still.lines, still.hushed], [[], hushed]);
        const rose = Afar.weighed(none, [], ends, {});
        const risen = `${named}, held back while that session's ask stood, is drawn in For You now`;
        const quiet = Afar.heldTold({ held: told.held, hushed }, [], rose, ends);
        expect("then as it is drawn, with no notice of its own where that ask was seen to stand"
            + " for it",
            [quiet.lines, quiet.hushed],
            [[`${risen} with no notice of its own: the ask was that hold's one notice`], {}]);
        expect("as it is drawn where no such ask was seen, or as the daemon tells it no longer",
            [Afar.heldTold({ held: told.held, hushed: {} }, [], rose, ends).lines,
                Afar.heldTold({ held: told.held, hushed }, [], none, []).lines],
            [[risen], [`${named}, held back while that session's ask stood, left the to-do daemon's`
                + " list undrawn"]]);
        expect("a key that is its session's own words is never said",
            Afar.heldTold({ held: {}, hushed: {} },
                servedOf([record("ends-unfinished-a b", {})]), none, []).lines,
            ["a to-do whose key is no plain name of the session KTT752, an end left unfinished,"
                + " is held back from For You while that session's ask stands there"]);

        // A done its session turned back (modules/to-do's acts/turned.rs)
        // holds no longer: its row waits again under it, saying so, and
        // the daemon is asked nothing for it until he answers again.
        const mark = { at: "2026-12-17T04:10:00.000Z", last: "2026-12-17T04:30:00.000Z",
            why: "nothing here waits for it", times: 2 };
        const turned = servedOf([record("sign", {}, { turnedBack: mark })])[0];
        const backs = lists => lists.now.concat(lists.later).map(one => one.back);
        expect("the record's mark is read: when it was first and last turned back, why and how"
            + " often",
            [turned.far.turned, item.far.turned,
                servedOf([record("sign", {}, { turnedBack: { last: "soon" } })])[0].far.turned],
            [{ at: at + 10 * 60 * 1000, last: at + 30 * 60 * 1000, why: mark.why, times: 2 },
                null, null]);
        expect("a mark whose first turning back can't be read still serves its row, naming none",
            servedOf([record("sign", {}, { turnedBack: { at: "once", last: mark.last } })])[0]
                .far.turned, { at: null, last: at + 30 * 60 * 1000, why: "", times: 1 });
        expect("a done given before it was turned back holds no longer, and its row waits again",
            [Afar.stands(done[item.far.key], turned),
                ids(Afar.weighed(none, [], [turned], done).now)], [false, ["sign"]]);
        expect("back under his done, saying its session turned it back, why and how often",
            backs(Afar.weighed(none, [], [turned], done)),
            [{ how: "done", at: at, anew: false, changed: [],
                turned: { at: at + 10 * 60 * 1000, why: mark.why, times: 2 } }]);
        expect("the daemon is asked nothing for it, which would send his done again",
            Afar.owed(done, [turned], {}), []);
        const since = Afar.worded({}, turned, "done", at + 31 * 60 * 1000);
        expect("a done given since stands, is asked of the daemon, and its row is away",
            [Afar.stands(since[item.far.key], turned), Afar.weighed(none, [], [turned], since),
                Afar.owed(since, [turned], {}).map(one => one.how)], [true, none, ["done"]]);
        expect("a put-off stands whenever it was given: only a done is turned back",
            [Afar.stands(put[item.far.key], turned),
                backs(Afar.weighed(none, [], [turned], put))], [true, [null]]);

        // His done as the daemon's record alone says it stands, for
        // History (modules/to-do's acts.rs and acts/turned.rs): owed
        // while it hasn't reached its session, whose to-do the daemon
        // tells as waiting again; handed while that session has said
        // nothing of it; and neither once it has. The row stays away
        // through all three, by no clock (DM2UB0, 2026-12-18).
        const gave = "2026-12-17T04:00:00.000Z";
        const answered = more => servedOf([record("sign", {}, more)])[0];
        const owes = answered({ state: "now", owed: { since: gave, machine: "cloud-1" } });
        const his = { said: "done", at: at + 1000 };
        expect("where his done stands is read from the record, and when he gave it",
            [owes, answered({ state: "done", joel: his, awaiting: { since: gave } }),
                answered({ state: "done", joel: his })].map(one => one.far.answered),
            [{ at: at, stands: "owed" }, { at: at + 1000, stands: "handed" },
                { at: at + 1000, stands: "" }]);
        expect("a record that says no done of his, or one given at no time it can read, none",
            [item, answered({ state: "done" }), answered({ state: "now", owed: { since: "once" } }),
                answered({ state: "now", joel: his, awaiting: { since: gave } })]
                .map(one => one.far.answered), [null, null, null, null]);
        expect("one owed is his done still: its row is away whatever is kept here of his word,"
            + " and the daemon, which sends it by itself, is asked nothing for it",
            [owes.far.done, Afar.weighed(none, [], [owes], {}),
                Afar.weighed(none, [], [owes], done), Afar.owed(done, [owes], {})],
            [true, none, none, []]);
        // One whose session has ended is told done though his done
        // reached nobody: its record says it rests, or is owed the
        // session that has its hypha loaded (acts/passed.rs).
        const rests = { since: gave };
        expect("a done that rests is read as resting, and one owed the hypha's holder as owed",
            [answered({ state: "done", joel: his, resting: rests }),
                answered({ state: "done", joel: his, resting: rests, awaiting: rests }),
                answered({ state: "done", joel: his, owed: rests }),
                answered({ state: "done", joel: his, resting: { since: "once" } })]
                .map(one => [one.far.answered.stands, one.far.done]),
            [["resting", true], ["resting", true], ["owed", true], ["", true]]);

        // A check its own session runs is a check in words, as the
        // daemon's own words say it (modules/to-do's worded.rs).
        expect("a far to-do waiting on its session's check waits on a check",
            [Waiting.waitsFor({ readyWhen: { by: "session" } }),
                Waiting.doneBy({ doneWhen: { by: "session" } })],
            [{ check: true }, { check: true }]);
        expect("and is watched only while its session runs",
            [Waiting.watched(item, {}), Waiting.watched(item, { KTT752: true })],
            [false, true]);

        said();
        Qt.exit(failures.length === 0 ? 0 : 1);
    }
}

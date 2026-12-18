// What Joel's clear on a to-do does to what waits on him, run in Qt's own
// JavaScript engine, the one the shell runs it in. The
// `needs-you-is-true` check copies WaitingCleared.js beside this file
// with the Waiting.js and WaitingAfar.js that weigh by it,
// launcher/NeedsYou.js, whose note says why a row is back, and
// tests/lib/Expect.js, and runs `qml -platform offscreen
// waiting-cleared.qml`. Each to-do is as mesh_wait writes one, or as
// far-record.js beside this file gives one a session on another machine
// says, and each word of his as the to-do daemon keeps or tells it
// (modules/to-do's acts/clear.rs).
import QtQuick
import "Waiting.js" as Waiting
import "WaitingAfar.js" as Afar
import "WaitingCleared.js" as Cleared
import "WaitingWord.js" as Word
import "NeedsYou.js" as NeedsYou
import "far-record.js" as FarRecord
import "Expect.js" as Expect

QtObject {
    // Each case holds, or the first that doesn't fails the test.
    Component.onCompleted: Expect.run(run)

    // When Joel cleared one, and an hour.
    readonly property real at: Date.parse("2026-12-18T14:02:00Z")
    readonly property real hour: 3600 * 1000

    // One to-do of the folder's, as mesh_wait writes it: `more` laid over
    // what it says.
    function folder(more) {
        return Object.assign({ v: 2, id: "cable", quest: "QEST-20261101-AAAAAA",
            title: "Swap the cable", why: "Only he can.", minutes: 2, ready: true,
            steps: ["Unplug it", "Plug the new one in"], raisedAt: "2026-12-16T18:00:00.000Z",
            doneWhen: { by: "person" } }, more);
    }
    // One of a session on another machine, as the daemon's record says
    // it, `more` laid over its record, and as the shell reads it.
    function record(id, more) {
        return FarRecord.record("QEST-20261215-KTT752", id, {}, more);
    }
    function served(records) {
        const held = {};
        for (const one of records)
            held[one.key] = one;
        return Afar.served(held);
    }
    // The clear the daemon gives a record, and the taking back of one.
    function clearAsk(id, act) {
        return { ask: { ask: "act", act, item: `QEST-20261215-KTT752:${id}` } };
    }
    // What he settled once he cleared `item` at `when`, as the daemon
    // writes it and as his press is laid.
    function clearedOn(item, when) {
        return Waiting.settle({ done: { other: 5 }, notNow: {} }, item, "clear", when);
    }
    function titles(list) {
        return list.map(one => one.title);
    }
    function weigh(items, settled) {
        const weighed = Waiting.sorted(items, {}, settled, { items: {} });
        return [titles(weighed.now), titles(weighed.later)];
    }

    function run() {
        const cable = folder({});
        const id = Waiting.identity(cable);
        const cleared = clearedOn(cable, at);

        // The folder's: the word is kept beside his other words, and the
        // to-do is in no list of his while it asks what it asked.
        Expect.same("a clear is kept under its own key, his other words left as they were",
            [Object.keys(cleared).sort(), cleared.done, cleared.cleared[id].at],
            [["cleared", "done", "doneOn", "notNow"], { other: 5 }, at]);
        Expect.same("one he cleared waits on him in no list, now or later",
            [weigh([cable], {}), weigh([cable], cleared)],
            [[["Swap the cable"], []], [[], []]]);
        Expect.same("asked anew the same, it stays cleared",
            weigh([folder({ raisedAt: "2026-12-18T20:00:00.000Z" })], cleared), [[], []]);
        const retitled = folder({ title: "Swap both cables" });
        const back = Waiting.sorted([retitled], {}, cleared, { items: {} }).now[0]?.back ?? null;
        Expect.same("asking otherwise, it waits again and says what changed since his clear",
            [back, NeedsYou.backWhy(back, { backChangedCleared:
                "{changed} changed since you cleared it", askTitle: "its title" })],
            [{ how: "clear", at, anew: false, changed: ["title"] },
                "its title changed since you cleared it"]);
        Expect.same("a clear whose asking can't be read says so",
            NeedsYou.backWhy({ how: "clear", at, anew: false, changed: [] },
                { backUnreadCleared: "what it asked when you cleared it can't be read" }),
            "what it asked when you cleared it can't be read");
        const putAfter = Waiting.settle(cleared, cable, "notNow", at + hour);
        const putBefore = clearedOn(cable, at + hour);
        putBefore.notNow = Waiting.settle({}, cable, "notNow", at).notNow;
        Expect.same("of a clear and a put-off the later is his word, and a done is over both",
            [weigh([cable], putAfter), weigh([cable], putBefore),
                weigh([cable], Object.assign({}, cleared, { done: { [id]: at - hour } }))],
            [[[], ["Swap the cable"]], [[], []], [[], []]]);
        Expect.same("History lists the folder's he cleared, with when, and no other",
            [Waiting.clearedOf([cable, folder({ id: "other" })], cleared)
                .map(one => [one.item.id, one.resolved]),
                Waiting.clearedOf([retitled], cleared), Waiting.clearedOf([cable], putAfter)],
            [[["cable", at]], [], []]);
        Expect.same("his word on it is told as standing, at the moment of the clear",
            [Waiting.wordNow([cable], cleared)[id], Waiting.wordNow([retitled], cleared)[id]],
            [{ at, stands: true }, { at, stands: false }]);

        // One a session on another machine says: the daemon tells the
        // clear on its record, and gives the ask for each act.
        const waits = record("sign", { clear: clearAsk("sign", "clear") });
        const gone = record("sign", { state: "cleared", back: clearAsk("sign", "clearBack"),
            joel: { said: "cleared", at, current: true } });
        const anew = record("sign", { clear: clearAsk("sign", "clear"),
            joel: { said: "cleared", at, current: false, changed: ["steps"] } });
        const putOff = record("sign", { back: { ask: { ask: "act", act: "notNowBack" } } });
        Expect.same("a far one carries the ask that clears it, and the one that takes a clear back",
            [served([waits])[0].far.clears, served([gone])[0].far.clears,
                served([putOff])[0].far.clears, served([record("sign", {})])[0].far.clears],
            [{ clear: clearAsk("sign", "clear").ask, back: null },
                { clear: null, back: clearAsk("sign", "clearBack").ask },
                { clear: null, back: null }, { clear: null, back: null }]);
        const weighedFar = records => {
            const weighed = Afar.weighed({ now: [], later: [] }, [], served(records), {});
            return [weighed.now.map(one => [one.id, one.back ?? null]),
                weighed.later.map(one => one.id)];
        };
        Expect.same("one the daemon tells cleared waits in no list, and one that asks otherwise"
            + " since waits again, saying what changed",
            [weighedFar([waits]), weighedFar([gone]), weighedFar([anew])],
            [[[["sign", null]], []], [[], []],
                [[["sign", { how: "clear", at, anew: false, changed: ["steps"] }]], []]]);
        const farGone = served([gone])[0];
        const word = { how: "notNow", at: at + hour };
        Expect.same("History lists a far one cleared, and none he put off since",
            [Cleared.clearedAfar([farGone, served([anew])[0]], () => null)
                .map(one => [one.item.id, one.resolved]),
                Cleared.clearedAfar([farGone], () => word)], [[["sign", at]], []]);

        // His press shows before the daemon answers, and is let go once
        // the daemon's telling bears it out, or it refuses.
        const name = Cleared.named(cable, id);
        const farName = Cleared.named(served([waits])[0], "");
        Expect.same("a far one's press is named apart from the folder's of the same key",
            [name, farName], [id, "far:QEST-20261215-KTT752:sign"]);
        const lay = (was, item, when) => Waiting.settle(was, item, "clear", when);
        const pressed = Cleared.pressed({}, name, "clear", { at, item: cable });
        Expect.same("a clear pressed leaves the list at once, and nothing he settled is changed",
            [weigh([cable], Cleared.laid({}, pressed, lay)), Cleared.laid({}, {}, lay)],
            [[[], []], {}]);
        const takenBack = Cleared.pressed(pressed, name, "back", { at: at + 1, item: cable });
        Expect.same("a clear taken back shows it again at once, over what the daemon kept",
            weigh([cable], Cleared.laid(cleared, takenBack, lay)), [["Swap the cable"], []]);
        const farPressed = Cleared.pressed({}, farName, "clear",
            { at, item: served([waits])[0] });
        const farLaid = Cleared.laidAfar(served([waits]), farPressed);
        Expect.same("a far one pressed is laid cleared, and taken back cleared no longer",
            [Cleared.hides(farLaid[0], null), Cleared.laidAfar(served([gone]),
                Cleared.pressed({}, farName, "back", { at, item: farGone }))[0].far.cleared,
                Cleared.laidAfar(served([waits]), {}) === Cleared.laidAfar(served([waits]), {})],
            [true, null, false]);
        const kept = Cleared.kept(pressed, name, at);
        Expect.same("a press is let go only once the daemon kept it and tells it so",
            [Cleared.borne(pressed, cleared, []) === pressed,
                Object.keys(Cleared.borne(kept, {}, [])),
                Object.keys(Cleared.borne(kept, cleared, [])),
                Object.keys(Cleared.borne(Cleared.kept(takenBack, name, at + 1), cleared, [])),
                Object.keys(Cleared.borne(Cleared.kept(takenBack, name, at + 1), {}, []))],
            [true, [name], [], [name], []]);
        Expect.same("a far press is borne out by its record, or by its to-do told no longer",
            [Object.keys(Cleared.borne(Cleared.kept(farPressed, farName, at), {},
                served([waits]))),
                Object.keys(Cleared.borne(Cleared.kept(farPressed, farName, at), {},
                    served([gone]))),
                Object.keys(Cleared.borne(Cleared.kept(farPressed, farName, at), {}, []))],
            [[farName], [], []]);
        Expect.same("a press the daemon refused is let go, one pressed since is not",
            [Cleared.answered(pressed, name, at), Object.keys(Cleared.answered(takenBack, name,
                at)), Cleared.kept(takenBack, name, at) === takenBack],
            [{}, [name], true]);

        // What is said of a press the daemon didn't keep, and to whom the
        // daemon tells a clear.
        const said = { clearChanged: "changed", clearUnkept: "unkept", clearKeptOn: "kept on" };
        Expect.same("the foot says which refusal it was, by its code",
            [Cleared.refusedSaid("clear", "changed", said),
                Cleared.refusedSaid("clear", "unknown-item", said),
                Cleared.refusedSaid("clear", "no-clear", said),
                Cleared.refusedSaid("clear", "", said), Cleared.refusedSaid("back", "", said)],
            ["changed", "changed", "unkept", "unkept", "kept on"]);
        const toDo = Word.named(id, "this machine's folder");
        Expect.same("the journal is told which to-do, the daemon's code and what stands",
            [Cleared.refusedLine("clear", toDo, "changed"), Cleared.refusedLine("back", toDo, "")],
            [`the to-do daemon didn't keep the person's clear on ${toDo} (changed), so its row`
                + " stands again",
                `the to-do daemon didn't take back the person's clear on ${toDo} (no answer), so`
                    + " it stays cleared"]);
        Expect.same("a to-do back under his clear is told as one, and is silent as a put-off is",
            [Word.wordSaid("clear"), Word.letter({ back: { how: "clear", at, anew: false,
                changed: ["title"] } }, at + hour)], ["clear", "b"]);
    }
}

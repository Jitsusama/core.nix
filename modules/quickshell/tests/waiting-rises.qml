// When a to-do's notice is given, run in Qt's own JavaScript engine, the
// one the shell runs it in: as its row rises on Joel's list, once, and
// at no other time, by one rule for a to-do the folder holds and one a
// session on another machine says (DM2UB0, 2026-12-18). The
// `needs-you-is-true` check copies WaitingRises.js beside this file with
// the Waiting.js, WaitingAfar.js and WaitingWord.js it weighs by, and
// tests/lib/Expect.js, and runs `qml -platform offscreen
// waiting-rises.qml`. Each to-do is as mesh_wait writes one, or as
// far-record.js beside this file gives one a session on another machine
// says.
import QtQuick
import "Waiting.js" as Waiting
import "WaitingAfar.js" as Afar
import "WaitingRises.js" as Rises
import "far-record.js" as FarRecord
import "Expect.js" as Expect

QtObject {
    // Each case holds, or the first that doesn't fails the test.
    Component.onCompleted: Expect.run(run)

    // When the first weighing is made, and a second after it.
    readonly property real at: Date.parse("2026-12-18T10:00:00Z")
    readonly property real second: 1000

    // One to-do of the folder's, as mesh_wait writes it: `more` laid over
    // what it says.
    function folder(more) {
        return Object.assign({ v: 2, id: "cable", quest: "QEST-20261101-AAAAAA",
            title: "Swap the cable", why: "Only he can.", minutes: 2, ready: true,
            steps: ["Unplug it", "Plug the new one in"], raisedAt: "2026-12-16T18:00:00.000Z",
            doneWhen: { by: "person" } }, more);
    }
    // One a session on another machine says, as For You draws it.
    function far(id, more) {
        const record = FarRecord.record("QEST-20261215-KTT752", id, more ?? {});
        return Afar.served({ [record.key]: record })[0];
    }
    function key(item) {
        return Waiting.identity(item);
    }
    // What is weighed: he can do `now` now, with `more` laid over a
    // hearing where every one drawn is told, both sources whole, no bell
    // owed, and his words on the far ones read.
    function heard(now, noticed, more) {
        const told = { home: {}, afar: {} };
        for (const item of now.concat(more?.later ?? []))
            told[item.far === undefined ? "home" : "afar"][key(item)] = true;
        return Object.assign({ lists: { now, later: more?.later ?? [] }, noticed, told,
            whole: { home: true, afar: true }, owed: {}, first: false, farRead: true,
            hushed: {}, at }, more?.over ?? {});
    }
    // What a weighing said, as a case reads it: the ids given a notice,
    // the keys remembered, and the journal's lines.
    function read(said) {
        return [said.give.map(item => item.id), Object.keys(said.noticed).sort(), said.lines];
    }

    function run() {
        const expect = Expect.same;
        const cable = folder({});
        const cableName = "a to-do QEST-20261101-AAAAAA:cable of this machine's folder";
        const sign = far("sign");
        const signName = "a to-do QEST-20261215-KTT752:sign of the session KTT752";
        const nothing = { home: {}, afar: {} };

        // A row rises as its key enters what he is told: its notice is
        // given then, the folder's and a far one alike.
        const rose = Rises.weighed(null, heard([cable, sign], {}));
        expect("a row new on his list is given its notice, and the journal is told",
            read(rose), [["cable", "sign"], [key(cable), key(sign)],
                [`a notice was given for ${cableName}, new on the person's list`,
                    `a notice was given for ${signName}, new on the person's list`]]);
        expect("what is remembered says when", rose.noticed[key(cable)], at);

        // Remembered, it rings no more while it is told: a start of the
        // shell, the list told again, a later raising.
        const began = Rises.weighed(null, heard([cable, sign], rose.noticed));
        expect("one remembered as a run begins stood before it, and nothing is said of it",
            [read(began), began.noticed === rose.noticed],
            [[[], [key(cable), key(sign)], []], true]);
        const again = Rises.weighed(rose.stood, heard([cable, sign], rose.noticed));
        expect("told again as it was, it says nothing", read(again),
            [[], [key(cable), key(sign)], []]);
        const resaid = [folder({ raisedAt: "2026-12-18T11:00:00.000Z" }),
            far("sign", { raisedAt: "2026-12-18T11:00:00.000Z", said: 4 })];
        const saidAgain = Rises.weighed(rose.stood, heard(resaid, rose.noticed,
            { over: { at: at + 90 * second } }));
        expect("said again while its row stands, it rings nothing, a far one too, whenever"
            + " its session says it raised it, and the journal is told once",
            [read(saidAgain), read(Rises.weighed(saidAgain.stood, heard(resaid, rose.noticed)))],
            [[[], [key(cable), key(sign)],
                [`no notice was given for ${cableName}, said again while its row stands, its`
                    + " notice given 90.0 s before",
                    `no notice was given for ${signName}, said again while its row stands, its`
                        + " notice given 90.0 s before"]],
                [[], [key(cable), key(sign)], []]]);

        // Told no longer, it is forgotten as that is heard, whole, and
        // is a new row should it rise again, in whatever telling.
        const left = Rises.weighed(rose.stood, heard([sign], rose.noticed));
        expect("one told no longer is forgotten", read(left), [[], [key(sign)], []]);
        const back = Rises.weighed(left.stood, heard([cable, sign], left.noticed));
        expect("and rising again in a later telling it is a new row, and rings",
            read(back), [["cable"], [key(cable), key(sign)],
                [`a notice was given for ${cableName}, new on the person's list`]]);
        const unread = Rises.weighed(rose.stood, heard([sign], rose.noticed,
            { over: { whole: { home: false, afar: true } } }));
        expect("one whose source isn't heard whole is unread, not gone, and stays remembered,"
            + " so drawn again it rings nothing, and the journal is told it had its notice",
            [read(unread), read(Rises.weighed(unread.stood, heard([cable, sign],
                unread.noticed, { over: { at: at + 3 * second } })))],
            [[[], [key(cable), key(sign)], []], [[], [key(cable), key(sign)],
                [`no notice was given for ${cableName}, its row had its notice 3.0 s before`]]]);
        const farLeft = Rises.weighed(rose.stood, heard([cable], rose.noticed,
            { over: { whole: { home: false, afar: true } } }));
        expect("a far one told no longer is forgotten though the folder isn't heard whole",
            read(farLeft), [[], [key(cable)], []]);
        const unknown = Rises.weighed(null, Object.assign(heard([], rose.noticed),
            { told: nothing, whole: { home: true, afar: false } }));
        expect("one never seen told in this run may be either's, and waits for both",
            [read(unknown), read(Rises.weighed(unknown.stood, Object.assign(
                heard([], rose.noticed), { told: nothing })))],
            [[[], [key(cable), key(sign)], []], [[], [], []]]);

        // One its session took back, and one of its hypha that rises in
        // that very telling asking the same, are one row renamed.
        const wire = folder({ id: "wire", why: "Said another way.", minutes: 9 });
        const wireName = "a to-do QEST-20261101-AAAAAA:wire of this machine's folder";
        const renamed = Rises.weighed(rose.stood, heard([wire, sign], rose.noticed));
        expect("one row renamed rings nothing, and the journal is told what it was",
            read(renamed), [[], [key(wire), key(sign)],
                [`no notice was given for ${wireName}, one row renamed: it took the place of`
                    + ` ${cableName} and asks the same`]]);
        const other = [folder({ id: "wire", steps: ["Call first"] }),
            folder({ id: "wire", quest: "QEST-20261101-BBBBBB" })];
        expect("asking otherwise, or of another hypha, what takes its place is new, and rings",
            other.map(one => read(Rises.weighed(rose.stood, heard([one, sign],
                rose.noticed)))[0]), [["wire"], ["wire"]]);
        expect("one that rises a telling after the other left is new, and rings",
            read(Rises.weighed(left.stood, heard([wire, sign], left.noticed)))[0], ["wire"]);
        const twins = [wire, folder({ id: "plug" })];
        expect("of two that rise asking what one that left asked, one is it renamed and the"
            + " other is new", read(Rises.weighed(rose.stood, heard(twins.concat([sign]),
                rose.noticed)))[0], ["plug"]);
        const waited = Rises.weighed(null, heard([sign], {}, { later: [cable] }));
        expect("one drawn that never had a notice, as one not ready yet, lends none to what"
            + " takes its place", read(Rises.weighed(waited.stood, heard([wire, sign],
                waited.noticed)))[0], ["wire"]);

        // One that rises to what he can do now a second time, remembered,
        // had its notice.
        const put = Rises.weighed(rose.stood, heard([sign], rose.noticed, { later: [cable] }));
        const ready = Rises.weighed(put.stood, heard([cable, sign], put.noticed,
            { over: { at: at + 12 * second } }));
        expect("one he can do now again, having had its notice, rings nothing, told once",
            [read(put), read(ready), read(Rises.weighed(ready.stood, heard([cable, sign],
                ready.noticed)))[2]],
            [[[], [key(cable), key(sign)], []],
                [[], [key(cable), key(sign)],
                    [`no notice was given for ${cableName}, its row had its notice 12.0 s`
                        + " before"]], []]);
        // An end hold seen held back for an ask of its session's that he
        // has had is remembered as said, and rises with no notice.
        const hushed = { [key(sign)]: sign.raisedAt };
        const held = Rises.weighed(rose.stood, heard([cable], rose.noticed,
            { over: { told: { home: { [key(cable)]: true }, afar: { [key(sign)]: true } } } }));
        expect("an end hold that rises after its session's ask, which he has had, rings"
            + " nothing, and the journal is told whose notice it had",
            read(Rises.weighed(held.stood, heard([cable, sign], held.noticed,
                { over: { hushed } }))),
            [[], [key(cable), key(sign)],
                [`no notice was given for ${signName}: it is that session's ask, and the ask's`
                    + " notice, which the person has had, was its one"]]);

        // One back under his word rings only where a bell is owed that
        // return, and the journal is told which return it is.
        const returned = folder({ back: { how: "done", at, anew: true, changed: [] } });
        const owed = Rises.weighed(rose.stood, heard([returned, sign], rose.noticed,
            { over: { owed: { [key(cable)]: "a" } } }));
        expect("one back under his word that is owed a bell is given it, and that bell is paid",
            [read(owed), owed.rung], [[["cable"], [key(cable), key(sign)],
                [`a notice was given for ${cableName}, back under the person's done (a)`]],
                [key(cable)]]);
        const silent = folder({ back: { how: "notNow", at, anew: false, changed: ["steps"] } });
        expect("one back that is owed none, as one whose ask changed under his put-off, rings"
            + " nothing", read(Rises.weighed(rose.stood, heard([silent, sign], rose.noticed))),
            [[], [key(cable), key(sign)], []]);

        // Those standing the first time the daemon's are ever heard ring
        // nothing, and none of them is weighed before his words are read.
        const first = Rises.weighed(null, heard([cable, sign], {}, { over: { first: true } }));
        expect("a far one standing at the first hearing ever is remembered with no notice, and"
            + " counted; the folder's rings", [read(first), first.hushedFirst],
            [[["cable"], [key(cable), key(sign)],
                [`a notice was given for ${cableName}, new on the person's list`]], 1]);
        expect("a far one isn't weighed before his words on them are read",
            read(Rises.weighed(null, heard([sign], {}, { over: { farRead: false } }))),
            [[], [], []]);
    }
}

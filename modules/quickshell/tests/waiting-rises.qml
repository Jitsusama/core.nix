// When a to-do's notice is given, run in Qt's own JavaScript engine, the
// one the shell runs it in: as its row rises on Joel's list, once, and
// at no other time, by one rule for a to-do the folder holds and one a
// session on another machine says (DM2UB0, 2026-12-18). The
// `needs-you-is-true` check copies WaitingRises.js beside this file with
// the Waiting.js, WaitingAfar.js, WaitingAsked.js and WaitingWord.js it
// weighs by, and
// tests/lib/Expect.js, and runs `qml -platform offscreen
// waiting-rises.qml`. Each to-do is as mesh_wait writes one, or as
// far-record.js beside this file gives one a session on another machine
// says.
import QtQuick
import "Waiting.js" as Waiting
import "WaitingAfar.js" as Afar
import "WaitingRises.js" as Rises
import "WaitingWord.js" as Word
import "far-record.js" as FarRecord
import "folder-to-do.js" as FolderToDo
import "Expect.js" as Expect

QtObject {
    // Each case holds, or the first that doesn't fails the test.
    Component.onCompleted: Expect.run(run)

    // When the first weighing is made, and a second after it.
    readonly property real at: Date.parse("2026-12-18T10:00:00Z")
    readonly property real second: 1000

    // One to-do of the folder's, as mesh_wait writes it: `more` laid over
    // what it says.
    readonly property var folder: FolderToDo.said
    // One a session on another machine says, as For You draws it.
    function far(id, more, quest) {
        const record = FarRecord.record(quest ?? "QEST-20261215-KTT752", id, more ?? {});
        return Afar.served({ [record.key]: record })[0];
    }
    function key(item) {
        return Waiting.identity(item);
    }
    // What is weighed: he can do `now` now, with `more` laid over a
    // hearing where every one drawn is told, both sources whole, at the
    // withdrawing moment's end, no bell owed, his words on the far ones
    // read and the sessions' wants heard; `more.as` is what each row is
    // remembered to have asked him to do, nothing where it isn't given.
    function heard(now, noticed, more) {
        const told = { home: {}, afar: {} };
        for (const item of now.concat(more?.later ?? []))
            told[item.far === undefined ? "home" : "afar"][key(item)] = true;
        return Object.assign({ lists: { now, later: more?.later ?? [] }, noticed, told,
            noticedAs: more?.as ?? {}, whole: { home: true, afar: true }, forget: true,
            owed: {}, first: false, farRead: true, wants: true, hushed: {}, at }, more?.over ?? {});
    }
    // The keys whose notice the end of the withdrawing moment a weighing
    // was lets stand, in order.
    function stands(said) {
        return Object.keys(said.stood.ends.stands).sort();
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
        const late = Rises.weighed(null, heard([cable], rose.noticed,
            { over: { whole: { home: true, afar: false } } }));
        expect("nor of a far one drawn as the daemon is first heard, after the folder's were"
            + " weighed: it stood before the run too",
            [read(late), read(Rises.weighed(late.stood, heard([cable, sign], late.noticed)))],
            [[[], [key(cable), key(sign)], []], [[], [key(cable), key(sign)], []]]);
        const signAnew = far("sign", { raisedAt: "2026-12-18T11:00:00.000Z", said: 4 });
        const unwanted = Rises.weighed(null, heard([cable], rose.noticed,
            { over: { told: { home: { [key(cable)]: true }, afar: { [key(sign)]: true } },
                wants: false } }));
        const startAnew = [Rises.weighed(null, heard([cable, signAnew], rose.noticed)),
            Rises.weighed(unwanted.stood, heard([cable, signAnew], unwanted.noticed))];
        expect("nor of one that says a later raising as a run begins, or an end hold drawn"
            + " as the wants are first heard: said again or raised anew can't be told apart,"
            + " and that raising is remembered as weighed",
            startAnew.map(one => [read(one), one.noticed[key(sign)]]),
            [1, 2].map(() => [[[], [key(cable), key(sign)], []],
                Date.parse("2026-12-18T11:00:00.000Z")]));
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
        const both = { home: { [key(cable)]: true }, afar: { [key(sign)]: true } };
        const off = Rises.weighed(saidAgain.stood, heard([resaid[0]], saidAgain.noticed,
            { over: { told: both } }));
        expect("the raising it said again with is remembered as weighed, so its row off his"
            + " list and back saying that raising rings nothing",
            read(Rises.weighed(off.stood, heard(resaid, off.noticed,
                { over: { at: Date.parse("2026-12-18T11:00:05Z") } }))),
            [[], [key(cable), key(sign)],
                [`no notice was given for ${signName}, its row had its notice 5.0 s before`]]);
        const shadow = heard([cable, sign], rose.noticed,
            { later: [folder({ ready: false, raisedAt: "2026-12-18T11:00:00.000Z" })] });
        const shadowed = Rises.weighed(rose.stood, shadow);
        expect("one of the key of a row he can do, that another file says he can't yet, takes"
            + " nothing from that row: it stands, and nothing is said",
            [rose, shadowed].map(one => Rises.weighed(one.stood, shadow))
                .map(one => [read(one), stands(one)]),
            [0, 1].map(() => [[[], [key(cable), key(sign)], []], [key(cable), key(sign)]]));

        // Told no longer, it is forgotten at the second end of the
        // withdrawing moment to find it gone, its source heard whole,
        // and is a new row should it rise after that. Back before, it
        // is the row it was, and its notice stands meanwhile.
        const away = Rises.weighed(rose.stood, heard([sign], rose.noticed,
            { over: { forget: false } }));
        expect("one told no longer is remembered until its notice is withdrawn, so told gone"
            + " and back inside that moment it rings nothing, and the journal is told",
            [read(away), read(Rises.weighed(away.stood, heard([cable, sign], away.noticed,
                { over: { forget: false, at: at + 0.4 * second } })))],
            [[[], [key(cable), key(sign)], []], [[], [key(cable), key(sign)],
                [`no notice was given for ${cableName}, its row had its notice 0.4 s before`]]]);
        const backAnew = Rises.weighed(away.stood, heard(
            [folder({ raisedAt: "2026-12-18T10:00:00.300Z" }), sign], away.noticed,
            { over: { forget: false, at: at + 0.4 * second } }));
        expect("back inside the moment saying a later raising, its row stood all the same: it"
            + " rings nothing, and that raising is remembered as weighed",
            [read(backAnew), backAnew.noticed[key(cable)]], [[[], [key(cable), key(sign)],
                [`no notice was given for ${cableName}, its row had its notice 0.4 s before`]],
                at + 0.3 * second]);
        const marked = Rises.weighed(away.stood, heard([sign], away.noticed));
        const between = Rises.weighed(marked.stood, heard([sign], marked.noticed,
            { over: { forget: false } }));
        const left = Rises.weighed(between.stood, heard([sign], between.noticed));
        expect("the first end of the moment to find it gone keeps it, its notice standing,"
            + " and the second forgets it, whatever is weighed between",
            [read(marked), stands(marked), marked.stood.ends.again, read(between), read(left),
                stands(left), left.stood.ends.again],
            [[[], [key(cable), key(sign)], []], [key(cable), key(sign)], true,
                [[], [key(cable), key(sign)], []], [[], [key(sign)], []], [key(sign)], false]);
        expect("the folder's own is forgotten though the daemon isn't heard whole then: it"
            + " is remembered as the folder's",
            read(Rises.weighed(marked.stood, heard([sign], marked.noticed,
                { over: { whole: { home: true, afar: false } } })))[1], [key(sign)]);
        const back = Rises.weighed(left.stood, heard([cable, sign], left.noticed));
        expect("and rising again after it, it is a new row, and rings",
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
        const unheard = { over: { whole: { home: false, afar: true } } };
        const farMarked = Rises.weighed(rose.stood, heard([cable], rose.noticed, unheard));
        expect("a far one told no longer is forgotten though the folder isn't heard whole",
            read(Rises.weighed(farMarked.stood, heard([cable], farMarked.noticed, unheard))),
            [[], [key(cable)], []]);
        const unknown = Rises.weighed(null, Object.assign(heard([], rose.noticed),
            { told: nothing, whole: { home: true, afar: false } }));
        const known = Rises.weighed(unknown.stood, Object.assign(heard([], rose.noticed),
            { told: nothing }));
        expect("one never seen told in this run may be either's, and waits for both",
            [read(unknown), read(known), read(Rises.weighed(known.stood, Object.assign(
                heard([], rose.noticed), { told: nothing })))],
            [[[], [key(cable), key(sign)], []], [[], [key(cable), key(sign)], []],
                [[], [], []]]);

        // One its session took back, and one of its hypha that rises in
        // that very telling asking the same, are one row renamed.
        const wire = folder({ id: "wire", why: "Said another way.", minutes: 9 });
        const wireName = "a to-do QEST-20261101-AAAAAA:wire of this machine's folder";
        const renamed = Rises.weighed(rose.stood, heard([wire, sign], rose.noticed,
            { over: { at: at + 4 * second } }));
        expect("one row renamed rings nothing, and the journal is told what it was",
            read(renamed), [[], [key(wire), key(sign)],
                [`no notice was given for ${wireName}, one row renamed: it took the place of`
                    + ` ${cableName} and asks the same`]]);
        const plug = folder({ id: "plug" });
        const unreadied = Rises.weighed(renamed.stood, heard([sign], renamed.noticed,
            { later: [wire] }));
        expect("it is remembered as said when the row it was had its notice, and that notice"
            + " stands for it while he can do it, renamed again too, and a moment more",
            [renamed.noticed[key(wire)], stands(renamed),
                stands(Rises.weighed(renamed.stood, heard([plug, sign], renamed.noticed))),
                stands(unreadied), stands(Rises.weighed(unreadied.stood, heard([sign],
                    unreadied.noticed, { later: [wire] })))],
            [at, [key(cable), key(wire), key(sign)],
                [key(cable), key(plug), key(wire), key(sign)],
                [key(cable), key(wire), key(sign)], [key(sign)]]);
        const wireGone = Rises.weighed(renamed.stood, heard([sign], renamed.noticed,
            { over: { forget: false } }));
        const wireBack = Rises.weighed(wireGone.stood, heard([wire, sign], wireGone.noticed));
        expect("told gone for an instant and back, the row renamed keeps that notice still",
            stands(Rises.weighed(wireBack.stood, heard([wire, sign], wireBack.noticed))),
            [key(cable), key(wire), key(sign)]);
        const wireLate = folder({ id: "wire", raisedAt: "2026-12-18T10:00:03.000Z" });
        const renamedLate = Rises.weighed(rose.stood, heard([wireLate, sign], rose.noticed,
            { over: { at: at + 4 * second } }));
        const lateOff = Rises.weighed(renamedLate.stood, heard([sign], renamedLate.noticed,
            { over: { told: { home: { [key(wire)]: true }, afar: { [key(sign)]: true } } } }));
        expect("one renamed that says a raising later than that notice is remembered as said"
            + " then, so off his list and back saying it, it rings nothing",
            [renamedLate.noticed[key(wire)], read(Rises.weighed(lateOff.stood,
                heard([wireLate, sign], lateOff.noticed)))[0]], [at + 3 * second, []]);
        const farWire = far("wire", { title: cable.title, steps: cable.steps }, cable.quest);
        expect("one said by another than said the one that left is no renaming of it, though"
            + " it asks the same of the same hypha, and rings",
            [Word.asksOf(farWire) === Word.asksOf(cable), read(Rises.weighed(rose.stood,
                heard([farWire, sign], rose.noticed)))[0]], [true, ["wire"]]);
        const odd = address => ({ owner: { session: "s-odd", address }, title: "Sign it" });
        const oddRose = Rises.weighed(null, heard([far("sign", odd("no address"))], {}));
        expect("nor is one of another far session, though the journal names both alike",
            [oddRose.lines[0].endsWith("of a session, new on the person's list"),
                read(Rises.weighed(oddRose.stood, heard([far("mark", odd("none either"))],
                    oddRose.noticed)))[0]], [true, ["mark"]]);
        const other = [folder({ id: "wire", steps: ["Call first"] }),
            folder({ id: "wire", quest: "QEST-20261101-BBBBBB" })];
        expect("asking otherwise, or of another hypha, what takes its place is new, and rings",
            other.map(one => read(Rises.weighed(rose.stood, heard([one, sign],
                rose.noticed)))[0]), [["wire"], ["wire"]]);
        expect("one that rises a weighing after the other left, inside the moment, is it"
            + " renamed all the same, and the old key is forgotten with that",
            read(Rises.weighed(away.stood, heard([wire, sign], away.noticed,
                { over: { forget: false } }))), [[], [key(wire), key(sign)],
                [`no notice was given for ${wireName}, one row renamed: it took the place of`
                    + ` ${cableName} and asks the same`]]);
        expect("one that rises after the other was forgotten is new, and rings",
            read(Rises.weighed(left.stood, heard([wire, sign], left.noticed)))[0], ["wire"]);
        const unready = Rises.weighed(rose.stood, heard([sign], rose.noticed,
            { later: [folder({ id: "wire", ready: false })] }));
        expect("one renamed that he can't do yet takes the notice with it, and rings nothing"
            + " as it turns ready",
            [read(unready), read(Rises.weighed(unready.stood, heard([wire, sign],
                unready.noticed, { over: { at: at + 5 * second } })))],
            [[[], [key(wire), key(sign)],
                [`no notice was given for ${wireName}, one row renamed: it took the place of`
                    + ` ${cableName} and asks the same`]],
                [[], [key(wire), key(sign)],
                    [`no notice was given for ${wireName}, its row had its notice 5.0 s`
                        + " before"]]]);
        const twins = [wire, plug];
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
        const putStill = Rises.weighed(put.stood, heard([sign], put.noticed, { later: [cable] }));
        expect("its notice is withdrawn at the second end of the moment to find it one he"
            + " can't do now, and stands where it is back by then",
            [stands(put), put.stood.ends.again, stands(putStill), putStill.stood.ends.again,
                stands(ready)],
            [[key(cable), key(sign)], true, [key(sign)], false, [key(cable), key(sign)]]);
        // One told all along whose row was off his list, as one the
        // daemon found done or held back, rises with no notice saying
        // the raising it said, and with one raised anew meanwhile.
        const held = Rises.weighed(rose.stood, heard([cable], rose.noticed,
            { over: { told: both } }));
        expect("one whose row was off his list while its key was told rings nothing as it"
            + " rises saying the raising it said, and rings raised anew meanwhile",
            [read(Rises.weighed(held.stood, heard([cable, sign], held.noticed,
                { over: { at: at + 7 * second } }))),
                read(Rises.weighed(held.stood, heard([cable, signAnew], held.noticed)))],
            [[[], [key(cable), key(sign)],
                [`no notice was given for ${signName}, its row had its notice 7.0 s before`]],
                [["sign"], [key(cable), key(sign)],
                    [`a notice was given for ${signName}, raised anew while its row was off the`
                        + " person's list"]]]);
        const heldGone = Rises.weighed(held.stood, heard([cable], held.noticed,
            { over: { forget: false } }));
        expect("told no longer for an instant while its row was off his list, it was off his"
            + " list all the same: back raised anew it rings, and saying the raising it said"
            + " it doesn't",
            [signAnew, sign].map(one => read(Rises.weighed(heldGone.stood,
                heard([cable, one], heldGone.noticed)))[0]), [["sign"], []]);
        const waitsAnew = Rises.weighed(held.stood, heard([cable], held.noticed,
            { later: [signAnew], over: { told: both } }));
        const waitsOn = Rises.weighed(waitsAnew.stood, heard([cable], waitsAnew.noticed,
            { later: [signAnew], over: { told: both } }));
        expect("one raised anew off his list that comes back as one he can't do yet rings as"
            + " he can, however long it waits",
            [read(waitsAnew), read(waitsOn), read(Rises.weighed(waitsOn.stood,
                heard([cable, signAnew], waitsOn.noticed)))],
            [[[], [key(cable), key(sign)], []], [[], [key(cable), key(sign)], []],
                [["sign"], [key(cable), key(sign)],
                    [`a notice was given for ${signName}, raised anew while its row was off the`
                        + " person's list"]]]);
        const saidWaiting = Rises.weighed(rose.stood, heard([cable], rose.noticed,
            { later: [signAnew] }));
        const thenOff = Rises.weighed(saidWaiting.stood, heard([cable], saidWaiting.noticed,
            { over: { told: both } }));
        expect("one said again as its row stands under later is owed none, as it can be done"
            + " or as it comes back from off his list saying that raising",
            [saidWaiting, thenOff].map(one => read(Rises.weighed(one.stood,
                heard([cable, signAnew], one.noticed)))[0]), [[], []]);
        const unseen = Rises.weighed(null, heard([cable], rose.noticed, { over: { told: both } }));
        expect("one never seen drawn in this run rings where it says a raising later than its"
            + " notice, and not where it says the one before it",
            [signAnew, sign].map(one => read(Rises.weighed(unseen.stood,
                heard([cable, one], unseen.noticed)))[0]), [["sign"], []]);
        // An end hold seen held back for an ask of its session's that he
        // has had is remembered as said, and rises with no notice.
        const hushed = { [key(sign)]: signAnew.raisedAt };
        expect("an end hold that rises after its session's ask, which he has had, rings"
            + " nothing, raised since its notice though it is, and the journal is told whose"
            + " notice it had",
            read(Rises.weighed(held.stood, heard([cable, signAnew], held.noticed,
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
        changed();
    }

    // One never answered that stands and asks him to do otherwise than
    // as its last notice was given rings once for each change, and what
    // changed is kept for its row to say (DM2UB0, 2026-12-18). Its time
    // or deadline alone is no such change.
    function changed() {
        const expect = Expect.same;
        const cable = folder({});
        const id = key(cable);
        const name = "a to-do QEST-20261101-AAAAAA:cable of this machine's folder";
        const line = what => `a notice was given for ${name} that stands unanswered, since`
            + ` what it asks the person to do changed: ${what}`;
        // The weighing after `was`, of what he can do `now`, carrying on
        // what `was` remembered.
        const then = (was, now, more) => Rises.weighed(was.stood, heard(now, was.noticed,
            Object.assign({ as: was.noticedAs }, more)));
        const rose = Rises.weighed(null, heard([cable], {}));
        expect("what a row asks him to do is remembered as its notice is given",
            rose.noticedAs, { [id]: { doing: Word.doingOf(cable) } });

        const steps = folder({ steps: ["Unplug it", "Plug the longer one in"] });
        const rang = then(rose, [steps], { over: { at: at + 90 * second } });
        expect("one never answered whose steps change as its row stands is given a notice,"
            + " the journal is told what changed, and that is kept for its row",
            [read(rang), rang.noticedAs[id], rang.noticed[id]],
            [[["cable"], [id], [line("its steps")]],
                { doing: Word.doingOf(steps), changed: ["steps"], at: at + 90 * second },
                at + 90 * second]);
        const still = then(rang, [steps]);
        expect("told again as it is, it rings nothing more, and what is kept is as it was",
            [read(still), still.noticedAs === rang.noticedAs], [[[], [id], []], true]);
        const both = folder({ title: "Swap the long cable", steps: steps.steps,
            doneWhen: { check: "true" } });
        const more = then(still, [both], { over: { at: at + 120 * second } });
        expect("a change after it rings again, the journal is told that change, and what"
            + " changed adds up for its row",
            [read(more), more.noticedAs[id].changed, more.noticedAs[id].at],
            [[["cable"], [id], [line("its title, how it is known done")]],
                ["steps", "title", "done"], at + 120 * second]);
        const timed = then(rose, [folder({ at: "2026-12-19T09:00:00.000Z",
            deadline: "2026-12-20T09:00:00.000Z" })]);
        expect("its time or its deadline alone moving rings nothing, and nothing kept moves",
            [read(timed), timed.noticedAs === rose.noticedAs], [[[], [id], []], true]);
        const resaid = folder({ steps: steps.steps, raisedAt: "2026-12-18T11:00:00.000Z" });
        expect("said again with other steps, it has that one notice, and no line says none"
            + " was given", read(then(rose, [resaid])),
            [["cable"], [id], [line("its steps")]]);

        // What a row asked is kept across a start of the shell, and one
        // remembered from before it was kept takes it as it stands.
        expect("one that changed while the shell wasn't running rings as the run begins",
            read(Rises.weighed(null, heard([steps], rose.noticed, { as: rose.noticedAs }))),
            [["cable"], [id], [line("its steps")]]);
        const old = Rises.weighed(rose.stood, heard([steps], rose.noticed));
        expect("one remembered with nothing kept of what it asked takes that as it stands,"
            + " silently, and rings at its next change",
            [read(old), old.noticedAs, read(then(old, [both]))[0]],
            [[[], [id], []], { [id]: { doing: Word.doingOf(steps) } }, ["cable"]]);

        // One he can't do yet, one back under his word, one renamed and
        // one forgotten.
        const later = then(rose, [], { later: [steps] });
        expect("one that changes while he can't do it says nothing until he can, and rings"
            + " then", [read(later), later.noticedAs === rose.noticedAs,
                read(then(later, [steps]))],
            [[[], [id], []], true, [["cable"], [id], [line("its steps")]]]);
        const back = more => folder(Object.assign({ steps: steps.steps,
            back: { how: "notNow", at, anew: false, changed: ["steps"] } }, more));
        const retitled = back({ title: "Swap it" });
        const answered = then(rang, [back({})]);
        expect("one back under his word is that return's to ring: what had changed is let"
            + " go, and what is kept follows it silently",
            [read(answered), answered.noticedAs, read(then(rose, [retitled])),
                then(rose, [retitled]).noticedAs],
            [[[], [id], []], { [id]: { doing: Word.doingOf(steps) } },
                [[], [id], []], { [id]: { doing: Word.doingOf(retitled) } }]);
        const wire = folder({ id: "wire", steps: steps.steps });
        expect("one row renamed takes what is kept with it",
            then(rang, [wire]).noticedAs, { [key(wire)]: rang.noticedAs[id] });
        expect("and what is kept is forgotten as its row is",
            then(then(rang, []), []).noticedAs, {});

        // One said on another machine, by the same rule, and one that
        // stood the first time the daemon's were ever heard.
        const sign = far("sign");
        const signed = far("sign", { steps: ["Open it", "Sign it"], said: 4 });
        const heardFirst = { over: { first: true } };
        expect("a far one's steps changing rings alike, and so does one that stood at the"
            + " first hearing ever, which had rung nothing",
            [Rises.weighed(null, heard([sign], {})),
                Rises.weighed(null, heard([sign], {}, heardFirst))]
                .map(one => read(then(one, [signed]))[0]), [["sign"], ["sign"]]);
    }
}

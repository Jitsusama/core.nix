// What is told and rung as a to-do Joel answered waits again, run in Qt's
// own JavaScript engine, the one the shell runs it in. The
// `needs-you-is-true` check copies WaitingWord.js beside this file with
// the WaitingTurned.js it counts turnings by, the Waiting.js and
// WaitingAfar.js that weigh by it,
// launcher/NeedsYou.js, whose note says why a row is back, and
// tests/lib/Expect.js, and runs `qml -platform offscreen
// waiting-word.qml`. Each to-do is as mesh_wait
// writes one, or as far-record.js beside this file gives one a session
// on another machine says.
import QtQuick
import "Waiting.js" as Waiting
import "WaitingAfar.js" as Afar
import "WaitingWord.js" as Word
import "NeedsYou.js" as NeedsYou
import "far-record.js" as FarRecord
import "folder-to-do.js" as FolderToDo
import "Expect.js" as Expect

QtObject {
    // Each case holds, or the first that doesn't fails the test.
    Component.onCompleted: Expect.run(run)

    // When Joel gave his word, and when each thing after it is read.
    readonly property real at: Date.parse("2026-12-17T04:00:00Z")
    readonly property real hour: 3600 * 1000

    // One to-do of the folder's, as mesh_wait writes it: `more` laid over
    // what it says.
    readonly property var folder: FolderToDo.said
    // A row of For You, as WaitingOnYou.qml gives one to be tended.
    function row(item) {
        const far = item.far !== undefined;
        return { id: Waiting.identity(item), far, item,
            name: Word.named(Waiting.identity(item), far ? Afar.sayer(item)
                : "this machine's folder") };
    }
    // What is remembered and told once `rows` and `held` are heard, each
    // source `whole` or not, at `now`, under his `words` as they stand
    // then, where a case gives them: the folder's, or `far` ones'.
    function tended(memory, rows, held, whole, now, words, far) {
        return Word.tended(memory, { rows, held, whole,
            words: far ? { home: {}, afar: words } : { home: words ?? {}, afar: {} } }, now);
    }
    // The folder's `items` as they are drawn under what he `settled`.
    function drawn(items, settled) {
        const lists = Waiting.sorted(items, {}, settled, null);
        return lists.now.concat(lists.later);
    }

    function run() {
        const expect = Expect.same;
        const whole = { home: true, afar: true };
        const cable = "a to-do QEST-20261101-AAAAAA:cable of this machine's folder";

        // His put-off stands through other words, and the journal is
        // told so once a saying.
        const put = Waiting.settle({}, folder({}), "notNow", at);
        const reworded = folder({ why: "Said another way.", minutes: 5 });
        expect("a put-off holds on one said in other words, and is named as held",
            Waiting.reworded([reworded], put).map(one => [one.id, one.how]),
            [["QEST-20261101-AAAAAA:cable", "notNow"]]);
        expect("one that says what it said, or is ready otherwise, is held in no other words",
            [Waiting.reworded([folder({})], put),
                Waiting.reworded([folder({ ready: false })], put)], [[], []]);
        expect("nor is one whose ask changed held at all",
            Waiting.reworded([folder({ steps: ["Call first"] })], put), []);
        const held = Waiting.reworded([reworded], put).map(one => ({ id: one.id,
            name: row(one.item).name, far: false, how: one.how, says: one.says }));
        const begun = tended(null, [], [], whole, at);
        expect("the first time ever is remembered, with nothing to tell",
            [begun.memory.since, begun.lines], [at, []]);
        const stood = tended(begun.memory, drawn([reworded], put).map(row), held, whole,
            at + hour);
        expect("the journal is told his put-off stands through other words",
            stood.lines,
            [`${cable} was said in other words and asks the same, so the person's put-off stands`]);
        expect("and once a saying",
            tended(stood.memory, drawn([reworded], put).map(row), held, whole, at + 2 * hour),
            { memory: stood.memory, lines: [] });
        expect("one found so the first time ever went back under his put-off at the update",
            tended(null, drawn([reworded], put).map(row), held, whole, at).lines,
            [`${cable} went back under the person's put-off at the update: it asks the same in`
                + " other words"]);

        // (b): its ask changed under his put-off. Drawn, told, silent,
        // and how long it then stood is told as it goes.
        const asksMore = folder({ steps: ["Call first"], deadline: "2026-12-18T00:00:00Z" });
        const back = drawn([asksMore], put).map(row);
        expect("one whose ask changed is back, saying what of it changed",
            back.map(one => one.item.back),
            [{ how: "notNow", at, anew: false, changed: ["steps", "deadline"] }]);
        const silent = tended(begun.memory, back, [], whole, at + hour);
        expect("the journal is told it waits again, what changed, and that it is silent",
            silent.lines, [`${cable} waits again, asking otherwise than the person's put-off was`
                + " given on: its steps, its deadline (b), silent"]);
        expect("no bell is owed it", Word.owes(silent.memory, back[0].id, back[0].item), false);
        expect("it is told once", tended(silent.memory, back, [], whole, at + 2 * hour),
            { memory: silent.memory, lines: [] });
        const again = drawn([folder({ steps: ["Call twice"] })], put).map(row);
        const still = tended(silent.memory, again, [], whole, at + 2 * hour);
        expect("asking otherwise again it still waits, which is no return to count",
            [still.lines, Word.owes(still.memory, again[0].id, again[0].item)],
            [[`${cable} still waits, asking otherwise than the person's put-off was given on:`
                + " its steps (b), silent"], false]);
        // A return that leaves is told once, by its letter and how long
        // it stood, and how it ended: he answered it, it left with no
        // word of his, or it asks again as his word was given on. Before
        // 2026-12-17 the first two were one line, and one that had rung
        // left with no line at all, so a bell for a row its session then
        // took back could not be counted (MJ1XJC).
        const asksTwice = folder({ steps: ["Call twice"] });
        const putAgain = Waiting.settle(put, asksTwice, "notNow", at + 3 * hour);
        expect("his word on each to-do is told by when he gave it and whether it stands now",
            [Waiting.wordNow([folder({})], put), Waiting.wordNow([asksTwice], put),
                Waiting.wordNow([], put), Waiting.wordNow([asksTwice], putAgain),
                Waiting.wordNow([folder({})], {})],
            [{ "QEST-20261101-AAAAAA:cable": { at, stands: true } },
                { "QEST-20261101-AAAAAA:cable": { at, stands: false } },
                { "QEST-20261101-AAAAAA:cable": { at, stands: false } },
                { "QEST-20261101-AAAAAA:cable": { at: at + 3 * hour, stands: true } }, {}]);
        expect("once he answers it, how long it stood silent is told, from when it came back",
            tended(still.memory, drawn([asksTwice], putAgain).map(row), [], whole, at + 3 * hour,
                Waiting.wordNow([asksTwice], putAgain)).lines,
            [`${cable}, back silent (b), stood 7200.0 s until the person answered it`]);
        expect("one that leaves with no word of his is told as that, apart",
            tended(still.memory, [], [], whole, at + 3 * hour, Waiting.wordNow([], put)).lines,
            [`${cable}, back silent (b), stood 7200.0 s and left For You with no word of the`
                + " person's on it"]);
        expect("one that asks again as he put it off on goes back under his put-off, told so",
            tended(still.memory, drawn([folder({})], put).map(row), [], whole, at + 3 * hour,
                Waiting.wordNow([folder({})], put)).lines,
            [`${cable}, back silent (b), stood 7200.0 s until it asked again as the person's`
                + " put-off was given on, which stands"]);
        const asksThrice = folder({ steps: ["Call thrice"] });
        const thrice = drawn([asksThrice], putAgain).map(row);
        const answeredAndBack = tended(still.memory, thrice, [], whole, at + 4 * hour,
            Waiting.wordNow([asksThrice], putAgain));
        expect("one he answered that is back under that answer by the next hearing is told as"
            + " answered and as waiting again, from then",
            [answeredAndBack.lines, answeredAndBack.memory.back[thrice[0].id].at],
            [[`${cable}, back silent (b), stood 10800.0 s until the person answered it`,
                `${cable} waits again, asking otherwise than the person's put-off was given on:`
                    + " its steps (b), silent"], at + 4 * hour]);
        expect("one not heard whole is kept, and nothing said of it",
            tended(silent.memory, [], [], { home: false, afar: true }, at + 3 * hour),
            { memory: silent.memory, lines: [] });
        expect("what was kept of what it asked, unreadable, says so",
            tended(begun.memory, drawn([folder({})], { notNow: {
                "QEST-20261101-AAAAAA:cable": { said: "what it said", at } } }).map(row), [], whole,
                at + hour).lines,
            [`${cable} waits again, asking otherwise than the person's put-off was given on: what`
                + " it asked then can't be read (b), silent"]);

        // (c): put off, and the time it is for moved to one that has
        // come: it rings once.
        const timed = Waiting.settle({}, folder({ at: "2026-12-20T00:00:00Z" }), "notNow", at);
        const sooner = drawn([folder({ at: "2026-12-17T04:30:00Z" })], timed).map(row);
        const come = tended(begun.memory, sooner, [], whole, at + hour);
        expect("a time moved to one that has come rings once", [come.lines,
            Word.owes(come.memory, sooner[0].id, sooner[0].item)],
            [[`${cable} waits again, asking otherwise than the person's put-off was given on: its`
                + " time (c), its time has come, so it rings once"], true]);
        expect("one that rang for its time and then left is told by its letter",
            tended(come.memory, [], [], whole, at + 2 * hour, Waiting.wordNow([], timed)).lines,
            [`${cable}, back (c), stood 3600.0 s and left For You with no word of the person's`
                + " on it"]);
        expect("a time moved to one still to come is silent",
            tended(begun.memory, sooner, [], whole, at + 60 * 1000).lines,
            [`${cable} waits again, asking otherwise than the person's put-off was given on: its`
                + " time (b), silent"]);

        // (a): raised anew since his done. It rings once a raising.
        const done = Waiting.settle({}, folder({}), "done", at);
        const anew = drawn([folder({ raisedAt: "2026-12-17T05:00:00.000Z" })], done).map(row);
        const rings = tended(begun.memory, anew, [], whole, at + 2 * hour);
        expect("one raised anew since his done is told as a new ask that rings once",
            [rings.lines, Word.owes(rings.memory, anew[0].id, anew[0].item)],
            [[`${cable} waits again, raised anew since the person's done was given on it (a), a`
                + " new ask, so it rings once"], true]);
        const rung = Word.rung(rings.memory, anew[0].id);
        expect("once rung no bell is owed it, across a restart",
            [Word.owes(rung, anew[0].id, anew[0].item),
                Word.owes(JSON.parse(JSON.stringify(rung)), anew[0].id, anew[0].item),
                tended(rung, anew, [], whole, at + 3 * hour)],
            [false, false, { memory: rung, lines: [] }]);
        expect("one that rang and then left with no word of his is told, so its bell is counted",
            tended(rung, [], [], whole, at + 4 * hour, Waiting.wordNow([], done)).lines,
            [`${cable}, back (a), stood 7200.0 s and left For You with no word of the person's`
                + " on it"]);
        const raisedAnew = folder({ raisedAt: "2026-12-17T05:00:00.000Z" });
        const doneAgain = Waiting.settle(done, raisedAnew, "done", at + 4 * hour);
        expect("and one he then said done is told as answered",
            tended(rung, drawn([raisedAnew], doneAgain).map(row), [], whole, at + 4 * hour,
                Waiting.wordNow([raisedAnew], doneAgain)).lines,
            [`${cable}, back (a), stood 7200.0 s until the person answered it`]);
        expect("one that waits on with no word of his kept on it is told as back no longer",
            tended(rung, drawn([raisedAnew], {}).map(row), [], whole, at + 4 * hour,
                Waiting.wordNow([raisedAnew], {})).lines,
            [`${cable}, back (a), stood 7200.0 s and waits on, no longer back under the`
                + " person's word"]);
        expect("one whose source isn't heard whole is kept, whatever letter it is",
            tended(rung, [], [], { home: false, afar: true }, at + 4 * hour,
                Waiting.wordNow([], done)), { memory: rung, lines: [] });
        const twice = drawn([folder({ raisedAt: "2026-12-17T08:00:00.000Z" })], done).map(row);
        const second = tended(rung, twice, [], whole, at + 5 * hour);
        expect("raised anew again, the raising before is told as it leaves, and a bell is owed"
            + " this one", [second.lines, Word.owes(second.memory, twice[0].id, twice[0].item)],
            [[`${cable}, back (a), stood 10800.0 s until it was raised anew`,
                `${cable} waits again, raised anew since the person's done was given on it (a), a`
                    + " new ask, so it rings once"], true]);
        const found = tended(null, anew, [], whole, at + 2 * hour);
        expect("one found the first time ever, at the update, is told and not rung",
            [found.lines, Word.owes(found.memory, anew[0].id, anew[0].item)],
            [[`${cable} waits again, raised anew since the person's done was given on it (a),`
                + " found at the update, so not rung"], false]);
        expect("one that isn't back is owed no bell by what is remembered",
            Word.owes(rings.memory, anew[0].id, folder({})), false);

        // (d): its ask changed under the raising his done was given on
        // (VV0WMB, 2026-12-17). A new ask of him, so it rings once,
        // whether the time it is for has come, is still to come or is
        // none (DM2UB0, 2026-12-18: a done row that returns asking
        // otherwise is given one notice).
        const timedDone = Waiting.settle({}, folder({ at: "2026-12-17T04:30:00Z" }), "done", at);
        const due = drawn([folder({ at: "2026-12-17T04:30:00Z", steps: ["Call first"] })],
            timedDone).map(row);
        expect("one whose ask changed since his done is back, saying what of it changed",
            due.map(one => one.item.back),
            [{ how: "done", at, anew: false, changed: ["steps"] }]);
        const dueRings = tended(begun.memory, due, [], whole, at + hour);
        const untimed = drawn([folder({ steps: ["Call first"] })], done).map(row);
        const early = [tended(begun.memory, due, [], whole, at + 60 * 1000),
            tended(begun.memory, untimed, [], whole, at + hour)];
        expect("it is owed a bell with its time come, still to come, or none named",
            [Word.owes(dueRings.memory, due[0].id, due[0].item),
                Word.owes(early[0].memory, due[0].id, due[0].item),
                Word.owes(early[1].memory, untimed[0].id, untimed[0].item)], [true, true, true]);
        expect("and the journal is told so of each",
            [dueRings].concat(early).map(one => one.lines),
            [0, 1, 2].map(() => [`${cable} waits again, asking otherwise than the person's done`
                + " was given on: its steps (d), a changed ask, so it rings once"]));
        // A return standing whose time alone moves since is the return
        // it was: it rings nothing more, a bell still owed it stays
        // owed, and the journal is told, so those can be counted.
        // Where what it asks him to do changes it rings again, though
        // the same parts of it read otherwise than his done was given
        // on (DM2UB0, 2026-12-18; before it each move of its time rang,
        // and steps changed a second time rang nothing).
        const stepsAt = (steps, when) => drawn([folder({ at: when, steps })], timedDone).map(row);
        const later = stepsAt(["Call first"], "2026-12-19T00:00:00Z");
        const alone = "its time alone moved since, so it rings nothing";
        const waitsOn = `${cable} still waits, asking otherwise than the person's done was given`
            + " on: its steps, its time (d), ";
        const movedOn = [Word.rung(dueRings.memory, due[0].id), dueRings.memory]
            .map(kept => tended(kept, later, [], whole, at + 2 * hour));
        expect("standing, its time alone moved to one still to come: no bell more, one owed it"
            + " still stays owed, and the journal is told",
            movedOn.map(one => [one.lines, Word.owes(one.memory, later[0].id, later[0].item)]),
            [[[waitsOn + alone], false], [[waitsOn + alone], true]]);
        const twiceAsked = stepsAt(["Call twice"], "2026-12-19T00:00:00Z");
        const asked = tended(movedOn[0].memory, twiceAsked, [], whole, at + 3 * hour);
        expect("its steps changed again, it rings once more",
            [asked.lines, Word.owes(asked.memory, twiceAsked[0].id, twiceAsked[0].item)],
            [[`${waitsOn}a changed ask, so it rings once`], true]);
        const unkept = JSON.parse(JSON.stringify(movedOn[0].memory));
        delete unkept.back[later[0].id].doing;
        const soonAgain = stepsAt(["Call first"], "2026-12-20T00:00:00Z");
        expect("a return remembered before what it asked him to do was kept beside it rings as"
            + " it did when it next moves, and stays as it is until then",
            [tended(unkept, soonAgain, [], whole, at + 3 * hour).lines,
                tended(unkept, later, [], whole, at + 3 * hour).lines],
            [[`${waitsOn}a changed ask, so it rings once`], []]);
        const comeAgain = drawn([folder({ at: "2026-12-17T04:15:00Z" })], timed).map(row);
        const anewAt = drawn([folder({ raisedAt: "2026-12-17T05:00:00.000Z",
            at: "2026-12-19T00:00:00Z" })], done).map(row);
        const dueBy = drawn([folder({ at: "2026-12-17T04:30:00Z", steps: ["Call first"],
            deadline: "2026-12-18T00:00:00Z" })], timedDone).map(row);
        expect("so with a put-off's whose time had come, one raised anew, and one whose"
            + " deadline alone moved",
            [tended(Word.rung(come.memory, sooner[0].id), comeAgain, [], whole, at + 2 * hour),
                tended(rung, anewAt, [], whole, at + 3 * hour),
                tended(dueRings.memory, dueBy, [], whole, at + 2 * hour)].map(one => one.lines),
            [[`${cable} still waits, asking otherwise than the person's put-off was given on:`
                + ` its time (c), ${alone}`],
                [`${cable} still waits, raised anew since the person's done was given on it`
                    + ` (a), ${alone}`],
                [`${cable} still waits, asking otherwise than the person's done was given on:`
                    + ` its steps, its deadline (d), ${alone}`]]);
        // His put-off's that rang for its time is his put-off's still:
        // what it asks him to do, changed again, gets no bell out of it.
        const comeAsking = steps => drawn([folder({ at: "2026-12-17T04:30:00Z", steps })],
            timed).map(row);
        const cameAsking = Word.rung(tended(begun.memory, comeAsking(["Call first"]), [], whole,
            at + hour).memory, sooner[0].id);
        const askingOn = tended(cameAsking, comeAsking(["Call twice"]), [], whole, at + 2 * hour);
        expect("a put-off's back for its time and its steps, its steps changed again, is told"
            + " and rung nothing",
            [askingOn.lines, Word.owes(askingOn.memory, sooner[0].id, comeAsking(["x"])[0].item)],
            [[], false]);
        const putOffOn = `${cable} still waits, asking otherwise than the person's put-off was`
            + " given on: its time ";
        const toCome = tended(begun.memory, sooner, [], whole, at + 60 * 1000).memory;
        const notYet = drawn([folder({ at: "2026-12-19T00:00:00Z" })], timed).map(row);
        expect("a put-off's standing silent whose time moves to one that has come is that time"
            + " arriving, which rings once; one owed that bell whose time moves to one still to"
            + " come is owed it no longer",
            [[toCome, comeAgain], [come.memory, notYet]].map(([kept, rows]) => {
                const told = tended(kept, rows, [], whole, at + hour);
                return [told.lines, Word.owes(told.memory, rows[0].id, rows[0].item)];
            }), [[[`${putOffOn}(c), its time has come, so it rings once`], true],
                [[`${putOffOn}(b), silent`], false]]);
        // A put-off he gives on a done that came back by its ask is
        // the later of his two words, so it is his word: read past, his
        // press would be taken and the row stay where it was.
        const stepped = folder({ steps: ["Call first"] });
        const putOn = when => Waiting.settle(done, stepped, "notNow", when);
        expect("his put-off on a done that came back by its ask holds, and one from before"
            + " that done doesn't", [at + hour, at - hour].map(when =>
                drawn([stepped], putOn(when)).map(one => [one.putOff, one.back?.how ?? null])),
            [[[true, null]], [[false, "done"]]]);
        expect("and asking otherwise again it is back under that put-off",
            drawn([folder({ steps: ["Call twice"] })], putOn(at + hour)).map(one => one.back),
            [{ how: "notNow", at: at + hour, anew: false, changed: ["steps"] }]);
        expect("his done holds on one said in other words, and is named as held",
            [Waiting.reworded([folder({ why: "Said another way." })], done),
                Waiting.reworded([folder({})], done)].map(held => held.map(one => one.how)),
            [["done"], []]);

        // One a session on another machine says is told by its session.
        const record = more => FarRecord.record("QEST-20261215-KTT752", "sign", more);
        const sign = Afar.served({ [record({}).key]: record({}) })[0];
        const words = Afar.worded({}, sign, "done", at);
        const resaid = Afar.served({ [record({}).key]: record({ why: "Said another way." }) });
        expect("his done on a far one holds through other words, and is named as held",
            Afar.reworded(resaid, words).map(one => [one.id, one.how]),
            [["QEST-20261215-KTT752:sign", "done"]]);
        expect("and one said as it was is held in no other words",
            Afar.reworded([sign], words), []);
        const raised = Afar.served({ [record({}).key]:
            record({ raisedAt: "2026-12-17T05:00:00.000Z" }) });
        const farBack = Afar.weighed({ now: [], later: [] }, [], raised, words).now.map(row);
        const farRings = tended(begun.memory, farBack, [], whole, at + 2 * hour);
        expect("a far one raised anew is told by its session's address", farRings.lines,
            ["a to-do QEST-20261215-KTT752:sign of the session KTT752 waits again, raised anew"
                + " since the person's done was given on it (a), a new ask, so it rings once"]);
        // A far one's return is lettered as the folder's is, so its
        // done is held to the same bell: asking otherwise, it rings
        // once, its time come or not.
        const farTimed = Afar.served({ [record({}).key]:
            record({ at: "2026-12-17T04:30:00Z" }) });
        const farAsks = Afar.weighed({ now: [], later: [] }, [], farTimed, words);
        const farDue = farAsks.now.concat(farAsks.later).map(row);
        expect("a far one whose ask changed since his done rings once, its time come or not",
            [at + hour, at + 60 * 1000].map(when =>
                tended(begun.memory, farDue, [], whole, when).lines),
            [0, 1].map(() =>
                ["a to-do QEST-20261215-KTT752:sign of the session KTT752 waits again, asking"
                    + " otherwise than the person's done was given on: its time (d), a changed"
                    + " ask, so it rings once"]));
        // A far one whose session turned his done back rings once, for
        // the first turning back the daemon's mark names: he believes
        // it ended, and a row back in silence would hold its session on
        // him unheard. A done he gives again that is turned back once
        // more is the same fault a second time, counted and not rung.
        const signId = "QEST-20261215-KTT752:sign";
        const signName = "a to-do QEST-20261215-KTT752:sign of the session KTT752";
        const turnedSaid = `${signName} waits again, the person's done turned back by its session`;
        const turning = (first, last, times) => ({ at: first, last, times,
            why: "nothing here waits for it" });
        const turnedRows = (mark, under, more) => {
            const lists = Afar.weighed({ now: [], later: [] }, [], Afar.served({
                [record({}).key]: FarRecord.record("QEST-20261215-KTT752", "sign", more ?? {},
                    { turnedBack: mark }) }), under);
            return lists.now.concat(lists.later).map(row);
        };
        const turnsSaid = (all, owed, again, both) => `dones turned back by their sessions: ${all};`
            + ` owed a bell: ${owed}; turned back again: ${again}; a turning and a changed ask`
            + ` rung as one: ${both}`;
        const turnedOnce = turnedRows(
            turning("2026-12-17T04:10:00.000Z", "2026-12-17T04:10:00.000Z", 1), words);
        const firstTurn = tended(begun.memory, turnedOnce, [], whole, at + hour);
        expect("a far one whose session turned his done back rings once, and is counted",
            [firstTurn.lines, Word.owes(firstTurn.memory, signId, turnedOnce[0].item),
                firstTurn.memory.back[signId].letter],
            [[`${turnedSaid} (e), its first turning back, so it rings once`,
                "dones turned back by their sessions: 1; owed a bell: 1; turned back again: 0;"
                    + " a turning and a changed ask rung as one: 0"],
                true, "e"]);
        const turnRung = Word.rung(firstTurn.memory, signId);
        const farDoneAgain = Afar.worded(words, sign, "done", at + 2 * hour);
        const turnLeft = tended(turnRung, [], [], whole, at + 2 * hour,
            Afar.wordNow([sign], farDoneAgain), true);
        const turnedTwice = turnedRows(
            turning("2026-12-17T04:10:00.000Z", "2026-12-17T07:00:00.000Z", 2), farDoneAgain);
        const secondTurn = tended(turnLeft.memory, turnedTwice, [], whole, at + 4 * hour);
        expect("a done given again and turned back once more is counted, and rings nothing",
            [turnLeft.lines, secondTurn.lines,
                Word.owes(secondTurn.memory, signId, turnedTwice[0].item)],
            [[`${signName}, back (e), stood 3600.0 s until the person answered it`],
                [`${turnedSaid}, 2 times (e), turned back before, so it rings nothing`,
                    turnsSaid(2, 1, 1, 0)],
                false]);
        const turnedAnew = turnedRows(
            turning("2026-12-17T07:00:00.000Z", "2026-12-17T07:00:00.000Z", 1), farDoneAgain);
        const anewTurn = tended(turnLeft.memory, turnedAnew, [], whole, at + 4 * hour);
        expect("one turned back under a mark laid anew, the first having left, rings once more",
            [anewTurn.lines, Word.owes(anewTurn.memory, signId, turnedAnew[0].item)],
            [[`${turnedSaid} (e), its first turning back, so it rings once`,
                turnsSaid(2, 2, 0, 0)],
                true]);
        const turnedUnread = turnedRows({ last: "2026-12-17T04:10:00.000Z", times: 1 }, words);
        const unreadTurn = tended(begun.memory, turnedUnread, [], whole, at + hour);
        expect("one whose first turning back can't be read rings nothing: unsure, it is silent",
            [unreadTurn.lines, Word.owes(unreadTurn.memory, signId, turnedUnread[0].item)],
            [[`${turnedSaid} (e), when it was first turned back can't be read, so it rings`
                + " nothing",
                turnsSaid(1, 0, 0, 0)],
                false]);
        // A changed ask is a new ask, owed its own bell: the turning's
        // bell is for his answer let go, and a turning that rings
        // nothing, or rang already, pays none of it.
        const asksAt = { at: "2026-12-17T04:30:00Z" };
        const asksSaid = "asking otherwise than the person's done was given on: its time";
        const dueRung = "(d), a changed ask, so it rings once";
        const sameMark = turning("2026-12-17T04:10:00.000Z", "2026-12-17T04:10:00.000Z", 1);
        const signTwice = { steps: ["Sign twice"] };
        const askedAfter = [signTwice, Object.assign({ at: "2026-12-17T09:00:00Z" }, signTwice),
            asksAt].map(more =>
            tended(turnRung, turnedRows(sameMark, words, more), [], whole, at + 2 * hour));
        const stepsSaid = "asking otherwise than the person's done was given on: its steps";
        expect("one whose turning rang, asked to do otherwise after, rings once, its time come"
            + " or not, and no turning more is counted; its time alone moved, it rings nothing",
            askedAfter.map(one => [one.lines, one.memory.back[signId].owed]),
            [[[`${signName} still waits, ${stepsSaid} ${dueRung}`], true],
                [[`${signName} still waits, ${stepsSaid}, its time ${dueRung}`], true],
                [[`${signName} still waits, ${asksSaid} (d), its time alone moved since, so it`
                    + " rings nothing"], false]]);
        const twiceAsks = tended(turnLeft.memory, turnedRows(turning("2026-12-17T04:10:00.000Z",
            "2026-12-17T07:00:00.000Z", 2), farDoneAgain, asksAt), [], whole, at + 4 * hour);
        const unreadAsks = tended(begun.memory, turnedRows({ last: "2026-12-17T04:10:00.000Z",
            times: 1 }, words, asksAt), [], whole, at + hour);
        expect("one turned back again, or with no first time read, whose ask changed rings once"
            + " for that ask, its turning counted",
            [twiceAsks, unreadAsks].map(one => [one.lines, one.memory.back[signId].owed]),
            [[[`${signName} waits again, ${asksSaid} ${dueRung}`,
                turnsSaid(2, 1, 1, 0)],
                true],
                [[`${signName} waits again, ${asksSaid} ${dueRung}`,
                    turnsSaid(1, 0, 0, 0)],
                    true]]);
        // Both at one weighing are one row at one moment, so one bell,
        // told as the turning and counted as both, the ask's time come
        // or not.
        const bothAt = [asksAt, { at: "2026-12-17T09:00:00Z" }].map(more =>
            tended(begun.memory, turnedRows(sameMark, words, more), [], whole, at + hour));
        expect("a first turning and a changed ask found at once ring once, as the turning, and"
            + " are counted as one",
            bothAt.map(one => [one.lines, one.memory.back[signId].owed, one.memory.turns]),
            [0, 1].map(() => [[`${turnedSaid} (e), its first turning back, so it rings once`,
                turnsSaid(1, 1, 0, 1)],
                true, { all: 1, owed: 1, again: 0, both: 1 }]));
        // One back under his done for a changed ask, whose session then
        // turns that same done back: its first turning, which rings.
        const askedFirst = tended(begun.memory, farDue, [], whole, at + 60 * 1000);
        const thenTurned = tended(askedFirst.memory, turnedRows(sameMark, words, asksAt), [],
            whole, at + 2 * 60 * 1000);
        expect("one back for a changed ask whose done is then turned back rings once for it",
            [thenTurned.lines, thenTurned.memory.back[signId].owed],
            [[`${signName} still waits, the person's done turned back by its session (e), its`
                + " first turning back, so it rings once",
                turnsSaid(1, 1, 0, 0)],
                true]);
        const foundTurn = tended(null, turnedOnce, [], whole, at + hour);
        expect("one found turned back the first time ever rings nothing, and is remembered",
            [foundTurn.lines, Word.owes(foundTurn.memory, signId, turnedOnce[0].item),
                tended(foundTurn.memory, turnedOnce, [], whole, at + 2 * hour).lines],
            [[`${turnedSaid} (e), found at the update, so not rung`,
                turnsSaid(1, 0, 0, 0)],
                false, []]);
        // One drawn back in silence before this bell was, by a shell
        // that told its return apart without the turning and kept no
        // count of turnings: remembered as said, so the update that
        // brings the bell rings for none that stood before it. What is
        // kept from then on says a shell with the bell wrote it.
        const drawnBefore = { since: begun.memory.since, same: {}, back: { [signId]: {
            token: JSON.stringify(["done", at, "2026-12-15T18:00:00.000Z", [], null]),
            letter: "b", at: at + hour, name: signName, far: true, owed: false } } };
        const kept = tended(drawnBefore, turnedOnce, [], whole, at + 2 * hour);
        expect("one that stood turned back before the bell came rings nothing at the update",
            [kept.lines, Word.owes(kept.memory, signId, turnedOnce[0].item),
                tended(kept.memory, turnedOnce, [], whole, at + 3 * hour).lines,
                kept.memory.back[signId].at, kept.memory.turned, kept.memory.turns],
            [[], false, [], at + hour, { [signId]: Date.parse("2026-12-17T04:10:00.000Z") },
                { all: 0, owed: 0, again: 0, both: 0 }]);
        expect("and what a shell with the bell keeps says so from its first, with no turning",
            [begun.memory.turns, begun.memory.turned],
            [{ all: 0, owed: 0, again: 0, both: 0 }, undefined]);
        const farAgain = Afar.worded(words, raised[0], "done", at + 3 * hour);
        expect("his word on each far to-do is told as the folder's is",
            [Afar.wordNow([sign], words), Afar.wordNow(raised, words), Afar.wordNow([], words),
                Afar.wordNow(raised, farAgain), Afar.wordNow([sign], {})],
            [{ "QEST-20261215-KTT752:sign": { at, stands: true } },
                { "QEST-20261215-KTT752:sign": { at, stands: false } },
                { "QEST-20261215-KTT752:sign": { at, stands: false } },
                { "QEST-20261215-KTT752:sign": { at: at + 3 * hour, stands: true } }, {}]);
        expect("a far one that leaves is told as the folder's is, answered or not",
            [tended(farRings.memory, [], [], whole, at + 3 * hour, Afar.wordNow([], words),
                true).lines,
                tended(farRings.memory, [], [], whole, at + 3 * hour,
                    Afar.wordNow(raised, farAgain), true).lines,
                tended(farRings.memory, [], [], whole, at + 3 * hour,
                    Afar.wordNow(raised, farAgain)).lines],
            [["a to-do QEST-20261215-KTT752:sign of the session KTT752, back (a), stood 3600.0 s"
                + " and left For You with no word of the person's on it"],
                ["a to-do QEST-20261215-KTT752:sign of the session KTT752, back (a), stood 3600.0"
                    + " s until the person answered it"],
                // His word on the folder's to-do of that key is no word on
                // the far one.
                ["a to-do QEST-20261215-KTT752:sign of the session KTT752, back (a), stood 3600.0 s"
                    + " and left For You with no word of the person's on it"]]);
        expect("a key that is its session's own words is never said",
            Word.named("QEST-20261215-KTT752:a b", "the session KTT752"),
            "a to-do whose key is no plain name of the session KTT752");

        // What its row says of it (launcher/NeedsYou.js): that it is back
        // and why, first.
        const phrases = { nobody: "nobody's watching this", waitedFor: "waiting {span}",
            back: "back \u00b7 {why}", backAnewDone: "asked again since you said done",
            backAnewPutOff: "asked again since you put it off",
            backChangedDone: "{changed} changed since you said done",
            backChangedPutOff: "{changed} changed since you put it off",
            backUnreadDone: "what it asked when you said done can't be read",
            backUnreadPutOff: "what it asked when you put it off can't be read",
            backTurned: "its session turned your done back",
            backTurnedChanged: "its session turned your done back, and {changed} changed"
                + " since you said done",
            changedUnanswered: "{changed} changed since it first asked",
            askTitle: "its title", askSteps: "its steps", askAt: "its time",
            askDeadline: "its deadline", askDone: "how it's known done",
            askAnd: "{all} and {last}" };
        const told = { watched: true, side: "2 min", ready: true,
            now: Date.parse("2026-12-17T09:00:00Z") };
        expect("a row back for a changed ask leads with what changed",
            NeedsYou.note(back[0].item, phrases, told),
            "back \u00b7 its steps and its deadline changed since you put it off"
                + " \u00b7 waiting 15 h");
        expect("one thing changed is said alone",
            NeedsYou.backWhy({ how: "done", anew: false, changed: ["done"] }, phrases),
            "how it's known done changed since you said done");
        expect("three are said as a list",
            NeedsYou.backWhy({ how: "notNow", anew: false, changed: ["title", "steps", "at"] },
                phrases), "its title, its steps and its time changed since you put it off");
        expect("one raised anew says it was asked again",
            [NeedsYou.note(anew[0].item, phrases, told),
                NeedsYou.backWhy({ how: "notNow", anew: true, changed: [] }, phrases)],
            ["back \u00b7 asked again since you said done \u00b7 waiting 4 h",
                "asked again since you put it off"]);
        expect("one whose kept ask can't be read says so",
            [NeedsYou.backWhy({ how: "notNow", anew: false, changed: [] }, phrases),
                NeedsYou.backWhy({ how: "done", anew: false, changed: [] }, phrases)],
            ["what it asked when you put it off can't be read",
                "what it asked when you said done can't be read"]);
        // One whose session turned his done back (modules/to-do's
        // acts/turned.rs) says so in that session's own why, which the
        // journal is never told.
        const turnedBack = (why, times) => ({ how: "done", at, anew: false, changed: [],
            turned: { why, times } });
        const noted = why => NeedsYou.note(folder({ back: turnedBack(why, 1) }), phrases, told);
        expect("one whose session turned his done back says so, and that session's why last",
            [NeedsYou.backWhy(turnedBack("nothing here waits\n for it", 1), phrases),
                noted("nothing here waits\n for it"), noted(" "), noted("it costs $& more")],
            ["its session turned your done back",
                "back \u00b7 its session turned your done back \u00b7 waiting 15 h"
                    + " \u00b7 nothing here waits for it",
                "back \u00b7 its session turned your done back \u00b7 waiting 15 h",
                "back \u00b7 its session turned your done back \u00b7 waiting 15 h"
                    + " \u00b7 it costs $& more"]);
        // One back for both, its done turned back and its ask changed since,
        // rings once as the turning (WaitingWord.js), so its note is where
        // he reads that what it asks changed too.
        const both = Object.assign(turnedBack("it moved", 1), { changed: ["steps", "at"] });
        expect("one turned back whose ask changed since says both, and what changed by name",
            [NeedsYou.backWhy(both, phrases),
                NeedsYou.note(folder({ back: both }), phrases, told),
                NeedsYou.backWhy(Object.assign({}, both, { anew: true, changed: [] }), phrases)],
            ["its session turned your done back, and its steps and its time changed since"
                + " you said done",
                "back \u00b7 its session turned your done back, and its steps and its time"
                    + " changed since you said done \u00b7 waiting 15 h \u00b7 it moved",
                "its session turned your done back"]);
        expect("without its turning weighed it is (b), and as (e) the journal is told how often"
            + " and none of the why",
            [Word.letter({ back: turnedBack("its own words", 1) }, at),
                Word.backLine(cable, { back: turnedBack("its own words", 1) },
                    { which: "e", first: false, still: false, turn: "first" }),
                Word.backLine(cable, { back: turnedBack("", 3) },
                    { which: "e", first: false, still: true, turn: "again" })],
            ["b", `${cable} waits again, the person's done turned back by its session (e), its`
                + " first turning back, so it rings once",
                `${cable} still waits, the person's done turned back by its session, 3 times (e),`
                    + " turned back before, so it rings nothing"]);
        expect("one that isn't back says nothing of it",
            [NeedsYou.note(folder({}), phrases, told), NeedsYou.backWhy(null, phrases),
                NeedsYou.backWhy(undefined, phrases)], ["waiting 15 h", "", ""]);
        // One he never answered whose ask changed as it stood says what
        // changed, where a return says why it is back (WaitingAsked.js
        // keeps which things): it rang for each, and a bell with no row
        // that says why would read as a bell for nothing.
        const changed = names => Object.assign({ changed: names }, told);
        // Whose it is follows what it leads with, which is the last to
        // give way, and stands before the rest (O3RDTN, 2026-12-18).
        expect("the session behind one stands after what its note leads with",
            NeedsYou.note(folder({}), phrases,
                Object.assign({ whose: "Session K" }, changed(["steps"]))),
            "its steps changed since it first asked \u00b7 Session K \u00b7 waiting 15 h");
        expect("one never answered whose ask changed leads with what changed, by name, never"
            + " a lead word; one back says its return alone; one unchanged says nothing",
            [NeedsYou.note(folder({}), phrases, changed(["steps"])),
                NeedsYou.changedWhy(["title", "steps", "done"], phrases),
                NeedsYou.note(back[0].item, phrases, changed(["title"])),
                NeedsYou.note(folder({}), phrases, changed([])),
                NeedsYou.changedWhy(undefined, phrases)],
            ["its steps changed since it first asked \u00b7 waiting 15 h",
                "its title, its steps and how it's known done changed since it first asked",
                "back \u00b7 its steps and its deadline changed since you put it off"
                    + " \u00b7 waiting 15 h", "waiting 15 h", ""]);

        // One a session on another machine says, whose session can't be
        // got to just now (the to-do daemon's `unheard`), says so at
        // its side as one whose session ended does, and its note that a
        // done is kept for it, where it said nobody was watching: the
        // daemon is, and sends it (DM2UB0 and Y2YBTS, 2026-12-18).
        const reach = Object.assign({}, phrases, {
            doneKept: "a done is kept and sent once its session is back in reach",
            doneOwed: "kept, its session is out of reach",
            doneHanded: "handed to its session, which has said nothing of it",
            doneResting: "kept for its hypha's next session" });
        const owned = (state, far) => folder({ owner: { address: "KTT752", state }, far });
        const unwatched = Object.assign({}, told, { watched: false });
        expect("an item says its owner's state at its side, by its word, where it is one he reads",
            ["unheard", "ended", "concluded", "running", undefined]
                .map(state => NeedsYou.ownerWord(owned(state, { done: false }))),
            ["outOfReach", "ended", "concluded", "", ""]);
        expect("one out of reach says a done is kept for it, after how long it has waited",
            NeedsYou.note(owned("unheard", { done: false }), reach, unwatched),
            "waiting 15 h \u00b7 a done is kept and sent once its session is back in reach");
        expect("one he said done says neither that nor that nobody's watching, in History",
            NeedsYou.note(owned("unheard", { done: true }), reach, unwatched), "waiting 15 h");
        expect("one whose session ended says nobody's watching, as before",
            NeedsYou.note(owned("ended", { done: false }), reach, unwatched),
            "nobody's watching this \u00b7 waiting 15 h");
        // History's done row of such a to-do says where his done stands
        // first, so that is the last to give way, then how it went and
        // when, as every done row does (Y2YBTS, 2026-12-18).
        expect("a done row says where his done stands, then that he said it and when",
            ["owed", "handed", "", undefined]
                .map(stands => NeedsYou.doneSide(stands, reach, "done by you 14:02")),
            ["kept, its session is out of reach \u00b7 done by you 14:02",
                "handed to its session, which has said nothing of it \u00b7 done by you 14:02",
                "done by you 14:02", "done by you 14:02"]);
        // One whose session has ended reached nobody: plain, its row
        // said delivered (DM2UB0, 2026-12-18).
        expect("a done that rests for a session that ended says who it is kept for",
            NeedsYou.doneSide("resting", reach, "done by you 14:02"),
            "kept for its hypha's next session \u00b7 done by you 14:02");
    }
}

// What is told and rung as a to-do Joel answered waits again, run in Qt's
// own JavaScript engine, the one the shell runs it in. The
// `needs-you-is-true` check copies WaitingWord.js beside this file with
// the Waiting.js and WaitingAfar.js that weigh by it and
// launcher/NeedsYou.js, whose note says why a row is back, and runs `qml
// -platform offscreen waiting-word.qml`. Each to-do is as mesh_wait
// writes one, or as far-record.js beside this file gives one a session
// on another machine says.
import QtQuick
import "Waiting.js" as Waiting
import "WaitingAfar.js" as Afar
import "WaitingWord.js" as Word
import "NeedsYou.js" as NeedsYou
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

    // When Joel gave his word, and when each thing after it is read.
    readonly property real at: Date.parse("2026-12-17T04:00:00Z")
    readonly property real hour: 3600 * 1000

    // One to-do of the folder's, as mesh_wait writes it: `more` laid over
    // what it says.
    function folder(more) {
        return Object.assign({ v: 2, id: "cable", quest: "QEST-20261101-AAAAAA",
            title: "Swap the cable", why: "Only he can.", minutes: 2, ready: true,
            steps: ["Unplug it", "Plug the new one in"], raisedAt: "2026-12-16T18:00:00.000Z",
            doneWhen: { by: "person" } }, more);
    }
    // A row of For You, as WaitingOnYou.qml gives one to be tended.
    function row(item) {
        const far = item.far !== undefined;
        return { id: Waiting.identity(item), far, item,
            name: Word.named(Waiting.identity(item), far ? Afar.sayer(item)
                : "this machine's folder") };
    }
    // What is remembered and told once `rows` and `held` are heard, each
    // source `whole` or not, at `now`.
    function tended(memory, rows, held, whole, now) {
        return Word.tended(memory, { rows, held, whole }, now);
    }
    // The folder's `items` as they are drawn under what he `settled`.
    function drawn(items, settled) {
        const lists = Waiting.sorted(items, {}, settled, null);
        return lists.now.concat(lists.later);
    }

    function run() {
        const expect = (name, got, want) => {
            if (JSON.stringify(got) !== JSON.stringify(want))
                failures.push(`${name}: ${JSON.stringify(got)}, not ${JSON.stringify(want)}`);
        };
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
        expect("once he answers it, how long it stood silent is told, from when it came back",
            tended(still.memory, [], [], whole, at + 3 * hour).lines,
            [`${cable}, back silent (b), stood 7200.0 s until it was answered or left`]);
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
        const twice = drawn([folder({ raisedAt: "2026-12-17T08:00:00.000Z" })], done).map(row);
        const second = tended(rung, twice, [], whole, at + 5 * hour);
        expect("raised anew again, a bell is owed that raising",
            Word.owes(second.memory, twice[0].id, twice[0].item), true);
        const found = tended(null, anew, [], whole, at + 2 * hour);
        expect("one found the first time ever, at the update, is told and not rung",
            [found.lines, Word.owes(found.memory, anew[0].id, anew[0].item)],
            [[`${cable} waits again, raised anew since the person's done was given on it (a),`
                + " found at the update, so not rung"], false]);
        expect("one that isn't back is owed no bell by what is remembered",
            Word.owes(rings.memory, anew[0].id, folder({})), false);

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
        expect("a far one raised anew is told by its session's address",
            tended(begun.memory, farBack, [], whole, at + 2 * hour).lines,
            ["a to-do QEST-20261215-KTT752:sign of the session KTT752 waits again, raised anew"
                + " since the person's done was given on it (a), a new ask, so it rings once"]);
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
        expect("one that isn't back says nothing of it",
            [NeedsYou.note(folder({}), phrases, told), NeedsYou.backWhy(null, phrases),
                NeedsYou.backWhy(undefined, phrases)], ["waiting 15 h", "", ""]);

        said();
        Qt.exit(failures.length === 0 ? 0 : 1);
    }
}

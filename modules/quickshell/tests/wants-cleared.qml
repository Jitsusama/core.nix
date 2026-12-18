// What an ask Joel cleared with dd is owed, how long it stays out and
// what the journal says of it, run in Qt's own JavaScript engine, the one
// the shell runs it in. The `needs-you-is-true` check copies WantsLeft.js
// and what it imports beside this file and runs
// `qml -platform offscreen wants-cleared.qml`. Each ask is a session's
// want as the agents daemon serves it, cut to what's read.
import QtQuick
import "WantsCleared.js" as WantsCleared
import "WantsLeft.js" as WantsLeft
import "WantsSaved.js" as WantsSaved

QtObject {
    // A case that throws fails the run at once (wants-left.qml says why).
    Component.onCompleted: {
        try {
            run();
        } catch (error) {
            console.warn(`the cases threw: ${error}`);
            Qt.exit(1);
        }
    }

    readonly property var sums: ["00000000000000a1", "00000000000000b2"]
    function question(name, sum, more) {
        return Object.assign({ known: `SKIFF question@${name}`, wants: "question",
            since: `2026-12-18T07:0${name}:00.000Z`, said: "Which tide?", sum: sum,
            rings: true, putOff: false }, more);
    }
    function record(first, also) {
        return Object.assign({ key: "want:agents:SKIFF", kind: "want", address: "SKIFF",
            also: also ?? [] }, first);
    }

    // His clearing is written at his side at the press and ends the ask
    // everywhere: it is kept in the record of asks put off, marked
    // cleared, and its session is owed one telling of it from that
    // record, so a shell that stops before the telling still owes it
    // (DM2UB0's terms, 2026-12-18). One cleared is none saved: it
    // stands in no Later and is owed no saving's telling. Until this
    // dd on a session's ask saved it for later.
    function clearedIsKeptAndOwedItsTelling(expect) {
        const first = question(1, sums[0]);
        const at = Date.parse("2026-12-18T07:05:00Z");
        const put = WantsLeft.left({}, "SKIFF", first, at);
        const cleared = WantsCleared.clearing(put, "skiff", first.known);
        expect("an ask cleared says so and is owed its telling, and is none saved for "
            + "later nor owed a saving's telling",
            [cleared.SKIFF.cleared, cleared.SKIFF.told, WantsCleared.owed(cleared),
                WantsCleared.each(cleared), WantsSaved.owed(cleared), WantsSaved.count(cleared),
                WantsCleared.clearing(put, "SKIFF", "another") === put],
            [true, false, [{ address: "SKIFF", known: first.known, at: at, told: false }],
                [{ address: "SKIFF", known: first.known, at: at, told: false }], [], 0, true]);
        const saved = WantsSaved.told(WantsSaved.owing(put, "SKIFF", first.known),
            "SKIFF", first.known, false);
        expect("one he had saved and its session was told of is cleared from there, and "
            + "owed this telling too",
            [WantsSaved.count(saved), WantsCleared.owed(WantsCleared.clearing(saved, "SKIFF",
                first.known)).length, WantsSaved.count(WantsCleared.clearing(saved, "SKIFF",
                first.known))], [1, 1, 0]);
        const told = WantsSaved.told(cleared, "SKIFF", first.known, true);
        const read = WantsLeft.read(JSON.stringify(cleared), at + 1);
        expect("told, it is owed no more and is cleared still; and that it is cleared, and "
            + "owed, is kept through a reading of the file and a pass over what stands",
            [WantsCleared.owed(told), WantsCleared.each(told).length,
                WantsCleared.owed(read), WantsLeft.heldBy(read, "SKIFF", first,
                    record(first))?.cleared,
                WantsCleared.owed(WantsLeft.standing(read, { SKIFF: record(first) }))],
            [[], 1, WantsCleared.owed(cleared), true, WantsCleared.owed(cleared)]);
        // A telling marks told only the entry it was sent of: a saving's,
        // answered late, marks no clearing told that was never sent, and
        // a clearing's none he has since taken back and saved.
        const savedOwed = WantsSaved.owing(put, "SKIFF", first.known);
        expect("a saving's telling marks no clearing told, nor a clearing's a saving",
            [WantsCleared.owed(WantsSaved.told(cleared, "SKIFF", first.known, false)),
                WantsSaved.owed(WantsSaved.told(savedOwed, "SKIFF", first.known, true)),
                WantsSaved.owed(WantsSaved.told(savedOwed, "SKIFF", first.known, false))],
            [WantsCleared.owed(cleared), WantsSaved.owed(savedOwed), []]);
        const lists = { awake: ["SKIFF", "REEF"], parked: ["BUOY"], unreached: ["REEF"] };
        expect("a session awake in reach is told; one out of reach, parked or listed no "
            + "more is not, and each is said by why",
            ["skiff", "REEF", "BUOY", "KELP"].map(
                address => WantsCleared.telling(address, lists)),
            ["tell", "unreached", "parked", "gone"]);
    }

    // Nothing puts its row back unless what it asks changed (DM2UB0's
    // terms): neither the clock nor his being at its session does, and
    // the daemon's sum of all an ask says tells one that changed, of an
    // ask that offers no answers as of any. And the record is read
    // before anything rings or lists, so an ask he cleared is quiet from
    // the shell's start though the daemon, which holds a clearing by its
    // hour alone, serves it as ringing and not put off.
    function clearedStaysOutUntilWhatItAsksChanges(expect) {
        const first = question(1, sums[0]);
        const at = Date.parse("2026-12-18T07:05:00Z");
        const cleared = WantsCleared.clearing(WantsLeft.left({}, "SKIFF", first, at),
            "SKIFF", first.known);
        const anew = question(2, sums[0], { since: "2026-12-25T07:00:00.000Z" });
        const changed = question(3, sums[1]);
        const held = ask => WantsLeft.heldBy(cleared, "SKIFF", ask, record(ask));
        expect("an ask he cleared, raised anew a week on in the same words, is the one he "
            + "cleared: it rings for nothing, is hushed, and reads as cleared",
            [WantsLeft.ringing(record(anew), cleared).length,
                WantsLeft.hushed(record(anew), cleared).length, held(anew)?.cleared,
                WantsLeft.standing(cleared, { SKIFF: record(anew) })],
            [0, 1, true, cleared]);
        expect("one that asks something new rings, is held to be none he cleared, and lets "
            + "the clearing go",
            [WantsLeft.ringing(record(changed), cleared).length, held(changed),
                WantsLeft.standing(cleared, { SKIFF: record(changed) })],
            [1, null, {}]);
        // A clear stands in History, where nothing brings it back, so it
        // is read the way that hides least: where only one of the two
        // says a sum, the ask under another name is a new one. And it is
        // kept while its session asks only things of another kind, so
        // the same asked again after stays out, where it rang unchanged.
        const unsummed = WantsCleared.clearing(WantsLeft.left({}, "SKIFF",
            question(1, undefined), at), "SKIFF", first.known);
        const call = { known: "SKIFF approval@1", wants: "approval", sum: sums[1],
            since: "2026-12-18T08:00:00.000Z", said: "May I?", rings: true, putOff: false };
        const through = WantsLeft.standing(cleared, { SKIFF: record(call) });
        expect("a clear kept with no sum holds no ask under another name that says one, "
            + "nor one kept with a sum an ask that says none, where a save holds both; "
            + "and a clear is kept while its session asks only something of another "
            + "kind, so the same asked after is the one he cleared still",
            [WantsLeft.isLeft(unsummed, "SKIFF", anew, record(anew)),
                held(question(2, undefined)),
                WantsLeft.isLeft(WantsLeft.left({}, "SKIFF", question(1, undefined), at),
                    "SKIFF", anew, record(anew)),
                through, WantsLeft.heldBy(through, "SKIFF", anew, record(anew))?.cleared,
                WantsLeft.standing(WantsLeft.left({}, "SKIFF", first, at),
                    { SKIFF: record(call) })],
            [false, null, true, cleared, true, {}]);
        const due = WantsLeft.again(cleared, { SKIFF: record(anew) }, {});
        expect("the daemon is asked to hold what stands for it, said as a clearing, which "
            + "it holds by its hour and saves for no later",
            due.ask, [{ address: "SKIFF", known: anew.known, standsFor: first.known,
                cleared: true }]);
    }

    // A clearing of an ask still served is never let go for room, where
    // a saving is: the newest eight of a session's and five hundred
    // sessions are what is kept of those (WantsLeft.js). Only a clearing
    // whose ask is served no more is, past five hundred such sessions.
    function clearedIsNeverLetGoForRoom(expect) {
        const first = question(1, sums[0]);
        const at = Date.parse("2026-12-18T07:05:00Z");
        let kept = WantsCleared.clearing(WantsLeft.left({}, "SKIFF", first, at),
            "SKIFF", first.known);
        for (let n = 0; n < 10; n += 1)
            kept = WantsLeft.left(kept, "SKIFF", { known: `SKIFF approval@${n}`,
                wants: "approval" }, at + n);
        for (let n = 0; n < 510; n += 1)
            kept = WantsLeft.left(kept, `S${n}`, { known: `S${n} question@1`,
                wants: "question" }, at);
        expect("an ask cleared is kept through more savings of its session's than are kept, "
            + "and through more sessions than are",
            [kept.SKIFF.length, kept.SKIFF[0].known, kept.SKIFF[0].cleared,
                Object.keys(kept).length, "S8" in kept, "S9" in kept],
            [9, first.known, true, 502, false, true]);
        let many = {};
        for (let n = 0; n < 502; n += 1)
            many = WantsCleared.clearing(WantsLeft.left(many, `C${n}`,
                { known: `C${n} question@1`, wants: "question" }, at), `C${n}`,
                `C${n} question@1`);
        const fitted = WantsCleared.fitted(many, ["C0"]);
        expect("past five hundred sessions whose cleared ask is served no more the oldest "
            + "is let go, never one still served, and a record within the bound is as it was",
            [Object.keys(many).length, Object.keys(fitted).length, "C0" in fitted,
                "C1" in fitted, "C2" in fitted, WantsCleared.fitted(kept, []) === kept],
            [502, 501, true, false, true, true]);
    }

    // The journal says each step of one ask he cleared, quoting what its
    // session's record handed it.
    function journalSaysEachStep(expect) {
        const one = { address: "SK\"IFF", since: "2026-12-18T07:00:00Z",
            at: Date.parse("2026-12-18T07:05:00Z") };
        const of = 'launcher: an ask of "SK\\"IFF" raised at "2026-12-18T07:00:00Z" ';
        expect("the journal says an ask cleared, and its undoing, quoting its session's "
            + "address and when it was raised whole",
            [WantsCleared.clearedSaid(one), WantsCleared.undoneSaid(one)],
            [`${of}cleared by him`, `${of}cleared no longer, undone`]);
        expect("and its telling, or why it is owed one still",
            ["told", "parked", "gone", "unreached", "untold"].map(
                how => WantsCleared.toldSaid(one, how)),
            ["its session is told", "its session is parked, so it is told once it wakes",
                "its session is listed no more, so it is told once it is",
                "its machine is out of reach, so it is told once it is back",
                "its session took no telling, so it is owed one still"]
                .map(how => `${of}cleared: ${how}`));
        expect("and its coming back to what needs him, asking something new",
            WantsCleared.backSaid(one), 'launcher: an ask of "SK\\"IFF" cleared at '
                + '"2026-12-18T07:05:00.000Z" is back, asking something new');
    }

    function run() {
        const failures = [];
        const expect = (name, got, want) => {
            if (JSON.stringify(got) !== JSON.stringify(want))
                failures.push(`${name}: ${JSON.stringify(got)}, not ${JSON.stringify(want)}`);
        };
        clearedIsKeptAndOwedItsTelling(expect);
        clearedStaysOutUntilWhatItAsksChanges(expect);
        clearedIsNeverLetGoForRoom(expect);
        journalSaysEachStep(expect);
        for (const failure of failures)
            console.warn(`FAIL ${failure}`);
        Qt.exit(failures.length === 0 ? 0 : 1);
    }
}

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
            "SKIFF", first.known);
        expect("one he had saved and its session was told of is cleared from there, and "
            + "owed this telling too",
            [WantsSaved.count(saved), WantsCleared.owed(WantsCleared.clearing(saved, "SKIFF",
                first.known)).length, WantsSaved.count(WantsCleared.clearing(saved, "SKIFF",
                first.known))], [1, 1, 0]);
        const told = WantsSaved.told(cleared, "SKIFF", first.known);
        const read = WantsLeft.read(JSON.stringify(cleared), at + 1);
        expect("told, it is owed no more and is cleared still; and that it is cleared, and "
            + "owed, is kept through a reading of the file and a pass over what stands",
            [WantsCleared.owed(told), WantsCleared.each(told).length,
                WantsCleared.owed(read), WantsLeft.heldBy(read, "SKIFF", first,
                    record(first))?.cleared,
                WantsCleared.owed(WantsLeft.standing(read, { SKIFF: record(first) }))],
            [[], 1, WantsCleared.owed(cleared), true, WantsCleared.owed(cleared)]);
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

    // What he took out of For You by dd on Agents' row, while that row's
    // dd took out what it held, is carried into the record as cleared,
    // so nothing returns because dd there is refused now. Each stands
    // for what its name stood for then, and takes the name and sum of
    // the ask it stands for once that is served; a name that is no
    // session's ask is left to that row's record.
    function agentsRowIsCarriedIn(expect) {
        const since = "2026-12-18T07:00:00.000Z";
        const dAt = Date.parse("2026-12-18T08:00:00Z");
        const names = [`cleared ${dAt} want:SKIFF:question:${since}`,
            `visited want:REEF:blocked:${since}`, `want:BUOY:approval:${since}`,
            "item:Sign In", "look:x ~0123456789ab"];
        const carried = WantsCleared.carriedIn({}, names);
        const half = 43200000;
        expect("each ask the row held is carried in as cleared and owed its telling, and "
            + "what is no ask is not",
            [carried.count, names.map(name => WantsCleared.isAsk(name)),
                Object.keys(carried.record), carried.record.SKIFF, carried.record.REEF.row,
                carried.record.BUOY.row, WantsCleared.owed(carried.record).length],
            [3, [true, true, true, false, false], ["SKIFF", "REEF", "BUOY"],
                { known: `carried want:SKIFF:question:${since}`, kind: "question", at: dAt,
                    cleared: true, told: false, row: { until: dAt + half } },
                { since: since }, { until: Date.parse(since) + half }, 3]);
        const read = WantsLeft.read(JSON.stringify(carried.record), dAt + 1);
        const asks = (address, kind, raised, sum) => ({ known: `${address} ${kind}@${raised}`,
            wants: kind, since: raised, sum: sum, rings: true, address: address, also: [] });
        const within = asks("SKIFF", "question", "2026-12-18T19:59:00.000Z", sums[0]);
        const past = asks("SKIFF", "question", "2026-12-18T20:01:00.000Z", sums[0]);
        const stood = held => WantsLeft.isLeft(read, held.address, held, held);
        expect("one carried stands for an ask of its kind raised within what its row "
            + "stood for, one he had been to since for the ask of that very start, and "
            + "none for another kind",
            [stood(within), stood(past), stood(asks("SKIFF", "blocked", since, sums[0])),
                stood(asks("REEF", "blocked", since, sums[0])),
                stood(asks("REEF", "blocked", "2026-12-18T07:30:00.000Z", sums[0]))],
            [true, false, false, true, false]);
        const named = WantsLeft.standing(read, { SKIFF: within });
        const later = asks("SKIFF", "question", "2026-12-25T07:00:00.000Z", sums[0]);
        expect("served, the ask it stands for gives it its name and sum, cleared and owed "
            + "still, so from then only what it asks changing brings it back; one whose "
            + "session asks something it never stood for is let go",
            [named.SKIFF.known, named.SKIFF.sum, named.SKIFF.cleared, named.SKIFF.told,
                "row" in named.SKIFF, WantsLeft.isLeft(named, "SKIFF", later, later),
                WantsLeft.isLeft(named, "SKIFF", Object.assign({}, later, { sum: sums[1] }),
                    later), "SKIFF" in WantsLeft.standing(read, { SKIFF: past }),
                "REEF" in WantsLeft.standing(read, { SKIFF: within })],
            [within.known, sums[0], true, false, false, true, false, false, true]);
        const beside = WantsLeft.left({}, "SKIFF", question(1, sums[0]), dAt);
        expect("what else is kept of its session stays beside it, and names anyone wrote "
            + "that are no ask's carry nothing",
            [WantsCleared.carriedIn(beside, names).record.SKIFF.length,
                WantsCleared.carriedIn(beside, ["want:", "cleared x", 7]).count === 1,
                WantsCleared.carriedIn(beside, ["item:a"]).record === beside
                    || WantsCleared.carriedIn(beside, ["item:a"]).count],
            [2, true, 0]);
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
        expect("and its coming back to what needs him, asking something new, and how many "
            + "were carried in from Agents' row",
            [WantsCleared.backSaid(one), WantsCleared.carriedSaid(3),
                WantsCleared.carriedSaid(1)],
            ['launcher: an ask of "SK\\"IFF" cleared at "2026-12-18T07:05:00.000Z" is back, '
                + "asking something new",
                "launcher: 3 asks taken out earlier by dd on Agents' row are carried into "
                + "the record of asks cleared",
                "launcher: 1 ask taken out earlier by dd on Agents' row is carried into "
                + "the record of asks cleared"]);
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
        agentsRowIsCarriedIn(expect);
        journalSaysEachStep(expect);
        for (const failure of failures)
            console.warn(`FAIL ${failure}`);
        Qt.exit(failures.length === 0 ? 0 : 1);
    }
}

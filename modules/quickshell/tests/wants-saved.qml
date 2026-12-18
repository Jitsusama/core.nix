// What an ask Joel saved for later is owed and what the journal says of
// it, run in Qt's own JavaScript engine, the one the shell runs it in. The
// `needs-you-is-true` check copies WantsLeft.js and what it imports
// beside this file and runs `qml -platform offscreen wants-saved.qml`.
// Each ask is a session's want as the agents daemon serves it, cut to
// what's read.
import QtQuick
import "WantsLeft.js" as WantsLeft
import "WantsSaved.js" as WantsSaved

QtObject {
    // A case that throws ends the run as a failure, where qml would
    // otherwise stay up until the check's time ran out.
    Component.onCompleted: {
        try {
            run();
        } catch (error) {
            console.warn(`the cases threw: ${error}`);
            Qt.exit(1);
        }
    }

    // An ask he saved for later stands in For You's Later from the press,
    // and its session is owed one telling of it from the record on disk,
    // so a shell that stops before the telling still owes it (DM2UB0's
    // terms, 2026-12-18). The record says whether it was told through
    // every reading and every visit; one kept before any was told says
    // nothing of it and is owed none. A session parked or listed no more
    // is not told until it is awake. The journal says each step of one
    // ask, quoting what its session's record handed it.
    function savedIsOwedItsTelling(expect) {
        const ask = (known, wants, since) => ({ known: known, wants: wants, since: since });
        const first = ask("SKIFF approval 1", "approval", "2026-12-18T07:00:00Z");
        const other = ask("SKIFF question 1", "question", "2026-12-18T07:01:00Z");
        const at = Date.parse("2026-12-18T07:05:00Z");
        const old = WantsLeft.left({}, "SKIFF", first, at);
        const saved = WantsSaved.owing(old, "skiff", first.known);
        const both = WantsSaved.owing(WantsLeft.left(saved, "SKIFF", other, at + 1000),
            "SKIFF", other.known);
        expect("an ask saved is owed its telling, one kept before any was told is owed none, "
            + "and each thing a session asks is owed its own",
            [WantsSaved.owed(old), WantsSaved.owed(saved), WantsSaved.owed(both),
                WantsSaved.count(both), WantsSaved.owing(old, "SKIFF", "another") === old],
            [[], [{ address: "SKIFF", known: first.known }],
                [{ address: "SKIFF", known: first.known },
                    { address: "SKIFF", known: other.known }], 2, true]);
        const told = WantsSaved.told(both, "SKIFF", first.known);
        expect("told, it is owed no more, the other still is, and each says when he saved it",
            [WantsSaved.owed(told), WantsSaved.savedAt(told, "skiff", first.known),
                WantsSaved.savedAt(told, "SKIFF", other.known),
                WantsSaved.savedAt(told, "SKIFF", "another")],
            [[{ address: "SKIFF", known: other.known }], at, at + 1000, 0]);
        const read = WantsLeft.read(JSON.stringify(told), at + 2000);
        const been = WantsLeft.visited(told, "SKIFF",
            { key: "want:agents:SKIFF", kind: "want", address: "SKIFF", also: [] }, at + 3000);
        expect("whether each was told is kept through a reading of the file and a visit",
            [WantsSaved.owed(read), WantsSaved.owed(been)],
            [[{ address: "SKIFF", known: other.known }],
                [{ address: "SKIFF", known: other.known }]]);
        const back = WantsSaved.without(told, "SKIFF", first.known);
        expect("brought back, it is kept no more and the other is, alone as one is kept",
            [WantsSaved.count(back), back.SKIFF?.known,
                WantsSaved.without(back, "SKIFF", other.known)],
            [1, other.known, {}]);
        expect("a session awake is told, one parked or listed no more is not",
            ["skiff", "REEF", "BUOY"].map(address =>
                WantsSaved.telling(address, ["SKIFF"], ["REEF"])),
            ["tell", "parked", "gone"]);
        // What stands in Later is counted by session and kind, so an ask
        // raised again under a new name neither leaves nor comes.
        const standing = asks => WantsSaved.standingSaid(asks);
        const two = standing([{ address: "skiff", kind: "question" },
            { address: "REEF", kind: "approval" }]);
        expect("those standing in Later are said by session and kind, and those gone are "
            + "the ones said before and no more",
            [two, WantsSaved.gone(two, standing([{ address: "SKIFF", kind: "question" }])),
                WantsSaved.gone(two, ""), WantsSaved.gone("", two)],
            ["REEF approval\nSKIFF question", ["REEF approval"],
                ["REEF approval", "SKIFF question"], []]);
        const half = 12 * 3600000;
        expect("one back says why: he has been to its session, it was raised twelve hours "
            + "on, or what it asks changed",
            [WantsSaved.backWhy({ at: at, visited: true }, at + half, half),
                WantsSaved.backWhy({ at: at, visited: false }, at + half, half),
                WantsSaved.backWhy({ at: at, visited: false }, at + half - 1, half),
                WantsSaved.backWhy({ at: 0, visited: false }, at + half, half)],
            ["visited", "aged", "changed", "changed"]);
        const one = { address: "SK\"IFF", since: first.since, at: at };
        const of = 'launcher: an ask of "SK\\"IFF" raised at "2026-12-18T07:00:00Z" ';
        expect("the journal says an ask saved, with how many stand in Later, quoting its "
            + "session's address and when it was raised whole",
            WantsSaved.savedSaid(one, 3),
            `${of}saved for later by him; asks standing in Later: 3`);
        expect("and its telling, or why it is owed one still",
            ["told", "parked", "gone", "refused"].map(how => WantsSaved.toldSaid(one, how)),
            ["its session is told", "its session is parked, so it is told once it wakes",
                "its session is listed no more, so it is told once it is",
                "its session took no telling, so it is owed one still"]
                .map(how => `${of}saved for later: ${how}`));
        expect("and its leaving Later, by his bringing it back, his u, the daemon keeping "
            + "no more, or its session asking it no more",
            ["back", "undone", "full", ""].map(why => WantsSaved.leftSaid(one, why, 2)),
            ["brought back by him", "undone", "the agents daemon saving it no longer",
                "its session asks it no more"]
                .map(why => `${of}left Later, ${why}; asks standing in Later: 2`));
        expect("and its coming back to what needs him, by why",
            ["changed", "visited", "aged"].map(why => WantsSaved.backSaid(one, why)),
            ["asking something new", "he has been to its session since",
                "raised again twelve hours on"].map(why => 'launcher: an ask of "SK\\"IFF" '
                + `saved for later at "2026-12-18T07:05:00.000Z" is back, ${why}`));
        expect("one the daemon alone held saved says no time for when",
            WantsSaved.backSaid({ address: "SKIFF", since: first.since, at: 0 }, "changed"),
            'launcher: an ask of "SKIFF" saved for later at "" is back, asking something new');
    }

    function run() {
        const failures = [];
        const expect = (name, got, want) => {
            if (JSON.stringify(got) !== JSON.stringify(want))
                failures.push(`${name}: ${JSON.stringify(got)}, not ${JSON.stringify(want)}`);
        };
        savedIsOwedItsTelling(expect);
        for (const failure of failures)
            console.warn(`FAIL ${failure}`);
        Qt.exit(failures.length === 0 ? 0 : 1);
    }
}

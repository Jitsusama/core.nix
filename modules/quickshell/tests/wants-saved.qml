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
    // As wants-left.qml's: a case that throws fails the run at once.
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
    // every reading and every pass over what stands; one kept before any
    // was told says nothing of it and is owed none. A session parked or listed no more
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
        const stood = WantsLeft.standing(told, { SKIFF: Object.assign({ key: "want:agents:SKIFF",
            kind: "want", address: "SKIFF", also: [other] }, first) });
        expect("whether each was told is kept through a reading of the file and a pass over "
            + "what its session asks still",
            [WantsSaved.owed(read), WantsSaved.owed(stood)],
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
            + "no more, his clearing it there, or its session asking it no more",
            ["back", "undone", "full", "cleared", ""]
                .map(why => WantsSaved.leftSaid(one, why, 2)),
            ["brought back by him", "undone", "the agents daemon saving it no longer",
                "cleared there", "its session asks it no more"]
                .map(why => `${of}left Later, ${why}; asks standing in Later: 2`));
        // Only what it asks being new brings it back: neither his having
        // been to its session nor the clock does, so it says no other why.
        expect("and its coming back to what needs him, asking something new",
            WantsSaved.backSaid(one), 'launcher: an ask of "SK\\"IFF" '
                + 'saved for later at "2026-12-18T07:05:00.000Z" is back, asking something new');
        expect("one the daemon alone held saved says no time for when",
            WantsSaved.backSaid({ address: "SKIFF", since: first.since, at: 0 }),
            'launcher: an ask of "SKIFF" saved for later at "" is back, asking something new');
    }

    // What he took out of For You by dd on Agents' row, while that row's
    // dd took out what it held, is carried into Later as saved, so
    // nothing returns because dd there is refused now, none is out of
    // his sight, and no session is told of a clearing he never made as
    // one (DM2UB0's ruling, 2026-12-18). Each stands for what its name
    // stood for then, and takes the name and sum of the ask it stands
    // for once that is served; a name that is no session's ask is left
    // to that row's record.
    function agentsRowIsCarriedIntoLater(expect) {
        const since = "2026-12-18T07:00:00.000Z";
        const dAt = Date.parse("2026-12-18T08:00:00Z");
        const sums = ["00000000000000a1", "00000000000000b2"];
        const names = [`cleared ${dAt} want:SKIFF:question:${since}`,
            `visited want:REEF:blocked:${since}`, `want:BUOY:approval:${since}`,
            "item:Sign In", "look:x ~0123456789ab"];
        const carried = WantsSaved.carriedIn({}, names);
        const half = 43200000;
        expect("each ask the row held is carried in as saved, from his d, and owed no "
            + "telling, and what is no ask is not",
            [carried.many, names.map(name => WantsSaved.isAsk(name)),
                Object.keys(carried.record), carried.record.SKIFF, carried.record.REEF.row,
                carried.record.BUOY.row, WantsSaved.owed(carried.record),
                WantsSaved.count(carried.record)],
            [3, [true, true, true, false, false], ["SKIFF", "REEF", "BUOY"],
                { known: `carried want:SKIFF:question:${since}`, kind: "question", at: dAt,
                    row: { until: dAt + half } },
                { since: since }, { until: Date.parse(since) + half }, [], 3]);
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
        expect("served, the ask it stands for gives it its name and sum, saved when his "
            + "d was, none cleared and owed no telling, so from then only what it asks "
            + "changing brings it back; one whose session asks something it never stood "
            + "for is let go",
            [named.SKIFF.known, named.SKIFF.sum, WantsSaved.savedAt(named, "SKIFF",
                within.known), "cleared" in named.SKIFF, WantsSaved.owed(named),
                "row" in named.SKIFF, WantsLeft.isLeft(named, "SKIFF", later, later),
                WantsLeft.isLeft(named, "SKIFF", Object.assign({}, later, { sum: sums[1] }),
                    later), "SKIFF" in WantsLeft.standing(read, { SKIFF: past }),
                "REEF" in WantsLeft.standing(read, { SKIFF: within })],
            [within.known, sums[0], dAt, false, [], false, true, false, false, true]);
        const beside = WantsLeft.left({}, "SKIFF", asks("SKIFF", "question", since, sums[0]),
            dAt);
        const stray = WantsSaved.carriedIn(beside, ["want:", "want:SKIFF", "want::question:x",
            "cleared x", "visited item:a", 7]);
        expect("what else is kept of its session stays beside it, and names anyone wrote "
            + "that name no session or no kind of ask carry nothing",
            [WantsSaved.carriedIn(beside, names).record.SKIFF.length, stray.many,
                JSON.stringify(stray.record) === JSON.stringify(beside)],
            [2, 0, true]);
        expect("the journal says how many were carried in from Agents' row",
            [WantsSaved.carriedSaid(3), WantsSaved.carriedSaid(1)],
            ["launcher: 3 asks taken out earlier by dd on Agents' row are carried into "
                + "Later as saved",
                "launcher: 1 ask taken out earlier by dd on Agents' row is carried into "
                + "Later as saved"]);
    }

    function run() {
        const failures = [];
        const expect = (name, got, want) => {
            if (JSON.stringify(got) !== JSON.stringify(want))
                failures.push(`${name}: ${JSON.stringify(got)}, not ${JSON.stringify(want)}`);
        };
        savedIsOwedItsTelling(expect);
        agentsRowIsCarriedIntoLater(expect);
        for (const failure of failures)
            console.warn(`FAIL ${failure}`);
        Qt.exit(failures.length === 0 ? 0 : 1);
    }
}

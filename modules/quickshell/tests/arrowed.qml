// How an arrow's key line says what its move spent (launcher/Arrowed.js),
// in Qt's own engine, the one the shell runs it in. The
// `an-arrow-says-what-its-move-spent` check copies launcher/Arrowed.js and
// what it imports into launcher/ and tests/lib/Expect.js beside this file,
// and runs it offscreen.
import QtQuick
import "Expect.js" as Expect
import "launcher/Arrowed.js" as Arrowed

QtObject {
    // A case that doesn't hold throws, and ends the test as a failure.
    Component.onCompleted: Expect.run(cases)

    function cases() {
        // A move that took long says each part it timed, the rest as what
        // reads the selection, and the rows built and made meanwhile.
        const slow = Arrowed.begun(1000, { quests: 4, on: 10, wifi: 5 }, 30);
        Arrowed.spent(slow, "placing", 1000, 1001.4);
        Arrowed.spent(slow, "showing", 1001.4, 1121);
        Arrowed.spent(slow, "following", 1121, 1125);
        Expect.same("a slow move says its parts, the rest, and the rows built and made",
            Arrowed.said(slow, 1153,
                () => ({ made: { quests: 63, on: 12, wifi: 5, time: 1 }, built: 42 })),
            " (1 placing its ground, 120 showing its row, 4 following it, 28 in what reads the"
            + " selection; 12 rows built, 62 made (quests 59, on 2, time 1))");
        Expect.same("and names the parts it timed, in their order", Arrowed.reported(slow),
            "placing showing following");

        // A selection landing on a heading moves again inside the write,
        // so a part timed twice says the sum.
        const twice = Arrowed.begun(0, {}, 0);
        Arrowed.spent(twice, "placing", 0, 3);
        Arrowed.spent(twice, "placing", 5, 9);
        Expect.same("a part timed twice says the sum, one never timed nothing, and no row"
            + " made names no source",
            Arrowed.said(twice, 20, () => ({ made: { on: 0 }, built: 0 })),
            " (7 placing its ground, 0 showing its row, 0 following it, 13 in what reads the"
            + " selection; 0 rows built, 0 made)");
        Expect.same("and only the parts it timed are named", Arrowed.reported(twice), "placing");

        // A part that ran inside another, as a selection's following woken
        // while its row is shown, is said once: the outer part says only
        // its own time, so the parts never add up past the move.
        const nested = Arrowed.begun(0, {}, 0);
        Arrowed.spent(nested, "placing", 0, 2);
        Arrowed.spent(nested, "following", 10, 40);
        Arrowed.spent(nested, "showing", 2, 50);
        Expect.same("a part inside another is counted once",
            Arrowed.said(nested, 60, () => ({ made: {}, built: 0 })),
            " (2 placing its ground, 18 showing its row, 30 following it, 10 in what reads the"
            + " selection; 0 rows built, 0 made)");

        // And two deep: the innermost is taken off the one around it, and
        // that one's own time and the innermost's off the outermost, each
        // counted once.
        const deep = Arrowed.begun(0, {}, 0);
        Arrowed.spent(deep, "following", 20, 30);
        Arrowed.spent(deep, "showing", 10, 40);
        Arrowed.spent(deep, "placing", 0, 50);
        Expect.same("a part two deep is counted once",
            Arrowed.said(deep, 50, () => ({ made: {}, built: 0 })),
            " (20 placing its ground, 20 showing its row, 10 following it, 0 in what reads the"
            + " selection; 0 rows built, 0 made)");

        // A quick move says nothing, and asks nothing of the sources.
        const quick = Arrowed.begun(100, { on: 1 }, 0);
        Arrowed.spent(quick, "placing", 100, 101);
        let asked = 0;
        const ending = () => {
            asked += 1;
            return { made: { on: 1 }, built: 0 };
        };
        Expect.same("a move under eight ms says nothing and reads no second tally",
            [Arrowed.said(quick, 107.9, ending), asked], ["", 0]);
        Expect.same("one of eight says its parts",
            [Arrowed.said(quick, 108, ending).startsWith(" (1 placing its ground, "), asked],
            [true, 1]);

        // A case that asks for every move has a quick one say its parts.
        const each = Arrowed.begun(0, {}, 0);
        Arrowed.spent(each, "placing", 0, 1);
        Expect.same("a quick move says its parts where every move is asked for",
            Arrowed.said(each, 2, () => ({ made: {}, built: 0 }), 0),
            " (1 placing its ground, 0 showing its row, 0 following it, 1 in what reads the"
            + " selection; 0 rows built, 0 made)");

        // No move under way, as when a search selects a row, a part is kept
        // nowhere and nothing throws.
        Arrowed.spent(null, "placing", 0, 5);

        // A part's clock run past the move's end leaves no rest below
        // nothing.
        const over = Arrowed.begun(0, {}, 0);
        Arrowed.spent(over, "showing", 0, 30);
        Expect.same("parts overrunning the move leave no rest below nothing",
            Arrowed.said(over, 20, () => ({ made: {}, built: 0 })),
            " (0 placing its ground, 30 showing its row, 0 following it, 0 in what reads the"
            + " selection; 0 rows built, 0 made)");

        // A move ended, as its key carries it: its parts, how long it
        // took and its words, none for a quick one.
        const none = () => ({ made: {}, built: 0 });
        const stalled = Arrowed.begun(0, {}, 0);
        Arrowed.spent(stalled, "showing", 0, 150);
        const stall = Arrowed.ended(stalled, 153, none);
        const words = "0 placing its ground, 150 showing its row, 0 following it, 3 in what reads"
            + " the selection; 0 rows built, 0 made";
        Expect.same("a move ended carries its parts, how long it took and its words",
            stall, { parts: "showing", took: 153, spoken: words });
        const brief = Arrowed.ended(quick, 103, none);
        Expect.same("a quick move ended carries no words", brief,
            { parts: "placing", took: 3, spoken: "" });

        // A frame's line is about its newest key (`at`) wherever that key
        // is said at all, a slow move of a key before it said as that
        // key's. A key that moved nothing, as a letter, carries none.
        const before = `a key before it in its frame moved in 153 ms: ${words}`;
        Expect.same("a frame of one key says its move plainly",
            Arrowed.framed([stall], true), { parts: "showing", at: 0, said: ` (${words})` });
        Expect.same("a frame's newest key says its own move, and how many keys it drew",
            Arrowed.framed([brief, stall], true),
            { parts: "showing", at: 1, said: ` (${words}; its frame drew 2 keys)` });
        Expect.same("a stall before a newest key that's felt is said as an earlier key's",
            Arrowed.framed([stall, brief], true),
            { parts: "placing", at: 1, said: ` (${before}; its frame drew 2 keys)` });
        Expect.same("and before a letter too, whose line stays its own",
            Arrowed.framed([stall, null], true),
            { parts: "showing", at: 1, said: ` (${before}; its frame drew 2 keys)` });

        // A held arrow's repeat drawn in the stalled move's frame is quick
        // to it, so no line of its own is written: the line is then about
        // the key whose move took longest, and says it plainly.
        Expect.same("a stall before a newest key too quick to be said takes the line",
            Arrowed.framed([stall, brief], false),
            { parts: "placing", at: 0, said: ` (${words}; its frame drew 2 keys)` });
        Expect.same("and before a letter too quick to be said",
            Arrowed.framed([stall, null], false),
            { parts: "showing", at: 0, said: ` (${words}; its frame drew 2 keys)` });
        Expect.same("a stalled newest key keeps its line though it wasn't felt",
            Arrowed.framed([brief, stall], false),
            { parts: "showing", at: 1, said: ` (${words}; its frame drew 2 keys)` });

        // Where two moves of a frame say something the slowest is said
        // first, the line's own key's as its own where it isn't, another
        // key's as before it or after, and a third is left unsaid.
        const slowish = Arrowed.begun(0, {}, 0);
        Arrowed.spent(slowish, "following", 0, 9);
        const lesser = Arrowed.ended(slowish, 9, none);
        const least = Arrowed.ended(slowish, 10, none);
        const less = "0 placing its ground, 0 showing its row, 9 following it, 0 in what reads the"
            + " selection; 0 rows built, 0 made";
        const more = less.replace("0 in what", "1 in what");
        Expect.same("the slowest is said first, then the felt newest key's as its own",
            Arrowed.framed([stall, lesser], true), { parts: "following", at: 1,
                said: ` (${before}; and its own: ${less}; its frame drew 2 keys)` });
        Expect.same("the line the stall takes says the other as a key after it",
            Arrowed.framed([stall, lesser], false), { parts: "following", at: 0,
                said: ` (${words}; and a key after it in its frame moved in 9 ms: ${less};`
                    + " its frame drew 2 keys)" });
        Expect.same("the next slowest is said as a key before the newest, a third unsaid",
            Arrowed.framed([lesser, least, stall], true), { parts: "showing", at: 2,
                said: ` (${words}; and a key before it in its frame moved in 10 ms: ${more};`
                    + " its frame drew 3 keys)" });
        Expect.same("quick moves say nothing, and the line stays the newest key's",
            Arrowed.framed([brief, brief], false), { parts: "placing", at: 1, said: "" });
        Expect.same("a frame of letters names no parts and says nothing",
            Arrowed.framed([null, null], false), { parts: null, at: 1, said: "" });
    }
}

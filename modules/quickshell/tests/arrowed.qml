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

        // A quick move says nothing, and asks nothing of the sources.
        const quick = Arrowed.begun(100, { on: 1 }, 0);
        Arrowed.spent(quick, "placing", 100, 101);
        let asked = 0;
        const ending = () => {
            asked += 1;
            return { made: { on: 1 }, built: 0 };
        };
        Expect.same("a move under eight ms says nothing and reads no tally",
            [Arrowed.said(quick, 107.9, ending), asked], ["", 0]);
        Expect.same("one of eight says its parts",
            [Arrowed.said(quick, 108, ending).startsWith(" (1 placing its ground, "), asked],
            [true, 1]);

        // No move under way, as when a search selects a row, a part is kept
        // nowhere and nothing throws.
        Arrowed.spent(null, "placing", 0, 5);
        Expect.same("parts overrunning the move leave no rest below nothing",
            Arrowed.said(Object.assign(Arrowed.begun(0, {}, 0), { parts: { showing: 30 } }), 20,
                () => ({ made: {}, built: 0 })),
            " (0 placing its ground, 30 showing its row, 0 following it, 0 in what reads the"
            + " selection; 0 rows built, 0 made)");
    }
}

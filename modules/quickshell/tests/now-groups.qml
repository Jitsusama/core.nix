// The order Now lists what's on in, run in Qt's own JavaScript engine, the
// one the shell runs it in. The `now-lists-by-group` check copies NowGroups.js
// beside this file and runs `qml -platform offscreen now-groups.qml`. The
// rows are one of every group Now has, named as their pieces name them.
// Then what Now reads of a piece's acts to keep its row by: each thing the
// launcher makes of an act, so a row is made again when one changes.
import QtQuick
import "NowGroups.js" as Groups

QtObject {
    // A test that throws ends as a failure, rather than leaving qml running.
    Component.onCompleted: {
        try {
            run();
        } catch (error) {
            console.warn(`the test threw: ${error}`);
            Qt.exit(1);
        }
    }

    function names(rows) {
        return rows.map(row => row.name).join(", ");
    }

    function run() {
        const failures = [];
        const expect = (name, got, want) => {
            if (got !== want)
                failures.push(`${name}: "${got}", not "${want}"`);
        };

        // What wants Joel leads, then what reaches other people, what's
        // playing and the modes left on, A to Z within each.
        const every = [
            { group: "leftOn", name: "Keep Awake" },
            { group: "playing", name: "Playing" },
            { group: "onAir", name: "In a Call" },
            { group: "wants", name: "For You" },
            { group: "leftOn", name: "Do Not Disturb" },
            { group: "wants", name: "Notices" },
            { group: "onAir", name: "Camera" }
        ];
        expect("every group, in its place", names(Groups.ordered(every)),
            "For You, Notices, Camera, In a Call, Playing, Do Not Disturb, Keep Awake");

        // A name is read as Joel reads it, its numbers by their value and
        // its case aside.
        expect("names as Joel reads them", names(Groups.ordered([
            { group: "wants", name: "pi 10" },
            { group: "wants", name: "Pi 9" }
        ])), "Pi 9, pi 10");

        // A group Now doesn't know goes last, never ahead of what wants
        // Joel.
        expect("an unknown group goes last", names(Groups.ordered([
            { group: "elsewhere", name: "Aardvark" },
            { group: "leftOn", name: "Keep Awake" },
            { group: "wants", name: "For You" }
        ])), "For You, Keep Awake, Aardvark");

        // The rows given stay as they were, since the launcher keeps them.
        const given = [{ group: "leftOn", name: "B" }, { group: "wants", name: "A" }];
        Groups.ordered(given);
        expect("the rows given stay as they were", names(given), "B, A");

        // A piece's acts are read by all the launcher makes of each, so a
        // row kept by that reading is made again when any of it changes,
        // and never for what it runs, which is made anew each time.
        const act = { name: "Show Notices", side: "3 held", glyph: "bell",
            chord: [{ text: "Super" }, { text: "N" }], stays: false, verb: "show",
            into: "notices", run: () => 1 };
        const read = acts => JSON.stringify(Groups.actsRead(acts));
        const changed = { name: "Show Them", side: "4 held", glyph: "inbox",
            chord: [{ text: "Super" }, { text: "M" }], stays: true, verb: "see", into: "forYou" };
        for (const field of Object.keys(changed)) {
            expect(`an act whose ${field} changed reads apart`,
                read([Object.assign({}, act, { [field]: changed[field] })]) === read([act]),
                false);
        }
        expect("an act that runs another way reads the same",
            read([Object.assign({}, act, { run: () => 2 })]), read([act]));
        expect("an act saying only its name is read whole", read([{ name: "End It Now" }]),
            JSON.stringify([["End It Now", "", "", [], false, "", ""]]));
        expect("a piece with no acts reads as none", read(undefined), "[]");

        for (const failure of failures)
            console.warn(failure);
        Qt.exit(failures.length === 0 ? 0 : 1);
    }
}

// How a place tells the launcher only the rows that changed, run in Qt's
// own JavaScript engine, the one the shell runs it in. The
// `the-launcher-is-told-only-the-rows-that-changed` check copies
// launcher/RowsTold.js and tests/lib/Expect.js beside this file and runs
// `qml -platform offscreen rows-told.qml` over rows made up here: a row's
// line says each thing it shows in its place; a telling of the very rows
// works no line out and says nothing changed; a row made again, moved,
// gone or new is told, and only its line worked out; what a row is is read
// at each telling; and the lines of rows that went are let go.
import QtQuick
import "launcher/RowsTold.js" as RowsTold
import "Expect.js" as Expect

QtObject {
    Component.onCompleted: Expect.run(cases)

    readonly property string between: "\u241f"

    // A row as a place makes one, what it is read as it's asked, from
    // `windows`, which a case moves.
    property var windows: ({})
    function row(key, name) {
        const made = { key: key, name: name, verb: "open", side: "active", note: "about it",
            glyph: "g" };
        Object.defineProperty(made, "is", { enumerable: true,
            get: () => windows[key] ?? `quest:${key}` });
        return made;
    }

    // What a telling did: how many lines it worked out, whether it said
    // anything changed, and how many keys it keeps.
    function did(telling) {
        return [telling.worked, telling.changed, telling.count];
    }

    function cases() {
        const whole = RowsTold.own({ is: "a", key: "b", name: "c", verb: "d", side: "e",
            count: "f", note: "g", glyph: "h", depth: 2 });
        Expect.same("a row's line says each thing it shows in its place", whole,
            ["a", "b", "c", "d", "e", "f", "g", "h", 2].join(between));
        Expect.same("and nothing for what it lacks", RowsTold.own({}),
            ["", "", "", "", "", "", "", "", 0].join(between));
        Expect.same("a side that counts by itself is said by its widest",
            RowsTold.own({ key: "b", side: "e", sideWidest: "wide", counts: () => 1 }),
            ["", "b", "", "", "wide", "", "", "", 0].join(between));

        const [one, two, three] = [row("1", "one"), row("2", "two"), row("3", "three")];
        const first = RowsTold.told(RowsTold.none(), [one, two, three]);
        Expect.same("the first telling works out each line and says they changed", did(first),
            [3, true, 3]);
        Expect.same("each line kept is the line its row would say",
            first.lines, [one, two, three].map(each => RowsTold.own(each)));
        Expect.same("and as one they're what a place's rows are compared by",
            RowsTold.whole(first), first.lines.join("\u241e"));

        const again = RowsTold.told(first, [one, two, three]);
        Expect.same("the very rows in a new list work no line out and change nothing",
            did(again), [0, false, 3]);

        const remade = row("2", "two");
        const same = RowsTold.told(again, [one, remade, three]);
        Expect.same("a row made again saying the same has its line worked out, nothing changed",
            did(same), [1, false, 3]);
        const renamed = row("2", "two, renamed");
        const other = RowsTold.told(same, [one, renamed, three]);
        Expect.same("one made again saying another thing is told, its line alone worked out",
            [did(other), other.lines[1] === RowsTold.own(renamed)], [[1, true, 3], true]);

        windows = { 3: "window:7" };
        const moved = RowsTold.told(other, [one, renamed, three]);
        Expect.same("what a row is, moved with no row made again, is told from that row's line",
            [did(moved), moved.lines[2]], [[1, true, 3], RowsTold.own(three)]);
        Expect.same("and the line starts with what it is now", moved.lines[2].split(between)[0],
            "window:7");

        const swapped = RowsTold.told(moved, [renamed, one, three]);
        Expect.same("two rows in each other's places are told, no line worked out",
            [did(swapped), swapped.lines[0] === RowsTold.own(renamed)], [[0, true, 3], true]);

        const fewer = RowsTold.told(swapped, [renamed, one], 1);
        Expect.same("a row gone is told, its line kept while one is spared for it",
            [did(fewer), "3" in fewer.by], [[0, true, 3], true]);
        const four = row("4", "four");
        const pruned = RowsTold.told(fewer, [renamed, one, four], 0);
        Expect.same("a row more than is spared for, the lines of rows that went are let go",
            [did(pruned), Object.keys(pruned.by).sort()], [[1, true, 3], ["1", "2", "4"]]);
        const kept = RowsTold.told(pruned, [renamed, one, four], 0);
        Expect.same("and the lines left still spare the work", did(kept), [0, false, 3]);

        const twin = row("1", "one's twin");
        const twins = RowsTold.told(kept, [one, twin]);
        Expect.same("two rows under one key each say their own line",
            twins.lines, [RowsTold.own(one), RowsTold.own(twin)]);
        Expect.same("and by key the first row's is the one kept for a step",
            RowsTold.byKey(twins)["1"], RowsTold.own(one));
        const twinsAgain = RowsTold.told(twins, [one, twin]);
        Expect.same("told again they change nothing, though each line is worked out",
            [twinsAgain.changed, twinsAgain.worked > 0], [false, true]);

        const loose = RowsTold.told(RowsTold.none(), [{ name: "no key" }, { key: "__proto__" }]);
        Expect.same("a row with no key, or one named as an object's own, is kept as any",
            [did(loose), loose.lines], [[2, true, 2],
                [RowsTold.own({ name: "no key" }), RowsTold.own({ key: "__proto__" })]]);
    }
}

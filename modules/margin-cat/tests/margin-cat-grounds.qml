// The ground the margin's ledge keeps under it as windows change (Joel,
// 2026-12-16 19:24Z: "the puppy is not racing across the screen, he
// jumps up and down from the top"; 2026-12-14: "I want to make sure that
// things don't ever just pop into view, I want them to be brought in"):
// another top under the row at its level is the row's, and with none the
// row goes down with her as one piece, as MarginCatGrounds.js has it, in
// Qt's own engine. margin-cat-ledge-view.qml holds that the view does so.
import QtQuick
import "Cases.js" as Cases
import "MarginCatGrounds.js" as Grounds

QtObject {
    Component.onCompleted: {
        const failures = Cases.failed(expect => {
            stands(expect);
            lands(expect);
            sinks(expect);
        });
        for (const failure of failures)
            console.warn(failure);
        Qt.exit(failures.length === 0 ? 0 : 1);
    }

    // The screen a real niri played it on, 1,438 by 888: her half-width
    // window, then the same one taken into the third beside it as its
    // lower row, the third's own window the upper row.
    readonly property var half: ({ left: 735, top: 32, width: 671 })
    readonly property var upper: ({ left: 968, top: 32, width: 436 })
    readonly property var lower: ({ left: 968, top: 460, width: 436 })
    readonly property var west: ({ left: 32, top: 32, width: 671 })
    readonly property var ground: Grounds.floor(1438, 888)
    // The row as it lay by her seat at 1,054: pile and puppy to her left.
    readonly property var spans: ({ from: 962, to: 1086 })

    function stands(expect: var): void {
        expect("its own tile on the glass yet is its ground, whatever else is there",
            Grounds.under([west, half], half, spans), half);
        expect("her window taken into a column: the column's upper row lies under the row "
            + "at its level, and is its ground",
            Grounds.under([west, upper, lower], half, spans), upper);
        expect("a top eight pixels short of the row's end holds it yet, one further doesn't",
            [Grounds.under([{ left: 968, top: 32, width: 110 }], half, spans) !== null,
                Grounds.under([{ left: 968, top: 32, width: 109 }], half, spans)],
            [true, null]);
        expect("a top at another level, or under a part of the row only, is no ground",
            [Grounds.under([lower], half, spans), Grounds.under([west], half, spans)],
            [null, null]);
        expect("no tiles said, nothing is known gone: it stands on its own",
            [Grounds.under(undefined, half, spans), Grounds.gone(undefined, half, spans)],
            [half, false]);
        expect("the floor stands whatever is on the glass",
            Grounds.under([west], ground, spans), ground);
        expect("its ground is gone only where tiles are said and none holds it",
            [Grounds.gone([west, half], half, spans), Grounds.gone([west], half, spans),
                Grounds.gone([west, upper, lower], half, spans)],
            [false, true, false]);
    }

    function lands(expect: var): void {
        expect("her lone window closed: nothing under the row but the floor",
            Grounds.lands([], spans, 32, ground), ground);
        expect("the highest top lower than its own under all the row is where it lands",
            Grounds.lands([west, lower, { left: 900, top: 700, width: 400 }], spans, 32, ground),
            lower);
        expect("a top beside the row, or at its own level, is none to land on",
            Grounds.lands([west, upper], spans, 32, ground), ground);
    }

    function sinks(expect: var): void {
        const kept = { up: true, grounded: false, drawn: { x: 1054, y: 0 } };
        const falls = { place: { x: 1054, y: 212 }, moving: false, sliding: false, held: false };
        expect("its ground gone and she straight under where it's drawn: it goes down as "
            + "far as she has", Grounds.sinks(kept, falls), 212);
        expect("its ground standing, it goes nowhere",
            Grounds.sinks(Object.assign({}, kept, { grounded: true }), falls), 0);
        expect("nothing up on it, there's nothing to go down",
            Grounds.sinks(Object.assign({}, kept, { up: false }), falls), 0);
        expect("she's gone aside, as on a walk or by a window's side: it keeps where it is",
            Grounds.sinks(kept, Object.assign({}, falls, { place: { x: 1060, y: 212 } })), 0);
        expect("she's over it, never under: it's never raised",
            Grounds.sinks(kept, Object.assign({}, falls, { place: { x: 1054, y: -20 } })), 0);
        expect("as her workspace slides it goes with the glass, not with her",
            Grounds.sinks(kept, Object.assign({}, falls, { sliding: true })), 0);
    }
}

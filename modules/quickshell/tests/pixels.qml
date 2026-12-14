// How a pixel mark (the empty places' cat) is laid on a screen, run in Qt's
// own JavaScript engine, the one the shell runs it in. The
// `the-cat-is-drawn-in-whole-pixels` check copies modules/quickshell/Pixels.js
// beside this file and runs `qml -platform offscreen pixels.qml`.
import QtQuick
import "Pixels.js" as Pixels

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

    function run() {
        const failures = [];
        const check = (what, got, want) => {
            if (JSON.stringify(got) !== JSON.stringify(want))
                failures.push(`${what}: ${JSON.stringify(got)}, not ${JSON.stringify(want)}`);
        };

        check("a row with no ink is no run", Pixels.toned(["....", ""]), []);
        check("a drawing in shades is a run for each stretch of one shade, clear left out",
            Pixels.toned([".@##=", "@oo.@", ".....", ""]),
            [{ x: 1, y: 0, across: 1, tone: "@" }, { x: 2, y: 0, across: 2, tone: "#" },
                { x: 4, y: 0, across: 1, tone: "=" }, { x: 0, y: 1, across: 1, tone: "@" },
                { x: 1, y: 1, across: 2, tone: "o" }, { x: 4, y: 1, across: 1, tone: "@" }]);

        // The cat's 28 logical pixels, seven eighths of the gap's 32, over her
        // 32: one of the screen's pixels to each of hers at 1 and at 1.5 and
        // two at 2, as she's drawn in the margin (MarginCat.js's pixel), so
        // the empty places' cat is the margin's at the margin's size (Joel,
        // 2026-12-14: "higher fidelity pixel art").
        check("the empty places' cat is drawn at the margin's cat's own size at each scale",
            [1, 1.5, 2].map(ratio => Pixels.cell(Pixels.sits(32), 32, ratio)), [1, 1, 2]);
        check("which is seven eighths of the gap, as she sits in it", Pixels.sits(32), 28);
        check("never none", Pixels.cell(1, 32, 1), 1);

        // At 1.5 a logical pixel is a pixel and a half, so one at 11 starts
        // halfway through the screen's 16th pixel.
        const whole = (at, ratio) => {
            const pixels = (at + Pixels.snap(at, ratio)) * ratio;
            return Math.abs(pixels - Math.round(pixels)) < 1e-9;
        };
        check("a drawing moves to start on one of the screen's pixels",
            [[11, 1.5], [7.25, 1.5], [3.9, 2], [10, 1.5]].map(([at, ratio]) => whole(at, ratio)),
            [true, true, true, true]);
        check("by less than one, and not at all where it already does",
            [Math.abs(Pixels.snap(11, 1.5)) < 1, Pixels.snap(10, 1.5), Pixels.snap(10.5, 2)],
            [true, 0, 0]);

        if (failures.length > 0) {
            failures.forEach(failure => console.warn(`FAIL ${failure}`));
            Qt.exit(1);
        } else {
            Qt.exit(0);
        }
    }
}

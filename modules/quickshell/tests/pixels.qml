// How a pixel mark (the empty places' cat) is laid on a screen, and how a
// drawing that changes keeps the ones it showed laid (PixelCells.qml), run
// in Qt's own engine, the one the shell runs them in. The
// `the-cat-is-drawn-in-whole-pixels` check copies modules/quickshell/Pixels.js
// and PixelCells.qml beside this file and runs
// `qml -platform offscreen pixels.qml`.
import QtQuick
import "Pixels.js" as Pixels

QtObject {
    id: test

    // A drawing that changes, as her screen makes the cat's.
    readonly property Component changing: Component {
        PixelCells {}
    }

    // Each place of a changing drawing, and a place's rectangles, as
    // lists: its Repeaters stand among them and are left out.
    function among(parent: Item, named: string): var {
        const found = [];
        for (let at = 0; at < parent.children.length; at++) {
            if (parent.children[at][named] !== undefined)
                found.push(parent.children[at]);
        }
        return found;
    }

    // The rectangles of the one place shown, each as where it is, how
    // big and in what colour; null unless exactly one place is shown.
    function shown(drawing: Item): var {
        const seen = among(drawing, "index").filter(place => place.visible);
        return seen.length !== 1 ? null : among(seen[0], "modelData")
            .map(cell => [cell.x, cell.y, cell.width, cell.height, `${cell.color}`]);
    }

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

        // The drawings a thing kept laid, and the turn each was last shown at.
        const dozen = Array.from({ length: Pixels.KEPT }, (_, at) => `drawing ${at}`);
        const turns = dozen.map((_, at) => at + 1);
        check("a drawing kept laid is shown from its own place",
            Pixels.kept(dozen, turns, "drawing 7"), 7);
        check("a new one takes a place never used while there is one",
            Pixels.kept(dozen.slice(0, 5), turns.slice(0, 5), "another"), 5);
        check("and past a dozen the place shown longest ago, not the first",
            Pixels.kept(dozen, turns.map((turn, at) => at === 3 ? 0 : turn), "another"), 3);

        // Her walk's drawings round and round: each is a new array every
        // time it's turned (MarginCat.turned), and each was let go and made
        // again at every change, about a thousand rectangles a second of a
        // walk (Joel's laptop, 2026-12-18: half the shell's own thread).
        const stride = Array.from({ length: 8 }, (_, at) => [`@${".".repeat(at)}#`, ".oo"]);
        // Three shades by name, as a rectangle says them back: no look of
        // the shell's own, which the theme keeps.
        const [red, lime, blue] = ["red", "lime", "blue"].map(name => `${Qt.color(name)}`);
        const cat = changing.createObject(null, {
            rows: stride[0],
            tones: { "@": "red", "#": "lime" },
            other: "blue",
            cell: 2
        });
        check("a drawing is its runs, each cell the size asked, in its shade or the other",
            shown(cat),
            [[0, 0, 2, 2, red], [2, 0, 2, 2, lime], [2, 2, 4, 2, blue]]);
        const first = among(among(cat, "index").find(place => place.visible), "modelData")[0];
        const rounds = [];
        for (let round = 0; round < 5; round++) {
            stride.forEach(rows => {
                cat.rows = rows.slice();
                rounds.push(shown(cat)?.length === Pixels.toned(rows).length);
            });
        }
        check("each drawing of a stride is shown whole, and it alone, at every change",
            rounds.every(whole => whole), true);
        check("five rounds of a stride lay its eight drawings once each", cat.laid, 8);
        cat.rows = stride[0].slice();
        check("and shown again a drawing is the rectangles first made for it",
            among(among(cat, "index").find(place => place.visible), "modelData")[0] === first,
            true);
        for (let more = 0; more < Pixels.KEPT - 8; more++)
            cat.rows = [`o${".".repeat(more)}o`];
        cat.rows = stride[1];
        check("a dozen drawings are all kept laid", cat.laid, Pixels.KEPT);
        cat.rows = ["@@@@"];
        cat.rows = stride[1];
        check("a thirteenth takes the place of the one shown longest ago, no other's",
            cat.laid, Pixels.KEPT + 1);
        cat.rows = stride[2];
        check("which is laid again when it's next shown", [cat.laid, shown(cat)],
            [Pixels.KEPT + 2,
                [[0, 0, 2, 2, red], [6, 0, 2, 2, lime], [2, 2, 4, 2, blue]]]);
        cat.destroy();

        if (failures.length > 0) {
            failures.forEach(failure => console.warn(`FAIL ${failure}`));
            Qt.exit(1);
        } else {
            Qt.exit(0);
        }
    }
}

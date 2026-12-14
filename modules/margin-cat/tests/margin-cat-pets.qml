// How the margin cat is drawn, and petted and picked up with the mouse
// (MarginCat.js), in Qt's own
// JavaScript engine, the one the shell runs it in, with the theme's own
// drawings of it sitting, leaning and swatting. The
// `the-margin-cat-sits-above-its-column` check copies modules/margin-cat's
// scripts beside this file, with those drawings as MarginCatDrawings.js, and
// runs `qml -platform offscreen margin-cat-pets.qml`.
import QtQuick
import "MarginCat.js" as MarginCat
import "MarginCatDrawings.js" as Drawings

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
        const expect = (name, got, want) => {
            if (JSON.stringify(got) !== JSON.stringify(want))
                failures.push(`${name}: ${JSON.stringify(got)}, not ${JSON.stringify(want)}`);
        };
        shaded(expect);
        strokes(expect);
        rests(expect);
        leans(expect);
        swats(expect);
        held(expect);
        for (const failure of failures)
            console.warn(failure);
        Qt.exit(failures.length === 0 ? 0 : 1);
    }

    // Drawn finer and in shades (Joel, 2026-12-14: "higher fidelity pixel
    // art, and preferly in a few shades"): each letter of a drawing names a
    // shade, which the shell mixes from the theme's voice.
    function shaded(expect) {
        const letters = drawing => Array.from(new Set(drawing.join(""))).sort().join("");
        expect("sitting, it's drawn in six shades and clear, a letter each",
            letters(Drawings.poses.sitting), "#'+.=@o");
        const all = Object.values(Drawings.poses).concat(Object.values(Drawings.pixels));
        const square = MarginCat.CELLS * MarginCat.FINE;
        expect("and each drawing of it, its yarn and the puppy in those alone, 24 pixels square",
            [square, all.filter(drawing => /[^#'+.=@o]/.test(drawing.join(""))
                || drawing.length !== square || drawing.some(row => row.length !== square))],
            [24, []]);
    }

    // Petted with the mouse (VKCF3Z, b8fc852e): a pointer that moved onto
    // it as it sits, never one it walked or sat down under, nor one passing
    // over, which leaves before the pet's 300 ms.
    function strokes(expect) {
        const hand = { x: 405, y: 7 };
        expect("a pointer moved onto it as it sits strokes it",
            [MarginCat.strokes(null, hand, 5000), MarginCat.strokes({ x: 404, y: 7 }, hand, 5000)],
            [true, true]);
        expect("never one it came to under, still where it was",
            [MarginCat.strokes(null, hand, -1), MarginCat.strokes(null, hand, 50),
                MarginCat.strokes({ x: 405, y: 7 }, hand, 5000)],
            [false, false, false]);
        expect("resting on it 300 ms, and leaning 600 ms after it goes",
            [MarginCat.PETS, MarginCat.PETTED], [300, 600]);
    }

    // When its rest begins, which a pet waits on: on niri's answer for the
    // first frame synced after it sat, never one a walk began, and never
    // by asking for frame after frame (2026-11-24, #6382's rounds).
    function rests(expect) {
        // It sat at 1000 ms with 40 frames begun. A frame's times are its
        // sync's, above the 0 timesOf gives one rendered without a sync,
        // except in the case that holds that 0 and the three fed {}, a
        // frame whose times were overwritten or never kept.
        const rest = (frame, synchronizing, asked) =>
            MarginCat.restFrom(frame, { synchronizing, asked }, 40, 1000);
        expect("a frame synced as it sat or after begins it, ask or none",
            [rest(41, 1000, true), rest(42, 1016.5, false)], ["begins", "begins"]);
        expect("one that took the ask but synced before it sat asks again, the 40th too",
            [rest(41, 999.9, true), rest(40, 998, true)], ["asks", "asks"]);
        expect("a walk's frame synced before it sat is only heard, the 40th too",
            [rest(40, 990, false), rest(39, 980, false)], ["waits", "waits"]);
        expect("one begun before the 40th that took an earlier sitting's ask is only heard",
            [rest(39, 990, true), rest(38, 970, true)], ["waits", "waits"]);
        expect("a frame rendered without a sync never begins it, as one synced before it sat",
            [rest(41, 0, true), rest(41, 0, false)], ["asks", "waits"]);
        expect("a walk's frame begun before the 40th, its times overwritten, is only heard",
            MarginCat.restFrom(39, {}, 40, 1000), "waits");
        expect("from the 40th on, one nothing was kept of begins it rather than asking on",
            [MarginCat.restFrom(40, {}, 40, 1000), MarginCat.restFrom(41, {}, 40, 1000)],
            ["begins", "begins"]);
    }

    // Its lean toward the hand (VKCF3Z, 10bacc58): only its head moves, so
    // it never hops away from the hand.
    function leans(expect) {
        expect("it leans toward the pointer's side",
            [MarginCat.leansTo(3, 16), MarginCat.leansTo(12, 16)], [-1, 1]);
        // Each a drawing of its own, on sitting's square, so nothing of it
        // is drawn from anywhere but where it sits.
        const sitting = Drawings.poses.sitting;
        const toLeft = MarginCat.leaning(-1, Drawings.poses);
        const toRight = MarginCat.leaning(1, Drawings.poses);
        const moved = (row, way) => way > 0 ? `.${row.slice(0, -1)}` : `${row.slice(1)}.`;
        expect("leaning either way, its body and tail are on sitting's pixels",
            [toLeft.slice(body), toRight.slice(body)], [sitting.slice(body), sitting.slice(body)]);
        // Its head from its ears down to its brow: the rows over its eyes.
        const brow = sitting.slice(0, eyes - 1);
        expect("and only its head a pixel down and toward the hand, eyes shut",
            [toLeft.slice(1, eyes), toRight.slice(1, eyes),
                /'o/.test(toLeft.concat(toRight).join(""))],
            [brow.map(row => moved(row, -1)), brow.map(row => moved(row, 1)), false]);
    }

    // The rows of sitting's drawing its open eyes begin on, its head ends
    // above, and its body is all there is from: what a lean and a swat
    // leave where they are.
    readonly property int eyes: 8
    readonly property int neck: 13
    readonly property int body: 16

    // A swat (VKCF3Z, 73c59942): a pointer crossing it on its way elsewhere,
    // gone before a pet would lean it in, has it swat after it now and then,
    // never so often it nags, and never as it dozes.
    function swats(expect) {
        const rolls = Array.from({ length: 100 }, (_, i) => i / 100);
        expect("a pointer crossing it swats about one time in three",
            rolls.filter(roll => MarginCat.swats(true, 30000, false, roll)).length, 34);
        expect("never one that stopped on it, never twice within 20 s, never asleep",
            [MarginCat.swats(false, 30000, false, 0), MarginCat.swats(true, 19999, false, 0),
                MarginCat.swats(true, 20000, false, 0), MarginCat.swats(true, 30000, true, 0)],
            [false, false, true, false]);
        // On the screen a swat ran 83 ms past its hold, from the paw's
        // first frame to the sit, at 60 Hz and at 120 (VKCF3Z, 38d40d08: 283
        // ms with a 200 ms hold), and the paw must be back within 250.
        expect("its paw is back down within 250 ms of showing", MarginCat.SWATS + 83 <= 250,
            true);
        // Each a drawing of its own, on sitting's square.
        const sitting = Drawings.poses.sitting;
        const toLeft = MarginCat.swatting(-1, Drawings.poses);
        const toRight = MarginCat.swatting(1, Drawings.poses);
        expect("swatting either way, its body and tail are on sitting's pixels",
            [toLeft.slice(neck), toRight.slice(neck)], [sitting.slice(neck), sitting.slice(neck)]);
        // Its paw is what's drawn that sitting draws otherwise, by columns.
        const paw = drawing => drawing.slice(0, neck).reduce((lit, row, r) => lit.concat(row
            .split("").map((letter, c) => letter !== "." && sitting[r][c] !== letter ? c : -1)
            .filter(c => c >= 0)), []);
        // Its head's edges: its outline's first and last columns, over its neck.
        const head = sitting.slice(0, neck - 1)
            .map(row => [row.indexOf("@"), row.lastIndexOf("@")]);
        const left = Math.min(...head.map(ends => ends[0]));
        const right = Math.max(...head.map(ends => ends[1]));
        expect("a paw raised toward the side it left by, at its head's edge, the rest unmoved",
            [paw(toLeft).length > 0 && paw(toLeft).every(c => c <= left),
                paw(toRight).length > 0 && paw(toRight).every(c => c > right),
                toLeft.slice(0, neck).map(row => row.slice(left + 1)),
                toRight.slice(0, neck).map(row => row.slice(0, right + 1))],
            [true, true, sitting.slice(0, neck).map(row => row.slice(left + 1)),
                sitting.slice(0, neck).map(row => row.slice(0, right + 1))]);
    }

    // Picked up by Joel's hand (VKCF3Z, 9ead6710; Joel, 2026-11-12: "i want
    // to be able to also use my mouse to engage with my animals."): it hangs
    // by its scruff under the pointer, wholly on the screen; and it's over
    // the windows while held and as it falls, then as the ledge it landed
    // on says, then by its seat.
    function held(expect) {
        const at = { cell: 1, wide: 8, tall: 8, across: 1000, height: 600 };
        expect("held by the scruff, it hangs under the pointer, wholly on the screen",
            [MarginCat.held({ x: 100, y: 50 }, at), MarginCat.held({ x: 1, y: 0 }, at),
                MarginCat.held({ x: 999, y: 599 }, at)],
            [{ x: 96.5, y: 49.5 }, { x: 0, y: 0 }, { x: 992, y: 592 }]);
        const tiled = { floats: false };
        const floating = { floats: true };
        expect("over the windows held and falling, then by its landing, then its seat",
            [MarginCat.inFront({ holds: true, seat: tiled }),
                MarginCat.inFront({ falls: true, landed: tiled }),
                MarginCat.inFront({ landed: tiled, seat: floating }),
                MarginCat.inFront({ landed: floating, seat: tiled }),
                MarginCat.inFront({ landed: null, seat: floating }),
                MarginCat.inFront({ seat: floating, leaving: true }),
                MarginCat.inFront({ seat: tiled, leaving: true, aboard: true })],
            [true, true, false, true, true, false, true]);
        expect("its scruffed drawing hangs whole, as wide as it sits",
            [Drawings.poses.scruffed?.length, Drawings.poses.scruffed?.every(row =>
                row.length === Drawings.poses.sitting.length)],
            [MarginCat.CELLS * MarginCat.FINE, true]);
        // The GPU rig, 2026-11-16: let go, its first frame before its first
        // step drew it sitting in the air, between the scruff and the fall.
        expect("scruffed while held, falling from the frame it's let go, then as its walk",
            [MarginCat.fromHand(true, false, null), MarginCat.fromHand(false, true, null),
                MarginCat.fromHand(false, true, { beat: "falls" }),
                MarginCat.fromHand(false, false, null)],
            ["scruffed", "falling", null, null]);
        // The GPU rig, 2026-11-16: wanting only its own tile while held, it
        // knew no column under Joel's hand and fell past a lower top.
        expect("every tile is wanted while it's held, as while it travels, and only then",
            [MarginCat.travels({ holding: true }), MarginCat.travels({ going: true }),
                MarginCat.travels({ going: true, handsBack: true }),
                MarginCat.travels({ moving: true }), MarginCat.travels({ resting: true }),
                MarginCat.travels({})],
            [true, true, false, true, true, false]);
    }
}

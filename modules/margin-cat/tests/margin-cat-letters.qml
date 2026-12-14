// The letters beside the margin's cat and the puppy on duty (Joel,
// 2026-12-14, of the letters, the puppy and the corner's things: "i
// actually like that quite a bit more than what i have now"), as
// MarginCatLetters.js lays and shows them, in Qt's own engine, with the
// theme's own drawings of the letter and the puppy: where each lies, whole
// and counted at a glance, how each comes up from behind the windows' edge
// and goes back down, the puppy's coming, its stand and its leave, and
// what her plays keep off.
import QtQuick
import "Cases.js" as Cases
import "MarginCat.js" as MarginCat
import "MarginCatDrawings.js" as Drawings
import "MarginCatLetters.js" as Letters
import "MarginCatPlays.js" as Plays

QtObject {
    // Cases.js runs them and keeps each that fails or throws, so qml ends failed on one.
    Component.onCompleted: {
        const failures = Cases.failed(expect => {
            lies(expect);
            sides(expect);
            leans(expect);
            rises(expect);
            duty(expect);
            seats(expect);
            plays(expect);
        });
        for (const failure of failures)
            console.warn(failure);
        Qt.exit(failures.length === 0 ? 0 : 1);
    }

    // A cat 32 across, a pixel of its drawing a pixel of the screen, its
    // middle at 400 on a window across the whole of a screen 1,000 wide,
    // its feet 2 over the window's top edge at 34, with `more` over that.
    function sat(more) {
        return Object.assign({
            seat: { x: 384, y: 0 }, wide: 32, tall: 32, pixel: 1, air: 2,
            column: { left: 0, top: 34, width: 1000 }, across: 1000, corner: null,
            count: 0, duty: false, past: false
        }, more ?? {});
    }

    // How long a thing takes to rise and to sink, as the theme's motion has
    // them, and the row as it lies whole.
    readonly property var pace: ({ rises: 150, sinks: 100, slowdown: 1 })

    function lying(count, onDuty) {
        return Letters.shows(Letters.bare(), { laid: true, count, duty: onDuty }, pace).done;
    }

    // Each millisecond of a showing, as the screen would draw it.
    function frames(showing) {
        return Array.from({ length: Math.ceil(showing.ends) + 1 },
            (_, t) => Letters.frame(showing, t));
    }

    // The columns of a drawing's row that are inked.
    function inked(row) {
        return Array.from(row).map((pixel, x) => (pixel === "." ? -1 : x)).filter(x => x >= 0);
    }

    // The row beside her: a letter for each thing that's for him, whole,
    // on her ground line in her own pixels.
    function lies(expect) {
        const row = count => Letters.laid(sat({ count }));
        expect("a letter for each thing that's for him, up to four",
            [0, 1, 2, 3, 4, 5, 9].map(count => row(count).letters.length), [0, 1, 2, 3, 4, 4, 4]);
        expect("the first begins 14 pixels past her middle, each next 19 past the last",
            row(4).letters, [414, 433, 452, 471]);
        const letter = Drawings.things.letter;
        const ink = letter.map(inked).filter(row => row.length > 0);
        const left = Math.min(...ink.map(row => row[0]));
        const right = Math.max(...ink.map(row => row[row.length - 1]));
        expect("the letter's ink is where the row counts on it: 18 across, 11 on the ground line",
            [left, right, ink.length, inked(letter[letter.length - 1]).length > 0],
            [Letters.INK.left, Letters.INK.right, Letters.INK.tall, true]);
        const apart = row(4).letters.slice(1).map((x, i) => x + left - (row(4).letters[i] + right));
        expect("each whole, never overlapped: a pixel of air between two", apart, [2, 2, 2]);
        expect("on her ground line, drawn as high as she is and standing where she stands",
            [row(3).y, row(3).edge], [0, 34]);
        // Each letter begins a whole number of her pixels from her seat.
        // Her pixels are whole ones of the screen at 1.5 and at 2 and she
        // sits on one (margin-cat.qml), so each letter begins on one too.
        const whole = ratio => Letters.laid(sat({ seat: { x: 384 / ratio, y: 4 / ratio },
            wide: 32 / ratio, tall: 32 / ratio, pixel: 1 / ratio, air: 2 / ratio, count: 4 }))
            .letters.map(x => x * ratio);
        expect("each a whole number of her pixels from her seat, at 1.5 and at 2",
            [whole(1.5), whole(2)].map(all => all.every(x => Math.abs(x - Math.round(x)) < 1e-9)),
            [true, true]);
        expect("with no seat, in fullscreen, the overview or a shared screen, nothing lies",
            Letters.laid(sat({ seat: null, count: 3 })), null);
    }

    // On her right, or her left where only that side has the room, short
    // of the corner's things.
    function sides(expect) {
        const narrow = { left: 0, top: 34, width: 440 };
        expect("on her right where there's room", Letters.laid(sat({ count: 4 })).side, 1);
        expect("on her left where only that side has the room, as far from her",
            [Letters.laid(sat({ count: 4, column: narrow })).side,
                Letters.laid(sat({ count: 4, column: narrow })).letters],
            [-1, [354, 335, 316, 297]]);
        const tight = Letters.laid(sat({ count: 4, column: { left: 340, top: 34, width: 110 } }));
        expect("with room on neither side for all, as many as lie whole on the side with more",
            [tight.side, tight.fit, tight.letters], [-1, 2, [354, 335]]);
        // Things 50 pixels across stand 8 inside the right window's edge,
        // itself a gap of 32 from the screen's: their ink from 910.
        const corner = Letters.corner({ across: 1000, gap: 32, inside: 8, wide: 50, pixel: 1 });
        expect("the corner the made things stand in: across from 4 short of their ink, a gap deep",
            [corner, Letters.corner({ across: 1000, gap: 32, inside: 8, wide: 0, pixel: 1 })],
            [{ from: 906, below: 32 }, null]);
        const near = sat({ seat: { x: 838, y: 0 }, count: 4, corner });
        expect("short of the corner's things, the row lies on her other side",
            [Letters.laid(near).side, Letters.laid(sat({ count: 4, corner })).side], [-1, 1]);
        expect("on a window under the gap the corner takes no room from it",
            Letters.laid(Object.assign({}, near, { seat: { x: 838, y: 300 } })).side, 1);
        expect("she keeps off the corner and her row as she plays",
            [Letters.kept(near.seat, 1000, corner, Letters.laid(near).spans),
                Letters.kept({ x: 388, y: 300 }, 1000, corner, null)],
            [[{ from: 906, to: 1000 }, { from: 758, to: 835 }], []]);
        // A top 99 pixels past her middle: four letters fit closed up,
        // and with the puppy among them only three.
        const short = { left: 0, top: 34, width: 499 };
        const held = Letters.laid(sat({ count: 4, duty: true, column: short, side: 1 }));
        const free = Letters.laid(sat({ count: 4, duty: true, column: short }));
        expect("with some of it up the row keeps its side, as many as lie whole there",
            [held.side, held.fit, free.side, free.fit], [1, 3, -1, 4]);
        expect("the puppy coming, every letter goes down first, so the row takes either side",
            [Letters.wants(lying(2, false), true, true, { held, free }),
                Letters.wants(lying(3, true), true, true, { held, free }),
                Letters.wants(Letters.bare(), true, false, { held, free }),
                Letters.wants(lying(3, true), false, true, { held, free })],
            [{ laid: true, count: 4, duty: true, side: -1 },
                { laid: true, count: 3, duty: true, side: 1 },
                { laid: true, count: 4, duty: false, side: -1 },
                { laid: false, count: 0, duty: true, side: 1 }]);
        const over = Letters.shows(lying(2, false),
            { laid: true, count: 4, duty: true, side: -1 }, pace);
        const sided = name => Array.from(new Set(frames(over)
            .filter(frame => frame.beat === name).map(frame => frame.side)));
        expect("it changes sides only while all of it is down behind the edge",
            [sided("clears"), sided("comes"), over.done.side], [[1], [-1], -1]);
        expect("and what lies on either is on what she keeps off",
            [Letters.covers([{ from: 415, to: 473 }], 440, 24),
                Letters.covers([{ from: 415, to: 473 }], 391, 24),
                Letters.covers([], 440, 24)], [true, false, false]);
    }

    // The puppy on duty: its forepaws on the letter nearest her, the rest
    // of the row whole past it.
    function leans(expect) {
        const row = Letters.laid(sat({ count: 4, duty: true, past: true }));
        expect("its drawing begins 10 pixels past the first letter's, facing her",
            [row.puppy.leans - row.letters[0], row.puppy.facing], [10, -1]);
        const puppy = Drawings.poses.puppyPawsUp;
        const letter = Drawings.things.letter;
        // The letter's ink in the puppy's own columns, and the lowest row
        // the puppy is inked in over it.
        const over = inked(letter[letter.length - 2]).map(x => x - 10).filter(x => x >= 0);
        const paws = puppy.map(inked).map(cols => cols.filter(x => over.includes(x) && x < 11))
            .map((cols, y) => (cols.length > 0 ? y : -1)).filter(y => y >= 0);
        expect("its forepaws rest on that letter's top edge",
            [Math.max(...paws), letter.findIndex(line => inked(line).length > 0)], [21, 21]);
        const tail = Math.max(...puppy.map(inked).filter(cols => cols.length > 0)
            .map(cols => cols[cols.length - 1]));
        expect("the other letters lie whole past it, a pixel clear of its tail",
            [row.letters, row.letters[1] + Letters.INK.left - (row.puppy.leans + tail)],
            [[414, 446, 465, 484], 2]);
        // On all fours its nose is the first column drawn of it, four
        // clear before it in its square, and the letter's ink ends at
        // its 25th.
        const nose = pose => Math.min(...Drawings.poses[pose].map(inked)
            .filter(cols => cols.length > 0).map(cols => cols[0]));
        expect("bowing, it stands a step back, its nose at the letter's edge, the letter whole",
            [row.puppy.stands - row.letters[0], nose("puppyBowing"),
                row.puppy.stands + nose("puppyBowing") - (row.letters[0] + Letters.INK.right)],
            [20, 4, 0]);
        const left = Letters.laid(sat({ count: 2, duty: true, past: true,
            column: { left: 0, top: 34, width: 440 } }));
        expect("on her left it's turned to face her, as far past the first letter",
            [left.side, left.puppy.facing, left.letters[0] - left.puppy.leans,
                left.letters[0] - left.puppy.stands, left.letters],
            [-1, 1, 10, 20, [354, 322]]);
        expect("the puppy takes its room: a row that fits without it may not with it",
            [Letters.laid(sat({ count: 4, column: { left: 0, top: 34, width: 499 } })).side,
                Letters.laid(sat({ count: 4, duty: true,
                    column: { left: 0, top: 34, width: 499 } })).side], [1, -1]);
    }

    // A letter comes up from behind the windows' edge and goes back down.
    function rises(expect) {
        const row = Letters.laid(sat({ count: 3 }));
        const coming = Letters.shows(Letters.bare(), { laid: true, count: 3, duty: false }, pace);
        const all = frames(coming);
        expect("letters come up together where they lie, in the time the corner's things take",
            [coming.stages.map(stage => stage.name), coming.ends, all[0].up, coming.done.up],
            [["lies"], 150, [0, 0, 0, 0], [1, 1, 1, 0]]);
        // Its ink's top row is as far under her drawing's top as it sinks
        // short of the edge.
        const top = Drawings.things.letter.findIndex(line => inked(line).length > 0);
        // The puppy's, in the drawing of it that stands tallest.
        const tallest = Math.min(...[Letters.CARRYING, Letters.BOWING, Letters.LEANING]
            .map(pose => Drawings.poses[pose].findIndex(line => inked(line).length > 0)));
        expect("a letter comes up from behind the windows' edge, never appearing in open space",
            [row.y + top * 1 + row.sinks.letter >= row.edge,
                row.y + tallest * 1 + row.sinks.puppy >= row.edge,
                all.every((frame, t) => t === 0 || frame.up[0] >= all[t - 1].up[0])],
            [true, true, true]);
        expect("nothing blinks: once up a letter lies till it's taken away",
            [Letters.shows(coming.done, { laid: true, count: 3, duty: false }, pace).stages,
                Letters.frame(coming, 1e6).up], [[], [1, 1, 1, 0]]);
        const more = Letters.shows(coming.done, { laid: true, count: 4, duty: false }, pace);
        expect("one more for him, and only it comes up",
            [Letters.frame(more, 75).up.map(up => up === 1), more.done.up],
            [[true, true, true, false], [1, 1, 1, 1]]);
        const fewer = Letters.shows(coming.done, { laid: true, count: 1, duty: false }, pace);
        const going = frames(fewer);
        expect("one answered, the last goes back down behind the edge, and the rest lie still",
            [fewer.ends, going.every(frame => frame.up[0] === 1),
                going.every((frame, t) => t === 0 || frame.up[2] <= going[t - 1].up[2]),
                fewer.done.up], [100, true, true, [1, 0, 0, 0]]);
        expect("it goes down where it lay: each place holds though the count has dropped",
            [Letters.laid(sat({ count: 1 })).letters, Letters.laid(sat({ count: 1 })).places],
            [[414], [414, 433, 452, 471]]);
    }

    // The puppy comes for an ask that's waiting on him, stays until he
    // answers or sends it off, and never walks in or out.
    function duty(expect) {
        const coming = Letters.shows(lying(2, false), { laid: true, count: 3, duty: true }, pace);
        const all = frames(coming);
        const during = name => all.filter(frame => frame.beat === name);
        expect("the letters lying go down, and it comes up carrying one, sets it down and leans",
            [coming.stages.map(stage => stage.name), coming.ends],
            [["clears", "comes", "carries", "sets", "leans"], 1070]);
        expect("it comes up from behind the edge with a letter in its mouth, no other lying",
            [Array.from(new Set(during("comes").concat(during("carries"))
                .map(frame => frame.puppy.pose))), during("comes")[0].puppy.up,
                during("carries").every(frame => frame.puppy.up === 1),
                during("comes").concat(during("carries")).every(frame =>
                    frame.up.every(up => up === 0))],
            [["puppyCarrying"], 0, true, true]);
        expect("it bows to set the letter down nearest her, whole at once",
            [Array.from(new Set(during("sets").map(frame => frame.puppy.pose))),
                during("sets").every(frame => JSON.stringify(frame.up) === "[1,0,0,0]")],
            [["puppyBowing"], true]);
        expect("and stands with its forepaws on it as the rest come up past it",
            [Array.from(new Set(during("leans").map(frame => frame.puppy.pose))),
                during("leans").every(frame => frame.past && frame.up[0] === 1),
                coming.done], [["puppyPawsUp"], true,
                { up: [1, 1, 1, 0], past: true, puppy: { pose: "puppyPawsUp", up: 1 },
                    met: true, side: 1 }]);
        expect("its coming under a second and a half, and it never walks in or out",
            [coming.ends < 1500, Letters.laid(sat({ count: 3, duty: true })).puppy,
                Letters.laid(sat({ count: 1, duty: true, past: true })).puppy],
            [true, { leans: 424, stands: 434, facing: -1 },
                { leans: 424, stands: 434, facing: -1 }]);
        expect("it stays until he answers or sends it off: nothing more comes of waiting",
            [Letters.shows(coming.done, { laid: true, count: 3, duty: true }, pace).stages,
                Letters.frame(coming, 1e9).puppy], [[], { pose: "puppyPawsUp", up: 1 }]);
        const one = Letters.shows(Letters.bare(), { laid: true, count: 1, duty: true }, pace);
        expect("with one letter and none lying, it only comes, carries, sets it down and leans",
            [one.stages.map(stage => stage.name), one.done.up, one.done.puppy.pose],
            [["comes", "carries", "sets"], [1, 0, 0, 0], "puppyPawsUp"]);
        const leaving = Letters.shows(coming.done, { laid: true, count: 2, duty: false }, pace);
        const left = frames(leaving);
        const then = name => left.filter(frame => frame.beat === name);
        expect("answered or sent off, it bows and goes back down behind the edge",
            [leaving.stages.map(stage => stage.name),
                Array.from(new Set(then("bows").concat(then("goes"))
                    .map(frame => frame.puppy.pose))),
                then("bows").every(frame => frame.puppy.up === 1),
                then("goes")[then("goes").length - 1].puppy.up < 0.01],
            [["clears", "bows", "goes", "lies"], ["puppyBowing"], true, true]);
        expect("the letters past it go down before it and come up closed to the first",
            [then("goes").every(frame => frame.past && frame.up[0] === 1),
                then("lies").every(frame => !frame.past && frame.puppy === null
                    && frame.up[0] === 1), leaving.done],
            [true, true, { up: [1, 1, 0, 0], past: false, puppy: null, met: false, side: 1 }]);
        expect("as it bows none lies past it, where its hind legs stand",
            [then("clears").every(frame => frame.puppy.pose === "puppyPawsUp"),
                then("bows").every(frame => JSON.stringify(frame.up) === "[1,0,0,0]")],
            [true, true]);
        const last = Letters.shows(lying(1, true), { laid: true, count: 0, duty: false }, pace);
        expect("his last answered, its letter goes down with it",
            [last.stages.map(stage => stage.name), last.done],
            [["bows", "goes"], Letters.bare()]);
        expect("its place holds with no letter left for him, so it bows where it stood",
            Letters.laid(sat({ count: 0, past: true })).puppy,
            { leans: 424, stands: 434, facing: -1 });
        const caught = Letters.frame(coming, 150);
        const again = Letters.shows(caught, { laid: true, count: 4, duty: true }, pace);
        expect("one more for him as it comes, and it comes on as it was, bringing its letter once",
            [caught.beat, again.stages.map(stage => stage.name), again.done.up],
            ["comes", ["comes", "carries", "sets", "leans"], [1, 1, 1, 1]]);
        expect("the theme's slowdown stretches its stand and its bows",
            Letters.shows(Letters.bare(), { laid: true, count: 1, duty: true },
                { rises: 300, sinks: 200, slowdown: 2 }).ends, 2 * one.ends);
        const told = Letters.said(Object.assign({ beat: "" }, coming.done),
            Letters.laid(sat({ count: 3, duty: true, past: true })), 3);
        expect("her report says how many letters lie, where, and the puppy's pose",
            told, { asked: 3, letters: 3, drawn: 3, side: 1, at: [414, 446, 465],
                puppy: { pose: "puppyPawsUp", x: 424, up: 1 }, beat: "" });
        expect("and nothing where she's nowhere",
            Letters.said(Object.assign({ beat: "" }, Letters.bare()), null, 2),
            { asked: 2, letters: 0, drawn: 0, side: 0, at: [], puppy: null, beat: "" });
    }

    // They lie where she sits: down as she leaves her seat, up beside her
    // new one once she has sat.
    function seats(expect) {
        const home = { x: 388, y: 0 };
        const doing = more => Object.assign({ home, place: home, sitting: true, departing: false,
            moving: false, held: false, landed: false, riding: false }, more ?? {});
        expect("the row is laid beside her once she sits at her seat",
            [Letters.holds(null, doing()), Letters.holds(null, doing({ sitting: false })),
                Letters.holds(null, doing({ place: { x: 300, y: 0 } }))], [home, null, null]);
        expect("with no edge to stand on they're gone with her",
            [Letters.holds(home, doing({ home: null })), Letters.holds(home, doing({ place: null }))],
            [null, null]);
        // Her workspace empty, she sits on the floor of a screen 800 high,
        // where something for him is for him still (Joel, 2026-12-14: "i need
        // to have some indication that something needs me").
        const floor = { x: 484, y: 768 };
        const empty = more => Object.assign({ emptied: true, still: true, height: 800, tall: 32 },
            more ?? {});
        expect("on the screen's floor, with no window open, they lie beside her there",
            [Letters.floor(floor, empty()), Letters.floor(floor, empty({ emptied: false })),
                Letters.floor(floor, empty({ still: false })),
                Letters.floor({ x: 484, y: 300 }, empty()), Letters.floor(null, empty())],
            [floor, null, null, null, null]);
        const low = Letters.laid(sat({ seat: floor, column: null, count: 2 }));
        // Gone down, a letter's ink begins at the screen's bottom or under it.
        const sunk = low.y + (32 - Letters.INK.tall) + low.sinks.letter;
        expect("there they come up from below the screen's own edge, the whole floor theirs",
            [low.letters, low.y, sunk >= 800, low.side], [[514, 533], 768, true, 1]);
        expect("walking to another window, moved, held, let go or carried by a scroll, it goes",
            ["departing", "moving", "held", "landed", "riding"].map(what =>
                Letters.holds(home, doing({ [what]: true, sitting: false }))),
            [null, null, null, null, null]);
        const moved = { x: 500, y: 0 };
        expect("her seat moved under her, it goes till she sits there",
            [Letters.holds(home, doing({ home: moved, sitting: false })),
                Letters.holds(null, doing({ home: moved, place: moved }))], [null, moved]);
        const up = { laid: home, drawn: home, up: true };
        const off = Letters.lays(up, doing({ departing: true, sitting: false }));
        expect("she walks to another window: they go down where they lay",
            off, { laid: null, drawn: home, here: false });
        expect("still going down as she sits, they wait to be laid beside her",
            Letters.lays({ laid: null, drawn: home, up: true },
                doing({ home: moved, place: moved })), { laid: moved, drawn: home, here: false });
        expect("and come up beside her new seat once she has sat",
            Letters.lays({ laid: moved, drawn: home, up: false },
                doing({ home: moved, place: moved })), { laid: moved, drawn: moved, here: true });
        expect("her window dragged with her on it, they go with her at once",
            Letters.lays(up, doing({ home: moved, place: moved })),
            { laid: moved, drawn: moved, here: true });
        const stood = lying(3, true);
        const away = Letters.shows(stood, { laid: false, count: 0, duty: true }, pace);
        expect("as she leaves, the row and the puppy go down at once, with no bow",
            [away.stages.map(stage => stage.name), away.ends, away.done],
            [["goes"], 100, { up: [0, 0, 0, 0], past: false, puppy: null, met: true, side: 0 }]);
        const back = Letters.shows(away.done, { laid: true, count: 3, duty: true }, pace);
        expect("coming up again beside her, the puppy leans already: it brings a letter once",
            [back.stages.map(stage => stage.name), back.ends,
                Array.from(new Set(frames(back).map(frame => frame.puppy.pose))), back.done],
            [["returns"], 150, ["puppyPawsUp"], stood]);
        const answered = Letters.shows(stood, { laid: false, count: 0, duty: false }, pace);
        expect("answered while she was away, no puppy comes up with them",
            [answered.done.met, Letters.shows(answered.done,
                { laid: true, count: 2, duty: false }, pace).done],
            [false, { up: [1, 1, 0, 0], past: false, puppy: null, met: false, side: 1 }]);
    }

    // Play stays whole (Joel, 2026-12-14: "i don't want to disable the
    // animals playing"): the row keeps its place whatever she does from
    // her seat, and there is one puppy.
    function plays(expect) {
        const home = { x: 388, y: 0 };
        const playing = { home, place: { x: 340, y: -2 }, sitting: false, departing: false,
            moving: false, held: false, landed: false, riding: false };
        expect("her plays go on beside it: a hop, her yarn, a wander and back leave the row lying",
            [Letters.holds(home, playing),
                Letters.holds(home, Object.assign({}, playing, { sitting: true }))], [home, home]);
        expect("so a puppy leaning on a letter keeps its place whatever she does",
            Letters.lays({ laid: home, drawn: home, up: true }, playing),
            { laid: home, drawn: home, here: true });
        // Every scene of a minute away, drawn over a spread of chances.
        const drawn = onDuty => {
            const names = new Set();
            let state = 20261214;
            const draw = () => {
                state = (state * 1103515245 + 12345) % 2147483648;
                return state / 2147483648;
            };
            for (let i = 0; i < 4000; i++)
                names.add(Plays.scene("idle", draw, "",
                    { restsIn: Plays.restsLeft({}, 0, onDuty) }).name);
            return names.has("puppy");
        };
        expect("the puppy's visit at play waits while it's on duty, since there is one puppy",
            [drawn(true), drawn(false), Plays.restsLeft({ puppy: 5000, yarn: 9000 }, 1000, true),
                Plays.restsLeft({ yarn: 9000 }, 1000, false)],
            [false, true, { puppy: 4000, yarn: 8000 }, { yarn: 8000 }]);
    }
}

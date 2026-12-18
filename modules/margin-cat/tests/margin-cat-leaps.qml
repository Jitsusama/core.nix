// The puppy going after the margin's cat in sight where her way climbs:
// a hop down or up beside a window's side, an arc to a window that
// floats, and its wait until she's whole on her new top (Joel,
// 2026-12-16: "the puppy, when moving across windows, needs to jump like
// the kitty instead of disappearing and reappearing"), as
// MarginCatHops.js finds its way and MarginCatLeaps.js plays it, in Qt's
// own engine. margin-cat-follows.qml holds its run along level tops.
import QtQuick
import "Cases.js" as Cases
import "Ledge.js" as Ledge
import "MarginCat.js" as MarginCat
import "MarginCatComes.js" as Comes
import "MarginCatDrawings.js" as Drawings
import "MarginCatFollows.js" as Follows
import "MarginCatHops.js" as Hops
import "MarginCatLeaps.js" as Leaps
import "MarginCatLetters.js" as Letters
import "MarginCatMail.js" as Mail
import "MarginCatPosts.js" as Posts
import "MarginCatRests.js" as Rests
import "MarginCatTrots.js" as Trots
import "MarginCatWaits.js" as Waits

QtObject {
    // The way it finds, its wait and its going, in turn: Cases.js keeps
    // each that fails or throws, so qml ends failed on one.
    Component.onCompleted: {
        const failures = Cases.failed(expect => {
            heads(expect);
            waits(expect);
            stacks(expect);
            rounds(expect);
            crosses(expect);
            floats(expect);
            quits(expect);
            scrolls(expect);
        });
        for (const failure of failures)
            console.warn(failure);
        Qt.exit(failures.length === 0 ? 0 : 1);
    }

    // His laptop's screen, 1,440 by 900, a pixel of the puppy's one of
    // its own and her square 32 as his is: two columns a gap of 32
    // apart and as far under the screen's top, the left a stack of two
    // windows and the right one window, and a window floating over that.
    readonly property var tiles: ({
        over: { left: 32, top: 32, width: 672 },
        under: { left: 32, top: 466, width: 672 },
        tall: { left: 736, top: 32, width: 672 },
        floating: { left: 856, top: 252, width: 380, floats: true },
        loneOver: { left: 384, top: 32, width: 672 },
        loneUnder: { left: 384, top: 466, width: 672 },
        west: { left: 32, top: 32, width: 437 },
        midOver: { left: 501, top: 32, width: 437 },
        midUnder: { left: 501, top: 466, width: 437 },
        east: { left: 970, top: 32, width: 437 },
        floor: { left: 0, top: 900, width: 1440, floors: true }
    })
    readonly property var glass: [tiles.over, tiles.under, tiles.tall]
    function laidOn(tile: string, x: real, more: var): var {
        return Object.assign({ seat: { x, y: tiles[tile].top - 32 }, wide: 32, pixel: 1,
            across: 1440, corner: null, count: 3, column: tiles[tile] }, more);
    }
    function paced(lies: var, more: var): var {
        return Object.assign({ slowdown: 1, ends: lies.ends, back: lies.back,
            closed: lies.closed, screen: lies.screen }, more);
    }
    readonly property var off: Ledge.want(0, false, { laid: false, after: true })
    // How he stands packed at her seat at `x` on a `tile`'s top, the
    // pile on that `side` of her, a letter `waited` on or not.
    function packed(tile: string, x: real, how: var): var {
        const lies = Letters.laid(laidOn(tile, x, { side: how.side }));
        const sat = Posts.shows(Mail.bare(), Ledge.want(3, how.waited === true,
            { side: how.side }), paced(lies, {}));
        return { lies, perch: tiles[tile], packs: Posts.shows(sat.done,
            Object.assign({ along: "sets" }, off, { side: how.side }), paced(lies, {})) };
    }
    // His way from there to her seat to be at `x` on a `tile`'s top.
    function headed(from: var, tile: string, x: real): var {
        return Hops.heads(from.lies, laidOn(tile, x, {}), from.packs.done.puppy,
            { tiles: glass, perch: from.perch });
    }
    // What he's shown doing from there, the ledge laid at that seat and
    // he counted from it, by a `chase` over his legs: told to wait, or
    // that she has sat.
    function shown(from: var, tile: string, x: real, chase: var, stands: var): var {
        const head = headed(from, tile, x);
        const lies = Letters.laid(laidOn(tile, x, { side: head.side }));
        const begun = stands ?? Waits.raised(Mail.relaid(from.packs.done, head.side,
            head.puppy), head.puppy.lifted);
        return Posts.shows(begun, Object.assign({ along: "there" }, off, { side: head.side }),
            paced(lies, { chase: Object.assign({ legs: head.legs, her: 0, left: 0, pace: 2 },
                chase), plans: chase.plans }));
    }
    // Every frame of a showing: his drawing short of its bag or letter,
    // where he is and how far over her top, and whether it may stop.
    function frames(showing: var): var {
        const all = [];
        for (const step of showing.steps) {
            for (const on of step.way ?? [null]) {
                const stands = on === null ? step.stands : Posts.strode(step, on);
                const held = Math.round((on?.ms ?? step.ms) / Trots.TICK);
                for (let more = held; more > 0; more -= 1) {
                    all.push({ pose: stands.puppy.pose.replace(/^puppy(Posting|Bearing)/, ""),
                        x: stands.puppy.x, up: stands.puppy.lifted ?? 0,
                        faces: stands.puppy.faces, held: stands.held, rest: step.rest === true });
                }
            }
        }
        return all;
    }
    // A run of frames as its drawings in turn, each named once.
    function told(all: var): var {
        return all.map(on => on.pose).filter((pose, at, poses) => pose !== poses[at - 1]);
    }
    // A run of frames as what he does in turn: his strides as his trot or
    // his gallop, any other drawing by its name, each once.
    function acts(all: var): var {
        return told(all.map(on => ({ pose: on.pose.replace(/^[A-D](On)?$/, "trots")
            .replace(/^Rushing[A-D]$/, "gallops") })));
    }
    function legs(head: var): var {
        return head.legs.map(leg => leg.hops ?? (leg.turns ? "turns" : "runs"));
    }

    // Whether he can go after her in sight, by which end, and where
    // he's counted from once the ledge is laid at her seat to be.
    function heads(expect) {
        const down = headed(packed("over", 300, { side: 1 }), "under", 240);
        expect("down a stack he goes by the nearer end, turned there, and hops back off it",
            [down.side, down.puppy.lifted, legs(down), down.legs[0].runs, down.legs[1].lane,
                Math.round(down.legs[1].ms)],
            [-1, 434, ["turns", "backs", "runs"], 192, 224, 1212]);
        const far = headed(packed("over", 500, { side: 1 }), "under", 440);
        expect("where the pile's end is the shorter way round he keeps to her side",
            [far.side, legs(far), far.legs[0].runs], [1, ["turns", "backs", "runs"], 216]);
        const up = headed(packed("under", 300, { side: 1 }), "over", 240);
        expect("up a stack he's counted as far under her top, the same way round",
            [up.side, up.puppy.lifted, legs(up)], [-1, -434, ["turns", "backs", "runs"]]);
        const lower = headed(packed("tall", 896, { side: -1 }), "under", 420);
        expect("to the next column's lower window he goes forward off his top's inner end",
            [lower.side, lower.puppy.lifted, legs(lower), lower.legs[0].runs, lower.legs[1].to.x,
                lower.legs[1].lane],
            [1, 434, ["runs", "drops", "runs"], 300, 236, 268]);
        const higher = headed(packed("under", 420, { side: 1 }), "tall", 896);
        expect("and up to the next column's top window from his own's",
            [higher.side, higher.puppy.lifted, legs(higher)],
            [-1, -434, ["runs", "drops", "runs"]]);
        const float = Hops.heads(packed("tall", 1106, { side: -1 }).lies,
            laidOn("floating", 956, {}), packed("tall", 1106, { side: -1 }).packs.done.puppy,
            { tiles: glass, perch: tiles.tall });
        expect("to a window that floats he goes in one arc, down by the bag's place",
            [float.side, float.puppy.lifted, legs(float), float.legs[1].to.x,
                float.legs[1].from.x - float.legs[1].to.x, Math.round(float.legs[1].ms)],
            [1, 220, ["turns", "arcs", "runs"], 44, 64, 926]);
        const deep = { over: tiles.over, under: { left: 32, top: 1700, width: 672 } };
        const from = packed("over", 300, { side: 1 });
        expect("no top serves: a fall of over 1.9 seconds, no room on either side of her seat",
            [Hops.heads(from.lies, Object.assign(laidOn("under", 240, {}),
                { seat: { x: 240, y: 1668 }, column: deep.under }), from.packs.done.puppy,
                { tiles: [deep.over, deep.under], perch: tiles.over }),
                Hops.heads(from.lies, laidOn("under", 240, {}), from.packs.done.puppy,
                    { tiles: null, perch: tiles.over }),
                Hops.heads(from.lies, Object.assign(laidOn("under", 80, {}),
                    { column: { left: 32, top: 466, width: 150 } }), from.packs.done.puppy,
                    { tiles: [tiles.over, { left: 32, top: 466, width: 150 }],
                        perch: tiles.over })],
            [null, null, null]);
    }

    // Packed, he goes to the end of his top his way leaves by and waits
    // there, and nothing he does there is by the clock.
    function waits(expect) {
        const from = packed("over", 300, { side: 1 });
        const waiting = (start, more) => shown(start, "under", 240,
            Object.assign({ waits: true, left: 6000 }, more));
        const other = waiting(from, { faces: -1 });
        const far = frames(other);
        expect("she gone by the other end, he trots to the end his way leaves by, turns to face "
            + "the window there and sits, all on his own top",
            [acts(far), far[far.length - 1].x, far[far.length - 1].faces,
                far.every(on => on.up === 434), other.done.puppy.waits],
            [["trots", "Veering", "About", "Veering", "SittingDown", "Sat"], 192, -1, true, true]);
        const ended = waiting(from, { faces: 1, her: 120 });
        const near = frames(ended);
        const paces = near.map((on, at) => (at > 0 ? on.x - near[at - 1].x : 0));
        expect("she gone by his end and long over its corner by his coming, he goes after her "
            + "at her pace to the very end in one, and sits there turned out after her",
            [acts(near), near[near.length - 1].x, near[near.length - 1].faces,
                Math.max(...paces), Math.min(...paces)],
            [["trots", "SittingDown", "Sat"], 192 - Mail.TURNS, 1, 2, 0]);
        // Close before him, 47 px ahead of his square: by her plan her
        // middle is 2 px a frame on from 58 back, her square wholly off
        // his top, whose edge is 224 out, with her middle at 240, and a
        // square clear of it 16 frames after.
        const close = frames(waiting(from, { faces: 1, her: -58 }));
        const off = (240 + 58) / 2;
        expect("she close before him, he's never nearer than the bag's place behind her while "
            + "any of her square is on his top, stops short of its end until she's a square "
            + "clear of the corner, and then walks on to the very end and sits",
            [close.slice(0, off).every((on, at) => on.x + 32 <= 2 * at - 58 - Mail.OVER),
                Math.max(...close.slice(0, off + 16).map(on => on.x)) <= 192 - Mail.OVER + 16,
                close.some(on => on.x === 192 - Mail.OVER + 16), close[close.length - 1].x,
                close[close.length - 1].pose],
            [true, true, true, 192 - Mail.TURNS, "Sat"]);
        const passed = frames(waiting(from, { faces: 1, her: -200 }));
        expect("she yet to pass him, he stands until she's the bag's place ahead of him",
            [passed.findIndex(on => on.x !== passed[0].x),
                passed.slice(0, 70).every(on => on.rest && on.pose === "B")], [70, true]);
        const soon = waiting(from, { faces: -1, left: 4500 });
        expect("with under a second and a half of her way left as he comes to his end he "
            + "stands; sat where he should be already, he does nothing",
            [acts(frames(soon)).slice(-2), shown(from, "under", 240,
                { waits: true, left: 6000, faces: -1 }, other.done).steps.length],
            [["Veering", "trots"], 0]);
        expect("every hold of his wait is one he may leave within a tenth of a second",
            [far[far.length - 1].rest, frames(soon).slice(-6).every(on => on.rest),
                Math.max(...other.steps.concat(soon.steps).filter(step => step.rest)
                    .map(step => Math.round(step.ms / Trots.TICK)))], [true, true, 6]);
        const goes = frames(shown(from, "under", 240, { faces: -1 }, other.done));
        expect("as she's whole on her new top he wags once, is up and hops: beside her inside "
            + "4.6 seconds of her landing by either end, where it was six and a half; sat at "
            + "her end he's up, round and down into his squat with no stand between",
            [acts(goes).slice(0, 4), goes.filter(on => /Wag$/.test(on.pose)
                && on.up === 434).length, goes.length,
                acts(frames(shown(from, "under", 240, { faces: 1 }, ended.done))).slice(0, 6),
                frames(shown(from, "under", 240, { faces: 1 }, ended.done)).length],
            [["SatWag", "SittingDown", "trots", "Squatting"], 8, 235,
                ["SatWag", "SittingDown", "Veering", "About", "Veering", "Squatting"], 240]);
        // His head goes after her as she rises over his top, and he blinks.
        const up = Waits.looks(other.done, 434 + 20, Ledge.pace);
        const level = Waits.looks(up.done, 434 + 7, Ledge.pace);
        expect("sat so, he looks up as she rises 20 pixels over his top and level again under 8",
            [frames(up).map(on => on.pose), Waits.looks(other.done, 434 + 19, Ledge.pace),
                Waits.looks(up.done, 434 + 8, Ledge.pace), level.done.puppy.pose,
                level.done.puppy.waits],
            [Array(6).fill("SatLooking"), null, null, "puppyPostingSat", true]);
        const blink = Posts.idles(other.done, 0.3, Ledge.pace);
        expect("and at most of his rests he blinks, shut quicker than open, where he sat with a "
            + "dead stare",
            [frames(blink).map(on => on.pose), Posts.idles(other.done, 0.6, Ledge.pace),
                blink.done.puppy.lifted],
            [Array(8).fill("SatShut").concat(Array(8).fill("SatLidded"), ["Sat"]), null, 434]);
        // Where the letter is in his square: its top edge's row and the
        // column it ends at, as glyphs.nix says of each drawing's jaws.
        const jaws = (all, pose) => {
            const on = all.find(one => one.pose === pose);
            return [21 + on.held.y + on.up, 23 - on.faces * (on.held.x - on.x)];
        };
        const bears = packed("over", 300, { side: 1, waited: true });
        const drawn = ["B", "SittingDown", "Sat"];
        const held = more => {
            const sat = waiting(bears, more);
            const all = frames(sat).concat(frames(shown(bears, "under", 240, more, sat.done)),
                frames(Waits.looks(sat.done, 434 + 20, Ledge.pace)));
            return drawn.concat(["SatWag", "SatLooking"]).map(pose => jaws(all, pose));
        };
        expect("with a letter in his jaws he sits holding it, the letter in his jaws in each "
            + "drawing: a row lower and two pixels on, sat, whichever way he's turned",
            [held({ faces: -1 }), held({ faces: 1, her: 120 })],
            [[[18, 10], [20, 9], [19, 8], [19, 8], [18, 7]],
                [[18, 10], [20, 9], [19, 8], [19, 8], [18, 7]]]);
    }

    // Down and up a stack: the hop back off the end.
    function stacks(expect) {
        const from = packed("over", 300, { side: 1 });
        const all = frames(shown(from, "under", 240, {}));
        const first = all.findIndex(on => on.up !== 434);
        const lands = all.findIndex(on => on.pose === "Landing");
        const air = all.slice(first, lands);
        // His trot is whole into the turn, which carries him the rest
        // of the way to the end: it crept its last two pixels there and
        // he pivoted where he stood.
        const turn = all.findIndex(on => on.pose === "Veering");
        expect("to the end, turned to face the window and straight down into his "
            + "squat, back off it and down",
            [told(all.slice(0, lands + 12)).filter(pose => !/^[A-D](On)?$/.test(pose)),
                all.slice(first - 11, first - 7).every(on => on.pose === "Veering"),
                all.slice(0, first).filter(on => on.pose === "Squatting").length,
                [-3, -1, 0, 4, 9, 13].map(at => all[turn + at].x - all[turn - 5].x)],
            [["Veering", "About", "Veering", "Squatting", "DroppingA", "DroppingB", "Landing",
                "Wag"], true, 7, [2, 2, 4, 6, 7, 8]]);
        expect("he faces the window all the way down and never goes backward but off the edge",
            [air.every(on => on.faces === -1), air[0].x > all[first - 1].x,
                Math.max(...air.map(on => on.x)), air[air.length - 1].x,
                all.slice(lands).every((on, at, rest) => at === 0 || on.x <= rest[at - 1].x)],
            [true, true, 224, 192, true]);
        // The top window's top is one of his squares under the screen's:
        // he rises only as far as his drawing has rows clear over him.
        const clear = on => MarginCat.clearOver(Drawings.poses[`puppyPosting${on.pose}`]);
        expect("he hops nine up, his head never over the screen's top, and falls as a thing does",
            [Math.max(...all.map(on => on.up)) - 434, air.every(on => on.up - 434 <= clear(on)),
                air.length, air.filter(on => /Dropping/.test(on.pose)).length > air.length / 2],
            [9, true, 73, true]);
        // The rows the rule counts clear over each drawing of a hop are
        // the drawings' own, the fewer of his pack's and his pack with a
        // letter; his jump's three share the fewest of theirs.
        const drawn = { gathers: "Squatting", springs: "Springing", rises: "Leaping",
            tucks: "Tucked", reaches: "Reaching", drops: "DroppingA", lands: "DroppingB" };
        const least = part => Math.min(...["Posting", "Bearing"].map(worn =>
            MarginCat.clearOver(Drawings.poses[`puppy${worn}${drawn[part]}`])));
        expect("the rows he may rise past a screen's top are read off his drawings, none cut off",
            Object.keys(drawn).map(part => least(part) - Leaps.CLEAR[part]), [0, 0, 0, 0, 1, 0, 0]);
        const down = all.slice(lands);
        expect("he lands whole on her top's end, seven frames of landing, his bag settling",
            [down[0].x, down[0].up, down.slice(0, 7).every(on => on.pose === "Landing"),
                down[7].pose, down[down.length - 1].x, down[down.length - 1].pose],
            [192, 0, true, "Wag", 44, "B"]);
        const rise = frames(shown(packed("under", 300, { side: 1 }), "over", 240, {}));
        const sprung = rise.filter(on => on.up !== -434 && on.up !== 0);
        const start = rise.indexOf(sprung[0]);
        expect("going up he gathers seven frames, is out from under the window over him before "
            + "he's higher than his drawing is clear, springs beside the side and comes in "
            + "over the top",
            [rise.slice(0, start).filter(on => on.pose === "Squatting").length,
                told(sprung), sprung.slice(sprung.findIndex(on => on.x === 224))
                    .find(on => on.x < 224).up >= 4,
                Math.max(...sprung.map(on => on.up)),
                sprung.filter(on => on.x < 224 && on.up < -217)
                    .every(on => on.up + 434 <= clear(on))],
            [7, ["Springing", "Tucked", "Reaching"], true, 10, true]);
    }

    // Between the rows of a stack he goes round by the screen's edge
    // (Joel, 2026-12-16 19:24Z: "the puppy is not racing across the
    // screen"): he sprang a window's height beside the side in one
    // drawing, a thing hoisted on a wire (a real niri, 2026-12-17).
    function rounds(expect) {
        const found = (from, tile, x, around) => Comes.climbs(from.lies, laidOn(tile, x, {}),
            from.packs.done.puppy, { tiles: around, perch: from.perch, floor: tiles.floor });
        const kinds = head => head.legs.map(leg => leg.hops
            ?? (leg.leaves ? "leaves" : leg.out ? "out" : leg.turns ? "turns" : "runs"));
        const up = found(packed("under", 300, { side: 1 }), "over", 240, glass);
        const down = found(packed("over", 300, { side: 1 }), "under", 240, glass);
        expect("a stack by the screen's edge: round by that edge, up and down, the pile "
            + "on that side of her next, and he waits his run-up short of the end",
            [up.side, up.puppy.lifted, kinds(up), up.legs[0].runs - up.legs[0].leaves,
                up.legs[1].edge, down.side, down.puppy.lifted, kinds(down)],
            [-1, -434, ["leaves", "out", "runs"], 62, 256, -1, 434, ["leaves", "out", "runs"]]);
        const alone = [tiles.loneOver, tiles.loneUnder];
        const lone = found(packed("loneUnder", 704, { side: 1 }), "loneOver", 650, alone);
        const thirds = [tiles.west, tiles.midOver, tiles.midUnder, tiles.east];
        const mid = found(packed("midUnder", 704, { side: 1 }), "midOver", 650, thirds);
        const come = packed("over", 300, { side: 1 });
        const lower = found(packed("midOver", 704, { side: 1 }), "midUnder", 650, thirds);
        expect("a stack alone: out and in by a bound each; one in a middle column has no "
            + "way to an edge from its lower row: up it he drops to the floor first, down "
            + "it he hops as he did; come to her top, the top he left kept yet, he has no "
            + "way round left",
            [lone.side, kinds(lone), lone.legs[1].bound, lone.legs[2].bound, kinds(mid),
                kinds(lower), Comes.rounds(come.lies, laidOn("over", 240, {}),
                    come.packs.done.puppy, { tiles: glass, perch: tiles.under })],
            [1, ["leaves", "out", "runs"], true, true, ["runs", "drops", "leaves", "out", "runs"],
                ["turns", "backs", "runs"], null]);
        // From a lower row to the next column's top, and from the floor,
        // where a row landed with its window closed (Grounds.falls).
        const across = found(packed("under", 300, { side: 1 }), "tall", 1040, glass);
        const back = found(packed("tall", 896, { side: -1 }), "under", 420, glass);
        expect("up to the next column's top he goes round by the edge both reach, in along "
            + "the top over his own and over the gap to hers; down to another column's "
            + "lower row the same, out over the gap and along the top over hers, where "
            + "he fell a window's height down the gap between them",
            [across.side, across.puppy.lifted, kinds(across), across.legs[2].gaps,
                back.side, back.puppy.lifted, kinds(back), back.legs[1].gaps],
            [-1, -434, ["leaves", "out", "runs"], [{ from: 320, to: 352 },
                { from: 1024, to: 1056 }], -1, 434, ["leaves", "out", "runs"],
                [{ from: -300, to: -268 }, { from: 404, to: 436 }]]);
        const low = found(packed("floor", 650, { side: 1 }), "loneOver", 650, [tiles.loneOver]);
        const grounded = packed("floor", 650, { side: 1 });
        const walled = Comes.rounds(grounded.lies, laidOn("midOver", 650, {}),
            grounded.packs.done.puppy, { perch: grounded.perch, tiles: [tiles.midOver,
                { left: 100, top: 300, width: 200 }, { left: 1100, top: 300, width: 200 }] });
        expect("landed on the floor, her seat to be on a window alone: out along the floor "
            + "over the nearer edge and in at her level in a bound; a lower window between "
            + "her top's end and either edge: by no round",
            [low.side, low.puppy.lifted, kinds(low), low.legs[1].gaps, low.legs[2].bound, walled],
            [1, -868, ["leaves", "out", "runs"], [], true, null]);
        // Each frame of his going, she whole on her new top and sat.
        const gone = (from, tile, x, around) => {
            const head = found(from, tile, x, around);
            const lies = Letters.laid(laidOn(tile, x, { side: head.side }));
            const begun = Waits.raised(Mail.relaid(from.packs.done, head.side, head.puppy),
                head.puppy.lifted);
            const all = frames(Posts.shows(begun, Object.assign({ along: "there" }, off,
                { side: head.side }), paced(lies, { chase: { legs: head.legs, her: 0, left: 0,
                pace: 2 } })));
            const edge = lies.ends + lies.screen.ends;
            const hid = all.filter(on => on.x >= edge);
            return { all, hid: hid.length, out: all[all.indexOf(hid[0]) - 1],
                back: all[all.lastIndexOf(hid[hid.length - 1]) + 1] };
        };
        // Up from a middle column's lower row no edge is shared, and he sprang a
        // window's height on a wire. As she climbs he drops to the floor and gallops
        // to his run-up short of the screen's edge, waits for her there, and goes
        // round once she's whole on her top (E6N55C, 2026-12-18: "he never springs
        // up a window's height; up is always by going round").
        const chained = [["midOver", 650], ["west", 250]].map(([d, e]) => {
                const from = packed("midUnder", 704, { side: 1 });
                const head = found(from, d, e, thirds);
                const lies = Letters.laid(laidOn(d, e, { side: head.side }));
                const want = more => Object.assign({ along: more }, off, { side: head.side });
                const told = (legs, more) => paced(lies, { chase: Object.assign({ legs,
                    pace: 2 }, more) });
                // Her plan a minute long, he'd be by her before she sits: he waits.
                const waits = { her: 300, left: 60000, waits: true, faces: 1 };
                const start = Waits.raised(Mail.relaid(from.packs.done, head.side,
                    head.puppy), head.puppy.lifted);
                const one = Posts.shows(start, want("there waits to drop"),
                    told(head.legs, waits));
                // From a third's middle she sits 5.67 s after he has packed, and sat
                // by the corner 2.12 s (her rule, 2026-12-18): he can't beat her.
                const runs = [5670, 2120].map(left => frames(Posts.shows(start,
                    want("there waits to drop"), told(head.legs, Object.assign({}, waits,
                        { left })))));
                // She on his row yet, a hundred pixels out from him on his way to its end.
                const barred = frames(Posts.shows(start, want("there waits to drop"),
                    told(head.legs, Object.assign({}, waits, { her: start.puppy.x + 100,
                        over: head.puppy.lifted }))));
                const again = Comes.climbs(lies, laidOn(d, e, {}), one.done.puppy,
                    { tiles: thirds, perch: from.perch, floor: tiles.floor });
                const two = Posts.shows(one.done, want("there waits"), told(again.legs, waits));
                const old = Hops.heads(from.lies, laidOn(d, e, {}), from.packs.done.puppy,
                    { tiles: thirds, perch: from.perch });
                const olds = Letters.laid(laidOn(d, e, { side: old.side }));
                const wants = more => Object.assign({ along: more }, off, { side: old.side });
                const waited = Posts.shows(Waits.raised(Mail.relaid(from.packs.done, old.side,
                    old.puppy), old.puppy.lifted), wants("there waits"),
                paced(olds, { chase: Object.assign({ legs: old.legs, pace: 2 }, waits) }));
                const went = frames(Posts.shows(waited.done, wants("there"),
                    paced(olds, { chase: { legs: old.legs, pace: 2, her: 0, left: 0 } })));
                const all = frames(Posts.shows(two.done, want("there"),
                    told(again.legs, { her: 0, left: 0 })));
                const dropped = frames(one);
                // Her plan a breath longer, as a real niri's was (6.5 s, 2026-12-18): he
                // stands at his row first, she gone behind him or before him; longer
                // yet, the floor.
                const plans = [[6200, 1], [6200, -1], [6500, 1], [7500, 1]];
                const lingers = plans.map(([left, faces]) => {
                    const run = frames(Posts.shows(start, want("there waits to drop"),
                        told(head.legs, Object.assign({}, waits, { her: -219, left, faces }))));
                    const off = run.findIndex(on => /Gathering|Bolting/.test(on.pose));
                    return [off, acts(run.slice(0, off)).join(), run.length,
                        run.some(on => /Sat/.test(on.pose)), run[run.length - 1].x];
                });
                const low = dropped[dropped.length - 1].up;
                const fell = dropped.filter(on => on.up < dropped[0].up - 12 && on.up > low + 12);
                return { lingers, kinds: [kinds(head).join(), kinds(again).join()],
                    side: head.side,
                    took: [dropped.length, frames(two).length, all.length, went.length],
                    squats: dropped.some(on => /Squat|Leaping|Tucked/.test(on.pose)),
                    bars: barred.map(on => [on.x - start.puppy.x, on.up - dropped[0].up])
                        .filter((on, nth, all) => nth === all.length - 1 || on[1] !== 0),
                    arc: runs[0].slice(runs[0].findIndex(on => on.up > dropped[0].up) - 1),
                    ran: runs.map(run => {
                        const air = run.filter(on => [dropped[0].up, low, 0]
                            .every(level => Math.abs(on.up - level) >= 12));
                        const lit = run.findIndex(on => Math.abs(on.up - low) < 1);
                        return [run.length, run.some(on => /Sat|Landing|Wag$/.test(on.pose)
                            && on.up < -12), run.some(on => /Squat|Leaping|Tucked/
                            .test(on.pose)), air.length > 0, Math.max(...air.map(on => on.x))
                            - Math.min(...air.map(on => on.x)),
                        run.slice(lit, lit + 4).map((on, nth, some) => (nth === 0 ? 0
                            : Math.abs(on.x - some[nth - 1].x))).slice(1).join(),
                        run[run.length - 1].x, run[run.length - 1].up];
                    }),
                    held: [Math.max(...dropped.map(on => on.up)) - dropped[0].up,
                        Math.max(...fell.map(on => on.x)) - Math.min(...fell.map(on => on.x)),
                        two.done.puppy.pose.replace("puppyPosting", ""),
                        dropped.concat(all).some(on => /Springing/.test(on.pose)),
                        all[all.length - 1].x, all[all.length - 1].up] };
            });
        expect("where her plan leaves him no wait, as up a stack on his laptop's thirds, "
            + "he goes it in one run of 6.3 s: at his canter to his row's end and off it "
            + "in one arc with no squat, then straight down, on from his drop at his race "
            + "from the first frame, never sat, stood or hailing under her level; to the "
            + "next top from a third's middle he stands at his row first, and goes it in one",
            chained.map(way => way.ran),
            [[[379, false, false, true, 0, "8,8,8", 44, 0],
                [379, false, false, true, 0, "8,8,8", 44, 0]],
            [[374, false, false, true, 0, "8,8,8", 44, 0],
                [338, false, false, true, 0, "8,8,8", 44, 0]]]);
        // Off the end he's thrown: up his stride's four pixels and on down, never
        // still in the air (E6N55C, 2026-12-18: "the cure is an arc").
        const arcs = chained[0].arc;
        expect("off his row's end he rises four pixels and passes its level twelve frames "
            + "on, across the gap by then and no frame faster than the one before, in "
            + "his push and his flying drawing; from there his drop's, each frame "
            + "further down than the last and by more",
            [Math.max(...arcs.slice(0, 14).map(on => on.up)) - arcs[0].up, arcs.slice(1, 13)
                .every(on => on.up >= arcs[0].up), arcs[13].up < arcs[0].up,
            arcs.slice(2, 14).every((on, nth) => Math.abs(on.x - arcs[nth + 1].x)
                    <= Math.abs(arcs[nth + 1].x - arcs[nth].x)), arcs[12].x === arcs[40].x,
            arcs.slice(1, 13).map(on => on.pose.replace(/^puppy/, ""))
                .filter((pose, nth, all) => pose !== all[nth - 1]).join(),
            arcs[13].pose, arcs.slice(14, 40).every((on, nth) => arcs[nth + 13].up - on.up
                    >= arcs[nth + 12].up - arcs[nth + 13].up)],
            [4, true, true, true, true, "BoltingA,BoltingB", "DroppingA", true]);
        expect("up a middle column's stack, and from its lower row to the next column's "
            + "top: to his row's end, a drop down the gap to the floor and along it, and "
            + "round from there by the edge with the shorter way, found anew as he waits",
            chained.map(way => [way.kinds, way.side]),
            [[["runs,drops,leaves,out,runs", "leaves,out,runs"], 1],
                [["runs,drops,leaves,out,runs", "leaves,out,runs"], -1]]);
        expect("waiting too he's off his row's end the one way, no squat: he rises no more "
            + "than his stride's four pixels, falls in the gap alone, never springs, "
            + "waits sat on the floor and halts at his bag's place on her top",
            chained.map(way => way.held.concat(way.squats)),
            [[4, 0, "Sat", false, 44, 0, false], [4, 0, "Sat", false, 44, 0, false]]);
        expect("never past her: she on his row yet between him and its end, he goes after "
            + "her as far as that end and doesn't drop while she's there",
            chained.map(way => way.bars), [[[142, 0]], [[263, 0]]]);
        expect("where he'd be by her before she sits he waits on the floor: 3.4 s from his "
            + "set-off to sat there up the stack, and from her whole on her top to his "
            + "halt 4.7 s and 3.6, where his spring took 4.1 and 3.7",
            chained.map(way => way.took), [[203, 14, 280, 246], [227, 14, 215, 220]]);
        // On his thirds the one run missed by four frames and he sat on the floor,
        // by her three seconds after she sat (a real niri, 2026-12-18).
        expect("a breath early for one run, he stands at his row up to 1.2 s, turned to look "
            + "the way she went where his back was to her, and goes it in one; over that "
            + "he waits on the floor",
            chained[0].lingers, [[32, "Veering,About,Veering,trots", 406, false, 44],
                [41, "trots,Veering,About,Veering", 407, false, 44],
                [48, "Veering,About,Veering,trots", 422, false, 44],
                [13, "Veering,About,Veering", 203, false, 612]]);
        const air = /Springing|Dropping|Squatting|Landing/;
        const halves = [gone(packed("under", 300, { side: 1 }), "over", 240, glass),
            gone(packed("over", 300, { side: 1 }), "under", 240, glass)];
        expect("on his halves he's off the glass 0.8 s, the most he may be, his bolt over the "
            + "height taking longer, out at his own top's level and in at hers, and never hops",
            halves.map(way => [way.hid, Math.abs(way.out.up) > 420, Math.abs(way.back.up) < 12,
                way.all.filter(on => air.test(on.pose) && Math.abs(on.up) > 12).length,
                way.all[way.all.length - 1].x]),
            [[49, true, true, 0, 44], [49, true, true, 0, 44]]);
        const bounds = [gone(packed("loneUnder", 704, { side: 1 }), "loneOver", 650, alone),
            gone(packed("loneOver", 704, { side: 1 }), "loneUnder", 650, alone)];
        expect("a stack alone: out in a bound and in by one, off the glass 0.8 s there too, "
            + "the height between where he crosses out and in more than his bolt's in that",
            bounds.map(way => [way.hid, way.out.up, way.back.up,
                way.all.filter(on => air.test(on.pose)).length]),
            [[49, -427, -100, 0], [49, 341, 2, 0]]);
        const stood = from => frames(Posts.shows(Waits.raised(Mail.relaid(from.packs.done, -1,
            up.puppy), up.puppy.lifted), Object.assign({ along: "there waits" }, off, { side: -1 }),
        paced(Letters.laid(laidOn("over", 240, { side: -1 })), { chase: { legs: up.legs, her: 300,
            left: 9000, pace: 2, waits: true, faces: 1 } })));
        const wait = stood(packed("under", 300, { side: 1 }));
        expect("he waits there sat, turned out the way he'll go, and never past his run-up",
            [wait[wait.length - 1].pose, wait[wait.length - 1].faces, wait[wait.length - 1].x,
                Math.max(...wait.map(on => on.x))], ["Sat", 1, 62, 62]);
        // On the floor with her, as where they fell together, his way to
        // the edge may lie through her.
        const floored = (her, over) => frames(Posts.shows(Waits.raised(Mail.relaid(
            grounded.packs.done, low.side, low.puppy), low.puppy.lifted),
        Object.assign({ along: "there waits" }, off, { side: low.side }),
        paced(Letters.laid(laidOn("loneOver", 650, { side: low.side })), { chase: {
            legs: low.legs, her, over, left: 9000, pace: 2, waits: true, faces: -1 } })))
            .map(on => on.x);
        expect("waiting on the floor to go round he's never past her while she's on the "
            + "floor before him: the bag's place short of her on his side, and only "
            + "turned about where he's nearer; she up on her top or behind him, he goes "
            + "his run-up short of the edge, under her",
            [[300, -868], [100, -868], [300, 0], [0, -868]].map(([her, over]) =>
                [Math.min(...floored(her, over)), Math.max(...floored(her, over))]),
            [[43, 224], [40, 43], [43, 612], [43, 612]]);
    }

    // To the next column's lower window and back up where no edge serves both
    // tops (Hops.heads; rounds() holds the way round): forward all the way.
    function crosses(expect) {
        const all = frames(shown(packed("tall", 896, { side: -1 }), "under", 420, {}));
        const air = all.filter(on => on.up !== 434 && on.up !== 0);
        const first = all.indexOf(air[0]);
        // In under the window over her top he's no higher than his drawing
        // has rows clear: his head was behind its corner (a real niri, 2026-12-17).
        const clear = on => MarginCat.clearOver(Drawings.poses[`puppyPosting${on.pose}`]);
        expect("off his top's inner end he goes forward and down beside the next column's "
            + "side, and in under the window over hers only at its foot",
            [all[first - 1].x, told(air), air.every((on, at) => at === 0 || on.x <= air[at - 1].x),
                Math.min(...air.slice(0, -2).map(on => on.x)), air[air.length - 1].x,
                air.filter(on => on.x < 268).every(on => on.up <= clear(on))],
            [300, ["Leaping", "Tucked", "DroppingA", "DroppingB"], true, 268, 252, true]);
        const walks = frames(shown(packed("tall", 896, { side: -1 }), "under", 420,
            { her: 200, left: 3000 }));
        const on = walks.filter(one => one.up === 0);
        expect("on her top he's never nearer than his bag's place, and there after she sits",
            [Math.min(...walks.filter(one => one.up === 0).map(one => one.x)),
                walks.length > 180 + 15, on[on.length - 1].x],
            [44, true, 44]);
        // She has ten seconds of walk left as he sets off round: he holds back 92 frames.
        const from = packed("tall", 896, { side: -1 });
        const head = headed(from, "under", 420);
        const lies = Letters.laid(laidOn("under", 420, { side: head.side }));
        const round = Mail.script(Waits.raised(Mail.relaid(from.packs.done, head.side,
            head.puppy), head.puppy.lifted), paced(lies, {}));
        Leaps.goes(round, { legs: head.legs, her: 300, left: 10000, pace: 2 });
        expect("how long he holds back before his legs is found in a dozen askings at the "
            + "most, each his whole way played, not one for every four frames of it",
            [round.asked <= 12, round.steps[0].ms > 0], [true, true]);
        // The same, a turn's room at a time: cut short, it's made on from what it keeps.
        const whole = shown(from, "under", 420, { her: 300, left: 10000 });
        const plans = Rests.plans(Rests.ROOM);
        let turns = 0;
        let cut = null;
        while (cut === null && turns < 40) {
            turns += 1;
            plans.room = Rests.ROOM;
            try {
                cut = shown(from, "under", 420, { her: 300, left: 10000, plans });
            } catch (late) {
                cut = late === Rests.LATER ? null : late;
            }
        }
        expect("planned a turn's room at a time his way round is the way planned whole, in "
            + "a few turns of the thread that hears Joel's keys",
            [turns > 1 && turns <= 12, cut.ends, cut.steps.length],
            [true, whole.ends, whole.steps.length]);
    }

    // Her mind changed as he waited, and there's no way to her from his
    // top: by the air, from where he stands.
    function quits(expect) {
        const from = packed("over", 300, { side: 1 });
        const head = headed(from, "under", 240);
        const lies = Letters.laid(laidOn("under", 240, { side: head.side }));
        const stood = Waits.raised(Mail.relaid(from.packs.done, head.side, head.puppy),
            head.puppy.lifted);
        const gone = Posts.shows(stood, Object.assign({}, off, { side: head.side }),
            paced(lies, {}));
        const all = frames({ steps: gone.steps.slice(0, -1) })
            .concat(gone.steps.slice(-1)[0].way.map(on => ({ pose: on.pose, up: on.y })));
        expect("with no way from his top he springs out from where he stands, his bag on",
            [gone.steps.length, all[0].up, all[0].pose, all[all.length - 1].up - 434,
                all.every((on, at) => at === 0 || on.up >= all[at - 1].up), gone.done.puppy],
            [1, 434, "puppyPostingSquatting", 32, true, null]);
    }

    // niri scrolls the strip under him as he goes after her, the keys
    // gone on to a column off the glass (Joel, 2026-12-16 19:24Z: "the
    // puppy is not racing across the screen, he jumps up and down from the
    // top"): the window her seat is counted from says so, and all the
    // ledge keeps of the screen goes over with the tops.
    function scrolls(expect) {
        const sat = { id: 7, column: 2, row: 1, left: 736, top: 34, width: 688, height: 832 };
        const said = more => Waits.scrolled(sat, Object.assign({}, sat, more));
        expect("a scroll is her sat window moved across in its column, at its top and its size",
            [said({ left: 32 }), said({ left: 736.4 }), said({ id: 8, left: 32 }),
                said({ column: 1, left: 32 }), said({ left: 32, width: 300 }),
                said({ left: 32, top: 400 }), said({ left: 32, height: 400 }),
                Waits.scrolled(null, sat), Waits.scrolled(sat, null),
                Waits.scrolled(Object.assign({}, sat, { column: null }),
                    Object.assign({}, sat, { column: null, left: 32 }))],
            [-704, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        const top = left => ({ left, top: 34, width: 688 });
        const kept = { drawnAt: { x: 98, y: 2 }, laidAt: null, drawnOn: top(32), perch: null,
            heard: { at: 5, bound: { x: 98, y: 2, left: 900, column: top(32),
                tops: [top(736), top(32)], tiles: null } },
            leapt: { to: "98,2", hops: 1 }, backed: "", tailed: "98,2",
            wantedFor: JSON.stringify({ laid: false, along: "98,2 waits" }) };
        const over = Waits.shifted(kept, -704.5);
        expect("all it keeps goes over with the tops, and each seat's name with it",
            [over.drawnAt, over.laidAt, over.drawnOn, over.perch, over.heard.at,
                [over.heard.bound.x, over.heard.bound.left, over.heard.bound.column.left],
                over.heard.bound.tops.map(one => one.left), over.heard.bound.tiles, over.leapt,
                over.backed, over.tailed, over.wantedFor, Waits.shifted(Object.assign({}, kept,
                    { wantedFor: "" }), 8).wantedFor],
            [{ x: -606.5, y: 2 }, null, top(-672.5), null, 5, [-606.5, 900, -672.5],
                [31.5, -672.5], null, { to: "-606.5,2", hops: 1 }, "", "-606.5,2",
                JSON.stringify({ laid: false, along: "-606.5,2 waits" }), ""]);
        // His laptop's halves after a scroll: the window she left off the
        // glass, the one she's over and the one she's bound for.
        const [left, mid, right] = [top(-656), top(64), top(784)];
        const to = { x: 1112, y: 2, column: right, tiles: [mid, right] };
        const lower = { left: 784, top: 450, width: 688 };
        expect("the top he packs on is ground to run from: before hers where it's a leap from "
            + "them, with the tiles between where none are said, and never by a climb, a "
            + "gap too wide or to a window that floats",
            [Waits.grounds([mid, right], left, to, 1),
                Waits.grounds([left, mid, right], left, to, 1),
                Waits.grounds(null, left, to, 1), Waits.grounds([right], left, to, 1),
                Waits.grounds(null, left, Object.assign({}, to, { tiles: [right] }), 1),
                Waits.grounds(null, left, Object.assign({}, to, { column: lower }), 1),
                Waits.grounds(null, right, to, 1), Waits.grounds(null, null, to, 1),
                Waits.grounds(null, left, Object.assign({}, to,
                    { column: Object.assign({ floats: true }, right) }), 1),
                Waits.grounds(null, right, Object.assign({}, to, { column: left }), 1)],
            [[left, mid, right], [left, mid, right], [left, mid, right], [right], null, null,
                null, null, null, [left, mid, right]]);
        // Cut by the glass, the top he packed on and her seat's are said
        // among the tiles as far as they're seen.
        const [cut, next, far] = [top(-200), top(520), top(1240)];
        expect("what's seen of his own top or of hers among the tiles is no tile between them",
            Waits.grounds(null, cut, { x: 1300, y: 2, column: far, tiles: [
                { left: 0, top: 34, width: 488 }, next, { left: 1240, top: 34, width: 200 }] }, 1),
            [cut, next, far]);
        const whole = { wide: 32, across: 1440, part: false };
        const part = { wide: 32, across: 1440, part: true };
        expect("a seat's name is one though two sums of it differ in the last place; and he's "
            + "off the glass wholly only with no pixel on it, in part with any off it",
            [Waits.named({ x: 653.3333333333334, y: 2 }) === Waits.named({ x: 653.3333333333333,
                y: 2 }), Waits.named(null), Waits.unseen(-32, whole), Waits.unseen(-31, whole),
                Waits.unseen(1440, whole), Waits.unseen(-1, part), Waits.unseen(0, part),
                Waits.unseen(1408, part), Waits.unseen(1409, part)],
            [true, "", true, false, true, true, false, false, true]);
        const at = { her: 188, puppy: 234, way: -1, free: true, over: 0 };
        expect("on her ground he's held where his next drawing would have him nearer her than "
            + "his bag's place, and not while she's that far on",
            [Waits.crowds({ x: 231, set: "afoot" }, at),
                Waits.crowds({ x: 231, set: "afoot" }, Object.assign({}, at, { her: 180 })),
                Waits.crowds({ x: 233, set: "afoot" }, at),
                Waits.crowds({ x: 231, lifted: 40, set: "afoot" }, at)],
            [true, false, false, false]);
    }

    // To a window that floats: one arc across the face of the one under.
    function floats(expect) {
        const from = packed("tall", 1106, { side: -1 });
        const head = Hops.heads(from.lies, laidOn("floating", 956, {}), from.packs.done.puppy,
            { tiles: glass, perch: tiles.tall });
        const lies = Letters.laid(laidOn("floating", 956, { side: head.side }));
        const all = frames(Posts.shows(Waits.raised(Mail.relaid(from.packs.done, head.side,
            head.puppy), head.puppy.lifted), Object.assign({ along: "there" }, off,
            { side: head.side }), paced(lies, { chase: { legs: head.legs, her: 0, left: 0,
                pace: 2 } })));
        const air = all.filter(one => one.up !== 220 && one.up !== 0);
        expect("out to where a leap begins, turned, one arc of under a second and a third",
            [told(all.slice(0, all.indexOf(air[0]))).filter(pose => !/^[A-D](On)?$/.test(pose)),
                air.length <= 78, air.every((one, at) => at === 0 || one.x <= air[at - 1].x),
                all[all.length - 1].x, all[all.length - 1].up],
            [["Veering", "About", "Veering", "Squatting"], true, true, 44, 0]);
    }
}

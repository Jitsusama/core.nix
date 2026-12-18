// The puppy coming in behind the margin's cat as she moves between
// workspaces (Joel, 2026-12-15: "i also think he should have like a
// mailbag and follow after the kitty when I move windows and shit like
// that"): gone with the pile as her workspace slid off, it's in over
// the end of her new top she came by while she walks her last stretch,
// and trails her to her seat, as MarginCatComes.js has it, in Qt's own
// engine. margin-cat-ledge-view.qml holds that the view asks for it.
// And its coming along the tops where her own top's end is out in the
// screen (Joel, 2026-12-16 19:24Z: "the puppy is not racing across the
// screen, he jumps up and down from the top").
import QtQuick
import "Cases.js" as Cases
import "Ledge.js" as Ledge
import "MarginCatComes.js" as Comes
import "MarginCatFollows.js" as Follows
import "MarginCatLetters.js" as Letters
import "MarginCatMail.js" as Mail
import "MarginCatPosts.js" as Posts
import "MarginCatTrots.js" as Trots

QtObject {
    Component.onCompleted: {
        const failures = Cases.failed(expect => {
            heads(expect);
            trails(expect);
            closes(expect);
            enters(expect);
            arrives(expect);
            sides(expect);
            leaves(expect);
            bounds(expect);
        });
        for (const failure of failures)
            console.warn(failure);
        Qt.exit(failures.length === 0 ? 0 : 1);
    }

    // His laptop's screen, 1,440 by 900, a pixel of the puppy's one of
    // its own and her square 32 as his is: two columns a gap of 32
    // apart, as far from the screen's edges and under its top.
    readonly property var tiles: ({
        west: { left: 32, top: 32, width: 672 },
        east: { left: 736, top: 32, width: 672 },
        under: { left: 32, top: 466, width: 672 },
        lone: { left: 384, top: 32, width: 672 },
        third: { left: 502, top: 32, width: 436 },
        low: { left: 1100, top: 300, width: 200 }
    })
    function laidOn(tile: string, x: real): var {
        return { seat: { x, y: 0 }, wide: 32, pixel: 1, across: 1440, corner: null, count: 3,
            column: tiles[tile] };
    }
    // His coming behind her to her seat at `seat` on a `tile`'s top as
    // she walks to it from `from`, a letter `waited` on or not: the
    // ledge as it lies there, his showing, every frame of it and the
    // frame she sits in.
    function coming(tile: string, seat: real, from: real, waited: bool): var {
        const head = Comes.heads(laidOn(tile, seat), { x: from, y: 0 }, 0);
        const lies = Letters.laid(Object.assign(laidOn(tile, seat), { side: head.side }));
        const at = { slowdown: 1, ends: lies.ends, back: lies.back, closed: lies.closed,
            screen: lies.screen };
        const sits = head.her / 2;
        const showing = Posts.shows(Object.assign(Mail.bare(), { seen: 3 }),
            Ledge.want(0, false, { laid: false, after: true, along: "trails" }),
            Object.assign({ chase: { her: head.her, pace: 2, left: sits * Trots.TICK,
                trails: true, side: head.side, waited, gaps: [] } }, at));
        const all = [];
        for (const on of Ledge.drawn(showing)) {
            for (let more = Math.round(on.ms / Trots.TICK); more > 0; more -= 1)
                all.push(on.stands);
        }
        // How far behind her middle his drawing begins, at the nearest, as she walks.
        const behind = all.map((stands, frame) => stands.puppy === null || frame >= sits ? 1e9
            : stands.puppy.x - head.her * (1 - (frame + 1) / sits));
        return { head, lies, at, showing, all, sits, least: Math.min.apply(null, behind) };
    }
    function told(all: var): var {
        return all.map(stands => (stands.puppy?.pose ?? "").replace(/^puppy(Posting|Bearing)?/, ""))
            .filter((pose, at, poses) => at === 0 || pose !== poses[at - 1]);
    }

    // Where he can come in behind her: she's whole on her seat's top
    // and walking to it, the end behind her is within a bound of the
    // screen's edge, and that side of her seat has room for him.
    function heads(expect) {
        const there = (tile, seat, place, kept) => Comes.heads(laidOn(tile, seat), place, kept);
        expect("she's whole on her new top and walks to her seat: he comes by the end behind "
            + "her, the pile to lie on the side she came from",
            [there("east", 1000, { x: 1340, y: 0 }, 0), there("west", 300, { x: 60, y: 0 }, 0)],
            [{ side: 1, her: 340 }, { side: -1, her: 240 }]);
        expect("not while she's off that top, climbing to it or hanging over its end, nor "
            + "once she's at her seat",
            [there("east", 1000, { x: 1340, y: 40 }, 0), there("east", 1000, { x: 1390, y: 0 }, 0),
                there("east", 1000, { x: 1000, y: 0 }, 0)], [null, null, null]);
        expect("nor where the end she came by is out in the screen and not at its edge, or "
            + "her seat is too near that end for the pile, his bag and him",
            [there("west", 300, { x: 600, y: 0 }, 0), there("east", 800, { x: 760, y: 0 }, 0),
                there("east", 1300, { x: 1370, y: 0 }, 0)], [null, null, null]);
        expect("coming already, he comes on by that side however she walks",
            [there("east", 1000, { x: 990, y: 0 }, 1)], [{ side: 1, her: -10 }]);
    }

    // In over the end of her top she came by, and after her at her pace.
    function trails(expect) {
        const came = coming("east", 1000, 1340, false);
        const drawn = came.all.filter(stands => stands.puppy !== null);
        const air = drawn.filter(stands => stands.puppy.lifted > 0);
        const ground = drawn.slice(drawn.indexOf(air[air.length - 1]) + 1);
        expect("gone with the pile, he's in behind her on her last stretch: unseen until "
            + "she's far enough along, then in a jump over the gap from the screen's edge",
            [came.showing.steps.map(step => step.beat).filter((beat, at, beats) =>
                at === 0 || beat !== beats[at - 1]), came.all.length - drawn.length,
                told(drawn).slice(0, 4), air.length, air[0].puppy.x, air[air.length - 1].puppy.x,
                Math.max.apply(null, air.map(stands => stands.puppy.lifted)),
                came.showing.steps.find(step => step.way).past],
            [["trails", "follows", "hails"], 4, ["Leaping", "Tucked", "Reaching", "Landing"], 19,
                421, 360, Follows.LEAPS.rises, 1]);
        expect("he trails her at her pace, never within 62 pixels of her as she walks, and "
            + "halts at the bag's place with his bag on inside 1.2 seconds of her sitting",
            [ground.every((stands, at) => at === 0
                || ground[at - 1].puppy.x - stands.puppy.x <= 2), came.least >= Mail.OVER + 16,
                came.least, came.all.length - came.sits, came.showing.done.puppy,
                came.showing.steps[came.showing.steps.length - 1].rest],
            [true, true, 66, 54, { pose: Mail.DRAWN.posts[Trots.STOOD], x: Mail.OVER, faces: -1,
                set: "laden" }, true]);
        const sat = Posts.shows(came.showing.done, Ledge.want(3, false, { side: 1 }), came.at);
        expect("she sits and he lays the pile out beside her, on the side she came from",
            [Ledge.beats(sat).slice(0, 2), sat.done.lie, sat.done.side, sat.done.puppy.set],
            [["unloads", "unpacks"], [14, 19, 24], 1, "sat"]);
        const bore = coming("east", 1000, 1340, true);
        const held = Posts.shows(bore.showing.done, Ledge.want(3, true, { side: 1 }), bore.at);
        expect("somebody waiting, that letter is in his jaws from the screen's edge to her "
            + "seat, and held out as he sits",
            [told(bore.all.filter(stands => stands.puppy !== null)).slice(0, 4),
                bore.all.every(stands => (stands.puppy === null) === (stands.held === null)),
                bore.showing.done.held, Ledge.beats(held), held.done.offers, held.done.lie],
            [["Leaping", "Tucked", "Reaching", "Landing"], true,
                Mail.jaws(Mail.OVER, Mail.CARRIED), ["unloads", "sweeps", "sits", "offers"], true,
                [14, 19]]);
    }

    // She's far along her top already as he comes: he gallops to close,
    // and is down to her pace before he's within 108 pixels of her, at
    // her heel (Follows.HEEL; it was 240, wherever his start left him).
    function closes(expect) {
        const came = coming("east", 800, 1100, false);
        const poses = told(came.all.filter(stands => stands.puppy !== null));
        expect("far behind her he's in over the edge in his stride and gallops to close, and "
            + "trots at her pace at her heel, 110 pixels behind her at the nearest",
            [poses.slice(0, 5), Math.round(came.least), came.least >= Follows.HEEL,
                came.showing.done.puppy.x],
            [["BoltingB", "BoltingC", "BoltingD", "BoltingA", "BoltingB"], 110, true, Mail.OVER]);
    }

    // Her seat on a `tile`'s top with those of `glass` in sight, the
    // ledge as it lies there and his way in along the tops.
    function sought(tile: string, seat: real, glass: var): var {
        const at = Object.assign(laidOn(tile, seat),
            { seat: { x: seat, y: tiles[tile].top - 32 } });
        const lies = Letters.laid(at);
        return { lies, way: Comes.enters(lies, at, glass?.map(name => tiles[name]) ?? null) };
    }
    // His coming with three letters to a seat at 500, or as `how` says
    // (`seat`, `count`), told his way in or not, a letter `waited` on or
    // not: every frame of it to his halt.
    function brought(tile: string, glass: var, how: var): var {
        const { lies, way } = sought(tile, how.seat ?? 500, glass);
        const at = { slowdown: 1, ends: lies.ends, back: lies.back, closed: lies.closed,
            screen: lies.screen, chase: way === null ? null : { enters: way } };
        const showing = Posts.shows(Mail.bare(),
            Ledge.want(how.count ?? 3, how.waited ?? false, { side: lies.side }), at);
        const all = [];
        for (const on of Ledge.drawn(showing)) {
            for (let more = Math.round(on.ms / Trots.TICK); more > 0; more -= 1)
                all.push(on);
        }
        return { way, showing, to: all.slice(0, all.findIndex(on => on.beat === "hails")) };
    }

    // Where he comes in along the tops: her own top's end out in the
    // screen, by the top that ends beside the screen's edge on the
    // pile's side.
    function enters(expect) {
        const far = sought("west", 500, ["west", "east"]).way;
        expect("her top's end on the pile's side is out in the screen: he's in from past the "
            + "screen's edge by the next window's top, a jump onto it and one over the gap "
            + "between the two",
            [far.puppy, far.legs, far.pace],
            [{ x: 924, faces: -1, lifted: 0, past: 1 }, [{ runs: Mail.OVER, up: 0,
                gaps: [{ from: 892, to: 924 }, { from: 188, to: 220 }] }], 2]);
        const down = sought("under", 500, ["west", "east", "under"]).way;
        expect("onto a window lower than the one beside the edge he's along that top and down "
            + "beside her window's side",
            [down.puppy.lifted, down.legs.map(leg => leg.hops ?? leg.runs)],
            [434, [220, "drops", Mail.OVER]]);
        expect("not where her own top ends beside the screen's edge, where no top does, or "
            + "with no windows told: he comes as he did",
            [sought("west", 200, ["west", "east"]).way, sought("west", 500, ["west"]).way,
                sought("west", 500, null).way], [null, null, null]);
    }

    // The side the pile is laid on with none lying: the one a way in
    // reaches the screen's edge by (Joel, 2026-12-16 19:24Z: "he jumps
    // up and down from the top"), she sat at the middle of what's seen
    // of her `column` with those of `glass` in sight. As it was laid,
    // and as it's laid now.
    function picked(column: var, glass: var): var {
        const seen = [Math.max(0, column.left), Math.min(1440, column.left + column.width)];
        const at = { seat: { x: (seen[0] + seen[1]) / 2 - 16, y: 0 }, wide: 32, pixel: 1,
            across: 1440, corner: null, count: 1, column };
        const row = side => Letters.laid(Object.assign({}, at, { side }));
        return [Letters.laid(at).side, Comes.sided({ "1": row(1), "-1": row(-1) }, at, glass)];
    }

    // Whether its way is sought over other tops than hers, she sat at the
    // middle of her `column`: in with none lying, and out with the pile
    // on her right and on her left.
    function asks(column: var): var {
        const at = { seat: { x: column.left + column.width / 2 - 16, y: 0 }, wide: 32, pixel: 1,
            across: 1440, corner: null, count: 1, column };
        const row = side => Letters.laid(Object.assign({}, at, { side }));
        const rows = { "1": row(1), "-1": row(-1) };
        return [Comes.seeks(rows, null), Comes.seeks(rows, row(1)), Comes.seeks(rows, row(-1))];
    }
    function sides(expect) {
        const { west, east } = tiles;
        const mid = { left: 384, top: 32, width: 320 };
        const far = { left: 560, top: 32, width: 320 };
        expect("sat at her top's middle the pile was ever on her right: on a lone column by "
            + "the screen's left edge it's on her left, the side he can run in by; by the "
            + "right edge, or with a top beside that reaches it, on her right, ground all the "
            + "way before a bound from the nearer edge; both served, by the nearer edge; and "
            + "with neither, as ever",
            [picked(west, [west]), picked(east, [east]), picked(mid, [mid, east]),
                picked(west, [west, east]), picked(east, [west, east]), picked(far, [far])],
            [[1, -1], [1, 1], [1, 1], [1, -1], [1, 1], [1, 0]]);
        // What's seen of a column the glass cuts, as her screen says it.
        const right = { left: 96, top: 32, width: 800 };
        const cut = wide => ({ left: 0, top: 32, width: wide });
        expect("a top cut by the glass is ground to come in by as far as it's seen, from 64 "
            + "of his pixels; and none at 63, nor to bound over, a window in his way",
            [picked(right, [cut(64), right]), picked(right, [cut(63), right])],
            [[1, -1], [1, 0]]);
        // At rest her screen hears her own tile alone (2026-11-12), so
        // the others are asked for only where his way needs them.
        expect("his way is sought over other tops only where her own doesn't reach the "
            + "screen's edge: in, on neither side; out, on the pile's",
            [asks(west), asks(east), asks(mid)],
            [[false, true, false], [false, false, true], [true, true, true]]);
    }

    // With nothing left for him he goes out along the tops, where her
    // own top's end is out in the screen.
    function leaves(expect) {
        const at = Object.assign(laidOn("west", 352), { count: 1 });
        const lies = Letters.laid(Object.assign({}, at, { side: 1 }));
        const glass = [tiles.west, tiles.east];
        const way = Comes.exits(lies, at, glass);
        expect("her top's end on the pile's side out in the screen, his way out is over the "
            + "gap to the next top, along it and off over the screen's edge",
            [lies.ends, lies.screen.ends, way],
            [336, 736, { out: 1072 + 32 + Trots.HURRIES,
                gaps: [{ from: 336, to: 368 }, { from: 1040, to: 1072 }], pace: 2 }]);
        expect("none where her own top reaches the screen's edge, where no top beside does, "
            + "where the next is more than a leap off, or with no windows told",
            [Comes.exits(Letters.laid(Object.assign({}, at, { side: -1 })), at, glass),
                Comes.exits(lies, at, [tiles.west]),
                Comes.exits(lies, at, [tiles.west, { left: 800, top: 32, width: 608 }]),
                Comes.exits(lies, at, [tiles.west, tiles.under]), Comes.exits(lies, at, null)],
            [null, null, null, null, null]);
        const base = { slowdown: 1, ends: lies.ends, back: lies.back, closed: lies.closed,
            screen: lies.screen };
        const sat = Posts.shows(Mail.bare(), Ledge.want(1, false), base).done;
        const going = chase => Posts.shows(sat, Ledge.want(0, false),
            Object.assign({ chase }, base));
        const out = Ledge.drawn(going({ exits: way })).filter(on => on.beat === "goes");
        const named = all => all.map(on => on.stands.puppy.pose);
        const air = out.filter(on => on.stands.puppy.lifted > 0);
        expect("he turns from her, is off from his stand into his gallop, jumps each gap and "
            + "is gone over the screen's edge at it, never up to the screen's top",
            [Ledge.beats(going({ exits: way })).slice(-2), going({ exits: way }).done.puppy,
                named(out).some(pose => Mail.DRAWN.gallops.includes(pose)),
                named(out).some(pose => /Springing|Squatting/.test(pose)),
                Math.max.apply(null, air.map(on => on.stands.puppy.lifted)) <= Follows.LEAPS.rises,
                air.length > 0, out[out.length - 1].stands.puppy.x >= 1072,
                out.every((on, nth) => nth === 0
                    || on.stands.puppy.x >= out[nth - 1].stands.puppy.x),
                out.every(on => on.stands.puppy.past === 1 && on.stands.puppy.faces === 1)],
            [["turns", "goes"], null, true, false, true, true, true, true, true]);
        expect("told no way out he springs up from beside her, as ever",
            named(Ledge.drawn(going(null)).filter(on => on.beat === "goes"))
                .some(pose => /Springing/.test(pose)), true);
    }

    // A window alone on its workspace sits mid-glass on his niri, no top
    // between it and either edge (Joel, 2026-12-16 19:24Z: "the puppy is
    // not racing across the screen, he jumps up and down from the top"):
    // he's in and out in one bound between the screen's edge and her top.
    function bounds(expect) {
        const { lies, way } = sought("lone", 704, ["lone"]);
        const at = Object.assign(laidOn("lone", 704), { seat: { x: 704, y: 0 } });
        expect("a half alone mid-glass, 384 of his pixels from the edge: his way in is one "
            + "bound from past the edge onto her top's end, and his way out one off it",
            [lies.ends, lies.screen.ends, way, Comes.exits(lies, at, [tiles.lone])],
            [336, 384, { puppy: { x: 720, faces: -1, lifted: 0, past: 1 },
                legs: [{ runs: Mail.OVER, up: 0, gaps: [{ from: 336, to: 720 }] }], pace: 2,
                bound: true },
                { out: 720 + 32 + Trots.HURRIES, gaps: [{ from: 336, to: 720, falls: true }],
                    pace: 2, bound: true }]);
        expect("not past a window that stands between her top's end and the edge, whatever "
            + "its height: it would be in his way",
            [sought("lone", 704, ["lone", "low"]).way,
                Comes.exits(lies, at, [tiles.lone, tiles.low])],
            [null, null]);
        // Each frame he's in the air: how far over her ground, and his drawing.
        const aired = /Rising|Leaping|Tucked|Reaching|Falling/;
        const flown = all => all.filter(on => aired.test(on.stands.puppy.pose))
            .map(on => ({ x: on.stands.puppy.x, up: on.stands.puppy.lifted,
                pose: on.stands.puppy.pose.replace(/^puppy(Posting|Bearing)/, "") }));
        const held = (air, pose) => air.filter(on => on.pose === pose).length;
        const ups = air => air.map(on => on.up);
        const came = brought("lone", ["lone"], { seat: 704, count: 1 });
        const air = flown(came.to);
        const paces = air.slice(1).map((on, nth) => air[nth].x - on.x);
        expect("right under the screen's top he doesn't fly flat: he's in the air at the edge "
            + "from the first, 100 pixels under her top's level, and leaps up onto her top's "
            + "end in one arc, 42 frames at his gallop's pace, its peak late and no higher "
            + "than his drawing clears, over her top's level for his last twenty",
            [air[0].x > 700, air.length, Math.max.apply(null, paces), Math.min.apply(null, paces),
                air[0].up, Math.max.apply(null, ups(air)), ups(air).indexOf(11),
                air.slice(-20).every(on => on.up > 0), air[air.length - 1].up,
                came.to.some(on => on.stands.puppy.pose.includes("Dropping"))],
            [true, 42, 10, 9, -100, Follows.LEAPS.clear, 30, true, 1, false]);
        expect("his drawings follow the arc: leaping as he rises, tucked about its peak, "
            + "reaching as he comes down; and none is held past twenty frames, the long "
            + "rise from under her top shared with the drawing the theme has for it",
            ["Rising", "Leaping", "Tucked", "Reaching", "Falling"].map(pose => held(air, pose)),
            [14, 14, 8, 6, 0]);
        const ran = came.to.slice(air.length, air.length + 40).map(on => on.stands.puppy);
        const strides = ran.slice(1).map((on, nth) => ran[nth].x - on.x);
        // How many frames each drawing of some frames is in, but their last's, and
        // the briefest of them.
        const shown = all => all.reduce((runs, on, nth) =>
            (on.pose === all[nth - 1]?.pose ? runs.slice(0, -1).concat(runs[runs.length - 1] + 1)
                : runs.concat(1)), []).slice(0, -1);
        const briefest = all => Math.min.apply(null, shown(all));
        // His gather was held eleven frames over 60 pixels of her top until 2026-12-18,
        // a slide on one pose (E6N55C: "legs turning the whole way down to the stand").
        const turns = ran.map(on => on.pose.replace("puppyBolting", ""))
            .filter((pose, nth, all) => pose !== all[nth - 1]);
        expect("landed, his legs turn as he eases: his gather for three frames, then his "
            + "gallop's four in turn, upright short of his bolt, none shown over four frames",
            [turns.slice(0, 6), shown(ran)[0], Math.max.apply(null, shown(ran))],
            [["D", "A", "Upright", "C", "D", "A"], 3, 4]);
        // Wherever in its turn his gallop is as he lands: `push` frames short of its
        // next push, at his canter's pace, with `frames` of his run before him.
        const lit = (push, frames) => Trots.strode(Array.from({ length: frames }, (_, nth) =>
            ({ x: 400 - 4 * nth, pose: Mail.DRAWN.canters[Math.floor(
                ((((nth - push) % 12) + 12) % 12) / 3)] })),
        { gallops: Mail.DRAWN.gallops, canters: Mail.DRAWN.canters, glass: 1 });
        const all = Array.from({ length: 12 }, (_, push) => lit(push, 60));
        const order = [3, 0, 1, 2, 3].map(nth => Mail.DRAWN.canters[nth]);
        expect("so it is whichever stride his gallop was in as he landed, with run enough "
            + "before him: gather, push, upright, then on, no drawing under three frames nor "
            + "over four; and with too little run his strides are left as they were",
            [all.every(way => way.map(on => on.pose).filter((pose, nth, each) =>
                pose !== each[nth - 1]).slice(0, 5).join() === order.join()),
                Math.min.apply(null, all.map(way => briefest(way.slice(0, 36)))),
                Math.max.apply(null, all.map(way => Math.max.apply(null, shown(way)))),
                lit(7, 12).map(on => on.pose).join() === lit(7, 12).map((on, nth) =>
                    Mail.DRAWN.canters[Math.floor((((nth - 7) % 12) + 12) % 12 / 3)]).join()],
            [true, 3, 4, true]);
        const eased = [air[air.length - 1].x - ran[0].x].concat(strides);
        expect("he lands into his gallop with no drawing held, and eases along her top from "
            + "the ten pixels a frame he flew at, eight, eight again, then his bolt's six: no "
            + "frame a stop, none faster than the one before, no drawing under three frames",
            [ran.some(on => on.pose.includes("Landing")), ran[0].x < 304, eased.slice(0, 3),
                eased.every(size => size > 0), eased.every((size, nth) =>
                    size <= (nth === 0 ? paces[paces.length - 1] : eased[nth - 1])),
                briefest(ran)],
            [false, true, [8, 8, 6], true, true, 3]);
        const to = { slowdown: 1, ends: lies.ends, back: lies.back, closed: lies.closed,
            screen: lies.screen };
        const sat = Posts.shows(Mail.bare(), Ledge.want(1, false), to).done;
        const went = Ledge.drawn(Posts.shows(sat, Ledge.want(0, false), Object.assign(
            { chase: { exits: Comes.exits(lies, at, [tiles.lone]) } }, to)));
        const aloft = flown(went);
        const outs = went.filter(on => on.beat === "goes").map(on => on.stands.puppy);
        const lift = outs.findIndex(on => aired.test(on.pose));
        expect("out is its mirror: at his bolt by her top's end and pushed off it into the "
            + "ten he flies at, from a drawing he's in three frames at the least, in a small "
            + "rise, then falling away to go out over the edge 100 pixels under her top's "
            + "level, 42 frames from where his stride left him, never up to the screen's top",
            [aloft.length, outs[lift - 1].x - outs[lift - 2].x, outs[lift].x - outs[lift - 1].x,
                briefest(outs.slice(lift - 30, lift).reverse()), ups(aloft).indexOf(11),
                aloft[aloft.length - 1].up, aloft[aloft.length - 1].x > 700,
                ["Rising", "Leaping", "Tucked", "Reaching", "Falling"]
                    .map(pose => held(aloft, pose)),
                went.some(on => on.stands.puppy.pose.includes("Springing"))],
            [42, 6, 10, 3, 8, -100, true, [0, 6, 8, 14, 14], false]);
        const far = sought("third", 704, ["third"]);
        const third = flown(brought("third", ["third"], { seat: 704, count: 1 }).to);
        expect("within 502 pixels of the glass and 54 frames at his gallop: a third alone on "
            + "his laptop is 502 from the edge, his longest, which he comes over 117 under "
            + "her top's level, his fall the lighter for it; his desk's half, 676 of his "
            + "pixels and 451 of the glass, he bounds, and its third not; and never off a "
            + "top too short for the pile",
            [far.lies.screen.ends, far.way?.bound, Comes.exits(far.lies, at, [tiles.third])?.bound,
                third.length, third[0].up, Math.max.apply(null, ups(third)),
                Comes.bounds({ ends: 200, pixel: 1, screen: { ends: 502 } }),
                Comes.bounds({ ends: 200, pixel: 1, screen: { ends: 503 } }),
                Comes.bounds({ ends: 200, pixel: 2 / 3, screen: { ends: 676 } }),
                Comes.bounds({ ends: 200, pixel: 2 / 3, screen: { ends: 885 } }),
                Comes.bounds({ ends: 100, pixel: 1, screen: { ends: 300 } })],
            [502, true, true, 54, -117, Follows.LEAPS.clear, true, false, true, false, false]);
    }

    // Along the tops to her, galloping, and under five seconds or by
    // the drop as before.
    function arrives(expect) {
        const came = brought("west", ["west", "east"], {});
        const poses = came.to.map(on => on.stands.puppy.pose.replace(/^puppyPosting/, ""))
            .filter((pose, at, all) => at === 0 || pose !== all[at - 1]);
        const air = came.to.filter(on => on.stands.puppy.lifted > 0);
        expect("new mail and her top's end out in the screen: he's in over the screen's "
            + "edge in his stride and gallops to her along the tops, in sight all the way "
            + "and never from over the screen's top",
            [Ledge.beats(came.showing).slice(0, 4), poses.slice(0, 4), came.to[0].stands.puppy.x,
                poses.some(pose => pose.indexOf("Bolting") >= 0), air.length,
                Math.max.apply(null, air.map(on => on.stands.puppy.lifted)),
                came.to.every(on => on.stands.puppy.past === 1)],
            [["follows", "hails", "unloads", "unpacks"],
                ["puppyBoltingB", "puppyBoltingC", "puppyBoltingD", "puppyBoltingA"], 915, true,
                11, 4, true]);
        expect("he's at the bag's place inside four seconds, and lays the pile out there",
            [came.to.length, came.to.length < 4 * 60, came.showing.done.lie,
                came.showing.done.puppy.set], [175, true, [14, 19, 24], "sat"]);
        const bore = brought("west", ["west", "east"], { waited: true });
        expect("somebody waiting, that letter is in his jaws all the way in",
            [bore.to.length, bore.to.every(on => on.stands.held !== null),
                Ledge.beats(bore.showing), bore.showing.done.offers],
            [175, true, ["follows", "hails", "unloads", "sweeps", "sits", "offers"], true]);
        // Onto the stack's lower window from the next column was 6.1 seconds with a
        // creep at each stop, and he dropped in; a seat further along it is over yet.
        const near = brought("under", ["west", "east", "under"], {});
        const long = brought("under", ["west", "east", "under"], { seat: 400 });
        const plain = brought("under", null, { seat: 400 });
        expect("a way along the tops of over six seconds isn't taken: he drops in beside "
            + "her as he did; onto the stack's lower window, 5.6 seconds, he's in along them",
            [long.way !== null, Ledge.beats(long.showing)[0], long.to.length,
                Ledge.beats(near.showing)[0], near.to.length],
            [true, "comes", plain.to.length, "follows", 334]);
        // His news is the last letter lying still at its place, or the
        // one somebody waits on held out: how long after his halt
        // begins that is, in ms, from the far end of her window.
        const lays = (count, waited) => {
            const { showing, to } = brought("west", ["west", "east"], { seat: 100, count, waited });
            const lie = JSON.stringify(showing.done.lie);
            const told = step => JSON.stringify(step.stands.lie) === lie
                && step.stands.offers === showing.done.offers;
            return showing.steps.slice(0, showing.steps.map(told).lastIndexOf(false) + 1)
                .reduce((ms, step) => ms + step.ms, 0) - to.length * Trots.TICK;
        };
        expect("his laying out is under 2.9 seconds however many the letters, so "
            + "after a way in of five at the most no coming's news takes over eight and a half",
            [[1, 2, 3, 4].map(count => Math.round(lays(count, false))),
                [1, 4].map(count => Math.round(lays(count, true)))],
            [[2567, 2600, 2233, 1850], [2050, 2350]]);
        // Not there with a pile he has seen, her top ending beside the
        // screen's edge: where he's first drawn, told it's a first
        // coming or not.
        const edged = sought("west", 200, ["west", "east"]).lies;
        const first = fresh => Ledge.drawn(Posts.shows(Object.assign(Mail.bare(), { seen: 3 }),
            Ledge.want(3, false, { side: edged.side }), { slowdown: 1, ends: edged.ends,
                back: edged.back, closed: edged.closed, screen: edged.screen,
                chase: fresh ? { enters: null, fresh } : null }))[0].stands.puppy.x;
        expect("gone with a workspace that slid off he comes as a first time, over her top's "
            + "end; gone after her by the air, down beside her from over the screen's top",
            [first(true) > edged.ends, first(false)], [true, Mail.OVER]);
    }
}

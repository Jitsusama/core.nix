// The margin cat's ways on and off floating windows, in Qt's own
// JavaScript engine, the one the shell runs it in. The
// `the-margin-cat-sits-above-its-column` check copies
// modules/margin-cat's scripts beside this file and runs
// `qml -platform offscreen margin-cat-floats.qml`. Long because
// every way on and off a float is judged in the one world its
// helpers build, and a split would copy them into each half.
import QtQuick
import "MarginCat.js" as MarginCat
import "MarginCatPaths.js" as Paths
import "MarginCatRoutes.js" as Routes
import "Seated.js" as Seated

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
        // A screen 1,248 across and 800 down, a cat 8 square a cell of 1
        // clear of what it stands on, so it stands 9 above a window's top.
        // A window down the left, two stacked on the right with a gap of
        // 16 between them, and whatever floats in front of them.
        const tiles = [
            { left: 16, top: 16, width: 600, height: 768, column: 0 },
            { left: 632, top: 16, width: 600, height: 376, column: 1 },
            { left: 632, top: 408, width: 600, height: 376, column: 1 }
        ];
        const float = (left, top, width, height) =>
            ({ left, right: left + width, top, bottom: top + height, id: left * 1000 + top });
        const world = more => Object.assign({
            cell: 1, ratio: 1, wide: 8, tall: 8, air: 1, across: 1248, height: 800,
            facing: 1, pause: 0, cols: Paths.columns(tiles, 0), floats: [], floated: []
        }, more);
        const names = way => way.beats.map(beat => beat.name);
        const named = (way, name) => way.beats.find(beat => beat.name === name) ?? null;
        const ends = beat => beat ? [beat.from.x, beat.from.y, beat.to.x, beat.to.y] : null;
        const last = (way, name) => way.beats.filter(beat => beat.name === name).pop() ?? null;

        // Onto one from above: along the tops to over it, and straight
        // down onto it in front of the window behind, landing crouched a
        // beat longer from past a leap's height (VKCF3Z 26038726).
        const low = float(300, 300, 100, 100);
        const onto = Paths.walk({ x: 900, y: 7 }, { x: 346, y: 291 }, world({ floats: [low] }));
        expect("onto a floating window it drops straight down from the top over it",
            ends(named(onto, "falls")), [346, 7, 346, 291]);
        expect("and lands there, never walking through the air",
            names(onto).slice(-2), ["falls", "lands"]);
        const gathers = way => {
            const at = names(way).lastIndexOf("falls");
            const before = way.beats[at - 1];
            return [before.name, before.pose, Math.round(before.ends - before.begins)];
        };
        expect("over it she gathers before she hops down, her walk never ending in a fall",
            gathers(onto), ["crouches", "pouncing", MarginCat.CROUCHES]);
        // Down on one facing the other way from her seat on it, she turns before she walks
        // along it: she was mirrored in the one frame, head for tail.
        const wide = float(560, 300, 120, 100);
        const back = Paths.walk({ x: 300, y: 7 }, { x: 622, y: 291 }, world({ floats: [wide] }));
        const turnsOn = last(back, "turns");
        expect("down on one facing away from her seat she turns before she walks along it",
            [names(back).slice(-6), last(back, "falls").facing, turnsOn.facing, turnsOn.aboard,
                [0, 33, 99].map(ms => Paths.frame(back, turnsOn.begins + ms).drawing)],
            [["crouches", "falls", "lands", "turns", "goes", "settles"], 1, -1, true,
                ["turnedAbout", "halfTurned", "standing"]]);
        const landed = last(onto, "lands");
        expect("landing a beat longer from past a leap's height",
            landed && Math.round(landed.ends - landed.begins), 2 * MarginCat.LANDS);

        // Off one whose focus went: up onto the nearest ledge within a
        // leap, the gap between the right's two windows, 12 above.
        const gapped = float(700, 420, 200, 200);
        const leapsOff = Paths.walk({ x: 760, y: 411 }, { x: 900, y: 7 },
            world({ floats: [gapped] }));
        expect("off it, it crouches and leaps straight up onto the ledge in reach",
            [names(leapsOff).slice(0, 3), ends(leapsOff.beats[1])],
            [["crouches", "leaps", "lands"], [760, 411, 760, 399]]);
        expect("and goes on up from there, never shoved",
            names(leapsOff).includes("shoved"), false);

        // With no ledge in a leap, off its end toward its seat, and down.
        const deep = float(700, 600, 200, 100);
        const dropsOff = Paths.walk({ x: 760, y: 591 }, { x: 300, y: 7 },
            world({ floats: [deep] }));
        expect("too far below a ledge, it walks to its end, hops off and falls",
            names(dropsOff).slice(1, 4), ["goes", "hops", "falls"]);
        expect("off the end nearer its seat, onto what's under",
            [ends(dropsOff.beats[1]), ends(dropsOff.beats[2]), dropsOff.beats[3].to.y],
            [[760, 591, 700, 591], [700, 591, 692, 591], 792]);
        // Sat, her walk along it began on her feet in the one frame: she gets up and
        // turns first, as she does anywhere (Joel, 2026-12-14: "ensure every frame
        // transition looks beautiful").
        expect("sat on one she gets up half turned before she walks along it, never at once",
            [names(dropsOff)[0], ends(dropsOff.beats[0]),
                [0, 66].map(ms => Paths.frame(dropsOff, ms).drawing)],
            ["turns", [760, 591, 760, 591], ["halfTurned", "standing"]]);
        // Set off again partway down a fall in front of the tiled windows she falls on:
        // she was shoved clear of the window behind her, crouched, up its face in 140 ms
        // (Joel, 2026-12-15: "consistent animation speeds, particularly when traveling
        // over distances").
        const again = (way, name, to, floats) => {
            const beat = named(way, name);
            const drawn = Paths.frame(way, (beat.begins + beat.ends) / 2);
            const on = Paths.walk({ x: drawn.x, y: drawn.y }, to,
                world(Object.assign({ hurried: true, floats }, Paths.setOffFrom(drawn))));
            return [drawn.aboard, names(on).slice(0, 3), ends(on.beats[0]).slice(2),
                on.beats.slice(0, 2).map(one => one.aboard === true),
                names(on).includes("shoved")];
        };
        expect("set off again as she drops onto one she falls on onto it, never shoved",
            again(onto, "falls", { x: 900, y: 7 }, [low]),
            [true, ["falls", "lands", "turns"], [346, 291], [true, true], false]);
        expect("and as she falls off one's end, on down in front of them to the floor",
            again(dropsOff, "falls", { x: 760, y: 591 }, [deep]),
            [true, ["falls", "lands", "shakes"], [692, 792], [true, false], false]);
        expect("never leaping far up because a ledge is nearest",
            names(dropsOff).indexOf("leaps") < 0
                || dropsOff.beats[names(dropsOff).indexOf("leaps")].to.y > 591 - 32, true);

        // Closed from under it: off at once from where it stands.
        const closed = Paths.walk({ x: 760, y: 411 }, { x: 900, y: 7 },
            world({ floated: [gapped], hurried: true }));
        expect("its window closed, it leaps up at once, never thinking or walking first",
            [names(closed).slice(0, 3), ends(closed.beats[1])],
            [["crouches", "leaps", "lands"], [760, 411, 760, 399]]);

        const fallsOff = Paths.walk({ x: 760, y: 591 }, { x: 300, y: 7 },
            world({ floated: [deep], hurried: true }));
        expect("closed with no ledge in a leap, it falls straight down in front of what's behind",
            [names(fallsOff).slice(0, 2), ends(fallsOff.beats[0])],
            [["falls", "lands"], [760, 591, 760, 792]]);

        // Along the same one: on its top the whole way.
        const along = Paths.walk({ x: 310, y: 291 }, { x: 346, y: 291 }, world({ floats: [low] }));
        expect("along one floating window it stays on its top, never falling",
            [along.beats.every(beat => beat.to.y === 291), names(along).includes("falls"),
                names(along).includes("shoved")], [true, false, false]);

        // Onto one higher than the window under it: from that window's
        // top beside its side edge, so the arc never crosses its face.
        const under = [{ left: 16, top: 200, width: 400, height: 584, column: 0 }];
        const high = float(300, 170, 200, 100);
        const leapsOn = Paths.walk({ x: 100, y: 191 }, { x: 396, y: 161 },
            world({ cols: Paths.columns(under, 0), floats: [high] }));
        expect("onto one a leap above, it crouches beside its edge, leaps up it and over",
            [names(leapsOn).slice(names(leapsOn).indexOf("leaps") - 1,
                names(leapsOn).indexOf("leaps") + 3), ends(named(leapsOn, "leaps")),
                ends(named(leapsOn, "over"))],
            [["crouches", "leaps", "over", "lands"], [292, 191, 292, 162],
                [292, 162, 300, 161]]);
        expect("then walks its top to its seat",
            ends(last(leapsOn, "goes")), [300, 161, 396, 161]);

        // Past a leap above: up its side and over.
        const higher = float(300, 100, 200, 100);
        const climbsOn = Paths.walk({ x: 100, y: 191 }, { x: 396, y: 91 },
            world({ cols: Paths.columns(under, 0), floats: [higher] }));
        const climbed = named(climbsOn, "climbs");
        expect("onto one past a leap above, it climbs its side, belly to it, and over",
            [ends(climbed), climbed?.turn, names(climbsOn).includes("over")],
            [[292, 187, 292, 96.5], -1, true]);
        expect("never leaping further up than a leap",
            climbsOn.beats.filter(beat => beat.name === "leaps")
                .every(beat => beat.from.y - beat.to.y <= 32), true);
        // She rears to its side out of her walk and comes up over its top as she does a tiled
        // window's, bent over its corner a part more in each of three drawings, each planted
        // (Joel, 2026-12-15 19:39Z: "i do fine her wrapping around window corners looking
        // stupid"), then walks on along it; stopped at its edge she lands facing along it,
        // never crouched on its top a quarter turn round (2026-12-15: "we need to make sure
        // that jumping on to any surface makes sense too").
        const turned = (way, name) => {
            const beat = named(way, name);
            const runs = [];
            for (let t = Math.ceil(beat.begins); t < beat.ends; t += 1) {
                const at = Paths.frame(way, t);
                const drawn = `${at.pose} ${at.turn}`;
                if (runs.length > 0 && runs[runs.length - 1][0] === drawn)
                    runs[runs.length - 1][1] += 1;
                else
                    runs.push([drawn, 1]);
            }
            return runs.map(([drawn, ms]) => [drawn, ms >= 33]);
        };
        const bent = named(climbsOn, "over");
        const set = [0.1, 0.5, 0.9].map(share => Paths.frame(climbsOn,
            bent.begins + share * (bent.ends - bent.begins)));
        expect("onto one she climbs she rears to its side and comes up bent over its corner",
            [turned(climbsOn, "rears"), turned(climbsOn, "over"),
                set.map(one => [one.drawing, one.planted, one.x, one.y]),
                names(climbsOn).slice(names(climbsOn).indexOf("over") + 1)],
            [[["leaping 0", true], ["falling -1", true]],
                ["A", "B", "C", "D", "E", "F"].map(one => [`rounding${one} -1`, true]),
                [["roundingA", true, 292.5, 96], ["roundingD", true, 295.75, 94.75],
                    ["roundingF", true, 298, 94]], ["goes", "settles"]]);
        expect("sprung up beside one's edge she comes over its corner tucked, then reaching",
            [turned(leapsOn, "leaps").map(([drawn]) => drawn), turned(leapsOn, "over")],
            [["leaping 0", "tucked 0"], [["tucked 0", true], ["falling 0", true]]]);
        const stopsOn = Paths.walk({ x: 100, y: 191 }, { x: 300, y: 91 },
            world({ cols: Paths.columns(under, 0), floats: [higher] }));
        expect("and stopped at its edge she lands facing along its top, not a quarter turn round",
            [names(stopsOn).slice(-2), turned(stopsOn, "lands")],
            [["over", "lands"], [["pouncing 0", true]]]);

        // In front of the gap between two windows, from the floor: up
        // some way round it and onto it, never up the gap behind it,
        // through its face (the GPU rig, 2026-11-14).
        const bridging = float(560, 420, 200, 100);
        const fromFloor = Paths.walk({ x: 100, y: 792 }, { x: 646, y: 411 },
            world({ floats: [bridging] }));
        // A beat's whole span, from end to end, since a climb can start
        // under its face and end over it. Bent over its corner her square is over the
        // window's by design: those frames are judged by her ink (never over its face).
        const through = beat => beat.name !== "over"
            && Math.max(beat.from.x, beat.to.x) + 8 > bridging.left
            && Math.min(beat.from.x, beat.to.x) < bridging.right
            && Math.max(beat.from.y, beat.to.y) + 8 > bridging.top + 1
            && Math.min(beat.from.y, beat.to.y) < bridging.bottom;
        expect("from the floor, it gets onto its top",
            [fromFloor.beats[fromFloor.beats.length - 1].to.x,
                fromFloor.beats[fromFloor.beats.length - 1].to.y], [646, 411]);
        expect("never passing through its face",
            fromFloor.beats.filter(through).map(beat => beat.name), []);

        // Never drawn over a floating window's own face, in any frame of
        // a way on or off it (VKCF3Z 4125043c), since it's drawn over the
        // tiled windows there: a leap on from beside its edge that moves
        // across as it rises cut its corner for 230 ms (2026-11-16). Each
        // way's frames every 4 ms, as where its box lies over the face; a
        // closed one has none. The cat is 8 cells square, at its way's
        // cell; set against its corner, bent over it, she's judged by her ink (Seated.faced).
        const overFace = (way, it) => {
            const hits = [];
            const wide = 8 * way.cell;
            const box = { left: it.left, top: it.top, width: it.right - it.left,
                height: it.bottom - it.top };
            for (let t = 0; t <= way.ends; t += 4) {
                const at = Paths.frame(way, t);
                if (Seated.faced(at, box, wide))
                    hits.push(`${Math.round(t)} ms at ${at.x.toFixed(1)},${at.y.toFixed(1)}`);
            }
            return hits.slice(0, 3);
        };
        expect("never over its face, on or off it",
            [[onto, low], [leapsOff, gapped], [dropsOff, deep], [along, low],
                [leapsOn, high], [climbsOn, higher], [fromFloor, bridging]]
                .map(([way, it]) => overFace(way, it)),
            [[], [], [], [], [], [], []]);

        // Over open floor, with no window over it nor under its sides:
        // up its own side from the floor and over.
        const narrow = [{ left: 16, top: 16, width: 384, height: 768, column: 0 }];
        const sideOn = Paths.walk({ x: 100, y: 792 }, { x: 646, y: 411 },
            world({ cols: Paths.columns(narrow, 0), floats: [bridging] }));
        expect("with no ledge over it, it climbs its own side from the floor",
            ends(named(sideOn, "climbs")), [552, 788, 552, 416.5]);
        expect("never through its face", sideOn.beats.filter(through).map(beat => beat.name),
            []);
        expect("nor is her ink, bent over the corner of one she climbs",
            [overFace(sideOn, bridging), named(sideOn, "over") !== null], [[], true]);

        // Its seat on a floating window on a new workspace: it holds
        // through the slide, then drops straight onto it as a walk does.
        const moved = Paths.moves({ x: 900, y: 7 }, { x: 346, y: 291 },
            world({ way: 1, now: tiles, floats: [low], spring: { damping: 1, stiffness: 1600,
                epsilon: 0.001 } }));
        expect("moved to a seat on one, it holds, then drops straight onto it",
            [names(moved)[0], ends(named(moved, "falls")), names(moved).slice(-2)],
            ["rides", [346, 7, 346, 291], ["falls", "lands"]]);

        // Drawn under the windows, but over them standing on a floating
        // one, which the tiled window behind would hide it on.
        const floating = { left: 300, top: 300, width: 400, floats: true };
        const tiled = { left: 16, top: 16, width: 600, floats: false };
        expect("on a floating window it's drawn over the tiled ones",
            MarginCat.above(floating, false), true);
        expect("leaving it, it goes under them on the first drawing",
            MarginCat.above(floating, true), false);
        expect("anywhere else it's drawn under the windows",
            [MarginCat.above(tiled, false), MarginCat.above(null, false)], [false, false]);

        // On its way onto or off one, over the tiled windows for each
        // leg that begins or ends on it or climbs its side, since it's in
        // front of the tiled window behind, which would hide it there and
        // have it pop onto the floating one (Joel, 2026-11-15 23:34: "the
        // whole kitty should not have to be rendered when you are seeing
        // it come on to your screen"); under them for every other leg.
        const drawn = (way, name) => way.beats.filter(beat => beat.name === name)
            .map(beat => Paths.frame(way, (beat.begins + beat.ends) / 2).aboard === true);
        const drawnOver = way => way.beats.map(beat =>
            Paths.frame(way, (beat.begins + beat.ends) / 2).aboard === true);
        expect("dropping onto a floating window, it's drawn over the tiled ones",
            [drawn(onto, "falls"), drawn(onto, "lands").pop()], [[true], true]);
        expect("but under them along the tops on its way there",
            drawn(onto, "goes").every(over => !over), true);
        expect("leaping off one, over them until it lands on the ledge",
            [drawnOver(leapsOff).slice(0, 2), drawnOver(leapsOff).slice(2)
                .every(over => !over)], [[true, true], true]);
        expect("hopping off its end, over them as it walks, hops and falls",
            [drawnOver(dropsOff).slice(0, 4), drawnOver(dropsOff).slice(4).every(over => !over)],
            [[true, true, true, true], true]);
        expect("closed, over them as it falls in front of what's behind",
            drawn(fallsOff, "falls"), [true]);
        expect("along one, over them the whole way", drawnOver(along).every(over => over), true);
        expect("climbing one's side and over onto it, over them",
            [drawn(climbsOn, "climbs"), drawn(climbsOn, "over")], [[true], [true]]);
        expect("moved to a seat on one, under them through the slide, over as it drops",
            [drawn(moved, "rides"), drawn(moved, "falls")], [[false], [true]]);
        const nowhereNear = Paths.walk({ x: 900, y: 7 }, { x: 100, y: 7 }, world());
        expect("with no floating window on its way, never over them",
            drawnOver(nowhereNear).some(over => over), false);
        expect("over them as it walks on a leg aboard, its seat anywhere",
            [MarginCat.above(tiled, true, true), MarginCat.above(null, true, true)], [true, true]);
        expect("and under them on any other leg, even leaving a floating one",
            [MarginCat.above(floating, true, false), MarginCat.above(tiled, false, false)],
            [false, false]);

        // A floating window on its way between tiled windows is a ledge
        // and sides as theirs are (WCJQSG ade5ce02: "it climbs onto, jumps
        // off and walks along floats as it does tiled ones"; VKCF3Z
        // 4125043c, slice 2). Across the tops it walks: up onto it from
        // beside its edge, along its top, and off its far end down onto
        // the tops again, never through its face nor hidden behind it.
        const straddles = float(500, 10, 250, 200);
        const overIt = Paths.walk({ x: 100, y: 7 }, { x: 900, y: 7 },
            world({ floats: [straddles] }));
        const endsAt = way => {
            const end = way.beats[way.beats.length - 1].to;
            return [end.x, end.y];
        };
        expect("one across the tops on its way, it walks over its top",
            [endsAt(overIt), overIt.beats.some(beat => beat.to.y === 1),
                overFace(overIt, straddles)], [[900, 7], true, []]);
        expect("up its edge from beside it, and off its far end down onto the tops",
            [ends(named(overIt, "over")), ends(named(overIt, "hops")),
                ends(named(overIt, "falls"))],
            [[492, 2, 500, 1], [742, 1, 750, 1], [750, 1, 750, 7]]);
        expect("over the tiled windows on it, and under them on the tops either side",
            [drawn(overIt, "over"), drawn(overIt, "falls"),
                drawnOver(overIt)[0], drawnOver(overIt)[drawnOver(overIt).length - 1]],
            [[true], [true], false, false]);

        // A step up: a column too high to leap onto from the one beside
        // it, with a floating window between that is a leap above the
        // lower and a leap below the higher. It leaps onto that and on up,
        // never climbing the higher's side.
        const steps = [
            { left: 16, top: 700, width: 400, height: 84, column: 0 },
            { left: 432, top: 640, width: 800, height: 144, column: 1 }
        ];
        const stone = float(300, 670, 120, 100);
        const upIt = Paths.walk({ x: 100, y: 691 }, { x: 900, y: 631 },
            world({ cols: Paths.columns(steps, 0), floats: [stone] }));
        expect("a floating window a leap up on its way is a step",
            [endsAt(upIt), upIt.beats.some(beat => beat.to.y === 661),
                names(upIt).includes("climbs"), overFace(upIt, stone)],
            [[900, 631], true, false, []]);
        const leapsUp = upIt.beats.find(beat => beat.from.y === 661 && beat.to.y === 631)
            ?? null;
        expect("from its end up onto the higher top across the gap",
            [ends(leapsUp), leapsUp
                && Paths.frame(upIt, (leapsUp.begins + leapsUp.ends) / 2).aboard === true],
            [[412, 661, 432, 631], true]);

        // The same way back, right to left: up its right edge, along,
        // and off its left end down onto the tops.
        const backOver = Paths.walk({ x: 900, y: 7 }, { x: 100, y: 7 },
            world({ floats: [straddles] }));
        expect("right to left, up its right edge and off its left end",
            [ends(named(backOver, "over")), ends(named(backOver, "hops")),
                ends(named(backOver, "falls")), endsAt(backOver), overFace(backOver, straddles)],
            [[750, 2, 742, 1], [500, 1, 492, 1], [492, 1, 492, 7], [100, 7], []]);

        // A step down: from its end across the gap onto a lower top, as
        // a leap onto a ledge, its own floating window behind it.
        const level = [
            { left: 16, top: 700, width: 400, height: 84, column: 0 },
            { left: 432, top: 700, width: 800, height: 84, column: 1 }
        ];
        const downIt = Routes.next({ kind: "float", c: 0, x: 412, y: 661, row: 0 },
            Paths.columns(level, 0), world({ floats: [stone] }));
        expect("from its end down across the gap onto the lower top",
            downIt.filter(one => one.stop.how === "leaps")
                .map(one => [one.stop.x, one.stop.y]), [[432, 691]]);

        // Off its end beside a column's edge, onto that column's top as a
        // fall does anywhere, not past its top to the floor.
        const nearEdge = float(500, 10, 128, 200);
        const offNear = Paths.walk({ x: 100, y: 7 }, { x: 900, y: 7 },
            world({ floats: [nearEdge] }));
        expect("off its end part over a column, onto that column's top",
            [offNear.beats.some(beat => beat.to.y > 7), endsAt(offNear)], [false, [900, 7]]);

        // Never a leap up onto one from a gap's ledge beside its edge,
        // which would rise into the window over the gap.
        const inGap = float(700, 380, 200, 200);
        const fromGap = Routes.next({ kind: "ledge", c: 1, x: 692, y: 399, row: 1 },
            Paths.columns(tiles, 0), world({ floats: [inGap] }));
        expect("from a gap's ledge, never a leap up into the window over it",
            fromGap.filter(one => one.stop.how === "leapsOn").length, 0);

        // Onto and off one whose top is 2 above the tiles', at the
        // screen's top: no arc to show, so it steps up and down within
        // its walk, paws moving, rather than glide at the edge in a
        // leap's pose (VKCF3Z 299fb911).
        const flush = float(700, 14, 200, 100);
        const stepsOn = Paths.walk({ x: 100, y: 7 }, { x: 800, y: 5 },
            world({ floats: [flush] }));
        const stepsOff = Paths.walk({ x: 800, y: 5 }, { x: 100, y: 7 },
            world({ floats: [flush] }));
        // Its beats from beside a floating window's edge to beside its far
        // one, not the gap's leap between columns. By it, it only walks:
        // never a crouch, a leap or a landing's crouch, and never up or
        // down more than `most` pixels in one leg, 2 unless it's said.
        const by = (way, it, wide) => way.beats.filter(beat =>
            Math.max(beat.from.x, beat.to.x) >= it.left - (wide ?? 8)
                && Math.min(beat.from.x, beat.to.x) <= it.right);
        const walks = (way, it, most, wide) => by(way, it, wide).length > 0
            && by(way, it, wide).every(beat =>
                ["goes", "turns", "settles"].includes(beat.name)
                    && Math.abs(beat.to.y - beat.from.y) <= (most ?? 2));
        expect("onto and off one 2 above the tops, it steps within its walk, never leaping",
            [walks(stepsOn, flush), walks(stepsOff, flush)], [true, true]);
        expect("and gets where it's going",
            [ends(stepsOn.beats[stepsOn.beats.length - 1]).slice(2),
                ends(stepsOff.beats[stepsOff.beats.length - 1]).slice(2)], [[800, 5], [100, 7]]);
        expect("stepping on and off one 2 above, never over its face",
            [overFace(stepsOn, flush), overFace(stepsOff, flush)], [[], []]);
        // Each stride steps one pair of feet on from the last, and so does
        // a walk's first from its stand and its last back onto it, the
        // stand drawn as stride B (WCJQSG b1034f36): every change between
        // two of the walk's drawings moves one pair, never both, or it skids.
        const strideOrder = ["walkingA", "walkingC", "walkingB", "walkingD"];
        // Each change is found to the millisecond by halving the 16 ms
        // between two frames drawn differently, so a sweep of some hundreds
        // of walks reads a fraction of the frames: a stride steps on, never
        // back, and shows for 25 ms at least, so none comes and goes unseen
        // between two alike, which the sweep holds it to too; all but one
        // drawn between two holds, both drawn as stride B, which only
        // timed()'s hold of a short stride keeps from showing.
        const drawings = (way, was) => {
            const drawnIn = was ? [{ pose: was, t: -1 }] : [];
            const drawnAt = t => Paths.frame(way, Math.min(t, way.ends));
            const seen = t => drawnAt(t).pose;
            const changes = (from, to, opens, closes) => {
                if (opens === closes)
                    return;
                if (to - from <= 1) {
                    drawnIn.push({ pose: closes, t: to, beat: drawnAt(to).beat });
                    return;
                }
                const half = Math.floor((from + to) / 2);
                const middle = seen(half);
                changes(from, half, opens, middle);
                changes(half, to, middle, closes);
            };
            let posed = seen(0);
            if (posed !== drawnIn[drawnIn.length - 1]?.pose)
                drawnIn.push({ pose: posed, t: 0, beat: drawnAt(0).beat });
            for (let t = 16; t < way.ends + 16; t += 16) {
                const drawnNext = seen(t);
                changes(t - 16, t, posed, drawnNext);
                posed = drawnNext;
            }
            return drawnIn;
        };
        // A change skids, or steps back but onto its stand as it holds
        // there, as a stop may: three strides on is one back. Its stand is
        // drawn as stride B, so only the beat tells a stop from a step back.
        const standsIn = ["turns", "thinks", "settles", "grabs"];
        const stridesOn = (before, pose) =>
            (strideOrder.indexOf(pose) - strideOrder.indexOf(before) + 4) % 4;
        const skidsIn = drawn => drawn.map((one, i, all) => [all[i - 1]?.pose, one])
            .filter(([before, one]) => strideOrder.includes(before)
                && strideOrder.includes(one.pose)
                && (stridesOn(before, one.pose) % 2 === 0
                    || (stridesOn(before, one.pose) === 3
                        && !(one.pose === "walkingB" && standsIn.includes(one.beat)))));
        const skids = (way, was) => skidsIn(drawings(way, was));
        expect("a step back reads as a skid, but onto its stand as it holds there",
            [["walkingA", "walkingD", "goes"], ["walkingC", "walkingA", "goes"],
                ["walkingD", "walkingB", "settles"], ["walkingD", "walkingB", "goes"]]
                .map(([before, pose, beat]) => skidsIn([{ pose: before }, { pose, beat }]).length),
            [1, 1, 0, 1]);
        // And each stride it steps into is drawn for 25 ms at least, all
        // but the one it was set off in, drawn before: 25 rather than SHOWN,
        // since strides at joins mid-walk are drawn 28 to 31 ms, as on main.
        const flashesIn = drawn => drawn.filter((one, i, all) => one.t >= 0
            && i < all.length - 1 && strideOrder.includes(one.pose) && all[i + 1].t - one.t < 25)
            .map(one => `${one.pose} at ${one.t}`);
        expect("a stride drawn under 25 ms flashes, set off in nothing too, but the one before",
            [[-1, 10], [0, 10], [0, 24], [0, 25]].map(([t, next]) => flashesIn([
                { pose: "walkingD", t }, { pose: "walkingA", t: next },
                { pose: "walkingC", t: next + 50 }])),
            [[], ["walkingD at 0"], ["walkingD at 0"], []]);
        // Hurried back the way it faced, it turns, standing, then walks.
        const turnsBack = Paths.walk({ x: 300, y: 7 }, { x: 100, y: 7 },
            world({ hurried: true }));
        expect("it walks out of its stand and back onto it a pair of feet at a time",
            [names(turnsBack)[0], names(stepsOn).pop(), skids(turnsBack), skids(stepsOn),
                skids(stepsOff)], ["turns", "settles", [], [], []]);
        // However far it goes, so whichever stride it would stop in: hurried
        // back, set off again mid-stride from each it could be drawn in, a
        // part through it, or held past it, at its pace or easing, along or
        // onto a float to settle there, and up a column's side.
        const skidding = [];
        const shares = [0.5, 0.99, 1.6, 0];
        // A way it won't plan fails, so the sweep can't pass judging none.
        const sets = (way, was) => way === null
            || (drawn => skidsIn(drawn).length + flashesIn(drawn).length > 0)(drawings(way, was));
        for (let x = 120; x < 1200; x += 37) {
            // Each share at its pace and easing, in turn.
            const [share, atPace] = [shares[((x - 120) / 37) % 4],
                Math.floor((x - 120) / 148) % 2 === 1];
            const ways = [[`back to ${x}`, Paths.walk({ x: 1100, y: 7 }, { x, y: 7 },
                world({ hurried: true }))], [`on to ${x}`, Paths.walk({ x: 100, y: 7 },
                { x, y: 7 }, world({ floats: [flush] }))]].concat(...strideOrder.map(drawn =>
                [[], [flush]].map(floats => [`on to ${x} from ${drawn} by ${floats.length}`,
                    Paths.walk({ x: 100, y: 7 }, { x, y: 7 }, world({ hurried: true, facing: 1,
                        drawnIn: drawn, drawnInto: share, drawnAtPace: atPace, floats })),
                    drawn])));
            for (const [name, way, was] of ways) {
                if (sets(way, was))
                    skidding.push(name);
            }
        }
        for (let y = 20; y < 790; y += 37) {
            const [share, atPace] = [shares[((y - 20) / 37) % 4],
                Math.floor((y - 20) / 148) % 2 === 1];
            const way = Paths.walk({ x: 620, y: 776 }, { x: 640, y }, world({}));
            if (sets(way))
                skidding.push(`up to ${y}`);
            // Set off again mid-stride down a side, its stand held back
            // past the beats before its climb.
            for (const drawn of strideOrder) {
                const down = Paths.walk({ x: 1200, y: 7 }, { x: 900, y }, world({ hurried: true,
                    facing: -1, drawnIn: drawn, drawnInto: share, drawnAtPace: atPace }));
                if (sets(down, drawn))
                    skidding.push(`down to ${y} from ${drawn}`);
            }
        }
        expect("nor fails to go, or skids or flashes a stride, any way, set off or climbing",
            skidding, []);
        // Walked to a place that moves on every frame, so set off again
        // from where it's drawn each 16 ms, it goes on at its pace, near a
        // walk left alone, rather than easing in again each time, and strides
        // by the ground it covers, neither once a frame nor held.
        const unchased = Paths.walk({ x: 100, y: 7 }, { x: 700, y: 7 }, world({}));
        let chased = unchased;
        const chasedStride = chased.stride;
        let chasedFrom = 0;
        let chasedDrawn = null;
        let chasedSteps = 0;
        let chasedAt = 0;
        // Each pose it's drawn in, and when, to read skids and flashes by.
        const chasedInto = [];
        for (let t = 0; t < 1600; t += 1) {
            // Its record starts from the stride drawn as it's first chased,
            // from when that was stepped into, so its showing is judged too.
            if (t === 600) {
                chasedAt = chasedDrawn.x;
                let began = 599;
                while (began > 0 && Paths.frame(unchased, began - 1).pose === chasedDrawn.pose)
                    began -= 1;
                chasedInto.push({ pose: chasedDrawn.pose, t: began, beat: chasedDrawn.beat });
            }
            if (t > 600 && t % 16 === 0) {
                chased = Paths.walk({ x: chasedDrawn.x, y: chasedDrawn.y }, { x: 700, y: 7 },
                    world(Object.assign({ hurried: true }, Paths.setOffFrom(chasedDrawn))));
                chasedFrom = t;
            }
            const now = Paths.frame(chased, t - chasedFrom);
            if (t >= 600 && now.pose !== chasedDrawn.pose) {
                chasedSteps += Number(strideOrder.includes(now.pose));
                chasedInto.push({ pose: now.pose, t, beat: now.beat });
            }
            chasedDrawn = now;
        }
        const chasedStrides = (chasedDrawn.x - chasedAt) / chasedStride;
        const alone = Paths.frame(unchased, 1600).x - Paths.frame(unchased, 600).x;
        const chasedSkids = skidsIn(chasedInto).length;
        const chasedFlashes = flashesIn(chasedInto).length;
        expect("set off again every frame, a stride steps once a stride's ground",
            [chasedStride > 0, chasedDrawn.x - chasedAt >= alone * 3 / 4,
                Math.abs(chasedSteps - chasedStrides) <= 1.5, chasedSkids, chasedFlashes],
            [true, true, true, 0, 0]);
        // Set off again as it eases in or out, it eases in on, rather than
        // lurch to its pace; at its pace, it keeps it.
        // Most of the way up its ramp in, by time, not by what it says of its
        // pace, so a pace judged by the ramp's ground, not its time, fails it.
        const eases = unchased.beats.find(beat => beat.kind === "goes");
        const rampEnds = 2 * eases.ramps[0] / (1 + eases.ramps[0] + eases.ramps[1]);
        const easingAt = Paths.frame(unchased,
            eases.begins + (eases.ends - eases.begins) * rampEnds * 0.9);
        const pacedAt = Paths.frame(unchased, 600);
        // Just into its ramp out, by time, as a seat moved as it settles,
        // so a pace judged by the ramp's ground fails it here too.
        const rampOut = 2 * eases.ramps[1] / (1 + eases.ramps[0] + eases.ramps[1]);
        const easingOut = Paths.frame(unchased,
            eases.ends - (eases.ends - eases.begins) * rampOut * 0.9);
        const easesFrom = one => Paths.walk({ x: one.x, y: one.y }, { x: 700, y: 7 },
            world(Object.assign({ hurried: true }, Paths.setOffFrom(one))))
            .beats.find(beat => beat.kind === "goes").ramps[0];
        expect("set off again easing in, it eases in; at its pace, it keeps it",
            [easingAt.atPace, easesFrom(easingAt) > 0, pacedAt.atPace, easesFrom(pacedAt),
                easingOut.atPace, easesFrom(easingOut) > 0], [false, true, true, 0, false, true]);
        // Set off with nothing drawn yet, as most of the screen's walks are,
        // it faces neither way, is turned to no side, round no corner, strides on from
        // no stride and falls on from no fall.
        expect("set off with nothing drawn, it carries nothing", Paths.setOffFrom(null),
            { facing: 0, drawnTurn: 0, rounding: null, drawnIn: null, drawnInto: null,
                drawnAtPace: false, drawnPast: 0, drawnAboard: false, drawnFell: 0 });
        // Stepped into a SHOWN early to stop, a stride counts from where it was
        // first drawn, a cell of its six by its last frame, not from the stop.
        const stopping = Paths.walk({ x: 100, y: 7 }, { x: 639, y: 7 }, world({ hurried: true }));
        const stopsAt = stopping.beats.filter(beat => beat.kind === "goes").pop().ends;
        const earlyDrawn = [66, 34].map(before => Paths.frame(stopping, stopsAt - before));
        expect("stepped into early to stop, a stride counts from where it was first drawn",
            earlyDrawn.map(one => [one.pose, one.into]), [["walkingA", 0], ["walkingA", 1 / 6]]);
        // Set off mid-stride into a turn, it turns in the stride drawn, then strides on.
        const turnsMid = Paths.walk({ x: 1200, y: 7 }, { x: 900, y: 398 },
            world({ hurried: true, facing: -1, drawnIn: "walkingA" }));
        const turnSteps = Array.from({ length: 600 }, (_, t) => Paths.frame(turnsMid, t).pose)
            .filter((pose, t, all) => t === 0 || pose !== all[t - 1]).slice(0, 4);
        expect("set off mid-stride into a turn, it turns in the stride drawn",
            turnSteps, ["walkingA", "walkingC", "walkingB", "walkingD"]);
        // Each pose it's drawn in over its first `length` ms, and for how many.
        const runsOf = (way, length) => Array.from({ length }, (_, t) => Paths.frame(way, t).pose)
            .reduce((runs, pose) => {
                const last = runs[runs.length - 1];
                if (runs.length > 0 && last.pose === pose)
                    last.ms += 1;
                else
                    runs.push({ pose, ms: 1 });
                return runs;
            }, []);
        // Into a turn and a think, it steps to its stand a pair of feet at a
        // time, the stride between shown 33 ms.
        const thinksMid = Paths.walk({ x: 1200, y: 7 }, { x: 900, y: 398 },
            world({ pause: 400, facing: -1, drawnIn: "walkingA" }));
        const thinkRuns = runsOf(thinksMid, 600).slice(0, 4);
        expect("set off mid-stride into a turn and a think, it steps to its stand a pair at a time",
            [thinkRuns.map(run => run.pose), thinkRuns[1].ms >= 33],
            [["walkingA", "walkingC", "walkingB", "pouncing"], true]);
        // Re-planned 32 ms into that turn, a ms short of SHOWN, it walks
        // on, holding the stride it turns in till it's seen, then a pair on:
        // held a stride, as long as the walk out of the turn takes over its
        // first, so neither flashed nor glided.
        const turning = Paths.frame(turnsMid, 32);
        const replanned = Paths.walk({ x: turning.x, y: turning.y }, { x: 700, y: 398 },
            world(Object.assign({ hurried: true }, Paths.setOffFrom(turning))));
        const replanRuns = runsOf(replanned, 600).slice(0, 2);
        expect("re-planned as it turns in a stride before it's seen, it holds it a stride more",
            [turning.beat, turning.pose, turning.into, names(replanned)[0],
                replanRuns.map(run => run.pose), replanRuns[0].ms - runsOf(turnsMid, 600)[1].ms],
            ["turns", "walkingA", 0, "goes", ["walkingA", "walkingC"], 0]);
        // Re-planned 33 ms in, once that stride is seen, it steps a pair on
        // from its first frame.
        const turnSeen = Paths.frame(turnsMid, 33);
        const replannedSeen = Paths.walk({ x: turnSeen.x, y: turnSeen.y }, { x: 700, y: 398 },
            world(Object.assign({ hurried: true }, Paths.setOffFrom(turnSeen))));
        const seenRuns = runsOf(replannedSeen, 300).slice(0, 2);
        expect("re-planned once the stride it turns in is seen, it steps a pair on at once",
            [turnSeen.beat, turnSeen.pose, turnSeen.into, seenRuns.map(run => run.pose)],
            ["turns", "walkingA", 1, ["walkingC", "walkingB"]]);
        // Set off a pixel under its row, its first stride too short to be
        // seen, it holds the stride it stood in, a stand's B or any other;
        // set off mid-stride, at none, half or all of it, it strides on from
        // that one instead; and from no stride, or a pose that isn't one,
        // grooming, it steps into D at once rather than slide in that pose.
        // Every pose it's drawn in is shown 33 ms but the one it set off in,
        // already seen.
        const offRow = ([drawnIn, drawnInto]) => Paths.walk({ x: 300, y: 8 }, { x: 500, y: 7 },
            world({ hurried: true, facing: 1, drawnIn, drawnInto }));
        const opensOn = set => {
            const way = offRow(set);
            const runs = runsOf(way, 200).slice(0, 3);
            return [way.beats[0].ends - way.beats[0].begins < 33, way.beats[0].held ?? null,
                runs.slice(0, 2).map(run => run.pose),
                runs.every((run, k) => run.ms >= 33 || (k === 0 && run.pose === set[0]))];
        };
        expect("set off into a stride too short to see, it holds only a stride it stood in",
            [["walkingB", null], ["walkingA", null], ["walkingB", 0.5], ["walkingA", 0],
                ["walkingA", 1], [null, null], ["grooming", null]].map(opensOn),
            [[true, "walkingB", ["walkingB", "walkingD"], true],
                [true, "walkingA", ["walkingA", "walkingC"], true],
                [true, null, ["walkingB", "walkingD"], true],
                [true, null, ["walkingA", "walkingC"], true],
                [true, null, ["walkingC", "walkingB"], true],
                [true, null, ["walkingD", "walkingA"], true],
                [true, null, ["walkingD", "walkingA"], true]]);
        // And over it on its way, as a route goes, to a seat clear of it.
        const stepsOver = Paths.walk({ x: 100, y: 7 }, { x: 1000, y: 7 },
            world({ floats: [flush] }));
        expect("over one 2 above the tops on its way, it steps on and off within its walk",
            [walks(stepsOver, flush), endsAt(stepsOver), overFace(stepsOver, flush)],
            [true, [1000, 7], []]);
        // One cell more, with room over it for an arc: a leap on, a hop
        // off.
        const three = float(700, 13, 200, 100);
        const leapsBy = (way, it, wide) => by(way, it, wide).map(beat => beat.name)
            .filter(name => ["crouches", "leaps", "over", "hops", "falls"].includes(name));
        expect("3 above, with room for its arc, it leaps on and hops off",
            [leapsBy(Paths.walk({ x: 100, y: 7 }, { x: 800, y: 4 }, world({ floats: [three] })),
                three),
                leapsBy(Paths.walk({ x: 800, y: 4 }, { x: 100, y: 7 }, world({ floats: [three] })),
                    three)],
            [["crouches", "leaps", "over"], ["hops", "falls"]]);

        // A cell of 2 and a cat 16 square: 2 cells up is a step, 3 a leap.
        const bigTiles = [
            { left: 16, top: 48, width: 600, height: 736, column: 0 },
            { left: 632, top: 48, width: 600, height: 736, column: 1 }
        ];
        const big = it => world({ cell: 2, wide: 16, tall: 16, air: 2,
            cols: Paths.columns(bigTiles, 0), floats: [it] });
        const twoUp = float(700, 44, 200, 100);
        const threeUp = float(700, 42, 200, 100);
        const bigOn = Paths.walk({ x: 100, y: 30 }, { x: 800, y: 26 }, big(twoUp));
        const bigOff = Paths.walk({ x: 800, y: 26 }, { x: 100, y: 30 }, big(twoUp));
        expect("at a cell of 2, 2 cells up it steps on and off, getting where it's going",
            [walks(bigOn, twoUp, 4, 16), walks(bigOff, twoUp, 4, 16), endsAt(bigOn),
                endsAt(bigOff),
                overFace(bigOn, twoUp), overFace(bigOff, twoUp)],
            [true, true, [800, 26], [100, 30], [], []]);
        expect("and 3 cells up it leaps on and hops off",
            [leapsBy(Paths.walk({ x: 100, y: 30 }, { x: 800, y: 24 }, big(threeUp)), threeUp,
                16),
                leapsBy(Paths.walk({ x: 800, y: 24 }, { x: 100, y: 30 }, big(threeUp)),
                    threeUp, 16)],
            [["crouches", "leaps", "over"], ["hops", "falls"]]);

        // At the screen's top, as on the GPU rig: the tops stand 3 down
        // and a floating window across the gap stands 3 above the screen,
        // where a leap's arc would be off it, drawn held at the edge. It
        // walks up beside its edge as far as the screen shows, along its
        // top, and steps down off its far end from its edge, crossing a
        // few pixels of its face's corner for a body-length (VKCF3Z 299fb911,
        // WCJQSG 1ee24751).
        const rigTiles = [
            { left: 16, top: 12, width: 600, height: 772, column: 0 },
            { left: 632, top: 12, width: 600, height: 772, column: 1 }
        ];
        const rig = it => world({ cols: Paths.columns(rigTiles, 0), floats: [it] });
        const atEdge = float(500, 6, 250, 200);
        const rigOver = Paths.walk({ x: 100, y: 3 }, { x: 900, y: 3 }, rig(atEdge));
        const rigBack = Paths.walk({ x: 900, y: 3 }, { x: 100, y: 3 }, rig(atEdge));
        // Where it walks or falls above the screen's top, drawn there
        // standing still with its paws going, or hanging in its falling
        // drawing (VKCF3Z 13d5bf97).
        const offTop = way => way.beats.filter(beat =>
            ["goes", "falls", "climbs"].includes(beat.kind)
                && Math.abs(Math.min(beat.from.y, 0) - Math.min(beat.to.y, 0)) > 1e-6).map(ends);
        // Where a beat begins elsewhere than the last ended, as the screen
        // draws them: legs may jump over the top, where both ends show at
        // its top, and nowhere else.
        const breaks = way => way.beats.slice(1).filter((beat, i) =>
            Math.abs(beat.from.x - way.beats[i].to.x) > 1e-6
                || Math.abs(Math.max(beat.from.y, 0) - Math.max(way.beats[i].to.y, 0)) > 1e-6)
            .map(ends);
        // How it crosses the corner of a float's face, over `frames`, a
        // way's frame each ms, in `at`'s world: how deep into the face
        // it's drawn at most, the smaller of how far across and how far
        // down; whether that's within half its height past where its feet
        // sit standing on it; and how long its longest crossing lasts,
        // about a body-length's walk. A step down off its end crosses the
        // corner (WCJQSG 1ee24751), as a step up beside its edge at the
        // screen's top does. Drawn as the screen draws it, in its own
        // pixels at its ratio and no higher than its top. Partly past the
        // float's end, that's the corner; wholly over it, its feet go no
        // deeper than they sit, in the face or over it, or it's "sinking"
        // into the face. A step from its edge, as wide as it's tall, is
        // within by its own shape for a drop a few pixels past its
        // height, so what holds stepsDown()'s bound is a pixel more
        // falling. Within holds how deep it goes and sinking that it's
        // partly off the face before it goes down; neither holds its
        // shape, so "steeper than its step" says where, anywhere over the
        // face, it's further down past its feet than it's gone past the
        // end, by more than a cell as the screen draws it.
        const cornerOf = (frames, at, it) => {
            const px = one => Math.round(one * at.ratio);
            const wide = px(at.wide);
            const box = { left: px(it.left), right: px(it.right), top: px(it.top),
                bottom: px(it.bottom) };
            const feet = px(Math.max(it.top - at.tall - at.air, 0) + at.tall) - box.top;
            let deepest = 0;
            let past = 0;
            let longest = 0;
            let crossing = 0;
            let sinks = false;
            let steep = false;
            for (const frame of frames) {
                const x = px(frame.x);
                const y = Math.max(px(frame.y), 0);
                const across = Math.min(x + wide, box.right) - Math.max(x, box.left);
                const down = Math.min(y + wide, box.bottom) - Math.max(y, box.top);
                sinks = sinks || (across >= wide && down > feet + 1e-6);
                steep = steep || (across > 0 && down - feet > wide - across + px(at.cell) + 1e-6);
                if (across > 0 && across < wide && down > 0) {
                    deepest = Math.max(deepest, Math.min(across, down));
                    past = Math.max(past, Math.min(across, down - feet));
                    crossing += 1;
                    longest = Math.max(longest, crossing);
                } else {
                    crossing = 0;
                }
            }
            const within = past <= wide / 2 + 1e-6 ? "within half its height of its feet"
                : `${past} past its feet`;
            const lasts = [300, 500, 800].find(ms => longest < ms);
            return `${deepest} deep, ${within}, ${lasts ? `under ${lasts} ms` : `${longest} ms`}`
                + (sinks ? ", sinking" : "") + (steep ? ", steeper than its step" : "");
        };
        // What corner() reports of a crossing `deep` pixels deep, within
        // half its height of its feet, its longest under `ms`.
        const crossed = (deep, ms) =>
            `${deep} deep, within half its height of its feet, under ${ms} ms`;
        // Over `way`'s frames in `at`, or at 1x at its cell.
        const corner = (way, it, at) => cornerOf(
            Array.from({ length: Math.floor(way.ends) + 1 }, (_, t) => Paths.frame(way, t)),
            at ?? world({ cell: way.cell, wide: 8 * way.cell, tall: 8 * way.cell,
                air: way.cell }), it);
        // "A cat walking a body-length on thin air reads as a bug, not
        // whimsy. Stepping down a small ledge with its paws moving is what
        // a cat does" (WCJQSG 1ee24751).
        expect("at the screen's top, a float with no room for an arc is walked on, stepped off",
            [leapsBy(rigOver, atEdge), leapsBy(rigBack, atEdge), endsAt(rigOver),
                endsAt(rigBack), walks(rigOver, atEdge, 8), walks(rigBack, atEdge, 8),
                breaks(rigOver), breaks(rigBack)],
            [[], [], [900, 3], [100, 3], true, true, [], []]);
        expect("up beside its edge to the screen's top, and down off its far end from its edge",
            by(rigOver, atEdge).map(ends).slice(1),
            [[492, 3, 492, 0], [492, -3, 500, -3], [500, -3, 742, -3], [742, 0, 750, 3],
                [750, 3, 900, 3]]);
        // A body-length's walk at its walk's pace: under a third of a
        // second on the rig's long way, and more on a short one, ambling
        // and easing to its stop, and longer the deeper it steps, its
        // walk timed by the ground it covers along and down.
        const shortOff = Paths.walk({ x: 700, y: -3 }, { x: 770, y: 3 }, rig(atEdge));
        expect("crossing the corner of its face 3 deep, for a body-length's walk",
            [rigOver, rigBack, shortOff].map(way => corner(way, atEdge)),
            [crossed(3, 300), crossed(3, 300), crossed(3, 500)]);
        // Its check of sinking fires: down while still wholly over it.
        expect("down into its face while wholly over it, it's seen sinking",
            cornerOf([-3, -2, -1, 0, 1, 2, 3].map(y => ({ x: 700, y })), world(), atEdge),
            `${crossed(0, 300)}, sinking, steeper than its step`);
        // And its check of the corner: down at its edge before going along.
        expect("down into its corner before it goes along, it's seen past its feet",
            cornerOf([0, 2, 4, 6, 8].map(y => ({ x: 744, y })), world(), atEdge),
            "6 deep, 6 past its feet, under 300 ms, steeper than its step");
        // And of its shape: a cell along, then straight down 4, within
        // half its height and never wholly over it, but down too soon.
        expect("a cell along and then straight down, it's seen steeper than its step",
            cornerOf([0, 1, 2, 3, 4].map(y => ({ x: 743, y })), world(), atEdge),
            `${crossed(6, 300)}, steeper than its step`);
        expect("never walking or falling above the screen's top, there or back",
            [offTop(rigOver), offTop(rigBack)], [[], []]);
        expect("over the tiled windows from its step up to its step down, under them either side",
            by(rigOver, atEdge).map(beat =>
                Paths.frame(rigOver, (beat.begins + beat.ends) / 2).aboard === true),
            [false, true, true, true, true, false]);
        // And onto a seat on it and off it again, as lands() and off() go.
        const seatOn = Paths.walk({ x: 100, y: 3 }, { x: 600, y: -3 }, rig(atEdge));
        const seatOff = Paths.walk({ x: 600, y: -3 }, { x: 100, y: 3 }, rig(atEdge));
        expect("at the screen's top, it walks onto a seat on it, and off it it steps down",
            [walks(seatOn, atEdge, 8), walks(seatOff, atEdge, 8), endsAt(seatOn),
                endsAt(seatOff), overFace(seatOn, atEdge), corner(seatOff, atEdge),
                offTop(seatOn), offTop(seatOff), breaks(seatOn), breaks(seatOff)],
            [true, true, [600, -3], [100, 3], [], crossed(3, 300), [], [], [], []]);
        // Cramped a step down, it steps from its edge, not on the air,
        // off a seat on it as off() goes and over it as a route goes.
        const nineDown = float(500, 9, 250, 200);
        const nineWorld = world({
            cols: Paths.columns([
                { left: 16, top: 11, width: 600, height: 773, column: 0 },
                { left: 632, top: 11, width: 600, height: 773, column: 1 }
            ], 0), floats: [nineDown]
        });
        const stepTwo = Paths.walk({ x: 600, y: 0 }, { x: 100, y: 2 }, nineWorld);
        expect("cramped a step down, it steps off from its edge rather than walk clear first",
            by(stepTwo, nineDown).map(ends),
            [[600, 0, 600, 0], [600, 0, 500, 0], [500, 0, 492, 2], [492, 2, 100, 2]]);
        const stepRoute = Paths.walk({ x: 100, y: 2 }, { x: 900, y: 2 }, nineWorld);
        expect("cramped a step down on its way over one, it steps off from its edge too",
            by(stepRoute, nineDown).map(ends),
            [[99, 2, 492, 2], [492, 2, 492, 0], [492, 0, 500, 0], [500, 0, 742, 0],
                [742, 0, 750, 2], [750, 2, 900, 2]]);
        // A step down with room for its hop steps from its edge too, off
        // a seat at a cell of 1 and of 2, and on its way over: walked
        // clear first, it walked a body-length on the air before it
        // stepped down (WCJQSG 3697e429).
        expect("a step down off one with room for its hop, it steps off from its edge",
            [by(stepsOff, flush).map(ends), by(stepsOver, flush).map(ends),
                by(bigOff, twoUp, 16).map(ends)],
            [[[800, 5, 800, 5], [800, 5, 700, 5], [700, 5, 692, 7], [692, 7, 632, 7]],
                [[632, 7, 692, 7], [692, 7, 692, 5], [692, 5, 700, 5], [700, 5, 892, 5],
                    [892, 5, 900, 7], [900, 7, 1000, 7]],
                [[800, 26, 800, 26], [800, 26, 700, 26], [700, 26, 684, 30],
                    [684, 30, 632, 30]]]);
        // Its feet a cell over the top, they're no lower than the top as
        // it goes past the end: drawn on whole pixels, never over its face.
        expect("stepping down a step from its edge, it's never drawn over its face",
            [corner(stepsOff, flush), corner(stepsOver, flush), corner(bigOff, twoUp)],
            [crossed(0, 300), crossed(0, 300), crossed(0, 300)]);
        // Closed from under it there, it drops from where it's drawn.
        const closedTop = Paths.walk({ x: 600, y: -3 }, { x: 100, y: 3 },
            world({ cols: Paths.columns(rigTiles, 0), floated: [atEdge], hurried: true }));
        expect("its float over the screen's top closed under it, it drops from the top",
            [names(closedTop).slice(0, 2), ends(closedTop.beats[0]), offTop(closedTop),
                breaks(closedTop)],
            [["falls", "lands"], [600, 0, 600, 3], [], []]);
        // Up to its own height down, it steps off its end from its edge,
        // as it steps up: off stepsTop 3 down onto the rig's tops, and off
        // dropsTop 8 down as drawn; a pixel more, it walks clear and
        // drops, its feet in the face only as deep as they stood on it, 2.
        const stepsTop = float(500, 8, 250, 200);
        const dropsTop = float(500, 6, 250, 200);
        const tilesAt = top => Paths.columns([
            { left: 16, top, width: 600, height: 784 - top, column: 0 },
            { left: 632, top, width: 600, height: 784 - top, column: 1 }
        ], 0);
        const stepsOverTop = Paths.walk({ x: 100, y: 3 }, { x: 900, y: 3 }, rig(stepsTop));
        // Up from the rig's tops, 3 drawn, and down onto tops 8 or 9
        // under the screen's top, as a route goes.
        const stairs = (from, to) => Paths.columns([
            { left: 16, top: from, width: 600, height: 784 - from, column: 0 },
            { left: 632, top: to, width: 600, height: 784 - to, column: 1 }
        ], 0);
        const overEight = Paths.walk({ x: 100, y: 3 }, { x: 900, y: 8 },
            world({ cols: stairs(12, 17), floats: [dropsTop] }));
        const overNine = Paths.walk({ x: 100, y: 3 }, { x: 900, y: 9 },
            world({ cols: stairs(12, 18), floats: [dropsTop] }));
        expect("up to its own height down off one at the top, it steps off; a pixel more, drops",
            [walks(stepsOverTop, stepsTop, 8), corner(stepsOverTop, stepsTop),
                leapsBy(overEight, dropsTop), corner(overEight, dropsTop), endsAt(overEight),
                leapsBy(overNine, dropsTop), ends(named(overNine, "falls")),
                corner(overNine, dropsTop), endsAt(overNine),
                breaks(stepsOverTop), breaks(overEight), breaks(overNine), offTop(overNine)],
            [true, crossed(2, 300), [], crossed(5, 300), [900, 8], ["falls"],
                [750, 0, 750, 9], crossed(2, 300), [900, 9], [], [], [], []]);
        // Off a seat on it, as off() goes: its own height down as drawn,
        // it steps; a pixel more, it walks clear and drops.
        const offEight = Paths.walk({ x: 600, y: -3 }, { x: 100, y: 8 },
            world({ cols: tilesAt(17), floats: [dropsTop] }));
        const offNine = Paths.walk({ x: 600, y: -3 }, { x: 100, y: 9 },
            world({ cols: tilesAt(18), floats: [dropsTop] }));
        expect("off a seat its own height down, it steps; a pixel more, it walks clear and drops",
            [leapsBy(offEight, dropsTop), corner(offEight, dropsTop), endsAt(offEight),
                leapsBy(offNine, dropsTop), ends(named(offNine, "falls")),
                corner(offNine, dropsTop), endsAt(offNine), breaks(offEight), breaks(offNine),
                offTop(offNine)],
            [[], crossed(5, 300), [100, 8], ["falls"], [492, 0, 492, 9],
                crossed(2, 300), [100, 9], [], [], []]);
        // On a short way, ambling, its own height down takes longest.
        const shortDeep = Paths.walk({ x: 520, y: -3 }, { x: 470, y: 8 },
            world({ cols: tilesAt(17), floats: [dropsTop] }));
        expect("its own height down off it on a short way, it steps off as slowly as it ambles",
            corner(shortDeep, dropsTop), crossed(5, 500));
        // Its walk replanned partway down its step, as a focus change can,
        // over the corner of the face: drawn under the tiled windows
        // there, the part of it over the corner went behind the floating
        // window for its fall, and stood there as it landed, shook it off
        // and turned, 740 ms. The ms of `way` it's drawn over `it`'s face,
        // as the screen draws it, while it's not aboard, till it turns to
        // set off: on its way on, under it on the tiled windows, it goes
        // behind it as it should.
        const behindIt = (way, it) => Array.from({
            length: Math.floor(way.beats.find(beat => beat.name === "turns")?.begins
                ?? way.ends) + 1
        }, (_, t) => Paths.frame(way, t)).filter(frame => frame.aboard !== true
                && Math.round(frame.x) + 8 > it.left && Math.round(frame.x) < it.right
                && Math.max(Math.round(frame.y), 0) + 8 > it.top
                && Math.round(frame.y) < it.bottom).length;
        const midStep = way => {
            const step = way.beats.find(beat => beat.name === "goes"
                && beat.to.y > beat.from.y && beat.to.x !== beat.from.x);
            const frame = Paths.frame(way, (step.begins + step.ends) / 2);
            return { x: frame.x, y: frame.y };
        };
        const eightWorld = world({ cols: tilesAt(17), floats: [dropsTop] });
        const fromOff = midStep(offEight);
        const fromOver = midStep(overEight);
        // Hurried, going on the way it was stepping, it doesn't turn.
        const replans = [Paths.walk(fromOff, { x: 100, y: 8 }, eightWorld),
            Paths.walk(fromOff, { x: 900, y: 8 }, eightWorld),
            Paths.walk(fromOver, { x: 1000, y: 8 },
                world({ cols: stairs(12, 17), floats: [dropsTop] })),
            Paths.walk(fromOver, { x: 100, y: 3 },
                world({ cols: stairs(12, 17), floats: [dropsTop] })),
            Paths.walk(fromOff, { x: 100, y: 8 }, world({ cols: tilesAt(17),
                floats: [dropsTop], hurried: true, facing: -1 }))];
        expect("replanned partway down its step, it's never behind the window it stepped off",
            replans.map(way => behindIt(way, dropsTop)), [0, 0, 0, 0, 0]);
        // Its first leg is the clear, the near way, short of a body-length:
        // back across the face, it's drawn over it, aboard, which
        // behindIt() doesn't count.
        const clearOf = (way, it) => {
            const leg = way.beats.find(beat => beat.name === "goes");
            return Math.abs(leg.to.x - leg.from.x) < 8
                && (leg.to.x + 8 <= it.left || leg.to.x >= it.right);
        };
        expect("and it goes on clear of the end it was stepping off, never back across",
            replans.map(way => clearOf(way, dropsTop)), [true, true, true, true, true]);
        // Sitting on the tiles with a floating window's corner over it, it's
        // under that window, as it should be, and walks off under it: drawn
        // over it as it set off, it came out in front of its face.
        const overSeat = float(504, 12, 200, 100);
        const fromUnder = Paths.walk({ x: 500, y: 8 }, { x: 100, y: 8 },
            world({ cols: tilesAt(17), floats: [overSeat] }));
        expect("sitting on the tiles under a floating window's corner, it walks off under it",
            Array.from({ length: Math.floor(fromUnder.ends) + 1 },
                (_, t) => Paths.frame(fromUnder, t)).filter(frame => frame.aboard).length,
            0);
        // At a laptop's ratio of 1.5, a cell of 4/3, as the shell draws it
        // (margin-cat-journeys.qml): its own height down, 15 of its 16
        // pixels, and all 16 of them, it steps; a pixel more, it drops. Its
        // drop, 7.5 cells, snaps to cells from its end, so it goes a cell
        // along first, or its part-cell down comes while it's wholly over
        // the face (stepOff()).
        const fracFloat = float(500, 8, 250, 200);
        const fracAt = top => world({ cell: 4 / 3, ratio: 1.5, wide: 32 / 3, tall: 32 / 3,
            air: 4 / 3, cols: tilesAt(top), floats: [fracFloat] });
        const fracStep = Paths.walk({ x: 600, y: -4 }, { x: 100, y: 10 }, fracAt(22));
        const fracDrop = Paths.walk({ x: 600, y: -4 }, { x: 100, y: 11 }, fracAt(23));
        const fracEdge = Paths.walk({ x: 600, y: -4 }, { x: 100, y: 32 / 3 },
            fracAt(22 + 2 / 3));
        expect("at 1.5x it steps its own height down, never sunk; a pixel more, it drops",
            [leapsBy(fracStep, fracFloat, 32 / 3), corner(fracStep, fracFloat, fracAt(22)),
                leapsBy(fracEdge, fracFloat, 32 / 3),
                corner(fracEdge, fracFloat, fracAt(22 + 2 / 3)),
                leapsBy(fracDrop, fracFloat, 32 / 3), corner(fracDrop, fracFloat, fracAt(23)),
                breaks(fracStep), breaks(fracDrop)],
            [[], crossed(9, 300), [], crossed(10, 300), ["falls"], crossed(4, 300), [], []]);
        // Over it as a route goes, and off one standing a part-cell over
        // the screen's top, 9 under it, whose drop, 6.75 cells, is whole
        // only from where it stands: from the top, as walks() starts it.
        const fracRoute = Paths.walk({ x: 100, y: 10 }, { x: 900, y: 10 }, fracAt(22));
        const fracNine = float(500, 9, 250, 200);
        const fracOffNine = Paths.walk({ x: 600, y: -3 }, { x: 100, y: 9 },
            world({ cell: 4 / 3, ratio: 1.5, wide: 32 / 3, tall: 32 / 3, air: 4 / 3,
                cols: tilesAt(21), floats: [fracNine] }));
        expect("at 1.5x over it on its way, and off one a part-cell over the top, never sunk",
            [leapsBy(fracRoute, fracFloat, 32 / 3), corner(fracRoute, fracFloat, fracAt(22)),
                breaks(fracRoute), leapsBy(fracOffNine, fracNine, 32 / 3),
                corner(fracOffNine, fracNine, fracAt(21)), breaks(fracOffNine)],
            [["crouches", "leaps", "over"], crossed(9, 300), [], [], crossed(8, 300), []]);
        // Up to its own height it walks; a cell taller and it keeps its
        // leap, held at the edge, rather than walk up a wall.
        const capped = float(500, 4, 250, 200);
        const pastCap = float(500, 3, 250, 200);
        // And down off its far end it steps, 3 down as drawn, however far
        // over the top it stands, crossing the corner no deeper than half
        // its height past its feet.
        const cappedWay = Paths.walk({ x: 100, y: 3 }, { x: 900, y: 3 }, rig(capped));
        const pastCapWay = Paths.walk({ x: 100, y: 3 }, { x: 900, y: 3 }, rig(pastCap));
        const nearlyOver = float(500, 2, 250, 200);
        const nearlyOverWay = Paths.walk({ x: 100, y: 3 }, { x: 900, y: 3 }, rig(nearlyOver));
        expect("its own height up at the top, it walks, a cell more it leaps; it steps off",
            [leapsBy(cappedWay, capped), walks(cappedWay, capped, 8), corner(cappedWay, capped),
                leapsBy(pastCapWay, pastCap), corner(pastCapWay, pastCap),
                leapsBy(nearlyOverWay, nearlyOver), corner(nearlyOverWay, nearlyOver),
                breaks(cappedWay), breaks(pastCapWay), breaks(nearlyOverWay)],
            [[], true, crossed(5, 300), ["crouches", "leaps", "over"], crossed(6, 300),
                ["crouches", "leaps", "over"], crossed(6, 300), [], [], []]);
        // Its apex is its first leap's, to a cell under its landing: on
        // the screen there, it leaps, though its landing stands at its top.
        const toTheTop = float(500, 9, 250, 200);
        // Off it she hops clear of its end and falls, never over its face: her hop rises
        // over the screen's top, where her leap's drawings are whole (Ways.ROOM_OVER). Till
        // 2026-12-15 it was walked down off the end, crossing the corner of its face.
        const overTheTop = Paths.walk({ x: 100, y: 7 }, { x: 900, y: 7 },
            world({ floats: [toTheTop] }));
        expect("onto one standing at the screen's top she leaps, and off it she hops clear",
            [leapsBy(overTheTop, toTheTop), corner(overTheTop, toTheTop), breaks(overTheTop)],
            [["crouches", "leaps", "over", "crouches", "hops", "falls"], crossed(0, 300), []]);
        // Up off one within her height of a top at the screen's very top, every end of her
        // leap on the screen: she leaps, a cell over the top, where she walked straight up.
        const sixUnder = float(500, 15, 250, 200);
        const upSix = Paths.walk({ x: 600, y: 6 }, { x: 100, y: 0 },
            world({ cols: tilesAt(9), floats: [sixUnder] }));
        expect("up off one within her height of the screen's top she leaps, never walking the air",
            [names(upSix).slice(0, 3), ends(named(upSix, "leaps")), named(upSix, "leaps").apex,
                named(upSix, "leaps").clears, breaks(upSix), offTop(upSix)],
            [["crouches", "leaps", "lands"], [600, 6, 600, 0], -1, true, [], []]);
        // Landed facing one way and walking back the other, she turns about through her
        // front, where she was mirrored in the one frame.
        const about = named(upSix, "turns");
        expect("landed and turning back she faces him, then half round, then stands",
            [named(upSix, "lands").facing, about.facing,
                [0, 33, 99].map(ms => Paths.frame(upSix, about.begins + ms).drawing)],
            [1, -1, ["turnedAbout", "halfTurned", "standing"]]);
        expect("onto a seat on one at the screen's top, its arc still on it, it leaps",
            leapsBy(Paths.walk({ x: 100, y: 7 }, { x: 600, y: 0 }, world({ floats: [toTheTop] })),
                toTheTop).slice(0, 3),
            ["crouches", "leaps", "over"]);
        // Straight up off one onto a ledge standing above the screen.
        const highTiles = [
            { left: 16, top: 6, width: 600, height: 778, column: 0 },
            { left: 632, top: 6, width: 600, height: 778, column: 1 }
        ];
        const underHigh = float(700, 12, 200, 100);
        const upHigh = Paths.walk({ x: 800, y: 3 }, { x: 1000, y: -3 },
            world({ cols: Paths.columns(highTiles, 0), floats: [underHigh] }));
        expect("up off one onto a ledge above the screen's top, it walks as far as it shows",
            [walks(upHigh, underHigh, 8), ends(upHigh.beats[0]), offTop(upHigh)],
            [true, [800, 3, 800, 0], []]);
        // And down from such a ledge onto one well below: its fall begins
        // where it's drawn, at the screen's top.
        const dropsHigh = Paths.walk({ x: 1000, y: -3 }, { x: 800, y: 91 },
            world({ cols: Paths.columns(highTiles, 0), floats: [float(700, 100, 200, 100)] }));
        expect("down from a ledge above the screen's top, it falls from the top, never hanging",
            [ends(named(dropsHigh, "falls")), offTop(dropsHigh), endsAt(dropsHigh),
                breaks(dropsHigh), breaks(upHigh)],
            [[800, 0, 800, 91], [], [800, 91], [], []]);
        expect("and gathers there first as she does on the screen",
            gathers(dropsHigh), ["crouches", "pouncing", MarginCat.CROUCHES]);
        const wholly = float(500, 2, 250, 200);
        const whollyOver = Paths.walk({ x: 100, y: -3 }, { x: 1000, y: -3 },
            world({ cols: Paths.columns(highTiles, 0), floats: [wholly] }));
        expect("over one wholly over the screen's top, it walks along the top, never dropping",
            [walks(whollyOver, wholly, 8), offTop(whollyOver), breaks(whollyOver),
                endsAt(whollyOver)],
            [true, [], [], [1000, -3]]);
        // Up the side of one over the top, from a floor with no ledge in a
        // leap: it climbs as far as the screen shows, and over its edge
        // within its walk, never climbing on the spot or gliding over.
        const tallFloat = float(500, 4, 250, 700);
        const climbsTop = Paths.walk({ x: 100, y: 792 }, { x: 600, y: -5 },
            world({ cols: Paths.columns([], 0), floats: [tallFloat] }));
        expect("up the side of one over the screen's top, it climbs to the top and walks on",
            [names(climbsTop).includes("climbs"), leapsBy(climbsTop, tallFloat),
                offTop(climbsTop), breaks(climbsTop), endsAt(climbsTop)],
            [true, [], [], [], [600, -5]]);
        // At a cell of 2 its apex is 2 pixels over its first leap's end,
        // so 1 over the screen's top it walks, and 1 under it, it leaps.
        const highBig = [
            { left: 16, top: 24, width: 600, height: 760, column: 0 },
            { left: 632, top: 24, width: 600, height: 760, column: 1 }
        ];
        const bigHigh = it => world({ cell: 2, wide: 16, tall: 16, air: 2,
            cols: Paths.columns(highBig, 0), floats: [it] });
        const nearTop = float(500, 17, 250, 200);
        const roomTop = float(500, 19, 250, 200);
        // Its hop off rises half a cell, so its apex there is 1 pixel
        // over where it stands, at the screen's top: on it, so it hops.
        const walksNear = Paths.walk({ x: 100, y: 6 }, { x: 1000, y: 6 }, bigHigh(nearTop));
        expect("at a cell of 2, apex over the screen's top it walks on and off, under it, it leaps",
            [leapsBy(walksNear, nearTop, 16), walks(walksNear, nearTop, 16, 16),
                corner(walksNear, nearTop),
                leapsBy(Paths.walk({ x: 100, y: 6 }, { x: 1000, y: 6 }, bigHigh(roomTop)),
                    roomTop, 16)],
            [[], true, crossed(3, 300),
                ["crouches", "leaps", "over", "crouches", "hops", "falls"]]);
        // Off a seat on it there, its own height down as drawn, 16, it
        // steps; a pixel more, it walks clear and drops.
        const bigAt = top => world({ cell: 2, wide: 16, tall: 16, air: 2,
            cols: Paths.columns([
                { left: 16, top, width: 600, height: 784 - top, column: 0 },
                { left: 632, top, width: 600, height: 784 - top, column: 1 }
            ], 0), floats: [nearTop] });
        const bigOffSixteen = Paths.walk({ x: 600, y: -1 }, { x: 100, y: 16 }, bigAt(34));
        const bigOffSeventeen = Paths.walk({ x: 600, y: -1 }, { x: 100, y: 17 }, bigAt(35));
        expect("at a cell of 2, its own height down off a seat it steps; a pixel more, it drops",
            [leapsBy(bigOffSixteen, nearTop, 16), corner(bigOffSixteen, nearTop),
                endsAt(bigOffSixteen), leapsBy(bigOffSeventeen, nearTop, 16),
                endsAt(bigOffSeventeen), breaks(bigOffSixteen), breaks(bigOffSeventeen)],
            [[], crossed(7, 300), [100, 16], ["falls"], [100, 17], [], []]);
        // An odd drop there, 15, 7.5 cells: a cell along before it goes
        // down, as at 1.5x (stepOff()).
        const bigOffFifteen = Paths.walk({ x: 600, y: -1 }, { x: 100, y: 15 }, bigAt(33));
        expect("at a cell of 2, an odd drop off a seat, it goes a cell along first, never sunk",
            [by(bigOffFifteen, nearTop, 16).map(ends).slice(1, 4),
                corner(bigOffFifteen, nearTop), breaks(bigOffFifteen)],
            [[[600, -1, 500, -1], [500, -1, 498, -1], [498, 0, 484, 15]], crossed(6, 300), []]);

        // Straight up off one 2 under the tops onto them, and straight
        // down onto it from them: steps, never a leap or a fall.
        const sunk = float(700, 18, 200, 100);
        const upOff = Paths.walk({ x: 800, y: 9 }, { x: 1000, y: 7 }, world({ floats: [sunk] }));
        const downOn = Paths.walk({ x: 1000, y: 7 }, { x: 800, y: 9 }, world({ floats: [sunk] }));
        expect("2 under the tops, it steps straight up off it and down onto it",
            [walks(upOff, sunk), walks(downOn, sunk), ends(upOff.beats[0]),
                ends(downOn.beats[downOn.beats.length - 1])],
            [true, true, [800, 9, 800, 7], [800, 7, 800, 9]]);
        // Closed from under it there, nothing holds it to walk up: it
        // pushes off at once.
        const sunkClosed = Paths.walk({ x: 800, y: 9 }, { x: 1000, y: 7 },
            world({ floated: [sunk], hurried: true }));
        expect("2 under the tops and closed from under it, it leaps up at once",
            names(sunkClosed).slice(0, 3), ["crouches", "leaps", "lands"]);

        // One off its way changes nothing, along the tops nor by a route.
        const aside = float(300, 600, 100, 100);
        expect("a floating window off its way changes nothing",
            names(Paths.walk({ x: 100, y: 7 }, { x: 900, y: 7 }, world({ floats: [aside] }))),
            names(Paths.walk({ x: 100, y: 7 }, { x: 900, y: 7 }, world())));
        expect("nor on a way that takes a route",
            names(Paths.walk({ x: 100, y: 7 }, { x: 900, y: 399 }, world({ floats: [aside] }))),
            names(Paths.walk({ x: 100, y: 7 }, { x: 900, y: 399 }, world())));

        for (const failure of failures)
            console.warn(failure);
        Qt.exit(failures.length > 0 ? 1 : 0);
    }
}

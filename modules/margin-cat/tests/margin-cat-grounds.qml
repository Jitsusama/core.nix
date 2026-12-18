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
import "MarginCatMail.js" as Mail
import "MarginCatTrots.js" as Trots

QtObject {
    Component.onCompleted: {
        const failures = Cases.failed(expect => {
            stands(expect);
            lands(expect);
            reads(expect);
            leaves(expect);
            falls(expect);
            draws(expect);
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
            Grounds.under([west, half], half, spans, 1438), half);
        expect("her window taken into a column: the column's upper row lies under the row "
            + "at its level, and is its ground",
            Grounds.under([west, upper, lower], half, spans, 1438), upper);
        expect("a top half the puppy's square short of the row's end holds it yet, one "
            + "further doesn't; nine short, it fell alone from beside her on a real niri",
            [Grounds.under([{ left: 968, top: 32, width: 102 }], half, spans, 1438) !== null,
                Grounds.under([{ left: 968, top: 32, width: 101 }], half, spans, 1438),
                Grounds.under([{ left: 968, top: 32, width: 109 }], half, spans, 1438) !== null],
            [true, null, true]);
        expect("a top at another level, or under a part of the row only, is no ground",
            [Grounds.under([lower], half, spans, 1438), Grounds.under([west], half, spans, 1438)],
            [null, null]);
        expect("only the part of the row on the glass is asked a top: cut by the glass's "
            + "edge the seen part of its tile holds it, and scrolled off it stands on its own",
            [Grounds.under([{ left: 735, top: 32, width: 265 }], half, spans, 1000),
                Grounds.under([west], half, spans, 900)],
            [{ left: 735, top: 32, width: 265 }, half]);
        expect("no tiles said, nothing is known gone: it stands on its own",
            [Grounds.under(undefined, half, spans, 1438),
                Grounds.gone(undefined, half, spans, 1438)],
            [half, false]);
        expect("the floor stands whatever is on the glass",
            Grounds.under([west], ground, spans, 1438), ground);
        expect("its ground is gone only where tiles are said and none holds it",
            [Grounds.gone([west, half], half, spans, 1438),
                Grounds.gone([west], half, spans, 1438),
                Grounds.gone([west, upper, lower], half, spans, 1438)],
            [false, true, false]);
    }

    // Her seat's own stretch at 1,054, she 32 wide.
    readonly property var seat: ({ from: 1054, to: 1086 })

    function lands(expect: var): void {
        expect("her lone window closed: nothing under her seat but the floor",
            Grounds.lands([], seat, 32, ground), ground);
        expect("the highest top lower than its own under her seat is where it lands",
            Grounds.lands([west, { left: 900, top: 700, width: 400 }, lower], seat, 32, ground),
            lower);
        expect("a top beside her seat, at its own level, or a floating window's, is none",
            [Grounds.lands([west, upper], seat, 32, ground), Grounds.lands([Object.assign(
                { floats: true }, lower)], seat, 32, ground)], [ground, ground]);
    }

    // What's kept of a row drawn on her half-width window, and her as
    // she sits, the tiles heard.
    readonly property var kept: ({ on: half, spans, seated: true, level: false, across: 1438 })
    readonly property var sat: ({ sitting: true, heard: true, tiles: [west, half],
        place: { x: 1054, y: 0 } })

    function reads(expect: var): void {
        const read = (more, column) => Grounds.reads(kept, Object.assign({}, sat, more), column);
        expect("drawn on her own tile it asks for nothing, whatever is heard",
            [read({}, half).asks, read({ tiles: [] }, half).falls], [false, false]);
        expect("its tile hers no longer, it asks for every tile and waits to hear them, "
            + "judging nothing by the few it has",
            read({ heard: false, tiles: [lower] }, lower),
            { asks: true, on: half, holds: false, falls: false, waits: true });
        expect("heard, the column's upper row under it is its ground, and it goes on",
            read({ sitting: false, tiles: [west, upper, lower] }, lower),
            { asks: true, on: upper, holds: false, falls: false, waits: false });
        const unsat = Object.assign({}, kept, { seated: false });
        expect("she sits with no seat said and its ground stands: it holds as it is",
            Grounds.reads(unsat, Object.assign({}, sat, { tiles: [west, half, lower] }), lower),
            { asks: true, on: half, holds: true, falls: false, waits: false });
        // A real niri, 2026-12-18: she wandered along her top as her window was
        // taken into a column, and pile and puppy were gone in that frame.
        const wanders = Object.assign({}, sat, { sitting: false, place: { x: 1006, y: 0 } });
        expect("on a wander along her top with no seat said it holds too, its ground there "
            + "or not heard yet, and no longer once she's off for another window",
            [Grounds.reads(unsat, Object.assign({}, wanders, { tiles: [west, half, lower] }),
                lower).holds,
                Grounds.reads(unsat, Object.assign({}, wanders, { heard: false,
                    tiles: [lower] }), lower).waits,
                Grounds.reads(unsat, Object.assign({}, wanders, { departing: true,
                    tiles: [west, half, lower] }), lower).holds,
                Grounds.reads(unsat, Object.assign({}, wanders, { departing: true,
                    tiles: [west] }), null).falls],
            [true, true, false, true]);
        // A real niri, 2026-12-18: her window put out of its stack, she rode it
        // and pile, bag and puppy fell to the floor.
        const rides = Object.assign({}, wanders, { borne: true, place: { x: 438, y: 236 } });
        // The row drawn at her seat where her ride begins, and a ride begun there.
        const seated = { x: 438, y: 236 };
        const still = { lead: 0 };
        expect("her own window moved with her on it, she borne by it: a row that's hers is "
            + "at her place, and one that isn't, or she not borne or nowhere, is left be",
            [Grounds.borne(rides, true, null, seated), Grounds.borne(rides, false, still, seated),
                Grounds.borne(wanders, true, null, seated),
                Grounds.borne(Object.assign({}, rides, { place: null }), true, still, seated)],
            [{ x: 438, y: 236, lead: 0 }, null, null, null]);
        // A real niri, 2026-12-18: the slide ended between two frames, 148 px on.
        expect("and the turn after she was last borne, set down where her window rests: "
            + "the row is set down there with her, and a row not hers is left be",
            [Grounds.borne(wanders, true, still, seated),
                Grounds.borne(wanders, false, still, seated)],
            [{ x: 1006, y: 0, lead: 0 }, null]);
        // A real niri, 2026-12-18: she had strolled 120 px off her seat as his width
        // key was pressed, and the row leapt that far in the ride's first turn.
        const strolled = { x: 937.5, y: 428 };
        const ridden = x => Object.assign({}, rides, { place: { x, y: 428 } });
        const first = Grounds.borne(ridden(1057.5), true, null, strolled);
        expect("her ride begun strolled off her seat: in its first turn the row is drawn "
            + "where it lay, to the pixel, and from there it goes as far as she goes, "
            + "set down with her as far from her as it lay",
            [first, Grounds.borne(ridden(957.5), true, first, strolled).x,
                Grounds.borne(Object.assign({}, wanders, { place: { x: 761, y: 428 } }), true,
                    first, { x: 641, y: 428 })],
            [{ x: 937.5, y: 428, lead: -120 }, 837.5, { x: 641, y: 428, lead: -120 }]);
        expect("she's away, as in the overview, with no place: it holds to nothing",
            Grounds.reads(unsat, Object.assign({}, sat, { place: null, tiles: [west, half, lower] }),
                lower).holds, false);
        expect("no top under it and she has left: it falls",
            [read({ sitting: false, tiles: [west] }, null).falls,
                read({ sitting: false, tiles: [] }, null).falls], [true, true]);
        expect("her window made narrower than the row, her seat said level with it yet: no "
            + "ground gone, it stands as it is",
            Grounds.reads(Object.assign({}, kept, { level: true }),
                Object.assign({}, sat, { sitting: false, tiles: [west] }), null),
            { asks: true, on: half, holds: false, falls: false, waits: false });
        expect("no top under it and she sits there yet with no seat said: its ground gone "
            + "beats the hold, and it falls",
            Grounds.reads(unsat, Object.assign({}, sat, { tiles: [west] }), null),
            { asks: true, on: half, holds: false, falls: true, waits: false });
        // A real niri at a sixteenth of its pace, 2026-12-18: her window taken back
        // into its stack, the tiles were heard before she rode, and the row fell.
        const moved = { home: { x: 703, y: 428 }, tiles: [west, lower] };
        expect("her seat said on her own window, moved from under them, and she yet to go "
            + "with it: the row holds as she does, a puppy afoot too, and falls only if "
            + "she walks off instead",
            [read(moved, lower), Grounds.reads(Object.assign({}, kept, { afoot: true }),
                Object.assign({}, sat, moved), lower).holds,
                read(Object.assign({ sitting: false }, moved), lower).falls,
                read(Object.assign({ departing: true }, moved), lower).falls],
            [{ asks: true, on: half, holds: true, falls: false, waits: false }, true, true, true]);
        // The puppy packs as she sets off for a seat, not as one is said.
        const [laid, there] = [{ x: 1054, y: 0 }, { x: 300, y: 428 }];
        const play = { sitting: false, walking: false, place: { x: 900, y: 0 } };
        expect("her seat said elsewhere and she sat by the row yet, or at play: it lingers "
            + "as it lay; not once she's on her walk, off, sat there, or her seat is the row's",
            [Grounds.lingers(there, laid, sat),
                Grounds.lingers(there, laid, Object.assign({}, sat, play)),
                Grounds.lingers(there, laid, Object.assign({}, sat, play, { walking: true })),
                Grounds.lingers(there, laid, Object.assign({}, sat, { departing: true })),
                Grounds.lingers(there, laid, Object.assign({}, sat, { place: there })),
                Grounds.lingers(laid, laid, sat), Grounds.lingers(null, laid, sat),
                Grounds.lingers(there, null, sat)],
            [true, true, false, false, false, false, false, false]);
        // A real niri under load, 2026-12-17: her window was taken into a column as
        // the puppy ran the last of its way to her, and it ran on, hailed and stood
        // where no window was until she moved.
        const runs = Object.assign({}, unsat, { afoot: true });
        expect("a puppy afoot with no top under it falls at once, she sat there unsaid or "
            + "gone, and with one under it plays on as she sits unsaid",
            [Grounds.reads(runs, Object.assign({}, sat, { tiles: [west] }), null),
                Grounds.reads(Object.assign({}, runs, { seated: true, level: true }),
                    Object.assign({}, sat, { sitting: false, tiles: [west] }), null).falls,
                Grounds.reads(runs, Object.assign({}, sat, { tiles: [west, half, lower] }), lower)],
            [{ asks: true, on: half, holds: false, falls: true, waits: false }, true,
                { asks: true, on: half, holds: true, falls: false, waits: false }]);
        expect("landed on the floor it's held to there for as long as she sits unsaid, and "
            + "no longer",
            [Grounds.reads(Object.assign({}, unsat, { on: ground }), sat, null).holds,
                Grounds.reads(Object.assign({}, kept, { on: ground }), sat, null).holds,
                Grounds.reads(Object.assign({}, unsat, { on: ground }),
                    Object.assign({}, sat, { sitting: false, departing: true }), null).holds],
            [true, false, false]);
        expect("laid on the floor it asks nothing: the floor is under every window",
            Grounds.reads(Object.assign({}, kept, { on: ground }), sat, half).asks, false);
        expect("with nothing kept, nothing is asked",
            Grounds.reads({ on: null, spans: null, seated: true }, sat, half).asks, false);
    }

    function leaves(expect: var): void {
        const drawn = { x: 1054, y: 0 };
        const fell = { home: { x: 937, y: 428 }, place: { x: 1054, y: 120 }, sitting: false,
            departing: false, heard: true, tiles: [west, upper, lower] };
        const left = Grounds.leaves(fell, drawn, lower, null);
        expect("fallen for a seat on another level with no seat to be said: to the puppy "
            + "she leaves for it, over the tiles as heard",
            [left.departing, left.bound], [true, { x: 937, y: 428, left: 0, column: lower,
                tops: null, tiles: [west, upper, lower], fell: true }]);
        expect("and so it stays once the ledge is drawn at that seat, until she sits",
            [Grounds.leaves(fell, fell.home, lower, left.bound).departing,
                Grounds.leaves(fell, fell.home, lower, { x: 937, y: 428 }).departing,
                Grounds.leaves(Object.assign({}, fell, { sitting: true }), fell.home, lower,
                    left.bound).departing], [true, false, false]);
        const same = more => Grounds.leaves(Object.assign({}, fell, more), drawn, lower, null);
        expect("never where her screen says her way, she sits, her seat is level with the "
            + "row, the tiles aren't heard, or nothing is up",
            [same({ bound: { x: 1 } }).bound, same({ sitting: true }).bound,
                same({ home: { x: 937, y: 0 } }).bound, same({ heard: false }).bound,
                Grounds.leaves(fell, null, lower, null).bound],
            [{ x: 1 }, undefined, undefined, undefined, undefined]);
        const floor = { x: 703, y: 856 };
        const lands = { home: null, place: floor, sitting: false, departing: true,
            bound: { x: 703, y: 856, column: null } };
        const sat = Grounds.arrives(lands, floor);
        expect("the row come down where she's bound and she there in her landing yet: to the "
            + "ledge she sits there already, bound nowhere",
            [sat.home, sat.sitting, sat.departing, sat.bound], [floor, true, false, null]);
        const down = Object.assign({}, lands, { place: { x: 703, y: 400 } });
        const onward = Object.assign({}, lands, { bound: { x: 937, y: 0 } });
        expect("never while she's on her way down yet, landed there bound on elsewhere, or "
            + "with no row there",
            [Grounds.arrives(down, floor), Grounds.arrives(onward, floor),
                Grounds.arrives(lands, null)], [down, onward, lands]);
    }

    function falls(expect: var): void {
        // Her cell two pixels and she 64 tall, as on his laptop: 800 px a
        // second each second, and never over 3,456 px a second.
        const at = { y: 0, to: 824, her: null, cell: 2, tall: 64, clock: 1000 };
        const first = Grounds.falls(null, at);
        expect("as it begins it's where it was", [first.y, first.landed], [0, false]);
        const half = Grounds.falls(first.fall, Object.assign({}, at, { clock: 1500 }));
        expect("left to itself it falls at her weight: 100 px in half a second",
            [Math.round(half.y), half.landed], [100, false]);
        const beside = Grounds.falls(half.fall,
            Object.assign({}, at, { y: half.y, her: 300, clock: 1516 }));
        expect("she straight under it and further on, it's beside her", beside.y, 300);
        expect("she held there a tenth of a second, it's at her height yet and never past her",
            Grounds.falls(beside.fall, Object.assign({}, at, { y: 300, her: 300, clock: 1616 })).y,
            300);
        const alone = Grounds.falls(beside.fall,
            Object.assign({}, at, { y: 300, her: null, clock: 1532 }));
        expect("she gone aside, it goes on down from there at the speed it had, no hitch: "
            + "699 px a second over the next frame, 300 px down",
            Math.round((alone.y - 300) / 0.016), 699);
        const down = Grounds.falls(alone.fall, Object.assign({}, at, { y: alone.y, clock: 9000 }));
        expect("it lands on its ground and goes no further", [down.y, down.landed], [824, true]);
        const up = Grounds.falls(half.fall,
            Object.assign({}, at, { y: 100, her: 60, clock: 1516 }));
        expect("she lifted by a window grown from under her, it rises with her",
            [up.y, up.landed], [60, false]);
        expect("she over it and it lower already, it's never raised to her by its own fall",
            Grounds.falls(null, Object.assign({}, at, { y: 100, her: 100 })).y, 100);
    }

    // The ledge with two letters lying, the bag laid and the puppy sat.
    function stood(puppy: var, held: var): var {
        return Object.assign(Mail.bare(), { side: 1, lie: [14, 19], bag: 51, puppy, held });
    }

    function draws(expect: var): void {
        const sat = stood(Mail.posed(Mail.DRAWN.sits, 76, "sat"), null);
        const falls = Grounds.aloft(sat, 400);
        expect("sat side on as its ground goes: its seated fall, where it sat, the pile and "
            + "the bag as they lay, so a lying letter falls only with its ground gone, all "
            + "of the row at one speed",
            [falls.puppy.pose, falls.puppy.x, falls.lie, falls.bag, falls.beat],
            ["puppySettlingFalling", 76, [14, 19], 51, "falls"]);
        const lain = stood(Mail.posed(Mail.DRAWN.lies, 76, "lying"), null);
        expect("turned out, the fall drawn facing out; lying, its drop, legs down near the ground",
            [Grounds.aloft(stood(Mail.posed(Mail.DRAWN.turned, 76, "sat"), null), 400).puppy.pose,
                Grounds.aloft(lain, 400).puppy.pose, Grounds.aloft(lain, 40).puppy.pose],
            ["puppyWaitingFalling", "puppyDroppingA", "puppyDroppingB"]);
        expect("its bag on, and a letter in its jaws too, it falls as it drops from the top",
            [Grounds.aloft(stood(Mail.posed("puppyPostingA", 46, "laden"), null), 400).puppy.pose,
                Grounds.aloft(stood(Mail.posed("puppyPostingA", 46, "laden"),
                    Mail.jaws(46, Mail.CARRIED)), 400).puppy.pose],
            ["puppyPostingDroppingA", "puppyBearingDroppingA"]);
        // A real niri under load, 2026-12-17: it ran on, hailed and stood on no window.
        const packed = (pose, lifted) => Object.assign(Mail.bare(), { side: -1,
            puppy: Object.assign(Mail.posed(pose, 120, "laden", -1), { lifted, past: 1 }) });
        const strides = packed("puppyPostingDOn", 0);
        strides.puppy.set = "afoot";
        expect("packed with its bag on, on its feet on the ledge's level and nothing laid, "
            + "it's afoot: its own square is all its row, and it falls from a stand where it "
            + "was in its stride and is stood there as it lands",
            [[strides, packed("puppyPostingB", 0)].map(Grounds.afoot),
                Grounds.afoot(packed("puppyPostingTucked", 6)),
                Grounds.afoot(sat), Grounds.afoot(Object.assign({}, strides, { bag: 51 })),
                Grounds.taken({ middle: 432, side: -1, pixel: 2 }, null, 64, strides.puppy),
                Grounds.halted(strides).puppy, Grounds.halted(sat) === sat,
                Grounds.aloft(Grounds.halted(strides), 400).puppy.pose,
                Grounds.thuds(Grounds.halted(strides), { slowdown: 1, ends: 400 }).done.puppy.pose],
            [[true, true], false, false, false,
                { from: 128, to: 192 },
                { pose: Mail.DRAWN.posts[Trots.STOOD], x: 120, faces: -1, set: "laden", past: 1 },
                true, "puppyPostingDroppingA", Mail.DRAWN.posts[Trots.STOOD]]);
        const offers = stood(Mail.posed(Mail.DRAWN.sits, 76, "offering"), Mail.jaws(76, -2));
        const thud = Grounds.thuds(offers, { slowdown: 1, ends: 400 });
        expect("landed, it's down on its haunches seven frames, the letter it holds out two "
            + "rows lower with its head, and then as it was",
            [thud.steps.length, thud.steps[0].stands.puppy.pose, thud.steps[0].stands.held.y,
                Math.round(thud.ends / Trots.TICK), thud.done.puppy.pose, thud.done.held.y,
                thud.done.lie],
            [1, "puppySettlingLanding", 0, 7, Mail.DRAWN.sits, -2, [14, 19]]);
        // As she shakes a fall off (MarginCatFalls.js's SHAKES), so does it.
        const shaken = from => Grounds.thuds(from, { slowdown: 1, ends: 400 }).steps.slice(1)
            .map(step => [step.beat, step.stands.puppy.pose.replace("puppy", ""),
                Math.round(step.ms / Trots.TICK), step.stands.puppy.x, step.stands.lie]);
        const free = stood(Mail.posed(Mail.DRAWN.settles, 76, "sat"), null);
        const turned = stood(Mail.posed(Mail.DRAWN.turned, 76, "sat"), null);
        expect("sat with its jaws free it shakes the fall off once landed, six turns of two "
            + "drawings over her 320 ms, where it sat and the pile as it lay; facing out, the "
            + "pair drawn so; stood, lying or with its bag on, it has no shake",
            [shaken(free), shaken(turned).map(turn => turn[1]),
                Grounds.thuds(free, { slowdown: 1, ends: 400 }).done.puppy.pose,
                shaken(stood(Mail.posed(Mail.DRAWN.lies, 76, "lying"), null)),
                shaken(stood(Mail.posed("puppyPostingB", 46, "laden"), null))],
            [[["shakes", "SettlingShakingA", 3, 76, [14, 19]],
                ["shakes", "SettlingShakingB", 3, 76, [14, 19]],
                ["shakes", "SettlingShakingA", 4, 76, [14, 19]],
                ["shakes", "SettlingShakingB", 3, 76, [14, 19]],
                ["shakes", "SettlingShakingA", 3, 76, [14, 19]],
                ["shakes", "SettlingShakingB", 3, 76, [14, 19]]],
            ["WaitingShakingA", "WaitingShakingB", "WaitingShakingA", "WaitingShakingB",
                "WaitingShakingA", "WaitingShakingB"], Mail.DRAWN.settles, [], []]);
    }
}

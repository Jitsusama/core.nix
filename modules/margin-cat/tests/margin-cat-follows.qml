// The puppy running after the margin's cat in sight, along the tops she
// crossed and over each gap in a jump where she jumped it (Joel,
// 2026-12-16: "the puppy, when moving across windows, needs to jump like
// the kitty instead of disappearing and reappearing"), as
// MarginCatFollows.js scripts it over MarginCatTrots.js's ways, in Qt's
// own engine. margin-cat-rounds.qml holds his going after her by the air.
import QtQuick
import "Cases.js" as Cases
import "Ledge.js" as Ledge
import "MarginCatFollows.js" as Follows
import "MarginCatLetters.js" as Letters
import "MarginCatMail.js" as Mail
import "MarginCatPosts.js" as Posts
import "MarginCatRests.js" as Rests
import "MarginCatRounds.js" as Rounds
import "MarginCatTrots.js" as Trots

QtObject {
    // His pace, where he's counted from, his run and his jump, in turn: Cases.js
    // keeps each that fails or throws, so qml ends failed on one.
    Component.onCompleted: {
        const failures = Cases.failed(expect => {
            hurries(expect);
            heads(expect);
            runs(expect);
            jumps(expect);
        });
        for (const failure of failures)
            console.warn(failure);
        Qt.exit(failures.length === 0 ? 0 : 1);
    }

    // Two windows side by side on a screen 1,400 wide, a gap of 32
    // between their tops, and her seats over the middle of each, she 64
    // across and tall and he half that, as on his screen: she's off from
    // the right one's to the left one's, 716 pixels.
    readonly property var tiles: [{ left: 0, top: 66, width: 584 },
        { left: 616, top: 66, width: 784 }]
    readonly property var seats: ({ old: { x: 976, y: 0 }, next: { x: 260, y: 0 } })
    function laidOn(seat: var, more: var): var {
        return Object.assign({ seat, wide: 64, pixel: 1, across: 1400, corner: null, count: 3,
            column: seat.x < 600 ? tiles[0] : tiles[1] }, more);
    }
    function paced(lies: var, more: var): var {
        return Object.assign({ slowdown: 1, ends: lies.ends, back: lies.back,
            closed: lies.closed, screen: lies.screen }, more);
    }
    readonly property var off: Ledge.want(0, false, { laid: false, after: true })
    // How he stands packed at her old seat, the pile on that `side` of
    // her, a letter `waited` on or not; and his run from there to her
    // seat to be, told `her` middle is that far out and she sits in
    // `left` ms.
    function packed(side: int, waited: bool): var {
        const lies = Letters.laid(laidOn(seats.old, { side }));
        const sat = Posts.shows(Mail.bare(), Ledge.want(3, waited, { side }), paced(lies, {}));
        return { lies, packs: Posts.shows(sat.done, Object.assign({ along: "sets" }, off, { side }),
            paced(lies, {})) };
    }
    function ran(from: var, her: real, left: real): var {
        const head = Follows.heads(from.lies, laidOn(seats.next, {}), from.packs.done.puppy, tiles);
        const lies = Letters.laid(laidOn(seats.next, { side: head.side }));
        return Posts.shows(Mail.relaid(from.packs.done, head.side, head.puppy),
            Object.assign({ along: "260,0" }, off, { side: head.side }),
            paced(lies, { chase: { gaps: head.gaps, her, left } }));
    }
    function frames(on: var): int {
        return Math.round(on.ms / Trots.TICK);
    }
    // Each frame of a showing's way: where he is, how far he came in it
    // and how many frames into the way it ends.
    function went(showing: var): var {
        const way = showing.steps.find(step => step.way).way;
        let ends = 0;
        return way.map((on, at) => {
            ends += frames(on);
            return { x: on.x, y: on.y, pose: on.pose, ends,
                came: (at === 0 ? way[0].x : way[at - 1].x) - on.x, held: frames(on) };
        });
    }

    // His way between two stands where he hurries after her: no pile lies
    // beside him, so he's at his gallop 64 pixels from each.
    function hurries(expect) {
        const way = (span, hurries) => Trots.way(46 + span, 46, Object.assign(
            Rounds.gaited(false), { starts: true, stops: true, slowdown: 1, hurries }));
        const most = steps => Math.max(...steps.map((on, at) =>
            Math.abs((at === 0 ? steps[0].x : steps[at - 1].x) - on.x)));
        const took = steps => Math.round(Trots.lasts(steps) / Trots.TICK);
        const both = { out: 0, back: 0 };
        expect("hurrying, 300 pixels take him under three seconds and 700 under four and a half",
            [took(way(300, both)), took(way(700, both)), took(way(300)), took(way(700))],
            [129, 221, 210, 360]);
        expect("told to trot all the way he never gallops, and trots her walk's pace",
            [[60, 300, 700].map(span => most(way(span, { out: span, back: 0 }))),
                most(way(700, { out: 400, back: 0 })), most(way(700, both))],
            [[2, 2, 2], 4, 7]);
        const near = way(700, both).filter(on => on.x < 46 + 64);
        expect("he's down to his trot 64 pixels short of his stop, and steps in to it briskly",
            [most(near) <= 2, near.slice(-3).map(frames)], [true, [4, 3, 4]]);
        // The pile's bands where no pile lies were 56 frames for those 64 pixels, 38
        // of them at a pixel a frame or under (E6N55C, 2026-12-18: "reads as wading").
        const off = way(700, both).filter(on => on.x > 46 + 700 - 64);
        expect("with no pile where he stops he's at her pace to four pixels of it, and so "
            + "off a stand: 64 pixels in 41 frames and 40, where each took 56",
            [took(near), took(off)], [41, 40]);
        // Her walk is 120 pixels a second: two of his a frame where a pixel of his is
        // one of the screen's, three where it's two thirds of one.
        const trails = pace => way(700, { out: 700, back: 0, pace });
        const turns = steps => steps.filter((on, at) => at > 0 && on.pose !== steps[at - 1].pose)
            .length;
        expect("on his desk's screen he trails her at three pixels a frame, no foot skating",
            [[1, 2 / 3, 2].map(Trots.hers), most(trails(3)), took(trails(2)) - took(trails(3)),
                turns(trails(2)) - turns(trails(3))],
            [[2, 3, 2], 3, 115, 0]);
        // As fast to the eye on both: 1,500 of his pixels on his desk's
        // screen are as far across the glass as 1,000 on his laptop's.
        const desk = span => Trots.way(46 + span, 46, Object.assign(Rounds.gaited(false),
            { starts: true, stops: true, slowdown: 1, glass: 1.5,
                hurries: { out: 0, back: 0, pace: 3 } }));
        const drawn = steps => steps.filter(on => on.pose.indexOf("Bolting") >= 0)
            .map(on => on.pose).filter((pose, at, all) => at === 0 || pose !== all[at - 1]).length;
        expect("on his desk's screen his run and his bolt are half again the pixels a frame, "
            + "each step whole pixels and his gallop's drawings turning as fast",
            [most(way(1600, both)), most(desk(1600)), took(way(1000, both)), took(desk(1500)),
                desk(1500).every(on => Number.isInteger(on.x)), most(desk(300)),
                drawn(desk(1500))],
            [8, 12, 259, 221, true, 6, 52]);
    }

    // Whether he can run after her, and where he's counted from once the
    // ledge is laid at her seat to be.
    function heads(expect) {
        const right = packed(1, false);
        const left = packed(-1, false);
        expect("she sets off along level tops: he packs in one rake and stands, his bag on",
            [Ledge.beats(right.packs), right.packs.steps.some(step => step.way !== undefined),
                right.packs.done.puppy.set, right.packs.done.puppy.x, right.packs.done.seen],
            [["packs", "sweeps", "loads"], false, "laden", Mail.OVER, 3]);
        const head = from => Follows.heads(from.lies, laidOn(seats.next, {}),
            from.packs.done.puppy, tiles);
        expect("he's counted from her seat to be on the side he comes from, the gap his to jump",
            [head(right), head(left)],
            [{ side: 1, gaps: [{ from: 292, to: 324 }], puppy: { x: 760, faces: -1, past: 1 } },
                { side: 1, gaps: [{ from: 292, to: 324 }], puppy: { x: 640, faces: 1, past: 1 } }]);
        const puppy = right.packs.done.puppy;
        expect("another ground line, no room his side of her seat, a top too narrow: by the air",
            [Follows.heads(right.lies, laidOn({ x: 260, y: 40 }, {}), puppy, tiles),
                Follows.heads(right.lies, laidOn({ x: 480, y: 0 }, {}), puppy, tiles),
                Follows.heads(right.lies, laidOn(seats.next, {}), puppy,
                    tiles.concat([{ left: 590, top: 66, width: 20 }])),
                Follows.heads(right.lies, laidOn(seats.next, {}), puppy, null)],
            [null, null, null, null]);
    }

    // His run after her, as her plan has her way.
    function runs(expect) {
        // Packed as she's 172 pixels along a walk of 716 at 120 a second.
        const run = ran(packed(1, false), 544, 4533);
        const way = went(run);
        const sits = Math.round(4533 / Trots.TICK);
        const last = run.steps[run.steps.length - 1];
        expect("he runs after her along the tops and halts at his bag's place, his hail",
            [Ledge.beats(run), run.done.puppy, last.rest,
                run.steps.filter(step => step.rest).length, run.steps[0].past],
            [["follows", "hails"], { pose: Mail.DRAWN.posts[Trots.STOOD], x: Mail.OVER,
                faces: -1, set: "laden" }, true, 1, 1]);
        // A pivot where he stood and then a creep read as a stop and a spin
        // (Joel, 2026-12-16: "natural flow of what it does"); the round's
        // turns are held the same way in margin-cat-letters.qml.
        expect("packed on the side she leaves by, he turns to her through a step into his "
            + "run: each drawing of the turn a pixel on, and his trot whole from the first",
            Ledge.drawn(ran(packed(-1, false), 544, 4533)).slice(0, 5)
                .map(on => [on.stands.puppy.x - 640, frames(on)]),
            [[1, 4], [1, 5], [1, 4], [0, 4], [-2, 4]]);
        const her = ends => 544 * Math.max(0, 1 - (ends * Trots.TICK) / 4533);
        // He kept whatever gap his pack left him, 216 pixels here, at her pace all her
        // way, and halted a second and a half after she sat (E6N55C, 2026-12-18: "a dog
        // that hurries to catch her up and then falls in behind her").
        const closes = way.filter(on => on.ends <= sits && on.y === 0 && on.came > 2);
        const heel = way.filter(on => on.ends > closes[closes.length - 1].ends && on.ends <= sits
            && on.y === 0);
        const behind = heel.map(on => Math.round(on.x - her(on.ends)));
        expect("216 pixels behind her he closes at his canter, no faster, to her heel, and "
            + "keeps her pace there into his trot down: 108 pixels behind her, and 96 once "
            + "he has jumped the gap she jumped",
            [Math.max(...closes.map(on => on.came)), closes.length,
                closes.every(on => on.x - her(on.ends) > Follows.HEEL),
                heel.length, Math.max(...heel.map(on => on.came)),
                Math.max(...behind), Math.min(...behind), behind[behind.length - 1],
                Math.max(...way.filter(on => on.x < Mail.OVER + 64).map(on => on.came))],
            [4, 79, true, 120, 2, 108, 96, 96, 2]);
        expect("he's never within 62 pixels of her as she walks, and halts after she sits",
            [way.every(on => on.ends >= sits || on.x - her(on.ends) >= Mail.OVER + 16),
                way[way.length - 1].ends >= sits + 15, way[way.length - 1].ends - sits],
            [true, true, 46]);
        // She's 400 pixels out as he's packed, 361 ahead of him, and sits in 3.3 s.
        const far = ran(packed(1, false), 400, 3333);
        const gone = went(far);
        const sat = Math.round(3333 / Trots.TICK);
        const lead = ends => 400 * Math.max(0, 1 - (ends * Trots.TICK) / 3333);
        const quick = gone.filter(on => on.y === 0 && on.came / on.held > 2 && on.ends < sat);
        const closed = quick[quick.length - 1].ends;
        expect("she's 361 pixels ahead: he gallops to close, then trails her at her pace",
            [far.steps[0].way !== undefined, quick.length > 30,
                quick.every(on => on.x - lead(on.ends) > Follows.HEEL),
                gone.filter(on => on.ends > closed && on.ends < sat && on.y === 0)
                    .every(on => on.came / on.held <= 2),
                gone.some(on => on.ends > closed && on.ends < sat),
                gone[gone.length - 1].ends - sat],
            [true, true, true, true, true, 52]);
        // Her mind changes as he trots, and as he canters: cut where he is, and down
        // through his halt's bands from there (E6N55C, 2026-12-18: "not a dead stop").
        // He stood in the frame he was cut in, from four pixels a frame.
        const drawn = Ledge.drawn(run).map(on => on.stands);
        const trots = drawn.find(on => /Posting[A-D]/.test(on.puppy.pose) && on.puppy.x < 400);
        const bolts = Ledge.drawn(ran(packed(1, false), 0, 0)).map(on => on.stands)
            .find(on => on.puppy.pose === Mail.DRAWN.canters[1]);
        const cut = [trots, bolts].map(on => Follows.stops(on, paced(packed(1, false).lies, {})));
        const slows = all => went(all).map(on => [on.came, on.held, on.pose.slice(5)]);
        expect("her mind changed, his run is cut short: from his trot two pixels, one and "
            + "one more; from his canter gathered at her pace four frames first; stood, no wag",
            [cut.map(Ledge.beats), cut.map(all => all.steps.map(frames)), cut.map(slows),
                cut.map(all => [all.done.puppy.pose.slice(5), all.done.puppy.set,
                    all.done.puppy.past]),
                cut.every(all => all.steps.every(step => step.stands.puppy.past === 1)
                    && all.steps[all.steps.length - 1].rest),
                trots.puppy.x - cut[0].done.puppy.x, bolts.puppy.x - cut[1].done.puppy.x],
            [[["hails"], ["hails"]], [[11, 8], [15, 8]],
                [[[0, 4, "PostingDOn"], [1, 3, "PostingA"], [1, 4, "PostingAOn"]],
                    [[0, 1, "BoltingD"], [2, 1, "BoltingD"], [2, 1, "BoltingD"],
                        [2, 1, "BoltingD"], [2, 4, "PostingDOn"], [1, 3, "PostingA"],
                        [1, 4, "PostingAOn"]]],
                [["PostingB", "laden", 1], ["PostingB", "laden", 1]], true, 4, 12]);
        const beside = Object.assign({}, bolts, { puppy: Object.assign({}, bolts.puppy,
            { x: Mail.OVER + 6 }) });
        expect("cut within six pixels of the bag's place he rolls no nearer it than that",
            Follows.stops(beside, paced(packed(1, false).lies, {})).done.puppy.x, Mail.OVER);
        // She's only 40 pixels past him as he's packed, walking yet.
        const close = ran(packed(1, false), 722, 6000);
        const waits = close.steps.filter(step => step.beat === "follows" && !step.way);
        const shape = step => step.stands.puppy.pose.replace("puppyPosting", "");
        expect("she's close ahead as he's packed: he watches her go from where he stands",
            [waits.map(frames), waits.map(shape),
                waits.every(step => step.stands.puppy.past === 1 && step.stands.puppy.x === 760)],
            [[8], ["B"], true]);
        const long = Mail.script(close.steps[0].stands, Ledge.pace);
        Rests.watches(long, 76);
        expect("a long wait has a wag of his tail in it, and no hold of over 0.6 s",
            [long.steps.map(frames), long.steps.map(shape)],
            [[24, 8, 8, 36], ["B", "Wag", "B", "B"]]);
        // She strolls: 544 pixels in 27 seconds, a sixth of the pace he's told is hers.
        const strolls = { tick: Trots.TICK, out: 544, pace: Trots.STEP, sits: 27000 / Trots.TICK };
        const stood = Mail.script(packed(1, false).packs.done, Ledge.pace);
        const gait = Object.assign(Rounds.gaited(false, stood), Rounds.stands(false),
            { starts: true, stops: true, slowdown: 1, turned: false });
        let tried = 0;
        const set = plans => Follows.paces(760, Object.assign({ plans, scope: "" }, strolls),
            (out, back) => Rests.kept(plans, `${out} ${back}`, () => {
                tried += 1;
                return Trots.way(760, Mail.OVER, Object.assign({ hurries: { out, back,
                    pace: strolls.pace } }, gait));
            }, Rests.costs(760)));
        const held = set(Rests.plans(Infinity));
        expect("a long walk of hers costs his set-off a few dozen ways tried, not one search "
            + "for every four frames he holds back: it held the thread that hears Joel's "
            + "keys nine seconds; and he holds back as long as he did",
            [tried <= 48, Math.round(held.wait)], [true, 1404]);
        // With a turn's room alone his plan is cut short, and made on from what it keeps.
        const kept = Rests.plans(Rests.ROOM);
        const made = [];
        let sliced = null;
        while (sliced === null && made.length < 20) {
            const before = tried;
            kept.room = Rests.ROOM;
            try {
                sliced = set(kept);
            } catch (late) {
                sliced = late === Rests.LATER ? null : late;
            }
            made.push(tried - before);
        }
        expect("no turn of the thread that hears his keys makes more than seven ways of "
            + "it: cut short, it's made on a frame later from what it keeps, and comes out "
            + "the same in a few turns (E6N55C, 2026-12-18: \"no one stretch of his planning "
            + "over a frame\")",
            [made.length > 1 && made.length <= 8, Math.max(...made) <= 7,
                Math.round(sliced.wait), sliced.way.length === held.way.length],
            [true, true, 1404, true]);
        const turned = ran(packed(-1, false), 544, 4533);
        expect("turned from her seat to be, he turns about first, drawn past her top's end",
            [Ledge.beats(turned), turned.steps.slice(0, 3).every(step =>
                step.stands.puppy.past === 1), turned.done.puppy.x],
            [["turns", "follows", "hails"], true, Mail.OVER]);
        const bears = ran(packed(1, true), 544, 4533);
        expect("the letter somebody waits on goes in his jaws all the way",
            [Ledge.drawn(bears).every(on => on.stands.held !== null),
                Ledge.beats(bears), bears.done.held !== null],
            [true, ["follows", "hails"], true]);
        const lies = Letters.laid(laidOn(seats.next, { side: 1 }));
        const lays = Posts.shows(run.done, Ledge.want(3, false, { enters: 1 }), paced(lies, {}));
        expect("come to her he sets his bag down and lays out what he's seen",
            [Ledge.beats(lays).slice(0, 2), lays.done.lie.length, lays.done.seen],
            [["unloads", "unpacks"], 3, 0]);
    }

    // His jump over the gap, in the shape and time of hers.
    function jumps(expect) {
        const run = ran(packed(1, false), 544, 4533);
        const way = went(run);
        const air = way.filter(on => on.y > 0);
        const first = way.indexOf(air[0]);
        const down = way[first + air.length];
        expect("he's in the air as his drawing is over the gap, and whole on her top as he lands",
            [air.every(on => on.x > 292 - 32 - 4 && on.x < 324), way[first - 1].x >= 324,
                way.filter(on => on.x > 292 - 32 && on.x < 324).every(on => on.y > 0),
                [down.x, down.y, down.pose, down.held]],
            [true, true, true, [260, 0, "puppyPostingLanding", 7]]);
        const shape = on => on.pose.replace("puppyPosting", "");
        expect("his jump is hers: rising, tucked a fifth of it over the top, reaching down",
            [air.map(shape).filter((pose, at, all) => pose !== all[at - 1]),
                air.filter(on => shape(on) === "Tucked").length],
            [["Leaping", "Tucked", "Reaching"], 3]);
        // His pack hangs across his trunk, so his lift is the arc itself.
        const high = on => on.y;
        expect("he leaves the ground by a row and rises her arc to the tuck, two rows a frame",
            [air[0].y, air.filter(on => shape(on) === "Tucked").map(high),
                air.map(high).every((y, at, all) => at === 0 || Math.abs(y - all[at - 1]) <= 2)],
            [1, [10, 10, 10], true]);
        expect("64 pixels over the ground in 19 frames, ten up at its top, no slower than he came",
            [way[first - 1].x - down.x, air.length, Math.max(...air.map(high)),
                Math.min(...air.map(on => on.came)) >= way[first - 1].came],
            [64, 19, 10, true]);
        // On his laptop a top window's top is one of his squares under the
        // screen's: his drawings have the rows clear to rise all the same.
        const low = Follows.jumps({ slow: 1, now: { puppy: { x: 400 } }, screen: { top: 32 } },
            Trots.way(400, 46, Object.assign(Rounds.gaited(false),
                { starts: true, stops: true, slowdown: 1 })), [{ from: 292, to: 324 }], false)
            .filter(on => on.y > 0);
        expect("with no room over his square he rises ten all the same, his head never cut off",
            [low.length, Math.max(...low.map(high)), Follows.LEAPS.clear,
                low.filter(on => /Tucked/.test(on.pose)).map(high)],
            [19, 10, 11, [10, 10, 10]]);
        // She has sat by the time he's packed, and he meets the gap at his run: a hop
        // with a squat a second from her was the stutter in the one place Joel looks
        // (a real niri, 2026-12-18), so it's a bound in three, no stand either side.
        const fast = went(ran(packed(1, false), 0, 0));
        const flat = fast.filter(on => on.y > 0);
        const from = fast.indexOf(flat[0]);
        const gallop = Mail.DRAWN.gallops;
        expect("at his run he's over the gap flatter and sooner, never slower than he ran",
            [flat.length, Math.max(...flat.map(high)),
                Math.min(...flat.map(on => on.came)) >= fast[from - 1].came - 1],
            [11, 4, true]);
        expect("no drawing is skipped: his push as long as his flight, down on his forelegs "
            + "four frames, gathered and on, with no squat, jump or landing drawing",
            [fast.slice(from - 2, from + flat.length + 9).map(on => on.pose.slice(-1)).join(""),
                fast.slice(from - 2, from + flat.length + 9)
                    .every(on => gallop.indexOf(on.pose) >= 0),
                fast.some(on => /Landing|Leaping|Squatting/.test(on.pose))],
            ["AAAAAAABBBBBBCCCCDDDDA", true, false]);
        // A gap is under a stride of his gallop: he stood seven frames in his landing
        // at each, stopped dead from his race (a real niri, 2026-12-18).
        const strode = at => {
            const all = Follows.jumps({ slow: 1, now: { puppy: { x: 1246 } },
                screen: { top: 32 } }, Trots.way(1246, 46, Object.assign(Rounds.gaited(false),
                { starts: true, stops: true, slowdown: 1, hurries: { out: 0, back: 0 } })),
            [{ from: at, to: at + 32 }], false);
            const up = all.filter(on => on.y > 0);
            const lit = all.indexOf(up[0]);
            const came = all.slice(lit - 1, lit + up.length + 7).map((on, nth, some) =>
                (nth === 0 ? 0 : some[nth - 1].x - on.x)).slice(1);
            return [all.slice(lit - 1, lit + up.length + 7).map(on => on.pose.slice(-1))
                .join(""), Math.max(...up.map(on => on.y)), Math.min(...came),
            all.some(on => /Landing/.test(on.pose))];
        };
        expect("at his race and his gallop he takes a gap in his stride: off his push, his "
            + "flying drawing over it, down on his forelegs, gathered and on, no frame "
            + "slower and no landing stood; at his run a bound in three; at his trot he "
            + "hops it yet",
            [strode(700), strode(330), strode(300), strode(90).slice(1)],
            [["ABBBBBCCCDDDD", 4, 8, false], ["ABBBBCCCDDDA", 4, 6, false],
                ["DAAAAAABBBBBBCCCCDDD", 4, 4, false], [10, 0, true]]);
        const bears = ran(packed(1, true), 544, 4533);
        const lifted = Ledge.drawn(bears).filter(on => (on.stands.puppy.lifted ?? 0) > 0);
        const top = lifted.find(on => on.stands.puppy.pose === "puppyBearingTucked");
        expect("the letter rides his mouth through it, a row lower as his head comes down",
            [lifted.map(on => on.stands.held.y + on.stands.puppy.lifted)
                .filter((y, at, all) => y !== all[at - 1]),
                top.stands.held.y],
            [[0, 1], 0 - 10]);
    }
}

// The letters beside the margin's cat and the puppy that brings them (Joel,
// 2026-12-15: "i want more attention on the dog. i hate how he just appears
// when the kitty picks a spot, and he just starees at me. i also think he
// should have like a mailbag and follow after the kitty when I move
// windows"), as MarginCatLetters.js lays them, MarginCatMail.js,
// MarginCatPosts.js and MarginCatRounds.js script the puppy's round and
// MarginCatTrots.js its ways,
// in Qt's own engine, with the theme's own drawings: the one pile and
// where the bag and the puppy have their places, his coming, the bar his
// every drawing keeps, what he does while somebody waits and as letters
// are dealt with, and what her plays keep off. How he follows her,
// margin-cat-rounds.qml holds.
import QtQuick
import "Cases.js" as Cases
import "Ledge.js" as Ledge
import "MarginCatDrawings.js" as Drawings
import "MarginCatLetters.js" as Letters
import "MarginCatMail.js" as Mail
import "MarginCatPlays.js" as Plays
import "MarginCatPosts.js" as Posts
import "MarginCatTrots.js" as Trots

QtObject {
    // Cases.js runs them and keeps each that fails or throws, so qml ends failed on one.
    Component.onCompleted: {
        const failures = Cases.failed(expect => {
            lies(expect);
            sides(expect);
            comes(expect);
            bar(expect);
            waits(expect);
            answers(expect);
            seats(expect);
            plays(expect);
        });
        for (const failure of failures)
            console.warn(failure);
        Qt.exit(failures.length === 0 ? 0 : 1);
    }

    // One pile beside her (Joel, 2026-12-14: "i think i would like to see
    // the letters overlapping when there is more than one"), the bag past
    // it and the puppy past the bag, each where it stays.
    function lies(expect) {
        const row = count => Letters.laid(Ledge.sat({ count }));
        expect("a letter for each thing that's for him, up to four",
            [0, 1, 2, 3, 4, 5, 9].map(count => row(count).fit), [0, 1, 2, 3, 4, 4, 4]);
        const pile = Letters.places(4);
        expect("one pile: the top letter 14 pixels past her middle, a sliver of five of each under",
            [pile, Letters.places(9), Letters.places(0)], [[14, 19, 24, 29], [14, 19, 24, 29], []]);
        const letter = Drawings.things.letter;
        const ink = letter.map(Ledge.inked).filter(found => found.length > 0);
        const left = Math.min(...ink.map(found => found[0]));
        const right = Math.max(...ink.map(found => found[found.length - 1]));
        expect("the letter's ink is where the pile counts on it: 18 across, 11 on the ground line",
            [left, right, ink.length, Ledge.inked(letter[letter.length - 1]).length > 0],
            [Letters.INK.left, Letters.INK.right, Letters.INK.tall, true]);
        const bagEnds = Letters.BAG + Letters.BAG_INK.right;
        expect("the bag's mouth two clear pixels past a full pile, the puppy sat two clear of it",
            [Letters.LIP - (pile[3] + Letters.INK.right) - 1,
                Letters.BAG + Letters.BAG_INK.left - Letters.LIP,
                Letters.SEAT + Ledge.across(Mail.DRAWN.sits)[0] - bagEnds - 1], [2, 0, 2]);
        const sat4 = [1, 2, 3, 4].map(count => Ledge.plan(Mail.bare(), count, false).done);
        expect("so the pile grows toward the bag and nothing else shifts as the count changes",
            [sat4.map(done => [done.bag, done.puppy.x]), Letters.LIP],
            [[[51, 74], [51, 74], [51, 74], [51, 74]], 56]);
        // Joel, 2026-12-16: "the mailbag is smaller than the letters".
        const bag = Drawings.poses[Mail.DRAWN.bag].map(Ledge.inked).filter(row => row.length > 0);
        const edges = [Math.min(...bag.map(row => row[0])),
            Math.max(...bag.map(row => row[row.length - 1]))];
        expect("his bag is wider and taller than a letter",
            [edges, bag.length, edges[1] - edges[0] > right - left, bag.length > ink.length],
            [[Letters.BAG_INK.left, Letters.BAG_INK.right], Letters.BAG_INK.tall, true, true]);
        const sits = [Mail.DRAWN.sits, Mail.DRAWN.wags, Mail.DRAWN.looks].map(Ledge.across);
        expect("and the room a ledge needs is out to the last ink of the puppy as it sits",
            [Math.max(...sits.map(inks => inks[1])), Letters.REACH - Letters.SEAT - 1], [27, 27]);
        const onLeft = Letters.laid(Ledge.sat({ count: 4, side: -1 }));
        expect("each drawing is put by how far out it begins, on her left as far the other way",
            [Letters.put(row(4), 14), Letters.put(onLeft, 14)], [614, 554]);
        // Each begins a whole number of her pixels from her seat. Her
        // pixels are whole ones of the screen at 1.5 and at 2 and she sits
        // on one (margin-cat.qml), so each begins on one too.
        const whole = ratio => {
            const scaled = Letters.laid(Ledge.sat({ seat: { x: 584 / ratio, y: 4 / ratio },
                wide: 32 / ratio, pixel: 1 / ratio, count: 4 }));
            return pile.map(out => Letters.put(scaled, out) * ratio)
                .every(x => Math.abs(x - Math.round(x)) < 1e-9);
        };
        expect("each a whole number of her pixels from her seat, at 1.5 and at 2",
            [whole(1.5), whole(2)], [true, true]);
        expect("drawn no further than her top goes either way: the puppy comes from behind an end",
            [row(2).ends, row(2).back, row(2).top, onLeft.ends, onLeft.back, row(2).y],
            [400, 600, { from: 0, to: 1000 }, 600, 400, 0]);
        expect("with no seat, in fullscreen, the overview or a shared screen, nothing lies",
            Letters.laid(Ledge.sat({ seat: null, count: 3 })), null);
    }

    // On the side of her that has the room, the nearer end's where both
    // have, short of the corner's things.
    function sides(expect) {
        const side = more => Letters.laid(Ledge.sat(Object.assign({ count: 4 }, more))).side;
        expect("where both sides have room, on the side whose end is nearer, so his way is short",
            [side({}), side({ seat: { x: 384, y: 0 } }), side({ seat: { x: 484, y: 0 } })],
            [1, -1, 1]);
        expect("where one side alone has room for the pile, the bag and the puppy, on that side",
            [side({ column: { left: 0, top: 34, width: 640 } }),
                side({ column: { left: 0, top: 34, width: 704 } }),
                side({ column: { left: 520, top: 34, width: 480 } })], [-1, 1, 1]);
        const tight = Letters.laid(Ledge.sat({ count: 4,
            column: { left: 557, top: 34, width: 78 } }));
        expect("with room on neither side for all, as many as lie whole on the side with more",
            [tight.side, tight.fit, tight.ends], [-1, 1, 43]);
        // The bag and the puppy are past that top's end, unseen: no way in
        // or out is drawn, and nobody's letter is held out where he can't
        // see it, so it stays on the pile.
        const short = { slowdown: 1, ends: tight.ends, back: 35 };
        const cramped = Posts.shows(Mail.bare(), Ledge.want(2, false), short);
        expect("on a top too short for the puppy the letters lie, and none is held out unseen",
            [Ledge.beats(cramped)[0],
                Ledge.beats(Posts.shows(cramped.done, Ledge.want(0, false), short)),
                Letters.wants(false, { here: true, waited: true, stands: true },
                    { held: tight, free: tight }).waited], ["unloads", ["loads"], false]);
        // Things 50 pixels across stand 8 inside the right window's edge,
        // itself a gap of 32 from the screen's: their ink from 910.
        const corner = Letters.corner({ across: 1000, gap: 32, inside: 8, wide: 50, pixel: 1 });
        expect("the corner the made things stand in: across from 4 short of their ink, a gap deep",
            [corner, Letters.corner({ across: 1000, gap: 32, inside: 8, wide: 0, pixel: 1 })],
            [{ from: 906, below: 32 }, null]);
        const near = Ledge.sat({ seat: { x: 838, y: 0 }, count: 4, corner });
        const under = Letters.laid(Ledge.sat({ count: 4, corner }));
        expect("short of the corner's things, or her top cut short by them, it's on her other side",
            [Letters.laid(near).side, under.side, under.top], [-1, -1, { from: 0, to: 906 }]);
        // Their clear line is no end of her top: he'd come out of the open
        // gap beside them. So he goes by her top's other end, however far.
        const kept = Letters.laid(Ledge.sat({ count: 4, corner, side: 1 }));
        const cornered = closed => Ledge.drawn(Posts.shows(Mail.bare(),
            Ledge.want(1, false, { enters: -1 }),
            { slowdown: 1, ends: 140, back: 3000, closed }))[0].stands.puppy;
        expect("he never comes from behind the corner's line, which is no end of her top",
            [under.closed, kept.closed, Letters.laid(Ledge.sat({ count: 4 })).closed,
                cornered(kept.closed).x < -3000, cornered(under.closed).x > 138],
            [{ ends: false, back: true }, { ends: true, back: false },
                { ends: false, back: false }, true, true]);
        expect("on a window under the gap the corner takes no room from it",
            Letters.laid(Object.assign({}, near, { seat: { x: 838, y: 300 } })).side, 1);
        expect("she keeps off the corner and her ledge, the bag and the puppy's seat too",
            [Letters.kept(near.seat, 1000, corner, Letters.laid(near).spans),
                Letters.kept({ x: 388, y: 300 }, 1000, corner, null),
                Letters.laid(Ledge.sat({ count: 0 })).spans],
            [[{ from: 906, to: 1000 }, { from: 752, to: 835 }], [], null]);
        const rows = { held: Letters.laid(Ledge.sat({ count: 4, side: -1 })),
            free: Letters.laid(Ledge.sat({ count: 4 })) };
        expect("with something on it the ledge keeps its side, as many as lie whole there",
            [rows.held.side, rows.held.fit, rows.free.side, rows.free.fit], [-1, 4, 1, 4]);
        const here = { here: true, waited: true, stands: true, left: null, came: -1 };
        const away = more => Object.assign({ here: false, waited: true, stands: true, left: null,
            came: -1 }, more);
        expect("what's wanted: laid afresh on either side, kept on its side with something up",
            [Letters.wants(false, here, rows), Letters.wants(true, here, rows),
                Letters.wants(true, away({}), rows), Letters.wants(true, away({ left: 1 }), rows),
                Letters.wants(true, away({ stands: false }), rows)],
            [{ laid: true, count: 4, waited: true, side: 1, gone: false, leaves: null, enters: -1,
                after: false, along: null },
                { laid: true, count: 4, waited: true, side: -1, gone: false, leaves: null,
                    enters: -1, after: false, along: null },
                { laid: false, count: 0, waited: false, side: -1, gone: false, leaves: null,
                    enters: -1, after: false, along: null },
                { laid: false, count: 0, waited: false, side: -1, gone: false, leaves: 1,
                    enters: -1, after: false, along: null },
                { laid: false, count: 0, waited: false, side: -1, gone: true, leaves: null,
                    enters: -1, after: false, along: null }]);
        expect("he's to go after her at once only as she's off for another window",
            [here, Object.assign({ off: true }, here), away({}), away({ off: true })]
                .map(now => Letters.wants(true, now, rows).after), [false, false, false, true]);
        expect("her way along level tops is wanted only as she's off, never laid beside her",
            [Object.assign({ along: "sets" }, here), away({ off: true }),
                away({ off: true, along: "sets" }), away({ off: true, along: "40,8" })]
                .map(now => Letters.wants(true, now, rows).along), [null, null, "sets", "40,8"]);
        expect("and what lies on either is on what she keeps off",
            [Letters.covers([{ from: 415, to: 473 }], 440, 24),
                Letters.covers([{ from: 415, to: 473 }], 391, 24),
                Letters.covers([], 440, 24)], [true, false, false]);
    }

    // He brings them (Joel, 2026-12-14: "I want to make sure that things
    // don't ever just pop into view, I want them to be brought in").
    function comes(expect) {
        const one = Ledge.plan(Mail.bare(), 1, false);
        const all = Ledge.drawn(one);
        const during = name => all.filter(on => on.beat === name);
        expect("in with his bag, the bag set down, the letter out under his head, nudged; he sits",
            Ledge.beats(one), ["comes", "hails", "unloads", "unpacks", "crouches", "nudges",
                "sits", "wags", "looks"]);
        const first = all[0].stands;
        expect("nothing appears: he comes along her top from behind its end, facing her",
            [Ledge.pace.ends - first.puppy.x <= 2, first.puppy.faces,
                Mail.DRAWN.posts.includes(first.puppy.pose), during("comes").every(on => on.stands
                    .lie.length === 0 && on.stands.bag === null && on.stands.held === null)],
            [true, -1, true, true]);
        expect("his trot stops over two shorter steps into a stand of 180 ms, as hers does, and "
            + "the bag is set down where it stays",
            [during("comes").slice(-3).map(on => on.stands.puppy.x),
                during("comes").slice(-1).map(on => [on.stands.puppy.pose,
                    Math.round(on.ms / Trots.TICK)]),
                during("unloads").map(on => on.stands.bag), one.done.bag],
            [[45, 44, 44], [[Mail.DRAWN.posts[Trots.STOOD], 11]],
                [null, null, null, null, null, null, 51], 51]);
        // Tugged out from under the bag's lip, his head right down at it
        // and then drawn back, two pixels a frame, and up in his jaws
        // from there, for the one somebody waits on.
        const taking = Ledge.drawn(Ledge.plan(one.done, 2, true)).filter(on => on.beat === "takes");
        expect("the letter comes out of the bag in his jaws, seen nowhere before",
            [taking.filter(on => on.stands.lie.length > 1).map(on => on.stands.lie[1]),
                taking.filter(on => on.stands.held !== null).map(on => on.stands.held),
                Array.from(new Set(Ledge.posed(taking)))],
            [[47, 45, 43, 41, 39, 37, 35, 33], [0, -2].map(y => ({ x: 31, y, over: true })),
                ["puppyLoweringA"].concat(Mail.DRAWN.tugs)]);
        // Fewer, bigger gestures (Joel, 2026-12-16: "the puppy needs more
        // attention on the quality of its animations and natural flow of
        // what it does"): no further by itself than out from under the
        // lip, tugged, then shoves his nose glides through, and he
        // eases off it for a breath after each.
        const nudged = during("nudges");
        // A long shove is slower in its first drawing and over its last two
        // pixels, a pixel each (Joel, 2026-12-16: "he still needs a lot of
        // refinement"; each was two pixels a drawing at one speed).
        expect("an empty ledge's letter stops under his head and is shoved to her side in three",
            [during("unpacks").map(on => on.stands.lie[0]),
                Array.from(new Set(Ledge.posed(during("unpacks")))),
                nudged.map(on => on.stands.lie[0]), Ledge.posed(nudged),
                nudged.map(on => Math.round(on.ms / Trots.TICK)),
                [2, 4, 6, 8, 10, 12, 17].map(Mail.shoved)],
            [[null, 47, 45, 43, 41, 39, 37, 35, 33, 31, 31], Mail.DRAWN.tugs,
                [31, 29, 27, 25, 24, 23, 23, 23, 21, 19, 18, 17, 17, 17, 15, 14, 14],
                ["puppyNosingA", "puppyNosingB", "puppyNosingB", "puppyNosingB", "puppyNosingB",
                    "puppyNosingB", "puppyNosingEasing", "puppyNosingA", "puppyNosingB",
                    "puppyNosingB", "puppyNosingB", "puppyNosingB", "puppyNosingEasing",
                    "puppyNosingA", "puppyNosingB", "puppyNosingB", "puppyNosingEasing"],
                [10, 3, 2, 2, 2, 4, 8, 8, 3, 2, 2, 4, 8, 8, 3, 4, 8],
                [[2], [2, 2], [4, 2], [6, 2], [6, 4], [6, 4, 2], [8, 6, 3]]]);
        // No trot run backwards: he goes down and back in one movement.
        expect("he sinks eight pixels back off it into his crouch, and never trots backwards",
            [during("crouches").concat(nudged.slice(0, 1)).map(on => on.stands.puppy.x),
                Ledge.posed(during("crouches")), Ledge.beats(one).includes("backs")],
            [[46, 48, 50, 52], ["puppyCrouchingA", "puppyCrouchingB", "puppyCrouchingC"], false]);
        const sits = Ledge.posed(during("sits"));
        // Side on and turned to her, never square on to him for longer
        // than the one drawing of a turn (Joel, 2026-12-15: "he just
        // starees at me").
        const facing = all.filter(on => on.stands.puppy.pose === Mail.DRAWN.faced);
        const veer = Mail.DRAWN.veers.none;
        expect("to his seat he turns about, trots out past it, and turns to her as he sits, "
            + "stood square on for one drawing of each turn, never held and never sat",
            [sits.slice(0, 7), sits.slice(7, -5).every(pose => pose.endsWith(">")
                && Mail.DRAWN.trots.includes(pose.slice(0, -1))), sits.slice(-5),
                facing.map(on => Math.round(on.ms / Trots.TICK)), Mail.DRAWN.sits,
                Ledge.posed(during("wags").concat(during("looks")))],
            [["puppyCrouchingC", "puppyCrouchingB", "puppyCrouchingA", "puppyStanding",
                veer, "puppyFacing", `${veer}>`], true,
                [`${veer}>`, "puppyFacing>", veer, "puppySettling", "puppyOffering"], [5, 5],
                "puppyOffering", ["puppyOfferingWag", "puppyLookingUp", "puppyOffering"]]);
        expect("and there he sits, his bag beside him, for as long as a letter lies",
            one.done, { side: 1, lie: [14], shut: null,
                puppy: { pose: "puppyOffering", x: 74, faces: -1, set: "sat" },
                held: null, bag: 51, offers: false, seen: 0 });
        const several = [2, 3, 4].map(count => Ledge.plan(Mail.bare(), count, false));
        const out = several.map(showing => Ledge.drawn(showing)
            .filter(on => on.beat === "unpacks").slice(-1)[0].stands.lie);
        expect("several come out one behind another, as they'll lie, and go home together",
            [Ledge.beats(several[0]), several.map(showing =>
                Ledge.drawn(showing).some(on => on.stands.held !== null)), out,
                several.map(showing => showing.done.lie)],
            [Ledge.beats(one), [false, false, false],
                [[26, 31], [21, 26, 31], [16, 21, 26, 31]],
                [[14, 19], [14, 19, 24], [14, 19, 24, 29]]]);
        const under = several.map(showing => Array.from(new Set(Ledge.drawn(showing)
            .filter(on => on.beat === "nudges")
            .map(on => on.stands.lie[on.stands.lie.length - 1]))));
        // Out from under the lip onto the ground, never lifted only to
        // be set down where it lies.
        expect("the last stops clear of the bag's mouth, and his nose is on it all the way home",
            [under, out.map(lie => lie.slice(-1)[0] + Letters.INK.right < Letters.LIP)],
            [[[31, 29, 27, 26, 25, 23, 21, 19], [31, 29, 27, 25, 24], [31, 29]],
                [true, true, true]]);
        expect("once he's in, no laying takes over seven seconds to the puppy sat",
            [one].concat(several)
                .map(showing => Ledge.seated(showing) - showing.steps[0].ms < 7000),
            [true, true, true, true]);
        expect("every drawing he's shown in is one the theme has",
            [].concat(...Object.values(Mail.DRAWN).map(named => typeof named === "string"
                || Array.isArray(named) ? named : Object.values(named))).filter(pose =>
                pose !== "" && Drawings.poses[pose] === undefined), []);
        // Stood in for by the drawing nearest each until 2026-12-16, when
        // a turn showed his half-sit and a stop his own stride again.
        const between = [Mail.DRAWN.squats, Mail.DRAWN.heaves]
            .concat(Object.values(Mail.DRAWN.veers), Object.values(Mail.DRAWN.halts));
        const others = [Mail.DRAWN.stands, Mail.DRAWN.settles, Mail.DRAWN.sits]
            .concat(Mail.DRAWN.carries, Mail.DRAWN.posts, Mail.DRAWN.bears);
        expect("the nine drawings between are each its own, none played under another's name",
            [new Set(between).size, between.filter(pose => others.includes(pose))], [9, []]);
    }

    // The bar every drawing keeps (Joel, 2026-12-14: "we also need to make
    // sure animation speeds feel right, transitions between frames are
    // smooth. we need to this to feel insanely polished and joyous"), over
    // a round that has every gesture in it.
    function bar(expect) {
        const away = Ledge.want(0, false, { laid: false, leaves: -1 });
        const hurried = Ledge.want(0, false, { laid: false, leaves: 1, after: true, along: 0 });
        const want = Ledge.want;
        const round = [want(2, false), want(3, false), want(3, true), away, want(3, true),
            want(2, false), want(1, false), want(4, false), want(4, true), want(2, true),
            want(3, true), away, want(4, false, { enters: -1 }), want(1, true), want(1, false),
            want(3, true), want(4, true), hurried, want(4, true), want(0, false)];
        const square = [Mail.DRAWN.fronts, Mail.DRAWN.bearsAbout];
        // The drawings with his nose, his jaws at the bag, his bowed head
        // or his forepaw on what lies.
        const moves = [Mail.DRAWN.noses[1], Mail.DRAWN.lowers[1], Mail.DRAWN.tugs[1]]
            .concat(Mail.DRAWN.sweeps);
        const broken = [];
        const hidden = [];
        let furthest = 0;
        let backed = 0;
        // Stood still a gesture's length he has stopped: what he backs
        // after that is a new movement, as his crouch is after his bag is off.
        let still = 0;
        let from = Mail.bare();
        for (const wanted of round) {
            const showing = Posts.shows(from, wanted, Ledge.pace);
            let was = from;
            for (const on of Ledge.drawn(showing)) {
                const now = on.stands;
                const told = `${on.beat}, ${now.puppy?.pose}`;
                if (Math.abs(on.ms / Trots.TICK - Math.round(on.ms / Trots.TICK)) > 1e-6)
                    broken.push(`${told}: held a part of a frame`);
                const stepped = was.puppy && now.puppy ? now.puppy.x - was.puppy.x : 0;
                // Far off on his way he goes at her chase's pace
                // (margin-cat-rounds.qml).
                const far = was.puppy
                    && Math.abs(was.puppy.x - Mail.OVER) >= Trots.FAR - Mail.TURNS;
                if (Math.abs(stepped) > (far ? 4 : 2))
                    broken.push(`${told}: the puppy moves ${stepped}`);
                const backs = was.puppy?.faces === now.puppy?.faces
                    && stepped * now.puppy.faces < 0;
                still = stepped === 0 ? still + on.ms : 0;
                backed = backs ? backed + Math.abs(stepped)
                    : stepped === 0 && still < 250 ? backed : 0;
                furthest = Math.max(furthest, backed);
                const turned = square.includes(was.puppy?.pose) || square.includes(now.puppy?.pose);
                // In his jaws it goes as far as he does, far off too.
                if (was.held && now.held && !turned
                    && (Math.abs(now.held.x - was.held.x) > (far ? 4 : 2)
                        || Math.abs(now.held.y - was.held.y) > 2))
                    broken.push(`${told}: the letter in his jaws jumps`);
                if (now.held && !now.held.over)
                    hidden.push(told);
                if (was.lie.length === now.lie.length) {
                    const slid = now.lie.map((out, at) => Math.abs(out - was.lie[at]));
                    if (slid.some(by => by > 2))
                        broken.push(`${told}: a letter slides ${slid}`);
                    // With one in his jaws too: they used to slide out of
                    // the bag by themselves for a third of a second then
                    // (Joel, 2026-12-14: "I want them to be brought in").
                    if (slid.some(by => by > 0) && !moves.includes(now.puppy?.pose))
                        broken.push(`${told}: a letter moves with nothing of his on it`);
                }
                // From the pile to his jaws or back, it's where it was.
                const laid = now.lie.length - was.lie.length;
                // None comes to lie by itself: let go from his jaws, or
                // out from under his bag's lip as he draws it.
                if (laid > 0 && !(laid === 1 && was.held && !now.held)
                    && !moves.includes(now.puppy?.pose))
                    broken.push(`${told}: a letter comes with nothing of his on it`);
                const jaws = laid === 1 && !now.held ? was.held
                    : laid === -1 && !was.held ? now.held : null;
                const lain = (laid === 1 ? now : was).lie.slice(-1)[0];
                if (jaws && (Math.abs(lain - jaws.x) > 2 || Math.abs(jaws.y) > 2))
                    broken.push(`${told}: the letter jumps as it changes hands`);
                was = now;
            }
            from = showing.done;
        }
        expect("every drawing holds whole frames, nothing by the pile moves over two pixels a "
            + "drawing, nor on his way within 240 of it over two a frame, "
            + "and a letter moves only in his jaws, by his nose, under his forepaw or under "
            + "his bowed head at his bag",
            broken, []);
        // Under him its end was hidden behind his chest (Joel, 2026-12-16
        // 16:33Z: "he holds a letter smaller than the ones that are put down").
        expect("the letter in his jaws lies over him in every drawing, none of it hidden",
            hidden, []);
        expect("he never backs more than eight pixels: any further he turns for",
            [furthest, Mail.BACKS], [8, 8]);
        // A pivot on the spot with a creep either side read as a stop, a
        // spin and a creep (Joel, 2026-12-16: "the puppy needs more attention
        // on the quality of its animations and natural flow of what it does").
        // Each turn's drawings from the one before it to the two after: how
        // far on from that one each begins, and the turn's three holds.
        const turns = (showing, square) => {
            const all = Ledge.drawn(showing);
            return all.map((on, at) => (on.stands.puppy?.pose === square ? at : -1))
                .filter(at => at >= 0).map(at => [all.slice(at - 2, at + 4).map(on =>
                    on.stands.puppy.x - all[at - 2].stands.puppy.x),
                all.slice(at - 1, at + 2).map(on => Math.round(on.ms / Trots.TICK))]);
        };
        const leaving = Posts.shows(Ledge.plan(Mail.bare(), 1, false).done,
            Ledge.want(0, false), Ledge.pace);
        expect("he turns through a step, never on the spot with a creep after: away from her "
            + "a pixel, a pixel and none short of a pivot's three, his trot whole from there, "
            + "a pixel a frame out to his seat, with a letter too; "
            + "round to her two, two and one on, and down; with a letter in his jaws and "
            + "with his bag on the same",
            [turns(Ledge.plan(Mail.bare(), 3, false), Mail.DRAWN.faced),
                turns(Ledge.plan(Mail.bare(), 1, true), Mail.DRAWN.fronts),
                turns(leaving, Mail.DRAWN.abouts)],
            [[[[0, -1, -1, -1, -1, 0], [4, 5, 4]], [[0, 2, 4, 5, 5, 4], [4, 5, 4]]],
                [[[0, -1, -1, -1, -1, 0], [4, 5, 4]], [[0, 2, 4, 5, 5, 4], [4, 5, 4]]],
                [[[0, -1, -1, -1, 0, 2], [4, 5, 4]]]]);
        expect("the theme's slowdown stretches every drawing's hold",
            Posts.shows(Mail.bare(), Ledge.want(2, false), { slowdown: 2, ends: 140 }).ends,
            2 * Ledge.plan(Mail.bare(), 2, false).ends);
        const whole = Ledge.plan(Mail.bare(), 2, false);
        const caught = Posts.frame(whole, 500);
        expect("a showing is read a frame at a time, on his way in as beside the pile",
            [caught.beat, caught.done, caught.puppy.faces, caught.puppy.x < 140, caught.lie],
            ["comes", false, -1, true, []]);
        expect("and it ends: read at its end it's done, and stands as it was planned to",
            [Posts.frame(whole, whole.ends - 1).done, Posts.frame(whole, whole.ends)],
            [false, Object.assign(Mail.copied(whole.done), { beat: "", done: true })]);
    }

    // Somebody waits on his answer: he sits up holding that letter out,
    // rather than staring (Joel, 2026-12-15: "he just starees at me").
    function waits(expect) {
        const sat3 = Ledge.plan(Mail.bare(), 3, false).done;
        const waiting = Ledge.plan(sat3, 3, true);
        expect("he fetches the pile's outermost letter, takes it up, and sits up holding it out",
            [Ledge.beats(waiting), waiting.done.lie, waiting.done.held, waiting.done.offers,
                waiting.done.puppy],
            [["fetches", "lifts", "sits", "offers"], [14, 19], { x: 71, y: -2, over: true }, true,
                { pose: Mail.DRAWN.sits, x: 82, faces: -1, set: "offering" }]);
        const tight = Posts.shows(sat3, Ledge.want(3, true),
            { slowdown: 1, ends: Letters.REACH + 7, back: 300 }).done;
        expect("he sits eight further out to hold it out, so the letter is two clear pixels "
            + "off the lying bag; on a top with no room for that he holds it out from his "
            + "seat, over the bag's end",
            [waiting.done.held.x + Letters.INK.left - Letters.BAG - Letters.BAG_INK.right - 1,
                tight.puppy, tight.held.x],
            [2, { pose: Mail.DRAWN.sits, x: 74, faces: -1, set: "offering" }, 63]);
        const carried = Ledge.posed(Ledge.drawn(waiting).filter(on => on.beat === "sits"));
        const veer = Mail.DRAWN.veers.letter;
        expect("with it in his jaws he turns three quarters round, square on for one drawing, "
            + "and on round, and sits down through a drawing half-risen",
            [carried.slice(0, 3), carried.slice(3, -4).every(pose => pose.endsWith(">")
                && Mail.DRAWN.carries.includes(pose.slice(0, -1))), carried.slice(-4)],
            [[veer, Mail.DRAWN.fronts, `${veer}>`], true,
                [`${veer}>`, `${Mail.DRAWN.fronts}>`, veer, Mail.DRAWN.heaves]]);
        const row = Letters.laid(Ledge.sat({ count: 3, side: 1 }));
        expect("her report says the letters his to see, where they lie, and that he's offered one",
            [Letters.said(Object.assign({ beat: "" }, waiting.done), row, 3),
                Letters.said(Object.assign({ beat: "sits" }, sat3), row, 3)],
            [{ asked: 3, letters: 3, drawn: 3, side: 1, at: [614, 619],
                puppy: { pose: Mail.DRAWN.sits, x: 682, up: 1, offers: true }, beat: "" },
                { asked: 3, letters: 3, drawn: 3, side: 1, at: [614, 619, 624],
                    puppy: { pose: "puppyOffering", x: 674, up: 1, offers: false },
                    beat: "sits" }]);
        expect("and nothing where she's nowhere",
            Letters.said(Mail.bare(), null, 2),
            { asked: 2, letters: 0, drawn: 0, side: 0, at: [], puppy: null, beat: "" });
        expect("it stays as it is while nothing changes: he's sat as he should be",
            [Ledge.plan(waiting.done, 3, true).steps, Ledge.plan(sat3, 3, false).steps], [[], []]);
        const straight = Ledge.plan(Mail.bare(), 3, true);
        expect("coming to somebody waiting, he has that letter in his jaws already as he comes in",
            [Ledge.beats(straight), straight.done.lie, straight.done.offers],
            [["comes", "hails", "unloads", "sweeps", "sits", "offers"], [14, 19], true]);
        const coming = Ledge.drawn(straight).filter(on => on.beat === "comes");
        const dipped = on => /(AOn|COn)$/.test(on.stands.puppy.pose);
        expect("on his way in his bag is on and the letter at his mouth, a row lower as he dips",
            [coming.every(on => Mail.DRAWN.bears.includes(on.stands.puppy.pose)
                && on.stands.bag === null && on.stands.held.x === on.stands.puppy.x - Mail.JAWS
                && on.stands.held.y === (dipped(on) ? Mail.DIPS : Mail.CARRIED)),
                coming.some(dipped), coming[0].stands.puppy.x, coming[coming.length - 1].stands],
            [true, true, 139, Object.assign(Mail.bare(), { side: 1, held: Mail.jaws(44, Mail.CARRIED),
                puppy: { pose: Mail.DRAWN.bears[Trots.STOOD], x: 44, faces: -1, set: "afoot", lifted: 0,
                    past: 0 } })]);
        const shrugs = Ledge.drawn(Ledge.plan(Mail.bare(), 1, true))
            .filter(on => on.beat === "unloads");
        expect("he shrugs the bag off behind him where it lies, the letter in his jaws throughout",
            [Ledge.posed(shrugs).join().replace(/puppy/g, ""), shrugs.map(on => on.stands.bag),
                shrugs.map(on => [on.stands.puppy.x, on.stands.held.x, on.stands.held.y].join())],
            ["BearingSquatting,BearingSittingDown,BearingSat,UnslingingSettling,"
                + "UnslingingSquatting,UnslingingB,CarryingB", [null, null, null, null, null, null, 51],
                ["44,31,-3", "44,30,-1", "44,29,-2", "44,30,-1", "44,31,-3", "44,31,-3", "44,31,-3"]]);
        // Where he stops, his tail goes on a drawing, never a dead halt,
        // and that's when she looks over at him.
        const hailed = Ledge.drawn(straight).filter(on => on.beat === "hails");
        expect("stopped at the bag's place his tail follows through, a quarter of a second in all",
            [Ledge.posed(hailed), hailed.map(on => Math.round(on.ms / Trots.TICK)),
                Ledge.posed(Ledge.drawn(Ledge.plan(Mail.bare(), 1, false))
                    .filter(on => on.beat === "hails"))],
            [[Mail.DRAWN.halts.both, Mail.DRAWN.bears[Trots.STOOD]], [8, 8],
                [Mail.DRAWN.halts.bag, Mail.DRAWN.posts[Trots.STOOD]]]);
        // His bag down, a forepaw sweeps the rest out of it, drawn back
        // as they start under the lip and reached as they go, and it's on
        // them until the last lies still: he flicked them out and they
        // slid on by themselves as he turned to go and sit (Joel,
        // 2026-12-14: "I want them to be brought in").
        const shown = Ledge.drawn(straight);
        const spilt = shown.filter(on => on.stands.shut !== null);
        const swept = shown.filter(on => on.beat === "sweeps");
        const after = shown.slice(shown.lastIndexOf(swept[swept.length - 1]));
        expect("his bag down, a forepaw sweeps the rest out of it, on them until they lie still",
            [spilt.every(on => on.stands.held !== null && on.stands.bag === Letters.BAG
                && Mail.DRAWN.sweeps.includes(on.stands.puppy.pose)), spilt[0].stands.lie,
                Array.from(new Set(Ledge.posed(swept))), spilt[0].stands.puppy.pose,
                after.every(on => String(on.stands.lie) === "14,19")],
            [true, [47, 47], Mail.DRAWN.sweeps.slice().reverse(), Mail.DRAWN.sweeps[1], true]);
        const offered = showing => showing.steps.slice(0, showing.steps.findIndex(step =>
            step.stands.offers)).reduce((ms, step) => ms + step.ms, 0) - showing.steps[0].ms;
        expect("once he's in, it's held out inside 2.7 seconds, however many more are in his bag: "
            + "the sweep is all they add, as long as their way out",
            [offered(straight) < 2700, straight.steps[0].beat, Math.round((offered(straight)
                - offered(Ledge.plan(Mail.bare(), 1, true))) / Trots.TICK),
                Math.round(swept.reduce((ms, on) => ms + on.ms, 0) / Trots.TICK)],
            [true, "comes", 18, 18]);
        // The corner's line is no end to come by: he comes by her other
        // side and turns to her at the bag's place through a step, his
        // trot whole into the turn, square on to him a moment, the
        // letter laid over him as he turns with one alone.
        const round = Posts.shows(Mail.bare(), Ledge.want(3, true),
            { slowdown: 1, ends: 140, back: 300, closed: { ends: true, back: false } });
        const about = Ledge.drawn(round).filter(on => on.beat === "turns");
        expect("come by her other side, he turns to her with his bag on and the letter in his jaws",
            [Ledge.beats(round), round.done.lie, round.done.offers,
                Ledge.drawn(round).every(on => on.stands.held !== null), Ledge.posed(about),
                about.map(on => [on.stands.puppy.x, on.stands.puppy.faces, on.stands.held])],
            [["comes", "turns", "hails", "unloads", "sweeps", "sits", "offers"], [14, 19], true,
                true,
                [`${Mail.DRAWN.veers.both}>`, `${Mail.DRAWN.bearsAbout}>`, Mail.DRAWN.veers.both],
                [[40, 1, Mail.jaws(40, Mail.CARRIED, 1)], [42, 1, Mail.fronts(42)],
                    [43, -1, Mail.jaws(43, Mail.CARRIED)]]]);
        // Far off he gallops with both, the letter going with his head: a
        // row up launched (A), a row down landed (C).
        const rows = { A: Mail.CARRIED - 1, B: Mail.CARRIED, C: Mail.DIPS, D: Mail.CARRIED };
        const rushing = Ledge.drawn(Posts.shows(Mail.bare(), Ledge.want(1, true),
            { slowdown: 1, ends: 700, back: 300 })).filter(on =>
            Mail.DRAWN.rushes.includes(on.stands.puppy.pose));
        expect("far off he gallops with the letter in his jaws too, up and down with his head",
            [rushing.length > 8, rushing.every(on => on.stands.held.x === on.stands.puppy.x
                - Mail.JAWS && on.stands.held.y === rows[on.stands.puppy.pose.slice(-1)])],
            [true, true]);
        // One more as he sits holding one out: it slid out of the bag by
        // itself while he wagged at his seat, 25 pixels off. He fetches
        // it: up, to his bag with the letter in his jaws, a sweep of his
        // forepaw, and back to his seat at his own pace.
        const joined = Ledge.plan(waiting.done, 4, true);
        const trip = Ledge.drawn(joined);
        const sliding = trip.filter(on => on.stands.shut === Letters.LIP);
        expect("one more as he holds one out: he goes to his bag with it in his jaws, sweeps the "
            + "new one out and walks back to hold it out again",
            [Ledge.beats(joined), trip.every(on => on.stands.held !== null),
                sliding[0].stands.lie, sliding.every(on => on.beat === "sweeps"
                    && on.stands.puppy.x === Mail.OVER),
                trip.filter(on => on.beat !== "sweeps").every(on =>
                    ["14,19", "14,19,24"].includes(String(on.stands.lie))), joined.done.lie,
                joined.done.shut, joined.done.offers,
                Ledge.plan(Ledge.plan(waiting.done, 2, true).done, 3, true).done.lie],
            [["unpacks", "sweeps", "sits", "offers"], true, [14, 19, 47], true, true,
                [14, 19, 24], null, true, [14, 19]]);
        // Stood at his bag he may stop, so what else came on his way
        // there goes out under the same sweep, never a second trip; and
        // sat again he fetches no more for a while, so a burst of letters
        // is one trip (her screen keeps the time, margin-cat-ledge-view.qml).
        const rests = joined.steps.filter(step => step.rest).map(step => step.stands.puppy);
        const stopped = Posts.cut(joined, 0);
        const both = Posts.shows(stopped.done, Ledge.want(5, true), Ledge.pace);
        expect("more come on his way to his bag: one sweep takes them all out, and he may "
            + "fetch again only from his seat",
            [rests.map(puppy => [puppy.x, puppy.set]), Ledge.beats(both), both.done.lie,
                [[waiting.done, 4, true], [waiting.done, 3, true], [sat3, 4, false],
                    [stopped.done, 5, true]].map(([from, count, waited]) =>
                    Posts.fetches(from, Ledge.want(count, waited))), Posts.FETCHES],
            [[[Mail.OVER, "afoot"], [Letters.SEAT + 8, "offering"]],
                ["sweeps", "sits", "offers"], [14, 19, 24, 29], [true, false, false, false],
                10000]);
        // What he does at rest, sat or holding one out, margin-cat-rests.qml holds.
    }

    // A letter read or answered is gone at once and the pile closes up
    // (ruling 5); with none left he takes his bag and goes.
    function answers(expect) {
        const held = Ledge.plan(Mail.bare(), 3, true).done;
        const answered = Ledge.plan(held, 2, false);
        expect("answered, the letter he held out goes back in his bag, and he sits at ease",
            [Ledge.beats(answered), answered.done.lie, answered.done.held, answered.done.puppy.set],
            [["tucks", "sits", "wags", "looks"], [14, 19], null, "sat"]);
        const read = Ledge.plan(answered.done, 1, false);
        const closing = Ledge.drawn(read);
        expect("one read from the pile is gone at once, and one gesture closes it to her side",
            [closing[0].stands.lie, Array.from(new Set(closing.filter(on => on.beat === "nudges")
                .map(on => on.stands.lie[0]))), read.done.lie], [[19], [19, 17, 15, 14], [14]]);
        const kept = Ledge.plan(Ledge.plan(Mail.bare(), 4, true).done, 2, true);
        expect("with a letter in his jaws the pile waits to close until they're free",
            [kept.steps, kept.done.lie, kept.done.offers,
                Ledge.plan(kept.done, 1, false).done.lie], [[], [24], true, [14]]);
        // Two he's dealt with go and two more come, five times over, a
        // letter in his jaws all the while, as when his sessions start
        // again together: laid under a pile that hadn't closed up, each
        // coming lay a letter's sliver further out, and the fifth threw.
        const comings = [];
        let pile = kept.done;
        for (let round = 0; round < 5; round += 1) {
            const more = Ledge.plan(pile, 4, true);
            comings.push(Ledge.drawn(more).map(on => on.stands.lie));
            pile = Ledge.plan(more.done, 2, true).done;
        }
        const slides = comings[4].filter(lie => lie.length === 3 && lie[2] > 24);
        expect("more come as he holds one out: the pile closes up as they do, all sliding "
            + "together two pixels a frame, and lies where it did however often",
            [comings.map(lies => lies[lies.length - 1]), slides[0], slides.length,
                slides.every((lie, at) => at === 0 || lie.every((place, nth) =>
                    slides[at - 1][nth] - place <= 2))],
            [Array(5).fill([14, 19, 24]), [22, 47, 47], 12, true]);
        const last = Ledge.plan(read.done, 0, false);
        expect("his last dealt with, the letter is gone and he takes his bag and trots out",
            [Ledge.beats(last), Ledge.drawn(last)[0].stands.lie, last.done],
            [["loads", "turns", "goes"], [], Mail.bare()]);
        const lastHeld = Ledge.plan(Ledge.plan(Mail.bare(), 1, true).done, 0, false);
        expect("and the one in his jaws goes back in the bag first",
            [Ledge.beats(lastHeld), lastHeld.done],
            [["tucks", "loads", "turns", "goes"], Mail.bare()]);
    }

    // The ledge lies where she sits, and goes as she leaves her seat.
    function seats(expect) {
        const home = { x: 388, y: 0 };
        const doing = more => Object.assign({ home, place: home, sitting: true, departing: false,
            moving: false, held: false, landed: false, riding: false }, more ?? {});
        expect("the ledge is laid beside her once she sits at her seat",
            [Letters.holds(null, doing()), Letters.holds(null, doing({ sitting: false })),
                Letters.holds(null, doing({ place: { x: 300, y: 0 } }))], [home, null, null]);
        expect("with no edge to stand on it's gone with her",
            [Letters.holds(home, doing({ home: null })),
                Letters.holds(home, doing({ place: null }))],
            [null, null]);
        expect("a place that's null is nowhere, so no place is there and none is it: the "
            + "puppy running after her as her seat goes is told so, with no error",
            [Letters.there(home, { x: 388.4, y: 0 }), Letters.there(home, null),
                Letters.there(null, home), Letters.there(null, null)],
            [true, false, false, false]);
        // Her workspace empty, she sits on the floor of a screen 800 high,
        // where something for him is for him still (Joel, 2026-12-14: "i need
        // to have some indication that something needs me").
        const floor = { x: 484, y: 768 };
        const empty = more => Object.assign({ emptied: true, still: true, height: 800, tall: 32 },
            more ?? {});
        expect("on the screen's floor, with no window open, it lies beside her there",
            [Letters.floor(floor, empty()), Letters.floor(floor, empty({ emptied: false })),
                Letters.floor(floor, empty({ still: false })),
                Letters.floor({ x: 484, y: 300 }, empty()), Letters.floor(null, empty())],
            [floor, null, null, null, null]);
        const low = Letters.laid(Ledge.sat({ seat: floor, column: null, count: 2 }));
        expect("there the whole floor is its top, the puppy coming from the screen's own edge",
            [low.y, low.side, low.ends, low.top], [768, 1, 500, { from: 0, to: 1000 }]);
        expect("walking to another window, moved, held, let go or carried by a scroll, it goes",
            ["departing", "moving", "held", "landed", "riding"].map(what =>
                Letters.holds(home, doing({ [what]: true, sitting: false }))),
            [null, null, null, null, null]);
        expect("he packs and trots off only where the top he's on stays put",
            [Letters.grounded(doing({ departing: true })), Letters.grounded(doing({ held: true })),
                Letters.grounded(doing({ moving: true })),
                Letters.grounded(doing({ riding: true })), Letters.grounded(doing({ home: null })),
                Letters.grounded(doing({ place: null }))],
            [true, true, false, false, false, false]);
        const walked = [388, 392, 392, 380].map(x => ({ place: { x, y: 0 } }));
        const trail = walked.reduce((all, now) =>
            all.concat([Letters.trails(all[all.length - 1], now)]), [{ x: 388, way: 0 }]);
        expect("her way across the screen is read from where she's been, none as niri moves her",
            [trail.map(at => at.way), Letters.trails({ x: 388, way: 1 }, doing({ moving: true })),
                Letters.trails({ x: 388, way: 1 }, doing({ place: null })),
                Letters.trails({ x: null, way: 0 }, walked[1])],
            [[0, 0, 1, 1, -1], { x: 388, way: 0 }, { x: null, way: 0 }, { x: 392, way: 0 }]);
        // niri scrolls the strip 233 with her sat on her window: her seat's
        // tile is said moved, and a report later her ride, her place set
        // to her seat at once (Joel, 2026-12-16 06:19Z: "staying fixed on
        // the window it is perched on, same with the dog & mail &etc").
        const along = { x: 621, y: 0 };
        const aboard = doing({ home: along, place: along, riding: true });
        const carried = Letters.reads(aboard, home, home);
        const relaid = Letters.lays({ laid: home, drawn: home, up: true }, carried);
        expect("riding her window sat at her seat, the row beside her: it goes with her whole",
            [carried.riding, relaid, Letters.grounded(carried),
                Letters.trails({ x: 388, way: -1 }, carried)],
            [false, { laid: along, drawn: along, here: true }, true, { x: 621, way: -1 }]);
        // Her window part off the glass by then, her seat on it is the
        // middle of what's seen and not where she rode to (a real niri,
        // 2026-12-17: the row went bare for it): the row goes where she does.
        const cut = Letters.reads(doing({ home: { x: 500, y: 0 }, place: along, riding: true }),
            home, home);
        expect("riding to where her seat on a window cut by the glass isn't: the row goes with her",
            [cut.riding, cut.home, Letters.lays({ laid: home, drawn: home, up: true }, cut)],
            [false, along, { laid: along, drawn: along, here: true }]);
        expect("a ride that finds the row elsewhere, or her off the row's line, is the ground gone",
            [Letters.reads(aboard, null, home).riding, Letters.reads(aboard, home, along).riding,
                Letters.reads(doing({ place: { x: 621, y: 9 }, riding: true }), home, home).riding],
            [true, true, true]);
        expect("her seat unsaid, or moved under her and her ride not yet said, is unsettled",
            [Letters.unsettled(null, doing()), Letters.unsettled(along, doing()),
                Letters.unsettled(along, aboard), Letters.unsettled(home, doing()),
                Letters.unsettled(along, doing({ sitting: false })),
                Letters.unsettled(null, aboard)],
            [true, true, false, false, false, false]);
        const top = Letters.laid(Ledge.sat({ count: 2 }));
        const walks = x => doing({ place: { x, y: 0 }, sitting: false, departing: true });
        expect("he sets off only once she's off his top: past an end, off its line, sat elsewhere",
            [Letters.off(top, walks(700), 32), Letters.off(top, walks(990), 32),
                Letters.off(top, walks(-20), 32),
                Letters.off(top, doing({ place: { x: 700, y: -9 }, sitting: false }), 32),
                Letters.off(top, doing({ home: { x: 700, y: 0 }, place: { x: 700, y: 0 } }), 32),
                Letters.off(top, doing({ place: null }), 32)],
            [false, true, true, true, true, true]);
        const went = (was, now, way) => Letters.went(was, top, now, { wide: 32, way });
        const risen = doing({ place: { x: 700, y: -9 }, sitting: false });
        const sitting = doing({ home: { x: 700, y: 0 }, place: { x: 700, y: 0 } });
        expect("the end she left by is said once she's off his top and her way is known, and kept",
            [went(null, walks(700), 1), went(null, walks(990), 1), went(null, risen, 0),
                went(null, sitting, 0), went(-1, walks(990), 1)], [null, 1, null, 0, -1]);
        const moved = { x: 500, y: 0 };
        expect("her seat moved under her, it goes till she sits there",
            [Letters.holds(home, doing({ home: moved, sitting: false })),
                Letters.holds(null, doing({ home: moved, place: moved }))], [null, moved]);
        const up = { laid: home, drawn: home, up: true };
        expect("she walks to another window: it's drawn where it lay while he packs up",
            Letters.lays(up, doing({ departing: true, sitting: false })),
            { laid: null, drawn: home, here: false });
        expect("drawn where she sat before, the ledge keeps the column it lay on, not her new one",
            [Letters.bears(home, home, "hers", "kept"), Letters.bears(home, moved, "hers", "kept"),
                Letters.bears(home, null, "hers", "kept")], ["hers", "kept", "kept"]);
        expect("he's still packing as she sits, so it waits to be laid by her, that turn and on",
            [null, moved].map(laid => Letters.lays({ laid, drawn: home, up: true },
                doing({ home: moved, place: moved }))),
            [null, moved].map(() => ({ laid: moved, drawn: home, here: false })));
        expect("and it's laid beside her new seat once he has gone from the old",
            Letters.lays({ laid: moved, drawn: home, up: false },
                doing({ home: moved, place: moved })), { laid: moved, drawn: moved, here: true });
        expect("her window dragged with her on it, it goes with her at once",
            Letters.lays(up, doing({ home: moved, place: moved })),
            { laid: moved, drawn: moved, here: true });
        // Her workspace slid off under the row, by a key or held between
        // two under his fingers (Joel, 2026-12-16: "same with the dog &
        // mail &etc").
        const rest = { on: false, moved: false };
        const slide = [doing({ sliding: true }),
            doing({ sliding: true, moving: true, sitting: false }), doing({ sliding: true }),
            doing()];
        const rode = slide.reduce((all, now) =>
            all.concat([Letters.rides(all[all.length - 1], now)]), [rest]);
        expect("the ground sliding under it, the row is held as it lay; a move seen then is kept",
            rode, [rest, { on: true, moved: false }, { on: true, moved: true },
                { on: true, moved: true }, rest]);
        const after = Letters.slid({ on: true, moved: true }, doing());
        expect("a move's slide done, it's gone at once, though she sits next where she sat last",
            [Letters.lays(up, after), Letters.grounded(after)],
            [{ laid: null, drawn: home, here: false }, false]);
        expect("a swipe let go back where it began is no move: the row goes on as it lay",
            Letters.lays(up, Letters.slid({ on: true, moved: false }, doing())),
            { laid: home, drawn: home, here: true });
        // Her screen says the slide over while she still reads as moving.
        const back = Letters.slid({ on: true, moved: true },
            doing({ back: true, moving: true, departing: true }));
        expect("moved and back before the slide was done, the row that rode home goes on as it lay",
            [Letters.lays(up, back), Letters.grounded(back), back.departing],
            [{ laid: home, drawn: home, here: true }, true, false]);
    }

    // Play stays whole (Joel, 2026-12-14: "i don't want to disable the
    // animals playing"): the ledge keeps its place whatever she does from
    // her seat, and there is one puppy.
    function plays(expect) {
        const home = { x: 388, y: 0 };
        const playing = { home, place: { x: 340, y: -2 }, sitting: false, departing: false,
            moving: false, held: false, landed: false, riding: false };
        expect("her plays go on beside it: a hop, her yarn, a wander and back leave it lying",
            [Letters.holds(home, playing),
                Letters.holds(home, Object.assign({}, playing, { sitting: true }))], [home, home]);
        expect("so the puppy sat by his bag keeps his place whatever she does",
            Letters.lays({ laid: home, drawn: home, up: true }, playing),
            { laid: home, drawn: home, here: true });
        // Every scene of a minute away, drawn over a spread of chances.
        const visits = withMail => {
            const names = new Set();
            let state = 20261214;
            const draw = () => {
                state = (state * 1103515245 + 12345) % 2147483648;
                return state / 2147483648;
            };
            for (let i = 0; i < 4000; i++)
                names.add(Plays.scene("idle", draw, "",
                    { restsIn: Plays.restsLeft({}, 0, withMail) }).name);
            return names.has("puppy");
        };
        expect("the puppy's visit at play waits while he's by his mail, since there is one puppy",
            [visits(true), visits(false), Plays.restsLeft({ puppy: 5000, yarn: 9000 }, 1000, true),
                Plays.restsLeft({ yarn: 9000 }, 1000, false)],
            [false, true, { puppy: 4000, yarn: 8000 }, { yarn: 8000 }]);
    }
}

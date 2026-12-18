// The margin's puppy with its mailbag on, along the cat's window top (Joel,
// 2026-12-15: "i also think he should have like a mailbag and follow after
// the kitty when I move windows and shit like that"): its way in over an
// end of her top and out over one, never out of bare desktop at her
// window's corner (bounds(), drops()), its walk to her along the
// top where her seat only moved along it, the turn it makes with the bag
// on, and the bag set down and taken up, or shrugged off with a letter in
// its jaws. MarginCatPosts.js plans its round with these, each adding its
// drawings to a script (Mail.script). Imported as Rounds.
.pragma library
.import "MarginCatLetters.js" as Letters
.import "MarginCatMail.js" as Mail
.import "MarginCatRests.js" as Rests
.import "MarginCatTrots.js" as Trots

// The longest its way in or out by the end on her other side may take, in
// ms at the theme's pace, raised with Comes.LONGEST: any longer, it takes
// the end on the pile's side, which the ledge is laid to keep near.
const LONGEST = 6000;

// Letters going into the bag, a drawing at a time: where each of `lie`
// that's still out begins, the top one first, down to none. The outermost
// goes first and each after it only once the one before has met the lip,
// two pixels a drawing, so they read as letters going into a bag one
// after another and not as a block slid along the ground.
function stows(lie) {
    const out = lie.slice();
    const drawings = [];
    let first = out.length - 1;
    while (out.length > 0) {
        for (let at = first; at < out.length; at += 1) {
            out[at] = Math.min(out[at] + Mail.PUSH, Letters.UNDER);
        }
        while (out.length > 0 && out[out.length - 1] >= Letters.UNDER) {
            out.pop();
        }
        if (first >= out.length) {
            first = out.length - 1;
        } else if (first > 0 && out[first] >= Letters.MEETS) {
            first -= 1;
        }
        drawings.push(out.slice());
    }
    return drawings;
}

// Letters slide under the bag's lip or out from under it, the pile as it
// lies in each of `drawings`, and the puppy is seen to do it: its head
// goes down to the bag's mouth (Mail.bows) and stays down there from the
// first of them to the last, each passing under its nose.
function slides(to, drawings, beat) {
    Mail.bows(to, beat, beat);
    drawings.forEach((lie, at) => {
        Mail.show(to, Mail.HELD.slides, beat,
            { lie, shut: at < drawings.length - 1 ? Letters.LIP : null });
    });
}

// It brings `more` letters out of the bag to lie under the pile's outer
// edge, or at her side where none lies: tugged out from under the lip
// (Mail.tugs), one behind another as they'll lie, no further than the
// last is clear of the lip, where its jaws would only set them down
// again; then it sinks back off them into its crouch and shoves them
// home together, its nose on the last, until a sliver of each shows
// (Joel, 2026-12-14: "with new ones getting pushed by the puppy below
// other ones"). None goes further by itself than out from under the lip
// (Joel, 2026-12-16: "natural flow of what it does"). Come after her with
// a pile he has seen, it shoves them home in the `one` shove.
function brings(to, more, one) {
    const lain = to.now.lie;
    const home = lain.length > 0 ? lain[lain.length - 1] + Letters.FAN : Letters.FIRST;
    const stops = Letters.MEETS - (more - 1) * Letters.FAN;
    const fanned = first => Array.from({ length: more }, (_, under) => first + under * Letters.FAN)
        .filter(out => out < Letters.UNDER);
    const piles = [];
    for (let out = Letters.UNDER; out > stops;) {
        out = Math.max(stops, out - Mail.PUSH);
        piles.push(lain.concat(fanned(out)));
    }
    Mail.tugs(to, piles, "unpacks");
    Mail.show(to, Mail.HELD.slides, "unpacks", { shut: null });
    Mail.crouches(to, "crouches", Mail.REACHES - Mail.PUSH - Mail.JAWS);
    Mail.pushes(to, one ? [stops - home] : Mail.shoved(stops - home), lain.length);
}

// How near the screen's edge an end of her top must be for it to bound
// over the gap between, one and a half of its own widths, and how high
// its bound lifts it at the middle, a quarter of its height. How long
// its drop from over the screen's top takes, in ms: FALLS.each for a
// fall of its own height and by the root of the height past that, as a
// thing dropped falls, and never over FALLS.most, so a long fall is a
// fast one; and how far from the bag's place it lands at the most, two
// of its widths, so it trots to her from where it lands and a drop never
// makes its coming a long one. And the frames its landing, the wag it
// settles with and its gather to spring are each held.
const LEAPS = 1.5 * Letters.SQUARE;
const ARC = Letters.SQUARE / 4;
const FALLS = { each: 150, most: 600 };
const LANDS = 2 * Letters.SQUARE;
// How fast its bound goes at the least, in pixels a frame, so it doesn't
// hang over the gap: a body in the air isn't beside the pile, and the two
// pixels a frame nothing passes there don't hold it, as they don't hold
// its drop.
const BOUNDS = 3;
const AIRS = { lands: 7, settles: 8, gathers: 7 };

// The drawings of its drop and its spring, with its bag on or with a
// letter in its jaws too: falling with its legs out and then with them
// down for the ground, landed in a squash, gathered and sprung, and the
// wag it settles with, and wound up before a run (`winds`); and with a
// letter, how many rows off its ground
// the letter's top edge is in each (`jaws`), as glyphs.nix says of them:
// two rows up as it falls legs out, three as its legs come down, on the
// ground as it lands, six as it springs.
const ALOFT = {
    bag: { drops: ["puppyPostingDroppingA", "puppyPostingDroppingB"],
        lands: "puppyPostingLanding", gathers: "puppyPostingSquatting",
        springs: "puppyPostingSpringing", settles: Mail.DRAWN.halts.bag, jaws: {},
        winds: "puppyPostingGathering" },
    both: { drops: ["puppyBearingDroppingA", "puppyBearingDroppingB"],
        lands: "puppyBearingLanding", gathers: "puppyBearingSquatting",
        springs: "puppyBearingSpringing", settles: Mail.DRAWN.halts.both,
        jaws: { drops: [-2, -3], lands: 0, gathers: Mail.CARRIED, springs: -6 },
        winds: "puppyBearingGathering" }
};

// One step of its way as Trots.way gives them, held `frames`, as it's
// `on` it: in its `pose` at `x`, `facing` so, `y` up off her ground
// where it's in the air, a letter's top edge `jaws` rows off its ground
// where the drawing has it its own way.
function held(to, frames, on) {
    return Object.assign({ ms: frames * Trots.TICK * to.slow, y: 0 }, on);
}

// How far it falls from over the screen's top, its drawing whole above
// it, to her ground, and how many frames that takes it.
function falls(to) {
    const fall = to.screen.top;
    const ms = Math.min(FALLS.most, FALLS.each * Math.sqrt(fall / Letters.SQUARE));
    return { fall, frames: Math.max(2, Math.round(ms / Trots.TICK)) };
}

// It drops in `at` its { x, facing } from over the screen's top,
// gathering speed all the way down, a frame a step: legs out, then down
// for the ground; it lands in a squash and, where it `trots` on from
// there, is up out of it onto its feet as it sets off, so it never
// stops dead and wags at nobody: its wag is its hail beside her.
function drops(to, at, bears, trots) {
    const drawn = bears ? ALOFT.both : ALOFT.bag;
    const { fall, frames } = falls(to);
    const steps = Array.from({ length: frames }, (_, frame) => {
        const share = (frame + 0.5) / frames;
        const part = frame < Math.round(0.6 * frames) ? 0 : 1;
        return held(to, 1, Object.assign({ pose: drawn.drops[part],
            y: Math.round(fall * (1 - share * share)), jaws: drawn.jaws.drops?.[part] }, at));
    });
    steps.push(held(to, Rests.spread(to, AIRS.lands, 1),
        Object.assign({ pose: drawn.lands, jaws: drawn.jaws.lands }, at)));
    const settle = held(to, AIRS.settles,
        Object.assign({ pose: gaited(bears).gait[Trots.STOOD] }, at));
    return trots ? steps.concat([settle]) : steps;
}

// It springs out `at` its { x, facing }, the drop backwards: a gather,
// then up in the one drawing, fastest as it leaves the ground, till it's
// whole over the screen's top; never a fade.
function springs(to, at, bears) {
    const drawn = bears ? ALOFT.both : ALOFT.bag;
    const { fall, frames } = falls(to);
    const gather = held(to, AIRS.gathers,
        Object.assign({ pose: drawn.gathers, jaws: drawn.jaws.gathers }, at));
    return [gather].concat(Array.from({ length: frames }, (_, frame) => {
        const left = 1 - (frame + 0.5) / frames;
        return held(to, 1, Object.assign({ pose: drawn.springs,
            y: Math.round(fall * (1 - left * left)), jaws: drawn.jaws.springs }, at));
    }));
}

// It bounds over the gap between the screen's edge and an `end` of her
// top, on its way in to `near`, where it's `paced` to stop, or out from
// it: begun whole past the
// screen's edge, in its gallop's one drawing stretched out for as long as
// its middle is past her top's end, lifted in an arc over the gap, at
// the pace its way has there and never under BOUNDS a frame, so it
// doesn't hang. No drawing is skipped either side of it: galloping, it
// stays in the air until the gallop's own count comes to its landing on
// its forelegs, and takes off where that count last pushed off; trotting
// there, it comes down through the gallop's landing and gather into its
// trot, and gathers and pushes off out of it.
function bounds(to, end, near, paced) {
    const inward = paced.stops;
    const land = end.past - (end.out * Letters.SQUARE) / 2;
    const over = end.gap + Letters.SQUARE / 2;
    // Its gait is the one for the whole way from the screen's edge, so
    // the bound makes it no ambler than the trot from behind an end was.
    const whole = Math.abs(land - near) + over;
    const gait = Object.assign({}, paced,
        { over: Math.max(0, Math.min(whole, Trots.FAR) - Trots.NEAR - Trots.EASE) });
    const run = inward ? Trots.way(land, near, gait) : Trots.way(near, land, gait);
    const [pushes, flies, lights, gathers] = paced.gallops;
    const last = run.length - 1;
    const edge = inward ? run[0].x - land : land - (run[last - 1]?.x ?? near);
    const pace = Math.max(BOUNDS, Math.abs(edge));
    const air = Array.from({ length: Math.ceil(over / pace) }, (_, at) => {
        const gone = Math.min(over, (at + 1) * pace);
        return held(to, 1, { pose: flies, x: land + end.out * (inward ? over - gone : gone),
            facing: inward ? -end.out : end.out });
    });
    const posed = (steps, pose) => steps.map(step => Object.assign({}, step, { pose }));
    const gallops = step => paced.gallops.concat(paced.canters).indexOf(step.pose) >= 0;
    const turn = Math.min(Trots.TURNS, Math.floor(run.length / 2));
    let flown = [];
    let ground = [];
    if (inward) {
        const lit = gallops(run[0]) ? run.findIndex(step => step.pose === lights) : -1;
        ground = lit >= 0 ? run.slice(lit) : posed(run.slice(0, turn), lights)
            .concat(posed(run.slice(turn, 2 * turn), gathers), run.slice(2 * turn));
        flown = air.concat(posed(run.slice(0, Math.max(lit, 0)), flies));
    } else {
        let off = run[last].pose === pushes ? run.length : -1;
        for (let at = last; at > 0 && off < 0 && gallops(run[last]); at -= 1) {
            off = run[at].pose === flies && run[at - 1].pose === pushes ? at : -1;
        }
        ground = off >= 0 ? run.slice(0, off) : run.slice(0, last + 1 - 2 * turn).concat(
            posed(run.slice(last + 1 - 2 * turn, last + 1 - turn), gathers),
            posed(run.slice(last + 1 - turn), pushes));
        flown = posed(off >= 0 ? run.slice(off) : [], flies).concat(air);
    }
    const arced = flown.map((step, at) => {
        const share = (at + 1) / (flown.length + 1);
        return Object.assign({}, step, { y: Math.round(4 * ARC * share * (1 - share)) });
    });
    return inward ? arced.concat(ground) : ground.concat(arced);
}

// An end of her top as it comes and goes by it, on the pile's side (`out`
// 1) or her other (-1): where its drawing begins whole `past` it, and the
// `gap` from there to the screen's edge; none where her top ends short of
// the bag's place, since it's past the end and unseen there already.
function ended(to, out) {
    const hid = out > 0 && to.ends <= Mail.OVER;
    return {
        out,
        past: out > 0 ? Math.max(to.ends, Mail.OVER) : -to.back - Letters.SQUARE,
        gap: hid ? 0 : (out > 0 ? to.screen?.ends : to.screen?.back) ?? 0
    };
}

// Its way by an `end` of her top (ended()), `inward` to the bag's place
// or out from it, as { steps, past }: the steps, and the end it's drawn
// past on them, to the screen's edge, or 0. Nothing comes out of bare
// desktop at her window's corner or goes into it (Joel, 2026-12-15: "i
// hate how he just appears when the kitty picks a spot"). It comes along
// her top wherever that reaches the screen's edge and from above where
// it doesn't: where her top goes to the edge it's in from behind that;
// where it ends within LEAPS of the edge it bounds over the gap
// (bounds()), if there's ground past its landing to slow on; and
// anywhere else it drops in from over the screen's top, its drawing
// whole inside her top, beside the end or no further than LANDS from
// the bag's place, and on her other side clear of her, and springs out
// there (drops(), springs()). By the pile's end it runs wherever that's
// further than its trot's two ends (twice Trots.HURRIES): in at its
// gallop with no stand, down to her pace for the last of its way, and
// out from its stand into its gallop, as it hurries after her, so the
// widest top on his glass is two and a half seconds either way, where
// its trot took near four and a way over 2.88 s was a drop (Joel,
// 2026-12-16 19:24Z: "the puppy is not racing across the screen, he
// jumps up and down from the top"). By her other end it trots, as ever,
// since it passes her there. With
// nothing said of the screen it trots, as ever. Come facing away from
// her to the bag's place, its trot ends short of it by the turn that
// carries it there; and turned from her there to go, it's at its trot
// from the turn (Mail.TURNED).
function passes(to, end, inward, bears) {
    const away = inward ? end.out < 0 : end.out > 0 && end.past > Mail.OVER;
    const turned = !inward && away && to.now.puppy?.faces < 0;
    const rounds = inward && away;
    const near = Mail.OVER - (away ? Mail.TURNS + (turned ? Mail.TURNED.away[2] : 0)
        + (rounds ? Mail.TURNED.round[2] : 0) : 0);
    const runs = end.out > 0 && end.past - near > 2 * Trots.HURRIES;
    const paced = Object.assign(gaited(bears, to),
        inward ? { settles: true } : { sets: stands(bears).sets },
        { stops: inward, slowdown: to.slow, turned, rounds },
        runs ? { trails: { from: Trots.HURRIES, pace: (to.glass ?? 1) * Trots.STEP } } : {});
    const land = end.past - (end.out * Letters.SQUARE) / 2;
    const leaps = end.gap > 0 && end.gap <= LEAPS
        && end.out * (land - near) >= Trots.NEAR + Trots.EASE;
    const trots = () => (inward ? Trots.way(end.past, near, paced)
        : Trots.way(near, end.past, paced));
    const along = leaps ? bounds(to, end, near, paced) : trots();
    if (leaps || end.gap <= 0 || (to.screen?.top ?? 0) <= 0) {
        return { steps: along, past: leaps ? end.out : 0 };
    }
    const inside = end.past - end.out * Letters.SQUARE;
    // Turned from her to go, with no room for a trot to where it would
    // spring from, it springs from where its turn leaves it: it crept
    // those pixels, one a drawing, between its turn and its squat.
    const reach = Math.max(Math.min(inside, Mail.OVER + LANDS), Mail.OVER);
    const spot = end.out > 0 ? (turned && reach - near < Trots.NEAR / 2 ? near : reach)
        : Math.max(inside, near - LANDS - Letters.SQUARE);
    const steady = Object.assign({}, paced, { starts: true, stops: true });
    const trot = inward ? Trots.way(spot, near, steady) : Trots.way(near, spot, steady);
    return { past: 0, steps: inward
        ? drops(to, { x: spot, facing: -end.out }, bears, trot.length > 0).concat(trot)
        : trot.concat(springs(to, { x: spot, facing: end.out }, bears)) };
}

// Its way between the bag's place and an end of her top, `inward` from
// the end or out to it (passes()): with `along` over none the end on the
// pile's side, where her top ends short of the bag's place no way at
// all; else the end on her other side, where that way is no longer than
// LONGEST. An end that's `closed`, the corner's clear line and no end of
// her top (Letters.laid), it never goes by, however long the other way.
// It goes in its trot with the bag on and gallops far off, in the
// drawings with a letter in its jaws too where it `bears` one.
function way(to, along, inward, bears) {
    const beside = passes(to, ended(to, 1), inward, bears);
    if (to.closed.back || (along >= 0 && !to.closed.ends)) {
        return beside;
    }
    const across = passes(to, ended(to, -1), inward, bears);
    return to.closed.ends || Trots.lasts(across.steps) <= LONGEST * to.slow ? across : beside;
}

// The drawings it goes in with its bag on, as Trots.way takes them: its
// trot, its gallop far off and its canter short of that, or those with a
// letter in its jaws too as it `bears` one; and the glass `to` plays on.
function gaited(bears, to) {
    const [gait, gallops, canters] = (bears ? ["bears", "rushes", "lopes"]
        : ["posts", "gallops", "canters"]).map(named => Mail.DRAWN[named]);
    return { gait, gallops, canters, glass: to?.glass ?? 1 };
}

// What a way from a stand to a stand is told beside its gait (Trots.way):
// the crouch it sets off in, its wind-up's own drawing and not its
// jump's squat, which read as a dip of its head (E6N55C, 2026-12-18),
// and that it settles where it stops.
function stands(bears) {
    return { sets: (bears ? ALOFT.both : ALOFT.bag).winds, settles: true };
}

// It stands with its bag on at `x`, facing as said, the letter it bears
// in its jaws there with it.
function stood(to, x, faces) {
    const bears = to.now.held !== null;
    to.now.puppy = Mail.posed((bears ? Mail.DRAWN.bears : Mail.DRAWN.posts)[Trots.STOOD], x,
        "laden", faces);
    to.now.held = bears ? Mail.jaws(x, Mail.CARRIED, faces) : null;
}

// It turns about with its bag on, where it stands: through the one
// drawing between, the way it faced and then the other; the letter in
// its jaws is laid square on over it as it turns, as it is in the turn
// it makes with a letter alone (Mail.turns), and as that one it goes
// through a step where it's said to (`on`), as it turns from her to go.
function about(to, on) {
    const { x, faces } = to.now.puppy;
    const bears = to.now.held !== null;
    const pose = bears ? Mail.DRAWN.bearsAbout : Mail.DRAWN.abouts;
    const veer = bears ? Mail.DRAWN.veers.both : Mail.DRAWN.veers.bag;
    const [first, square, last] = (on ?? Mail.TURNED.spot)
        .map((far, nth) => x + (nth + 1 + far) * faces);
    const veers = (at, facing) => Mail.show(to, Mail.HELD.veers, "turns", {
        puppy: Mail.posed(veer, at, "laden", facing),
        held: bears ? Mail.jaws(at, Mail.CARRIED, facing) : null
    });
    // Three quarters round, square on to him for one drawing that's never
    // held (Joel, 2026-12-15: "he just starees at me"), and three
    // quarters the other way.
    veers(first, faces);
    Mail.show(to, Mail.HELD.turns, "turns", { puppy: Mail.posed(pose, square, "laden", faces),
        held: bears ? Mail.fronts(square) : null });
    veers(last, -faces);
    stood(to, last + faces, -faces);
}

// Its bag goes on and comes off by way of its sit, its own size all the
// way (Joel, 2026-12-17: "Even his bag changes sizes when it is on or
// off him"; it popped onto its back in one drawing): it squats bare
// over the bag where it lies (Mail.DRAWN.shoulders, or unslings with a
// letter), sits into it and rises wearing it, and sets it down by that
// backwards; each held so many `frames`, the sat one longest, its
// `jaws` so far before it and so many rows lower than stood.
const SLINGS = {
    bag: ["puppyPostingSat", "puppyPostingSittingDown", "puppyPostingSquatting"],
    both: ["puppyBearingSat", "puppyBearingSittingDown", "puppyBearingSquatting"],
    frames: [4, 4, 4, 10, 4, 4],
    jaws: [[0, 0], [0, 0], [1, 2], [2, 1], [1, 2], [0, 0]]
};

// The bag's way `up` onto its back or off it, the ledge's bag gone with the first.
function slings(to, beat, up) {
    const bears = to.now.held !== null;
    const drawn = bears ? Mail.DRAWN.unslings.concat(SLINGS.both)
        : Mail.DRAWN.shoulders.concat(SLINGS.bag);
    for (const at of drawn.keys()) {
        const nth = up ? at : drawn.length - 1 - at;
        const [fore, low] = SLINGS.jaws[nth];
        Mail.show(to, SLINGS.frames[nth], beat, Object.assign(
            { puppy: Mail.posed(drawn[nth], Mail.OVER) },
            bears ? { held: Mail.jaws(Mail.OVER - fore, Mail.CARRIED + low) } : {},
            up && nth === 0 ? { bag: null } : {}));
    }
}

// It sets its bag down, where the bag stays (slings()), its head then at
// the bag's mouth for what comes out (Mail.bows), or shrugs() it off.
function unloads(to) {
    if (to.now.held !== null) {
        shrugs(to);
        return;
    }
    slings(to, "unloads", false);
    Mail.show(to, Mail.HELD.crouches, "unloads",
        { puppy: Mail.posed(Mail.DRAWN.lowers[1], Mail.MOUTH, "bowed"), bag: Letters.BAG });
}

// It takes its bag up, the setting down backwards, and stands with it on,
// where the script may stop: it sets off after her only once she's off
// its top. Stood so it has `seen` that many letters laid out, said in the
// drawing it may stop at, since a showing cut there stands as that says.
// With a letter in its jaws its jaws never let go, and that letter isn't
// among those `seen`: it's in sight yet. `hurried` after her, it doesn't
// stand: it springs from there (Follows.packs).
function loads(to, seen, hurried) {
    const bears = to.now.held !== null;
    if (to.now.puppy.set !== "bowed") {
        Mail.rises(to, "loads");
        Mail.walks(to, Mail.OVER, "loads");
        if (!bears) {
            Mail.show(to, Mail.HELD.lowers[0], "loads",
                { puppy: Mail.posed(Mail.DRAWN.lowers[0], Mail.OVER) });
        }
    }
    slings(to, "loads", true);
    stood(to, Mail.OVER, -1);
    to.now.seen = seen;
    if (!hurried) {
        Mail.show(to, Mail.HELD.halts, "loads", {});
        to.steps[to.steps.length - 1].rest = true;
    }
}

// Stood with its bag on and a letter in its jaws at the bag's place,
// facing her, it sits out of its bag, its jaws never let go, and stands
// with the letter, the bag the ledge's own drawing from there.
function shrugs(to) {
    slings(to, "unloads", false);
    Mail.show(to, Mail.HELD.stands, "unloads",
        { puppy: Mail.posed(Mail.DRAWN.carries[Trots.STOOD], Mail.OVER), bag: Letters.BAG });
}

// It comes with the letter somebody waits on in its jaws already, so that
// one is off the ledge no longer than its way in (Joel, 2026-12-14: "i
// need to have some indication that something needs me"). Where it has
// no way in, her top ending short of the bag's place, it has none to be
// seen holding it on, and that letter comes out of the bag (Posts.tends).
// It comes: over an end of her top (way()) with the bag on and along it
// to the bag's place, where it turns to her through a step if it came
// from her other side (Mail.TURNED), stands a moment, and sets the bag
// down.
function comes(to, along, waited) {
    const { steps, past } = way(to, along, true, waited);
    const faces = steps.length > 0 ? steps[steps.length - 1].facing : -1;
    const bears = waited && steps.length > 0;
    to.now.held = bears ? Mail.jaws(Mail.OVER, Mail.CARRIED) : null;
    stood(to, faces > 0 ? Mail.OVER - Mail.TURNS - Mail.TURNED.round[2] : Mail.OVER, faces);
    if (steps.length > 0) {
        to.steps.push({ ms: Trots.lasts(steps), beat: "comes", way: steps, bears, past,
            stands: Mail.copied(to.now), rest: false });
    }
    if (faces > 0) {
        about(to, Mail.TURNED.round);
    }
    if (steps.length > 0) {
        Rests.halts(to, "hails", {});
    }
    unloads(to);
}

// It goes, its bag on: out along her top and over an end of it (way()),
// turned from her first where that end is behind it, the letter it bears
// in its jaws with it, which is one more he has `seen` once it's out of
// sight. With `along` null it goes after her by the air: it springs from
// where it stands, as it faces (Follows.packs).
function goes(to, along) {
    const bears = to.now.held !== null;
    const { x, faces } = to.now.puppy;
    const { steps, past } = along === null
        ? { steps: springs(to, { x, facing: faces }, bears), past: 0 }
        : way(to, along, false, bears);
    if (steps.length > 0) {
        if (along !== null && steps[0].facing > 0) {
            about(to, faces < 0 ? Mail.TURNED.away : Mail.TURNED.spot);
        }
        to.steps.push({ ms: Trots.lasts(steps), beat: "goes", way: steps, bears, past,
            stands: Mail.copied(to.now), rest: false });
    }
    Object.assign(to.now, { puppy: null, held: null, seen: to.now.seen + (bears ? 1 : 0) });
}

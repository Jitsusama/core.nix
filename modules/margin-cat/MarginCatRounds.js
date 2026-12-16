// The margin's puppy with its mailbag on, along the cat's window top (Joel,
// 2026-12-15: "i also think he should have like a mailbag and follow after
// the kitty when I move windows and shit like that"): its way in from
// behind an end of her top and out behind one, its walk to her along the
// top where her seat only moved along it, the turn it makes with the bag
// on, and the bag set down and taken up, or shrugged off with a letter in
// its jaws. MarginCatPosts.js plans its round with these, each adding its
// drawings to a script (Mail.script). Imported as Rounds.
.pragma library
.import "MarginCatLetters.js" as Letters
.import "MarginCatMail.js" as Mail
.import "MarginCatTrots.js" as Trots

// The longest its way in or out by the end on her other side may take, in
// ms at the theme's pace: any longer, it takes the end on the pile's
// side, which the ledge is laid to keep near (Letters.laid).
const LONGEST = 5000;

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
// edge, or at her side where none lies: out from under the lip under its
// lowered head, one behind another as they'll lie, no further than the
// last is clear of the lip, where its jaws would only set them down
// again; then it sinks back off them into its crouch and shoves them
// home together, its nose on the last, until a sliver of each shows
// (Joel, 2026-12-14: "with new ones getting pushed by the puppy below
// other ones"). None goes further by itself than out from under the lip
// (Joel, 2026-12-16: "natural flow of what it does").
function brings(to, more) {
    Mail.bows(to, "fetches", "unpacks");
    const lain = to.now.lie;
    const home = lain.length > 0 ? lain[lain.length - 1] + Letters.FAN : Letters.FIRST;
    const stops = Letters.MEETS - (more - 1) * Letters.FAN;
    const fanned = first => Array.from({ length: more }, (_, under) => first + under * Letters.FAN)
        .filter(out => out < Letters.UNDER);
    for (let out = Letters.UNDER; out > stops;) {
        out = Math.max(stops, out - Mail.PUSH);
        Mail.show(to, Mail.HELD.slides, "unpacks",
            { lie: lain.concat(fanned(out)), shut: out > stops ? Letters.LIP : null });
    }
    Mail.crouches(to, "crouches", Mail.REACHES - Mail.PUSH - Mail.JAWS);
    Mail.pushes(to, Mail.shoved(stops - home), lain.length);
}

// Its way between the bag's place and an end of her top, `inward` from
// the end or out to it: with `along` over none the end on the pile's
// side, where her top ends short of the bag's place no way at all, since
// it's past the end and unseen there already; else the end on her other
// side, its drawing whole past it, where that way is no longer than
// LONGEST. An end that's `closed`, the corner's clear line and no end of
// her top (Letters.laid), it never goes by, however long the other way.
// Facing away from her at the bag's place, it stands short of it by its
// turn. It goes in its trot with the bag on and gallops far off, in the
// drawings with a letter in its jaws too where it `bears` one.
function way(to, along, inward, bears) {
    const paced = Object.assign(gaited(bears), { stops: inward, slowdown: to.slow });
    const by = far => {
        const away = inward ? far < Mail.OVER : far > Mail.OVER;
        const near = away ? Mail.OVER - Mail.TURNS : Mail.OVER;
        return inward ? Trots.way(far, near, paced) : Trots.way(near, far, paced);
    };
    const beside = by(Math.max(to.ends, Mail.OVER));
    if (to.closed.back || (along >= 0 && !to.closed.ends)) {
        return beside;
    }
    const across = by(-to.back - Letters.SQUARE);
    return to.closed.ends || Trots.lasts(across) <= LONGEST * to.slow ? across : beside;
}

// The drawings it goes in with its bag on, as Trots.way takes them: its
// trot, and its gallop far off; or, as it `bears` a letter in its jaws
// too, those drawn with both.
function gaited(bears) {
    return bears ? { gait: Mail.DRAWN.bears, gallops: Mail.DRAWN.rushes }
        : { gait: Mail.DRAWN.posts, gallops: Mail.DRAWN.gallops };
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
// it makes with a letter alone (Mail.turns).
function about(to) {
    const { x, faces } = to.now.puppy;
    const bears = to.now.held !== null;
    const pose = bears ? Mail.DRAWN.bearsAbout : Mail.DRAWN.abouts;
    const veer = bears ? Mail.DRAWN.veers.both : Mail.DRAWN.veers.bag;
    const veers = (at, facing) => Mail.show(to, Mail.HELD.veers, "turns", {
        puppy: Mail.posed(veer, at, "laden", facing),
        held: bears ? Mail.jaws(at, Mail.CARRIED, facing) : null
    });
    // Three quarters round, square on to him for one drawing that's never
    // held (Joel, 2026-12-15: "he just starees at me"), and three
    // quarters the other way.
    veers(x + faces, faces);
    Mail.show(to, Mail.HELD.turns, "turns", {
        puppy: Mail.posed(pose, x + 2 * faces, "laden", faces),
        held: bears ? Mail.fronts(x + 2 * faces) : null
    });
    veers(x + 3 * faces, -faces);
    stood(to, x + Mail.TURNS * faces, -faces);
}

// It sets its bag down, where the bag stays: off its back and down its
// far side as its head goes down, to the ground behind it, the bag its
// own drawing only from there, and its head is down at the bag's mouth
// for what comes out next (Mail.bows); or, a letter in its jaws,
// shrugged off (shrugs()).
function unloads(to) {
    if (to.now.held !== null) {
        shrugs(to);
        return;
    }
    const [lifted, swung] = Mail.DRAWN.shoulders;
    Mail.show(to, Mail.HELD.shoulders[1], "unloads", { puppy: Mail.posed(swung, Mail.OVER) });
    Mail.show(to, Mail.HELD.shoulders[0], "unloads", { puppy: Mail.posed(lifted, Mail.OVER) });
    Mail.show(to, Mail.HELD.crouches, "unloads",
        { puppy: Mail.posed(Mail.DRAWN.lowers[1], Mail.MOUTH, "bowed"), bag: Letters.BAG });
}

// It takes its bag up, the setting down backwards, and stands with it on,
// where the script may stop: it sets off after her only once she's off
// its top. Stood so it has `seen` that many letters laid out, said in the
// drawing it may stop at, since a showing cut there stands as that says.
// With a letter in its jaws it shrugs the bag on over its shoulder, its
// jaws never let go (shrugs(), backwards), and that letter isn't among
// those `seen`: it's in sight yet.
function loads(to, seen) {
    const bears = to.now.held !== null;
    if (to.now.puppy.set !== "bowed") {
        Mail.rises(to, "loads");
        Mail.walks(to, Mail.OVER, "loads");
        if (!bears) {
            Mail.show(to, Mail.HELD.lowers[0], "loads",
                { puppy: Mail.posed(Mail.DRAWN.lowers[0], Mail.OVER) });
        }
    }
    const [lifted, swung] = bears ? Mail.DRAWN.unslings.slice().reverse() : Mail.DRAWN.shoulders;
    Mail.show(to, Mail.HELD.shoulders[0], "loads",
        { puppy: Mail.posed(lifted, Mail.OVER), bag: null });
    Mail.show(to, Mail.HELD.shoulders[1], "loads", { puppy: Mail.posed(swung, Mail.OVER) });
    stood(to, Mail.OVER, -1);
    Mail.halts(to, "loads", { seen });
    to.steps[to.steps.length - 1].rest = true;
}

// Stood with its bag on and a letter in its jaws at the bag's place,
// facing her, it shrugs the bag off its back and down its far side to
// the ground behind it, its jaws never let go, and stands with the
// letter, the bag its own drawing from there.
function shrugs(to) {
    const [tipped, down] = Mail.DRAWN.unslings;
    Mail.show(to, Mail.HELD.shoulders[1], "unloads", { puppy: Mail.posed(tipped, Mail.OVER) });
    Mail.show(to, Mail.HELD.shoulders[0], "unloads", { puppy: Mail.posed(down, Mail.OVER) });
    Mail.show(to, Mail.HELD.stands, "unloads",
        { puppy: Mail.posed(Mail.DRAWN.carries[Trots.STOOD], Mail.OVER), bag: Letters.BAG });
}

// It comes with the letter somebody waits on in its jaws already, so that
// one is off the ledge no longer than its way in (Joel, 2026-12-14: "i
// need to have some indication that something needs me"). Where it has
// no way in, her top ending short of the bag's place, it has none to be
// seen holding it on, and that letter comes out of the bag (Posts.tends).
// It comes: along her top from behind an end of it (way()) with the bag
// on, to the bag's place, where it turns to her if it came from her other
// side, stands a moment, and sets the bag down.
function comes(to, along, waited) {
    const steps = way(to, along, true, waited);
    const faces = steps.length > 0 ? steps[steps.length - 1].facing : -1;
    const bears = waited && steps.length > 0;
    to.now.held = bears ? Mail.jaws(Mail.OVER, Mail.CARRIED) : null;
    stood(to, faces > 0 ? Mail.OVER - Mail.TURNS : Mail.OVER, faces);
    if (steps.length > 0) {
        to.steps.push({ ms: Trots.lasts(steps), beat: "comes", way: steps, bears,
            stands: Mail.copied(to.now), rest: false });
    }
    if (faces > 0) {
        about(to);
    }
    if (steps.length > 0) {
        Mail.halts(to, "hails", {});
    }
    unloads(to);
}

// Stood with its bag on away from the bag's place, as it is once her seat
// has moved along the top it stands on (Letters.onward), it trots there
// along the top, never out behind an end and in again: turned about first
// where that's behind it, and turned to her at the end where its way was
// out from her. It stands there a moment, where the script may stop, so
// a seat that moves again as it trots is followed from there, the bag
// on yet; and the letter it bears in its jaws goes with it all the way.
function follows(to) {
    const before = to.steps.length;
    const bears = to.now.held !== null;
    const paced = Object.assign(gaited(bears), { starts: true, stops: true, slowdown: to.slow });
    const trots = out => {
        const steps = Trots.way(to.now.puppy.x, out, paced);
        if (steps.length === 0) {
            return;
        }
        stood(to, out, steps[0].facing);
        to.steps.push({ ms: Trots.lasts(steps), beat: "follows", way: steps, bears,
            stands: Mail.copied(to.now), rest: false });
    };
    const { x, faces } = to.now.puppy;
    if (faces > 0 ? x <= Mail.OVER - Mail.TURNS : x < Mail.OVER) {
        if (faces < 0) {
            about(to);
        }
        trots(Mail.OVER - Mail.TURNS);
        about(to);
    } else if (x !== Mail.OVER || faces > 0) {
        if (faces > 0) {
            about(to);
        }
        trots(Mail.OVER);
    }
    if (to.steps.length > before) {
        stood(to, Mail.OVER, -1);
        Mail.halts(to, "hails", {});
        to.steps[to.steps.length - 1].rest = true;
    }
}

// It goes, its bag on: out along her top past an end of it (way()),
// turned from her first where that end is behind it, the letter it bears
// in its jaws with it, which is one more he has `seen` once it's out of
// sight.
function goes(to, along) {
    const bears = to.now.held !== null;
    const steps = way(to, along, false, bears);
    if (steps.length > 0) {
        if (steps[0].facing > 0) {
            about(to);
        }
        to.steps.push({ ms: Trots.lasts(steps), beat: "goes", way: steps, bears,
            stands: Mail.copied(to.now), rest: false });
    }
    Object.assign(to.now, { puppy: null, held: null, seen: to.now.seen + (bears ? 1 : 0) });
}

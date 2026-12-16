// The margin's puppy on its round with the mail (Joel, 2026-12-15: "i also
// think he should have like a mailbag and follow after the kitty when I
// move windows and shit like that"): which of its gestures (MarginCatMail.js)
// get the ledge from how it stands to what the margin says, how many
// letters and whether somebody waits on his answer to one. It trots in
// along her window's top with its bag, sets the bag down, and takes each
// letter out, lays it and nudges it under the pile; it's there whenever a
// letter lies; it sits up holding out the letter somebody waits on, and is
// at ease otherwise; it packs the pile into the bag and goes after her as
// she leaves her seat, and lays it out again in one go where she sits
// next, since he has seen those; and with no letter left it takes up its
// bag and trots out by the pile's end. MarginCatLedge.qml plays what this
// plans. Imported as Posts.
.pragma library
.import "MarginCatLetters.js" as Letters
.import "MarginCatMail.js" as Mail
.import "MarginCatTrots.js" as Trots

// Where a letter begins as its ink meets the bag's lip, and where it's
// wholly under it, in drawing pixels out from her middle.
const MEETS = Letters.LIP - Letters.INK.right - 1;
const UNDER = Letters.LIP - Letters.INK.left;
// How long it rests between two idles as it sits, in ms at the theme's
// pace, from the least to the most: never still for more than a few
// seconds, and never so busy it draws his eye from his work. The view
// plays none while she sleeps or is kept still (MarginCatLedge.qml).
const RESTS = { least: 4000, most: 8000 };
// The longest its way in or out by the end on her other side may take, in
// ms at the theme's pace: any longer, it takes the end on the pile's
// side, which the ledge is laid to keep near (Letters.laid).
const LONGEST = 5000;

// Its way between the bag's place and an end of her top, `inward` from
// the end or out to it: with `along` over none the end on the pile's
// side, where her top ends short of the bag's place no way at all, since
// it's past the end and unseen there already; else the end on her other
// side, its drawing whole past it, where that way is no longer than
// LONGEST. An end that's `closed`, the corner's clear line and no end of
// her top (Letters.laid), it never goes by, however long the other way.
// Facing away from her at the bag's place, it stands short of it by its
// turn.
function way(to, along, inward) {
    const paced = { gait: Mail.DRAWN.posts, stops: inward, slowdown: to.slow };
    const by = far => {
        const away = inward ? far < Mail.NOSES : far > Mail.NOSES;
        const near = away ? Mail.NOSES - Mail.TURNS : Mail.NOSES;
        return inward ? Trots.way(far, near, paced) : Trots.way(near, far, paced);
    };
    const beside = by(Math.max(to.ends, Mail.NOSES));
    if (to.closed.back || (along >= 0 && !to.closed.ends)) {
        return beside;
    }
    const across = by(-to.back - Letters.SQUARE);
    return to.closed.ends || Trots.lasts(across) <= LONGEST * to.slow ? across : beside;
}

// It turns about with its bag on, where it stands: through the one
// drawing between, the way it faced and then the other.
function about(to) {
    const { x, faces } = to.now.puppy;
    Mail.show(to, Mail.HELD.settles, "turns",
        { puppy: Mail.posed(Mail.DRAWN.abouts, x + faces, "laden", faces) });
    Mail.show(to, Mail.HELD.settles, "turns",
        { puppy: Mail.posed(Mail.DRAWN.abouts, x + (Mail.TURNS - 1) * faces, "laden", -faces) });
    to.now.puppy = Mail.posed(Mail.DRAWN.posts[Trots.STOOD], x + Mail.TURNS * faces, "laden",
        -faces);
}

// It sets its bag down before it, where the bag stays: swung off its
// flank, lowered by the strap in its mouth, and let go, the bag its own
// drawing only from there.
function unloads(to) {
    const [lifted, swung] = Mail.DRAWN.shoulders;
    Mail.show(to, Mail.HELD.shoulders[1], "unloads", { puppy: Mail.posed(swung, Mail.NOSES) });
    Mail.show(to, Mail.HELD.shoulders[0], "unloads", { puppy: Mail.posed(lifted, Mail.NOSES) });
    Mail.show(to, Mail.HELD.stands, "unloads",
        { puppy: Mail.posed(Mail.DRAWN.stands, Mail.NOSES), bag: Letters.BAG });
}

// It takes its bag up, the setting down backwards, and stands with it on,
// where the script may stop: it sets off after her only once she's off
// its top. Stood so it has `seen` that many letters laid out, said in the
// drawing it may stop at, since a showing cut there stands as that says.
function loads(to, seen) {
    Mail.rises(to, "loads");
    Mail.walks(to, Mail.NOSES, "loads");
    const [lifted, swung] = Mail.DRAWN.shoulders;
    Mail.show(to, Mail.HELD.shoulders[0], "loads",
        { puppy: Mail.posed(lifted, Mail.NOSES), bag: null });
    Mail.show(to, Mail.HELD.shoulders[1], "loads", { puppy: Mail.posed(swung, Mail.NOSES) });
    Mail.show(to, Mail.HELD.stands, "loads",
        { puppy: Mail.posed(Mail.DRAWN.posts[Trots.STOOD], Mail.NOSES, "laden"), seen });
    to.steps[to.steps.length - 1].rest = true;
}

// It comes: along her top from behind an end of it (way()) with the bag
// on, to the bag's place, where it turns to her if it came from her other
// side, and sets the bag down.
function comes(to, along) {
    const steps = way(to, along, true);
    const faces = steps.length > 0 ? steps[steps.length - 1].facing : -1;
    to.now.puppy = Mail.posed(Mail.DRAWN.posts[Trots.STOOD],
        faces > 0 ? Mail.NOSES - Mail.TURNS : Mail.NOSES, "laden", faces);
    if (steps.length > 0) {
        to.steps.push({ ms: Trots.lasts(steps), beat: "comes", way: steps,
            stands: Mail.copied(to.now), rest: false });
    }
    if (faces > 0) {
        about(to);
    }
    unloads(to);
}

// It goes, its bag on: out along her top past an end of it (way()),
// turned from her first where that end is behind it.
function goes(to, along) {
    const steps = way(to, along, false);
    if (steps.length > 0) {
        if (steps[0].facing > 0) {
            about(to);
        }
        to.steps.push({ ms: Trots.lasts(steps), beat: "goes", way: steps,
            stands: Mail.copied(to.now), rest: false });
    }
    to.now.puppy = null;
}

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
            out[at] = Math.min(out[at] + Mail.PUSH, UNDER);
        }
        while (out.length > 0 && out[out.length - 1] >= UNDER) {
            out.pop();
        }
        if (first >= out.length) {
            first = out.length - 1;
        } else if (first > 0 && out[first] >= MEETS) {
            first -= 1;
        }
        drawings.push(out.slice());
    }
    return drawings;
}

// Letters slide under the bag's lip or out from under it, the pile as it
// lies in each of `drawings`, and the puppy is seen to do it: its nose
// goes down into the bag's mouth and lifts the flap, holds it up from the
// first of them to the last, and comes up only then.
function slides(to, drawings, beat) {
    const [dips, lifts, holds] = Mail.DRAWN.bagNoses;
    const nosed = pose => ({ puppy: Mail.posed(pose, Mail.NOSES) });
    Mail.show(to, Mail.HELD.noses[0], beat, nosed(dips));
    Mail.show(to, Mail.HELD.noses[1], beat, Object.assign(nosed(lifts), { shut: Letters.LIP }));
    for (const lie of drawings) {
        Mail.show(to, Mail.HELD.slides, beat, Object.assign(nosed(holds), { lie }));
    }
    Mail.show(to, Mail.HELD.noses[1], beat, Object.assign(nosed(lifts), { shut: null }));
    Mail.show(to, Mail.HELD.noses[0], beat, nosed(dips));
}

// It packs up: the letter it held out back in the bag, the pile slid in
// after it, and the bag taken up. It keeps count of what it packed that
// he has `seen` laid, to lay out again where she sits next.
function packs(to, seen) {
    if (to.now.held !== null) {
        Mail.tucks(to);
    }
    if (to.now.lie.length > 0) {
        Mail.rises(to, "packs");
        Mail.walks(to, Mail.NOSES, "packs");
        slides(to, stows(to.now.lie), "packs");
    }
    loads(to, seen);
}

// It leaves a ledge it's on, as `wanted` (shows()): with nothing left for
// him, every letter lying is gone at once, it puts the one it held out
// back in the bag, takes the bag up and goes by the pile's end; and
// as she leaves her seat it packs up, stands with its bag on until she's
// off its top, and goes after her, by the end on the side she left by.
function leaves(to, wanted) {
    const { now } = to;
    const seen = wanted.laid ? 0 : Mail.count(now);
    if (wanted.laid) {
        now.lie = [];
    }
    if (now.puppy.set !== "laden") {
        packs(to, seen);
    }
    if (wanted.laid) {
        now.seen = 0;
        goes(to, 1);
    } else if (wanted.leaves !== null) {
        goes(to, wanted.leaves * now.side);
    }
}

// It lays `more` letters out of the bag in one go, under the outer edge
// of what lies: the packing backwards, the one nearest her out first.
function unpacks(to, more) {
    if (more <= 0) {
        return;
    }
    const lain = to.now.lie;
    const places = Letters.places(lain.length + more).slice(lain.length);
    const out = stows(places).slice(0, -1).reverse().concat([places]);
    Mail.rises(to, "unpacks");
    Mail.walks(to, Mail.NOSES, "unpacks");
    slides(to, out.map(lie => lain.concat(lie)), "unpacks");
    to.steps[to.steps.length - 1].rest = true;
}

// `more` letters come out of the bag while it sits holding one out, which
// it keeps doing: somebody waiting is the one thing that's never long off
// the ledge, so it doesn't put that letter down to bring another. They
// leave the bag's mouth as they do when it lays them out, two pixels a
// drawing, and slide under the pile's outer edge by themselves, the one
// time a letter moves with no nose on it or on the flap. The pile may not
// have closed up yet (clears()), so they go under it where it lies.
function slips(to, more) {
    if (more <= 0) {
        return;
    }
    const lain = to.now.lie;
    const first = lain.length > 0 ? lain[lain.length - 1] + Letters.FAN : Letters.FIRST;
    const places = Array.from({ length: more }, (_, under) => first + under * Letters.FAN);
    const out = stows(places).slice(0, -1).reverse().concat([places]);
    out.forEach((lie, at) => {
        Mail.show(to, Mail.HELD.slides, "slips",
            { lie: lain.concat(lie), shut: at === out.length - 1 ? null : Letters.LIP });
    });
    to.steps[to.steps.length - 1].rest = true;
}

// The ledge brought to `letters` on it, one held out where somebody is
// `waited` on: what he's dealt with gone at once, the one in the puppy's
// jaws first where nobody waits any more and then the pile's top; the
// pile closed up; the new ones laid; the pile's outermost taken up to
// hold out; and the puppy sat. Of the new ones only the last is taken
// from the bag by itself, to hold out or to lay and nudge under the pile,
// and the rest are laid out of the bag in one go, so no coming is a
// ceremony for every letter; and where he has seen them all laid
// already, at her last seat, none is. Holding one out already, it keeps
// holding it, and the new ones come out of the bag by themselves
// (slips()).
function tends(to, letters, waited) {
    const { now } = to;
    clears(to, letters, waited);
    const more = letters - Mail.count(now);
    const holds = waited && now.held !== null;
    const singly = more > 0 && !holds && (waited || now.seen < more) ? 1 : 0;
    // Said before the drawing it may stop at, as loads() says its own.
    now.seen = 0;
    if (holds) {
        slips(to, more);
    } else {
        unpacks(to, more - singly);
    }
    if (singly > 0) {
        Mail.takes(to);
        if (!waited) {
            Mail.lays(to);
        }
    }
    if (waited && now.held === null) {
        Mail.lifts(to);
    }
    Mail.sits(to);
}

// What he's dealt with goes from a ledge that's to hold `letters`, and
// the letter in the puppy's jaws is laid where nobody is `waited` on any
// more. The pile closes up once its jaws are free, and not before: it
// holds the letter out until then.
function clears(to, letters, waited) {
    const { now } = to;
    let fewer = Mail.count(now) - letters;
    if (now.held !== null && !waited && fewer > 0) {
        Mail.tucks(to);
        fewer -= 1;
    }
    if (fewer > 0) {
        now.lie = now.lie.slice(fewer);
    }
    if (now.held !== null && !waited) {
        Mail.lays(to);
    }
    if (now.held === null && now.lie.length > 0) {
        Mail.closes(to);
    }
}

// How the ledge gets from how it stands, `from` (Mail.bare(), or how a
// showing left it), to what's `wanted` (Letters.wants): whether it's
// `laid` beside her, how many letters (`count`), whether somebody is
// `waited` on, which `side`, whether the ground is `gone` from under
// what lay there, and the side of the screen she left its top by
// (`leaves`, null while she's on it yet) and came to her seat from
// (`enters`), each 1, -1 or 0 where that's not known. `at` gives the
// theme's `slowdown` and how far out her top `ends` on the pile's side
// and how far `back` on her other. Its `steps` in turn, when it `ends`,
// in ms, and how the ledge stands once they're `done`.
function shows(from, wanted, at) {
    const to = Mail.script(from, at);
    const { now } = to;
    const here = now.puppy !== null;
    if (!here) {
        now.side = wanted.laid && wanted.count > 0 ? wanted.side || 1 : 0;
    }
    if (wanted.gone) {
        // Nothing to stand on: it's gone with what lay there, and keeps
        // count of it for her next seat.
        Object.assign(now, Mail.bare(), { seen: Mail.count(now) + now.seen });
    } else if (wanted.laid && wanted.count > 0) {
        if (!here) {
            // After her, it comes by the end she came from; with new
            // mail, by the pile's.
            comes(to, now.seen > 0 ? wanted.enters * now.side : 1);
        } else if (now.puppy.set === "laden") {
            unloads(to);
        }
        tends(to, wanted.count, wanted.waited);
    } else if (here) {
        leaves(to, wanted);
    } else if (wanted.laid) {
        now.seen = 0;
    }
    if (now.puppy === null) {
        now.side = 0;
    }
    const ends = to.steps.reduce((ms, step) => ms + step.ms, 0);
    return { steps: to.steps, ends, done: Mail.copied(now) };
}

// How the ledge stands `t` ms into a `showing` (shows()), as Mail.bare()
// says it, with its gesture's name as `beat` and whether the showing is
// `done`. On its way in or out the puppy is read from its way a frame at
// a time (Trots.read), so a way after her own route reads the same.
function frame(showing, t) {
    let begins = 0;
    for (const step of showing.steps) {
        if (t < begins + step.ms) {
            const stands = Mail.copied(step.stands);
            if (step.way) {
                const on = Trots.read(step.way, t - begins);
                stands.puppy = { pose: on.pose, x: on.x, faces: on.facing, set: "afoot" };
            }
            return Object.assign(stands, { beat: step.beat, done: false });
        }
        begins += step.ms;
    }
    return Object.assign(Mail.copied(showing.done), { beat: "", done: true });
}

// A `showing` cut short at the first drawing from `t` ms on that it may
// stop at, the puppy at rest, so what's wanted next is planned from there
// rather than once everything planned before is done; whole where it has
// no such drawing left but its last.
function cut(showing, t) {
    let ends = 0;
    for (let at = 0; at < showing.steps.length - 1; at += 1) {
        const step = showing.steps[at];
        ends += step.ms;
        if (ends > t && step.rest) {
            return { steps: showing.steps.slice(0, at + 1), ends, done: Mail.copied(step.stands) };
        }
    }
    return showing;
}

// How long it rests before its next idle, by a `roll` in [0, 1), in ms
// at the theme's `slowdown`.
function rests(roll, slowdown) {
    return (RESTS.least + roll * (RESTS.most - RESTS.least)) * (slowdown ?? 1);
}

// An idle where it sits, by a `roll` in [0, 1), as a showing (shows()):
// a wag, or its ears up a moment, and holding a letter out, a wag; null
// where it isn't sat.
function idles(from, roll, at) {
    const to = Mail.script(from, at);
    const set = to.now.puppy?.set;
    if (set === "offering") {
        Mail.wags(to, Mail.DRAWN.offersWag, Mail.DRAWN.offers);
    } else if (set === "sat" && roll < 0.5) {
        Mail.wags(to, Mail.DRAWN.wags, Mail.DRAWN.sits);
    } else if (set === "sat") {
        Mail.show(to, Mail.HELD.perks, "perks",
            { puppy: Mail.posed(Mail.DRAWN.perks, to.now.puppy.x, set) });
        Mail.show(to, Mail.HELD.wags, "perks",
            { puppy: Mail.posed(Mail.DRAWN.sits, to.now.puppy.x, set) });
    } else {
        return null;
    }
    const ends = to.steps.reduce((ms, step) => ms + step.ms, 0);
    return { steps: to.steps, ends, done: Mail.copied(to.now) };
}

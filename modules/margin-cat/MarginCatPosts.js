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
// bag and trots out the way it came. MarginCatLedge.qml plays what this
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
// seconds, and never so busy it draws his eye from his work.
const RESTS = { least: 4000, most: 8000 };

// It comes: along her top from its end with the bag on, to the bag's
// place, and sets the bag down before it. Where her top ends short of
// that it's there already, past the end and unseen.
function comes(to) {
    const far = Math.max(to.ends, Mail.NOSES);
    const steps = Trots.way(far, Mail.NOSES,
        { gait: Mail.DRAWN.posts, stops: true, slowdown: to.slow });
    to.now.puppy = Mail.posed(Mail.DRAWN.stands, Mail.NOSES);
    if (steps.length > 0) {
        to.steps.push({ ms: Trots.lasts(steps), beat: "comes", way: steps,
            stands: Mail.copied(to.now), rest: false });
    }
    const [takes, puts] = Mail.DRAWN.shoulders;
    Mail.show(to, Mail.HELD.shoulders[1], "unloads", { puppy: Mail.posed(puts, Mail.NOSES) });
    Mail.show(to, Mail.HELD.shoulders[0], "unloads",
        { puppy: Mail.posed(takes, Mail.NOSES), bag: Letters.BAG });
}

// It goes: takes up the bag, turns from her and trots out along her top
// past its end, the way it came.
function goes(to) {
    Mail.rises(to, "loads");
    Mail.walks(to, Mail.NOSES, "loads");
    const [takes, puts] = Mail.DRAWN.shoulders;
    Mail.show(to, Mail.HELD.shoulders[0], "loads", { puppy: Mail.posed(takes, Mail.NOSES) });
    Mail.show(to, Mail.HELD.shoulders[1], "loads",
        { puppy: Mail.posed(puts, Mail.NOSES), bag: null });
    const turns = Mail.posed(Mail.DRAWN.settles, Mail.NOSES);
    Mail.show(to, Mail.HELD.settles, "turns", { puppy: turns });
    Mail.show(to, Mail.HELD.settles, "turns", { puppy: Object.assign({}, turns, { faces: 1 }) });
    const far = Math.max(to.ends, Mail.NOSES);
    const steps = Trots.way(Mail.NOSES, far, { gait: Mail.DRAWN.posts, slowdown: to.slow });
    if (steps.length > 0) {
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
// lifts the flap, holds it up from the first of them to the last, and
// lets it fall only then.
function slides(to, drawings, beat) {
    const [lifts, holds, falls] = Mail.DRAWN.packs;
    Mail.show(to, Mail.HELD.packs, beat,
        { puppy: Mail.posed(lifts, Mail.NOSES), shut: Letters.LIP });
    for (const lie of drawings) {
        Mail.show(to, Mail.HELD.slides, beat, { puppy: Mail.posed(holds, Mail.NOSES), lie });
    }
    Mail.show(to, Mail.HELD.packs, beat, { puppy: Mail.posed(falls, Mail.NOSES), shut: null });
}

// It packs up and goes after her: the letter it held out back in the bag,
// the pile slid in after it, and out along her top. It keeps count of
// what it packed, to lay out again where she sits next.
function follows(to) {
    const packed = Mail.count(to.now);
    if (to.now.held !== null) {
        Mail.tucks(to);
    }
    if (to.now.lie.length > 0) {
        Mail.rises(to, "packs");
        Mail.walks(to, Mail.NOSES, "packs");
        slides(to, stows(to.now.lie), "packs");
    }
    goes(to);
    to.now.seen = packed;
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

// The ledge brought to `letters` on it, one held out where somebody is
// `waited` on: what he's dealt with gone at once, the one in the puppy's
// jaws first where nobody waits any more and then the pile's top; the
// pile closed up; the new ones laid; the pile's outermost taken up to
// hold out; and the puppy sat. Of the new ones only the last is taken
// from the bag by itself, to hold out or to lay and nudge under the pile,
// and the rest are laid out of the bag in one go, so no coming is a
// ceremony for every letter; and where he has seen them all laid
// already, at her last seat, none is.
function tends(to, letters, waited) {
    const { now } = to;
    clears(to, letters, waited);
    const more = letters - Mail.count(now);
    const singly = more > 0 && (waited || now.seen < more) ? 1 : 0;
    unpacks(to, more - singly);
    now.seen = 0;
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
// more, or where it's no longer the last. The pile closes up once its
// jaws are free, and not before: it holds the letter out until then.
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
    if (now.held !== null && !(waited && Mail.count(now) === letters)) {
        Mail.lays(to);
    }
    if (now.held === null && now.lie.length > 0) {
        Mail.closes(to);
    }
}

// How the ledge gets from how it stands, `from` (Mail.bare(), or how a
// showing left it), to what's `wanted` (Letters.wants): whether it's
// `laid` beside her, how many letters (`count`), whether somebody is
// `waited` on, which `side`, and whether the ground is `gone` from under
// what lay there. `at` gives the theme's `slowdown` and how far out her
// top `ends`. Its `steps` in turn, when it `ends`, in ms, and how the
// ledge stands once they're `done`.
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
        Object.assign(now, Mail.bare(), { seen: here ? Mail.count(now) : now.seen });
    } else if (!wanted.laid) {
        if (here) {
            follows(to);
        }
    } else if (wanted.count === 0) {
        now.seen = 0;
        if (here) {
            // His last dealt with: every letter lying gone at once, the
            // one it held out back in the bag, and it goes.
            now.lie = [];
            if (now.held !== null) {
                Mail.tucks(to);
            }
            goes(to);
        }
    } else {
        if (!here) {
            comes(to);
        }
        tends(to, wanted.count, wanted.waited);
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
// no such drawing left.
function cut(showing, t) {
    let ends = 0;
    for (let at = 0; at < showing.steps.length; at += 1) {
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

// The margin's puppy on its round with the mail (Joel, 2026-12-15: "i also
// think he should have like a mailbag and follow after the kitty when I
// move windows and shit like that"): which of its gestures (MarginCatMail.js)
// and its ways with the bag on (MarginCatRounds.js) get the ledge from how
// it stands to what the margin says, how many letters and whether somebody
// waits on his answer to one. It trots in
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
.import "MarginCatRounds.js" as Rounds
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
// he has `seen` laid, to lay out again where she sits next. Where it
// `keeps` the letter it holds out, somebody waiting on it yet as she
// leaves her seat, that letter stays in its jaws (Joel, 2026-12-14: "i
// need to have some indication that something needs me"): it gets up and
// goes to the bag with it, and only then does the pile go into the bag by
// itself, as letters come out of one (slips()), so the pile is seen
// gathered up by a puppy that has come for it and never by one sat still;
// then it takes the bag up with that letter held.
function packs(to, seen, keeps) {
    const held = to.now.held !== null;
    const kept = held && keeps && to.now.puppy.set === "offering";
    if (held && !kept) {
        Mail.tucks(to);
    }
    if (to.now.lie.length > 0 && kept) {
        Mail.rises(to, "packs");
        Mail.walks(to, Mail.NOSES, "packs");
        stows(to.now.lie).forEach((lie, at, all) => {
            Mail.show(to, Mail.HELD.slides, "packs",
                { lie, shut: at === all.length - 1 ? null : Letters.LIP });
        });
    } else if (to.now.lie.length > 0) {
        Mail.rises(to, "packs");
        Mail.walks(to, Mail.NOSES, "packs");
        slides(to, stows(to.now.lie), "packs");
    }
    Rounds.loads(to, seen - Mail.count(to.now));
}

// It leaves a ledge it's on, as `wanted` (shows()): with nothing left for
// him, every letter lying is gone at once, it puts the one it held out
// back in the bag, takes the bag up and goes by the pile's end; and
// as she leaves her seat it packs up, stands with its bag on until she's
// off its top, and goes after her, by the end on the side she left by.
// The letter it holds out goes with her in its jaws; with nothing left
// for him that one is gone too, from its jaws where it stood with its
// bag on already.
function leaves(to, wanted) {
    const { now } = to;
    const seen = wanted.laid ? 0 : Mail.count(now);
    if (wanted.laid) {
        now.lie = [];
    }
    if (now.puppy.set !== "laden") {
        packs(to, seen, !wanted.laid);
    } else if (wanted.laid && now.held !== null) {
        Mail.show(to, Mail.HELD.stands, "loads", { held: null, puppy: Mail.posed(
            Mail.DRAWN.posts[Trots.STOOD], now.puppy.x, "laden", now.puppy.faces) });
    }
    if (wanted.laid) {
        now.seen = 0;
        Rounds.goes(to, 1);
    } else if (wanted.leaves !== null) {
        Rounds.goes(to, wanted.leaves * now.side);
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
// (slips()); and with somebody waiting the letter it takes from the bag
// to hold out is the first thing out of it, held out before the rest
// come, so what he's waited on for is off the ledge no longer than it
// must be (Joel, 2026-12-14: "i need to have some indication that
// something needs me").
function tends(to, letters, waited) {
    const { now } = to;
    clears(to, letters, waited);
    const more = letters - Mail.count(now);
    const holds = waited && now.held !== null;
    const singly = more > 0 && !holds && (waited || now.seen < more) ? 1 : 0;
    // Said before the drawing it may stop at, as Rounds.loads says its own.
    now.seen = 0;
    if (holds) {
        Mail.sits(to);
        slips(to, more);
    } else if (waited && singly > 0) {
        Mail.takes(to);
        Mail.sits(to);
        slips(to, more - singly);
    } else {
        unpacks(to, more - singly);
        if (singly > 0) {
            Mail.takes(to);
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
            Rounds.comes(to, now.seen > 0 ? wanted.enters * now.side : 1, wanted.waited);
        } else if (now.puppy.set === "laden") {
            Rounds.follows(to);
            Rounds.unloads(to);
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

// How the ledge stands as the puppy is `on` its way (Trots.read) in a
// `step` that has one: the puppy there, and the letter it bears in its
// jaws with it.
function strode(step, on) {
    const stands = Mail.copied(step.stands);
    stands.puppy = { pose: on.pose, x: on.x, faces: on.facing, set: "afoot" };
    if (step.bears) {
        stands.held = Mail.borne(on.pose, on.x, on.facing);
    }
    return stands;
}

// How the ledge stands `t` ms into a `showing` (shows()), as Mail.bare()
// says it, with its gesture's name as `beat` and whether the showing is
// `done`. On its way in or out the puppy is read from its way a frame at
// a time (Trots.read), so a way after her own route reads the same.
function frame(showing, t) {
    let begins = 0;
    for (const step of showing.steps) {
        if (t < begins + step.ms) {
            const stands = step.way ? strode(step, Trots.read(step.way, t - begins))
                : Mail.copied(step.stands);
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

// What it does of its own sat at ease, each with the roll its share of them ends
// under (Joel, 2026-12-15: "i want more attention on the dog", "he just starees at
// me"): a wag, its ears up a moment, a look up at her, a scratch behind its ear,
// and lying down with its chin on its paws, which it gets up from at its next.
const EASES = [["wags", 0.25], ["perks", 0.4], ["looks", 0.7], ["scratches", 0.85], ["lies", 1]];
// How many strokes a scratch is, its hind paw down a row and up again.
const STROKES = 3;

// It lies down from its seat: onto its feet, down through its crouch a pixel further
// out at each, and onto its forepaws, its head where its crouch had it.
function lies(to) {
    Mail.rises(to, "lies");
    Mail.DRAWN.crouches.forEach((pose, down) => {
        Mail.show(to, Mail.HELD.crouches, "lies", { puppy: Mail.posed(pose, Mail.STANDS + down) });
    });
    Mail.show(to, Mail.HELD.sits, "lies",
        { puppy: Mail.posed(Mail.DRAWN.lies, Mail.LIES, "lying") });
}

// The idle a `roll` gives it sat at ease (EASES), all but its lying down done where
// it sits. Where her top ends short of its hind paw or its rump, it looks up at her.
function eases(to, roll) {
    const { x, set } = to.now.puppy;
    const sat = pose => ({ puppy: Mail.posed(pose, x, set) });
    const [ease] = EASES.find(([, under]) => roll < under) ?? EASES[0];
    if (ease === "wags") {
        Mail.wags(to, Mail.DRAWN.wags, Mail.DRAWN.sits);
    } else if (ease === "perks") {
        Mail.show(to, Mail.HELD.perks, ease, sat(Mail.DRAWN.perks));
        Mail.show(to, Mail.HELD.wags, ease, sat(Mail.DRAWN.sits));
    } else if (ease === "scratches" && to.ends > x + Mail.OUT.scratches) {
        const [raised, stroke] = Mail.HELD.scratches;
        Mail.show(to, raised, ease, sat(Mail.DRAWN.scratches[0]));
        for (let strokes = 0; strokes < STROKES; strokes += 1) {
            Mail.show(to, stroke, ease, sat(Mail.DRAWN.scratches[1]));
            Mail.show(to, stroke, ease, sat(Mail.DRAWN.scratches[0]));
        }
        Mail.show(to, Mail.HELD.wags, ease, sat(Mail.DRAWN.sits));
    } else if (ease === "lies" && to.ends > Mail.LIES + Mail.OUT.lies) {
        lies(to);
    } else {
        Mail.show(to, Mail.HELD.looks, "looks", sat(Mail.DRAWN.looks));
        Mail.show(to, Mail.HELD.wags, "looks", sat(Mail.DRAWN.sits));
    }
}

// An idle where it sits, by a `roll` in [0, 1), as a showing (shows()):
// one of its own at ease (eases()); up from where it lay, and sat again;
// and holding a letter out, a wag. Null where it's neither sat nor lying.
function idles(from, roll, at) {
    const to = Mail.script(from, at);
    const set = to.now.puppy?.set;
    if (set === "offering") {
        Mail.wags(to, Mail.DRAWN.offersWag, Mail.DRAWN.offers);
    } else if (set === "lying") {
        Mail.rises(to, "sits");
        Mail.sits(to);
    } else if (set === "sat") {
        eases(to, roll);
    } else {
        return null;
    }
    const ends = to.steps.reduce((ms, step) => ms + step.ms, 0);
    return { steps: to.steps, ends, done: Mail.copied(to.now) };
}

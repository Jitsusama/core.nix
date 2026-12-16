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
// she leaves her seat (MarginCatFollows.js), and lays it out again in one
// go where she sits next, since he has seen those; and with no letter left it takes up its
// bag and trots out by the pile's end. MarginCatLedge.qml plays what this
// plans. Imported as Posts.
.pragma library
.import "MarginCatFollows.js" as Follows
.import "MarginCatLeaps.js" as Leaps
.import "MarginCatLetters.js" as Letters
.import "MarginCatMail.js" as Mail
.import "MarginCatRounds.js" as Rounds
.import "MarginCatTrots.js" as Trots

// How long it rests between two idles as it sits, in ms at the theme's
// pace, from the least to the most: never still for more than a few
// seconds, and never so busy it draws his eye from his work. The view
// plays none while she sleeps or is kept still (MarginCatLedge.qml).
const RESTS = { least: 4000, most: 8000 };

// It packs up: the letter it held out back in the bag, the pile slid in
// after it, and the bag taken up. It keeps count of what it packed that
// he has `seen` laid, to lay out again where she sits next. Where it
// `keeps` the letter it holds out, somebody waiting on it yet as she
// leaves her seat, that letter stays in its jaws (Joel, 2026-12-14: "i
// need to have some indication that something needs me"): it gets up,
// goes to the bag with it and sweeps the pile in under the lip with a
// forepaw (Follows.rakes), then takes the bag up with that letter held.
// `hurried` after her, it packs the quick way (Follows.packs), unless it
// has a letter in its jaws to put back first.
function packs(to, seen, keeps, hurried) {
    const held = to.now.held !== null;
    const kept = held && keeps && to.now.puppy.set === "offering";
    if (hurried && held === kept) {
        Follows.packs(to, seen);
        return;
    }
    if (held && !kept) {
        Mail.tucks(to);
    }
    if (to.now.lie.length > 0 && kept) {
        Mail.rises(to, "packs");
        Mail.walks(to, Mail.OVER, "packs");
        Follows.rakes(to);
    } else if (to.now.lie.length > 0) {
        Rounds.slides(to, Rounds.stows(to.now.lie), "packs");
    }
    Rounds.loads(to, seen - Mail.count(to.now));
}

// It leaves a ledge it's on, as `wanted` (shows()): with nothing left for
// him, every letter lying is gone at once, it puts the one it held out
// back in the bag, takes the bag up and goes by the pile's end; and
// as she leaves her seat it packs up, stands with its bag on until she's
// off its top, and goes after her, by the end on the side she left by;
// or, as she sets off for another window (`wanted.after`) under a screen
// with room over her top, packs in a hurry and springs after her at
// once (MarginCatFollows.js); or, her way all `along` level tops, packs
// in that hurry, stands with its bag on, and once the ledge is laid at
// her seat to be and it's told of her `chase`, runs after her in sight
// (Follows.runs); or, her way climbing, waits there in sight until
// she's whole on her new top and goes after her from top to top by the
// `chase`'s `legs` (Leaps.waits, Leaps.goes).
// The letter it holds out goes with her in its jaws; with nothing left
// for him that one is gone too, from its jaws where it stood with its
// bag on already.
function leaves(to, wanted) {
    const { now } = to;
    const seen = wanted.laid ? 0 : Mail.count(now);
    const runs = wanted.after && (wanted.along ?? null) !== null;
    const flies = wanted.after && !runs && Follows.aloft(to);
    if (wanted.laid) {
        now.lie = [];
    }
    if (now.puppy.set !== "laden") {
        packs(to, seen, !wanted.laid, flies || runs);
    } else if (wanted.laid && now.held !== null) {
        Mail.show(to, Mail.HELD.stands, "loads", { held: null, puppy: Mail.posed(
            Mail.DRAWN.posts[Trots.STOOD], now.puppy.x, "laden", now.puppy.faces) });
    }
    if (now.puppy.set === "laden" && (now.puppy.lifted ?? 0) !== 0 && !runs) {
        // On another top than hers, with no way to her from it.
        Leaps.quits(to);
    } else if (wanted.laid) {
        now.seen = 0;
        Rounds.goes(to, 1);
    } else if (runs) {
        if (to.chase?.legs && now.puppy.set === "laden") {
            if (to.chase.waits) {
                Leaps.waits(to, to.chase.faces);
            } else {
                Leaps.goes(to, to.chase);
            }
        } else if (to.chase && now.puppy.set === "laden") {
            Follows.runs(to, to.chase);
        }
    } else if (flies || wanted.leaves !== null) {
        Rounds.goes(to, flies ? null : wanted.leaves * now.side);
    }
}

// It takes the pile's outermost letter up in its jaws, by the last ink of
// its top edge: its head down to it, then up with it.
function lifts(to) {
    Mail.rises(to, "fetches");
    const x = to.now.lie[to.now.lie.length - 1] + Mail.JAWS;
    const [dips, down] = Mail.DRAWN.lowers;
    Mail.walks(to, x, "fetches");
    Mail.show(to, Mail.HELD.lowers[0], "lifts", { puppy: Mail.posed(dips, x) });
    Mail.show(to, Mail.HELD.lowers[1], "lifts", { puppy: Mail.posed(down, x),
        held: Mail.jaws(x, Mail.LOWERED[1]), lie: to.now.lie.slice(0, -1) });
    Mail.show(to, Mail.HELD.lowers[0], "lifts",
        { puppy: Mail.posed(dips, x), held: Mail.jaws(x, Mail.LOWERED[0]) });
    Mail.show(to, Mail.HELD.stands, "lifts", { held: Mail.jaws(x, Mail.CARRIED),
        puppy: Mail.posed(Mail.DRAWN.carries[Trots.STOOD], x) });
}

// The pile closes up to her side once its top letters have gone: one
// gesture of its nose on the pile's outer edge, the whole pile going with
// it, the last push only as far as is left.
function closes(to) {
    const gap = to.now.lie[0] - Letters.FIRST;
    if (!(gap > 0)) {
        return;
    }
    Mail.rises(to, "closes");
    Mail.walks(to, to.now.lie[to.now.lie.length - 1] + Mail.REACHES - Mail.PUSH, "closes");
    Mail.crouches(to, "closes");
    Mail.pushes(to, Mail.shoved(gap), 0);
}

// `more` letters come out of the bag while it has one in its jaws, which
// it keeps: somebody waiting is the one thing that's never long off the
// ledge, so it doesn't put that letter down to bring another. They spill
// from the bag's mouth all together, two pixels a frame, under the pile's
// outer edge, with no nose on them or on the flap; so they do it inside
// a third of a second and inside a movement of its own, what the script
// has it doing from step `from` on, or a wag where it sits still (Joel,
// 2026-12-16: "the puppy needs more attention on the quality of its
// animations and natural flow of what it does"). The pile may not have
// closed up yet (clears()), so they go under it where it lies. Stood at
// the bag (`from` null) it flicks them out with a forepaw
// (Follows.sweeps), and they slide on as it goes to sit.
function slips(to, more, from) {
    if (more <= 0) {
        return;
    }
    const lain = to.now.lie;
    const first = lain.length > 0 ? lain[lain.length - 1] + Letters.FAN : Letters.FIRST;
    const places = Array.from({ length: more }, (_, under) => first + under * Letters.FAN);
    const swept = to.steps.length + 1;
    if (from === null) {
        Follows.sweeps(to, null);
        sits(to);
    } else if (to.steps.length === from) {
        wags(to, 2);
    }
    Follows.amid(to, from ?? swept, Follows.spills(places).map(lie => lain.concat(lie)));
    to.steps[to.steps.length - 1].rest = true;
}

// The ledge brought to `letters` on it, one held out where somebody is
// `waited` on: what he's dealt with gone at once, the one in the puppy's
// jaws first where nobody waits any more and then the pile's top; the
// pile closed up; the new ones laid; the pile's outermost taken up to
// hold out; and the puppy sat. The new ones come out of the bag under
// its head together and one gesture of its nose takes them home, so no
// coming is a ceremony for every letter. Holding one out already, it keeps
// holding it, and the new ones come out of the bag by themselves
// (slips()); and with somebody waiting the letter it takes from the bag
// to hold out is the first thing out of it, held out before the rest
// come, so what he's waited on for is off the ledge no longer than it
// must be (Joel, 2026-12-14: "i need to have some indication that
// something needs me"). Come `after` her with a pile he has seen, it
// shoves that home in one go (Rounds.brings) and, with the letter
// somebody waits on in its jaws, hurries to its seat with it.
function tends(to, letters, waited, after) {
    const { now } = to;
    clears(to, letters, waited);
    const more = letters - Mail.count(now);
    const holds = waited && now.held !== null;
    // Said before the drawing it may stop at, as Rounds.loads says its own.
    now.seen = 0;
    // Come with it in its jaws, the bag just shrugged off, it stands at
    // the bag yet: it sweeps the rest out before it goes to sit.
    const landed = to.steps.length > 0 && to.steps[to.steps.length - 1].beat === "unloads";
    const from = to.steps.length;
    to.brisk = after && holds;
    if (holds) {
        if (!landed) {
            sits(to);
        }
        slips(to, more, landed ? null : from);
    } else if (waited && more > 0) {
        Mail.takes(to);
        slips(to, more - 1, null);
    } else if (more > 0) {
        Rounds.brings(to, more, after);
    }
    if (waited && now.held === null) {
        lifts(to);
    }
    sits(to);
    to.brisk = false;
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
        closes(to);
    }
}

// How the ledge gets from how it stands, `from` (Mail.bare(), or how a
// showing left it), to what's `wanted` (Letters.wants): whether it's
// `laid` beside her, how many letters (`count`), whether somebody is
// `waited` on, which `side`, whether the ground is `gone` from under
// what lay there, and the side of the screen she left its top by
// (`leaves`, null while she's on it yet) and came to her seat from
// (`enters`), each 1, -1 or 0 where that's not known, and whether she
// has set off for another window, to go `after`. `at` gives the
// theme's `slowdown` and how far out her top `ends` on the pile's side
// and how far `back` on her other. Its `steps` in turn, when it `ends`,
// in ms, and how the ledge stands once they're `done`.
function shows(from, wanted, at) {
    const to = Object.assign(Mail.script(from, at), { chase: at.chase ?? null });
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
        // It comes after her with what he has seen, or with new mail.
        const after = now.seen > 0;
        if (!here && after && Follows.aloft(to)) {
            Follows.lands(to, wanted.waited);
        } else if (!here) {
            // After her, it comes by the end she came from; with new
            // mail, by the pile's.
            Rounds.comes(to, after ? wanted.enters * now.side : 1, wanted.waited);
        } else if (now.puppy.set === "laden") {
            Rounds.follows(to);
            Rounds.unloads(to);
        }
        tends(to, wanted.count, wanted.waited, after);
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
// `step` that has one: the puppy there, how far up off her ground it's
// `lifted` in the air (Rounds.drops, Rounds.bounds) and which end of her
// top it's drawn `past`, to the screen's edge, and the letter it bears
// in its jaws with it, as high in them as that drawing has it.
function strode(step, on) {
    const stands = Mail.copied(step.stands);
    stands.puppy = { pose: on.pose, x: on.x, faces: on.facing, set: "afoot", lifted: on.y,
        past: step.past ?? 0 };
    if (step.bears) {
        const held = Mail.borne(on.pose, on.x, on.facing);
        stands.held = Object.assign(held, { y: (on.jaws ?? held.y) - on.y });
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
// me"): a wag, a look up at her, a scratch behind its ear, and lying down with its
// chin on its paws, which it gets up from at its next. None has it square on to him.
const EASES = [["wags", 0.3], ["looks", 0.65], ["scratches", 0.85], ["lies", 1]];
// How many strokes a scratch is, its hind paw down a row and up again.
const STROKES = 3;

// It goes to its seat and sits, side on to him and turned to her and the
// pile always (Joel, 2026-12-15: "he just starees at me"): at ease with
// nothing in its jaws, or sat up holding out the letter it has. A few
// steps off, it backs onto its seat; from further it turns and trots out
// past it, and turns to her as it sits.
function sits(to) {
    const carrying = to.now.held !== null;
    const { set } = to.now.puppy;
    if (set === (carrying ? "offering" : "sat") || (set === "lying" && !carrying)) {
        // Sat as it should be already, it stays sat; and lying at ease, it lies on.
        return;
    }
    Mail.rises(to, "sits");
    if (!carrying && Mail.STANDS - to.now.puppy.x > Mail.BACKS) {
        // From further off it trots out past its seat and turns to her as
        // it sits, the one turn where a turn and then a sit were two.
        Mail.turns(to, "sits");
        Mail.steps(to, Mail.SETTLES - (Mail.TURNS - 1), "sits");
        // Three quarters round, square on for one drawing, three quarters
        // the other way, and down: the sit is shown once.
        const { x, faces } = to.now.puppy;
        const veers = Mail.DRAWN.veers.none;
        Mail.show(to, Mail.HELD.veers, "sits",
            { puppy: Mail.posed(veers, x + faces, "afoot", faces) });
        Mail.show(to, Mail.HELD.turns, "sits",
            { puppy: Mail.posed(Mail.DRAWN.turned, x + 2 * faces) });
        Mail.show(to, Mail.HELD.veers, "sits",
            { puppy: Mail.posed(veers, x + 3 * faces, "afoot", -faces) });
        seats(to);
        return;
    }
    Mail.walks(to, Mail.STANDS, "sits");
    if (carrying) {
        const held = Mail.jaws(Mail.STANDS, Mail.OFFERED);
        Mail.show(to, Mail.HELD.squats, "sits",
            { puppy: Mail.posed(Mail.DRAWN.heaves, Mail.SETTLES), held });
        Mail.show(to, Mail.HELD.sits, "offers",
            { puppy: Mail.posed(Mail.DRAWN.sits, Letters.SEAT, "offering"), held, offers: true });
        to.steps[to.steps.length - 1].rest = true;
        return;
    }
    Mail.show(to, Mail.HELD.stands, "sits",
        { puppy: Mail.posed(Mail.DRAWN.stands, Mail.STANDS) });
    Mail.show(to, Mail.HELD.squats, "sits",
        { puppy: Mail.posed(Mail.DRAWN.squats, Mail.STANDS) });
    seats(to);
}

// Down from its half-sit onto its seat, side on to him and turned to her
// (Joel, 2026-12-15: "he just starees at me"), where the script may stop;
// then its tail's follow-through and a look up at her, so the two are in
// one scene.
function seats(to) {
    const seated = pose => ({ puppy: Mail.posed(pose, Letters.SEAT, "sat") });
    Mail.show(to, Mail.HELD.settles, "sits",
        { puppy: Mail.posed(Mail.DRAWN.settles, Mail.SETTLES) });
    Mail.show(to, Mail.HELD.wags, "sits", seated(Mail.DRAWN.sits));
    to.steps[to.steps.length - 1].rest = true;
    Mail.show(to, Mail.HELD.wags, "wags", seated(Mail.DRAWN.wags));
    Mail.show(to, Mail.HELD.glances, "looks", seated(Mail.DRAWN.looks));
    Mail.show(to, Mail.HELD.wags, "looks", seated(Mail.DRAWN.sits));
}

// A wag where it sits, so many `times` out and back.
function wags(to, times) {
    const { x, set } = to.now.puppy;
    for (let time = 0; time < times; time += 1) {
        Mail.show(to, Mail.HELD.wags, "wags", { puppy: Mail.posed(Mail.DRAWN.wags, x, set) });
        Mail.show(to, Mail.HELD.wags, "wags", { puppy: Mail.posed(Mail.DRAWN.sits, x, set) });
    }
}

// It lies down from its seat: onto its feet, down through its crouch a pixel further
// out at each, and onto its forepaws, its head where its crouch had it.
function lies(to) {
    Mail.rises(to, "lies");
    Mail.DRAWN.crouches.forEach((pose, down) => {
        Mail.show(to, Mail.HELD.crouches, "lies", { puppy: Mail.posed(pose, Mail.STANDS + down) });
    });
    Mail.show(to, Mail.HELD.crouches, "lies", { puppy: Mail.posed(Mail.DRAWN.downs, Mail.LIES) });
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
        wags(to, 2);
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
        wags(to, 2);
    } else if (set === "lying") {
        Mail.rises(to, "sits");
        sits(to);
    } else if (set === "sat") {
        eases(to, roll);
    } else {
        return null;
    }
    const ends = to.steps.reduce((ms, step) => ms + step.ms, 0);
    return { steps: to.steps, ends, done: Mail.copied(to.now) };
}

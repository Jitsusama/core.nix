// How the margin's puppy waits for her where her way climbs (Joel,
// 2026-12-16: "the puppy needs more attention on the quality of its
// animations and natural flow of what it does"): packed, it goes at
// once to the end of its own top its way leaves by and sits there with
// its bag on, since a dog that waits sits; its head goes after her as
// she rises over it, it blinks, and as she's whole on her new top it
// wags once and is up, for MarginCatLeaps.js to play its way from
// there. Nothing it does as it waits is by the clock. Imported as Waits.
.pragma library
.import "MarginCatFollows.js" as Follows
.import "MarginCatLetters.js" as Letters
.import "MarginCatMail.js" as Mail
.import "MarginCatRests.js" as Rests
.import "MarginCatRounds.js" as Rounds
.import "MarginCatTrots.js" as Trots

// It sat with its bag on, or with a letter in its jaws too: sitting
// down, sat, sat with its tail wagged, sat looking up at her, and its
// lids half down and shut in a blink. It sits tall before its pack,
// its head a little before where it was stood, and its place doesn't
// move. Its `jaws` in each are how many pixels further out before it
// and how many rows lower the letter is than as it stands
// (Mail.CARRIED), read off those drawings and four more out, so its
// chest and a foreleg show between letter and bag (E6N55C, 2026-12-18).
const SAT = {
    bag: { downs: "puppyPostingSittingDown", sits: "puppyPostingSat",
        wags: "puppyPostingSatWag", looks: "puppyPostingSatLooking",
        lids: "puppyPostingSatLidded", shuts: "puppyPostingSatShut" },
    both: { downs: "puppyBearingSittingDown", sits: "puppyBearingSat",
        wags: "puppyBearingSatWag", looks: "puppyBearingSatLooking",
        lids: "puppyBearingSatLidded", shuts: "puppyBearingSatShut" },
    jaws: { downs: [3, 2], sits: [6, 1], wags: [6, 1], looks: [7, 0], lids: [6, 1],
        shuts: [6, 1] }
};
// Its wait: it sits where her plan has that many ms left as it comes
// to its end, and stands for less, since a dog doesn't sit for a
// moment; and each hold is that many frames, short enough that it's
// away within a tenth of a second of her landing. Nothing in it is by
// the clock: its head goes after her and it wags once as she lands,
// both caused by her (Joel, 2026-12-16: "natural flow of what it does").
const WAITS = { sits: 1500, each: 6 };
// The share of its rests sat so that it blinks at.
const BLINKS = 0.6;

// How the ledge `stands` with the puppy on a top `up` its pixels over
// her ground: lifted that far, drawn past her top's end, the letter in
// its jaws as far up with it.
function raised(stands, up) {
    stands.puppy.lifted = up;
    stands.puppy.past = 1;
    if (stands.held !== null) {
        stands.held.y -= up;
    }
    return stands;
}

// A script's steps from `from` on as they stand on a top `up` over her
// ground: each was planned as on hers, and is raised to it once.
function lifts(to, from, up) {
    for (const step of to.steps.slice(from)) {
        raised(step.stands, up);
    }
}

// How far over her ground the top it stands on is, and the script goes
// on as if it stood on hers, so every gesture it has plays there.
function levels(to) {
    const up = to.now.puppy.lifted ?? 0;
    to.now.puppy = Object.assign({}, to.now.puppy, { lifted: 0 });
    if (to.now.held !== null) {
        to.now.held.y += up;
    }
    return up;
}

// Whether it's sat with its bag on, or on its way down to that; or,
// with `how` named, in those of its sat drawings.
function sat(puppy, how) {
    return [SAT.bag, SAT.both].some(drawn => (how ?? Object.keys(SAT.jaws))
        .some(one => drawn[one] === puppy.pose));
}

// It as it sits where it is the way it `faces`, `how` of SAT's
// drawings, the letter in its jaws where that drawing's jaws are; and
// it's kept that it `waits`, for its wag as she lands (plays()).
function seated(to, how, faces) {
    const x = to.now.puppy.x;
    const bears = to.now.held !== null;
    const [fore, low] = SAT.jaws[how];
    const puppy = Mail.posed((bears ? SAT.both : SAT.bag)[how], x, "laden", faces);
    return { puppy: to.now.puppy.waits ? Object.assign(puppy, { waits: true }) : puppy,
        held: bears ? Mail.jaws(x + faces * fore, Mail.CARRIED + low, faces) : null };
}

// The ledge as it `stands` laid anew on a `side`, the `puppy` counted
// from there without a step (Mail.relaid), the letter in its jaws
// kept where its jaws are as it sits.
function relaid(stands, side, puppy) {
    const now = Mail.relaid(stands, side, puppy);
    const how = Object.keys(SAT.jaws).filter(one => sat(now.puppy, [one]))[0];
    if (how && now.held !== null) {
        const [fore, low] = SAT.jaws[how];
        now.held = Mail.jaws(now.puppy.x + now.puppy.faces * fore, Mail.CARRIED + low,
            now.puppy.faces);
    }
    return now;
}

// A part of a script played on the top it stands on, as if that were
// hers, and raised to it after (levels(), lifts()).
function levelled(to, acts) {
    const up = levels(to);
    const begun = to.steps.length;
    acts(up);
    lifts(to, begun, up);
    raised(to.now, up);
}

// It holds as it is for `frames`, in holds the script may stop at.
function still(to, frames) {
    for (let more = frames; more > 0; more -= WAITS.each) {
        Mail.show(to, Math.min(more, WAITS.each), "follows", {});
        to.steps[to.steps.length - 1].rest = true;
    }
}

// It goes with its bag on along a top `up` over her ground to `out`,
// one step of the script: over the `gaps` in its way in a jump each
// (Follows.jumps), and as it `hurries`, or at its own gaits with none.
// Where it `lands` running, as in over the screen's edge, it sets off
// from no stand: at its gallop from the first, down to her pace, which
// that says, for the last of its way, at its bolt as far as `within`
// that of its stop where it's told (Trots.banded). Out of a turn it has just
// `turned` through a step it's at its trot from the first, and where it
// `rounds` into one at its way's end, to the last (Mail.TURNED).
function strides(to, up, out, how) {
    const bears = to.now.held !== null;
    const paced = Object.assign(Rounds.gaited(bears, to), { stops: true, slowdown: to.slow },
        how.lands ? { trails: { from: Trots.HURRIES, pace: how.lands, within: how.within } }
            : { starts: true, hurries: how.hurries, turned: how.turned, rounds: how.rounds });
    const shim = { slow: to.slow, now: to.now,
        screen: Object.assign({}, to.screen, { top: to.screen.top - up }) };
    const steps = Follows.jumps(shim, Trots.way(to.now.puppy.x, out, paced), how.gaps, bears)
        .map(step => Object.assign({}, step, { y: step.y + up }));
    if (steps.length > 0) {
        Rounds.stood(to, out, steps[0].facing);
        to.steps.push({ ms: Trots.lasts(steps), beat: "follows", way: steps, bears, past: 1,
            stands: Mail.copied(to.now), rest: false });
    }
}

// Where it waits: at the very end of its own top its way leaves by,
// `x`, as its first `leg` says (Hops.heads), stood at `from`, she gone
// the way it `faces` her; a dog goes to the edge and looks after the
// cat. By her end, the `same`, it's the bag's place behind her for as
// long as any of her square is on that top, its one distance from her
// everywhere: so far it trails her, `short` of the end, where it is as
// her square has wholly left the top, whose `edge` that is. It never
// goes backward to either. Where it `leaves` by that end, round by the
// screen's edge (Comes.rounds), it waits so far short of it, its run-up.
function ended(leg, from, faces) {
    const way = leg.turns || leg.leaves || leg.falls ? 1 : -1;
    const end = leg.gaps.length > 0
        ? Math.ceil(Math.max.apply(null, leg.gaps.map(gap => gap.to))) : leg.runs;
    const ahead = out => ((out - from) * way > 0 ? out : from);
    const short = end - way * (Mail.OVER - Letters.SQUARE / 2);
    const stays = end - (leg.leaves ?? 0);
    return { way, same: way === faces, x: ahead(stays),
        edge: end + (way > 0 ? Letters.SQUARE : 0),
        short: ahead(leg.leaves ? Math.min(stays, short) : short) };
}

// How many frames it stands before it sets off after her along its own
// top, `way` she went: until her middle, so far `out` now and going at
// her `pace`, is the bag's place ahead of the edge of its square it
// leads with, since she may yet have to pass it; no longer than `most`.
function lets(to, way, her) {
    const fore = to.now.puppy.x + (way > 0 ? Letters.SQUARE : 0);
    const gap = (her.out - fore) * way;
    return Math.min(her.most, Math.max(0, Math.ceil((Mail.OVER - gap) / her.pace)));
}

// How many frames from now, by her plan, until her square is a whole
// square clear of its own top, past the top's `edge` the `way` she
// went and then as far up or down the side: until then the bag's
// place stands between them, so its square and hers never touch as
// she goes over the corner; no longer than `most`.
function clears(edge, way, her) {
    const off = (edge + (way * Letters.SQUARE) / 2 - her.out) * way;
    return Math.min(her.most, Math.max(0, Math.ceil((off + Letters.SQUARE) / her.pace)));
}

// Whether her square at `place`, `wide`, is whole on the top of her seat
// to be, `one`: at its height and within its tile.
function landed(place, one, wide) {
    return Boolean(place) && Math.abs(place.y - one.y) < 0.5
        && place.x >= one.column.left - 0.5
        && place.x + wide <= one.column.left + one.column.width + 0.5;
}

// How far across niri scrolled the strip, from the tile of the window
// her seat is counted from as it `was` and is `now`, each as niri's
// layout says it with its window's id (MarginCatTiles.js's of): that
// window in its column yet, at its top and its size, moved across half a
// pixel or more, as only a scroll leaves it (MarginCatCarried.js's
// scrolledOff, whose test this is); 0 for anything else, her taking
// another seat too, and for a window that floats.
function scrolled(was, now) {
    const kept = Boolean(was && now) && was.id === now.id && was.column !== null
        && was.column === now.column && Math.abs(was.top - now.top) < 0.5
        && Math.abs(was.width - now.width) < 0.5 && Math.abs(was.height - now.height) < 0.5;
    return kept && Math.abs(now.left - was.left) >= 0.5 ? now.left - was.left : 0;
}

// The tops it may run after her on, from those her way crosses as her
// screen said them (`tops`, null where her way isn't all level) and the
// top it stands on, its `perch`, each a tile's { left, top, width }. A
// scroll takes her from over the window she left and her way is said
// anew from the top she's over by then, or as a walk in from the glass's
// edge, which is no level way (a real niri, 2026-12-17): the top it
// packs on is none of them, and it had no way to her but the air. Its
// own top goes before hers where it's level with them and a leap from
// the nearest; and where none are said, they're its own, the `column`
// of her seat `to` be and each of the `tiles` said with it between the
// two, all level and a leap apart at the most (Rounds.LEAPS of its
// `pixel`s, as the strip's gaps are); a tile over either of the two is
// what's seen of that one where the glass cuts it, and no tile more.
// As they were said where there's no such run.
function grounds(tops, perch, to, pixel) {
    if (!perch || !to?.column || to.column.floats) {
        return tops;
    }
    const level = one => !one.floats && Math.abs(one.top - perch.top) < 1;
    const ends = one => one.left + one.width;
    const apart = (one, other) => Math.max(one.left - ends(other), other.left - ends(one));
    const leapt = gap => gap > -0.5 && gap <= Rounds.LEAPS * pixel + 0.5;
    if (tops) {
        const near = Math.min.apply(null, tops.map(one => apart(one, perch)));
        return level(tops[0]) && leapt(near) ? [perch].concat(tops) : tops;
    }
    const [low, high] = perch.left < to.column.left ? [perch, to.column] : [to.column, perch];
    const run = [low].concat((to.tiles ?? []).filter(one => level(one)
        && one.left >= ends(low) - 0.5 && ends(one) <= high.left + 0.5)
        .sort((one, other) => one.left - other.left), [high]);
    const whole = level(to.column) && high.left - low.left >= 0.5
        && run.every((one, nth) => nth === 0 || leapt(apart(one, run[nth - 1])));
    return whole ? run.map(one => ({ left: one.left, top: one.top, width: one.width })) : tops;
}

// How far across a seat is, as its name begins (named()).
const ACROSS = /^-?[\d.]+/;

// The name a seat `at` goes by where the ledge keeps one to know it
// again, to an eighth of a pixel, so a seat a scroll moved and her
// screen then says anew is one name though their sums differ in the last
// place; "" for none.
function named(at) {
    return at ? [Math.round(at.x * 8) / 8, Math.round(at.y * 8) / 8].join() : "";
}

// All the ledge `kept` of the screen, `by` further across, as a scroll of
// the strip moves every top by the one vector: where it's drawn and laid,
// the column it's drawn on and the top the puppy perched on, her seat to
// be as last heard, with its column, tops and tiles, and each name of a
// seat (named()): its leap's, the one she turned back to, the one it
// trails her to and the one in what's wanted. So what the puppy is about
// stands as planned against the tops, nothing cut and nothing planned
// anew (Joel, 2026-12-16 16:33Z: "the puppy, when moving across windows,
// needs to jump like the kitty instead of disappearing and reappearing").
function shifted(kept, by) {
    const over = one => one && Object.assign({}, one, { x: one.x + by });
    const across = one => one && Object.assign({}, one, { left: one.left + by });
    const moved = name => name.replace(ACROSS, x => `${Math.round((Number(x) + by) * 8) / 8}`);
    const bound = kept.heard.bound;
    const wants = kept.wantedFor === "" ? null : JSON.parse(kept.wantedFor);
    return {
        drawnAt: over(kept.drawnAt), laidAt: over(kept.laidAt),
        drawnOn: across(kept.drawnOn), perch: across(kept.perch),
        heard: { at: kept.heard.at, bound: bound && Object.assign(over(bound), {
            column: across(bound.column), tops: bound.tops?.map(across) ?? null,
            tiles: bound.tiles?.map(across) ?? null }) },
        leapt: kept.leapt && Object.assign({}, kept.leapt, { to: moved(kept.leapt.to) }),
        backed: moved(kept.backed), tailed: moved(kept.tailed),
        wantedFor: wants === null ? "" : JSON.stringify(Object.assign(wants,
            { along: wants.along && moved(wants.along) }))
    };
}

// Whether a drawing whose left is `at` is off the glass, `on` a screen
// `across` wide, the drawing `wide`: any of it (`part`), or all of it.
function unseen(at, on) {
    return on.part ? at < -0.5 || at + on.wide > on.across + 0.5
        : at + on.wide <= 0 || at >= on.across;
}

// Whether the puppy's `next` drawing, running after her, would have it
// nearer her than the bag's place is from her seat, or before her, as
// things are `at` that frame: `her` middle and the `puppy` out from the
// seat the ledge is drawn at, her `way` along it (1 or -1 as the puppy
// counts), how far `over` its ground she is, and whether it's `free` of
// its own top, never having perched on one or she whole on hers. What
// her plan said of her way is only a plan, and she may tarry on it: it's
// held in the drawing it's in until she's on, never in the air. On its
// own top yet, another than hers and she not on hers, striding after
// her to the end she leaves by, it's held the same, whichever way that
// is, until she's a whole square over that top or under it: until she
// has passed it, and then the bag's place behind her, so its square and
// hers never touch as she goes over the corner (clears()).
function crowds(next, at) {
    const up = next.lifted ?? 0;
    const inward = next.x < at.puppy && next.x < at.her + Mail.OVER;
    if (up === 0) {
        return inward;
    }
    const way = Math.sign(next.x - at.puppy);
    if (at.free || next.set !== "afoot" || way !== at.way
        || Math.abs(at.over - up) >= Letters.SQUARE) {
        return false;
    }
    if ((at.her - at.puppy - Letters.SQUARE / 2) * way <= 0) {
        return true;
    }
    return way > 0 ? next.x + Letters.SQUARE > at.her - Mail.OVER : inward;
}

// Packed, it goes at once to the end of its own top its way leaves by
// (ended()) and waits there for her to be whole on hers, as its `chase`
// says her and its `legs`. To the other end than hers it goes at its
// own gaits, and at a column's end turns to face the window, as its hop
// back wants, so no turn is left for when she lands. To hers it goes
// after her at her pace, never nearer than the bag's place while any
// of her square is on that top, stands as she goes over the corner
// until she's a square clear of it (clears()), and walks on to the
// very end at its own trot, turned out the way she went. There it
// sits where her plan has a second and a half left or more, and stands
// for less; sat already where it should be, it does nothing. Every
// hold is one the script may stop at, so it's away as she lands.
function waits(to, chase) {
    levelled(to, up => {
        const begun = to.steps.length;
        const tick = Trots.TICK * to.slow;
        const spent = () => to.steps.slice(begun).reduce((ms, step) => ms + step.ms, 0);
        const end = ended(chase.legs[0], to.now.puppy.x, chase.faces);
        const faced = (way, on) => {
            if (to.now.puppy.faces !== way) {
                rouses(to);
                Rounds.about(to, on);
            }
        };
        const pace = chase.pace ?? Trots.STEP;
        const her = () => ({ out: chase.her + (chase.faces * pace * spent()) / tick, pace,
            most: Math.max(0, (chase.left - spent()) / tick) });
        const goes = (where, how) => {
            const ahead = (where - to.now.puppy.x) * end.way > 0;
            if (ahead) {
                rouses(to);
                // Setting off at once, it turns through a step into its trot.
                const turned = to.now.puppy.faces !== end.way && how.lets() === 0;
                faced(end.way, turned ? Mail.TURNED.away : Mail.TURNED.spot);
                still(to, how.lets());
                strides(to, up, where,
                    { gaps: [], hurries: how.hurries, turned, rounds: how.rounds });
            }
            return ahead;
        };
        // At a column's end it stops its turn short, since turned to
        // face the window it's that much further on (Rounds.about).
        const leaves = Boolean(chase.legs[0].leaves || chase.legs[0].falls);
        const rim = end.way > 0 && !leaves ? end.x - Mail.TURNS : end.x;
        if (end.same) {
            // Where she'd be a square clear before it could come so far
            // it goes all the way in one; else it stops short for her.
            const trails = { back: 0, pace, out: Math.abs(end.x - to.now.puppy.x) };
            const after = () => lets(to, end.way, her());
            const near = after() + Math.abs(end.short - to.now.puppy.x) / pace
                < clears(end.edge, end.way, her());
            if (near) {
                goes(end.short, { lets: after, hurries: trails });
            }
            goes(rim, near ? { lets: () => clears(end.edge, end.way, her()) }
                : { lets: after, hurries: trails });
            faced(end.way);
        } else if (leaves) {
            // Never past her: she on its own ground yet, before the place
            // it waits at, it stops the bag's place short of her on its
            // side, and takes the run-up it has from there.
            const level = chase.over !== undefined
                && Math.abs(chase.over - up) < Letters.SQUARE;
            const before = level && chase.her > to.now.puppy.x + Letters.SQUARE / 2;
            // To the end it drops from it hurries, since she climbs (E6N55C, 2026-12-18).
            goes(before ? Math.min(rim, chase.her - Mail.OVER - Letters.SQUARE) : rim,
                { lets: () => 0, hurries: chase.legs[0].falls ? { out: 0, back: 0, pace }
                    : undefined });
            faced(1);
        } else {
            // To a column's end it trots into its turn to the window.
            const rounds = end.way > 0 && goes(rim - Mail.TURNED.round[2],
                { lets: () => 0, rounds: true });
            if (!rounds) {
                goes(rim, { lets: () => 0 });
            }
            faced(-1, rounds ? Mail.TURNED.round : Mail.TURNED.spot);
        }
        // At its top's end to drop from it stands: its drop is next (Leaps.drops).
        if (sat(to.now.puppy) || chase.legs[0].falls) {
            return;
        }
        to.now.puppy = Object.assign({}, to.now.puppy, { waits: true });
        if (chase.left - spent() >= WAITS.sits * to.slow) {
            Mail.show(to, Mail.HELD.eases, "follows", seated(to, "downs", to.now.puppy.faces));
            Mail.show(to, WAITS.each, "follows", seated(to, "sits", to.now.puppy.faces));
            to.steps[to.steps.length - 1].rest = true;
        } else if (to.steps.length > begun) {
            still(to, WAITS.each);
        }
    });
}

// Sat with its bag on as it waits, its head goes after her: up at her
// once her square is so far `up` over her ground that it's over its
// own top by Rests.HEEDS, and level again as she comes down, as a
// showing (Posts.shows) of the one drawing; null where it isn't sat so
// or looks where it should already.
function looks(from, up, at) {
    const puppy = from.puppy;
    if (!puppy || !sat(puppy, ["sits", "looks"])) {
        return null;
    }
    const looking = sat(puppy, ["looks"]);
    const over = up - (puppy.lifted ?? 0);
    if (over >= (looking ? Rests.HEEDS.down : Rests.HEEDS.up) === looking) {
        return null;
    }
    const to = Mail.script(from, at);
    levelled(to, () => Mail.show(to, Rests.HELD.heeds, "follows",
        seated(to, looking ? "sits" : "looks", puppy.faces)));
    to.steps[0].rest = true;
    return { steps: to.steps, ends: to.steps[0].ms, done: Mail.copied(to.now) };
}

// Sat with its bag on and nothing to do, it blinks at most of its
// rests, by a `roll`, as it does sat at ease (Rests.blinks): shut, its
// lids half down and open, each held as long as hers in place.
function blinks(to, roll) {
    if (!sat(to.now.puppy, ["sits"]) || roll >= BLINKS) {
        return;
    }
    const faces = to.now.puppy.faces;
    levelled(to, () => {
        for (const [how, frames] of [["shuts", Rests.HELD.shuts], ["lids", Rests.HELD.lids],
            ["sits", 1]]) {
            Mail.show(to, frames, "blinks", seated(to, how, faces));
        }
    });
}

// Where it waited for her (waits()), its one wag as she's whole on her
// new top, which is its "now": sat, its tail the other way, and back
// as it gets up; stood, the other way and back (Rests.halts). Nothing
// where it didn't wait, so a way planned again as it goes has none.
function hails(to) {
    if (!to.now.puppy.waits) {
        return;
    }
    const { faces } = to.now.puppy;
    if (sat(to.now.puppy)) {
        Mail.show(to, Mail.HELD.halts, "follows", seated(to, "wags", faces));
    } else {
        Rests.halts(to, "follows", {});
    }
    to.now.puppy = Mail.posed(to.now.puppy.pose, to.now.puppy.x, "laden", faces);
}

// Sat with its bag on, it's up through the drawing it sat down by and
// stood a moment, or where it `turns` at once straight into that.
function rouses(to, turns) {
    if (!sat(to.now.puppy)) {
        return;
    }
    const { x, faces } = to.now.puppy;
    Mail.show(to, Mail.HELD.eases, "follows", seated(to, "downs", faces));
    Rounds.stood(to, x, faces);
    if (!turns) {
        Mail.show(to, Mail.HELD.stands, "follows", {});
    }
}

// Sat with its bag on on whichever top, it's up and stood (rouses()).
function unseats(to) {
    if (sat(to.now.puppy)) {
        levelled(to, () => rouses(to));
    }
}

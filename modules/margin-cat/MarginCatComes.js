// How the margin's puppy comes in behind her as she moves between
// workspaces (Joel, 2026-12-15: "i also think he should have like a
// mailbag and follow after the kitty when I move windows and shit like
// that"; 2026-12-16: "the puppy needs more attention on the quality of
// its animations and natural flow of what it does"). The workspace it
// was on slid off with it, and it came only once she sat on the next,
// seconds after her. Now it's in over the end of her new top she came
// by while she walks her last stretch along it, its bag on, and trails
// her at her pace to the bag's place by her seat, where it halts as she
// sits: the pair arrive together, as they left. And how it comes to
// her along the tops where her own top's end is out in the screen
// (Joel, 2026-12-16 19:24Z: "the puppy is not racing across the screen,
// he jumps up and down from the top"): in over the screen's edge onto
// the nearest top that ends beside it, and along the tops to her as it
// goes after her on them. Imported as Comes.
.pragma library
.import "MarginCatFollows.js" as Follows
.import "MarginCatHops.js" as Hops
.import "MarginCatLeaps.js" as Leaps
.import "MarginCatLetters.js" as Letters
.import "MarginCatMail.js" as Mail
.import "MarginCatRests.js" as Rests
.import "MarginCatRounds.js" as Rounds
.import "MarginCatTrots.js" as Trots
.import "MarginCatWaits.js" as Waits

// The frames of each hold it's unseen in before it comes, every one a
// hold the script may stop at, so a seat she changes her mind about
// plans its coming anew.
const EACH = 6;
// The longest its coming along the tops may take, in ms: a cap and not
// its pace, past which it drops in beside her as it did. With the
// laying out after it, under two and a half seconds however many the
// letters, the last of them lies still inside the eight and a half
// seconds no coming's news may take. Five seconds at ten pixels a
// frame; at the six it runs at now the far end of his laptop's widest
// top and his desk's are over that, so six (E6N55C, 2026-12-18).
const LONGEST = 6000;
// How long, in ms, its way in or out waits on her screen to say every
// top on the glass (seeks()): a daemon slow to answer leaves it the way
// it had before, and a coming's news inside its eight and a half seconds.
const SCOUTS = 400;
// The furthest it bounds between her top's end and the screen's edge
// with no top between, in the screen's pixels, what the eye crosses,
// and the most frames such a bound is in the air at its gallop: a
// window alone on its workspace sits mid-glass on his niri
// (`always-center-single-column`), a half 384 pixels from each edge of
// his laptop's screen and two thirds 267, and it dropped in and sprang
// out there (Joel, 2026-12-16 19:24Z: "the puppy is not racing across
// the screen, he jumps up and down from the top"), and a third 501,
// the longest: 0.9 s in the air. His desk's half, 451 pixels, is
// within both; past either, as a third alone on his desk, it drops yet.
const BOUND = { most: 502, frames: 54 };
// How far short of the end it leaves by it waits to go round by the
// screen's edge (rounds()): the ground its gallop takes from a stand to
// its bolt (Trots.banded), so it's at its run as it goes over the edge.
const RUNS = Trots.HURRIES + Trots.SLOWS + Trots.QUICKENS;

// Whether it can come in behind her, her square at `place` on her way
// to her seat to be, the ledge laid `at` it (as Letters.laid takes it):
// she's whole on that seat's top and walking to it, so the end she came
// by is the one behind her; that end is the screen's edge or within a
// bound of it (Rounds.LEAPS), since nothing comes out of bare desktop
// at a window's corner; it's no corner's clear line; and her top has
// room on that side for the pile, the bag and the puppy, which never
// passes her. It gives the `side` the pile lies on, the one she came
// from, and how far out `her` middle is from her seat there; null where
// it can't, and it comes once she sits, as ever (Rounds.comes). Coming
// already by the side it `kept`, it comes on however she walks.
function heads(at, place, kept) {
    if (!at.seat || !place) {
        return null;
    }
    const off = place.x - at.seat.x;
    const side = kept || Math.sign(off);
    if (side === 0) {
        return null;
    }
    const next = Letters.laid(Object.assign({}, at, { side }));
    const her = (off * side) / next.pixel;
    if (kept) {
        return { side, her };
    }
    const whole = Math.abs(place.y - at.seat.y) < 0.5 && her > 0
        && her + Letters.SQUARE / 2 <= next.ends + 0.5;
    const roomy = next.ends >= Letters.REACH && !next.closed.ends
        && next.screen.ends <= Rounds.LEAPS + 0.5;
    return whole && roomy ? { side, her } : null;
}

// It comes in behind her by the `chase`: how far out `her` middle is,
// her `pace`, the ms `left` till she sits, and whether somebody is
// `waited` on, whose letter is in its jaws from the first. Unseen until
// its way keeps the bag's place behind her all along (Follows.paces),
// it's in over the end of her top, from behind the screen's edge where
// her top goes to it and in a jump over the gap where it doesn't, the
// one it makes from top to top after her (Follows.jumps), and trails
// her at her pace, galloping first only
// where she's further ahead than Trots.FAR; it halts at the bag's
// place with its bag on, its hail, where the script may stop, and lays
// the pile out once she has sat (Posts.shows).
function trails(to, chase) {
    const { now } = to;
    const bears = Boolean(chase.waited);
    const tick = Trots.TICK * to.slow;
    const end = Rounds.ended(to, 1);
    // Its jump is counted from where it's whole past the screen's edge.
    const edge = end.past + Math.max(0, end.gap);
    const gaps = end.gap > 0 ? [{ from: end.past, to: edge }] : [];
    // Each way is made once and kept where its plan is cut short (Rests.kept).
    to.plans = to.plans ?? Rests.plans(Infinity);
    const scope = `trails ${JSON.stringify([edge, gaps, bears, tick, to.screen])}`;
    const her = { tick, out: chase.her, pace: chase.pace ?? Trots.STEP,
        sits: Math.max(0, chase.left / tick), plans: to.plans, scope };
    // Its way in has no stand to set off from, so it's her pace all the
    // way or, with no trot asked `out` from its start, its gallop down
    // to its trot that far `back` from its stop (Trots.far).
    const hurried = (out, back) => Rests.kept(to.plans, `${scope}${her.pace} ${out > 0
        ? "trots" : Math.max(Trots.HURRIES, back)}`, () => {
        const after = out > 0 ? { most: 1, pace: her.pace }
            : { from: Math.max(Trots.HURRIES, back), pace: her.pace };
        const paced = Object.assign(Rounds.gaited(bears, to),
            { stops: true, settles: true, slowdown: to.slow, trails: after });
        return Follows.jumps(to, Trots.way(edge, Mail.OVER, paced), gaps, bears);
    }, Rests.costs(edge));
    now.puppy = Mail.posed(Mail.DRAWN.posts[Trots.STOOD], edge, "laden");
    const { wait, way } = Follows.paces(edge, her, hurried);
    now.puppy = null;
    for (let more = Math.round(wait); more > 0; more -= EACH) {
        Mail.show(to, Math.min(more, EACH), "trails", {});
        to.steps[to.steps.length - 1].rest = true;
    }
    now.held = bears ? Mail.jaws(Mail.OVER, Mail.CARRIED) : null;
    Rounds.stood(to, Mail.OVER, -1);
    to.steps.push({ ms: Trots.lasts(way), beat: "follows", way, bears, past: end.gap > 0 ? 1 : 0,
        stands: Mail.copied(now), rest: false });
    Rests.halts(to, "hails", {});
    to.steps[to.steps.length - 1].rest = true;
}

// Its way in along the tops to her seat, the ledge as it `lies` there
// (Letters.laid) and laid `at` it, over the `tiles` of her workspace
// whole on the glass. Null where her own top ends within a bound of
// the screen's edge on the pile's side, or at the corner's line: it
// comes over that end as ever (Rounds.way). Else it's in by the top
// that ends within a bound of that edge, the nearest her top's height
// first, where a way from that top's end to her serves (Hops.heads):
// the `puppy` as it's counted from her seat where its drawing is whole
// past the screen's edge, `lifted` as far as that top is over hers; its
// `legs` from there, the first with the gap from the edge to jump; and
// her `pace`, which its trot keeps here too. With no such top, where
// the edge is within its bound of her own top's end (bounds()), it's in
// by that one `bound`, in the air from the edge.
function enters(lies, at, tiles) {
    if (!lies || !at.seat || !at.column || !tiles || lies.closed.ends
        || lies.screen.ends <= Rounds.LEAPS + 0.5) {
        return null;
    }
    const out = px => ((px - lies.middle) * lies.side) / lies.pixel;
    const edge = lies.ends + lies.screen.ends;
    const ended = tile => Math.max(out(tile.left), out(tile.left + tile.width));
    const up = tile => Math.round((at.column.top - tile.top) / lies.pixel);
    const beside = tiles.filter(tile => !tile.floats && tile.width / lies.pixel >= Hops.WIDE
        && edge - ended(tile) <= Rounds.LEAPS + 0.5)
        .sort((one, other) => Math.abs(up(one)) - Math.abs(up(other)));
    for (const tile of beside) {
        const gap = Math.max(0, edge - ended(tile));
        const stood = { x: Math.round(ended(tile)) - Letters.SQUARE, faces: -1, lifted: up(tile),
            past: 1 };
        const found = Hops.heads(lies, at, stood, { tiles, perch: tile });
        if (found !== null && found.side === lies.side && !found.legs[0].hops) {
            const jumped = gap > 0.5 ? [{ from: ended(tile), to: edge }] : [];
            const first = Object.assign({}, found.legs[0],
                { gaps: jumped.concat(found.legs[0].gaps ?? []) });
            return { puppy: Object.assign({}, stood, { x: Math.round(ended(tile) + gap) }),
                legs: [first].concat(found.legs.slice(1)), pace: Trots.hers(lies.pixel) };
        }
    }
    // No window between her top's end and the edge: in one bound from
    // past it onto her own top's end, where that's within its bound
    // (bounds()); it comes from under her top's level, where a window
    // would be in its way.
    const open = tiles.every(tile => ended(tile) <= lies.ends + 0.5);
    return open && bounds(lies) ? {
        puppy: { x: Math.round(edge), faces: -1, lifted: 0, past: 1 },
        legs: [{ runs: Mail.OVER, up: 0, gaps: [{ from: lies.ends, to: edge }] }],
        pace: Trots.hers(lies.pixel), bound: true } : null;
}

// Whether it can bound between the end of her top, the ledge as it
// `lies`, and the screen's edge beyond: no further over the glass than
// BOUND.most and no longer in the air at its gallop than BOUND.frames,
// its drawing whole on her top as it lands.
function bounds(lies) {
    const flies = Math.round((Trots.FLIES * Trots.hers(lies.pixel)) / Trots.STEP);
    return lies.ends >= Letters.REACH && lies.screen.ends * lies.pixel <= BOUND.most
        && (lies.screen.ends + Letters.SQUARE) / flies <= BOUND.frames;
}

// Whether the ledge as it `lies` has its room on her own top and that
// top goes to the screen's edge on the pile's side, or within a bound
// of it: its way in and out is over that end, and no other top's.
function owns(lies) {
    return Boolean(lies) && lies.ends >= Letters.REACH && !lies.closed.ends
        && lies.screen.ends <= Rounds.LEAPS + 0.5;
}

// Whether its way must be sought over other tops than hers: its way out,
// the pile lying as `held`, where that end of her top is out in the
// screen; its way in, with none lying (`held` null), where her own top
// reaches the edge on neither side (`rows`, as sided() takes them). Her
// screen hears every tile of the glass only while one of the two asks
// (MarginCat.travels; 2026-11-12: at rest the shell hears her own tile
// alone), so the ledge asks for as long as this and its way last, and
// plans the way once they're heard. On his laptop's two halves her own
// top reaches an edge, and nothing is asked.
function seeks(rows, held) {
    return held ? !held.closed.ends && held.screen.ends > Rounds.LEAPS + 0.5
        : !(owns(rows[1]) || owns(rows[-1]));
}

// The side of her the pile is laid on at a coming with none lying, of
// the ledge as it would lie on her right and on her left (`rows`, each
// Letters.laid there) at her seat `at`: the side a way in reaches the
// screen's edge by, since it comes over that edge to her and never
// round her. She sits at her top's middle, so both sides had the room
// and the pile was ever on her right, and wherever that end was out in
// the screen, as a lone column's is, it dropped in (Joel, 2026-12-16
// 19:24Z: "he jumps up and down from the top"). A side serves where
// the pile has its room and her own top goes to the edge or within a
// bound of it, or a top beside does (enters()), and less well where it's
// in by one long bound from the edge (bounds()): a side with ground all
// the way before one with none, and of two alike the one whose edge is
// nearer her; 0 where neither serves, and it's laid as ever
// (Letters.laid) and comes from above.
function sided(rows, at, tiles) {
    const serves = lies => {
        if (owns(lies)) {
            return 2;
        }
        const way = Boolean(lies) && lies.ends >= Letters.REACH && !lies.closed.ends
            ? enters(lies, at, tiles) : null;
        return way === null ? 0 : way.bound ? 1 : 2;
    };
    const edge = lies => lies.ends + lies.screen.ends;
    const [right, left] = [serves(rows[1]), serves(rows[-1])];
    if (right === left) {
        return right === 0 ? 0 : edge(rows[1]) <= edge(rows[-1]) ? 1 : -1;
    }
    return right > left ? 1 : -1;
}

// Its way out along the tops with nothing left for him, from the bag's
// place on the ledge as it `lies`, laid `at` her seat, over the `tiles`
// on the glass: null where her own top goes to the screen's edge on the
// pile's side or within a bound of it, since it goes out over that end
// (Rounds.way), and where no run of tops level with hers, each a leap
// from the last, ends at that edge or within a bound of it, nor the
// edge is within its one long bound of her top's end (bounds()), and it
// springs out as ever. Else how far `out` it runs, its drawing whole
// past the edge and on unseen for as far as it would slow in, so it's
// at its gallop as it leaves the glass; the `gaps` it jumps, the last
// the one to the edge; and her `pace`.
function exits(lies, at, tiles) {
    if (!lies || !at.seat || !at.column || !tiles || lies.closed.ends
        || lies.screen.ends <= Rounds.LEAPS + 0.5) {
        return null;
    }
    const way = edged(lies, at.column.top, tiles);
    return way && Object.assign({ out: Math.round(lies.ends + lies.screen.ends)
        + Letters.SQUARE + Trots.HURRIES, gaps: way.gaps, pace: Trots.hers(lies.pixel) },
    way.bound ? { bound: true } : {});
}

// The gaps it jumps between the screen's edge on the pile's side and
// the end of a top of her column whose top edge is at `top`, the ledge
// as it `lies` on that column, over the `tiles` on the glass: along the
// run of tops level with it, each a leap from the last, that ends at
// the edge or within a bound of it; or in the one long `bound` where
// no window stands between and the edge is within it (bounds()). Null
// where neither serves.
function edged(lies, top, tiles) {
    const out = px => ((px - lies.middle) * lies.side) / lies.pixel;
    const edge = lies.ends + lies.screen.ends;
    const spans = tiles.filter(tile => !tile.floats && Math.abs(tile.top - top) < 1)
        .map(tile => [out(tile.left), out(tile.left + tile.width)])
        .map(ends => ({ from: Math.min(ends[0], ends[1]),
            to: Math.min(edge, Math.max(ends[0], ends[1])) }))
        .filter(span => span.from > lies.ends - 0.5 && span.to - span.from >= Hops.WIDE)
        .sort((one, other) => one.from - other.from);
    const gaps = [];
    let ended = lies.ends;
    for (const span of spans) {
        if (span.from - ended > Rounds.LEAPS + 0.5) {
            break;
        }
        gaps.push({ from: ended, to: span.from });
        ended = span.to;
    }
    const run = gaps.length > 0 && edge - ended <= Rounds.LEAPS + 0.5;
    const open = tiles.every(tile =>
        Math.max(out(tile.left), out(tile.left + tile.width)) <= lies.ends + 0.5);
    if (!(run || (open && bounds(lies)))) {
        return null;
    }
    // No run of tops to the edge: one bound off her top's end to it.
    const over = run ? gaps.concat([{ from: ended, to: edge }])
        : [{ from: lies.ends, to: edge, falls: true }];
    return { gaps: over.filter(gap => gap.to - gap.from >= 1), bound: !run };
}

// Whether it goes round by the screen's edge between its ground and
// hers at another level, stood with its bag on as the `puppy` is on
// the ledge that `lies`, the ledge laid `at` her seat to be; `around`
// as Hops.heads takes it, its `perch` the ground it stands on: a row
// of her column, a top of another, or the floor (Grounds.floor). She
// climbs a column's side because she has claws, and a dog goes round:
// it sprang a window's height beside the side, a thing hoisted on a
// wire (a real niri, 2026-12-17; Joel, 2026-12-16 19:24Z: "the puppy is
// not racing across the screen"). So where its own ground and hers both
// reach the same edge of the screen, each over its own end, along
// level tops or in its one bound (edged()), it waits RUNS short of
// that end, runs out over the edge at its level and in at hers, never
// out by one edge and in by the other, up or down. It gives what
// Hops.heads does: the `side` the pile lies on next, that edge's; the
// `puppy` as it's counted from her seat; and its `legs`, the end it
// `leaves` by, its way `out` and its run in to the bag's place, by the
// nearer of two edges. Null where neither serves: it hops.
function rounds(lies, at, puppy, around) {
    const perch = around.perch;
    const apart = Boolean(lies && puppy && at.seat && at.column && around.tiles && perch)
        && Math.abs(perch.top - at.column.top) >= 1;
    const round = (side, ground, stood) => {
        const counted = Hops.counted(lies, at, puppy, side);
        const { next, out: off } = counted;
        const { x, lifted } = stood ?? counted;
        if (!next || next.ends < Letters.REACH || next.closed.ends) {
            return null;
        }
        const edge = next.ends + next.screen.ends;
        // Where its own ground ends on that side, no further than the edge.
        const ends = Math.min(edge, off(side > 0 ? ground.left + ground.width : ground.left));
        const reach = (top, from) => (edge - from <= Rounds.LEAPS + 0.5
            ? { gaps: [{ from, to: edge }].filter(gap => gap.to - gap.from >= 1) }
            : edged(Object.assign({}, next, { ends: from,
                screen: Object.assign({}, next.screen, { ends: edge - from }) }),
            top, around.tiles));
        const [his, hers] = [reach(ground.top, ends), reach(at.column.top, next.ends)];
        const end = Math.floor(ends - Letters.SQUARE);
        // On its own top yet: come to hers, it has no way round left.
        const on = Math.abs(lifted - (at.column.top - ground.top) / next.pixel) < 1;
        if (his === null || hers === null || x > end || !on) {
            return null;
        }
        const out = Math.round(edge) + Letters.SQUARE + Trots.HURRIES;
        return { side, far: edge - x,
            puppy: { x, faces: puppy.faces * lies.side * side, past: 1, lifted },
            legs: [{ runs: end, up: lifted, gaps: [], leaves: RUNS },
                { out, up: lifted, gaps: his.gaps, edge: Math.round(edge), bound: his.bound },
                { runs: Mail.OVER, up: 0, bound: hers.bound, from: Math.round(edge),
                    gaps: hers.gaps.map(gap => ({ from: gap.from, to: gap.to })) }] };
    };
    // Up from a ground that reaches no edge it drops forward off its end, down the gap
    // there as a hop falls (Hops.sinks), and goes round from the floor (E6N55C,
    // 2026-12-18: "he never springs up a window's height; up is always by going round").
    const drops = side => {
        const stands = Hops.counted(lies, at, puppy, side);
        const { x, lifted } = stands;
        const sunk = Hops.sinks(stands, at, around, side);
        const on = sunk && round(side, around.floor, sunk.under);
        return on ? { side, far: 2 * on.far + sunk.end - x + sunk.under.x,
            puppy: Object.assign({}, on.puppy, { x, lifted }),
            legs: [{ runs: sunk.end, up: lifted, gaps: [], falls: true }, sunk.fall]
                .concat(on.legs) } : null;
    };
    const nearer = ways => ways.filter(Boolean)
        .sort((one, other) => one.far - other.far)[0] ?? null;
    // Dropped already, as it waits for her there, its ground is the floor.
    const low = apart && around.floor ? Hops.counted(lies, at, puppy, 1) : null;
    const floored = low !== null && Math.abs(low.lifted
        - (at.column.top - around.floor.top) / low.next.pixel) < 1;
    const base = floored ? around.floor : perch;
    return apart ? nearer([round(1, base), round(-1, base)])
        ?? (floored ? null : nearer([drops(1), drops(-1)])) : null;
}

// Its way after her in sight where her way climbs (Hops.heads), round
// by the screen's edge where that serves (rounds()).
function climbs(lies, at, puppy, around) {
    return rounds(lies, at, puppy, around) ?? Hops.heads(lies, at, puppy, around);
}

// It goes out along the tops by its `way` (exits()), its bag on:
// turned from her through a step, from its stand into its gallop as it
// hurries after her, over each gap in a jump as it came in over them,
// and off over the screen's edge, never up to the screen's top (Joel,
// 2026-12-16 19:24Z: "he jumps up and down from the top"). Its jumps
// are those of its way in (Follows.jumps), which is told a way toward
// her, so this one is turned about for it and back.
function departs(to, way) {
    const bears = to.now.held !== null;
    const turned = to.now.puppy.faces < 0;
    if (turned) {
        Rounds.about(to, Mail.TURNED.away);
    }
    // Off her top's end in one bound, it's at its bolt by there.
    const within = way.bound ? way.gaps[0].from - Letters.SQUARE - to.now.puppy.x : undefined;
    const steps = Leaps.outward(to, way, { turned, within, up: 0 });
    to.steps.push({ ms: Trots.lasts(steps), beat: "goes", way: steps, bears, past: 1,
        stands: Mail.copied(to.now), rest: false });
    Object.assign(to.now, { puppy: null, held: null, seen: to.now.seen + (bears ? 1 : 0) });
}

// It comes to her along the tops by its `way` in (enters()), the
// letter somebody is `waited` on in its jaws from the first: in a jump
// from past the screen's edge onto the first top's end, which it lands
// from at its gallop with no stand (Waits.strides), to the end of its
// first leg; on her own top that's the bag's place, where it halts, its
// hail; from another it goes on by its legs as it goes after her on
// them (Leaps.goes), she sat, so it gallops each long stretch. Whether
// it did: not where that would take over LONGEST, and then nothing is
// added.
function arrives(to, way, waited) {
    const trial = Object.assign({}, to, { steps: [], now: Mail.copied(to.now) });
    const first = way.legs[0];
    trial.now.held = waited ? Mail.jaws(way.puppy.x, Mail.CARRIED) : null;
    Rounds.stood(trial, way.puppy.x, -1);
    Waits.strides(trial, way.puppy.lifted, first.runs, { gaps: first.gaps, lands: way.pace,
        within: way.bound ? first.gaps[0].from - Letters.SQUARE - first.runs : undefined });
    Waits.lifts(trial, 0, way.puppy.lifted);
    Waits.raised(trial.now, way.puppy.lifted);
    if (way.legs.length > 1) {
        Leaps.goes(trial, { legs: way.legs, her: 0, left: 0, pace: way.pace });
    } else {
        Rests.halts(trial, "hails", {});
        trial.steps[trial.steps.length - 1].rest = true;
    }
    if (trial.steps.reduce((ms, step) => ms + step.ms, 0) > LONGEST * to.slow) {
        return false;
    }
    for (const step of trial.steps) {
        to.steps.push(step);
    }
    Object.assign(to.now, trial.now);
    return true;
}

// Stood with its bag on away from the bag's place, as it is once her seat
// has moved along the top it stands on (Letters.onward), it trots there
// along the top, never out behind an end and in again: turned about first
// where that's behind it, and turned to her at the end where its way was
// out from her, each turn through a step where there's the ground for
// it (Mail.TURNED), so its trot is whole between them. It stands there a
// moment, where the script may stop, so a seat that moves again as it
// trots is followed from there, the bag on yet; and the letter it bears
// in its jaws goes with it all the way.
function follows(to) {
    const before = to.steps.length;
    const bears = to.now.held !== null;
    const paced = Object.assign(Rounds.gaited(bears, to), Rounds.stands(bears),
        { starts: true, stops: true, slowdown: to.slow });
    const trots = (out, how) => {
        const steps = Trots.way(to.now.puppy.x, out, Object.assign({}, paced, how));
        if (steps.length === 0) {
            return;
        }
        Rounds.stood(to, out, steps[0].facing);
        to.steps.push({ ms: Trots.lasts(steps), beat: "follows", way: steps, bears,
            stands: Mail.copied(to.now), rest: false });
    };
    const { x, faces } = to.now.puppy;
    const [, , off] = Mail.TURNED.away;
    const [, , on] = Mail.TURNED.round;
    if (faces > 0 ? x <= Mail.OVER - Mail.TURNS : x < Mail.OVER) {
        const turned = Mail.OVER - x >= (faces < 0 ? on - off : Mail.TURNS + on);
        if (faces < 0) {
            Rounds.about(to, turned ? Mail.TURNED.away : Mail.TURNED.spot);
        }
        trots(Mail.OVER - Mail.TURNS - (turned ? on : 0),
            { turned: turned && faces < 0, rounds: turned });
        Rounds.about(to, turned ? Mail.TURNED.round : Mail.TURNED.spot);
    } else if (x !== Mail.OVER || faces > 0) {
        const turned = faces > 0 && x - off >= Mail.OVER;
        if (faces > 0) {
            Rounds.about(to, turned ? Mail.TURNED.away : Mail.TURNED.spot);
        }
        trots(Mail.OVER, { turned });
    }
    if (to.steps.length > before) {
        Rounds.stood(to, Mail.OVER, -1);
        Rests.halts(to, "hails", {});
        to.steps[to.steps.length - 1].rest = true;
    }
}

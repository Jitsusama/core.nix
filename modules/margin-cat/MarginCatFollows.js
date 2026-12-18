// How the margin's puppy goes after her to another window (Joel, 2026-12-15: "i also think
// he should have like a mailbag and follow after the kitty when I move windows and shit
// like that"), so it reads as following and not as leaving and coming back: it packs the
// moment she sets off, in a hurry, the pile raked into the bag with one forepaw; it springs
// from where the bag was, and it drops beside her a beat after she sits, the pile laid out
// again as he saw it (Rounds.brings). The pile was gone twelve or thirteen seconds on a
// change of windows: it packed and stood until she was off its top, trotted out by an end
// of it, and came in by an end of her next only once she sat. Where her way is all along
// level tops it doesn't spring: it runs after her in sight and jumps the gaps she jumped
// (heads(), runs(); Joel, 2026-12-16: "the puppy, when moving across windows, needs to
// jump like the kitty instead of disappearing and reappearing"). And the forepaw's sweeps,
// of which that rake is one. MarginCatPosts.js plans with these. Imported as Follows.
.pragma library
.import "MarginCatLetters.js" as Letters
.import "MarginCatMail.js" as Mail
.import "MarginCatRests.js" as Rests
.import "MarginCatRounds.js" as Rounds
.import "MarginCatTrots.js" as Trots

// The most frames of sliding letters one sweep of its forepaw covers.
const SWEEP = 14;
// How many frames after she sits its feet touch down beside her: a quarter of a second, so
// it reads as catching up with her and her glance at its landing has something to turn to;
// it waits over the screen's top, unseen, for what its fall doesn't take of that. The frames
// its three drawings up off its seat are each held in its hurry. And how far behind her it
// falls in at her heel as it runs after her: where its trot down to its halt begins.
const BEAT = 15;
const UPS = [4, 7, 4];
const HEEL = Trots.HURRIES + Mail.OVER;
// Its jump over a gap between two tops as it runs after her, in the shape and time of hers
// (Joel, 2026-12-16: "the puppy, when moving across windows, needs to jump like the kitty
// instead of disappearing and reappearing"): the drawings of it, rising, tucked over the
// top and reaching as it comes down, with its bag on or with a letter in its jaws too, and
// how many rows off its ground that letter's top edge is in each, as glyphs.nix says of
// them; and how high it rises at the most and the least, in its pixels, which are half her
// cells, the gravity it comes down by, in pixels a second each second, as hers is
// (Ways.GRAVITY), and the fewest frames it's in the air, two for each drawing. Its pack
// hangs across its trunk (Joel, 2026-12-16 19:24Z: "the bag on his back doesn't look
// great"), so nothing stands over its head and each of the three has eleven rows `clear`
// over it with a letter in its jaws, and more without: under a screen's top with no room
// over its square, as a top window's is on his laptop, it rises its whole arc all the
// same, and where it would rise past them it's held there, its head never cut off by the
// screen's edge. tests/margin-cat-leaps.qml holds the rows to the drawings.
const JUMPS = {
    bag: { soars: "puppyPostingRising", rises: "puppyPostingLeaping",
        tucks: "puppyPostingTucked", reaches: "puppyPostingReaching",
        stoops: "puppyPostingFalling", jaws: {} },
    both: { soars: "puppyBearingLeaping", rises: "puppyBearingLeaping",
        tucks: "puppyBearingTucked", reaches: "puppyBearingReaching",
        stoops: "puppyBearingReaching",
        jaws: { soars: 0, rises: 0, tucks: 0, reaches: 1, stoops: 1 } }
};
const LEAPS = { rises: 10, least: 4, gravity: 800, frames: 6, clear: 11, low: 120 };
// How much further off her than the bag's place it keeps as it runs after her, by what
// it's told of her way, so it's never seen bearing down on her; to how many pixels it's
// found where its gallop to close on her comes down to its trot; and how many frames
// lacks() says for a way that comes too near her.
const CLEAR = 16;
const CLOSES = 4;
const NEAR = 4;

// Letters slide while the puppy does what the script already has it doing
// from step `from` on: the pile as it lies in each of `piles`, a frame
// each, laid over those drawings, so nothing on the ledge moves while it
// is still (Joel, 2026-12-16: "natural flow of what it does"). Where the
// drawings run out first, it stands as it stood for the rest.
function amid(to, from, piles) {
    const tick = Trots.TICK * to.slow;
    const laid = at => ({ lie: piles[Math.min(at, piles.length - 1)].slice(),
        shut: at < piles.length - 1 ? Letters.LIP : null });
    let next = 0;
    const spread = [];
    for (const step of to.steps.splice(from)) {
        const frames = Math.round(step.ms / tick);
        const slid = Math.max(0, Math.min(frames, piles.length - next));
        for (let at = 0; at < slid; at += 1, next += 1) {
            spread.push(Object.assign({}, step, { ms: tick, rest: false,
                stands: Object.assign(Mail.copied(step.stands), laid(next)) }));
        }
        if (frames > slid) {
            spread.push(Object.assign({}, step, { ms: (frames - slid) * tick,
                stands: Object.assign(Mail.copied(step.stands), laid(next - 1)) }));
        }
    }
    to.steps.push(...spread);
    Object.assign(to.now, laid(piles.length - 1));
    for (; next < piles.length; next += 1) {
        Mail.show(to, 1, to.steps[to.steps.length - 1].beat, laid(next));
    }
}

// Letters out from under the bag's lip to their `places` together, two
// pixels a frame, each stopping where it lies: the pile as it lies in
// each frame, the last with all of them home. Backwards, into the bag.
// For as many frames as a pile that closes up a `gap` as they come
// takes too, and never for none.
function spills(places, gap) {
    const frames = Math.max(1, Math.ceil(Math.max(Letters.UNDER - places[0], gap ?? 0)
        / Mail.PUSH));
    return Array.from({ length: frames }, (_, at) => places
        .map(place => Math.max(place, Letters.UNDER - Mail.PUSH * (at + 1))));
}

// It sweeps letters with a forepaw, stood at the bag, the letter it keeps in its jaws or
// none, so the letters that came and went by themselves have a paw on them (Joel,
// 2026-12-16: "natural flow of what it does"). Sweeping the pile in, as it lies in each of
// `piles`, a frame each, it reaches and draws back, twice for a long way, and they go from
// the first. Sweeping them `out` (Posts.slips) it's the same backwards: its paw drawn back
// as they start under the bag's lip, then reached, and they go before it to where they lie,
// its paw on them to the last frame. They used to be flicked out and slide on by themselves
// as it turned to go and sit, or spill out while it sat and wagged.
function sweeps(to, piles, out) {
    const [reaches, draws] = Mail.DRAWN.sweeps;
    const lead = Mail.HELD.sweeps;
    const twice = piles.length > SWEEP + (out ? lead : 0);
    const left = Math.max(2, piles.length - lead - (twice ? lead : 0));
    const first = twice ? Math.ceil(left / 2) : left;
    const from = to.steps.length;
    [lead, first].concat(twice ? [lead, left - first] : []).forEach((frames, at) => {
        const pose = (at % 2 === 0) === Boolean(out) ? draws : reaches;
        Mail.show(to, frames, "sweeps", { puppy: Mail.posed(pose, to.now.puppy.x) });
    });
    amid(to, from, piles);
}

// Stood at the bag, it rakes the whole pile in under the lip (sweeps()).
function rakes(to) {
    sweeps(to, spills(to.now.lie).slice(0, -1).reverse().concat([[]]), false);
}

// Whether it can go after her by the air: there's room over her top under the screen's for
// its drawing to be whole out of sight, and her top reaches the bag's place, where it
// springs and lands. Where not, it goes and comes by her tops' ends, as for new mail
// (Rounds.way).
function aloft(to) {
    return (to.screen?.top ?? 0) > 0 && to.ends > Mail.OVER;
}

// She has set off for another window, and it packs to go after her, a pile he has `seen`
// that many of: up off its seat and to the bag at its trot, a pixel a frame, where beside
// the pile it steps at half that (Trots.near; she's off, and it hurries), one rake of its
// forepaw for the pile, and the bag on with no stand after: it springs from there
// (Rounds.goes), no turn and no wag first. The letter it holds out goes with it in its jaws.
function packs(to, seen) {
    const up = [[Mail.DRAWN.settles, Mail.SETTLES], [Mail.DRAWN.squats, Mail.STANDS],
        [Mail.DRAWN.stands, Mail.STANDS]];
    to.brisk = Trots.PACES;
    if (to.now.puppy.set === "sat") {
        up.forEach(([pose, x], at) => {
            Mail.show(to, UPS[at], "packs", { puppy: Mail.posed(pose, x) });
        });
    } else {
        Mail.rises(to, "packs");
    }
    Mail.walks(to, Mail.OVER, "packs");
    to.brisk = false;
    if (to.now.lie.length > 0) {
        rakes(to);
    }
    // The letter in its jaws is in sight yet, and none of those seen so far.
    Rounds.loads(to, seen - Mail.count(to.now), true);
}

// It lands beside her where she sits next, at the bag's place and facing
// her: dropped from over the screen's top (Rounds.drops) so its feet
// touch down BEAT after she sat, the letter somebody is `waited` on for
// in its jaws; its landing is its hail, which she glances at; and it
// sets the bag down at once.
function lands(to, waited) {
    const drop = Rounds.drops(to, { x: Mail.OVER, facing: -1 }, waited, false);
    const fall = drop.slice(0, -1);
    const wait = Math.max(0, BEAT - fall.length) * Trots.TICK * to.slow;
    const over = Object.assign({}, fall[0], { ms: wait, y: to.screen.top });
    to.now.held = waited ? Mail.jaws(Mail.OVER, Mail.CARRIED) : null;
    Rounds.stood(to, Mail.OVER, -1);
    const flies = (steps, beat) => to.steps.push({ ms: Trots.lasts(steps), beat, way: steps,
        bears: waited, past: 0, stands: Mail.copied(to.now), rest: false });
    flies((wait > 0 ? [over] : []).concat(fall), "comes");
    flies(drop.slice(-1), "hails");
    Rounds.unloads(to);
}

// Whether it can run after her in sight, stood with its bag on as the `puppy` is on the
// ledge that `lies`, to her seat to be, the ledge laid `at` it (as Letters.laid takes it)
// over the `tops` her way crosses, each a tile's { left, top, width }: her way is all along
// level tops and over the gaps between, each top wide enough to land on, it stands whole on
// one, and her next top has room for it and the pile on the side it comes from, since it
// never passes her. It gives the `side` the pile lies on next, the `puppy` as it's counted
// from her seat there without a step (Letters.along), drawn `past` her top's end, and the
// `gaps` it jumps on its way, each from where the nearer top ends to where the further
// begins, in its pixels out from her middle; null where it can't, and it goes after her by
// the air (aloft()).
function heads(lies, at, puppy, tops) {
    if (!lies || !puppy || !at.seat || !tops) {
        return null;
    }
    const wide = Letters.SQUARE * lies.pixel;
    const stands = Letters.put(lies, puppy.x);
    const side = stands + wide / 2 < at.seat.x + at.wide / 2 ? -1 : 1;
    const next = Letters.laid(Object.assign({}, at, { side }));
    const out = px => (side > 0 ? px - next.middle : next.middle - px) / next.pixel;
    const x = Math.round(out(side > 0 ? stands : stands + wide));
    const spans = tops.map(top => {
        const ends = [out(top.left), out(top.left + top.width)];
        return { from: Math.min(ends[0], ends[1]), to: Math.max(ends[0], ends[1]) };
    }).sort((one, other) => one.from - other.from);
    const roomy = spans.every(span => span.to - span.from >= Letters.SQUARE)
        && spans.some(span => x >= span.from - 0.5 && x + Letters.SQUARE <= span.to + 0.5);
    if (!roomy || Math.abs(lies.y - next.y) >= 0.5 || x < Mail.OVER
        || next.ends < Letters.REACH) {
        return null;
    }
    const gaps = spans.slice(1).map((span, nth) => ({ from: spans[nth].to, to: span.from }))
        .filter(gap => gap.to - gap.from >= 1 && gap.from >= Mail.OVER && gap.to <= x);
    return { side, gaps,
        puppy: { x, faces: puppy.faces * lies.side * side, past: 1 } };
}

// The fastest pace of a `run` of steps, in its pixels a frame of `tick`.
function fastest(run, tick) {
    return Math.max.apply(null, run.slice(1).map((step, nth) =>
        Math.abs(step.x - run[nth].x) / (step.ms / tick)));
}

// From its run up a gap between tops is taken in its stride (E6N55C, 2026-12-18), where
// it stood seven frames in its landing at each: the frames of its way from `from` to
// where its `rest` begins, `how.frames` or as many as hold each drawing whole, flying
// over the gap, then down on its forelegs, and gathered too where its push is next. At
// its run that's a bound in three, its push as long as its flight, four frames a drawing.
function strides(to, from, rest, how) {
    const tail = rest[0].pose === how.gallops[0] ? [2, 3] : [2];
    const each = how.frames < 3 * Trots.HOLDS ? Trots.TURNS : Trots.HOLDS;
    const frames = Math.max(how.frames, each * (tail.length + 1));
    const flown = frames - each * tail.length;
    const pushed = each > Trots.TURNS ? Math.floor(flown / 2) : 0;
    return Array.from({ length: frames }, (_, frame) => {
        const left = Math.ceil((frames - frame) / each);
        const share = (frame + 0.5) / flown;
        return Rounds.held(to, 1, { facing: rest[0].facing, pose: how.gallops[frame < pushed
            ? 0 : left > tail.length ? 1 : tail[tail.length - left]],
            x: from - Math.round(((from - rest[0].x) * (frame + 1)) / (frames + 1)),
            y: Math.max(0, Math.round(4 * LEAPS.least * share * (1 - share))) });
    });
}

// Its way's `steps` (Trots.way) with a jump over each of the `gaps` on
// it, as hers is: off the ground as its drawing comes over the further
// top's end, down as it's whole on the nearer, an arc as a thing thrown
// makes, as long as falling its height takes and never slower over the
// ground than it came; rising, tucked for a fifth of it about the top
// and reaching down (Posed.aloft), then its landing. At its gallop it
// takes off from its push or its gather and comes down into its gather.
function jumps(to, steps, gaps, bears) {
    const drawn = bears ? JUMPS.both : JUMPS.bag;
    const landed = bears ? Rounds.ALOFT.both : Rounds.ALOFT.bag;
    const paced = Rounds.gaited(bears, to);
    const [pushes, flies, lights, gathers] = paced.gallops;
    const calmed = pose => (pose === flies || pose === paced.canters[1] ? pushes
        : pose === lights ? gathers : pose);
    const tick = Trots.TICK * to.slow;
    let run = steps;
    for (const gap of gaps.slice().sort((one, other) => other.from - one.from)) {
        const land = gap.from - Letters.SQUARE;
        const off = run.findIndex(step => step.x < gap.to);
        const on = run.findIndex(step => step.x < land);
        if (off < 0 || on < 0) {
            continue;
        }
        const from = off > 0 ? run[off - 1].x : to.now.puppy.x;
        const before = off > 1 ? run[off - 2].x : to.now.puppy.x;
        // A bound over more than a gap between tops, as between her top
        // and the screen's edge (Comes.bounds), is as long in the air as
        // the fastest pace of its way takes, in as out: off her top's end
        // it's at its run yet, and at that it hung a second and a half
        // over the gap. It rises as far as there's room, and with too
        // little for its arc it comes from LEAPS.low under her ground at
        // the most, or `falls` away so far (Trots.arcs): flat, it was fired
        // along a wire. A gap at its way's start is at the pace it comes to.
        const long = gap.to - gap.from > Rounds.LEAPS + 0.5;
        const pace = long && run.length > 1
            ? Math.max(fastest(run, tick), Trots.FLIES * (to.glass ?? 1))
            : off > 0 ? Math.abs(from - before) / (run[off - 1].ms / tick)
                : fastest(run.slice(0, on + 1), tick);
        const ground = from - land;
        const up = Trots.launched(run.slice(0, off), calmed, tick);
        const rest = Trots.strode(Trots.alit(run.slice(on), long ? land : null,
            { tick, glass: to.glass ?? 1 }), paced);
        for (let nth = 0; nth < rest.length && rest[nth].pose !== calmed(rest[nth].pose);
            nth += 1) {
            rest[nth] = Object.assign({}, rest[nth], { pose: gathers });
        }
        if (!long && pace > Trots.RUNS * (to.glass ?? 1) - 0.5) {
            run = up.concat(strides(to, from, rest,
                { gallops: paced.gallops, frames: Math.ceil(ground / pace) - 1 }), rest);
            continue;
        }
        const most = Math.round(2 * Math.sqrt((2 * LEAPS.rises) / LEAPS.gravity) * 60);
        const frames = Math.max(LEAPS.frames,
            Math.min(long ? ground : most, Math.ceil(ground / Math.max(pace, Rounds.BOUNDS))));
        const fallen = (LEAPS.gravity * (frames / 60) * (frames / 60)) / 8;
        const room = Math.max(0, (to.screen?.top ?? Infinity) - Letters.SQUARE);
        const high = long ? Math.max(LEAPS.rises, Math.min(fallen, room + LEAPS.clear))
            : Math.min(LEAPS.rises, Math.max(LEAPS.least, fallen));
        const facing = run[off].facing;
        const arc = long ? Trots.arcs(frames, high,
            { gravity: LEAPS.gravity, low: LEAPS.low, falls: Boolean(gap.falls) }) : null;
        const peak = arc?.peak ?? 0.5;
        const air = Array.from({ length: frames }, (_, frame) => {
            const share = (frame + 0.5) / frames;
            const part = Trots.aired(share, peak, frames);
            return Rounds.held(to, 1, { pose: drawn[part], facing,
                jaws: bears ? drawn.jaws[part] : undefined,
                x: from - Math.round((ground * (frame + 1)) / frames),
                y: arc ? arc.ys[frame]
                    : Math.min(Math.round(4 * high * share * (1 - share)), room + LEAPS.clear) });
        });
        const down = Rounds.held(to, Rests.spread(to, Rounds.AIRS.lands, 1),
            { pose: landed.lands, x: land, facing, jaws: landed.jaws.lands });
        run = up.concat(air, long ? [] : [down], rest);
    }
    return run;
}

// How many frames more a `way` begun `wait` frames from now must wait
// to keep off `her`, who is `out` that far from her seat now and `sits`
// that many frames from now, by what her plan said: none where it's
// never within CLEAR of the bag's place behind her as she walks and
// stops no sooner than BEAT after she sits.
function lacks(way, wait, her) {
    let frames = wait;
    for (const step of way) {
        frames += step.ms / her.tick;
        const ahead = her.sits > 0 ? her.out * Math.max(0, 1 - frames / her.sits) : 0;
        if (frames < her.sits && step.x - ahead < Mail.OVER + CLEAR) {
            return NEAR;
        }
    }
    return Math.max(0, Math.ceil(her.sits + BEAT - frames));
}

// Whether a `way` begun `wait` frames from now keeps to `her` pace wherever she walks
// within HEEL ahead of it, by what her plan said: it's faster only further behind her
// than that, to close, in the air over a gap, or once she has sat, so it's never seen
// bearing down on her.
function trails(way, wait, her) {
    let frames = wait;
    let was = way[0]?.x ?? 0;
    for (const step of way) {
        const held = step.ms / her.tick;
        frames += held;
        const ahead = her.sits > 0 ? her.out * Math.max(0, 1 - frames / her.sits) : 0;
        const quick = step.y === 0 && (was - step.x) / held > her.pace + 1e-6;
        if (quick && frames < her.sits && step.x - ahead <= HEEL) {
            return false;
        }
        was = step.x;
    }
    return true;
}

// Packed and stood with its bag on, it runs after her in sight, along the tops she crossed
// and over each gap in a jump where she jumped it (jumps()), to the bag's place by her
// seat, where it halts, its hail, and the script may stop (Joel, 2026-12-16: "the puppy,
// when moving across windows, needs to jump like the kitty instead of disappearing and
// reappearing"). The `chase` says the `gaps` (heads()), how far out `her` middle is now,
// the ms `left` till she sits and whether it has just `landed`, when it's up out of its
// landing with no crouch. Turned to her first where it faced away, it watches her go and
// sets off so that it's never nearer her than the bag's place and never before her
// (lacks()); it runs first to close where she's further ahead than HEEL and then trails
// her at her `pace` (Trots.hers, trails(); E6N55C, 2026-12-18: "a dog that hurries to catch
// her up and then falls in behind her", where it kept whatever gap its pack left, a second
// late), and once she has sat it gallops to HURRIES short of its stop (Trots.between), no
// pile lying there yet: of the two it takes the way that's sooner there. The letter
// somebody waits on goes in its jaws all the way.
function runs(to, chase) {
    const begun = to.steps.length;
    const bears = to.now.held !== null;
    const stood = Mail.copied(to.now);
    const tick = Trots.TICK * to.slow;
    to.plans = to.plans ?? Rests.plans(Infinity);
    // Its wait and its way, turned to her first as said: `on` the spot, or
    // through a step, its run then whole from its first stride (Mail.TURNED).
    const sets = on => {
        to.steps.length = begun;
        Object.assign(to.now, Mail.copied(stood));
        if (stood.puppy.faces > 0) {
            Rounds.about(to, on);
        }
        const from = to.now.puppy.x;
        const turned = to.steps.slice(begun).reduce((ms, step) => ms + step.ms, 0);
        const her = { tick, out: chase.her, pace: chase.pace ?? Trots.STEP,
            sits: Math.max(0, (chase.left - turned) / tick) };
        const paced = Object.assign(Rounds.gaited(bears, to), Rounds.stands(bears),
            chase.landed ? { sets: null } : {}, { starts: true, stops: true,
            slowdown: to.slow, turned: to.steps.length > begun && on !== Mail.TURNED.spot });
        // A way is made once in a plan, kept where it's cut short (Rests.kept), named by its makings.
        const scope = JSON.stringify([from, her.pace, paced, chase.gaps, bears, tick, to.screen]);
        const hurried = (out, back) => Rests.kept(to.plans, `${scope}${out} ${back}`,
            () => jumps(to, Trots.way(from, Mail.OVER, Object.assign({ hurries:
                { out, back, pace: her.pace } }, paced)), chase.gaps, bears), Rests.costs(from));
        return paces(from, Object.assign(her, { plans: to.plans, scope }), hurried);
    };
    // Through a step where it sets off at once (Joel, 2026-12-16: "natural flow of what it
    // does"); with her to watch first, about where it stands, where it has a turn to make.
    const swung = sets(Mail.TURNED.away);
    const spins = stood.puppy.faces > 0 && Math.round(swung.wait) > 0;
    const { wait, way } = spins ? sets(Mail.TURNED.spot) : swung;
    Rests.watches(to, Math.round(wait));
    for (const step of to.steps.slice(begun)) {
        step.stands.puppy.past = 1;
    }
    if (way.length > 0) {
        Rounds.stood(to, Mail.OVER, -1);
        to.steps.push({ ms: Trots.lasts(way), beat: "follows", way, bears, past: 1,
            stands: Mail.copied(to.now), rest: false });
    }
    Rests.halts(to, "hails", {});
    to.steps[to.steps.length - 1].rest = true;
}

// Its way after `her` to the bag's place `from` that far out, and the frames it waits
// first, by the rules of runs(): `hurried` gives the way that trots at her pace for so far
// `out` from its start and gallops to so far `back` from its stop, and what `her` plans
// keep is asked for once (Rests.kept), named by her `scope`.
function paces(from, her, hurried) {
    const trot = hurried(from, 0);
    // Set off that many frames from now: at its trot till she sits and its gallop then, or,
    // where she's far enough ahead, at its gallop first, down to its trot the least way back
    // from its stop that keeps her pace behind her (trails()).
    const found = after => {
        const late = hurried(after >= her.sits ? 0
            : from - Trots.read(trot, (her.sits - after) * her.tick).x, 0);
        const leads = her.sits > after ? her.out * (1 - after / her.sits) : 0;
        if (after >= her.sits || from - leads <= HEEL) {
            return late;
        }
        let least = Trots.HURRIES;
        let most = from - Mail.OVER;
        while (most - least > CLOSES) {
            const back = Math.floor((least + most) / 2);
            if (trails(hurried(0, back), after, her)) {
                most = back;
            } else {
                least = back;
            }
        }
        const soon = hurried(0, most);
        return Trots.lasts(soon) < Trots.lasts(late) ? soon : late;
    };
    const planned = after => Rests.kept(her.plans,
        `${her.scope}${her.sits} ${her.out} ${after}`, () => found(after), 1);
    // Too near her yet, it waits NEAR frames more at a time till it isn't: how many, found
    // by halving (Rests.fewest), not one by one, each a search of ways. A walk of hers of
    // 24 s held the thread that hears Joel's keys nine seconds (0AC8C136, 2026-12-18).
    const near = at => at < her.sits && lacks(planned(at), at, her) === NEAR;
    let wait = 0;
    let way = planned(wait);
    for (let more = lacks(way, wait, her); more > 0 && wait < her.sits;
        more = lacks(way, wait, her)) {
        const waited = wait;
        wait += more === NEAR ? NEAR * Rests.fewest(n => !near(waited + NEAR * n),
            Math.ceil((her.sits - waited) / NEAR)) : more;
        way = planned(wait);
    }
    return { wait, way };
}

// Its run after her cut short where it `stands`, a drawing of its run on her ground, as she
// changes her mind: down through its halt's bands (Trots.far; E6N55C, 2026-12-18: "not a
// dead stop"), from a run gathered at her pace for four frames first, to a stand with no
// wag, since she isn't there to hail, where the script may stop, so it's set after her
// anew from there and never runs on, past her, to a seat she isn't bound for (Joel,
// 2026-12-15: "follow after the kitty"); no nearer that seat than the bag's place. It's
// drawn past her top's end yet, wherever that leaves it, and every drawing is its hail's,
// none its run's, so none is cut again.
function stops(stands, at) {
    const to = Mail.script(stands, at);
    const { x, faces, pose } = to.now.puppy;
    const bears = to.now.held !== null;
    const paced = Rounds.gaited(bears, to);
    const ran = paced.gallops.concat(paced.canters).indexOf(pose) >= 0;
    const on = Math.min(x - Mail.OVER, Trots.BRAKES * (ran ? 3 : 1));
    const way = faces > 0 || on < Trots.BRAKES ? [] : Trots.way(x, x - on, Object.assign(
        { stops: true, trails: { pace: Trots.STEP * to.glass }, slowdown: to.slow },
        paced)).map((step, nth) => (ran && nth < Trots.GALLOPS
        ? Object.assign(step, { pose: paced.gallops[Trots.GALLOPS - 1] }) : step));
    Rounds.stood(to, way.length > 0 ? x - on : x, faces);
    if (way.length > 0) {
        to.steps.push({ ms: Trots.lasts(way), beat: "hails", way, bears, past: 1,
            stands: Mail.copied(to.now), rest: false });
    }
    Mail.show(to, Mail.HELD.stands, "hails", {});
    to.now.puppy.past = 1;
    for (const step of to.steps) {
        step.stands.puppy.past = 1;
    }
    to.steps[to.steps.length - 1].rest = true;
    const ends = to.steps.reduce((ms, step) => ms + step.ms, 0);
    return { steps: to.steps, ends, done: Mail.copied(to.now) };
}

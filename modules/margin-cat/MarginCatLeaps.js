// How the margin's puppy goes after her in sight where her way climbs
// (Joel, 2026-12-16: "the puppy, when moving across windows, needs to
// jump like the kitty instead of disappearing and reappearing"): packed,
// it goes to the end of its own top that its way leaves by and waits
// there, sat where the wait is long, since a dog that waits sits, its
// head going after her; and once she's whole on her new top it wags
// once and goes by the legs MarginCatHops.js found: a run along a top, a hop down
// or up beside a window's side, an arc to a window that floats, and the
// run to the bag's place beside her. It can't climb as she does;
// between the rows of its own column it goes round by the screen's
// edge where both tops reach it (Comes.rounds), and hops only where
// they don't. Imported as Leaps.
.pragma library
.import "MarginCatFollows.js" as Follows
.import "MarginCatHops.js" as Hops
.import "MarginCatLetters.js" as Letters
.import "MarginCatMail.js" as Mail
.import "MarginCatRests.js" as Rests
.import "MarginCatRounds.js" as Rounds
.import "MarginCatTrots.js" as Trots
.import "MarginCatWaits.js" as Waits

// How long a fall or a spring is, in ms, before it's drawn as its drop
// from above is, its bag and tail trailing up; and the frames it takes
// to come in on a top's end at the foot of a fall and to get out from
// under one as it springs. Before every hop it's squat her crouch's
// length (Mail.HELD.squats).
const LONG = 500;
const INS = 6;
const OUTS = 6;
// The frames it takes in under the window over a lower top, at the
// foot of a fall, and out from under it as it springs, no higher over
// that top meanwhile than its drawing has rows clear: over six frames
// its head was behind that window's corner for five of them (a real
// niri, 2026-12-17), since it's drawn under the windows.
const UNDER = 2;
// The fewest and the most frames it's off the glass as it goes round by
// the screen's edge (skirts()): out at the foot and in at the head a
// fifth of a second later is two dogs, and gone a second is a dog lost.
const HIDES = { least: 18, most: 48 };
// The rows each of a hop's drawings has clear over its ink, as
// Follows.LEAPS.clear has its jump's: under a screen's top with no room
// over its square each rises that far, its head never cut off: the
// fewest of each with its pack on and with a letter too, which
// tests/margin-cat-leaps.qml reads off the drawings.
const CLEAR = { gathers: 8, springs: 5, rises: Follows.LEAPS.clear,
    tucks: Follows.LEAPS.clear, reaches: Follows.LEAPS.clear, drops: 9, lands: 8 };

// One hop's drawings, a frame each (Rounds.held), as `leg` says it
// (Hops.heads): squat, then up to its top and down as a thing thrown
// goes, and its landing. Beside a side it's out to its lane as it
// leaves, straight down or up there, and in on the top's end only once
// it's over that top, or in its last frames at the foot of a fall; an
// arc goes straight across. It rises in its jump's drawings, or in its
// squat where it backs off an end, is tucked about the top, and comes
// down reaching; a long fall is its drop from above, its bag and tail
// trailing up, landed with the bag settling, and a long spring is its
// spring, gathered a beat longer.
function hop(to, leg, bears) {
    const air = bears ? Rounds.ALOFT.both : Rounds.ALOFT.bag;
    const jump = bears ? Follows.JUMPS.both : Follows.JUMPS.bag;
    const off = leg.from;
    const on = leg.to;
    // Toward her, or `faces` out where it drops on its way round (Comes.rounds).
    const facing = leg.faces ?? -1;
    const ceiling = to.screen.top - Letters.SQUARE;
    const top = Math.max(off.up, on.up) + leg.rises;
    const pull = Follows.LEAPS.gravity;
    const ups = Math.sqrt((2 * (top - off.up)) / pull);
    const downs = Math.sqrt((2 * (top - on.up)) / pull);
    const frames = Math.max(Follows.LEAPS.frames, Math.round(60 * (ups + downs)));
    const falls = on.up < off.up;
    const far = { falls: 1000 * downs >= LONG, springs: !falls && 1000 * ups >= LONG };
    const time = count => (count / frames) * (ups + downs);
    const high = count => off.up + pull * (ups * time(count) - (time(count) * time(count)) / 2);
    // Out as it leaves and in as it lands, beside a side.
    const over = Array.from({ length: frames }, (_, nth) => nth)
        .filter(nth => time(nth + 1) >= ups || high(nth + 1) >= on.up + Hops.CLEAR)[0] ?? 0;
    const sided = leg.hops !== "arcs";
    let ins = falls ? (sided ? UNDER : INS) : Math.max(INS, frames - over);
    let outs = falls ? Math.max(OUTS, Math.round(120 * ups)) : sided ? UNDER : OUTS;
    // Part under the window over the lower top, on its way in or out.
    const under = count => sided && (falls ? count > frames - ins && count < frames
        : count < outs);
    if (outs + ins > frames) {
        outs = Math.floor(frames / 2);
        ins = frames - outs;
    }
    const across = count => (leg.hops === "arcs" ? off.x + ((on.x - off.x) * count) / frames
        : count <= outs ? off.x + ((leg.lane - off.x) * count) / outs
        : count > frames - ins ? leg.lane + ((on.x - leg.lane) * (count - frames + ins)) / ins
        : leg.lane);
    // Tucked about its top, for no longer than it rises or falls.
    const tuck = Math.min(0.1 * (ups + downs), ups / 2, downs / 2);
    const crouched = leg.hops === "backs" && falls;
    const part = at => {
        if (at < ups - tuck) {
            return crouched ? "gathers" : far.springs ? "springs" : "rises";
        }
        if (at < ups + tuck && !crouched) {
            return "tucks";
        }
        return !far.falls ? "reaches" : (at - ups) / downs < 0.6 ? "drops" : "lands";
    };
    const drawn = {
        gathers: { pose: air.gathers, jaws: air.jaws.gathers },
        springs: { pose: air.springs, jaws: air.jaws.springs },
        rises: { pose: jump.rises, jaws: jump.jaws.rises },
        tucks: { pose: jump.tucks, jaws: jump.jaws.tucks },
        reaches: { pose: jump.reaches, jaws: jump.jaws.reaches },
        drops: { pose: air.drops[0], jaws: air.jaws.drops?.[0] },
        lands: { pose: air.drops[1], jaws: air.jaws.drops?.[1] }
    };
    const stood = (count, pose, where) => Rounds.held(to, count,
        { pose, x: where.x, y: where.up, facing, jaws: air.jaws[pose === air.lands
            ? "lands" : "gathers"] });
    const squat = Rests.spread(to, Mail.HELD.squats, 2);
    const flown = Array.from({ length: frames }, (_, nth) => {
        const name = part(time(nth + 0.5));
        const now = drawn[name];
        const arc = nth + 1 === frames ? on.up : Math.round(high(nth + 1));
        const low = Math.min(off.up, on.up) + CLEAR[name];
        return Rounds.held(to, 1, { pose: now.pose, facing, jaws: now.jaws,
            x: Math.round(across(nth + 1)),
            y: Math.min(arc, ceiling + CLEAR[name], under(nth + 1) ? low : arc) });
    });
    const settles = far.falls ? [Rounds.held(to, Rounds.AIRS.settles,
        { pose: air.settles, x: on.x, y: on.up, facing })] : [];
    // Dropped on its way round it lands running, no stand and no settle (drops()).
    return [stood(squat, air.gathers, off)].concat(flown, leg.faces && !leg.stops ? []
        : [stood(Rests.spread(to, Rounds.AIRS.lands, 1), air.lands, on)].concat(settles));
}

// How many frames more a script's steps from `from` on must wait to
// keep off `her` (Follows.lacks): none where it's never within the
// bag's place and Follows.CLEAR of her on her own top as she walks, by
// what her plan said, and stops no sooner than Follows.BEAT after she
// sits. On another top or in the air it's not beside her.
function lacks(to, from, her) {
    let frames = 0;
    for (const step of to.steps.slice(from)) {
        const { puppy } = step.stands;
        for (const on of step.way ?? [{ ms: step.ms, x: puppy.x, y: puppy.lifted ?? 0 }]) {
            frames += on.ms / her.tick;
            const ahead = her.sits > 0 ? her.out * Math.max(0, 1 - frames / her.sits) : 0;
            if (Math.abs(on.y) < 0.5 && frames < her.sits
                && on.x - ahead < Mail.OVER + Follows.CLEAR) {
                return Follows.NEAR;
            }
        }
    }
    return Math.max(0, Math.ceil(her.sits + Follows.BEAT - frames));
}

// Stood or sat on another top than hers with no way to her from it, as
// where her mind changed while it waited, it goes after her by the air
// from where it stands: up from its seat, then its spring over the
// screen's top (Rounds.springs), in sight until it's whole over it.
function quits(to) {
    const up = Waits.levels(to);
    const begun = to.steps.length;
    const bears = to.now.held !== null;
    Waits.rouses(to);
    Waits.lifts(to, begun, up);
    const { x, faces } = to.now.puppy;
    const shim = { slow: to.slow,
        screen: Object.assign({}, to.screen, { top: to.screen.top - up }) };
    const steps = Rounds.springs(shim, { x, facing: faces }, bears)
        .map(step => Object.assign({}, step, { y: step.y + up }));
    to.steps.push({ ms: Trots.lasts(steps), beat: "goes", way: steps, bears, past: 1,
        stands: Waits.raised(Mail.copied(to.now), up), rest: false });
    Object.assign(to.now, { puppy: null, held: null, seen: to.now.seen + (bears ? 1 : 0) });
}

// Its run out along a top `how.up` over her ground by a `way` out
// (Comes.exits, or a leg of Comes.rounds): from its stand into its
// gallop, over each gap in a jump as it came in over them, and off over
// the screen's edge; `how.turned` out of a turn through a step, and at
// its bolt by `how.within` of its start where that's said. Its jumps
// are those of its way in (Follows.jumps), which is told a way toward
// her, so this one is turned about for it and back.
function outward(to, way, how) {
    const bears = to.now.held !== null;
    const from = to.now.puppy.x;
    // Landed running off its drop it's at its gallop from the first frame, no stand
    // and no slow start (E6N55C, 2026-12-18): its way is one begun its run-up back,
    // seen from where it landed on.
    const back = how.runs ? Trots.HURRIES + Trots.SLOWS + Trots.QUICKENS : 0;
    const flip = x => from + way.out - x - Letters.SQUARE;
    const flipped = run => run.map(step => Object.assign({}, step, { x: flip(step.x) }));
    const paced = Object.assign(Rounds.gaited(bears, to), { stops: false, slowdown: to.slow,
        turned: how.turned, trails: { from: Trots.HURRIES, pace: way.pace,
            within: how.runs ? back : how.within } });
    const shim = Object.assign({}, to, {
        now: Object.assign({}, to.now,
            { puppy: Object.assign({}, to.now.puppy, { x: flip(from) }) }),
        screen: Object.assign({}, to.screen, { top: to.screen.top - how.up }) });
    const gaps = way.gaps.map(gap => ({ from: flip(gap.to) + Letters.SQUARE,
        to: flip(gap.from) + Letters.SQUARE, falls: gap.falls }));
    const seen = Trots.way(from - back, way.out, paced).filter(step => step.x > from || !back);
    return flipped(Follows.jumps(shim, flipped(seen), gaps, bears))
        .map(step => Object.assign({}, step, { y: step.y + how.up }));
}

// Round by the screen's edge between two rows of its own column, by the
// legs Comes.rounds found, from where it waited on a top `up` over her
// ground: turned out through a step, at its gallop off its own top's
// end and over the edge, seen no further than whole past it; off the
// glass for as long as its bolt would take over the height between
// where it went out and where it comes in, within HIDES; and in over
// the edge at her top's level as on any way in (Comes.arrives), landed
// running, to the bag's place, where it halts, its hail.
function skirts(to, told, up) {
    const [end, out, back] = told.legs;
    const bears = to.now.held !== null;
    const begun = to.steps.length;
    const { pace } = told.her;
    const turned = to.now.puppy.faces < 0;
    if (turned) {
        Rounds.about(to, Mail.TURNED.away);
    }
    const way = outward(to, { out: out.out, gaps: out.gaps, pace },
        { turned, within: end.runs - to.now.puppy.x, up, runs: told.runs && !turned });
    const past = way.findIndex(step => step.x >= out.edge);
    const seen = past < 0 ? way : way.slice(0, past + 1);
    Rounds.stood(to, out.edge, 1);
    to.steps.push({ ms: Trots.lasts(seen), beat: "follows", way: seen, bears, past: 1,
        stands: Mail.copied(to.now), rest: false });
    Waits.lifts(to, begun, up);
    Rounds.stood(to, back.from, -1);
    Mail.show(to, HIDES.least, "follows", {});
    const hid = to.steps[to.steps.length - 1];
    hid.stands.puppy.past = 1;
    // In at its gallop until its halt's own paces slow it (E6N55C, 2026-12-18): it's
    // never there before her, since it sets off no sooner than that lets it (goes()).
    Waits.strides(to, back.up, back.runs, { gaps: back.gaps, lands: pace,
        within: back.bound ? back.gaps[0].from - Letters.SQUARE - back.runs
            : Trots.HURRIES + Trots.SLOWS + Trots.QUICKENS });
    const [first] = to.steps[to.steps.length - 1].way;
    const bolt = Math.round((Trots.BOLTS * pace) / Trots.STEP);
    const high = Math.abs(seen[seen.length - 1].y - first.y);
    hid.ms = Math.max(HIDES.least, Math.min(HIDES.most, Math.round(high / bolt)))
        * Trots.TICK * to.slow;
    Rests.halts(to, "hails", {});
}

// To its row's end to drop off it on its way round, a dog leaving in a hurry after
// her (E6N55C, 2026-12-18): at its canter from its wind-up, three pixels a frame then
// its run's four, with no slow start and no stop at the end; out of a turn it has just
// `turned` through a step, no wind-up. Its way is one begun a run-up back, seen from
// where it stands on. It answers the pace it's at as it comes to the end.
function canters(to, out, up, turned) {
    const bears = to.now.held !== null;
    const from = to.now.puppy.x;
    const facing = out > from ? 1 : -1;
    const paced = Object.assign(Rounds.gaited(bears, to), { stops: false, slowdown: to.slow,
        turned: true, trails: { from: Trots.HURRIES, pace: Trots.STEP, most: 3 } });
    const run = Trots.way(from - facing * Trots.HURRIES, out, paced)
        .filter(step => (step.x - from) * facing > 0);
    const steps = (turned ? [] : [Rounds.held(to, Trots.SETS.crouches, { facing,
        pose: Rounds.stands(bears).sets, x: from - facing * Trots.SETS.back })])
        .concat(run).map(step => Object.assign({}, step, { y: step.y + up }));
    Rounds.stood(to, out, facing);
    to.steps.push({ ms: Trots.lasts(steps), beat: "follows", way: steps, bears, past: 1,
        stands: Mail.copied(to.now), rest: false });
    return run.length > 1 ? Math.abs(run[run.length - 1].x - run[run.length - 2].x) : 0;
}

// Off its row's end in its stride, as over a gap, where it came to it at a `pace`, no
// stand and no squat: one arc, a thing thrown that rises its stride's four pixels and
// goes on down to the floor under its hop's own gravity, so it's never still in the
// air; level across and then sunk from rest it hung there, a cartoon's (E6N55C,
// 2026-12-18). It crosses to the gap's lane while it's at or over its row's level,
// at its pace and eased to nothing, so no paw is through the top's corner, in its push
// and its flying drawing, and passes that level in its drop's.
function sails(to, leg, pace) {
    const bears = to.now.held !== null;
    const air = bears ? Rounds.ALOFT.both : Rounds.ALOFT.bag;
    const [pushes, flies] = Rounds.gaited(bears, to).gallops;
    const pull = Follows.LEAPS.gravity;
    const ups = Math.sqrt((2 * Follows.LEAPS.least) / pull);
    const over = Math.round(120 * ups);
    const all = ups + Math.sqrt(ups * ups + (2 * (leg.from.up - leg.to.up)) / pull);
    const frames = Math.max(over + 2, Math.round(60 * all));
    const span = leg.lane - leg.from.x;
    const held = Math.max(0, Math.min(over - 1, (2 * Math.abs(span)) / pace - over));
    const eased = count => {
        const more = Math.min(count, over) - held;
        return more <= 0 ? count : held + more * (1 - more / (2 * (over - held)));
    };
    return Array.from({ length: frames }, (_, nth) => {
        const time = (nth + 1) / 60;
        const drop = (time - 2 * ups) / (all - 2 * ups) < 0.6 ? 0 : 1;
        const last = nth + 1 === frames;
        return Rounds.held(to, 1, Object.assign({ facing: leg.faces,
            x: last ? leg.to.x : Math.round(leg.from.x + (span * eased(nth + 1)) / eased(over)),
            y: last ? leg.to.up : Math.round(leg.from.up + pull * time * (ups - time / 2)) },
        nth + 1 > over ? { pose: air.drops[drop], jaws: air.jaws.drops?.[drop] }
            : { pose: nth < Trots.HOLDS ? pushes : flies }));
    }).concat(leg.stops ? [air.lands, air.settles].map((pose, nth) => Rounds.held(to,
        nth ? Rounds.AIRS.settles : Rounds.AIRS.lands, { pose, facing: leg.faces,
            x: leg.to.x, y: leg.to.up, jaws: nth ? undefined : air.jaws.lands })) : []);
}

// Its legs played from where it stands, after watching her go `wait`
// frames more: up from its seat, each run turned to first where it
// faces the other way, through a step into its trot (Mail.TURNED),
// with a jump over each gap (Follows.jumps), and at the end it's to
// turn at, turned to face the window and straight down into its squat,
// no stand either side of that turn where it sat there (Joel,
// 2026-12-16: "natural flow of what it does"); each hop (hop()); and
// on her top its run after her to the bag's place as on any top
// (Follows.runs), by where her plan has her as it lands.
function plays(to, chase, wait) {
    let up = Waits.levels(to);
    let mark = to.steps.length;
    const begun = mark;
    const bears = to.now.held !== null;
    const flush = () => {
        Waits.lifts(to, mark, up);
        mark = to.steps.length;
    };
    const spent = () => to.steps.slice(begun).reduce((ms, step) => ms + step.ms, 0)
        / chase.tick;
    const trots = (out, gaps, turned, rounds) => Waits.strides(to, up, out,
        { gaps, turned, rounds, hurries: { out: 0, back: 0, pace: chase.her.pace } });
    const faced = (way, on) => {
        const turns = to.now.puppy.faces !== way;
        if (turns) {
            Rounds.about(to, on);
        }
        return turns;
    };
    const [first] = chase.legs;
    let ran = 0;
    Waits.hails(to);
    Waits.rouses(to, wait === 0 && Boolean(first.turns) && to.now.puppy.faces > 0
        && to.now.puppy.x >= first.runs - Mail.TURNS);
    // Stood so long at its row before its way round by the floor, it turns to look
    // the way she went: no statue with its back to her (E6N55C, 2026-12-18: "he
    // WATCHES her"; it has no drawing of its head up). Not at a top's end it waited
    // at, where its hop is from where it stands.
    const turn = 2 * Mail.HELD.veers + Mail.HELD.turns;
    const looks = wait >= turn && Boolean(first.falls)
        && (chase.faces ?? to.now.puppy.faces) !== to.now.puppy.faces;
    if (looks) {
        Rounds.about(to);
    }
    Waits.still(to, wait - (looks ? turn : 0));
    for (const leg of chase.legs) {
        // Dropped to the floor on its way round, it goes round from there.
        if (leg.leaves) {
            flush();
            skirts(to, Object.assign({}, chase, { legs: chase.legs.slice(-3),
                runs: leg !== first }), up);
            return;
        }
        if (leg.hops) {
            flush();
            const steps = ran > 0 && leg.faces ? sails(to, leg, ran) : hop(to, leg, bears);
            Rounds.stood(to, leg.to.x, leg.faces ?? -1);
            up = leg.to.up;
            to.steps.push({ ms: Trots.lasts(steps), beat: "follows", way: steps, bears, past: 1,
                stands: Mail.copied(to.now), rest: false });
            continue;
        }
        const from = to.now.puppy.x;
        if (leg === chase.legs[chase.legs.length - 1]) {
            flush();
            const left = Math.max(0, chase.her.sits - spent());
            Follows.runs(to, { gaps: leg.gaps, pace: chase.her.pace, left: left * chase.tick,
                landed: chase.legs.length > 1,
                her: chase.her.sits > 0 ? (chase.her.out * left) / chase.her.sits : 0 });
            mark = to.steps.length;
            return;
        }
        let turned = false;
        if (leg.turns) {
            // Out to the end, less the turn's own step, and about there,
            // its trot whole into the turn where there's ground for it.
            const [, , on] = Mail.TURNED.round;
            const rounds = from < leg.runs - Mail.TURNS - on;
            if (from < leg.runs - Mail.TURNS) {
                trots(leg.runs - Mail.TURNS - (rounds ? on : 0), [],
                    faced(1, Mail.TURNED.away), rounds);
            }
            faced(-1, rounds ? Mail.TURNED.round : Mail.TURNED.spot);
        } else if (leg.runs !== from) {
            turned = faced(leg.runs > from ? 1 : -1, Mail.TURNED.away);
        }
        if (to.now.puppy.x !== leg.runs && leg.falls) {
            ran = canters(to, leg.runs, up, turned);
        } else if (to.now.puppy.x !== leg.runs) {
            trots(leg.runs, leg.gaps, turned);
        }
    }
}

// Its `chase` as plays() takes it: her as her plan said, by the frame, and the way
// she went (`faces`). Its legs played whole cost a plan's turn as 2,000 pixels of way do.
const PLAYED = 20;
function chased(to, chase) {
    const tick = Trots.TICK * to.slow;
    return { legs: chase.legs, tick, faces: chase.faces, her: { tick, out: chase.her,
        pace: chase.pace ?? Trots.STEP, sits: Math.max(0, chase.left / tick) } };
}

// How many frames it watches her go before its legs, so it's never by her before
// she sits (lacks()): the fewest that does, or over `most` where none so few does. Its
// script counts how often its legs were `asked` for, which its case holds few; each
// answer is kept in its plans, and its ways with it, where it's cut short (Rests.kept).
function bides(to, told, most) {
    to.plans = to.plans ?? Rests.plans(Infinity);
    const scope = JSON.stringify([to.now, told.her, told.faces, told.legs.length]);
    const lack = after => Rests.kept(to.plans, `bides ${scope}${after}`, () => {
        to.asked = (to.asked ?? 0) + 1;
        const trial = Object.assign({}, to, { steps: [], now: Mail.copied(to.now) });
        plays(trial, told, after);
        return lacks(trial, 0, told.her);
    }, PLAYED);
    // Too near her yet, how many times Follows.NEAR frames more it waits is found by
    // halving, as its run's wait is (Follows.paces): each asking plays its legs whole.
    const { NEAR } = Follows;
    let wait = 0;
    for (let more = lack(0); more > 0 && wait <= most; more = wait <= most ? lack(wait) : 0) {
        const waited = wait;
        wait += more === NEAR ? NEAR * Rests.fewest(n => waited + NEAR * n > most
            || lack(waited + NEAR * n) !== NEAR, Math.floor((most - waited) / NEAR) + 1) : more;
    }
    return wait;
}

// Whether its whole way round by the floor has it by her no sooner than she sits,
// begun now or within LINGERS, 1.2 s it stands at its row and looks after her:
// then it has no wait to spend on the floor and goes it in one run, seen running all
// the way (E6N55C, 2026-12-18: "from the drop into his gallop along the floor, out
// over the edge, no stand, no hail on the floor, no slow start"; on his thirds it
// missed that by four frames and sat on the floor, by her three seconds after her;
// a bound nearer her common plan would flip it between the two on a hitch).
const LINGERS = 72;
function through(to, chase) {
    return bides(to, chased(to, chase), LINGERS) <= LINGERS;
}

// As she climbs it drops to the floor, the hop of its `chase`'s way round that
// follows its run to its top's end (Comes.rounds), and gallops along the floor to
// its run-up short of the screen's edge, where its way is found anew and it waits
// for her: the last place in sight before its round (E6N55C, 2026-12-18). It's off
// that end the one way it has, waiting for her or not (the same day: "one dog, one
// way down"): at its canter and over the end in its arc (plays()).
function drops(to, chase) {
    const [first, leg, end] = chase.legs;
    const up = to.now.puppy.lifted ?? 0;
    // Never past her: she on its own ground yet, further out than it, it stops the
    // bag's place short of her and waits there (Waits.waits).
    if (chase.over !== undefined && Math.abs(chase.over - up) < Letters.SQUARE
        && chase.her > to.now.puppy.x + Letters.SQUARE / 2) {
        Waits.waits(to, chase);
        return;
    }
    // Landed within its run-up of the edge already, it stands where it fell.
    const runs = end.runs - end.leaves > leg.to.x + Letters.SQUARE;
    plays(to, Object.assign(chased(to, chase),
        { legs: [first, Object.assign({ stops: !runs }, leg)] }), 0);
    const begun = to.steps.length - 1;
    if (runs) {
        Waits.strides(to, leg.to.up, end.runs - end.leaves, { gaps: [],
            lands: chase.pace ?? Trots.STEP,
            within: Trots.HURRIES + Trots.SLOWS + Trots.QUICKENS });
    }
    Waits.lifts(to, begun, leg.to.up);
    Waits.raised(to.now, leg.to.up);
    to.steps[to.steps.length - 1].rest = true;
}

// Packed and stood or sat with its bag on, it goes after her by its
// `chase`'s `legs` (plays()), to the bag's place by her seat, where it
// halts, its hail, and the script may stop. The `chase` says how far out
// `her` middle is now, the ms `left` till she sits and her `pace`, as
// Follows.runs takes them: it watches her go and sets off so that it's
// never nearer her than the bag's place on her top and never there
// before her (lacks()).
function goes(to, chase) {
    const told = chased(to, chase);
    plays(to, told, bides(to, told, told.her.sits + Follows.BEAT));
    to.steps[to.steps.length - 1].rest = true;
}

// How the margin's puppy goes after her to another window (Joel,
// 2026-12-15: "i also think he should have like a mailbag and follow
// after the kitty when I move windows and shit like that"), so it reads
// as following and not as leaving and coming back: it packs the moment
// she sets off, in a hurry, the pile raked into the bag with one forepaw;
// it springs from where the bag was, and it drops beside her a beat
// after she sits, the pile laid out again as he saw it (Rounds.brings).
// The pile was gone twelve or thirteen seconds on a change of windows:
// it packed and stood until she was off its top, trotted out by an end
// of it, and came in by an end of her next only once she sat. And the
// forepaw's sweeps, of which that rake is one. MarginCatPosts.js plans
// with these. Imported as Follows.
.pragma library
.import "MarginCatLetters.js" as Letters
.import "MarginCatMail.js" as Mail
.import "MarginCatRounds.js" as Rounds
.import "MarginCatTrots.js" as Trots

// The most frames of sliding letters one sweep of its forepaw covers.
const SWEEP = 14;
// How many frames after she sits its feet touch down beside her: a
// quarter of a second, so it reads as catching up with her and her
// glance at its landing has something to turn to; it waits over the
// screen's top, unseen, for what its fall doesn't take of that. And the
// frames its three drawings up off its seat are each held in its hurry.
const BEAT = 15;
const UPS = [4, 3, 3];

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
function spills(places) {
    const frames = Math.ceil((Letters.UNDER - places[0]) / Mail.PUSH);
    return Array.from({ length: frames }, (_, at) => places
        .map(place => Math.max(place, Letters.UNDER - Mail.PUSH * (at + 1))));
}

// It sweeps letters with a forepaw, stood at the bag, the letter it
// keeps in its jaws or none, so the letters that came and went by
// themselves have a paw on them (Joel, 2026-12-16: "natural flow of what
// it does"). Sweeping the pile in, as it lies in each of `piles`, a
// frame each, it reaches and draws back, twice for a long way, and they
// go from the first. With no `piles` it flicks them out: its paw drawn
// back, then reached, and they come from under the lip as it reaches
// (Posts.slips).
function sweeps(to, piles) {
    const [reaches, draws] = Mail.DRAWN.sweeps;
    const lead = Mail.HELD.sweeps;
    const twice = piles && piles.length > SWEEP;
    const left = piles ? Math.max(2, piles.length - lead - (twice ? lead : 0)) : lead + 2;
    const first = twice ? Math.ceil(left / 2) : left;
    const from = to.steps.length;
    [lead, first].concat(twice ? [lead, left - first] : []).forEach((frames, at) => {
        const pose = (at % 2 === 0) === !piles ? draws : reaches;
        Mail.show(to, frames, "sweeps", { puppy: Mail.posed(pose, to.now.puppy.x) });
    });
    if (piles) {
        amid(to, from, piles);
    }
}

// Stood at the bag, it rakes the whole pile in under the lip (sweeps()).
function rakes(to) {
    sweeps(to, spills(to.now.lie).slice(0, -1).reverse().concat([[]]));
}

// Whether it can go after her by the air: there's room over her top
// under the screen's for its drawing to be whole out of sight, and her
// top reaches the bag's place, where it springs and lands. Where not,
// it goes and comes by her tops' ends, as it does for new mail
// (Rounds.way).
function aloft(to) {
    return (to.screen?.top ?? 0) > 0 && to.ends > Mail.OVER;
}

// She has set off for another window, and it packs to go after her, a
// pile he has `seen` that many of: up off its seat and to the bag at
// its trot, a pixel a frame, where beside the pile it steps at half that
// (Trots.near; she's off, and it hurries), one rake of its forepaw for
// the pile, and the bag on with no stand after: it springs from there
// (Rounds.goes), no turn and no wag first. The letter it holds out goes
// with it in its jaws.
function packs(to, seen) {
    const up = [[Mail.DRAWN.settles, Mail.SETTLES], [Mail.DRAWN.squats, Mail.STANDS],
        [Mail.DRAWN.stands, Mail.STANDS]];
    to.brisk = true;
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

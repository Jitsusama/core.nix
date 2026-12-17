// How the margin's puppy comes in behind her as she moves between
// workspaces (Joel, 2026-12-15: "i also think he should have like a
// mailbag and follow after the kitty when I move windows and shit like
// that"; 2026-12-16: "the puppy needs more attention on the quality of
// its animations and natural flow of what it does"). The workspace it
// was on slid off with it, and it came only once she sat on the next,
// seconds after her. Now it's in over the end of her new top she came
// by while she walks her last stretch along it, its bag on, and trails
// her at her pace to the bag's place by her seat, where it halts as she
// sits: the pair arrive together, as they left. Imported as Comes.
.pragma library
.import "MarginCatFollows.js" as Follows
.import "MarginCatLetters.js" as Letters
.import "MarginCatMail.js" as Mail
.import "MarginCatRests.js" as Rests
.import "MarginCatRounds.js" as Rounds
.import "MarginCatTrots.js" as Trots

// The frames of each hold it's unseen in before it comes, every one a
// hold the script may stop at, so a seat she changes her mind about
// plans its coming anew.
const EACH = 6;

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
    const her = { tick, out: chase.her, pace: chase.pace ?? Trots.STEP,
        sits: Math.max(0, chase.left / tick) };
    // Its jump is counted from where it's whole past the screen's edge.
    const edge = end.past + Math.max(0, end.gap);
    const gaps = end.gap > 0 ? [{ from: end.past, to: edge }] : [];
    // Its way in has no stand to set off from, so it's her pace all the
    // way or, with no trot asked `out` from its start, its gallop down
    // to its trot that far `back` from its stop (Trots.far).
    const hurried = (out, back) => {
        const after = out > 0 ? { most: 1, pace: her.pace }
            : { from: Math.max(Trots.HURRIES, back), pace: her.pace };
        const paced = Object.assign(Rounds.gaited(bears),
            { stops: true, slowdown: to.slow, trails: after });
        return Follows.jumps(to, Trots.way(edge, Mail.OVER, paced), gaps, bears);
    };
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

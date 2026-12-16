// The margin's puppy with its mailbag on, along the cat's window top (Joel,
// 2026-12-15: "i also think he should have like a mailbag and follow after
// the kitty when I move windows and shit like that"): its way in from
// behind an end of her top and out behind one, its walk to her along the
// top where her seat only moved along it, the turn it makes with the bag
// on, and the bag set down and taken up, or shrugged off with a letter in
// its jaws. MarginCatPosts.js plans its round with these, each adding its
// drawings to a script (Mail.script). Imported as Rounds.
.pragma library
.import "MarginCatLetters.js" as Letters
.import "MarginCatMail.js" as Mail
.import "MarginCatTrots.js" as Trots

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
// turn. It goes in its bag's `gait`, its trot with the bag on unless said,
// and that one gallops far off.
function way(to, along, inward, gait) {
    const paced = { gait: gait ?? Mail.DRAWN.posts, gallops: gait ? null : Mail.DRAWN.gallops,
        stops: inward, slowdown: to.slow };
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

// It comes with the letter somebody waits on in its jaws already, so that
// one is off the ledge no longer than its way in (Joel, 2026-12-14: "i
// need to have some indication that something needs me"): by the pile's
// end, facing her, and at the bag's place it stands a moment and shrugs
// the bag off its shoulder to the ground before it, its jaws never let
// go. False where it has no such way in, the pile's end the corner's line
// or past her top's end: no drawing turns it about with both.
function bears(to) {
    const steps = way(to, 1, true, Mail.DRAWN.bears);
    if (steps.length === 0 || steps[steps.length - 1].facing > 0) {
        return false;
    }
    to.now.puppy = Mail.posed(Mail.DRAWN.bears[Trots.STOOD], Mail.NOSES, "laden");
    to.now.held = Mail.jaws(Mail.NOSES, Mail.CARRIED);
    to.steps.push({ ms: Trots.lasts(steps), beat: "comes", way: steps, bears: true,
        stands: Mail.copied(to.now), rest: false });
    const [tipped, down] = Mail.DRAWN.unslings;
    Mail.show(to, Mail.HELD.stands, "unloads", {});
    Mail.show(to, Mail.HELD.shoulders[1], "unloads", { puppy: Mail.posed(tipped, Mail.NOSES) });
    Mail.show(to, Mail.HELD.shoulders[0], "unloads", { puppy: Mail.posed(down, Mail.NOSES) });
    Mail.show(to, Mail.HELD.stands, "unloads",
        { puppy: Mail.posed(Mail.DRAWN.carries[Trots.STOOD], Mail.NOSES), bag: Letters.BAG });
    return true;
}

// It comes: along her top from behind an end of it (way()) with the bag
// on, to the bag's place, where it turns to her if it came from her other
// side, and sets the bag down; with somebody `waited` on, holding that
// letter already where it can (bears()).
function comes(to, along, waited) {
    if (waited && bears(to)) {
        return;
    }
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

// Stood with its bag on away from the bag's place, as it is once her seat
// has moved along the top it stands on (Letters.onward), it trots there
// along the top, never out behind an end and in again: turned about first
// where that's behind it, and turned to her at the end where its way was
// out from her. It stands there a moment, where the script may stop, so
// a seat that moves again as it trots is followed from there, the bag
// on yet.
function follows(to) {
    const before = to.steps.length;
    const paced = { gait: Mail.DRAWN.posts, gallops: Mail.DRAWN.gallops, starts: true,
        stops: true, slowdown: to.slow };
    const trots = out => {
        const steps = Trots.way(to.now.puppy.x, out, paced);
        if (steps.length === 0) {
            return;
        }
        to.now.puppy = Mail.posed(Mail.DRAWN.posts[Trots.STOOD], out, "laden", steps[0].facing);
        to.steps.push({ ms: Trots.lasts(steps), beat: "follows", way: steps,
            stands: Mail.copied(to.now), rest: false });
    };
    const { x, faces } = to.now.puppy;
    if (faces > 0 ? x <= Mail.NOSES - Mail.TURNS : x < Mail.NOSES) {
        if (faces < 0) {
            about(to);
        }
        trots(Mail.NOSES - Mail.TURNS);
        about(to);
    } else if (x !== Mail.NOSES || faces > 0) {
        if (faces > 0) {
            about(to);
        }
        trots(Mail.NOSES);
    }
    if (to.steps.length > before) {
        Mail.show(to, Mail.HELD.stands, "follows",
            { puppy: Mail.posed(Mail.DRAWN.posts[Trots.STOOD], Mail.NOSES, "laden") });
        to.steps[to.steps.length - 1].rest = true;
    }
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

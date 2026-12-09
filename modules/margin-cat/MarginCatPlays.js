// What the margin's cat plays at (MarginCat.qml), and when: how lively Joel
// leaves it, how long it rests between scenes, and each scene's beats,
// apart from where it sits and how it walks (MarginCat.js). Imported as
// Plays.
.pragma library

// How lively the cat may be, from how engaged Joel is ("mild movements
// when i'm active, increeeasing as I'm less engaged", 2026-11-12), as
// `heard` says: `paused` ten seconds with no keys, `idle` a minute, `asleep`
// at the doze. It keeps still whatever else is true (VKCF3Z, eb64260b)
// while Do Not Disturb holds (`quiet`), since being left alone means the
// cat too; on a call, a camera in use (`onCamera`); with the screen
// `locked`; where it's drawn on no screen (`unseen`), fullscreen,
// shared or in the overview, since a play there wakes for no one; and while
// the launcher's card is up (`launched`), since his keys are there, and a
// frame drawn for the cat then is one the shell isn't drawing for them;
// what his hand sets off is his, and runs on (MarginCatScreen.qml's byHand).
// Each card, like any change of level, draws a fresh rest once it goes, so a
// launcher opened often while he types makes its plays rarer still: it's
// as much his engagement as a key that changes the level.
function level(heard) {
    if (heard.quiet || heard.onCamera || heard.locked || heard.unseen || heard.launched) {
        return "still";
    }
    if (heard.asleep) {
        return "asleep";
    }
    if (heard.idle) {
        return "idle";
    }
    return heard.paused ? "paused" : "typing";
}

// The rest before its next scene at a level (`lively`), in ms, `chance` (0 to
// 1) choosing where in its span: 45 to 75 s while he types, so a move is a
// rare thing at the edge of his eye; 5 to 12 s once he's paused, and 3 to 8
// s once he's left the keys (Joel, 2026-11-12: "play a bit more and not
// wait too long"); null where nothing comes next, asleep or still. Each is
// one timer, so nothing wakes between two plays.
function rest(lively, chance) {
    const spans = { typing: [45_000, 75_000], paused: [5000, 12_000], idle: [3000, 8000] };
    const span = spans[lively];
    return span ? Math.round(span[0] + (span[1] - span[0]) * chance) : null;
}

// What a single pose held while he types takes: long enough to be seen at
// the edge of his eye, short of a word's typing.
const GLANCE = 375;
const GLANCES = ["earFlick", "tailSwish", "blinking"];

// How far each beat is drawn from its own length, a quarter either way, so
// no two plays run alike; and the quickest any beat may be, so it never
// moves more than eight poses a second.
const VARIES = 0.25;
const QUICKEST = 125;

// Its plays in place, for while he's paused and reading (VKCF3Z,
// eb64260b): the sitting cat's own small moves, each a pose and how long
// it's held, sitting between them, and none over two seconds. Grooming
// licks its paw, lowering it and raising it again.
const IN_PLACE = {
    tailFlick: [["tailSwish", 300], ["nothingHere", 220], ["tailSwish", 300]],
    batting: [["batting", 260], ["nothingHere", 200], ["batting", 220], ["nothingHere", 240],
        ["batting", 260]],
    stretch: [["stretching", 600]],
    lookingAbout: [["lookingAbout", 600], ["nothingHere", 350], ["lookingAbout", 450]],
    grooming: [["grooming", 380], ["blinking", 180], ["grooming", 380], ["blinking", 180],
        ["grooming", 380]]
};

// Its moves, for once he's left the keys, a quarter of its plays then so
// it stays gentle: a hop a cell straight up from a crouch, landing
// crouched; a wander of 16 to 40 cells along the margin, a sit, and back
// over its column, on the walk's own steps; its ball of yarn rolling up
// to it, batted, pounced on and sent off; and a pounce at nothing it's
// sure of (Joel, 2026-11-12: "bat balls of yarn and stuff"), each of the
// last two walking it back over its column from where it lands; and the
// puppy's visit ("And maybe throw in a little puppy too?"), which it
// answers with a hop where it sits. How a hop, the yarn and a pounce move
// is MarginCatGames.js's, and the puppy MarginCatPuppy.js's; how long it
// thinks before the last three, in ms, is drawn from between THINKS.
const MOVES = 0.25;
const MOVING = ["hop", "wander", "yarn", "pounce", "puppy"];
const THINKS = [150, 450];
const WANDERS = [16, 40];
const WANDER_SITS = 1500;
// The plays that rest a while once played, and how long, drawn each time:
// the yarn, the longest of its own and the costliest, 15 to 30 minutes
// (VKCF3Z 63b08065: "at most one per 15 minutes idle, randomly spaced");
// and the puppy, 20 to 40, so its visit stays a rare thing, a treat at
// the edge of his eye rather than a second animal always about.
const RESTS_BETWEEN = { yarn: [15 * 60_000, 30 * 60_000], puppy: [20 * 60_000, 40 * 60_000] };
// How long, in ms from the first refusal, the cats may turn down scenes
// drawn for a play asked for before the ask is let go: a cat walking back
// refuses for a few seconds (a long gentle walk takes about 8), one with
// no room for the play every time. Timed rather than counted, since a
// test's pace brings scenes fifteen times sooner but walks no faster.
const REFUSED_FOR = 20_000;

// How long the play named `play` rests once it's played, in ms, `chance`
// (0 to 1) choosing where in its RESTS_BETWEEN; 0 for one that never rests.
function restsFor(play, chance) {
    const span = RESTS_BETWEEN[play];
    return span ? Math.round(span[0] + (span[1] - span[0]) * chance) : 0;
}

// What's left of each play's rest at `now`, from `until`, when each ends
// by the clock, as a scene is drawn with them (scene's `more.restsIn`).
function restsLeft(until, now) {
    const left = {};
    for (const play of Object.keys(until)) {
        left[play] = until[play] - now;
    }
    return left;
}

// `until` with the rest of `play` begun at `now`, `chance` choosing how
// long (restsFor), as a play that rests begins.
function restStarted(until, play, now, chance) {
    return Object.assign({}, until, { [play]: now + restsFor(play, chance) });
}

// One of `list`, `chance` (0 to 1) choosing which.
function pick(list, chance) {
    return list[Math.min(list.length - 1, Math.floor(chance * list.length))];
}

// A scene at a level (`lively`), its chances drawn from `draw` (0 to 1, as
// Math.random gives them), never the play named `last`: its `name` and its
// beats, each a pose held `ms`, after which it sits again. While he types
// it's a single pose, an ear flick, a tail swish or a blink; paused, one of
// the plays in place; idle, those three times in four, else a move. A
// hop, the yarn, a pounce or the puppy is a beat with `play`, its kind,
// and how long it thinks (`pause`), the yarn and a pounce then walking
// back; a wander's walks are beats with `walk`, `to` "wander", its `cells`
// and `way`, or "column", back. Asleep or still, none. A play that rests
// is drawn only once its rest is over (`more.restsIn`, by its name, in ms
// from now, none where it's 0 or less).
// A play `more.asked` for by name, as a test asks for the one it watches,
// comes in place of the one drawn where the level has it, the draws taken
// as ever.
function scene(lively, draw, last, more) {
    const asked = more?.asked ?? "";
    const resting = play => (more?.restsIn?.[play] ?? 0) > 0;
    const held = (pose, ms) => ({
        pose,
        ms: Math.max(QUICKEST, Math.round(ms * (1 - VARIES + 2 * VARIES * draw())))
    });
    if (lively === "typing") {
        const pose = pick(GLANCES.filter(glance => glance !== last), draw());
        return { name: pose, beats: [held(pose, GLANCE)] };
    }
    if (lively !== "paused" && lively !== "idle") {
        return { name: "", beats: [] };
    }
    const moving = lively === "idle" && draw() >= 1 - MOVES;
    const names = (moving ? MOVING : Object.keys(IN_PLACE))
        .filter(play => play !== last && !resting(play));
    const drawn = pick(names, draw());
    const allowed = lively === "idle" ? [...Object.keys(IN_PLACE), ...MOVING]
        : Object.keys(IN_PLACE);
    const name = allowed.includes(asked) ? asked : drawn;
    if (name === "hop") {
        return { name, beats: [{ play: name, pause: 0 }] };
    }
    if (name === "yarn" || name === "pounce" || name === "puppy") {
        const pause = Math.round(THINKS[0] + (THINKS[1] - THINKS[0]) * draw());
        const back = name === "puppy" ? [] : [{ walk: true, to: "column" }];
        return { name, beats: [{ play: name, pause }, ...back] };
    }
    if (name === "wander") {
        const cells = Math.round(WANDERS[0] + (WANDERS[1] - WANDERS[0]) * draw());
        const off = { walk: true, to: "wander", cells, way: draw() < 0.5 ? -1 : 1 };
        const sat = held("nothingHere", WANDER_SITS);
        return { name, beats: [off, sat, { walk: true, to: "column" }] };
    }
    return { name, beats: IN_PLACE[name].map(([pose, ms]) => held(pose, ms)) };
}

// What comes next at a level (`lively`): the rest before it, `after` ms,
// and the `scene` it plays then, drawn from `draw` never as `last`; null
// where nothing comes, asleep or still, so no timer runs at all; the yarn
// and a play asked for come as scene() says of `more`. MarginCat.qml waits
// `after` and plays it, and a change of level draws afresh.
function next(lively, draw, last, more) {
    const after = rest(lively, draw());
    return after === null ? null : { after, scene: scene(lively, draw, last, more) };
}

// What a scene's beat leaves of what it was drawn with (`was`) once it's
// handed out: whether the scene still `answers` the play `asked` for, its
// first beat not yet handed out; that play; when a cat first turned down
// a scene drawn for it (`refusedAt`, by the clock `now`, or null); and
// the play whose rest starts now (`rests`), or "". A screen's cat took the
// beat or none did (`taken`; a pose is always taken). One none took plays
// nothing, as a cat still walking or held turns a play down, so the ask
// waits for a later scene, for REFUSED_FOR, since one no cat can ever
// take would else take every scene; and a play that rests does so only
// once a cat begins it.
function handed(was, beat, taken, now) {
    const refusedAt = was.answers && !taken && was.refusedAt === null ? now : was.refusedAt;
    const spent = was.answers && (taken || now - refusedAt >= REFUSED_FOR);
    // Its own plays alone, as Qt's engine has no Object.hasOwn.
    const rests = taken && Object.keys(RESTS_BETWEEN).includes(beat.play);
    return {
        answers: false,
        asked: spent ? "" : was.asked,
        refusedAt: spent ? null : refusedAt,
        rests: rests ? beat.play : ""
    };
}

// What the shell's ipc asking for `play` next leaves of the ask (`was`, its
// `asked` and `refusedAt` as MarginCat.qml holds them): that play, its
// refusals forgotten, `taken` so the scene waiting is drawn again with it.
// Only a shell that reports (`reports`), as a test's does, takes it; any
// other leaves the ask as it was, so nothing else on Joel's desktop steers
// his cat. It's worked out here rather than in the ipc's handler, which
// no Qt case can reach, so a case fails if the gate goes.
function ipcAsked(reports, was, play) {
    if (!reports) {
        return { asked: was.asked, refusedAt: was.refusedAt, taken: false };
    }
    return { asked: play, refusedAt: null, taken: true };
}

// The level the shell's ipc says, `lively` in a shell that reports
// (`reports`), as a test's does, and "" in any other, so nothing else on
// Joel's desktop reads from his cat how long he's been away.
function ipcLevel(reports, lively) {
    return reports ? lively : "";
}

// What the cat holds of the lock once its file reads `word`, from the word it
// held (`said`): the word now held, and whether it stretches, which it does as
// "unlocked" follows "locked". A file read empty says nothing, so the word
// held stands: taken as a word, it forgot the lock, and the unlock read after
// it stretched nothing. One is read empty between its emptying and its
// writing by a writer that writes in place, as a script's `>` and a test's
// stand-in do; Lock.qml's own FileView swaps it whole, so the lock itself
// never shows one.
function lockHeard(said, word) {
    if (word === "") {
        return { said, stretches: false };
    }
    return { said: word, stretches: said === "locked" && word === "unlocked" };
}

// What the shell's ipc says of the lock, in a shell that reports (`reports`):
// the word the cat holds (`said`) and what its file last read (`read`, null
// until it's read), so a test knows the cat read what it wrote; "" in any
// other shell, as ipcLevel, so nothing else asks his cat whether his screen
// is locked.
function ipcLock(reports, said, read) {
    return reports ? JSON.stringify({ said, read }) : "";
}

// Where a short wander goes, from `at` as sits takes it with the `seat` it
// sits at: its `cells`, each `step` across, along the margin the `way` it
// was drawn, or the other where that one's off its window's `column`,
// off the screen or on the margin's marks, since there it would cover
// what's true or be nowhere; null where neither fits. Kept over its own
// window, a wander needs no tile but the one under it, so the shut shell
// hears no other window's resizing while it plays.
function wander(at) {
    const { seat } = at;
    if (!seat) {
        return null;
    }
    const reach = (at.marks * at.cell) / 2 + at.cell / 2;
    const over = left => !at.column
        || (left >= at.column.left && left + at.wide <= at.column.left + at.column.width);
    const fits = left => over(left) && left >= 0 && left + at.wide <= at.across
        && (at.marks === 0 || left + at.wide <= at.across / 2 - reach
            || left >= at.across / 2 + reach);
    const x = [at.way, -at.way].map(way => seat.x + way * at.cells * at.step).find(fits);
    return x === undefined ? null : { x, y: seat.y };
}


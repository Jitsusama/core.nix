// What the cases of the ledge beside the cat share, kept once so no two files' can drift
// apart: the cat they sit, what they want of a ledge, and how they read a showing's drawings.
// the-margin-cat-sits-above-its-column copies it beside them.
.pragma library
.import "MarginCatDrawings.js" as Drawings
.import "MarginCatMail.js" as Mail
.import "MarginCatPosts.js" as Posts

// A cat 32 across, a pixel of its drawing a pixel of the screen, its
// middle at 600 on a window across the whole of a screen 1,000 wide,
// with `more` over that.
function sat(more) {
    return Object.assign({
        seat: { x: 584, y: 0 }, wide: 32, pixel: 1,
        column: { left: 0, top: 34, width: 1000 }, across: 1000, corner: null,
        count: 0, side: 0
    }, more ?? {});
}

// The theme's pace, and her top ending 140 of her pixels out on the
// pile's side and 300 on her other.
const pace = { slowdown: 1, ends: 140, back: 300 };

// What's wanted of a ledge on her right: so many letters, somebody
// waited on or not, with `more` over that.
function want(count, waited, more) {
    return Object.assign({ laid: true, count, waited, side: 1, gone: false, leaves: null,
        enters: 0 }, more ?? {});
}

function plan(from, count, waited) {
    return Posts.shows(from, want(count, waited), pace);
}

// Every drawing of a showing in turn, each frame of a way among them:
// its gesture, how long it holds and how the ledge stands in it.
function drawn(showing) {
    const all = [];
    for (const step of showing.steps) {
        for (const on of step.way ?? [null]) {
            const stands = on === null ? Mail.copied(step.stands) : Posts.strode(step, on);
            all.push({ beat: step.beat, ms: on?.ms ?? step.ms, stands });
        }
    }
    return all;
}

// A showing's gestures in turn, each named once as it begins.
function beats(showing) {
    return showing.steps.map(step => step.beat)
        .filter((beat, at, all) => at === 0 || beat !== all[at - 1]);
}

// How long a showing takes to the puppy sat, short of the wag it
// settles with, in ms.
function seated(showing) {
    const last = showing.steps.map(step => step.rest).lastIndexOf(true);
    return showing.steps.slice(0, last).reduce((ms, step) => ms + step.ms, 0);
}

// The puppy's pose in each of some drawings, with a mark where it
// faces away from her.
function posed(drawings) {
    return drawings.map(on => on.stands.puppy.pose + (on.stands.puppy.faces > 0 ? ">" : ""));
}

// The columns of a drawing's row that are inked, and the first and the
// last column a pose is inked in, in its square.
function inked(row) {
    return Array.from(row).map((pixel, x) => (pixel === "." ? -1 : x)).filter(x => x >= 0);
}

function across(pose) {
    const cols = Drawings.poses[pose].map(inked).filter(found => found.length > 0);
    return [Math.min(...cols.map(found => found[0])),
        Math.max(...cols.map(found => found[found.length - 1]))];
}

// What the margin shows at the top of the screen and how, for Margin.qml:
// which facts stand in the corner as made things, which lie beside the cat
// as letters and which are the launcher's alone, and where each thing is
// drawn. Kept apart from Quickshell's types, so the
// `the-margins-things-stand-level` check can run it in Qt's own engine
// over drawings it makes up (tests/marks.qml).
.pragma library

// From the right, how much each kind asks: what's on air rightmost, then
// what wants Joel, then what was left on.
const KINDS = ["onAir", "wants", "leftOn"];

// How a fact stands at the top of the screen, from its `kind` and whether
// the theme draws its mark as a made thing (`pictured`): as that "thing"
// in the corner where it does, since a camera, a moon or a battery says
// all of it; as a "letter" beside the cat where it wants Joel and has no
// picture, since what needs words comes as post and its words are one key
// away; and not at all, "", for the rest, which the launcher says (Joel,
// 2026-12-14: "perhaps more needs to just be in the launcher and i just
// need better indication when somethiyng needs my attention"). A want
// that holds only the many (`hushed`) is no letter, since post is for
// him. Nor is any where nothing lays letters (`ledged`, MarginSays.qml's
// ledge), on a machine without the margin's cat: there a want is the
// launcher's to say with the rest, so it's never counted and drawn
// nowhere.
function stands(thing, pictured, ledged) {
    if (pictured) {
        return "thing";
    }
    return ledged && thing.kind === "wants" && !thing.hushed ? "letter" : "";
}

// A thing the margin holds, as settled() reads one: with its drawing's
// `rows` (null where the theme draws none), how it stands (`as`), and
// what its piece says of how it comes and what it asks: whether it comes
// true by itself, whether it needs him now, how many letters it lays, the
// critical notices it counts and whether somebody waits on it.
function heldAs(thing, rows, ledged) {
    return Object.assign({}, thing, {
        rows,
        as: stands(thing, rows !== null, ledged),
        arrives: thing.piece.arrives === true,
        now: thing.piece.now === true,
        letters: thing.piece.letters,
        noticed: thing.piece.noticed,
        waited: thing.piece.waited === true
    });
}

// Of `things` as { kind, hushed, drawn }, those that stand as nothing at
// the top of the screen, `pictured` saying whether the theme draws a mark
// as a made thing and `ledged` whether letters are laid: the launcher's
// foot wears each one's mark, so a mode Joel could forget is seen each
// time the launcher opens.
function footed(things, pictured, ledged) {
    return things.filter(thing => stands(thing, pictured(thing.drawn), ledged) === "");
}

// How many letters lie beside the cat for `things`, those that stand as
// one: as many as each says it's for (`letters`, as For You says how many
// need Joel), one where it says none. One thing is one letter, so a
// letter gives up each notice it counts (`noticed`, the program that sent
// each) whose program `shows` at the top itself, as a thing or a letter
// of its own: tokens running out are a letter, and their notice put away
// unread, which For You holds too, is no second one.
function letters(things, shows) {
    return things.reduce((sum, thing) => {
        const twice = (thing.noticed ?? []).filter(app => (shows ?? []).includes(app)).length;
        return sum + Math.max(0, (thing.letters ?? 1) - twice);
    }, 0);
}

// How many of those letters can't wait for the keys to rest, since what
// each is for needs Joel now: every letter of a thing that does (`now`:
// a disk about to fill, a timer rung, tokens run out), and one for each
// critical notice a thing counts (`noticed`), less those given up as
// letters() gives them up. A session's ask is never among them: it and
// its puppy wait for his pause, as every other letter does.
function pressing(things, shows) {
    return things.reduce((sum, thing) => {
        const counted = thing.noticed ?? [];
        const twice = counted.filter(app => (shows ?? []).includes(app)).length;
        const own = thing.now ? thing.letters ?? 1 : counted.length;
        return sum + Math.max(0, own - twice);
    }, 0);
}

// What's said of something held back while Joel types: `asked` for at
// once where it's no more than what's `held`, since what goes goes at
// once, and where the keys are `still`; what was held until then, since
// nothing comes while he types.
function rested(held, asked, still) {
    return asked <= held || still ? asked : held;
}

// The things to draw of those that stand as one, given the marks of those
// that `stood` before: every one once the keys are `still`, and until
// then what already stood, what's on air, which never waits since others
// see and hear it, what needs him now (`now`), as a battery about to go
// does, and what Joel's own keys turned on; any other that comes true by
// itself (`arrives`) waits for the rest.
function arrived(stood, things, still) {
    return things.filter(thing => still || thing.kind === "onAir" || thing.now === true
        || !thing.arrives || stood.includes(thing.mark));
}

// Things as { kind, order }, left to right: the rightmost last, since it's
// read from there, by kind and then the overview's order.
function arranged(things) {
    const rank = thing => KINDS.indexOf(thing.kind);
    return things.slice().sort((a, b) => rank(b) - rank(a) || b.order - a.order);
}

// The corner's things, arranged, each picture once: two facts drawn as the
// same thing, a share and a recording as a screen, stand as one, the one
// nearer the corner, or one still lit in place of one that only lingers.
// Each is { rows, tone } with what arranged() reads.
function cornered(things) {
    const picture = thing => thing.rows.join("\n");
    const out = thing => thing.tone === "muted";
    const all = arranged(things);
    const kept = [];
    for (let i = all.length - 1; i >= 0; i--) {
        const at = kept.findIndex(one => picture(one) === picture(all[i]));
        if (at < 0) {
            kept.unshift(all[i]);
        } else if (out(kept[at]) && !out(all[i])) {
            kept[at] = all[i];
        }
    }
    return kept;
}

// The shades a thing wears in place of its drawing's own, by the letter
// each replaces, for the role its fact `wears` (tone) and its `kind`: its
// lamp out, in its shade, unless it's on air, since a lamp lit says
// others see or hear him, which a call that only rings doesn't, nor does
// something on air that has just gone and lingers, muted; its charge in
// the alert once it needs Joel now; and its own otherwise.
function relit(wears, kind) {
    const lamp = kind === "onAir" && wears !== "muted" ? {} : { "!": "=" };
    return wears === "alert" ? Object.assign({ w: "!" }, lamp) : lamp;
}

// What the top of the screen shows next, from what it showed (`was`, as
// { things, stood, letters, pressed, calm, waited }), what the margin
// holds now (`held`, each with how it stands, `as`) and whether the keys
// are `still`: the corner's `things`, each picture once; the marks of
// those that `stood` before these, so only one that has just come rises;
// how many `letters` lie, how many of them `pressed`, lying without a
// wait, and how many `calm` ones are asked for, lying or not, so the
// next change knows which lay for which; and whether somebody is
// `waited` on, which holds only while a letter lies. What comes waits
// for the keys to rest and what goes goes at once (arrived, rested), but
// for the letters that can't wait (pressing), which lie at once. One
// that pressed and is read as he types is gone at once, and hands its
// place to no calm one held back behind it; one that stops pressing and
// is a letter still stays where it lies, which a count tells only as
// the pressing falling while the calm rise. Where no letter can lie
// (`post`, the thing that stands for them then, or null), what presses
// stands in the corner as that one thing, so what needs him now is seen
// over a fullscreen window too; calm letters wait for the ledge. The
// same things in the same shades are the things they were, so nothing
// is drawn again for the keys resting.
function settled(was, held, still, post) {
    const asked = held.filter(thing => thing.as === "letter");
    const shows = held.filter(thing => thing.as !== "" && thing.app)
        .map(thing => thing.app.toLowerCase());
    const all = letters(asked, shows);
    const pressed = Math.min(all, pressing(asked, shows));
    const calm = all - pressed;
    const lay = Math.max(0, was.letters - (was.pressed ?? 0));
    const turned = Math.max(0, Math.min((was.pressed ?? 0) - pressed, calm - (was.calm ?? lay)));
    const lie = rested(lay + turned, calm, still) + pressed;
    const waits = rested(was.waited ? 1 : 0, asked.some(thing => thing.waited) ? 1 : 0, still);
    const stood = was.things.map(thing => thing.mark);
    const standing = held.filter(thing => thing.as === "thing")
        .concat(post && pressed > 0 ? [post] : []);
    const next = cornered(arrived(stood, standing, still));
    const worn = things => JSON.stringify(things.map(thing => [thing.mark, thing.tone]));
    const same = worn(next) === worn(was.things);
    return {
        things: same ? was.things : next,
        stood: same ? was.stood : stood,
        letters: lie,
        pressed,
        calm,
        waited: lie > 0 && waits > 0
    };
}

// The first and last columns of `rows` that hold ink, as { left, right },
// both -1 for a drawing with none.
function inked(rows) {
    let left = -1;
    let right = -1;
    for (const row of rows) {
        for (let x = 0; x < row.length; x++) {
            if (row[x] !== ".") {
                left = left < 0 ? x : Math.min(left, x);
                right = Math.max(right, x);
            }
        }
    }
    return { left, right };
}

// The share of the gap a thing stands in, how many pixels square its
// drawing is, and how many of them of air are under its feet and between
// two things: the margin
// cat's own (modules/margin-cat/MarginCat.js), so a thing stands on her
// ground line at her size, and a row of them is level with her.
const STANDS = 2 / 3;
const SQUARE = 24;
const AIR = 2;
const APART = 4;

// How wide the corner's `things` stand in a row, in their drawings'
// pixels, from the first one's ink to the last one's: none for none.
function across(things) {
    return things.reduce((sum, thing, at) => {
        const ink = inked(thing.rows);
        return sum + ink.right - ink.left + 1 + (at > 0 ? APART : 0);
    }, 0);
}

// Where the corner's `things`, as cornered() gives them, are drawn on a
// screen, from `at`: the screen's width `across`, the `gap` the windows
// leave above them and how far `inside` the windows' edge the corner
// keeps, all in logical pixels, at `ratio` device pixels to one. Each
// pixel of a drawing is a whole number of the screen's, so a thing is as
// sharp at 1.5 as at 2. The last stands with its ink `inside` the right
// window's right edge, a step in so it lines up with nothing by chance,
// and each before it APART of its pixels to its left, ink to ink, since
// their drawings are of different widths in one square. All stand on one
// ground line, AIR above the windows' top edge, or as much as the gap
// leaves. It gives the `pixel`, in logical pixels, each thing's `x` and
// `y` (its drawing's top left) and how far the row `reaches` from the
// screen's right edge, none where there are none. A screen with no width
// yet, as a window is until its first frame, has nowhere to stand them, so
// none is placed and its report says none drawn.
function laid(things, at) {
    const cells = SQUARE;
    const dots = Math.max(1, Math.round((at.gap * STANDS * at.ratio) / cells));
    if (at.across <= 0) {
        return { pixel: dots / at.ratio, placed: [], reaches: 0 };
    }
    const whole = logical => Math.round(logical * at.ratio);
    const ground = whole(at.gap) - Math.max(0, Math.min(AIR * dots, whole(at.gap) - cells * dots));
    let edge = whole(at.across - at.gap - at.inside);
    const placed = [];
    for (const thing of things.slice().reverse()) {
        const ink = inked(thing.rows);
        const x = edge - (ink.right + 1) * dots;
        placed.unshift({ thing, x: x / at.ratio, y: (ground - cells * dots) / at.ratio });
        edge = x + (ink.left - APART) * dots;
    }
    const reaches = placed.length > 0
        ? at.across - placed[0].x - inked(placed[0].thing.rows).left * dots / at.ratio : 0;
    return { pixel: dots / at.ratio, placed, reaches };
}

// Whether a notice to Joel from `app` (in lower case) waits, which lights a
// hushed program's mark: one the notices daemon says chimes, unread, that
// came since he was last in its window (`visited`, in milliseconds), since
// a thread's reply in Slack is never said read.
function toHim(history, app, visited) {
    return history.some(notice => notice.chimes && !notice.read && notice.at > visited
        && String(notice.app ?? "").toLowerCase() === app);
}

// The theme's role a piece's glyph wears, which says only how much it
// asks: the alert for what needs Joel now, muted for what was left on
// and for a want of the many that holds nothing to him (`hushed`), and
// strong for the rest.
function tone(piece) {
    if (piece.now) {
        return "alert";
    }
    return piece.kind === "leftOn" || piece.hushed ? "muted" : "strong";
}

// What waits a moment before it's drawn, as { mark, until }: a thing whose
// program says its news as a notice (`app`) and has just come true, since
// its card follows a moment later, and a glyph drawn only to go as the card
// comes would flash. One still lit keeps its time; one gone or past it goes.
function awaited(waits, before, after, clock) {
    const { at, wait } = clock;
    const was = before.map(thing => thing.mark);
    const lit = after.map(thing => thing.mark);
    const stays = waits.filter(one => lit.includes(one.mark) && one.until > at);
    const held = stays.map(one => one.mark);
    const come = after
        .filter(thing => thing.app !== "" && !was.includes(thing.mark)
            && !held.includes(thing.mark))
        .map(thing => ({ mark: thing.mark, until: at + wait }));
    return stays.concat(come);
}

// How long the desktop or its apps have waited on the same thing, from
// lag-watch's last window (modules/lag-watch), as { worst, since } in epoch
// seconds, or null while nothing waits. The run lag-watch counts is of any
// trouble, so one whose worst changes starts again from now.
function lasted(window, kept, at) {
    if (!(window?.worst && window?.who)) {
        return null;
    }
    if (kept && kept.worst === window.worst) {
        return kept;
    }
    const since = kept || window.since === null || window.since === undefined ? at : window.since;
    return { worst: window.worst, since };
}

// What lingers at a time, as { mark, until, thing }: something on air
// that was lit before and isn't now stays a while, muted, in its place,
// so a camera let go is still seen to have been on. One lit again stops
// lingering, one past its time goes, and one already lingering keeps its
// time. What was left on or wants Joel goes at once, since nothing of it
// is private. The clock says the time now and how long to linger.
function lingers(kept, before, after, clock) {
    const { at, linger } = clock;
    const lit = after.map(thing => thing.mark);
    const stays = kept.filter(one => !lit.includes(one.mark) && one.until > at);
    const held = stays.map(one => one.mark);
    const went = before
        .filter(thing => thing.kind === "onAir" && !lit.includes(thing.mark)
            && !held.includes(thing.mark))
        .map(thing => ({
            mark: thing.mark,
            until: at + linger,
            thing: Object.assign({}, thing, { tone: "muted" })
        }));
    return stays.concat(went);
}

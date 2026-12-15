// What the margin's cat shares her ledge with (Joel, 2026-12-14, of the
// letters, the puppy and the corner's things: "i actually like that quite
// a bit more than what i have now"): a letter for each thing that's for
// him, in one pile on her ground line beside her seat, fanned (Joel,
// 2026-12-14: "i think i would like to see the letters overlapping when
// there is more than one, with new ones getting pushed by the puppy below
// other ones"), the next to open whole on top and nearest her and each
// under it a sliver further out, every one on the ground and none askew
// ("i don't want them looking like they will topple though"); the puppy's
// mailbag past where a full pile would end, and the puppy past its bag
// (Joel, 2026-12-15: "i also think he should have like a mailbag and
// follow after the kitty when I move windows"); and the corner the made
// things stand in, which her room ends before. The margin says how many
// letters and whether one is waited on (modules/quickshell/MarginSays.qml),
// each as soon as it's true, whether he's typing or not (Joel, 2026-12-14:
// "I really don't want my typing stopping anything"). This works out
// where each lies and where the ledge is laid as she changes seats;
// MarginCatMail.js is how the puppy brings them, and MarginCatLedge.qml
// draws both. Imported as Letters.
.pragma library

// A drawing's side, in its own pixels, the cat's and every made thing's.
const SQUARE = 32;
// Where a letter's ink lies in its drawing (modules/theme/things.nix):
// from its `left` column to its `right`, and `tall` on the ground line.
const INK = { left: 7, right: 24, tall: 11 };
// The pile, in drawing pixels along the ledge out from her middle: the top
// letter's drawing begins FIRST past it, and each one under it FAN past the
// one above, so a sliver of it shows on the side away from her. No more
// than MOST lie there: past four a pile is counted, not seen.
const FIRST = 14;
const FAN = 5;
const MOST = 4;
// How many clear pixels part the things on the ledge that only neighbour:
// a full pile from the bag's mouth, and the bag from the puppy as it sits.
const AIR = 2;
// Where the mailbag's ink lies in its drawing (modules/theme/animals.nix),
// its mouth on her side: a body 12 across and 8 tall on the ground line,
// and its strap slack over the far end, two more.
const BAG_INK = { left: 10, right: 23, tall: 8 };
// The lip of the bag's mouth, its first ink on her side: AIR past a full
// pile's last ink, fixed there however many lie, so nothing shifts as
// letters come. A letter is drawn only on her side of it, so one going
// in under it is hidden a column at a time though the bag is narrower
// than a letter. The bag's drawing begins BAG out.
const LIP = FIRST + (MOST - 1) * FAN + INK.right + 1 + AIR;
const BAG = LIP - BAG_INK.left;
// The first and last column a sitting puppy is inked in.
const SITS = { left: 6, right: 27 };
// Where the puppy's drawing begins as it sits: AIR past the bag's last
// ink. And how far everything on the ledge reaches from her middle: to
// the sitting puppy's last ink, which is the room a ledge needs.
const SEAT = BAG + BAG_INK.right + 1 + AIR - SITS.left;
const REACH = SEAT + SITS.right + 1;
// How far short of the corner's things her room ends, in drawing pixels:
// what they stand apart by themselves (modules/quickshell/Marks.js).
const CLEAR = 4;
// How far short of the pile what she plays with stops: one of her cells.
const SHY = 2;

// The corner the made things stand in on a screen `across` wide, from
// `at`: the `gap` the windows leave above them, how far `inside` the
// windows' right edge the corner keeps, both in logical pixels, how `wide`
// the things stand in a row, in drawing pixels (MarginSays.corner), and
// each drawing pixel's size, `pixel`. Across from `from`, CLEAR short of
// their first ink, and down to `below`, the gap's depth; null with nothing
// standing there.
function corner(at) {
    if (!(at.wide > 0)) {
        return null;
    }
    return {
        from: at.across - at.gap - at.inside - (at.wide + CLEAR) * at.pixel,
        below: at.gap
    };
}

// Where the drawing of the letter `under` so many others begins.
function begins(under) {
    return FIRST + under * FAN;
}

// Where each of `count` letters' drawings begins, the top one first.
function places(count) {
    return Array.from({ length: Math.min(Math.max(count, 0), MOST) }, (_, under) => begins(under));
}

// The most letters that lie whole within `room` drawing pixels of her
// middle: all of them where the puppy and its bag have their room too,
// and where they haven't, as many as lie whole short of the room's end,
// the bag and the puppy past it out of sight.
function most(room) {
    let count = room >= REACH ? MOST : 0;
    while (count < MOST && begins(count) + INK.right + 1 <= room) {
        count += 1;
    }
    return count;
}

// The ledge as it lies beside her, from `at`: her `seat`, { x, y }, and how
// `wide` she is, in logical pixels; each drawing pixel's size, `pixel`; the
// `column` under her, the screen's width `across` and the `corner`
// (corner()); how many letters the margin says (`count`). It lies on the
// side of her that has the room, within her window's top, the screen and
// short of the corner: where both have it, the side whose end is nearer,
// so the puppy's way in from behind that end is the shorter; and where
// neither has it all, the side with more. With some of it there it keeps
// the `side` it's on (1 her right, -1 her left, 0 for either), so a count
// that changes moves nothing across her.
//
// It gives the `side`, how many `fit`, her `middle` and the `pixel`, which
// place a drawing by how far out it begins (put()); how far out her top
// `ends` on that side and how far `back` on her other, in drawing pixels,
// and the stretch of the screen between those ends, her `top`, past which
// nothing is drawn, so the puppy comes in from behind an end and goes out
// behind one; the `y` they share with her; and the stretch the ledge
// `spans` across the screen, SHY short of its ink, which nothing she plays
// with crosses; null where she has no seat.
function laid(at) {
    if (!at.seat) {
        return null;
    }
    const middle = at.seat.x + at.wide / 2;
    const cornered = at.corner && at.seat.y < at.corner.below;
    const low = Math.max(0, at.column?.left ?? 0);
    const high = Math.min(at.across, at.column ? at.column.left + at.column.width : at.across,
        cornered ? at.corner.from : Infinity);
    const room = { "1": (high - middle) / at.pixel, "-1": (middle - low) / at.pixel };
    const asked = Math.min(Math.max(at.count, 0), MOST);
    const roomier = room[1] >= room[-1] ? 1 : -1;
    const both = room[1] >= REACH && room[-1] >= REACH;
    const nearer = room[1] <= room[-1] ? 1 : -1;
    const roomy = room[1] >= REACH ? 1 : -1;
    const side = at.side || (both ? nearer : room[roomy] >= REACH ? roomy : roomier);
    const fit = Math.min(asked, most(room[side]));
    const far = Math.min(REACH, room[side]);
    const near = FIRST + INK.left - SHY;
    return {
        side,
        fit,
        middle,
        pixel: at.pixel,
        ends: room[side],
        back: room[-side],
        top: { from: low, to: high },
        y: at.seat.y,
        spans: fit === 0 ? null : side > 0
            ? { from: middle + near * at.pixel, to: middle + far * at.pixel }
            : { from: middle - far * at.pixel, to: middle - near * at.pixel }
    };
}

// Where across the screen a drawing is put that begins `out` drawing
// pixels from her middle on the ledge as it `lies` (laid()): its left
// edge, on her left as far the other way, where it's drawn mirrored.
function put(lies, out) {
    return lies.side > 0 ? lies.middle + out * lies.pixel
        : lies.middle - (out + SQUARE) * lies.pixel;
}

// Which way she's going across the screen, from the `trail` she left
// (where she was, `x`, and her `way`, 1 rightward, -1 leftward, 0 for
// neither) and what she does `now`: her way holds while she stays put, and
// is none where she's nowhere or the ground moves under her, as niri
// slides her workspace or scrolls her window, which is no walk of hers.
// The puppy leaves by the end of its top on the side she left by, and
// comes in at her new top by the end she came from, so across two tops
// side by side its way is the short one between them.
function trails(trail, now) {
    if (!now.place || now.moving || now.riding) {
        return { x: now.place?.x ?? trail.x, way: 0 };
    }
    const gone = now.place.x - trail.x;
    return { x: now.place.x, way: Math.abs(gone) < 0.5 ? trail.way : Math.sign(gone) };
}

// Whether she's off the top the ledge `lies` on, `wide` as she is, from
// what she does `now`: past either of its ends, off its ground line, sat
// at another seat, or nowhere. The puppy sets off after her only then: on
// its way it goes twice as fast as she trots, and would pass her on a long
// top.
function off(lies, now, wide) {
    if (!lies || !now.place) {
        return true;
    }
    const middle = now.place.x + wide / 2;
    const seated = now.sitting && now.home && there(now.place, now.home);
    return seated || Math.abs(now.place.y - lies.y) >= 0.5
        || middle < lies.top.from || middle > lies.top.to;
}

// What she keeps off from her `seat` as she plays and wanders (Games.room,
// Plays.wander): the `corner`, where she's in its gap, across to the
// screen's edge at `across`, and the stretch her ledge `spans` (laid()).
function kept(seat, across, cornered, spans) {
    const found = [];
    if (seat && cornered && seat.y < cornered.below) {
        found.push({ from: cornered.from, to: across });
    }
    if (spans) {
        found.push(spans);
    }
    return found;
}

// Whether something `wide` at `x` lies on any of what she keeps off.
function covers(keeps, x, wide) {
    return (keeps ?? []).some(one => x < one.to && x + wide > one.from);
}

// Her seat on the screen's floor, from her `place` and `at`: where her
// workspace is `emptied` she has no window to sit on and sits `still` on
// the bottom of a screen `height` high, she `tall`; null anywhere else.
// What's for him is for him with nothing open (Joel, 2026-12-14: "i need
// to have some indication that something needs me"), so the pile lies
// beside her there too, the puppy coming along the floor from the
// screen's own edge.
function floor(place, at) {
    const rests = place && at.emptied && at.still && Math.abs(place.y + at.tall - at.height) < 0.5;
    return rests ? { x: place.x, y: place.y } : null;
}

// Where the ledge lies, from where it was `laidAt` (null for nowhere) and
// what she does `now`: it lies beside her `home`, her seat on the window
// she sits on or on the floor (floor()), and comes there once she's
// `sitting` at it. It stays while
// that seat does, whatever she plays from it, a hop, her yarn, a wander
// and back (Joel, 2026-12-14: "i don't want to disable the animals
// playing"), and goes as she leaves it: `departing` for another window,
// `moving` between workspaces, `held` in his hand or `landed` where he let
// her go, `riding` her window as niri scrolls it, or her seat moved under
// her, which she walks to before it's laid again.
function holds(laidAt, now) {
    const gone = now.departing || now.moving || now.held || now.landed || now.riding;
    if (!now.home || !now.place || gone) {
        return null;
    }
    if (laidAt && there(laidAt, now.home)) {
        return laidAt;
    }
    return now.sitting && there(now.place, now.home) ? { x: now.home.x, y: now.home.y } : null;
}

// Whether the ground the ledge lay on is still where it was as she leaves
// it, from what she does `now`: it is as she walks to another window or is
// lifted off it, so the puppy has a ledge to pack up on and trot along;
// it isn't as niri slides the workspace away or scrolls her window off
// with her, nor where she's nowhere at all, when what lay there would be
// left in the air.
function grounded(now) {
    return Boolean(now.home && now.place) && !(now.moving || now.riding);
}

// Whether two places are one, to half a pixel.
function there(one, other) {
    return Math.abs(one.x - other.x) < 0.5 && Math.abs(one.y - other.y) < 0.5;
}

// Where the ledge is `laid` and where it's `drawn`, from where each `was`
// and whether anything is `up` on it, as she does what she does `now`
// (holds()), and whether it's laid `here`, where it's drawn, so the puppy
// may come. Her seat moved with her sitting on it, as a window dragged
// carries her, the ledge goes with her at once. Laid anywhere else, it's
// drawn where it lay until the puppy has packed up and gone from there,
// and only then where she sits now, so nothing crosses to follow her but
// the puppy, along the ledge.
function lays(was, now) {
    const held = holds(was.laid, now);
    const carried = was.laid !== null && held !== null;
    const drawn = !was.up || carried ? held : was.drawn;
    return { laid: held, drawn, here: held !== null && drawn !== null && there(held, drawn) };
}

// What's wanted of the ledge, from whether anything is `up` on it and how
// things are `now`: whether it's laid `here` beside her, whether somebody
// is `waited` on, whether the ground it lay on still `stands`
// (grounded()), and the side of the screen she left its top by (`left`, 1
// or -1, 0 where that's not known, null while she's on it yet) and came
// to her seat from (`came`). It says whether it's `laid`, how many
// letters, whether one is waited on, the side, whether the ground is
// `gone` from under what lay there, and the ends the puppy `leaves` by
// and `enters` by, as they were given. With something up it keeps the
// side it's on, as it's laid there (`rows.held`, laid() on that side);
// with nothing, it's laid afresh (`rows.free`, laid() on either).
function wants(up, now, rows) {
    const lay = up ? rows.held : rows.free;
    const count = now.here ? lay?.fit ?? 0 : 0;
    return { laid: now.here, count, waited: now.waited && count > 0, side: lay?.side ?? 0,
        gone: !(now.here || now.stands), leaves: now.here ? null : now.left ?? null,
        enters: now.came ?? 0 };
}

// What her report says of the ledge as it `stands` (Mail.frame()), `lies`
// (laid()) and was `asked` (the margin's count): how many letters the
// margin says, how many are his to see whole, lying or held up to him, and
// how many are drawn at all, the side they lie on, where each that lies
// begins across the screen, and the puppy, its pose, its place and
// whether it `offers` him the letter somebody waits on, or null; so a
// case on niri reads what's drawn beside her, and none reads a drawing's
// name to learn that somebody waits.
function said(stands, lies, asked) {
    const seated = lies !== null;
    const lying = seated ? stands.lie.length : 0;
    const held = seated && stands.held !== null ? 1 : 0;
    return {
        asked,
        letters: seated && stands.shut === null ? lying + (stands.offers ? 1 : 0) : 0,
        drawn: lying + held,
        side: lies?.side ?? 0,
        at: seated ? stands.lie.map(out => put(lies, out)) : [],
        puppy: seated && stands.puppy !== null ? {
            pose: stands.puppy.pose,
            x: put(lies, stands.puppy.x),
            up: 1,
            offers: stands.offers
        } : null,
        beat: stands.beat ?? ""
    };
}

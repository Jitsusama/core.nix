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
// its mouth on her side: one pack, 20 across and 12 tall, the same laid
// and worn, bigger than a letter (Joel, 2026-12-16: "the mailbag is smaller than
// the letters"; 2026-12-17: "Even his bag changes sizes when it is on or off him").
const BAG_INK = { left: 5, right: 24, tall: 12 };
// The lip of the bag's mouth, its first ink on her side: AIR past a full
// pile's last ink, fixed there however many lie, so nothing shifts as
// letters come. A letter is drawn only on her side of it, so one going
// in under it is hidden a column at a time. The bag's drawing begins BAG
// out. And where a letter begins as its ink meets the lip (MEETS), and
// where it's wholly under it (UNDER).
const LIP = FIRST + (MOST - 1) * FAN + INK.right + 1 + AIR;
const BAG = LIP - BAG_INK.left;
const MEETS = LIP - INK.right - 1;
const UNDER = LIP - INK.left;
// The first and last column a sitting puppy is inked in: side on and
// turned to her (Mail.DRAWN.sits), its chest two columns nearer the bag
// than when it sat square on.
const SITS = { left: 4, right: 27 };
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
// so the puppy's way in from behind that end is the shorter, and never
// the side the corner's things cut her top short on, since their clear
// line is no end of her top to come from behind; and where neither has
// it all, the side with more. With some of it there it keeps
// the `side` it's on (1 her right, -1 her left, 0 for either), so a count
// that changes moves nothing across her.
//
// It gives the `side`, how many `fit`, her `middle` and the `pixel`, which
// place a drawing by how far out it begins (put()); how far out her top
// `ends` on that side and how far `back` on her other, in drawing pixels,
// and the stretch of the screen between those ends, her `top`, past which
// nothing is drawn, so the puppy comes in from behind an end and goes out
// behind one, and which of the two is `closed`, the corner's line and no
// end of her top, on the pile's side (`ends`) or her other (`back`), so
// the puppy goes by the other (Rounds.way); how far past each of those
// ends the `screen`'s edge is and how far over her ground its `top`, in
// drawing pixels, since the puppy comes over the one or down from the
// other and never out of bare desktop at her window's corner (Joel,
// 2026-12-15: "i hate how he just appears"); the `y` they share with her;
// and the stretch the ledge `spans` across the screen, SHY short of its
// ink, which nothing she plays with crosses; null where she has no seat.
function laid(at) {
    if (!at.seat) {
        return null;
    }
    const middle = at.seat.x + at.wide / 2;
    const cornered = at.corner && at.seat.y < at.corner.below;
    const low = Math.max(0, at.column?.left ?? 0);
    const ends = Math.min(at.across, at.column ? at.column.left + at.column.width : at.across);
    const walled = Boolean(cornered) && at.corner.from < ends;
    const high = walled ? at.corner.from : ends;
    const room = { "1": (high - middle) / at.pixel, "-1": (middle - low) / at.pixel };
    const asked = Math.min(Math.max(at.count, 0), MOST);
    const roomier = room[1] >= room[-1] ? 1 : -1;
    const both = room[1] >= REACH && room[-1] >= REACH;
    const nearer = !walled && room[1] <= room[-1] ? 1 : -1;
    const roomy = room[1] >= REACH ? 1 : -1;
    const side = at.side || (both ? nearer : room[roomy] >= REACH ? roomy : roomier);
    const fit = Math.min(asked, most(room[side]));
    const far = Math.min(REACH, room[side]);
    const near = FIRST + INK.left - SHY;
    const edge = { "1": walled ? 0 : (at.across - ends) / at.pixel, "-1": low / at.pixel };
    return {
        side,
        fit,
        middle,
        pixel: at.pixel,
        ends: room[side],
        back: room[-side],
        closed: { ends: walled && side > 0, back: walled && side < 0 },
        top: { from: low, to: high },
        screen: { ends: edge[side], back: edge[-side], top: (at.seat.y + at.wide) / at.pixel },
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

// Where the puppy stands on the ledge as it lies at her new seat, `next`
// (laid()), from where it stands on the one that `lies`, without a step:
// how far out from her middle there its drawing begins (`x`) and the way
// it `faces`, as the ledge counts both from her and the pile's side. Null
// where her new top doesn't hold it whole on the same ground line, as
// another window's doesn't: only where her seat moved along its own top
// does it walk to her along it, its bag on, rather than go out behind an
// end and come in again (Joel, 2026-12-15: "follow after the kitty").
function along(lies, next, puppy) {
    if (!lies || !next || !puppy || !next.side || Math.abs(lies.y - next.y) >= 0.5) {
        return null;
    }
    const at = put(lies, puppy.x);
    const whole = top => at >= top.from - 0.5 && at + SQUARE * next.pixel <= top.to + 0.5;
    // Past the end of the top it stood on it was drawn for nobody, and
    // would appear from nothing on one that holds it.
    if (!whole(lies.top) || !whole(next.top)) {
        return null;
    }
    const out = next.side > 0 ? (at - next.middle) / next.pixel
        : (next.middle - at) / next.pixel - SQUARE;
    return { x: Math.round(out), faces: puppy.faces * lies.side * next.side };
}

// The ledge as it's laid next once her seat has moved along the top it
// `lies` on with the `puppy` stood there, its bag on and the pile in it:
// `at` as laid() takes it, her seat there the one she's bound for. It
// gives the `side` the pile lies on next, the one the puppy stands on
// already where that has room for it, so it walks the shorter way and
// not round behind her, and the `puppy` as it stands there (along());
// null where it has no way to her along one top.
function onward(lies, at, puppy) {
    if (!lies || !puppy || !at.seat) {
        return null;
    }
    const stands = put(lies, puppy.x) + (SQUARE * lies.pixel) / 2;
    const beside = laid(Object.assign({}, at, { side: stands < at.seat.x + at.wide / 2 ? -1 : 1 }));
    const next = beside.ends >= REACH ? beside : laid(Object.assign({}, at, { side: 0 }));
    const stood = along(lies, next, puppy);
    return stood === null ? null : { side: next.side, puppy: stood };
}

// Where the ledge is drawn once this turn is done, from where it's laid
// and drawn (`lay`, lays()) and whether the puppy `walks` to her along
// its top: stood packed, her seat moved along the top it stands on
// (onward()), and her sat. Walked to, it's drawn at her new seat in the
// turn the puppy is counted from there, so nothing is seen to jump, and
// it's laid `here` from then; anywhere else it's drawn where lays() says,
// here or not, as at her seat when nothing is up yet. Kept as a rule, and
// not as the view's own lines, since a slip in it there once left every
// ledge undrawn with no case to say so (2026-12-16).
function draws(lay, walks) {
    const walked = walks && lay.laid !== null;
    return { walks: walked, drawn: walked ? lay.laid : lay.drawn, here: lay.here || walked };
}

// Which way she's going across the screen, from the `trail` she left
// (where she was, `x`, null where that's not known, and her `way`, 1
// rightward, -1 leftward, 0 for neither) and what she does `now`: her way
// holds while she stays put, and is none where she's nowhere, where she
// wasn't seen before, or where the ground moves under her, as niri slides
// her workspace or scrolls her window, which is no walk of hers.
// The puppy leaves by the end of its top on the side she left by, and
// comes in at her new top by the end she came from, so across two tops
// side by side its way is the short one between them.
function trails(trail, now) {
    if (!now.place || now.moving || now.riding) {
        return { x: now.place?.x ?? null, way: 0 };
    }
    const gone = trail.x === null || now.carried ? 0 : now.place.x - trail.x;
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

// The side of the screen she left the ledge's top by, from what it `was`
// (null while she's on it yet), how the ledge `lies`, what she does `now`
// and `at`: how `wide` she is and her `way` since she left her seat
// (trails()). It's said once she's off the top (off()) and her way is
// known, or she has sat or gone nowhere without one, 0 then, and holds
// from there: straight up or down off its ground line she has gone by
// neither end yet, and the puppy waits with its bag on to see which.
function went(was, lies, now, at) {
    if (was !== null || !off(lies, now, at.wide)) {
        return was;
    }
    const stopped = !now.place || Boolean(now.sitting && now.home && there(now.place, now.home));
    return at.way !== 0 || stopped ? at.way : null;
}

// The column the ledge is drawn on: the one `under` her now while it's
// drawn at her seat (`drawn` where her `home` is), and the one it lay on
// `before`, while it's still drawn where she sat before. Sat at
// her next window with the puppy still packing at her last, the ledge
// there ends where that window's top does, not where the new one's does.
function bears(drawn, home, under, before) {
    return drawn && home && there(drawn, home) ? under : before;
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
    if (bound(now) === null) {
        return null;
    }
    if (laidAt && there(laidAt, now.home)) {
        return laidAt;
    }
    return now.sitting && there(now.place, now.home) ? { x: now.home.x, y: now.home.y } : null;
}

// The seat she sits at or is walking to on the window she's on, from what
// she does `now`; null as she leaves it (holds()).
function bound(now) {
    const gone = now.departing || now.moving || now.held || now.landed || now.riding;
    return now.home && now.place && !gone ? now.home : null;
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

// What's kept of the ground sliding under the row, from what was kept
// (`rode`) and what she does `now`: whether it slides `on`, niri taking
// her workspace off by a key or holding it between two under his fingers
// (Joel, 2026-12-16: "the cat still stays fixed on the screen when moving
// workspaces instead of staying fixed on the window it is perched on,
// same with the dog & mail &etc"), and whether she `moved` to another
// workspace while it did. For as long as it's on, the row is held just
// as it lay, the puppy in the drawing it was on: her screen draws it as
// far off as the workspace has gone, so no step of the round is taken,
// nothing new is laid and nothing is taken off it.
function rides(rode, now) {
    const on = Boolean(now.sliding);
    return { on, moved: on && (rode.moved || Boolean(now.moving)) };
}

// What she's read as doing `now`, the slide done, from what was kept of
// it (`rode`). Moved with it, she's moving yet, whatever she does by
// then, so what lay on the workspace she left is gone at once
// (grounded()), and is never found lying on the next one for her seat
// there being where her last was. A swipe let go back where it began is
// no move, and the row goes on as it lay. So it does where she moved and
// came `back` before the slide was done, the workspace she left in front
// again and the row ridden home with it: her screen says the slide over
// a call before it says she's no longer moving, and read as off for
// another window then, the puppy would pack beside a cat that never left.
function slid(rode, now) {
    if (!rode.moved) {
        return now;
    }
    return Object.assign({}, now, now.back ? { moving: false, departing: false }
        : { moving: true });
}

// How long her screen may say no seat for her before the ledge takes it
// that she has none, in ms. As the keys go to another window her tile is
// unheard for a report or two, she sat where she sat (a real niri,
// 2026-12-17), and taken at its word the pile was gone and the puppy came
// anew by the air (Joel, 2026-12-16 19:24Z: "he jumps up and down from
// the top"). A seat truly gone, her last window closed or the overview
// up, is empty yet by then, and the row goes six frames later.
const BLINKS = 100;

// Whether her seat is unsettled, from her `home` and what she does `now`:
// unsaid, or moved from under her, and no ride of hers set off yet, a
// report or two. Nothing is settled until it is, or BLINKS has passed.
function unsettled(home, now) {
    return !now.riding && (!home || Boolean(now.sitting && !now.departing && now.place
        && !there(now.place, home)));
}

// What she does `now` as the ledge takes it, from where it `lay` and is
// `drawn`. Riding her window sat on the row's line, as niri scrolls the
// strip, the row drawn where it lay, she's `carried` and not riding, her
// `home` where she rides to (her seat is the middle of what's seen of a
// window part off the glass): the row goes with her at once (lays()),
// and her screen draws it her lag short (Joel, 2026-12-16 06:19Z: "fixed
// on the window it is perched on, same with the dog & mail &etc").
function reads(now, lay, drawn) {
    const beside = Boolean(now.riding && now.sitting && now.place) && there(lay, drawn)
        && Math.abs(now.place.y - lay.y) < 0.5;
    return beside ? Object.assign({}, now, { riding: false, carried: true, home: now.place }) : now;
}

// Whether two places are one, to half a pixel. A place that's null is
// nowhere, so nothing is there: her screen says no seat for her as her
// last window closes or a workspace goes, and the puppy may be running
// after her just then (the ledge's strays()).
function there(one, other) {
    return Boolean(one && other) && Math.abs(one.x - other.x) < 0.5
        && Math.abs(one.y - other.y) < 0.5;
}

// Where the ledge is `laid` and where it's `drawn`, from where each `was`
// and whether anything is `up` on it, as she does what she does `now`
// (holds()), and whether it's laid `here`, where it's drawn, so the puppy
// may come. Her seat moved with her sitting on it, as a window dragged
// carries her, the ledge laid where it's drawn goes with her at once.
// Laid anywhere else, as she sits while it packs, it's drawn where it lay
// until the puppy has gone from there (Joel, 2026-12-15: "i hate how he
// just appears when the kitty picks a spot"), and only then by her.
function lays(was, now) {
    const held = holds(was.laid, now);
    const carried = held !== null && there(was.laid, was.drawn);
    const drawn = !was.up || carried ? held : was.drawn;
    return { laid: held, drawn, here: held !== null && drawn !== null && there(held, drawn) };
}

// What's wanted of the ledge, from whether anything is `up` on it and how
// things are `now`: whether it's laid `here` beside her, whether somebody
// is `waited` on, whether the ground it lay on still `stands`
// (grounded()), and the side of the screen she left its top by (`left`, 1
// or -1, 0 where that's not known, null while she's on it yet) and came
// to her seat from (`came`). It says whether it's `laid`, how many
// letters, whether one is waited on, which it's held out for only where
// her top has room for the puppy that holds it (REACH): on a shorter one
// the letter stays on the pile, where he sees it, rather than held out
// past the top's end, where he wouldn't; the side, whether the ground is
// `gone` from under what lay there, the ends the puppy `leaves` by and
// `enters` by, as they were given, and whether it's to go `after` her at
// once: she's `off` for another window, or sat there by now, and not
// along the top it stands on; and `along`, as it was given, where her
// way there is all level tops it can run after her on, in sight
// (Follows.heads), null where it isn't. With something up it keeps the
// side it's on, as it's laid there (`rows.held`, laid() on that side);
// with nothing, it's laid afresh (`rows.free`, laid() on either).
function wants(up, now, rows) {
    const lay = up ? rows.held : rows.free;
    const count = now.here ? lay?.fit ?? 0 : 0;
    const shown = count > 0 && lay.ends >= REACH;
    return { laid: now.here, count, waited: now.waited && shown, side: lay?.side ?? 0,
        gone: !(now.here || now.stands), leaves: now.here ? null : now.left ?? null,
        enters: now.came ?? 0, after: !now.here && (now.off ?? false),
        along: now.here ? null : now.along ?? null };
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

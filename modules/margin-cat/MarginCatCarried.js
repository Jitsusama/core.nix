// How the margin cat goes with its window as niri moves it under it
// (MarginCatScreen.qml's follow, carried and rideTo): whether it rides
// niri's scroll from where it's drawn, walks on to its seat or sits there
// at once, and where a ride sets off. It's kept apart from the way
// between workspaces (MarginCatStacked.js) so the view's choices here are
// reached by Qt cases (tests/margin-cat-one-screen.qml) rather than only
// by its wiring.
.pragma library
.import "MarginCat.js" as MarginCat
.import "MarginCatLedges.js" as Ledges

// A ride on niri's scroll to `to`, which niri set off at `told.at` on its
// `told.spring`, from where the cat was drawn as niri set it off: at `place`, short
// of it by what was left then of the ride `carry` under way, or by nothing
// (MarginCatScreen.qml's rideTo). The scroll turned back mid-way carries
// on from where the cat was as niri turned it, never from where it's drawn
// now, which would count the time since twice and set it ahead of its
// window.
function rides(carry, place, to, told) {
    const { at, spring } = told;
    const left = carry === null ? { x: 0, y: 0 }
        : MarginCat.lags(carry.from, Math.min(at - carry.at, carry.ends), carry.spring);
    const from = { x: place.x + left.x - to.x, y: place.y + left.y - to.y };
    return { from, at, ends: MarginCat.slides(spring), spring };
}

// The window whose scroll carries the cat as it waits for the keys to
// rest (MarginCatScreen.qml's carried): the one it sat on, `sat`, or, let
// go, the one it `landed` on (MarginCatGames.js's drop), and none on the
// floor, where no scroll moves it.
function carriedBy(landed, sat) {
    return landed === null ? sat : landed.id ?? null;
}

// How far niri's scroll of the strip carried the cat's window, `before` as
// the cat last heard it and `after` as it is now (MarginCatTiles.js's of),
// while the keys give the cat no seat (MarginCatScreen.qml's follow): as
// niri says that window scrolled wholly off the screen before it says the
// keys left it, and as well with the keys on another screen or the
// overview open, or their window gone fullscreen. The answer is any move
// across of half a pixel or more, on the screen or off it, the window
// keeping its column, size and top, since a scroll moves nothing else; so
// the cat only ever goes with its own window, which is harmless wherever
// the keys are. None comes for a floating window, for one put in another
// column or on another workspace, or grown, shrunk or moved up or down, as
// going fullscreen does, all of which the cat leaves rather than rides;
// and none for a window that didn't move.
function scrolledOff(before, after) {
    if (!before || !after || before.column === null || after.column !== before.column) {
        return null;
    }
    const kept = Math.abs(after.top - before.top) < 0.5
        && Math.abs(after.width - before.width) < 0.5
        && Math.abs(after.height - before.height) < 0.5;
    const across = after.left - before.left;
    return kept && Math.abs(across) >= 0.5 ? { x: across, y: 0 } : null;
}

// Whether the keys' `column` gives no seat only because niri tells it at or
// under the foot of a screen `down` high (MarginCat.sits), which it does
// until the row over it has shrunk, however long that window's program
// takes: the cat holds where it is for all of that (MarginCatScreen.qml's
// leaving), since gone after a moment it was put on its seat with no walk
// as the true word came. A column with a seat, none, or a screen going
// away, its height not said, answers false.
function footed(column, down) {
    return !!column && typeof down === "number" && column.top >= down;
}

// What follow() takes of how niri moved the windows from `saw`, as it last
// heard them, to `now` (MarginCatTiles.js's of), for the cat as `at` has
// it: `going` null while it sits, "" on a walk to `goingTo`, or the kind
// of what else it's doing, as "puppy" for a visit over `sat`; `byHand`
// for what his hand set off; `landed` (carriedBy); and whether the keys
// give it a seat (`seated`). The answer is `how` it's taken, `on` which
// window and `by` how far: "cuts" the puppy's visit, "catches" a walk not
// his hand's, or "carries" a cat sitting; null where that window didn't
// move, or the cat does anything else. With a seat any move counts
// (MarginCat.carries); with none only a scroll's (scrolledOff), since a
// window gone fullscreen leaves none either. A move is taken in the
// layout that says it, whether or not the keys have left that window:
// niri can say the window scrolled wholly off the screen first, and the
// next layout's `saw` holds that move no longer, so a walk left to go on
// rested over the air, and a visit was never cut.
function moveTaken(saw, now, at) {
    const tileIn = (tiles, id) => (tiles ?? []).find(one => one.id === id);
    const by = id => id === null ? null
        : at.seated ? MarginCat.carries(saw, now, id)
        : scrolledOff(tileIn(saw, id), tileIn(now, id));
    const on = at.going === null ? carriedBy(at.landed, at.sat)
        : at.going === "puppy" ? at.sat
        : at.going === "" && !at.byHand ? at.goingTo
        : null;
    const moved = by(on);
    if (moved === null) {
        return null;
    }
    const how = at.going === null ? "carries" : at.going === "puppy" ? "cuts" : "catches";
    return { how, on, by: moved };
}

// Where the cat goes as niri carries its window away and ends the puppy's
// visit (MarginCatScreen.qml's follow), and how: to its seat `home` on that
// window, or, with none, the window scrolled wholly off the screen, from
// its `place` as far as niri carried it, `by`; none from nowhere. It
// "rides" there on niri's spring while that spring slides its window
// (`at.scrolling`: the strip scrolled, or its column moved beside another
// opening, closing or resizing), or to wholly off the screen, where only a
// scroll leaves it; and "sits" there at once as a floating window dragged
// carries it, which niri doesn't animate, as backOn has it. Its place cut
// mid-hop is a leap's frame above its seat, so it goes to that seat rather
// than keeping the leap. Nowhere before, it sits on its seat at once, as
// backOn has it, since a ride sets off from where it's drawn (rides).
function visitCut(home, place, by, at) {
    const to = home ?? (place === null ? null : { x: place.x + by.x, y: place.y + by.y });
    if (to === null) {
        return null;
    }
    const off = to.x + at.wide <= 0 || to.x >= at.across;
    return { to, how: place !== null && (at.scrolling || off) ? "rides" : "sits" };
}

// How the cat goes back to its seat `there` on the column it sat on, as
// niri's layout has it, from its `place` (MarginCatScreen.qml's follow):
// "walks" there as its column was grown or shrunk across (`at.reshaped`),
// or as it was held short of that seat, its walk there caught by a scroll
// (`at.held`), never put there at once; "stays" where it's there already,
// a ride under way running on as its window's spring does, never set off
// again from a lag gone by, as the keys come back to a column still in
// view; "waits" where niri's scroll carried it with this window while the
// keys were elsewhere, the window cut by the screen's edge and not moved
// since (`at.carried`, carriedHere): niri says the keys back on a column
// and the scroll that brings it back in two words, and the first alone
// leaves its window where the scroll away put it, whose seat is over
// what's seen of it, not where the cat rode, so put there at once it
// jumped along its window and rode back from there as the second word
// came (the net, 2026-12-07, its seat at once at 956, neither where it was
// held nor its seat); "rides" with its window from where it's drawn while
// niri's spring
// slides its window, a ride under way (`at.riding`) or a scroll or its
// column moved beside another, either told of by niri within its spring
// (`at.scrolling`), or from wholly off the screen,
// where only a scroll leaves it; and "sits" there at once otherwise,
// nowhere before or as a floating window dragged carries it, which niri
// doesn't animate.
function backOn(place, there, at) {
    if (place === null) {
        return "sits";
    }
    if (at.reshaped || at.held) {
        return "walks";
    }
    if (Math.abs(place.x - there.x) < 0.5 && Math.abs(place.y - there.y) < 0.5) {
        return "stays";
    }
    if (at.carried) {
        return "waits";
    }
    const off = place.x + at.wide <= 0 || place.x >= at.across;
    return at.riding || at.scrolling || off ? "rides" : "sits";
}

// Where niri's move last carried the cat while the keys were elsewhere:
// the window it was `on`, that window's tile as the move left it (`tile`,
// MarginCatTiles.js's of) and the cat's `place` once carried, for
// carriedHere to know it by. None where the `keys` were on that window as
// it moved, since they can't come back to it, nor with no tile or place.
function carriedTo(on, tile, place, keys) {
    return tile && place && keys !== on
        ? { on, left: tile.left, top: tile.top, x: place.x, y: place.y } : null;
}

// Whether the cat still stands where niri last carried it (`to`,
// carriedTo, null for none) with the window `id`, and niri has a scroll
// back to say, as `at` has them now: that window's `tile` is where the
// carry left it and the cat's `place` where it left the cat, each within
// half a pixel, and the tile reaches past an edge of a screen `across`
// wide, since niri scrolls the keys' column back only where it isn't all
// in view. Anything that moved either since, a walk, a drop, a layout,
// answers false.
function carriedHere(to, id, at) {
    const { tile, place, across } = at;
    const near = (a, b) => Math.abs(a - b) < 0.5;
    return !!to && !!tile && !!place && to.on === id
        && near(tile.left, to.left) && near(tile.top, to.top)
        && near(place.x, to.x) && near(place.y, to.y)
        && (tile.left < 0 || tile.left + tile.width > across);
}

// Whether a cat drawn at `at`, `size` {wide, tall, air}, stands on the top
// of `tile` (MarginCatTiles.js's of), its middle over it and its feet on
// it, as a walk along that top has it; not mid-leap, on a side or on
// another window's top. Only then can it ride that window and sit.
function standsOnTop(at, tile, size) {
    if (!at || !tile) {
        return false;
    }
    const middle = at.x + size.wide / 2;
    return middle >= tile.left && middle <= tile.left + tile.width
        && Math.abs(at.y - Ledges.stands(tile.top, size)) < size.air / 2;
}

// What a walk does, caught as the window it walks to, `tile` as it was,
// moves under it (MarginCatScreen.qml's follow): "holds" where it's drawn
// and rides that window, short of its seat, only standing on its top as
// niri scrolls the strip (`at.scrolling`), its spring the one the ride
// runs on; and "walks on" to that window where it moved otherwise, from
// the air of a leap or a side, or as a floating window dragged or a
// column moved beside it carries it, which no scroll of niri's draws.
function caught(drawn, tile, at) {
    return at.scrolling && standsOnTop(drawn, tile, at) ? "holds" : "walks on";
}

// A view under his fingers (Joel, 2026-12-14: "when i use my touchpad to move my window over
// and haven't committed to it yet, the cat stays fixed on the screen instead of staying in
// the window position it was in"). niri's layouts say where each tile rests, and a view a
// gesture holds rests nowhere, so niri says apart how far it has dragged a workspace's tiles
// from there and how fast (modules/niri's says-a-dragged-view.patch, Niri.qml's viewDragged).
// What the cat keeps of it: `phase`, "rests" with nothing dragging, "held" under his fingers
// or "freed" as niri's spring takes the view from where he let it go.
function undragged() {
    return { phase: "rests", by: 0, velocity: 0, at: 0, behind: 0 };
}

// Whether a view dragged on `workspace` carries a cat that stands on the window `on`, among
// niri's `windows`: only a tiled window of that workspace goes with its view, where a floating
// one, another workspace's or the floor of an empty one stays as the view goes by.
function dragCarries(windows, on, workspace) {
    const stood = on === null || on === undefined ? undefined : windows[on];
    return stood !== undefined && stood !== null && stood.is_floating !== true
        && stood.workspace_id === workspace;
}

// What niri's word `drag` (NiriRecords.dragOf) makes of what was kept, `was`, heard at
// `now` by a cat whose frames show niri's motion `behind` ms late (MarginCat.behind). A view
// let go counts from as long before as the cat is behind, so it goes with its window rather
// than after it; and one said let go that was never seen held is a gesture long over, which
// the daemon keeps the last word of, so it changes nothing.
function dragHeard(was, drag, now, behind) {
    if (drag.held) {
        return { phase: "held", by: drag.by, velocity: drag.velocity, at: now, behind };
    }
    if (was.phase !== "held") {
        return was;
    }
    return { phase: "freed", by: drag.by, velocity: drag.velocity, at: now - behind, behind };
}

// How long niri's last word of a held view's speed counts whole, in ms, and by when it counts
// for nothing: fingers that stop send no more words, so a speed heard longer ago than a
// few frames is one they no longer have.
const DRAG_FRESH = 16;
const DRAG_STALE = 60;

// How far a view let go at a speed of one pixel a second, from where it comes to rest, has
// gone `t` ms on, in pixels, on niri's `spring`: its answer to a push, where slid() is its
// answer to being let go from rest.
function thrown(t, spring) {
    const w = Math.sqrt(spring.stiffness);
    const beta = spring.damping * w;
    const slow = spring.slowdown ?? 1;
    const s = Math.max(0, t) / 1000 / slow;
    const envelope = Math.exp(-beta * s);
    if (Math.abs(beta - w) < 1e-6) {
        return slow * envelope * s;
    }
    if (beta < w) {
        const w1 = Math.sqrt(w * w - beta * beta);
        return slow * envelope * Math.sin(w1 * s) / w1;
    }
    const w2 = Math.sqrt(beta * beta - w * w);
    return slow * envelope * Math.sinh(w2 * s) / w2;
}

// How far right of its place the cat is drawn at `now`, in pixels, by what's kept of a drag,
// `kept`: held, as far as niri said, and as much further as the view has gone at its speed
// since niri drew what it said, for as long as that speed is fresh; freed, as far as the view
// is from its rest on niri's `spring`, let go that far off at that speed. The ride niri's
// layouts then set off (rideTo) runs from rest on the same spring, and the two add to the
// one motion niri draws.
function dragged(kept, now, spring) {
    if (kept.phase === "held") {
        const age = Math.max(0, now - kept.at);
        const counts = age <= DRAG_FRESH ? 1
            : Math.max(0, (DRAG_STALE - age) / (DRAG_STALE - DRAG_FRESH));
        return kept.by + kept.velocity * (kept.behind + Math.min(age, DRAG_FRESH)) / 1000
            * counts;
    }
    if (kept.phase === "freed") {
        const t = Math.max(0, now - kept.at);
        return kept.by * (1 - MarginCat.slid(t, spring)) + kept.velocity * thrown(t, spring);
    }
    return 0;
}

// Whether what's kept of a drag still moves the cat at `now`, so the screen draws it each
// frame: held, while niri's last word of its speed counts, and freed, until niri's spring
// has settled, `slides` ms on (MarginCat.slides). A clock stepped back ends either, rather
// than drawing it aside until the clock comes round again.
function dragMoves(kept, now, slides) {
    const age = now - kept.at;
    if (age < 0) {
        return false;
    }
    if (kept.phase === "held") {
        return kept.velocity !== 0 && age < DRAG_STALE;
    }
    return kept.phase === "freed" && age < slides;
}

// What's kept of a drag put with no frame drawn for it, as { kept, by, runs }: held, as far
// off its place as niri last said, and let go, at its place with nothing kept.
function dragPut(kept) {
    return kept.phase === "held" ? { kept, by: kept.by, runs: false }
        : { kept: undragged(), by: 0, runs: false };
}

// What a frame at `now` makes of what's kept of a drag, as { kept, by, runs }: how far off its
// place it's drawn (dragged), and whether the next frame draws it afresh (dragMoves); put
// (dragPut) once fingers that hold it have stopped or niri's spring has settled.
function dragFrame(kept, now, spring, slides) {
    return dragMoves(kept, now, slides) ? { kept, by: dragged(kept, now, spring), runs: true }
        : dragPut(kept);
}

// Workspaces under his fingers (Joel, 2026-12-16: "the cat still stays fixed on the screen
// when moving workspaces instead of staying fixed on the window it is perched on, same with
// the dog & mail &etc"). niri says a workspace in front once a gesture lets go onto it, so
// it says apart how far below its rest the one in front is drawn while a gesture holds a
// screen's workspaces between two (modules/niri's says-a-dragged-switch.patch, Niri.qml's
// switchDragged). What a cat that keeps `was` makes of niri's word `drag` of it, heard at
// `now` with `front` the workspace in front, as dragHeard does, with the workspace it began
// on: a lift held is that workspace's until it's let go, though niri's word of the next in
// front come first; null for a word of another workspace's, or one that changes nothing.
function liftHeard(was, drag, front, heard) {
    if (drag.workspace !== (was.phase === "held" ? was.workspace : front)) {
        return null;
    }
    const kept = dragHeard(was, drag, heard.now, heard.behind);
    return kept === was ? null : Object.assign(kept, { workspace: drag.workspace });
}

// niri's word of a lift let go, made up from its last of it held: said as niri's word of
// the next workspace in front comes, so a letting go that comes after it, or never, leaves
// nothing held. liftHeard makes nothing of it where none is held.
function liftLetGo(kept) {
    return { workspace: kept.workspace, by: kept.by, velocity: kept.velocity, held: false };
}

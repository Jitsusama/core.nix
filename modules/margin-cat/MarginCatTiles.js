// How the margin cat reads niri's layout: each window's tile where niri
// says it will come to rest, in its workspace's own view, the screen's for
// the one shown (modules/niri/tiled-positions.patch), in the terms
// MarginCatPaths.js takes. MarginCatScreen.qml asks it, passing what Niri
// holds, so its bindings still follow every change niri reports; it's kept
// apart because what niri says, and how, changes for reasons of its own.
.pragma library

// A window's tile where it's on the shown workspace of the screen named
// `output`, null where it isn't: its left, top and width, and whether it
// floats, being in no column of niri's scrolling layout.
function tile(windows, workspaces, output, id) {
    const shown = id === null ? undefined : windows[id];
    const at = shown?.layout?.tile_pos_in_workspace_view;
    const workspace = shown ? workspaces[shown.workspace_id] : null;
    if (!at || workspace?.output !== output || !workspace.is_active) {
        return null;
    }
    return {
        left: at[0],
        top: at[1],
        width: shown.layout.tile_size[0],
        floats: !shown.layout.pos_in_scrolling_layout
    };
}

// Whether no window is on a workspace at all, laid out or not: niri says a
// workspace shown before its windows' tiles there, as it slides to one or
// takes a new scale, so their tiles alone would say it empty a moment.
function empty(windows, workspaceId) {
    return !Object.values(windows).some(one => one.workspace_id === workspaceId);
}

// Whether `tiles` hold the window `seat` in place on a screen `down` high: among them, and not
// told at or under the screen's foot, where niri parks a window taken into the column beside it
// until the window over it has shrunk (MarginCatCarried.js's footed). A screen going away, its
// height not said, parks none.
function holds(tiles, seat, down) {
    const its = tiles.find(one => one.id === seat);
    return its !== undefined && !(typeof down === "number" && its.top >= down);
}

// What a walk off its seat rides from (MarginCatFalls.js's rides and
// drops): the tiles `saw` as last seen, or, where they don't hold the
// window `seat` it stands on in place (holds), `held`, as they last did.
// niri says a window closed before it lays its column out again, and
// sitting, the shell hears no other tile, so the walk off would know no
// row it sat on and fall rather than ride (a nested niri, 2026-11-14);
// and it says a window taken into the column beside it at the screen's
// foot a word before its row, so the walk after it knew no top under it
// and fell where put out of a column it rides (a real niri, 2026-12-18).
function before(saw, held, seat, down) {
    return seat === null || seat === undefined || holds(saw, seat, down) ? saw : held;
}

// What niri last said of a motion of `kind` on a workspace's windows: each
// window whose layout tells of one, how long before that layout went out
// it began, in ms, and the layout that said it: niri's own word, as its
// tile_animation (modules/niri/tiled-positions.patch), so a cat a scroll
// carries goes with its window ("ViewMove").
function told(windows, workspaceId, kind) {
    return Object.values(windows)
        .filter(one => one.workspace_id === workspaceId && one.layout?.tile_animation === kind
            && typeof one.layout?.tile_animation_began_ms_ago === "number")
        .map(one => ({ id: one.id, ago: one.layout.tile_animation_began_ms_ago,
            layout: one.layout }));
}

// When the latest motion `said` (told) began, on the clock `now` is read
// from, null for none, with when each window's word of it began (`tiles`),
// dated once, as it's first heard: `now` less how long before its layout
// went out niri says it began. niri says a motion as it begins, never as
// it ends (tiled-positions.patch), so a window keeps the word of its last
// scroll until its next layout. Each word is dated by niri's begin, not by
// when the shell heard it, so a scroll's word left on some windows as
// another's layout comes, a column resized or a window closed, keeps its
// old begin and reads as ended, and a layout sent again mid-scroll keeps
// the scroll's own. A word is the one heard before only while its layout
// is the very one that said it, since niri says each layout anew: a new
// scroll said, as most are, 0 ms after it began, as the last was, is
// dated anew.
function hears(heard, said, now) {
    const tiles = {};
    let at = null;
    for (const one of said) {
        const was = heard?.tiles?.[one.id];
        const same = was !== undefined && was.ago === one.ago && was.layout === one.layout;
        const began = same ? was.at : now - one.ago;
        tiles[one.id] = { ago: one.ago, at: began, layout: one.layout };
        at = at === null ? began : Math.max(at, began);
    }
    return { tiles, at };
}

// Whether the motion `heard` tells of still runs `now`, begun less than
// `lasts` ms ago, niri's spring's length; never for none, nor for one
// begun after `now`, a clock stepped back, which would otherwise hold it
// running until the clock came round again.
function runs(heard, now, lasts) {
    return heard !== null && heard.at !== null && now >= heard.at && now - heard.at < lasts;
}

// The motion `heard` (hears) as it tells of window `on` alone: when that
// window's own word of it began, null for none, as runs() reads it. niri
// puts a column's move on the tiles of each column it moves, so the cat
// rides only the one it's carried by, and every window's word is heard,
// each dated as it came, so a word asked of late keeps its own begin.
function heardOf(heard, on) {
    return { at: heard?.tiles?.[on]?.at ?? null };
}

// When the slide under the cat began, on the clock `now` is read from:
// the later begin of the motions `heard` (hears, heardOf) that still run
// `now` (runs), null where none does. niri draws a window by every motion
// still running, the view's scroll and its column's move together, but
// says only each tile's latest begun one, and the cat rides one spring.
// From the later begin, a column's move begun inside a scroll's spring is
// ridden as niri draws it and the scroll's rest late, by the time between
// them; from the earlier, the move would be ridden early, the cat ahead of
// its window, which reads as the cat leaving it.
function slideBegan(heard, now, lasts) {
    const running = heard.filter(one => runs(one, now, lasts)).map(one => one.at);
    return running.length === 0 ? null : Math.max(...running);
}

// The tiles of a workspace's windows, each with its column and its row in
// niri's scrolling layout, both null for a floating one, and its window's id.
function of(windows, workspaceId) {
    if (workspaceId === null || workspaceId === undefined) {
        return [];
    }
    return Object.values(windows)
        .filter(one => one.workspace_id === workspaceId
            && one.layout?.tile_pos_in_workspace_view && one.layout?.tile_size)
        .map(one => ({
            left: one.layout.tile_pos_in_workspace_view[0],
            top: one.layout.tile_pos_in_workspace_view[1],
            width: one.layout.tile_size[0],
            height: one.layout.tile_size[1],
            column: one.layout.pos_in_scrolling_layout?.[0] ?? null,
            row: one.layout.pos_in_scrolling_layout?.[1] ?? null,
            id: one.id
        }));
}

// A workspace's tiles `by` pixels lower on the screen, where a slide cut
// short had them (MarginCatStacked.js's ranBefore).
function lowered(tiles, by) {
    return by === 0 ? tiles
        : tiles.map(one => Object.assign({}, one, { top: one.top + by }));
}

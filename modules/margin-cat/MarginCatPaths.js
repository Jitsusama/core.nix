// The margin cat's ways through the world (MarginCatScreen.qml): each screen's workspaces
// stacked one above another at niri's gap, as niri lays them out, and the cat getting about
// them as a cat would. It walks along the tops of their columns, leaps each gap between two,
// climbs their sides and finds its way up through them (MarginCatRoutes.js) (Joel,
// 2026-11-13: "it should stay on top of the previous workspaces window ... i also want it to
// climb up, which will require it pathfinding through the spaces between windows"; "when
// crossing across gaps between windows, the kitty should jump"). It hopped across the
// margin's marks at the top centre too, until the row of them went (Joel, 2026-12-14: "I am
// not a fan of the icons on the top of my screen"); what stands in the corner now it keeps
// off by where it sits and plays (MarginCat.js's sits). A way is a run of beats
// (MarginCatWays.js), each a pose of the theme's own, and frame() says where it is at each
// moment of one.
.pragma library
.import "MarginCat.js" as MarginCat
.import "MarginCatRoutes.js" as Routes
.import "MarginCatWays.js" as Ways
.import "MarginCatFalls.js" as Falls
.import "MarginCatFloats.js" as Floats
.import "MarginCatLedges.js" as Ledges
.import "MarginCatPosed.js" as Posed

// How far above the higher end a leap rises, in its cells, but one across a gap (Ways.across).
const RISES = 1;
// How far down a side she dives as she tips over a top's edge onto it, in her cells: the
// length of her but her tail, so her hind paws are on the side as she starts to walk down
// it, never on the air over the gap.
const TIPS = 14;

const holds = Ways.holds;
const staged = Posed.staged;

// Each column of a workspace, from its tiles ({ left, top, width, height, column, row },
// niri's tile_pos_in_workspace_view, tile_size and place in its scrolling layout, and its
// window's `id`) in its own view, moved `dy` down: across from `left` to `right`, from its
// `top` to its `bottom`, and its `rows` stacked from the top, each with its window's `id`, its
// `row`, 1 at the top, and niri's `column`. A tile with no column, floating, is no ground.
function columns(tiles, dy) {
    const by = {};
    for (const tile of tiles ?? []) {
        if (tile.column === undefined || tile.column === null) {
            continue;
        }
        const row = { top: tile.top + dy, bottom: tile.top + tile.height + dy, id: tile.id,
            row: tile.row, column: tile.column };
        const was = by[tile.column];
        by[tile.column] = was ? {
            left: Math.min(was.left, tile.left),
            right: Math.max(was.right, tile.left + tile.width),
            top: Math.min(was.top, row.top),
            bottom: Math.max(was.bottom, row.bottom),
            rows: was.rows.concat([row])
        } : { left: tile.left, right: tile.left + tile.width, rows: [row],
            top: row.top, bottom: row.bottom };
    }
    return Object.values(by).map(column => Object.assign(column, {
        rows: column.rows.sort((one, other) => one.top - other.top)
    })).sort((one, other) => one.left - other.left);
}

// `x` kept on the screen, where its width is given; with no screen it's held only at the left.
function onScreen(x, at) {
    return Math.min(Math.max(x, 0), (at.across ?? Infinity) - at.wide);
}

// Whether she comes to where she is in her stride: the leg before a walk or a climb as long
// as she is or longer, so what she does next she does at her pace rather than from a stand.
function strides(way) {
    const one = way.legs[way.legs.length - 1];
    return (one?.kind === "goes" || one?.kind === "climbs")
        && Math.abs(one.to.x - one.from.x) + Math.abs(one.to.y - one.from.y) >= way.at.wide;
}

// Along the tops of `cols` from where it is to `x`: each gap between two columns it passes
// is leapt. Walked up to in her stride she bounds it; from a stand she crouches first; and
// she lands only where she stops, as onward() has it (Joel, 2026-12-15: "her hop across
// window boundaries looks choppy"; "consistent animation speeds, particularly when
// traveling over distances").
function along(way, x, cols) {
    const at = way.at;
    const dir = Math.sign(x - way.x);
    if (dir === 0) {
        return;
    }
    Posed.stridesFrom(way, Math.abs(x - way.x));
    way.facing = dir;
    const ground = to => {
        const column = Routes.columnAt(cols, to, at.wide);
        return column ? Routes.stands(column.top, at) : way.y;
    };
    const stops = [];
    const ordered = dir > 0 ? cols : cols.slice().reverse();
    const passes = (begins, ends) => (begins - (way.x + at.wide / 2)) * dir > 0
        && (x + at.wide / 2 - ends) * dir > 0;
    for (let i = 1; i < ordered.length; i++) {
        const edge = dir > 0 ? ordered[i - 1].right : ordered[i - 1].left;
        const next = dir > 0 ? ordered[i].left : ordered[i].right;
        if ((next - edge) * dir > 0 && passes(edge, next)) {
            stops.push({ at: dir > 0 ? edge - at.wide : edge, kind: "leaps",
                to: { x: dir > 0 ? next : next - at.wide, y: Routes.stands(ordered[i].top, at) } });
        }
    }
    stops.sort((one, other) => (one.at - other.at) * dir);
    for (const stop of stops) {
        // Past where it would leap from already, it goes on from where
        // it is rather than back to it.
        if ((stop.at - way.x) * dir < 0) {
            continue;
        }
        Ways.goes(way, stop.at, ground(stop.at));
        const bounds = strides(way);
        if (!bounds) {
            holds(way, "crouches", MarginCat.CROUCHES);
        }
        Ways.across(way, stop.to, undefined, Ledges.ceiling(cols, way, stop.to, at.wide));
        staged(way, [], bounds ? { flows: true } : {});
        holds(way, "lands", MarginCat.LANDS);
    }
    Ways.goes(way, x, ground(x));
}

// Its last steps onto its seat `to`, and no further, and a crouch a moment as it stops: never
// past it and back with its paws still (Joel, 2026-11-14 17:19: "i never want the kitty to
// skid into place").
function arrives(way, to) {
    Ways.goes(way, to.x, to.y);
    holds(way, "lands", MarginCat.LANDS);
}

// Along a route's `stops` (MarginCatRoutes.js) over `now`'s columns from the first, where it
// is: up and down sides, along ledges and tops, over edges and across gaps with a leap.
function follows(way, stops, now) {
    let was = stops[0];
    for (const [i, stop] of stops.entries()) {
        const onto = { x: stop.x, y: stop.y };
        const dir = stop.y > way.y + 1e-6 ? 1 : -1;
        const next = stops[i + 1];
        const level = stop.kind === "side" && Math.abs(stop.y - way.y) < 1e-6;
        if (i === 0 || (stop.how === "climbs" && next?.how === "climbs")) {
            // Where it sets off, or partway up or down a side it climbs in one, its gaps leapt.
            continue;
        }
        if (stop.kind === "float" || was.kind === "float") {
            Floats.follows(way, stop, now);
        } else if (stop.how === "climbs" && Math.abs(stop.y - way.y) < 1e-6) {
            // A dive onto the side took her all the way: she stays as she clings.
        } else if (stop.how === "climbs") {
            // Up to a top she comes over, she climbs till her head's past its corner; down
            // to a ledge under her side's window, to where its side ends (offSide).
            const inward = next?.how === "mantles" || next?.how === "hops";
            const under = dir > 0 ? (inward ? -way.at.tall : 0)
                : next?.how === "mantles" ? Posed.reaches(way.at.tall) : 0;
            Posed.stridesFrom(way, (stop.y + under - way.y) * dir);
            Ways.clings(way, stop.side, dir);
            if ((stop.y + under - way.y) * dir > 0) {
                Ways.climb(way, now[was.c], stop.y + under, RISES / 2);
            }
        } else if (stop.how === "goes") {
            // A ledge has no gaps to leap, and no columns given, it walks at the height it's at.
            along(way, stop.x, stop.row === 0 ? now : []);
        } else if (stop.kind === "floor") {
            Ways.falls(Object.assign(way, { turn: 0 }), onto);
            holds(way, "lands", MarginCat.LANDS);
        } else if (stop.kind === "side") {
            // Along the screen's bottom to under it, from there.
            if (stop.how === "springs") {
                Ways.goes(way, stop.x, way.y);
            }
            const climbs = next?.how === "climbs" ? next.y - stop.y : 0;
            ontoSide(way, stop,
                level || stop.how === "over" ? { climbs, cols: now } : { heads: dir });
        } else {
            offSide(way, stop, was, now);
        }
        was = stop;
    }
}

// Onto a side at `stop`: over a top's edge, across a gap to the side facing it, or up to it
// or down from where she is, each but the first crouched for. Told how far she `climbs` it
// next, she comes onto it level and heads the way she'll climb; else she `heads` up it or
// down it as told. Over the end of the top she's on, with her length or more of side to go,
// she bends down over its corner (Posed.bends) or reaches up onto it (Posed.boards), at pace.
// Else she leaps in the drawings that round a corner (Posed.rounds): off the side she's on,
// if she's headed the other way, and onto this; to go down from level she goes out clear in
// the first, lowering herself in her stride, then tips and dives head first in the second.
// Across a gap to a side she goes up she's stretched for two thirds of the way and rears to
// it as she reaches it; to one level with her she leaps as a thing thrown goes where there's
// room over her (`cols`, Ways.across); and in her stride with no crouch (along()). Right under
// a side, as she is come along the floor, she turns to its window before she crouches, so she
// springs up paws to it and never at the screen's edge behind her (Joel, 2026-12-16).
function ontoSide(way, stop, { climbs = 0, heads = 0, cols }) {
    const over = stop.how === "over";
    const level = heads === 0;
    const clung = way.turn === 0 ? null : { facing: way.facing, turn: way.turn };
    const faces = Math.sign(stop.x - way.x) || (clung ? clung.turn : -stop.side);
    const bounds = !clung && !over && way.facing === faces && strides(way);
    if (!clung && way.facing !== faces) {
        way.facing = faces;
        holds(way, "turns", MarginCat.TURNS);
    }
    if (!over && !bounds) {
        holds(way, "crouches", MarginCat.CROUCHES);
    }
    Ways.clings(way, stop.side, heads || Math.sign(climbs) || (over ? 1 : -1));
    if (over && !clung && Math.abs(climbs) >= way.at.tall) {
        const strode = strides(way);
        Ways.leap(way, { x: stop.x, y: stop.y + Math.sign(climbs) * way.at.tall }, 0, "over");
        return climbs > 0 ? Posed.bends(way, stop, true, strode) : Posed.boards(way, strode);
    }
    const same = clung !== null && clung.facing * clung.turn === way.facing * way.turn;
    const off = clung && !same ? Posed.rounds(faces, clung, false) : [];
    const on = same ? [] : Posed.rounds(faces, way, true);
    const far = Math.min(TIPS * way.at.cell, climbs);
    const tips = !clung && level && far > 0;
    const strode = tips && strides(way);
    const out = Math.abs(stop.x - way.x) / way.at.cell;
    const arcs = !clung && !over && level && !tips;
    if (arcs) {
        Ways.across(way, stop, null, Ledges.ceiling(cols, way, stop, way.at.wide));
    } else {
        Ways.leap(way, stop, level ? 0 : RISES / 2, over ? "over" : null);
    }
    const lowers = strode ? [Object.assign({}, on[0], { pose: "pouncing" })] : [];
    const rears = !clung && !over && !tips && way.facing * way.turn < 0;
    staged(way, off.concat(lowers, tips || rears ? on.slice(0, 1) : [], tips ? [] : on),
        strode ? { flows: true, paced: true, crossed: out } : bounds ? { flows: true } : {});
    if (tips) {
        Ways.leap(way, { x: stop.x, y: stop.y + far }, 0, "tips");
        staged(way, on.slice(1), { flows: true });
    }
}

// Onto a ledge at `stop`: hauled up over the top of the side she's on (`was`), hopped in off
// it, or leapt across to from it or from another ledge. Up over its top from as far under
// it as she climbs to (follows) she bends over the corner (Posed.bends); come down a side
// head first to a ledge right beside her, no more than her height below, she steps down
// onto it (Posed.alights); either at her pace where she climbed to it, walking on and
// landing only where she stops, as she does leapt off it across a gap (onward()). Off a
// side any other way she crouches as she clung and goes through the drawings that round
// its corner (Posed.leaves): head up she comes down reaching.
function offSide(way, stop, was, now) {
    const { wide, tall } = way.at;
    const clung = was.kind === "side" && way.turn !== 0
        ? { facing: way.facing, turn: way.turn } : null;
    const down = clung !== null && clung.facing * clung.turn > 0;
    const up = stop.how === "mantles" && clung !== null && !down
        && way.y - was.y > Posed.reaches(tall) - 1e-6;
    const steps = down && Math.abs(stop.y - way.y) < tall + 1e-6
        && Math.abs(stop.x - way.x) < wide + 1e-6;
    const hauls = (up || steps) && strides(way);
    const leapt = stop.how === "leaps" && !steps;
    const faces = stop.how === "leaps" ? Math.sign(stop.x - way.x) || way.facing : -was.side;
    way.facing = clung ? way.facing : faces;
    if (leapt) {
        holds(way, "crouches", MarginCat.CROUCHES);
    }
    way.facing = faces;
    way.turn = 0;
    if (leapt) {
        Ways.across(way, stop, stop.how, down ? way.y : Ledges.ceiling(now, way, stop, wide));
    } else {
        Ways.leap(way, stop, up || steps ? 0 : RISES / (stop.how === "hops" ? 2 : 1), stop.how);
    }
    if (up) {
        Posed.bends(way, was, false, hauls);
    } else if (steps) {
        Posed.alights(way, clung, hauls);
    } else if (clung) {
        Posed.leaves(way, clung, leapt, down);
    }
    if (!hauls) {
        holds(way, "lands", MarginCat.LANDS);
    }
}

// Its last steps to its seat `to` from the ledge a route left it on: along the tops, its seat
// on one, or along its ledge; or, `to` the way onto a floating window (Floats.onto), to where
// it gets on (`via`) and on.
function seats(way, to, now) {
    const plan = to.via ? to : null;
    const goes = plan?.via ?? to;
    const tops = !Routes.floored(now, goes, way.at)
        && (Routes.standing(now, goes, way.at)?.row ?? 0) === 0;
    along(way, goes.x, tops ? now : []);
    if (plan) {
        Floats.lands(way, plan, strides);
    } else {
        arrives(way, to);
    }
}

// From under the screen up onto the side a route up begins on (`first`):
// out of sight to just under the screen's bottom, and from there up onto
// the column's side, so all of its leap that's seen is one.
function comesUp(way, first) {
    const below = way.at.height + way.at.cell;
    Ways.clings(way, first.side, -1);
    if (way.y < below) {
        Ways.leap(way, { x: way.x, y: below }, 0);
    }
    Ways.leap(way, { x: first.x, y: below }, 0);
    Ways.leap(way, { x: first.x, y: first.y }, RISES);
}

// A walk along the margin from `from` to its seat `to`, each { x, y }, over
// `at`'s `cols` (columns()): it turns its head the way it goes, thinks
// `pause` ms, draws back a cell crouched, and walks, as MarginCat.js's
// walk says, leaping each gap on the way. `hurried`, its seat moved under it, it neither thinks
// nor crouches, and turns only to go back the way it came from `facing`.
// Where the windows changed under it, it's first shoved clear, or grabs
// an edge or falls (MarginCatFalls.js), and sets off from there; set against a corner,
// from where it ends, once she's finished it (Falls.finishes). Null where it's already
// there, to the screen's pixel.
function walk(from, to, at) {
    if (there(from, to, at)) {
        return null;
    }
    const way = Falls.finishes(Falls.unlapped(closing(Object.assign({ seat: to }, at))), from);
    return Ways.timed(onward(way, to, way.at));
}

// `at` with the row it stands on (`at.on`) taken out of its `cols` and
// `closed` said, where a window of its column that was there `before`
// has grown over it: niri says the window over a closing one grew
// before it says that one closed (a nested niri, 2026-11-14). A window
// just opened may overlap it a moment too, and it stays for that.
function closing(at) {
    const column = (at.cols ?? []).find(one => one.rows.some(each => each.id === at.on));
    const row = column?.rows.find(one => one.id === at.on);
    const overlaps = (one, other) => one.top < other.bottom - 0.5
        && other.top < one.bottom - 0.5;
    const was = id => (at.before ?? []).reduce((all, one) => all.concat(one.rows), [])
        .find(one => one.id === id);
    const over = column?.rows.some(one => one !== row && one.id !== undefined
        && overlaps(one, row) && was(one.id) !== undefined && !overlaps(was(one.id), row));
    if (at.on === undefined || at.on === null || !over) {
        return at;
    }
    const rows = column.rows.filter(one => one !== row);
    const left = Object.assign({}, column, { rows, top: Math.min(...rows.map(one => one.top)),
        bottom: Math.max(...rows.map(one => one.bottom)) });
    return Object.assign({}, at, { closed: true,
        cols: at.cols.map(one => one === column ? left : one) });
}

// Whether `from` is `to`, to the screen's pixel.
function there(from, to, at) {
    const pixel = one => Math.round(one * at.ratio);
    return pixel(from.x) === pixel(to.x) && pixel(from.y) === pixel(to.y);
}

// A walk's legs onto `way`, from wherever it has got to, over `at`'s
// `cols`, as walk() says.
function onward(way, to, at) {
    const cols = at.cols ?? [];
    const legs = way.legs.length;
    Falls.fallsOn(way, cols, at);
    // On a floating window, it gets off first, or walks its top to a
    // seat on it; a seat on another, it makes for where it gets on.
    const from = { x: way.x, y: way.y };
    const aboard = Floats.on(at.floats, from, at);
    const stays = aboard !== null && aboard === Floats.on(at.floats, to, at);
    const plan = stays ? null : Floats.onto(from, to, cols, at);
    const goal = plan?.via ?? to;
    // Off the tops, to or from a window stacked under another, it finds
    // its way there, setting off the way its route first goes.
    if (!stays) {
        Floats.off(way, cols, goal, at);
        Floats.clears(way, cols, at);
    }
    const start = stays ? { kind: "floats" } : Falls.settle(way, cols, at);
    const tops = stays || Routes.alongTops(start, goal, cols, at);
    let stops = tops || start.kind === "below" ? null : Routes.route(start, goal, cols, at);
    if (start.kind === "below") {
        stops = Routes.up({ x: way.x, y: at.height }, goal, cols, at);
        if (stops !== null) {
            comesUp(way, stops[0]);
        }
    }
    const fell = way.legs.length > legs;
    const dir = Math.sign((stops?.[1] ?? goal).x - way.x) || at.facing || 1;
    // Down off a floating window or a fall the way she goes on, she's on her feet and turned
    // already, and stood a turn's time there for nothing.
    if (fell ? way.facing !== dir : !at.hurried || at.facing !== dir) {
        way.facing = dir;
        holds(way, "turns", MarginCat.TURNS);
    }
    if (!at.hurried && !fell) {
        holds(way, "thinks", at.pause ?? 0);
        const back = start.kind === "side" ? 0 : dir * MarginCat.DRAWS_BACK * at.cell;
        holds(way, "crouches", MarginCat.CROUCHES, { x: onScreen(way.x - back, at), y: way.y });
    }
    if (stops !== null) {
        follows(way, stops, cols);
    }
    Falls.turnsBack(way, legs, at);
    seats(way, plan ?? to, stays ? [] : cols);
    // She lands only where she stops: from a leap that flows, in her stride or off a side,
    // she walks on with no landing where she has her own length or more to go (Joel,
    // 2026-12-15: "her hop across window boundaries looks choppy").
    way.legs = way.legs.filter((one, i, all) => !(one.name === "lands" && all[i - 1]?.flows
        && all[i - 1].kind === "leaps" && strides({ legs: [all[i + 1]], at })));
    // Along a floating window's top, it's over the tiled windows behind
    // the whole way (MarginCat.above).
    if (stays) {
        Floats.aboard(way, legs);
    }
    return way;
}

// A move between workspaces, `way` 1 to the one below and -1 above. Through
// niri's slide it holds its ground, seated on the glass as the bar is while
// the world slides under it, rather than riding its window off the screen
// and coming back in somewhere else, which read as a teleport, and which
// the shell, hearing of a slide when niri is half done, could never keep in
// step with (VKCF3Z 4138e938, 4d18ade4). Once the slide settles it walks to
// its seat `to` on the new workspace's columns (`now`, tiles as columns()
// takes them) from where it held, as any walk does: on the ledge under it,
// as on a tiled workspace, whose tops land where the old ones were; out of
// a window's face the nearest way, never down through it; or a fall onto
// what's under it from the air. With nowhere to go, `to` null, it only
// holds. Its frames are `ahead` ms in, as late as it hears
// (MarginCat.behind), so the walk sets off as niri's slide stops.
function moves(from, to, at) {
    const spring = Object.assign({}, at.spring, { slowdown: at.slowdown ?? 1 });
    const ahead = (at.ahead ?? 0) + (at.way > 0 ? at.frame ?? 0 : 0);
    const way = Ways.begun(at, from);
    Ways.leg(way, "rides", from, { ms: MarginCat.slides(spring), slide: () => 0,
        posed: () => null });
    const now = columns(at.now, 0);
    if (to !== null && now.length > 0 && !there(from, to, at)) {
        onward(way, to, Object.assign({}, at, { cols: now, hurried: false }));
    }
    return Object.assign(Ways.timed(way), { way: at.way, ahead });
}

// Whether a move (moves()) `t` ms in, having `stepped` or not, finds its
// way to its seat again as niri says the new workspace's columns, rather
// than being cut short into a walk from where it's got to: while what it
// shows is still its hold, or until it takes a step. One told of its
// slide later than its hold lasts, on a screen drawing slowly, is still
// where it began, and cut short there it would walk without ever having
// moved (Y2YBTS, 2026-11-14, a0cd2ad5). One walked down as one screen
// (MarginCatStacked.js) finds it again till it drops into sight, since
// what's unseen of it is never drawn, so cut short it would set off from
// above the screen.
function replans(route, t, stepped) {
    const ahead = t + (route.ahead ?? 0);
    return !stepped || ahead < route.beats[0].ends || ahead < (route.drops ?? 0);
}

// A move `route` planned again `t` ms into its hold, its seat just said:
// past the hold, as niri says a seat late on a loaded machine, its way
// there begins at `t` from where the hold left it, never part way along.
function resumed(route, t) {
    const ends = route.beats[0].ends;
    return Object.assign({}, route, { ahead: Math.min(route.ahead ?? 0, ends - t) });
}

// Whether a move with no seat yet still holds `t` ms in: a little past the slide, for a seat
// niri says late, rather than gone and back with no walk.
function holdsOn(route, t) {
    return t + (route.ahead ?? 0) < route.beats[0].ends + MarginCat.LEAVES;
}

// Where a way has it `t` ms in (MarginCatWays.js's frame), and a move as
// far ahead as it was told of late; one walked as one screen
// (MarginCatStacked.js) where niri's slide has the ground it's on, by `carried`.
function frame(route, t) {
    const at = Ways.frame(route, t + (route.ahead ?? 0));
    const off = view(route, t);
    return off === 0 ? at : Object.assign(at, { y: at.y + off, carried: off });
}

// What a walk set off from `drawn`, a frame as frame() gives it, takes from it: the way it
// faces, the stride it's drawn in, how far into it, whether at its pace and how far past where
// it's drawn it had gone, so a way found again strides on (Ways.timed); the side she's turned
// to (Falls.holding); set against a corner, what's left of it (`rounding`, as Posed.remains
// says it); and, falling, how long she has fallen, so she falls on as fast (Ways.falls).
function setOffFrom(drawn) {
    return {
        facing: drawn?.facing ?? 0, drawnTurn: drawn?.turn ?? 0, rounding: drawn?.rest ?? null,
        drawnIn: drawn?.pose ?? null, drawnInto: drawn?.into ?? null,
        drawnAtPace: drawn?.atPace ?? false, drawnPast: drawn?.past ?? 0,
        drawnAboard: drawn?.aboard === true, drawnFell: drawn?.fell ?? 0
    };
}

// How far down the screen niri's slide still has a move's ground `t` ms
// in, in pixels, where it's walked as one screen: the workspace it left
// as far as the slide hasn't taken it, and so the one it goes to, which
// its way is laid over. None once the slide's done, or for any other way.
function view(route, t) {
    const stacked = route.stacked;
    if (!stacked) {
        return 0;
    }
    const slid = MarginCat.slid(t + (route.ahead ?? 0), stacked.spring);
    return slid >= 1 - stacked.spring.epsilon ? 0 : stacked.lift * (1 - slid);
}

// How a list the launcher shows takes what's changed under it while Joel
// looks at it: a session starting to work, a window renamed. Its rows
// stay in the order they're shown, each with what it says now, those new
// come at the end and those gone stay where they were, dimmed, until a key
// makes the list afresh, and the selection stays on its row, so nothing
// moves under the cursor (Joel, 2026-10-25: "it needs to be fucking stable
// and always make sense"). Only a search Joel types orders by rank
// (Rank.js). Apart from the launcher, so tests/steady.qml can hold it in
// Qt's own engine.
.pragma library

// The rows as they read now, in the order of those shown: each row shown
// as it is now, or as it was, `gone` and `went`, where it's no longer
// there, then each new one in its own order. A new one comes at the end,
// out of any place a tree would give it, so one that says how it reads
// ranked flat (`ranked`, as a session under its orchestrator does) reads so;
// a list shown afresh has nothing new, and keeps every row's own. `went`
// tells a row that left from one its source draws dimmed itself, gone but
// there, as Write in Slack stands dimmed until Slack answers. A row is
// known by `id`; rows alike in it pair off in their order, so two windows
// titled alike keep their places.
// The rows shown that may stand where they are as the list is said again:
// what ends a search comes after it all and is made again with it, so it's
// no row to hold in place (held, it stood dimmed above the one made
// again). An answer there only while nothing else was, as Ask's for two
// plain words, goes once it gives way (`gaveWay`) to what came after it,
// as the notices daemon's finds come a moment after the key, rather than
// standing dimmed above them with the selection on it.
function standing(shown, gaveWay) {
    return shown.filter(row => !row.endedBy && !(gaveWay && row.answered));
}

function kept(shown, now, id) {
    const waiting = {};
    now.forEach((row, at) => {
        const said = id(row);
        if (waiting[said] === undefined) {
            waiting[said] = [];
        }
        waiting[said].push(at);
    });
    const taken = now.map(() => false);
    const out = [];
    for (const row of shown) {
        const left = waiting[id(row)];
        if (left && left.length > 0) {
            const at = left.shift();
            taken[at] = true;
            out.push(now[at]);
        } else {
            out.push(row.went ? row : Object.assign({}, row, { gone: true, went: true }));
        }
    }
    now.forEach((row, at) => {
        if (!taken[at]) {
            // Ranked only where that gives the same row: a copy under a key of its own,
            // as For You's row of an ask copies its session's, ranks to the one copied.
            const flat = shown.length > 0 && typeof row.ranked === "function" ? row.ranked() : row;
            out.push(flat?.key === row.key ? flat : row);
        }
    });
    return out;
}

// How long after a place's frame its source's catch-up is still the
// place being made (making). No line in the owner's journal times a
// watch's answer from an opening's frame, so it's half a second: long
// past a daemon answering a socket on the same machine, and short of one
// answering seconds late while he reads.
const MAKING_WITHIN = 500;

// A place just opened, for making: `keys` how many keys the prompt had
// taken as it was asked for, the launcher's opening or a step into it,
// and `place` the one source a step opened, or null for the launcher's
// opening, which opens them all. `at` is when it opened where no frame
// is awaited, and null where one is; `drawn` is when its frame was, null
// until it is.
function opened(keys, at, place, drawn) {
    return { keys, at: at ?? null, place: place ?? null, drawn: drawn ?? null };
}

// The time an opening or a step has to go by as it's made: none while
// the launcher awaits the frame of an opening asked for at `asked`, which
// is below zero where none was, and `now` otherwise.
function unawaited(asked, now) {
    return asked >= 0 ? null : now;
}

// The opening once its frame is drawn at `frame`; one drawn already
// keeps its own.
function drawnAt(opening, frame) {
    return opening === null || opening.drawn !== null ? opening
        : Object.assign({}, opening, { drawn: frame });
}

// Whether a source's change is its catching up with the opening, the
// place still being made, so its rows are said in its own order with
// those gone left out, as a list shown afresh is, rather than held as
// they were shown (kept). Shut, a source hears its daemon only once a
// pace, so an opening draws what it held and watches again once its frame
// is drawn: held still, sessions ended meanwhile stood dimmed above one
// started meanwhile, which came last. The daemon tells what it held back
// as it tells any change, so nothing on the wire says which this is, and
// it's bounded instead: only a source that holds back while shut
// (`heard.catches`, Provider.qml's catchesUp); with no key taken since
// the place opened, a move or a letter alike (`heard.keys`, how many
// have been); and soon after its frame (MAKING_WITHIN, or `heard.within`
// where a check sets it, none switching it off). Past any of those he is
// reading the rows, and they hold still.
// Each change inside those is the place being made, not the first alone:
// the catch-up comes in more than one. The daemon tells what the watch
// held back, then what it makes on hearing the launcher open, which is
// where a session that ended in the last second is; and a change of the
// source's own, or another watch of its answering, can come before
// either. Taken once, whichever came first spent it, and the ended
// stood dimmed among the live as before.
// An opening nobody asked for awaits no frame (one a walk from outside
// leaves open at home), and with each change now taken, one with no
// time to go by would be made afresh under him until he pressed a key:
// its bound runs from when the place opened. One whose frame is awaited
// makes until it's drawn, however long that is, and the bound runs from
// the frame: his chord's frame has been half a second off and more, and
// held to when it opened, a catch-up in that wait stood still for the
// whole opening.
function making(opening, name, heard) {
    const within = makingBound(heard.within);
    if (opening === null || heard.catches !== true || heard.keys !== opening.keys) {
        return false;
    }
    if (opening.place !== null && opening.place !== name) {
        return false;
    }
    const from = opening.drawn ?? opening.at;
    return within > 0 && (from === null || heard.now - from <= within);
}

// The bound making goes by: `within` where a check set one, else its own.
function makingBound(within) {
    return within ?? MAKING_WITHIN;
}

// Whether `source`'s place is the one shown, under `steps`, those held:
// the last step alone is its own. A place above the one shown holds
// still, since a step below it is found by its row there, and so does a
// list of many sources' rows, as home's is.
// A step below its own is its place too where the row stepped into
// watches a place as it's held (`watches`, as each of Agents' places is
// watched while a step holds it, and ahead of the step only once the
// selection has rested on its row): stepped into sooner, the rows it held
// from the last time stand until the watch answers, a frame after the
// step, and that answer is the place being made as an opening's catch-up
// is. Held
// still, the carries of an hour ago stood dimmed above today's.
function shownPlace(steps, source) {
    const last = steps.length - 1;
    const own = steps.findIndex(step => step.row.from === source);
    if (own < 0 || own === last) {
        return own >= 0;
    }
    return !!steps[last].row.watches && steps.slice(own + 1).every(step => !step.row.from);
}

// The source a step with none of its own (`from`) is a place of: that
// of the nearest step above it which has one, or null.
function sourceOver(steps) {
    for (let at = steps.length - 1; at >= 0; at -= 1) {
        if (steps[at].row.from) {
            return steps[at].row.from;
        }
    }
    return null;
}

// The rows shown, held still as kept holds them, with no new one among
// them: while visual, a pending operator or the command line holds the
// rows, what arrives waits, counted, and comes in at the end once it ends
// (VKCF3Z's spec). { rows, waiting }.
function held(shown, now, id) {
    const out = kept(shown, now, id);
    return { rows: out.slice(0, shown.length), waiting: out.length - shown.length };
}

// Each row offered by its key, as `renamed` asks: the first of that key
// not gone, or undefined. Indexed once a refresh, since each row shown
// looked through every row offered, twice: 448,490 looks over 52 refreshes
// with 135 sessions held in the keys lab, a change in Agents costing more
// the more sessions there were (2026-11-29). Keys are texts; any other is
// looked for among them all, as before, so nothing reads differently.
function onOfferIn(rows) {
    const byKey = Object.create(null);
    for (const row of rows) {
        const key = row.key;
        if (typeof key === "string" && !row.gone && byKey[key] === undefined) {
            byKey[key] = row;
        }
    }
    return key => typeof key === "string" ? byKey[key]
        : rows.find(row => row.key === key && !row.gone);
}

// A place's rows, as `list` lists them, `listing` saying whose ({ source,
// kind }, the place and which listing it is), listed once for as long as
// the list is said again: `refresh` holds the places it says again
// (`due`) and those listed since it began (`listed`), or is null outside
// one, when each is listed every time it's asked. A change in Agents
// held open listed its sessions three times, for the step it made again,
// the rows the step offers and the search over them, each time every
// session (the keys lab, 135 held, 2026-11-29). A place it doesn't say
// again is listed afresh, since another's refresh can change what it
// would list, as a step made again changes whether it's wanted. A
// listing holds only while the places the held `steps` go into stay
// those it was listed under: what a place lists can turn on whether it's
// wanted, which turns on them (Wanted.js), as Agents lists its own rows
// only while they're read, so a step one place's refresh leaves lists the
// rest again.
function listedOnce(refresh, listing, list, steps) {
    const { source, kind } = listing;
    if (refresh === null || !refresh.due.includes(source)) {
        return list();
    }
    const under = steps.map(step => step.row?.from ?? null);
    const at = refresh.listed.findIndex(one => one.source === source && one.kind === kind);
    const known = refresh.listed[at];
    if (known !== undefined && sameAll(known.under, under)) {
        return known.rows;
    }
    const rows = list();
    // Found again, not by `at`: a listing can list another as it lists, as
    // a place's whole lists its everything, which moves those after it.
    if (known !== undefined) {
        refresh.listed.splice(refresh.listed.indexOf(known), 1);
    }
    refresh.listed.push({ source, kind, rows, under });
    return rows;
}

// Whether two lists hold the same things in the same order.
function sameAll(one, other) {
    return one.length === other.length && one.every((thing, at) => thing === other[at]);
}

// The rows shown that are still offered (`offered`, a key's row now or
// undefined) though not among those `found`, each as it's offered now, in
// the order shown: a Play that Return made a Pause shows Pause, rather
// than going, though what's typed no longer finds it. Each row is looked
// at once, where each row shown looked through all those found too.
function renamed(shown, found, offered) {
    const listed = Object.create(null);
    const listedElse = [];
    for (const one of found) {
        const key = one.key;
        if (typeof key === "string") {
            listed[key] = true;
        } else {
            listedElse.push(key);
        }
    }
    const out = [];
    for (const row of shown) {
        if (row.gone) {
            continue;
        }
        const key = row.key;
        const now = offered(key);
        const listedNow = typeof key === "string" ? listed[key] === true
            : listedElse.some(one => one === key);
        if (now && !listedNow) {
            out.push(now);
        }
    }
    return out;
}

// The rows without those that left since they were shown, as a key makes
// the list afresh; a row its source draws dimmed stays where it stands.
function forgotten(rows) {
    return rows.filter(row => !row.went);
}

// The rows without those that left, and where the selection goes in them
// from `at`: { rows, at }. A share's start takes them off the screen at
// once (Launcher.qml's untold), since a copy kept from before it names
// what the share hides, and the cursor keeps to its row as a refresh
// keeps it; on a row that left, it stays where it stood.
function forgottenAt(rows, at, id) {
    const left = forgotten(rows);
    if (left.length === rows.length || at < 0) {
        return { rows: left, at };
    }
    const on = at < rows.length && !rows[at].went ? id(rows[at]) : "";
    const nth = on === "" ? 0 : alikeAbove(left, left.indexOf(rows[at]), id);
    return { rows: left, at: selection(left, { row: on, at, lowest: 0, nth }, id) };
}

// What a share's start leaves of what the launcher holds, from `was`:
// { rows, at, back, ahead, tags, last }, the rows shown and where the
// selection is, Ctrl+O's and Ctrl+I's places, Ctrl+T's, and Tab's last.
// The rows that left go (forgottenAt), and every way back goes with them,
// since a place held before the share may be an ask's step, whose name
// the crumb draws; none is kept by telling which, so one never told
// apart can't come back (Launcher.qml's untold).
function shareStarts(was, id) {
    const shown = forgottenAt(was.rows, was.at, id);
    return { rows: shown.rows, at: shown.at, back: [], ahead: [], tags: [], last: null };
}

// What's left of the ways back, `ways` as { back, ahead, tags, last },
// once every place goes that holds a row made showing by a source that
// hides now (its `shownBy`), as a step or among a step's rows, which the
// place draws as they were: one recorded between a share's start and its
// source's rows being remade holds the name from before it, and a source
// that never says a share began forgets nothing at its start
// (Launcher.qml's jump, toLastPlace and tagBack). The row says it rather
// than its step's source, since For You holds an ask under Now; a place
// whose rows were made hidden stays.
function hiddenGone(ways) {
    const bare = row => row?.shownBy?.hiding === true;
    const shown = place => !place.held.some(step => bare(step.row)
        || (step.rows ?? []).some(bare));
    return { back: ways.back.filter(shown), ahead: ways.ahead.filter(shown),
        tags: ways.tags.filter(shown),
        last: ways.last !== null && shown(ways.last) ? ways.last : null };
}

// The ways back a share has let go and their keys haven't yet said so, as
// { back, ahead, tags, last }: none as the launcher opens.
function noneLetGo() {
    return { back: false, ahead: false, tags: false, last: false };
}

// Which ways back stand let go once a share's letting go moves each from
// `had` places to `left` (counts by way, the last place 1 or 0), from the
// `marks` before it: a way it emptied is let go, as untold empties every
// way at a share's start and hiddenGone some at a press, and a way that
// holds a place again is not, its key having somewhere to go; any other
// write since is wayWritten's. Each way
// keeps its own mark, so a press that empties all four leaves the other
// three keys to say so at their own first press.
function waysLetGo(marks, had, left) {
    const now = {};
    for (const way of Object.keys(noneLetGo())) {
        now[way] = left[way] === 0 && (marks[way] === true || had[way] > 0);
    }
    return now;
}

// The marks once `way` is written by anything but a share's letting go (a
// step, a jump, Ctrl+], a step leaving by itself): no longer the share's
// to explain, though no key looked while it held a place, as one refilled
// and emptied again would otherwise blame the share. One not let go comes
// back as it was, so nothing that reads the marks moves.
function wayWritten(marks, way) {
    if (marks[way] !== true) {
        return marks;
    }
    const after = Object.assign({}, marks);
    after[way] = false;
    return after;
}

// What a press of `way`'s key, finding it empty, says: whether the share
// let it go (`say`), as the key had somewhere to go until then, so its
// silence or Ctrl+T's E73 would read as the key broken, and the marks
// after, that way's spent, so its next press says what Vim says
// (Launcher.qml's jump, toLastPlace and tagBack).
function letGoTold(marks, way) {
    const after = Object.assign({}, marks);
    after[way] = false;
    return { say: marks[way] === true, marks: after };
}

// Where the selection goes in them, from where it `was`: { row, at,
// lowest, nth }, the id of the row it was on ("" for none), its place, and
// how many rows alike in that id stood above it. It goes onto that row, the
// nth of those alike, as kept pairs them off in their order, so the cursor
// on the second of two windows titled alike, or of two rows one key lists
// twice, stays there rather than going up to the first (Joel, 2026-11-18:
// "it goes up when i scroll down to it"). With fewer alike now it goes onto
// the first; that one gone, it stays where it was, no lower than `lowest`
// (-1 when an answer's headline stands above the rows) and no further than
// the last row; or, where the rows were said in their own order
// (`was.first`, a place still being made), it goes to the first, since
// the place it stood at is no row's any more. There a selection on the
// first row stays on the first whatever became of its row: the opening
// rested it there and no key has moved it since (making), so nobody chose
// that row, and following it took the cursor and the view down Agents'
// list to wherever the session shown first as it opened had gone, row
// 150 of 309 (the net, 2026-12-08). One standing elsewhere was put
// there, by a place kept from its last opening or a landing, and stays
// on its thing.
// How many rows alike in id to the one at `at` stand above it, the `nth`
// selection takes: none where nothing is selected.
function alikeAbove(rows, at, id) {
    if (at < 0 || at >= rows.length) {
        return 0;
    }
    const was = id(rows[at]);
    return rows.slice(0, at).filter(row => id(row) === was).length;
}

function selection(rows, was, id) {
    if (was.first === true && was.at === 0) {
        return 0;
    }
    let first = -1;
    let above = was.nth ?? 0;
    for (let at = 0; was.row !== "" && at < rows.length; at++) {
        if (id(rows[at]) !== was.row) {
            continue;
        }
        if (above === 0) {
            return at;
        }
        first = first >= 0 ? first : at;
        above -= 1;
    }
    if (first >= 0) {
        return first;
    }
    const stays = was.first === true && was.row !== "" ? 0 : was.at;
    return Math.max(was.lowest, Math.min(stays, rows.length - 1));
}

// A landing asked for, as Super+N's on the notice in front (Launcher.qml's
// intoOn), taking what came: `waiting`, the row it wants (a test of a row)
// or null, and `came`, the rows listed now ({ rows }) or a key pressed
// ({ key: true }). It lands on the first row it wants once one is listed,
// and goes: { at, waiting }, `at` -1 where it lands nowhere. A key pressed
// first lets it go, since the cursor is Joel's from then: landing after his
// j, it put him back on the row he'd left, so j j stood on the second row
// (a gate under load, 2026-11-15).
function landing(waiting, came) {
    if (waiting === null || came.key === true) {
        return { at: -1, waiting: null };
    }
    const at = came.rows.findIndex(row => waiting(row));
    return { at, waiting: at < 0 ? waiting : null };
}

// How tall the list stands while the launcher is open, sized from `shown`,
// the rows it's sized for: as tall as its first `rows` rows stand by
// tallOf, and the headings among them, so the last row it shows ends at
// its foot, every gap among them counted however many stand apart. A heading is never a row (Headings.js), so it adds its
// line and not to the count, which `heading` tells it of. It never passes
// `sizes.room`, the screen's room for the list, stopping at the last row
// that fits in it, and a heading is never left alone at its foot. A list
// with fewer rows is sized for the room, a band for each row it hasn't,
// so a short place opens as tall as a long one. One rule for every place
// the card is sized, home as found among them, so none can size it from
// another list's gaps.
function tallFor(shown, rows, sizes, heading) {
    let tall = 0;
    let counted = 0;
    let at = 0;
    // How tall the headings since the last row stand, taken back should
    // the room end the card under them.
    let trailing = 0;
    for (; at < shown.length && counted < rows; at += 1) {
        const headed = heading(shown[at]);
        const one = tallOf(headed, shown[at]?.gap, at, sizes);
        if (tall + one > sizes.room) {
            return tall - trailing;
        }
        tall += one;
        trailing = headed ? trailing + one : 0;
        counted += headed ? 0 : 1;
    }
    for (; counted < rows && tall + sizes.row <= sizes.room; counted += 1) {
        tall += sizes.row;
    }
    return tall;
}

// How tall an open card's list stands once the screen's room for it has
// changed: as `tall` while the room still holds it, so its rows never move
// as Joel reads them, however much the room grows, and sized again by
// tallFor's rule for `by`, its `shown`, `rows`, `sizes` and `heading`, once
// the room drops below it, as a new scale leaves it. The net's
// Networks card stood 493.5 tall, its top 53 above a screen 388 high, kept
// from the room it opened in (2026-11-19, 20).
function refitted(tall, by) {
    return tall > by.sizes.room ? tallFor(by.shown, by.rows, by.sizes, by.heading) : tall;
}

// How tall one row stands in the list, at `at` among them: its band,
// `sizes.row`, with `sizes.gap` above one that stands apart; a heading
// its line, `sizes.heading`, with the groups' rung, `sizes.rung`, above it
// but for the list's first, which stands where the list starts (VKCF3Z,
// 2026-11-15 [90904822]). Whether it's a heading the caller says, as
// Headings.js decides it. A row's gap is its own, whatever list it comes
// from. tallFor sums it over the rows a card shows, so the two can't part
// but for a list shorter than the card, which is sized for the room.
function tallOf(heading, gap, at, sizes) {
    if (heading) {
        return (at === 0 ? 0 : sizes.rung) + sizes.heading;
    }
    return sizes.row + (gap ? sizes.gap : 0);
}

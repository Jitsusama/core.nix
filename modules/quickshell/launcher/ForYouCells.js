// What needs Joel now grouped by the cell behind each, What Needs Me (Joel,
// 2026-11-16: "one 'what needs me' view grouped by cell"; shape agreed by
// Y2YBTS, 2026-11-18). Apart from the launcher, so tests/for-you-cells.qml
// holds it in Qt's own engine, and Now.qml only lays out what it gives; the
// agents daemon takes it over once it serves For You's rows (Y2YBTS).
.pragma library

// [{ cell, items }], `cellOf(item)` giving the session behind an item, or
// null. `items` come in their band's order (ForYou.js's banded), so each
// cell's rows keep it, heaviest first, and the cells stand by their
// heaviest, the first each holds. Those with no cell, or one with no
// address, are one group of Joel's own, `cell` null, placed by its heaviest
// as a cell is. A cell is one by its address, whatever its case. What a
// cell asks, `leads(item)`, leads it whatever a look it left weighs, since
// the ask is what holds the session up, and a look left an hour before
// can weigh as much.
function byCell(items, cellOf, leads) {
    const groups = [];
    // No prototype, so an address is never taken for one of Object's own.
    const at = Object.create(null);
    for (const item of items ?? []) {
        const found = cellOf(item) ?? null;
        const address = typeof found?.address === "string" ? found.address.toUpperCase() : "";
        if (!(address in at)) {
            at[address] = groups.length;
            groups.push({ cell: address === "" ? null : found, items: [] });
        }
        groups[at[address]].items.push(item);
    }
    const first = leads ?? (() => false);
    return groups.map(group => Object.assign(group, { items: group.items.filter(first)
        .concat(group.items.filter(item => !first(item))) }));
}

// For You's rows of what needs Joel now: his own, `rowsOf([item])` each,
// loose and heaviest first, and what the sessions raised gathered into one
// row, `gather(inside, weight)`, standing among his own before the first
// that weighs less than its heaviest. Inside it each cell's heading,
// `headingOf(cell)`, then its rows, so no session's heading or ask stands
// at For You's top, where they read as his own work and crowded it (Joel,
// 2026-11-25 21:52: "it also makes no sense for the agents to be top
// level"). A group whose rows all went as they were made is left out, and
// with no cell's rows left nothing is gathered, decided once the rows are
// made, so a heading never stands alone.
function laidOut(groups, rowsOf, headingOf, gather) {
    const made = groups.map(group => ({ cell: group.cell,
        items: group.items.map(item => ({ item, rows: rowsOf([item]) })) }))
        .map(group => Object.assign(group, { items: group.items.filter(one =>
            one.rows.length > 0) }))
        .filter(group => group.items.length > 0);
    const rowsIn = items => items.reduce((rows, one) => rows.concat(one.rows), []);
    const cells = made.filter(group => group.cell !== null);
    const loose = made.filter(group => group.cell === null)
        .reduce((items, group) => items.concat(group.items), []);
    if (cells.length === 0) {
        return rowsIn(loose);
    }
    // A cell's ask leads its rows whatever it weighs (byCell), so the
    // heaviest is read from them all.
    const weight = cells.reduce((most, group) => group.items.reduce((also, one) =>
        Math.max(also, one.item.weight ?? 0), most), 0);
    const inside = cells.reduce((rows, group) =>
        rows.concat([headingOf(group.cell)], rowsIn(group.items)), []);
    const lighter = loose.findIndex(one => (one.item.weight ?? 0) < weight);
    const at = lighter < 0 ? loose.length : lighter;
    return rowsIn(loose.slice(0, at)).concat([gather(inside, weight)], rowsIn(loose.slice(at)));
}

// A menu's rows laid flat, since nothing in For You holds rows but its
// menus (O3RDTN's design, ruled by VV0WMB, 2026-12-18; the person the same
// day: "the sub-resource types were not thought through"): no heading and
// no row gathering the cells'. His own, `rowsOf([item])` each, stand by
// their weight, and each cell's rows stand together as one block, before
// the first of his own that weighs less than the heaviest the block
// holds, where laidOut stood Agents; one of his own weighing the same
// stands before it. What a cell asks leads its block whatever it weighs
// (byCell), and whose a row is, is its note's to say. `groups` come as
// byCell gives them, the cells by their heaviest, so a block follows the
// one before it and two never interleave. A group whose rows all went as
// they were made is left out.
function flat(groups, rowsOf) {
    const made = (groups ?? []).map(group => ({ cell: group.cell,
        items: group.items.map(item => ({ item, rows: rowsOf([item]) }))
            .filter(one => one.rows.length > 0) }))
        .filter(group => group.items.length > 0);
    const rowsIn = items => items.reduce((rows, one) => rows.concat(one.rows), []);
    const heaviest = items => items.reduce((most, one) =>
        Math.max(most, one.item.weight ?? 0), 0);
    const loose = made.filter(group => group.cell === null)
        .reduce((items, group) => items.concat(group.items), []);
    let rows = [];
    let at = 0;
    for (const block of made.filter(group => group.cell !== null)) {
        const weight = heaviest(block.items);
        const lighter = loose.findIndex((one, index) =>
            index >= at && (one.item.weight ?? 0) < weight);
        const until = lighter < 0 ? loose.length : lighter;
        rows = rows.concat(rowsIn(loose.slice(at, until)), rowsIn(block.items));
        at = until;
    }
    return rows.concat(rowsIn(loose.slice(at)));
}

// What leads For You's rows of what needs Joel now as laidOut lays out
// `groups` (byCell's), read without making a row, so home's Now row can
// name what Return, Return reaches: `{ item, gathered }`, his own heaviest
// where it weighs no less than any cell's, else the first cell's first, the
// heaviest Agents holds, `gathered` true; null with nothing. An item whose
// row goes as it's made is counted here, as one seldom does.
function leading(groups) {
    const cells = (groups ?? []).filter(group => group.cell !== null && group.items.length > 0);
    const own = (groups ?? []).find(group => group.cell === null)?.items[0] ?? null;
    const weight = cells.reduce((most, group) => group.items.reduce((also, item) =>
        Math.max(also, item.weight ?? 0), most), 0);
    if (cells.length === 0 || own !== null && (own.weight ?? 0) >= weight) {
        return own === null ? null : { item: own, gathered: false };
    }
    return { item: cells[0].items[0], gathered: true };
}

// Whose an entry is, for its note. A stub, so its cases in
// tests/for-you-cells.qml fail by what they assert: the next commit
// names the cell.
function titleOf(cell, served) {
    return "";
}

// A cell's heading as Agents' own row says the cell: its name and how it
// stands as the agents daemon words them (`served`, Agents' row for it, or
// null), never words made here (Y2YBTS, 2026-11-18); its title alone, or
// its address, while the daemon says neither; and Joel's own heading where
// no cell is, each from on:waiting's words (`said`).
function headingName(cell, served, said) {
    if (cell === null) {
        return String(said.yours ?? "");
    }
    const title = String(served?.name || cell.title || String(cell.address ?? "").toUpperCase());
    const doing = String(served?.doing ?? "");
    return doing === "" ? title : filledOnce(said.cell, { title, doing });
}

// How a notice names the session that raised it, as the notices daemon
// serves it (notice.rs's Cell): `mycelium:cell/<ADDRESS>[@<machine>][#<anchor>]`.
// Its group is named, as biome holds every pattern to, but read by place,
// since Qt's engine gives a match no `groups`.
const CELL_LINK = /^mycelium:cell\/(?<address>[A-Za-z0-9]+)(?:[@#]|$)/u;

// The address of the session that raised `notice`, as its `cell` names it,
// uppercased, or "" where it names none, as one not a session's doesn't.
function cellNamed(notice) {
    const named = CELL_LINK.exec(typeof notice?.cell === "string" ? notice.cell : "");
    return named === null ? "" : named[1].toUpperCase();
}

// What finds the session among `held` that raised a notice, by any address
// it answers to, or null: one naming no cell, or a session no longer held,
// stands among Joel's own. Away mode names a session by its own address,
// which it keeps whatever its quest.
//
// Asked once for a list, then of each notice in it. Every address each
// session answers to is read once, as the first notice naming a cell
// asks, so a list with none reads no session. The first session down
// `held` to answer to an address keeps it. Addresses compare in capitals,
// a session's own and then those its presence lists; a presence naming
// one address bare answers to it whole, and a record that's no session is
// passed over.
//
// Whoever asks makes it anew and never keeps it, so a session come or
// gone since is never missed.
//
// Each notice once searched every session again: on a builder, 200
// notices under the 170 sessions Joel holds took 30 to 51 ms to join so,
// and take 1 with this. His journal gave 57 to 139 ms to "keeping a line
// from notices" (2026-12-05), which that join runs inside; its share of
// that isn't measured.
function raisedBy(held) {
    let answering = null;
    const keep = session => {
        for (const name of [session?.address].concat(session?.presence?.addresses ?? [])) {
            const address = String(name ?? "").toUpperCase();
            if (answering[address] === undefined) {
                answering[address] = session;
            }
        }
    };
    const read = () => {
        // No prototype, so an address is never taken for one of Object's own.
        answering = Object.create(null);
        for (const session of Array.isArray(held) ? held : []) {
            keep(session);
        }
        return answering;
    };
    return notice => {
        const address = cellNamed(notice);
        return address === "" ? null : (answering ?? read())[address] ?? null;
    };
}

// The notices that stand under their cell among what needs Joel now: pi's
// own and unread, from a session among `held`, but for one among
// `wanting`, whose want's row already says what it asks, or one whose want
// Joel put off for now (`among.putOff`, by address in capitals), which he
// asked to hear nothing of until then, or a low one, as away mode's saying
// a session rests, which asks nothing of him, or one gone from the screen
// but by his putting it away (`left`): gone by itself, it stays missed,
// which nothing takes back, so a question he answered would stand again
// once its want ended. One he put away unread is still his to read, as
// Desktop holds it, until its session withdraws it, which reads it
// (held.rs's close); one read while For You is open stands where it stood
// until it closes (Lately.js's holdingStill). One open as the daemon stops
// stays open (notices' main.rs), so it joins again, its session still able
// to take it back. A session's own notices are pi's, which Desktop leaves
// to its want's row (Lately.js's LISTED), so one about a session no longer
// asking, as away mode's saying a run ended, stood in no list until now.
// Another program's naming a cell stays in Desktop alone, so none is
// listed twice; one from a session gone is in no list, as all pi's were,
// but on screen, resting or put away, and one read or gone by is in none.
// One from a session Joel can't act on from here (`among.reachable`,
// Sessions.qml's, as Waiting.js's reachable judges a want), as one whose
// machine is out of reach or a room's with no way in, joins nothing, as
// its want waits on nobody here: a press on its row goes nowhere, and it
// joins again the moment there's a way. Given no judge, only one whose
// machine is out of reach (PiSource.js's `reachable`) is left off.
function joining(notices, held, wanting, among) {
    const off = among?.putOff ?? {};
    const reachable = typeof among?.reachable === "function" ? among.reachable
        : session => session.reachable !== false;
    const raising = raisedBy(held);
    const asking = raisedBy(wanting);
    return (Array.isArray(notices) ? notices : []).filter(notice => {
        if (!standing(notice)) {
            return false;
        }
        const cell = raising(notice);
        return cell !== null && reachable(cell) && asking(notice) === null
            && off[String(cell.address).toUpperCase()] !== true;
    });
}

// What says a notice names no session among `held` nor among those
// `toReopen`, so nothing of a session's lists it: one of a session gone,
// or one naming no cell. Where the machine draws no card, Desktop lists a
// critical one of pi's that this holds of (Lately.js's ours), and For You
// counts it (pieces/Holding.js). The sessions are read as the first
// notice asks, as raisedBy reads them. Until the node's sessions were
// `heard` once, one naming a cell isn't lone, since a session not yet
// heard would read as one gone; one naming no cell is, whatever was
// heard, since no session will ever list it: that a pi host is down is
// said so, and said while the node may never answer. Only `heard` said
// true counts, so a caller that forgets it lists too little, not a
// session's notice as a gone one's.
function lone(held, toReopen, heard) {
    const here = raisedBy(held);
    const back = raisedBy(toReopen);
    return notice => (heard === true || cellNamed(notice) === "")
        && here(notice) === null && back(notice) === null;
}

// Whether a notice is one of pi's still Joel's to read, which is all a
// join looks a session up for: unread, kept, not low, and not gone from
// the screen but by his putting it away.
function standing(notice) {
    return notice !== null && typeof notice === "object" && notice.app === "pi"
        && notice.read !== true && notice.transient !== true && notice.urgency !== "low"
        && !(Boolean(notice.left) && notice.left !== "dismissed");
}

// What a join of `notices` to the sessions `held` is noted as where an
// opening's stall names it (Now.qml's cellNotices), with the three counts
// its cost turns on, so Joel's journal says what share of "keeping a line
// from notices" the join was and over how many: those of pi's still
// standing, each of which it may look a session up for, the notices it
// passed over to find them, and the sessions held, whose addresses it
// reads once the first of those names a cell. They bound its work; a
// join whose notices name no cell reads no session however many are held.
function joiningSaid(notices, held) {
    const all = Array.isArray(notices) ? notices : [];
    const sessions = Array.isArray(held) ? held.length : 0;
    const sought = all.filter(standing).length;
    return `joining ${sought} unread of pi's among ${all.length} kept to ${sessions} held after`;
}

// `kept` while it holds the notices `joined` does, in its order, each
// saying the same, else `joined`: so what For You lists from them, and
// bands, is made again only as which notices join moves, or one is
// replaced with new words, not as each is said anew, as one read while
// For You is open is (Lately.js's holdingStill), whose `read` alone moves.
function alike(kept, joined) {
    const before = Array.isArray(kept) ? kept : [];
    const same = (one, other) => ["id", "summary", "body", "urgency", "at", "cell"]
        .every(field => one[field] === other[field]);
    return before.length === joined.length
        && joined.every((notice, at) => same(notice, before[at])) ? before : joined;
}

// A session's notice as For You weighs it: a thing of no kind it counts,
// waiting since it came, so it stands among what needs Joel now, under its
// session's heading, by how long it's waited.
function noticeThing(notice) {
    return { kind: "notice", since: notice.at ?? null };
}

// A template with each {key} filled in one pass, so what a value says is
// never read again: filled key by key, a title holding "{doing}" was
// filled a second time, and String.replace read "$&" in one as a pattern.
function filledOnce(template, fill) {
    return String(template ?? "").replace(/\{(?<key>\w+)\}/gu, (whole, key) =>
        Object.keys(fill).includes(key) ? String(fill[key]) : whole);
}

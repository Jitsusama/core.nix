// The sessions whose node says they stand not presenting, as For You
// lists them (Now.qml's standing): a session's connection to its node
// closed while the hold it ran in runs a program in which nothing
// presents, most often a program standing at a question only its own
// terminal shows. Its node says so in the session's record inside a
// minute (mycelium's protocol/the-socket/the-daemon-interface.md,
// `stuck` with why `not-presenting`) and takes the word back the moment
// the session presents again. On 16 December 2026 a lead session stood
// so for 32 minutes with its whole web waiting and nothing showing Joel
// that it did. The ruling since is that such a session is seen on his
// laptop without looking where its quest is the one being driven or
// other sessions name it as their orchestrator or starter (KP0L6A,
// 2026-12-16).
//
// What hangs on it is read from the record's own `weight`, as its node
// counted it, and nothing is guessed: one whose word says no weight
// isn't listed, since nothing says it matters. Apart from the view, so
// tests/for-you.qml holds it in Qt's own engine.
.pragma library
.import "Order.js" as Order

// The node's word for it.
const WHY = "not-presenting";

// What the node says its quest is where it is the one being driven.
const DRIVING = "driving";

// The one that has stood longest first, those alike by their address.
const STOOD = Order.then(Order.smaller(one => one.since), Order.byName(one => one.address));

// What a name of one starts with, and its row's key.
const NAME = "stands:";
const KEY = "on:waiting:stands:";

// The shape of a mesh address (PiSource.js's shaped): a record is another
// program's writing, and what names a session here is shown and gone to.
const ADDRESS = /^[A-Za-z0-9]{1,12}$/u;

// A count as the record says it: a whole number of sessions, none for
// anything else.
function counted(value) {
    return Number.isInteger(value) && value > 0 ? value : 0;
}

// What hangs on a session as its record's `stuck` says it, or null where
// that isn't the node's word that it stands not presenting, says no
// moment it began, or weighs nothing: `since`, in milliseconds; `blocks`,
// how many sessions it started or orchestrates wait on it, the living
// and the parked whose hypha stands open, as its node counts both;
// `driving`, whether its quest is the one being driven; `first`, the
// addresses of the first of those waiting, as the node names them; and
// `of`, the node's own line of what it stands on, "" where it says none.
function weighed(stuck) {
    const weight = stuck?.weight;
    if (stuck?.why !== WHY || !Number.isFinite(stuck.since) || weight === null
        || typeof weight !== "object") {
        return null;
    }
    const blocks = counted(weight.started) + counted(weight.orchestrates);
    const driving = weight.quest === DRIVING;
    if (blocks === 0 && !driving) {
        return null;
    }
    return {
        since: stuck.since,
        blocks,
        driving,
        first: (Array.isArray(weight.first) ? weight.first : [])
            .filter(name => typeof name === "string" && ADDRESS.test(name))
            .map(name => name.toUpperCase()),
        of: typeof stuck.of === "string" ? stuck.of : ""
    };
}

// Those of `sessions`, as Sessions lists them running and parked, that
// stand not presenting and matter, each what `weighed` says of it with
// its `address` in capitals, its `title` as it's listed, its address
// where it has none, and its row's `key`, the one that has stood longest
// first. A session whose address is out of an address's shape is passed
// over, and one listed twice is listed once.
function stood(sessions) {
    const seen = Object.create(null);
    const all = [];
    for (const session of sessions ?? []) {
        const hangs = weighed(session?.stuck);
        const address = typeof session?.address === "string" && ADDRESS.test(session.address)
            ? session.address.toUpperCase() : "";
        if (hangs === null || address === "" || seen[address] === true) {
            continue;
        }
        seen[address] = true;
        const title = typeof session.title === "string" && session.title !== ""
            ? session.title : address;
        all.push(Object.assign(hangs, { address, title, key: `${KEY}${address}` }));
    }
    return Order.sorted(all, STOOD);
}

// What `stood` gives said as one line, so a list that says the same is
// the same list: the sessions move every few seconds, and For You bands
// its items again only as they change.
function said(all) {
    return JSON.stringify(all.map(one => [one.address, one.title, one.since, one.blocks,
        one.driving, one.first, one.of]));
}

// The name one is kept by among For You's items: its session and since
// when it has stood, so one that presents and then stands again is
// another.
function named(one) {
    return `${NAME}${one.address}:${one.since}`;
}

// What its row says that matters to Joel, which one he put off stays out
// by (ForYouGone.js's said): since when it has stood, so it is back only
// once it stands anew.
function says(one) {
    return String(one.since);
}

// The row as ForYouGone.js keeps one he took out: its key and what it
// says.
function kept(one) {
    return { key: one.key, forYou: { says: says(one) } };
}

// A template filled in: each {key} by its value.
function filled(template, fill) {
    let words = String(template ?? "");
    for (const key of Object.keys(fill)) {
        words = words.split(`{${key}}`).join(String(fill[key]));
    }
    return words;
}

// How many sessions wait on it, in words: "1 session", "3 sessions".
function waitersSaid(count, words) {
    return filled(count === 1 ? words.session : words.sessions, { count });
}

// One as the thing to do it is, which home's Now row leads with and its
// letter says (LetterPile.qml's saysOf): its `title`, what he's to do,
// naming no session, since where it's read its session is named beside
// it; `atHome`, whose it is by its session's title, for where it stands
// alone; `why` and `steps`, what led to it and what to press; `holds`,
// how many sessions it holds up, or undefined where it holds up its own
// work alone; and `from`, its session's address, which finds the session
// behind it (Waiting.js's sessionOf). `words` is the vocabulary's
// on:waiting:stands, its `name`, `said` and `tells`.
function toDo(one, words) {
    const sayings = words?.said ?? {};
    const tells = words?.tells ?? {};
    return {
        title: String(words?.name ?? ""),
        atHome: filled(sayings.atHome, { name: one.title }),
        why: String(tells.why ?? ""),
        steps: [tells.go, tells.clears].filter(step => typeof step === "string" && step !== ""),
        holds: one.blocks > 0 ? waitersSaid(one.blocks, sayings) : undefined,
        from: one.address
    };
}

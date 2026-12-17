.pragma library
.import "Presented.js" as Presented
.import "Sprouting.js" as Sprouting

// Where Start New Work's words can be said, each one of its In rows: the
// folders his open quests work in (modules/quests/src/folders.rs), then
// the places the realm's node says work can begin in (mycelium's Places,
// asked through the agents daemon's places.rs: a big repository's zones by
// name, checkouts, folders lately begun in), so typing "pond" finds
// //strait/pond (Joel, 24 November: "the list of things to start in
// was shit"). The node's words are drawn, and a zone's name is said to
// the node as where to start, so each is read again here.

// The most places listed, so a node naming thousands can't slow each
// letter Joel types in Start New Work; the agents daemon passes no more.
const MOST_PLACES = 2000;

// The longest name listed, as Sprouting keeps offered words short: a
// repository's own files name its zones.
const MOST_NAMED = 200;

// What the node calls a big repository's zone, which it starts by name,
// and one of its checkouts.
const ZONE = "zone";
const CHECKOUT = "checkout";

// How a zone's name reads (mycelium's places.rs): opening with //, so the
// node takes it as a name, never a folder under where it's asked from
// (its sprout.rs), and one word, so what's started is what's drawn.
const ZONE_NAMED = /^\/\/\S+$/u;

// Why a refusal that gives none is journalled, so each still says one,
// and why no answer at all is: the daemon gone, or never there.
const NO_WHY = "the agents daemon gave no reason";
const NO_ANSWER = "the agents daemon isn't answering";

// Printable ASCII, not all spaces, which holds no control, format or blank
// character, so a line of it is read no further. Reading each of a node's
// 2000 a character at a time held the shell 5 to 7 s after each opening,
// which asked for them then (Joel's journal, 25 November). Its leading
// run is of spaces alone, so a line it refuses is read once, not tried at
// every split.
const PRINTABLE = /^ *[!-~][ -~]*$/u;

// Whether `text` is a plain, non-empty line of at most MOST_NAMED
// characters: nothing a control, format or blank character would hide,
// turn or join.
function plain(text) {
    return typeof text === "string" && text.length <= MOST_NAMED && (PRINTABLE.test(text)
        || (text.trim() !== "" && Sprouting.uncontrolled(text) === text
            && Sprouting.unformatted(text) === text));
}

// The node's `places` that can be listed, read once as they come
// (heard) rather than at each letter typed: of the first MOST_PLACES,
// each whose folder is a whole path and whose words are plain.
function listable(places) {
    return (Array.isArray(places) ? places : []).slice(0, MOST_PLACES).filter(one =>
        one !== null && typeof one === "object" && plain(one.folder)
        && one.folder.startsWith("/") && plain(one.name));
}

// What the agents daemon's `answer` to the places ask changes, why the
// last went unlisted being `unlisted` (Agents.qml's askPlaces, which has
// one ask out at a time): `{ places, cut, unlisted, journal }`, `places`
// the new list or null to keep the last, `cut` whether the node's own list
// was as long as any is read (MOST_PLACES) and so may be short of a place,
// counted before the unlistable are left out, since a list cut there with
// one row dropped read as whole by its length (a council, 2026-12-10), and
// `journal` why to journal, said once as each new why comes, or null: the
// daemon's own words quoted, as a text handed, and the shell's two bare.
function heard(unlisted, answer) {
    if (Array.isArray(answer?.places)) {
        return { places: listable(answer.places), cut: answer.places.length >= MOST_PLACES,
            unlisted: "", journal: null };
    }
    const why = answer === null || answer === undefined ? NO_ANSWER
        : String(answer?.error?.message ?? "").trim() || NO_WHY;
    const said = why === NO_WHY || why === NO_ANSWER ? why : Presented.quoted(why);
    return { places: null, cut: false, unlisted: why, journal: why === unlisted ? null : said };
}

// What of a place its rows are made of (wheres).
const READ = ["folder", "name", "kind", "out"];

// Whether the places `now` differ from those listed `before` in what their
// rows are made of, so a list landing while Joel is inside Start New Work
// draws its rows again (Agents.qml's askPlaces) and one the same as the
// last costs little: compared field by field, never written out whole,
// which took 66 ms of the shell's thread over 2000 places.
function differs(before, now) {
    return before.length !== now.length
        || now.some((one, at) => READ.some(field => before[at][field] !== one[field]));
}

// The checkout of the node's `checkouts` a `folder` is in, the innermost,
// or null.
function checkoutOf(checkouts, folder) {
    let found = null;
    for (const one of checkouts) {
        if (folder.startsWith(`${one.folder}/`)
            && (found === null || one.folder.length > found.folder.length)) {
            found = one;
        }
    }
    return found;
}

// The rows' places, `{ folder, name, start }`, each start once, and so
// each folder once (a row's act is keyed by it, Agents.qml's newWorkAct), a
// quest's first: each of the `quests`' folders ({ folder, name }), then
// each of the node's `places`, as listable() left them ({ folder, name,
// kind, out }), none read again here. `start` is what a Sprout names as
// its folder: a zone's name (one the node calls a zone, named as one, the
// first it names at a folder), a quest's folder that is a zone's included,
// since one not checked out has no folder here yet and the node starts it
// by its name; else the folder, as for a checked-out zone whose name two
// checkouts share, which its name alone wouldn't say, so its row is named
// by where it is, its checkout's name then the rest of its folder. A zone
// not checked out that two checkouts share is one row: the node starts
// either by the one name. A zone not checked out whose name isn't one the
// node starts by is left out: its folder isn't there yet, so the node
// would refuse it.
function wheres(quests, places) {
    const named = Array.isArray(places) ? places : [];
    const zones = new Map();
    const folders = new Map();
    for (const one of named) {
        if (one.kind === ZONE && ZONE_NAMED.test(one.name) && !zones.has(one.folder)) {
            zones.set(one.folder, one);
            folders.set(one.name, (folders.get(one.name) ?? new Set()).add(one.folder));
        }
    }
    const checkouts = named.filter(one => one.kind === CHECKOUT);
    const shared = zone => zone.out !== true && folders.get(zone.name).size > 1;
    const listed = [];
    const seen = new Set();
    const rowAt = (folder, name) => {
        const zone = zones.get(folder);
        if (zone === undefined) {
            return { folder, name, start: folder };
        }
        if (shared(zone)) {
            return { folder, name: wherever(checkouts, folder), start: folder };
        }
        return { folder, name, start: zone.name };
    };
    const add = (folder, name) => {
        const row = rowAt(folder, name);
        if (!seen.has(row.start)) {
            seen.add(row.start);
            listed.push(row);
        }
    };
    for (const one of Array.isArray(quests) ? quests : []) {
        add(one.folder, one.name);
    }
    for (const one of named) {
        if (!(one.kind === ZONE && one.out === true && !zones.has(one.folder))) {
            add(one.folder, one.name);
        }
    }
    return listed;
}

// How the row at `folder`, of `listed` (as wheres gives them), starts now;
// else `start`, as its act was made, where no row there is listed any more.
// An act reads it at Return, so a field entered before places landed starts
// as its row now says (a quest's folder found to be a zone, by its name).
// The made start goes to the node as any start does, which starts it or
// refuses it in its own words (as where wheres drops a row for starting as
// an earlier one does).
function startAt(listed, folder, start) {
    return listed.find(one => one.folder === folder)?.start ?? start;
}

// A `folder`'s name by where it is: its checkout's name, of `checkouts`,
// then the rest of the folder, or the folder whole where none holds it.
function wherever(checkouts, folder) {
    const checkout = checkoutOf(checkouts, folder);
    return checkout === null ? folder : checkout.name + folder.slice(checkout.folder.length);
}

// The word Start New Work's acts of one kind say their keys are alike by
// (Pacing.toWeigh's keysAlike), so the foot weighs one of a run rather
// than each: its In acts name the same keys whatever their folder, and so
// do In the Cloud's, and weighing each of Joel's 2,144 took 91 ms of his
// step into it (6 December). From a Link stands alone, and so does With No
// Repository, each one row. No two of a kind
// can differ in what the foot weighs: one maker gives each its kind's verb
// and ask from its id (Agents.qml's newWorkAct); a place gives only its
// name and start, which the foot never reads, and its folder, which the
// foot meets at the end of the act's key and walks back past to the
// kind's own words, no words being kept under a folder; and what an act
// says while its start is under way the foot shows only for the
// selection, which is weighed each time.
function alike(id) {
    return id === "link" || id === "words" ? "" : `start-new-work:${id}`;
}

// Whether two places say the same in every field either holds.
function saysTheSame(one, other) {
    const fields = Object.keys(one);
    return fields.length === Object.keys(other).length
        && fields.every(field => one[field] === other[field]);
}

// Each of `listed`'s acts (as wheres gives them), in its order: the one
// `kept` holds from the making before while its place says the same in
// every field, so whatever an act was made from or reads when run is what
// its place says now, and each of `parts` is what it was then, by
// identity; else `make(one)`. `kept` is { rows, parts }, its rows a Map
// by folder, held by a property that's never reassigned, so writing into
// it tells no binding. A row kept is the same object, so the launcher weighs and draws
// only what changed: a session's move while Joel was inside Start New Work
// made every act anew, 129 ms of the shell's thread and their weighing
// after it each time, and two drawers there took over 0.8 s to their
// frame (6 December). A place no longer listed is let go.
function acts(kept, listed, parts, make) {
    const same = kept.parts.length === parts.length
        && parts.every((part, at) => part === kept.parts[at]);
    const next = new Map();
    const rows = listed.map(one => {
        const before = same ? kept.rows.get(one.folder) : undefined;
        const now = before !== undefined && saysTheSame(before.one, one) ? before
            : { one, row: make(one) };
        next.set(one.folder, now);
        return now.row;
    });
    kept.rows = next;
    kept.parts = parts;
    return rows;
}

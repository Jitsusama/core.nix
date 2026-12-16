// What the launcher shows, asked from a terminal (`launcher show`, the
// program in ../in-a-terminal/, over `qs ipc call launcher show`): which
// row each step of a path names, the names nearest a step that names
// none, and each row and its drawer as plain JSON, so the terminal prints
// what the launcher would say and nothing a provider doesn't; and whether
// a row's drawer says enough to be shown. Launcher.qml walks its own rows
// by these rules; tests/showing.qml holds them in Qt's own engine.
.pragma library
.import "Order.js" as Order

// How a step and a name are compared: in any case, a hyphen or an
// underscore as a space, so `start-a-session` names Start a Session.
function plain(text) {
    return String(text ?? "").toLowerCase().replace(/[-_\s]+/g, " ").trim();
}

// How many names a miss offers at most.
const NEAREST = 3;

// What share of the typed letters a near name may be apart by: a third.
const LEEWAY = 3;

// Where a dotted run's parts meet, and whether words already end as a
// sentence does.
// The parts a note or a value is said in: dotted, or listed by commas.
const PARTED = / \u00b7 |, /;
const ENDED = /[.!?]$/;
// A note that is an address or a path alone, "portal.example/sign-in", is
// said as written, never made a sentence of; one opening with a path,
// "/nix full in 6 h", is a sentence still.
const WRITTEN = /^\S*[/:.]\S*$/;
const FIRST = /^./;

// The row a step names among `rows`: the one whose steady id it is
// (`idOf`), else whose name it is, else the only one whose name starts
// with it. Gives { row }, or { near }, the names it might have meant,
// nearest first, where it names none or starts more than one.
function step(rows, said, idOf) {
    const named = rows.filter(row => (row?.name ?? "") !== "");
    const byId = named.find(row => idOf(row) === said);
    if (byId) {
        return { row: byId };
    }
    const wanted = plain(said);
    const byName = named.find(row => plain(row.name) === wanted);
    if (byName) {
        return { row: byName };
    }
    const starting = named.filter(row => plain(row.name).startsWith(wanted));
    if (starting.length === 1 && wanted !== "") {
        return { row: starting[0] };
    }
    if (starting.length > 1 && wanted !== "") {
        return { near: unique(starting.map(row => row.name)).slice(0, NEAREST) };
    }
    return { near: nearest(named.map(row => row.name), wanted) };
}

function unique(names) {
    return names.filter((name, at) => names.indexOf(name) === at);
}

// Whether the launcher's empty line shows over `rows`: with something
// typed, when nothing answers; with nothing typed, when the place holds
// nothing, or nothing but ways elsewhere and words (`said`) to say it
// holds nothing with, as Now's Desktop holds only its History with
// nothing unread, the line above it and the cursor on History (VKCF3Z,
// 2026-11-09: a row Return does nothing on is a fake one).
function saysNothing(typed, rows, said) {
    if (typed !== "" || rows.length === 0) {
        return rows.length === 0;
    }
    return (said ?? "") !== "" && rows.every(row => row?.elsewhere === true);
}

// The theme's mark the line saying nothing wears, by what its nothing
// means: nothing answering what's typed, nothing come for him (For You's
// lists, all keyed under on:waiting), or any other list with nothing in it.
// With nothing typed and no list stepped into it isn't empty, only the
// launcher saying what it can do, so it keeps the greeting. The three
// empty ones each draw the theme's cat, the greeting none.
function nothingMark(typed, holder) {
    if (typed !== "") {
        return "nothingFound";
    }
    if (!holder) {
        return "greeting";
    }
    return String(holder.key ?? "").startsWith("on:waiting") ? "forYouEmpty" : "nothingHere";
}

// The names within a few letters of what was typed, nearest first: a
// letter added, dropped, changed or two swapped each count one, and a
// name is near when its start is within a third of the typed letters,
// at least one, so "mahcine" finds Machine and "dsk" finds Disk.
function nearest(names, wanted) {
    if (wanted === "") {
        return [];
    }
    const most = Math.max(1, Math.floor(wanted.length / LEEWAY));
    const near = unique(names)
        .map(name => ({ name, apart: apartAtStart(plain(name), wanted) }))
        .filter(one => one.apart <= most);
    return Order.sorted(near,
        Order.then(Order.smaller(one => one.apart), Order.byName(one => one.name)))
        .slice(0, NEAREST)
        .map(one => one.name);
}

// How far `wanted` is from the name's start, or from the whole name, the
// nearer: "mach" is no distance from Machine, and "mahcine" one swap.
function apartAtStart(name, wanted) {
    const whole = apart(name, wanted);
    const start = apart(name.slice(0, wanted.length), wanted);
    return Math.min(whole, start);
}

// The optimal string alignment distance between two words.
function apart(one, other) {
    const rows = [];
    for (let at = 0; at <= one.length; at += 1) {
        rows.push([at]);
    }
    for (let to = 1; to <= other.length; to += 1) {
        rows[0][to] = to;
    }
    for (let at = 1; at <= one.length; at += 1) {
        for (let to = 1; to <= other.length; to += 1) {
            const same = one[at - 1] === other[to - 1] ? 0 : 1;
            let best = Math.min(rows[at - 1][to] + 1, rows[at][to - 1] + 1,
                rows[at - 1][to - 1] + same);
            if (at > 1 && to > 1 && one[at - 1] === other[to - 2]
                && one[at - 2] === other[to - 1]) {
                best = Math.min(best, rows[at - 2][to - 2] + 1);
            }
            rows[at][to] = best;
        }
    }
    return rows[one.length][other.length];
}

// Words a row may say, as a string or nothing: a getter's or a number's
// are read as the launcher draws them.
function words(value) {
    if (value === null || value === undefined || typeof value === "function") {
        return "";
    }
    return String(value);
}

// What a row is to a terminal: a figure, which only says a value, else
// what the catalogue calls it (Catalogue.js's kindOf), a place or an
// action, as `kind` gives it.
function kindOf(row, kind) {
    return row.figure === true || row.answered === true ? "figure" : kind;
}

// Whether a row a thing lists is one of its own acts, said apart from its
// rows for `launcher do` (VKCF3Z, 2026-11-08): Return's act (an emoji's
// Copy), and a verb of the thing's (`verbs`, the steady ids of what it
// holds) that holds nothing more than its doing. A verb that holds more
// steps into it, as a device Nearby heard or a folder inside a folder
// does, so it's a row, as stepping in shows it (VKCF3Z, 2026-11-09). One
// that asks first holds only its question, a single row that's `sure`
// (Machine's Clear, Firmware's Install), and stays an act.
function isAct(one, verbs, id) {
    if (String(one.key ?? "").startsWith("return:")) {
        return true;
    }
    if (!verbs.includes(id)) {
        return false;
    }
    if (!one.verbs) {
        return true;
    }
    const inside = one.verbs() ?? [];
    return inside.length > 0 && inside.every(row => row?.sure === true);
}

// One row as plain JSON, every key a word words.json uses for it: its id
// (its path's steady ids joined as the catalogue's are), its key, name,
// glyph and hue, the count after its name, its side and its note, what
// Return does (verb), what it is (kind), whether a step into it holds
// more, whether its side says something needs Joel now (alerts) or soon
// (warns), as its side is inked, and its drawer where it has one. A word
// it doesn't say is left out rather than given empty. A side with an item
// that never gives way whole, as Now's first thing waiting and how many
// more wait, is said item by item too (sideItems), so a terminal too
// narrow for it cuts it as the card does, rather than print nothing
// while what stays fits: on 2026-12-11 `launcher` printed Now's row
// with no side six times while three sessions needed Joel, its 113
// letters given way whole.
function shaped(one, at) {
    const out = { id: at.id, name: words(one.name), kind: kindOf(one, at.kind),
        holds: at.holds === true };
    for (const key of ["key", "glyph", "hue", "count", "side", "note"]) {
        const said = words(one[key]);
        if (said !== "") {
            out[key] = said;
        }
    }
    if (at.verb !== "") {
        out.verb = at.verb;
    }
    for (const key of ["alerts", "warns"]) {
        if (one[key] === true) {
            out[key] = true;
        }
    }
    const items = staying(one.sideItems, out.side ?? "");
    if (items.length > 0) {
        out.sideItems = items;
    }
    const plate = at.drawer ? drawer(at.drawer) : null;
    if (plate !== null) {
        out.drawer = plate;
    }
    return out;
}

// A side's items as plain JSON where any of them stays, each what it says,
// whether it `stays`, whether it gives way by whole `words` and how much
// it's kept (`keep`, the least going first) where it says; none where
// every item may go whole, since the side's own string says those, and
// none where they aren't the `side` as it's said, joined as the launcher
// joins them, which is the one shape the terminal fits by its items.
function staying(items, side) {
    const said = (Array.isArray(items) ? items : []).filter(item => words(item?.said) !== "");
    const joined = said.map(item => words(item.said)).join(" \u00b7 ");
    if (!said.some(item => item.stays === true) || joined !== side) {
        return [];
    }
    return said.map(item => Object.assign({ said: words(item.said) },
        item.stays === true ? { stays: true } : {}, item.words === true ? { words: true } : {},
        typeof item.keep === "number" ? { keep: item.keep } : {}));
}

// A drawer as plain JSON (Drawer.qml's shape): its eyebrow, title and
// body, its facts each a label and a value, a value not read yet null as
// the drawer's placeholder stands for, a heading as its own, and the
// moment's groups of facts; its nerdy bits, folded or not, each a label
// and a value, one with none left out as the drawer leaves it; a picture
// by its path. A styled body is said as its words, its markup taken away.
function drawer(plate) {
    const out = {};
    for (const key of ["eyebrow", "title"]) {
        const said = words(plate[key]);
        if (said !== "") {
            out[key] = said;
        }
    }
    const body = plate.styled === true ? unstyled(words(plate.body ?? plate.say))
        : words(plate.body ?? plate.say);
    if (body.trim() !== "") {
        out.body = body.trim();
    }
    const facts = (plate.facts ?? []).map(fact).filter(one => one !== null);
    if (facts.length > 0) {
        out.facts = facts;
    }
    const groups = (plate.groups ?? []).map(group => (group ?? []).map(fact)
        .filter(one => one !== null)).filter(group => group.length > 0);
    if (groups.length > 0) {
        out.groups = groups;
    }
    const nerd = (plate.nerd ?? []).map(fact)
        .filter(one => one !== null && one.value !== null && one.value !== "");
    if (nerd.length > 0) {
        out.nerd = nerd;
    }
    const picture = words(plate.picture);
    if (picture !== "") {
        out.picture = picture;
    }
    return Object.keys(out).length > 0 ? out : null;
}

// A drawer with its row's acts (the drawer spec's part 6): its row's
// verbs in their order, each by its name, Return's first by ↵ and the
// rest by their own keys where they have one (`actKey`, KP0L6A's keyed
// acts; VKCF3Z, fa0dfe45), so the drawer says what the row does and by
// which key. A drawer giving its own acts keeps them, and one for a row of
// no verbs is given back as it is, as none stays none. A verb that says
// it's reached by the step inside alone (`stepOnly`), as a session's Map
// is, is left off the line, which names what the row does from here.
// Each keeps the mark it had among them all, so where such a verb leads,
// Return's mark goes with it and never onto one Return doesn't do.
function acted(plate, row) {
    if (!plate || plate.acts !== undefined || typeof row?.verbs !== "function") {
        return plate;
    }
    const acts = (row.verbs() ?? [])
        .filter(one => String(one?.name ?? "") !== "")
        .map((one, at) => ({
            stepOnly: one.stepOnly === true,
            name: String(one.name),
            key: at === 0 ? "\u21b5" : String(one.actKey ?? "")
        }))
        .filter(one => !one.stepOnly)
        .map(one => ({ name: one.name, key: one.key }));
    return acts.length === 0 ? plate : Object.assign({}, plate, { acts });
}

// The drawer made of a row that holds none of its own: its name, its
// whole words and its picture, as the launcher draws a quest's, whose
// daemon serves none (Launcher.qml's drawerOf). A row standing for the
// same thing shows it too, as a to-do's quest act does (Now.qml).
function composed(row) {
    return {
        title: row.name,
        body: row.reads ?? "",
        picture: row.picture ?? "",
        across: row.across ?? 0,
        down: row.down ?? 0
    };
}

// Whether a drawer says anything its row doesn't: a fact, a picture, a
// preview (a picture, or a file's first lines), or words, its title
// among them, other than the row's own name, side and note. One that
// would only repeat the row is never shown, for any kind (Joel,
// 2026-10-29: "we should never show the side panel when it is just
// repeating the currently selected text"), as a picked zip's plate,
// saying only its kind, would.
function adds(plate, row) {
    // A plate of the moment says what no row does, the time large.
    if (plate.now === true) {
        return true;
    }
    const preview = plate.preview ?? {};
    if ((plate.facts ?? []).some(one => one) || (plate.picture ?? "") !== ""
        || (preview.picture ?? "") !== "" || (preview.lines ?? []).length > 0) {
        return true;
    }
    // What it folds under z a is said nowhere on its row either, so a
    // session whose glance has nothing yet still opens on its quest and
    // machine; a folded bit of no value is drawn as none (Drawer.qml).
    if ((plate.nerd ?? []).some(bit => String(bit?.value ?? "") !== "")) {
        return true;
    }
    const own = [row.name, row.side, row.note].map(said => String(said ?? "").trim());
    return [plate.title, plate.body].map(said => String(said ?? "").trim())
        .some(said => said !== "" && !own.includes(said));
}

// Whether a drawer says its row's note whole where the row itself
// couldn't (`cut`, Choice.qml's noteCut): the one drawer that repeats
// its row, since on the row the note is then given way or not said at
// all. Never a row's that takes its note off while its drawer is out
// (`noteInDrawer`), which would then say it whole again and shut the
// drawer it was taken off for.
function saysCutNote(plate, row, cut) {
    const note = String(row.note ?? "").trim();
    return cut === true && row.noteInDrawer !== true && note !== ""
        && String(plate.body ?? "").trim() === note;
}

// A drawer made for one row, drawn under another that stands for the same
// thing, as Now's Keyboard Layer draws the keyboard's: the facts saying
// only what that row's own side or note says are left out, since a
// drawer never repeats its row (VKCF3Z, 2026-11-08). None stays none.
function besides(plate, row) {
    if (!plate) {
        return null;
    }
    const own = [row.side, row.note].map(said => String(said ?? "").trim())
        .filter(said => said !== "");
    const facts = (plate.facts ?? []).filter(one =>
        !one || one.value === null || one.value === undefined
        || !own.includes(String(one.value).trim()));
    return Object.assign({}, plate, { facts });
}

// A row's note said once, in its drawer, where the row leaves it out while
// the drawer is out so its side reads as its neighbours' do (VKCF3Z,
// 2026-11-09): the note as the drawer's one sentence, "the layer lock key
// lets it go" written "The layer lock key lets it go." Words of the
// drawer's own come first, the note after them, so the row leaving it out
// never leaves it unsaid. A drawer whose title or facts say each part of
// the note, whole, gains none: Sharing's "Firefox, desktop" over its two
// facts. An address is said as written. None stays none.
function noted(plate, note) {
    const said = String(note ?? "").trim();
    if (!plate || said === "") {
        return plate ?? null;
    }
    const told = new Set();
    for (const each of [plate.title].concat((plate.facts ?? []).map(one => one?.value))) {
        const whole = String(each ?? "").trim().toLowerCase();
        told.add(whole);
        for (const part of whole.split(PARTED)) {
            told.add(part.trim());
        }
    }
    const parts = said.split(PARTED).map(part => part.trim().toLowerCase());
    if (parts.every(part => part === "" || told.has(part))) {
        return plate;
    }
    const sentence = WRITTEN.test(said) ? said
        : (ENDED.test(said) ? said : `${said}.`).replace(FIRST, first => first.toUpperCase());
    const own = String(plate.body ?? "").trim();
    return Object.assign({}, plate, { body: own === "" ? sentence : `${own} ${sentence}` });
}

// One fact: a heading, or a label and its value, with its qualifier where
// it has one; null for none, as a fact left out is.
function fact(one) {
    if (!one) {
        return null;
    }
    if (one.heading !== undefined) {
        return { heading: words(one.heading) };
    }
    const value = one.value === null || one.value === undefined ? null : words(one.value);
    const out = { label: words(one.label), value };
    const qualifier = words(one.qualifier);
    if (qualifier !== "") {
        out.qualifier = qualifier;
    }
    return out;
}

// The blanks in what's typed, which count for none of its letters.
const BLANKS = /\s+/g;

// The collections whose answer to a find of `letters` is still on its
// way, each once, by the name the launcher shows it by, so whoever asked
// can say what it waited on (`launcher find`). Asked as gathering asks, of
// two letters or more, and only of those gathering asks at home: a
// collection searched at home, one that says what it gathers itself, and
// a source that is no collection, which one of them reads through, as
// Capture reads screen text. One found only in its own place, as Emoji,
// adds no row there, so it isn't asked: asking is what sends its search,
// and its daemon answering late would hold a find of nothing until it
// gave up, then say more may be found. Named by what it says its answer
// is for (`findingFor`), else its title, its provider's name only where
// it has neither.
function awaited(sources, letters) {
    if (String(letters).replace(BLANKS, "").length < 2) {
        return [];
    }
    // No collection at all reads as searched: `undefined !== false`.
    const gathered = source => source.collection?.searched !== false
        || typeof source.gathers === "function";
    return Array.from(new Set(sources
        .filter(source => gathered(source) && source.findingStill?.(letters) === true)
        .map(source => String(source.findingFor || source.collection?.title
            || source.settings?.name || ""))));
}

// Whether what a terminal's show walked and listed, `seen`, is still being
// read, so the terminal asks again for its figures: a provider of a row
// among them says it is still reading (`stillReading`), the row being the
// provider's when it's live from it or is the collection it opens; or a
// row's side waits for its first figure of a watch (`sideWaits`,
// FirstRead.js) and shows the figure of the watch before, which one ask
// would take for the figure read. Asked of each thing a terminal is
// answered from rows: a show, a step it missed and a find, so each may
// ask once more for a waiting side, the wait being 120 ms.
function stillRead(sources, seen) {
    return seen.some(one => one?.sideWaits === true)
        || sources.some(source => source.stillReading === true
            && seen.some(one => one?.live === source || one?.from === source));
}

// Styled text's words, its tags taken away and its entities read.
function unstyled(text) {
    return text.replace(/<br\s*\/?>/gi, "\n").replace(/<[^>]*>/g, "")
        .replace(/&nbsp;/g, " ").replace(/&lt;/g, "<").replace(/&gt;/g, ">")
        .replace(/&quot;/g, "\"").replace(/&#39;/g, "'").replace(/&amp;/g, "&");
}

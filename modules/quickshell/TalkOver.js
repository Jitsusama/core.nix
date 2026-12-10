// The session a line of Super+S's is said over, where the agents daemon names
// none for its window. The daemon keeps a window only for a session of this
// machine's, found by the app id it was opened with. So it names none for a
// cell on another machine, though its own window stands here, opened by Go
// To; and none for the portal, one window he moves from cell to cell inside,
// since the cell it shows now was never opened with that window's app id. A
// line said over either went to the void with no session beside it, and a
// start typed there had no place to begin at (Joel's first, 2026-12-09
// 21:02Z, over his portal: "say which repository"). The shell finds each
// session's own window where the node says one, and the node says which
// kitty pane a session is joined from, so the session is read from those
// instead. Never a guess: one session and one window it could be, or nobody.
// tests/talk-over.qml holds it to its cases in Qt's own engine.
.pragma library
.import "launcher/Sprouting.js" as Sprouting

// The shape of a mesh address, as TalkStarts.js holds one the void is told,
// in either case: tested before it's put in capitals, since some letters
// that aren't these become these in capitals, and a session elsewhere
// could so write an address that reads as another's (a council,
// 2026-12-09).
const ADDRESS = /^[A-Za-z0-9]{1,12}$/u;

// The longest name said of a session, and what parts its words: its title
// is its own to write, and goes on the row over the line and into a
// start's seed, so it's held to one line of that length. The next line
// character parts words too, though JavaScript's \s doesn't count it.
const LONGEST_NAME = 120;
const NEXT_LINE = /\u0085/gu;
const BLANKS = /\s+/gu;

// The most of a title that's read at all: the rules below walk it a
// character at a time on the shell's own thread, and nothing bounds what a
// session writes, so one of a megabyte stalled every frame while the line
// was up over it (a council, 2026-12-10). Eight names' worth leaves room
// for what's never seen ahead of what is.
const MOST_READ = 8 * LONGEST_NAME;

// The first half of a character written as a pair of UTF-16 halves, and
// the codes the halves have: first halves, then second ones.
const FIRST_HALF = /[\uD800-\uDBFF]$/u;
const FIRST_HALVES = 0xd800;
const SECOND_HALVES = 0xdc00;
const LAST_HALF = 0xdfff;

// `text` with each half that has no other left out, walked by its halves
// as launcher/Sprouting.js's rules walk a string: a pattern for a half,
// read by code point, didn't leave a whole pair whole in Qt's engine.
function paired(text) {
    let kept = "";
    for (let at = 0; at < text.length;) {
        const code = text.charCodeAt(at);
        const next = text.charCodeAt(at + 1);
        const half = code >= FIRST_HALVES && code <= LAST_HALF;
        const pair = half && code < SECOND_HALVES && next >= SECOND_HALVES && next <= LAST_HALF;
        const width = pair ? 2 : 1;
        if (pair || !half) {
            kept += text.slice(at, at + width);
        }
        at += width;
    }
    return kept;
}

// The marks that sit on the letter before them, a range or a script a
// line: the Latin, Cyrillic, Hebrew, Arabic and Thai ones, then the
// extended, supplementary, symbol and half ones. A run of more than
// MOST_MARKS on one letter draws over the rows round it, and one with no
// letter before it sits on whatever the row puts there. Held to the Latin,
// Cyrillic and symbol ones, a title stacked the points and tones of the
// other scripts without limit, and one of those among capped marks began
// the count again (a council, 2026-12-10). A mark of a script not listed
// still reads as a letter.
const MARK = ["\\u0300-\\u036f", "\\u0483-\\u0489",
    "\\u0591-\\u05bd\\u05bf\\u05c1\\u05c2\\u05c4\\u05c5\\u05c7",
    "\\u0610-\\u061a\\u064b-\\u065f\\u0670",
    "\\u06d6-\\u06dc\\u06df-\\u06e4\\u06e7\\u06e8\\u06ea-\\u06ed",
    "\\u0e31\\u0e34-\\u0e3a\\u0e47-\\u0e4e",
    "\\u1ab0-\\u1aff", "\\u1dc0-\\u1dff", "\\u20d0-\\u20ff", "\\ufe20-\\ufe2f"].join("");
const MOST_MARKS = 3;
const MARK_RUN = new RegExp(`([${MARK}]{${MOST_MARKS}})[${MARK}]+`, "gu");
const BARE_MARKS = new RegExp(`(^|\\s)[${MARK}]+`, "gu");
const OPENS_MARKED = new RegExp(`^[${MARK}]`, "u");
const MARKED_END = new RegExp(`[^${MARK}][${MARK}]*$`, "u");

// The mark the row over the line, and the line it sends, part a session's
// name from its address by (TalkLine.js's rows): a name bears none, or a
// title ending in one and an address of its own choosing reads as a
// session's name and address to whoever takes the first (a council,
// 2026-12-10).
const PARTS = /\u00b7/gu;

// `title` with what's never seen left out, in the order a start's seed is
// read (launcher/Sprouting.js's offered): the next line character parts
// words first, since it's a control and would go unseen; then format and
// blank characters go, before \s is folded, which counts U+FEFF a space
// where the seed drops it from inside a word; then controls. A half with no
// other goes before any of it: left in, two halves parted by something
// dropped met as the tag character the rules drop (a council, 2026-12-10).
function seenOf(title) {
    const whole = paired(String(title ?? "").slice(0, MOST_READ)).replace(NEXT_LINE, " ");
    return Sprouting.uncontrolled(Sprouting.unformatted(whole).replace(BLANKS, " "));
}

// A session's `title` as the name said of it: on one line, its control,
// format and blank characters left out as a start's seed leaves them
// (seenOf), its stacked marks held to MOST_MARKS a letter, a middle dot a
// hyphen, and cut at LONGEST_NAME, never through a pair of halves nor
// between a letter and its marks, the letter going whole where it is a
// pair, as MARKED_END's class takes one in Qt's engine and a case holds it
// to. A flag or a syllable of several letters may still be cut through.
// Held to JavaScript's \s alone, a title kept its escapes and the
// characters that turn text around, and the cut could leave half a
// character at its end (a council, 2026-12-10). A joiner and a variation
// selector go as they do from a seed, so a family of faces is drawn apart
// and a heart in its plain form: one rule for both, at that cost.
function oneLine(title) {
    const seen = seenOf(title).replace(BARE_MARKS, "$1").replace(MARK_RUN, "$1")
        .replace(PARTS, "-").replace(BLANKS, " ").trim();
    if (seen.length <= LONGEST_NAME) {
        return seen;
    }
    const kept = seen.slice(0, LONGEST_NAME - 1).replace(FIRST_HALF, "");
    const cut = OPENS_MARKED.test(seen.slice(LONGEST_NAME - 1)) ? kept.replace(MARKED_END, "")
        : kept;
    return `${cut.trim()}\u2026`;
}

// Whom the daemon names for a window, `{ to, name }`, with the name held as
// the shell's own reading holds one, or null for none: what the daemon
// names a session by is the session's to write as well, and so is the
// address it answers, a presence's own put in capitals. One not the shape
// of an address is nobody, as it is on the shell's own reading (named):
// taken as given, one with a line break in it laid a line of the session's
// writing under the row and in a start's seed (a council, 2026-12-10). One
// that's no text is nobody too, and one in small letters is put in capitals
// once it has the shape, as every reader after this holds an address.
function heldTo(found) {
    const said = found?.to;
    if (typeof said !== "string" || !ADDRESS.test(said)) {
        return null;
    }
    const to = said.toUpperCase();
    return { to, name: oneLine(found.name) || to };
}

// Whom a line is said over once the daemon has answered `found` for its
// window, and whether the daemon named nobody, so the shell's own reading,
// which `shown` gives, stands in and is read again as the sessions move:
// `{ session, unnamed, refused }`. Decided on the answer as given, one the
// daemon named by an address not the shape of one fell to the shell's
// reading and was never read again (a council, 2026-12-10). `refused` says
// the daemon did name one and its address was turned away, which the line
// journals: a window that's nobody's is every day's, and a session named
// by no address's shape is a session misbehaving or the shape out of step
// with the mesh, and nothing told the two apart (the same council).
function overOf(found, shown) {
    const held = heldTo(found);
    return { session: held ?? shown(), unnamed: held === null,
        refused: held === null && (found ?? null) !== null };
}

// The one of `own`, the sessions saying a window is theirs, that it is, or
// null: where any is held on this machine, the only one of those, since a
// session elsewhere says its window by its own record and could say
// another's (a council, 2026-12-09); else the only one.
function soleOf(own) {
    const here = own.filter(one => one.here !== false);
    const said = here.length > 0 ? here : own;
    return said.length === 1 ? said[0] : null;
}

// `one` where it can be acted on from here, else null: the daemon names
// nobody for a session whose machine can't be reached, and the shell's own
// reading hands the void no address the daemon wouldn't.
function reachedOf(one) {
    return one !== null && one.reachable !== false ? one : null;
}

// The sessions of `sessions` joined from a pane of the kitty whose pid is
// `pid` that have no window of their own, `pidOf` giving a kitty's pid by
// its socket.
function paned(sessions, pid, pidOf) {
    return sessions.filter(one => one?.kitty && (one.window ?? null) === null
        && String(pidOf(one.kitty.socket) ?? "") === pid);
}

// The session shown in `window`, niri's record of it (`{ id, pid, opened }`),
// or null, of `seen.sessions` (Sessions.qml's running). First the one whose
// own window it is, as the shell found it by the app id it was opened with:
// that is no guess, and held to the rule below, a cell's own window among the
// many its kitty draws was nobody's, as every join of a cell on another
// machine is drawn (a council, 2026-12-09). Else the only one the node says is
// joined from a pane of the kitty drawing that window (`seen.pidOf` gives a
// kitty's pid by its socket) that has no window of its own, taken only where
// it can be no other's: the window is a portal's (`seen.isPortal` of its app
// id, Sessions.qml's aPortalsName), which shows one cell and is no session's
// own, or it's the one window its kitty draws among `seen.windows`. Two it
// could be is nobody, and so is one whose machine can't be reached. Nobody
// too while `seen.unheard`, the windows daemon not having answered yet:
// until it has, no session has a window of its own, and one that has would
// read as the one joined from a pane. Today the node says a window only for
// a session held on this machine, so a cell on another is its own window's
// by its own record, until the node says the window it's joined in. The pane
// a join is in is this machine's whichever machine holds its session, so a
// session elsewhere is read from one as any other.
function shownIn(window, seen) {
    if ((window ?? null) === null || seen?.unheard === true) {
        return null;
    }
    const sessions = Array.isArray(seen?.sessions) ? seen.sessions : [];
    const own = sessions.filter(one => (one?.window ?? null) !== null
        && one.window.id === window.id);
    if (own.length > 0) {
        return reachedOf(soleOf(own));
    }
    const pid = String(window.pid ?? "");
    if (pid === "") {
        return null;
    }
    const joined = paned(sessions, pid, seen?.pidOf);
    if (joined.length !== 1) {
        return null;
    }
    const drawn = (Array.isArray(seen?.windows) ? seen.windows : [])
        .filter(other => String(other?.pid ?? "") === pid);
    const alone = drawn.length === 1 && drawn[0].id === window.id;
    return alone || seen.isPortal(String(window.opened ?? "")) === true
        ? reachedOf(joined[0]) : null;
}

// Whom a line names of a session read that way, `{ to, name }` as the daemon's
// answer is read (launcher/Agents.qml's sessionIn), its address in capitals
// as the daemon gives one, or null for none or one whose address isn't the
// shape of one: a session elsewhere writes its own, and the void is told it
// on a line of its own. Its name is its title on one line, cut at
// LONGEST_NAME, else its address.
function named(session) {
    const said = String(session?.address ?? "");
    if (!ADDRESS.test(said)) {
        return null;
    }
    const to = said.toUpperCase();
    return { to, name: oneLine(session.title) || to };
}

// Whom the line is said over once it's read again as `now`, `was` being
// whom it was: `was` itself where both name one session by one name, so a
// reading that moved nothing makes nothing over the line again (a council,
// 2026-12-09: each session's step moving had made its rows again).
function keptOver(was, now) {
    const same = (was ?? null) !== null && (now ?? null) !== null
        && was.to === now.to && was.name === now.name;
    return same ? was : now ?? null;
}

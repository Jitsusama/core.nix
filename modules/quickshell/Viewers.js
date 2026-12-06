.pragma library
.import "Reopening.js" as Reopening
// Where the viewers of sessions pi's host runs open (Sessions.qml), and
// when such a session counts as back: tests/places.qml holds it to the
// cases there. A hosted session's conversation outlives its window, as its
// host keeps it, so only its viewer is ever opened for it: where its window
// sat as it moved onto the host, or where the last boot kept it. Words
// from outside a session's window or journal line says are made safe to
// say here too (titled, wordsSaid).

// Where a session's `window` sits, as the windows daemon's record of it
// says, kept `at` a time in milliseconds, so its viewer opens there once
// pi's host runs it (viewersDue): its workspace, and its column where it
// has one, as a floating window has none. A session with no window, or
// one niri hasn't laid out, keeps nothing.
function placeOf(window, at) {
    if (!window || window.workspace === null || window.workspace === undefined) {
        return null;
    }
    return { workspace: window.workspace, column: window.column ?? null, at };
}

// How long a kept place waits for its session to run hosted: a day, past
// which its session most likely never moved, busy past the cutover's
// deadline or refusing it (2QZBX9, [906a6c10]).
const KEPT_FOR = 24 * 60 * 60 * 1000;

// How long after Joel asks Reopen Them All a sleeper it wakes, or a viewer
// it kept for him to leave its workspace, still opens its window: long
// enough for the wakes it paces out to land, so an ask never opens a
// window hours later, when something else wakes it (four restarted at
// 19:48 on 16 November opened windows kept from earlier).
const ASKED_FOR = 15 * 60 * 1000;

// Of the places `kept`, by pi's session id, the viewers to open `now`
// among `sessions` as Sessions.qml lists them, each with where it goes
// (`into`, viewerPlace among niri's `workspaces` by id, in `screen`), and the places
// still to keep: one whose session runs hosted with words to view it by
// opens, unless its viewer is open already, and is kept no more either
// way; one with nowhere to open yet waits; one kept past KEPT_FOR lapses.
// Nothing opens unless Joel is `away`, and nothing kept before `since`,
// when this shell started, both said in `screen` too: a place kept by a shell before it belongs to
// a move that has ended, and a shell restarted by a switch opened two
// such viewers on a new workspace while Joel was there (OSPHT4
// [0762284c], 13:41:38 on 11 November). One parked waits too, since
// viewing it is what wakes it, which woke a parked QCXZEB then. One
// Reopen Them All kept while Joel was on its workspace (`asked`), or with
// the words its viewer waits for its host by (`waiting`), opens once he
// isn't there, him away or not, since he asked for it: by its session's
// words once its host serves it, else by its own, without its session.
// Kept for its host alone, it opened by itself nearly two hours later on
// 20 November, so it's let go ASKED_FOR after the ask, or once its
// session is back as a plain pi, whose window it would never be. While
// Joel stays on its workspace (`there`) that time doesn't run, since he
// may work there for hours and the window is still his to come back to;
// left, it opens at once, or ASKED_FOR runs from then if it can't yet.
function viewersDue(kept, sessions, now, screen) {
    const { workspaces, since, away } = screen ?? {};
    // Whether a session's window is open: as niri lists it where the
    // shell trusts that list (Sessions.qml's listedNow), so one the
    // windows daemon's index alone still names, as in a gap of its, is
    // no viewer open.
    const listed = screen?.listed ?? (window => Boolean(window));
    const open = [];
    const still = {};
    for (const id of Object.keys(kept)) {
        const place = kept[id];
        const session = sessions.find(one => one.presence?.session === id
            && one.presence?.hosted);
        const viewable = session !== undefined && Array.isArray(session.attach)
            && session.attach.length > 0;
        if (place.slept === true) {
            // A sleeper is any session of its id, held or hosted. Only a
            // place Joel asked for, by Reopen Them All or by waking it
            // himself (Sessions.qml's wake), opens a window as it wakes,
            // and only within ASKED_FOR of the ask, or never when he
            // asked can't be read; one kept as it went to sleep, which
            // nobody asked to see, is let go once it wakes, with no window
            // (Joel, 16 November: a window opens only when asked for).
            const sleeper = sessions.find(one => one.presence?.session === id);
            const asked = place.asked === true;
            const stale = asked && !(now - place.at <= ASKED_FOR);
            const woke = stale ? { kept: null, into: null }
                : sleeperDue(place, sleeper, now, { workspaces: workspaces ?? {}, listed });
            if (woke.into !== null && asked && (sleeper.held || viewable)) {
                open.push({ session: sleeper, into: woke.into });
            } else if (woke.into !== null && asked) {
                still[id] = place;
            } else if (woke.into === null && woke.kept !== null) {
                still[id] = woke.kept;
            }
        } else if (now - place.at > KEPT_FOR) {
            // Lapsed, its session most likely never moved.
        } else if (listed(session?.window)) {
            // Its viewer is open, so its place is done with.
        } else if (place.asked === true || waitingWords({ view: place.waiting }) !== null) {
            const words = waitingWords({ view: place.waiting }) !== null;
            const ours = place.at >= since;
            const joelThere = workspaces?.[place.workspace]?.is_focused === true;
            // A place an earlier shell kept lapses from its ask, Joel there
            // or not, since this shell never saw him leave.
            const lapsed = !(now - place.at <= ASKED_FOR) && (place.there !== true || !ours);
            const into = viewerPlace(place, workspaces ?? {});
            if (lapsed || sessions.some(one => one.presence?.session === id
                && !one.presence?.hosted)) {
                // Asked too long ago, or back as a plain pi: let go.
            } else if (!ours || joelThere) {
                still[id] = place;
            } else if (into !== null && (viewable || words)
                && (!parkedHere(session) || place.asked === true)) {
                // One Joel asked for is viewed parked too, which wakes it,
                // as the walk does where he isn't.
                open.push(viewable ? { session, into } : { id, place, into });
            } else if (place.there === true) {
                // Left, it can't open yet: ASKED_FOR runs from now. An
                // undefined mark is dropped as the place is kept.
                still[id] = Object.assign({}, place, { at: now, there: undefined });
            } else {
                still[id] = place;
            }
        } else if (!viewable || away !== true || !(place.at >= since) || parkedHere(session)) {
            still[id] = place;
        } else {
            const into = viewerPlace(place, workspaces ?? {});
            if (into === null) {
                still[id] = place;
            } else {
                open.push({ session, into });
            }
        }
    }
    return { open, kept: still };
}

// Of a place kept as its session went to sleep, in pi's host or in its
// mycelium holder (`slept`, as Sessions.qml's keepPlaceAsleep keeps it),
// what's still to keep and where its window would open now, if anywhere,
// which viewersDue opens only for a place Joel asked for (`asked`).
// Its window closed so a sleeper costs next to nothing, and anything that
// needs it wakes it where it sleeps (Joel,
// 14 November: sessions put to sleep have no windows, and are resumed
// whenever needed, at once). So its place is due once it has been seen
// asleep and is awake again, while Joel is here too and from a place kept
// before this shell started, since it's waking that makes it due and never
// a switch; but never on the workspace he's on (viewerPlace), and never
// while it sleeps. Until it has been seen asleep it waits, its window
// still open as its place is kept just before it closes, or gone before
// the host has parked it, and lapses as any place does; once seen it's
// kept however long it sleeps. One whose viewer is open again, by Go To
// or by waking, is let go. `screen` holds niri's `workspaces` and
// `listed`, whether a window is open, as viewersDue's.
function sleeperDue(place, session, now, screen) {
    const { workspaces, listed } = screen;
    const kept = { kept: place, into: null };
    if (session === undefined) {
        return place.asleep === true || now - place.at <= KEPT_FOR ? kept
            : { kept: null, into: null };
    }
    if (parkedHere(session)) {
        return { kept: Object.assign({}, place, { asleep: true }), into: null };
    }
    if (place.asleep !== true) {
        return now - place.at > KEPT_FOR ? { kept: null, into: null } : kept;
    }
    if (listed(session.window)) {
        return { kept: null, into: null };
    }
    const into = viewerPlace(place, workspaces);
    return into === null ? kept : { kept: null, into };
}

// Whether a `session`, as Sessions.qml lists it, is parked: in pi's host,
// as the mesh says in its presence (the harness's park.ts), where viewing
// it would wake it, or by its holder, as its record's state says.
function parkedHere(session) {
    const parked = session?.presence?.parked;
    return parked !== undefined && parked !== null && parked !== false
        || session?.presence?.state === "parked";
}

// Where a moved session's viewer opens, always a place niri is told of,
// so it opens there behind whatever has the focus and with no window
// flashing where Joel is (opens-next-window-on.patch): its own workspace
// and column while that workspace is there, and nowhere yet while Joel is
// on it, since a window appearing beside his would catch his eye, so it
// waits for him to leave. Joel, 10 November: six windows had taken his
// focus that day. One whose workspace has gone waits rather than taking
// another, until Go To or Reopen Them All opens it or its place lapses:
// the empty one niri keeps last became a new workspace of two viewers
// nobody asked for (OSPHT4 [0762284c], 11 November).
function viewerPlace(place, workspaces) {
    const own = workspaces[place.workspace];
    return own && !own.is_focused ? { workspace: own.id, column: place.column } : null;
}

// The slashes a folder's path may end in, which name no folder.
const TRAILING_SLASHES = /\/+$/;

// The title a viewer's window opens with: the one pi's host gives it once
// its conversation shows, as the session's record says it (`said`), else
// "π - ", its quest's name and " - " its folder, or its folder alone
// where its name is its folder, as the harness names one with no quest
// (windowTitle in its presence.ts). kitty names a window for the command
// it runs until that names it, and a viewer waiting for its host read
// "mycelium" for over an hour on 20 November, a window Joel couldn't
// tell for a session.
function viewerTitle(said, title, cwd) {
    if (typeof said === "string" && said.startsWith("\u03c0 - ")) {
        return said;
    }
    const trimmed = typeof cwd === "string" ? cwd.replace(TRAILING_SLASHES, "") : "";
    const folder = trimmed.slice(trimmed.lastIndexOf("/") + 1);
    const name = typeof title === "string" && title !== folder ? title : "";
    return ["\u03c0", name, folder].filter(part => part !== "").join(" - ");
}

// `words`, run once the window is titled `title`. It's set within what
// the realm's holder runs, which keeps the title its program set last, so
// a window that joins later is titled too, and it stands until the viewer
// titles the window itself. Control characters become spaces, so the
// title can't end the sequence early and say anything else to the
// terminal.
function titled(title, words) {
    const clean = Array.from(String(title), c => (controlCharacter(c) ? " " : c)).join("");
    return ["sh", "-c", 'printf "\\033]2;%s\\007" "$0"; exec "$@"', clean].concat(words);
}

// Whether `c` is a C0 or C1 control character, or DEL, any of which a
// terminal could read as the start or end of a sequence.
function controlCharacter(c) {
    const code = c.charCodeAt(0);
    return code < 0x20 || (code >= 0x7f && code < 0xa0);
}

// Words from outside quoted for a journal line, with no character left
// whole that a terminal or a reader could take for more than a letter:
// JSON escapes the controls under a space, and here DEL and the C1
// controls (as controlCharacter counts them), the Unicode line ends, the
// marks that turn text's direction or switch how it's shaped, those that
// draw as nothing (the zero-width ones, the joiners, the soft hyphen, the
// Hangul fillers, the Mongolian selectors, the musical and shorthand
// format marks, the unassigned specials, and the whole of plane 14: the
// tags, the later selectors and the rest, unassigned, which can carry
// any bytes after one letter for a model to read), and a half of a pair
// left alone are escaped too, each unit of a character as its own. A
// character past the first plane is judged whole, as charactersOf pairs
// it, never by a class of units: Qt's engine reads even a u-marked class
// by unit, where the standard reads it by code point, and this reads the
// same in either, so a pair drawn as a letter stays whole. The classes
// hold only characters of the first plane, and a half left alone, which
// both read alike. A selector that picks an emoji's or a symbol's form
// stays whole after the one it changes, but one following another, or
// any character of ASCII (the opening quote among them), none of which
// takes a form, is escaped, as a run of them, or one behind each letter,
// could carry bytes too; lookalike letters stay whole, being letters.
const UNSEEN = /[\u007f-\u009f\u00ad\u061c\u115f\u1160\u17b4\u17b5\u180e\u3164\uffa0]/gu;
// Those that combine with the one before, kept out of a class, where
// they'd read as joined to the mark beside them.
const UNSEEN_MARK = /\u034f|\u180b|\u180c|\u180d|\u180f/gu;
const UNSEEN_FORMAT = /[\u200b-\u200f\u2028-\u202e\u2060-\u206f]/gu;
// A unit of its own: a half of a pair left alone, the byte order mark
// and the unassigned specials.
const UNSEEN_UNIT = /^[\ud800-\udfff\ufeff\ufff0-\ufffb]$/u;
// Past the first plane, from and to: the whole of plane 14, the musical
// format marks and the shorthand format marks. A pair is compared as
// text, unit by unit, which orders pairs as their code points.
const UNSEEN_PAST_THE_FIRST_PLANE = [
    ["\udb40\udc00", "\udb7f\udfff"],
    ["\ud834\udd73", "\ud834\udd7a"],
    ["\ud82f\udca0", "\ud82f\udca3"],
];
function unseenCharacter(character) {
    if (character.length === 1) {
        return UNSEEN_UNIT.test(character);
    }
    return UNSEEN_PAST_THE_FIRST_PLANE.some(([from, to]) => character >= from && character <= to);
}
const SELECTORS = /[\ufe00-\ufe0f]+/gu;
// The last unit a plain letter, digit or mark of ASCII may be, none of
// which takes a form but a keycap's digit, said as its digit here.
const ASCII_LAST = 0x7f;
function quoted(words) {
    const json = JSON.stringify(words)
        .replace(UNSEEN, unitsEscaped)
        .replace(UNSEEN_MARK, unitsEscaped)
        .replace(UNSEEN_FORMAT, unitsEscaped);
    // Selectors last, so one behind a mark escaped above, which now ends
    // in a digit, goes too.
    return charactersOf(json)
        .map(character => (unseenCharacter(character) ? unitsEscaped(character) : character))
        .join("")
        .replace(SELECTORS, (run, at, all) =>
            all.charCodeAt(at - 1) <= ASCII_LAST
                ? unitsEscaped(run)
                : run[0] + unitsEscaped(run.slice(1)),
        );
}
// A unit as JSON escapes it: four hexadecimal digits.
const HEX = 16;
const UNIT_DIGITS = 4;
function unitsEscaped(mark) {
    return mark
        .split("")
        .map(unit => `\\u${unit.charCodeAt(0).toString(HEX).padStart(UNIT_DIGITS, "0")}`)
        .join("");
}

// Words from outside said in a journal line, a hand-over's folder or
// quest among them, quoted so no line end in them starts a line of its
// own (quoted). Past `shown` characters, the head and the tail are kept,
// each quoted, with "..." between them outside the quotes, so the cut
// isn't read as part of the words, no escape or character is cut in
// two, and a folder keeps the end that names it. Words that are no text,
// a hand-over's list or object where a name belongs, are said as their
// JSON, which keeps their shape and never calls their own toString, as
// String() would and throw on one that's no function. A character is at
// most two units, so words past twice `shown` units are cut from as many
// units at each end as could hold their characters, and the cost of a
// long one doesn't grow with it. A `shown` too small for a tail keeps
// none, since a slice from -0 would keep everything. The head is a
// quarter of what's shown, as a folder's end names it.
const HEAD_SHARE = 4;
const CUT = "...";
function wordsSaid(words, shown) {
    const text = typeof words === "string" ? words : shapeSaid(words);
    if (text.length <= 2 * shown && charactersOf(text).length <= shown) {
        return quoted(text);
    }
    const head = Math.max(Math.floor(shown / HEAD_SHARE), 0);
    const tail = Math.max(shown - head - CUT.length, 0);
    const front = charactersOf(text.slice(0, 2 * head)).slice(0, head);
    const back = tail === 0 ? [] : charactersOf(text.slice(-2 * tail)).slice(-tail);
    return `${quoted(front.join(""))}${CUT}${quoted(back.join(""))}`;
}

// Each character of `text` whole, a surrogate pair as one: Qt's engine
// splits a string by UTF-16 unit in Array.from, and in a regular
// expression marked u, so a cut there could halve one; this pairs them
// either way. A half left alone, as a slice's end may leave, is its own.
function charactersOf(text) {
    return text.match(/[\ud800-\udbff][\udc00-\udfff]|[\s\S]/gu) ?? [];
}

// A value that is no text, as JSON, or its kind where JSON can't say it.
function shapeSaid(value) {
    try {
        return JSON.stringify(value) ?? `${typeof value}`;
    } catch (error) {
        return `${typeof value} with no JSON (${error?.name ?? "thrown"})`;
    }
}

// An id as a journal line says it: bare where it's a plain word
// (Reopening.plainId) no longer than `shown`, as the line's own words
// are, and quoted otherwise, cut as any words are, so no id makes a line
// past what the journal takes whole.
function idSaid(id, shown) {
    return Reopening.plainId(id) && id.length <= shown ? id : wordsSaid(id, shown);
}

// Outside words handed on as text: a string as it came, and anything
// else as its JSON, never through its own toString (Sessions's resume).
function asText(value) {
    return typeof value === "string" ? value : shapeSaid(value);
}

// The app id of the viewer of session `id`, or "" for an id no app id
// could carry, or one beginning with a dash, which mycelium's
// `--session` could take for a flag; and whether a name is one of those
// whole, so a name given from outside says nothing it doesn't carry.
const VIEWER_WORD = /^[A-Za-z0-9][A-Za-z0-9-]*$/u;
const VIEWER = "pi-hosted.";
function viewerNamed(id) {
    return typeof id === "string" && VIEWER_WORD.test(id) ? `${VIEWER}${id}` : "";
}
function aViewersName(named) {
    return (
        typeof named === "string" &&
        named.startsWith(VIEWER) &&
        viewerNamed(named.slice(VIEWER.length)) === named
    );
}

// A hand-over's id as text: a number as its digits, as main took one,
// and anything else as it came, never through its own toString, so one
// that isn't a plain word is only left out (Sessions's handedOver).
function handedId(id) {
    return typeof id === "number" ? String(id) : (id ?? "");
}

// The line saying that `left` of a hand-over's `total` sessions are left
// out, with what the first gave for what it fell short in: its id where
// that's no plain word, else its folder.
function leftOutSaid(left, total, shown) {
    const first = left[0] !== null && typeof left[0] === "object" ? left[0] : {};
    const plain = Reopening.plainId(handedId(first.id));
    const gave = (plain ? first.cwd : first.id) ?? null;
    return (
        `sessions: ${left.length} of ${total} handed over are left out, the first as its ` +
        `${plain ? "folder is no whole path" : "id is no plain word"}: ` +
        (gave === null ? "none" : wordsSaid(gave, shown))
    );
}

// The line a fresh session's decider settles with (Sessions's deciding):
// started in pi's host, with its last words, or opened in a window, since
// it kept it out of a host with `why`, said nothing in time, or failed.
function decidedSaid(id, way, words, shown) {
    if (way === "hosted") {
        return `sessions: ${idSaid(id, shown)} started in pi's host, ${wordsSaid(words, shown)}`;
    }
    const since = { stayed: `kept it out of a host: ${wordsSaid(words, shown)}`,
        late: "said nothing in time" }[way] ?? "failed";
    return `sessions: ${idSaid(id, shown)} opens in a window, since its decider ${since}`;
}

// The lines Joel's own start of `quest` settles with (Sessions's begun):
// started by a host it can't view with the host and id the decider
// said, or put in a window since its last words.
function unviewedSaid(quest, host, id, shown) {
    return (
        `sessions: started ${idSaid(quest, shown)} in pi's host ` +
        `${host === undefined ? "unnamed" : idSaid(host, shown)}, ` +
        `as ${id === undefined ? "no id" : idSaid(id, shown)}, ` +
        "but it can't be viewed by that host and id"
    );
}
function windowStartSaid(quest, words, shown) {
    return (
        `sessions: ${idSaid(quest, shown)} starts in a window, ` +
        `since ${wordsSaid(words, shown)}`
    );
}

// What of a session's record's `env` it's started with again (Sessions's
// startedWith): each name in `passed` whose value is a plain word, as
// NAME=value, and the journal line saying what was left out, or "" when
// nothing was. The names left out come from the record as the harness
// wrote it, so the line says them quoted (wordsSaid), cut at `shown`.
// Those `passed` names, a fence among them, are always said, first, so
// one that didn't survive is never hidden; of the rest, the first
// NAMES_SAID and how many more, so a record of many can't make one line
// past what the journal takes whole. A fence left out starts it under the
// strict fence, never none, so a fenced session never comes back unfenced.
// An env that's no object names only itself, said as its JSON.
const PLAIN_VALUE = /^[A-Za-z0-9._-]+$/u;
const NAMES_SAID = 5;
const FENCE = "PI_SANDBOX";
function startedAgain(id, given, passed, shown) {
    if (given === undefined || given === null) {
        return { kept: [], said: "" };
    }
    const names =
        typeof given === "object" && !Array.isArray(given) ? Object.keys(given) : [given];
    const kept = passed.filter(
        name =>
            names.includes(name) &&
            typeof given[name] === "string" &&
            PLAIN_VALUE.test(given[name]),
    );
    const left = names.filter(name => !kept.includes(name));
    const others = left.filter(name => !passed.includes(name));
    const named = left
        .filter(name => passed.includes(name))
        .concat(others.slice(0, NAMES_SAID))
        .map(name => wordsSaid(name, shown));
    const more = others.length > NAMES_SAID ? ` and ${others.length - NAMES_SAID} more` : "";
    const strict = passed.includes(FENCE) && left.includes(FENCE) ? [`${FENCE}=strict`] : [];
    const said =
        left.length === 0
            ? ""
            : `sessions: ${idSaid(id, shown)} started without ${named.join(", ")}${more} ` +
              `from its record, since only ${passed.join(" and ")}, each a plain word, ` +
              `are passed on${strict.length > 0 ? ", so it starts under the strict fence" : ""}`;
    return { kept: kept.map(name => `${name}=${given[name]}`).concat(strict), said };
}

// The words a hosted session's viewer runs while its host isn't serving
// it yet, as the harness's restore entry says them (`view`): its join,
// whose attach fails while the host the roster names is away, and which
// looks again, saying so in the window, until the host shows the
// conversation. None where the entry says none whole, as one an older
// harness wrote doesn't.
function waitingWords(one) {
    const words = one?.view;
    return Array.isArray(words) && words.length > 0
        && words.every(word => typeof word === "string") ? words.slice() : null;
}

// What the launcher's foot says a row asked for by itself by, as the
// shell tells it (Sessions.qml's unhosted): the row's name as the daemon
// words it, else the session's id, since an empty name, as a row the
// daemon words without one has, is no name to say it by.
function rowSaid(id, row) {
    return { address: String(row?.name || id), machine: "" };
}


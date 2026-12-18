// The starts Joel gave Start New Work, each kept from his Return until it's
// seen through, and what For You holds of them (Agents.qml's sprout, openOne
// and forYou; Joel, 18 November: "things I send in must be seen through").
// One is kept in one of two shapes.
//
// A start, `{ asked, token, key, words, folder, on }`: the time of his
// Return, which names it, the token the agents daemon keeps it by, the act
// it was asked from and what he gave it. Answered started it gains `{ held,
// machine }` and is watched until its session is up, by a shell
// started again too: one started a minute before an update was watched by
// nobody after it, and came up untold. Ended with nothing begun, or with no
// session up in the time watched, it gains `{ failed, how, at }`, what he was
// told, which of "refused", "unanswered" and "lost" it was and when, and For
// You holds it saying so until he starts it again or clears it: said as a
// notice alone, a start that failed was gone with the notice.
//
// A cell he left, `{ address, title, machine, at, far }`: a start come up
// once he'd moved on, told as a notice and held by For You until he's been
// to it. Where no card is drawn, as on his laptop, that notice was only
// counted and then kept in History, which offers no Go To, so the cell
// opened from Agents alone (a VM set as his machine, 2026-12-16). `far` is
// true for one on another machine, which a link down hides without ending.
//
// His words are kept only here, in the shell's own folder on the machine he
// typed them on, and only until the start stands or he clears it: a row
// that says what failed, and starts it again, has to say them. One whose end
// no shell hears has no row to clear it by, and goes as UNSHOWN_AT_MOST says.
//
// A switch hands the shell over to a new one loaded beside it, for up to
// HANDS_OVER_MS, and both hold this file: each follows what the other wrote
// (StartsLeft.qml's followed), and the new one leaves the starts coming up
// to the old one until that time is out (watchesIn), so none is told twice.
// Kept apart from the QML so Qt's own engine holds it (tests/starts-left.qml).
.pragma library

// The starts kept at most that For You doesn't show, the oldest let go
// first, as the daemon keeps its own (starts.rs): one whose end no shell
// ever hears would otherwise stay for good.
const UNSHOWN_AT_MOST = 20;

// How long a shell loaded held may stand beside the one it takes over from
// (shell-hands-over.sh): ten seconds to load, ten to keep home, a minute for
// his launcher to shut and a second for a chord unread, and room.
const HANDS_OVER_MS = 90_000;

// The slashes a folder's path ends on, which its last part is read without.
const ENDS_ON_SLASHES = /\/+$/u;

// How long a shell waits from its start to watch the starts kept coming up,
// `beside` what it was started held by (QS_HELD), none for one started
// alone: held, the shell it takes over from still watches them, and would
// tell each as this one did.
function watchesIn(beside) {
    return String(beside ?? "") === "" ? 0 : HANDS_OVER_MS;
}

// An address as two are compared, since a session answers to its own in
// either case (Sessions.qml's visit).
function capitals(address) {
    return String(address ?? "").toUpperCase();
}

// Whether `one` is a cell left as it's kept, as a file read back may not be.
function whole(one) {
    return one !== null && typeof one === "object" && typeof one.address === "string"
        && one.address !== "" && typeof one.title === "string"
        && typeof one.machine === "string" && Number.isFinite(one.at);
}

// Whether `one` is a start as it's kept: named by his Return, with the act
// and the words to start it again by.
function begun(one) {
    return one !== null && typeof one === "object" && one.address === undefined
        && Number.isFinite(one.asked) && typeof one.key === "string" && one.key !== ""
        && [one.words, one.token, one.folder, one.on].every(each => typeof each === "string");
}

// Whether a start kept failed, which For You shows.
function failed(one) {
    return begun(one) && typeof one.failed === "string";
}

// `kept` with `one` left too, the last of them, in place of an earlier one
// at its address; the same list for one that names no cell.
function left(kept, one) {
    const made = { address: String(one?.address ?? ""), title: String(one?.title ?? ""),
        machine: String(one?.machine ?? ""), at: Number(one?.at) };
    const cell = one?.far === true ? Object.assign(made, { far: true }) : made;
    return whole(cell) ? without(kept, cell.address).concat([cell]) : kept;
}

// `kept` without the one at `address`, as he's been to its cell. The same
// list where it holds none there, so what's bound to it isn't made again
// at every cell he goes to.
function without(kept, address) {
    const gone = capitals(address);
    const there = one => whole(one) && capitals(one.address) === gone;
    return kept.some(there) ? kept.filter(one => !there(one)) : kept;
}

// `kept` with `one`, cleared, back as it was (his u), the last of them. The
// same list where it holds one by that name already, as a cell left again
// or a start whose late answer came since, and for one out of shape.
function putBack(kept, one) {
    const cell = whole(one);
    const same = each => (cell ? whole(each) && capitals(each.address) === capitals(one.address)
        : begun(each) && each.asked === one.asked);
    return (cell || begun(one)) && !kept.some(same) ? kept.concat([one]) : kept;
}

// What Go To on the cell left `one` comes to where nobody is found at its
// address, by agents:machine's word for it: "unheard" while the sessions
// aren't `heard`, since none is known gone before that; "unreached" where
// it can't be told ended; else "gone".
function unfound(one, sessions, heard) {
    if (!heard) {
        return "unheard";
    }
    return stands(one, sessions) ? "unreached" : "gone";
}

// Whether the cell left `one` can't be told ended among `sessions`, those
// running and parked, each `{ address, machine, reachable }`: it's listed,
// in reach or out of it; or it's on another machine none of whose sessions
// is listed in reach, as when the link to it is down and its sessions are
// listed out of reach, or not at all. A far cell is ended only once its
// machine lists others in reach and not it.
function stands(one, sessions) {
    const address = capitals(one.address);
    if (sessions.some(each => capitals(each.address) === address)) {
        return true;
    }
    return one.far === true && !sessions.some(each => each.machine === one.machine
        && each.reachable !== false);
}

// Those of `kept` still to be held, `sessions` as `stands` reads them: a
// cell left that has ended has nothing to go to. The same list while each
// still is, for the reason `without` gives.
function standing(kept, sessions) {
    const stays = one => !whole(one) || stands(one, sessions);
    return kept.every(stays) ? kept : kept.filter(stays);
}

// The addresses of the cells left in `kept` that are out of reach among
// `sessions`: listed so, or on another machine and not listed at all.
function away(kept, sessions) {
    const reached = one => sessions.some(each => capitals(each.address) === capitals(one.address)
        && each.reachable !== false);
    return kept.filter(one => whole(one) && !reached(one)).map(one => one.address);
}

// Those of `kept` the window with the keys shows, by `shows` saying so of
// an address: a cell he reached by a road that isn't the launcher's, as a
// window of its own he walked to or a portal he typed.
function shown(kept, shows) {
    return kept.filter(one => whole(one) && shows(one.address)).map(one => one.address);
}

// `kept` with the start `one` (`{ asked, token, key, words, folder, on }`)
// asked too; the same list for one out of shape. The oldest unshown go
// past UNSHOWN_AT_MOST, and so does a start that failed asked alike, from
// the same act with the same words for the same place: asked again its row
// would start it a third time.
function asked(kept, one) {
    const made = { asked: Number(one?.asked), token: String(one?.token ?? ""),
        key: String(one?.key ?? ""), words: String(one?.words ?? ""),
        folder: String(one?.folder ?? ""), on: String(one?.on ?? "") };
    if (!begun(made)) {
        return kept;
    }
    const alike = each => failed(each) && ["key", "words", "folder", "on"]
        .every(part => each[part] === made[part]);
    const quiet = kept.filter(each => begun(each) && !failed(each));
    const spent = quiet.slice(0, Math.max(0, quiet.length + 1 - UNSHOWN_AT_MOST));
    return kept.filter(each => !(spent.includes(each) || alike(each))).concat([made]);
}

// The start `kept` holds asked at `at`, or by the daemon's `token`, or null.
function startAt(kept, at) {
    return kept.find(one => begun(one) && one.asked === at) ?? null;
}
function startBy(kept, token) {
    return token === "" ? null : kept.find(one => begun(one) && one.token === token) ?? null;
}

// Which end a start that failed came to, by `how` (answered's).
function endOf(how) {
    if (how?.lost === true) {
        return "lost";
    }
    return how?.unanswered === true ? "unanswered" : "refused";
}

// `kept` once the start asked at `at` ended, `end` saying `how`
// (Sprouting.ended, or `{ lost: true }` for one whose session never came
// up) and what he was told of it, `said`, at `now`: started with a hold
// it's watched; started with none, or with nothing told, as one stepped
// back to pick a folder, it's kept no more; else it failed, saying `said`.
// The same list where it holds none.
function answered(kept, at, end, now) {
    const { how, said } = end;
    const one = startAt(kept, at);
    if (one === null) {
        return kept;
    }
    const rest = kept.filter(each => each !== one);
    const asking = { asked: one.asked, token: one.token, key: one.key, words: one.words,
        folder: one.folder, on: one.on };
    if (how?.started === true) {
        return how.held === "" ? rest : rest.concat([Object.assign(asking,
            { held: String(how.held), machine: String(how.machine ?? "") })]);
    }
    if (typeof said !== "string" || said === "") {
        return rest;
    }
    return rest.concat([Object.assign(asking, { failed: said, how: endOf(how), at: now })]);
}

// `kept` without the start asked at `at`: its cell stood, he started it
// again or he cleared it. The same list where it holds none.
function ended(kept, at) {
    return kept.some(one => begun(one) && one.asked === at)
        ? kept.filter(one => !(begun(one) && one.asked === at)) : kept;
}

// The openings a shell started again watches for the starts `kept` holds
// still coming up, each as Openings.watching makes one, from `now`: its
// keys -1, so it never takes the keys, and the time watched begun again,
// since the sessions aren't heard yet as a shell starts. None for a start
// among `watching`, the openings it watches already by their Returns.
function watched(kept, now, watching) {
    const coming = one => begun(one) && !failed(one) && typeof one.held === "string"
        && one.held !== "" && !watching.some(each => each.asked === one.asked);
    return kept.filter(coming).map(one => ({ key: one.key, held: one.held,
        machine: one.machine, since: now, asked: one.asked, keys: -1, words: one.words,
        on: one.on }));
}

// What For You holds of `kept`, the oldest first: each cell left and each
// start that failed, `{ key, at, one }`, `key` the row's own.
function held(kept) {
    return kept.filter(one => whole(one) || failed(one)).map(one => (whole(one)
        ? { key: `on:waiting:started:${one.address}`, at: one.at, one }
        : { key: `on:waiting:unstarted:${one.asked}`, at: one.at, one }));
}

// Which of Start New Work's words a start that failed says at its row's
// side, by the end it came to: refused where the file names none known.
function sideWord(one) {
    const words = { lost: "unstartedLost", unanswered: "unstartedUnanswered" };
    return Object.keys(words).includes(one?.how) ? words[one.how] : "unstartedRefused";
}

// What a start that failed says at its row's side: which end it came to, in
// `said`, Start New Work's words, then where Start Again starts it, since
// his Return there asks for the folder and the place kept: the folder by
// its last part, and the machine, or the cloud, where it isn't here.
function sideSaid(one, said) {
    const folder = String(one?.folder ?? "").replace(ENDS_ON_SLASHES, "").split("/").pop();
    return [String(said?.[sideWord(one)] ?? ""), folder, String(one?.on ?? "")]
        .filter(part => part !== "").join(" \u00b7 ");
}

// Whether Start Again forgets the start `one` as made before it asks, so his
// Return starts it rather than says when it was asked: not one that went
// unanswered, which may have started, so its first Return says when it was
// asked and the next starts it, as Start New Work's own does (StartSaid.js).
function forgets(one) {
    return one?.how !== "unanswered";
}

// What Start Again's row does once his Return there `did` what sprout says
// it did: whether it `leaves`, asked again or heard as one under way, and
// whether the foot `says` the act's own words for it, which no start told
// as it ended otherwise: a press must never do nothing he can see.
function again(did) {
    const leaves = did === "asked" || did === "heard";
    return { leaves, says: leaves || did === "again" };
}

// What the file `text` holds of them, `otherwise` where it says no list,
// and never one out of shape, as a file written by another program may hold.
function read(text, otherwise) {
    let said = null;
    try {
        said = JSON.parse(text);
    } catch (_unread) {
        said = null;
    }
    return Array.isArray(said) ? said.filter(one => whole(one) || begun(one)) : otherwise;
}

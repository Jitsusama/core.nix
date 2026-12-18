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
// once he'd moved on, told as a notice and held by For You until a key of
// his reads it: Return on its row, which goes to it, a Talk he sends it, a
// line he types in its own window (typedIn), or his d. The keys staying in
// its window read nothing; it then gains `there`, when he was at it, which
// its row says (wentTo). A row that goes with no key of his on it, as its
// cell is reached elsewhere or ends, says why in the journal (goneSaid).
// Where no card is drawn, as on his laptop, that notice was only
// counted and then kept in History, which offers no Go To, so the cell
// opened from Agents alone (a VM set as his machine, 2026-12-16). `far` is
// true for one on another machine, which a link down hides without ending.
//
// His words are kept only here, in the shell's own folder on the machine he
// typed them on, and only until the start stands or he clears it: a row
// that says what failed, and starts it again, has to say them. One whose end
// no shell hears is asked of the daemon and, kept there no more, ended as
// unanswered (unheard), so it has a row to clear it by; with no daemon to
// ask it has none, and goes as UNSHOWN_AT_MOST says.
//
// A switch hands the shell over to a new one loaded beside it, and both
// hold this file: each follows what the other wrote (StartsLeft.qml's
// followed), and the new one leaves the starts coming up to the old one
// until it's released, which is once the old one has ended (watches), so
// none is told twice however long the handover takes.
// Kept apart from the QML so Qt's own engine holds it (tests/starts-left.qml).
.pragma library

// The starts kept at most that For You doesn't show, the oldest let go
// first, as the daemon keeps its own (starts.rs): one whose end no shell
// ever hears would otherwise stay for good.
const UNSHOWN_AT_MOST = 20;

// The slashes a folder's path ends on, which its parts are read without.
const ENDS_ON_SLASHES = /\/+$/u;

// The most letters a folder is said by at a row's side whole from the
// deepest part that tells it apart; longer, the parts that tell it from
// nothing are left out.
const FOLDER_AT_MOST = 32;
const LEFT_OUT = "\u2026";

// Whether a shell watches the starts kept coming up, and ends those nobody
// will: one started alone does; one started held `beside` the shell it takes
// over from (QS_HELD names a file) only once it `serves` the launcher's
// socket, which a held shell does as it's released, after the old one has
// ended (shell-hands-over.sh). Timed instead, a handover that outlasted the
// time had two shells watching, and each told a start as it stood.
function watches(beside, serves) {
    return String(beside ?? "") === "" || serves === true;
}

// An address as two are compared, since a session answers to its own in
// either case (Sessions.qml's visit).
function capitals(address) {
    return String(address ?? "").toUpperCase();
}

// What `one`'s machine is called, `{ called }`, where the agents daemon's
// answer to its start said so (Openings.calledAs keeps it), and nothing
// where it didn't: kept beside `machine`, the whole name every match reads,
// so a start watched again and a cell left say the machine as Agents does.
function called(one) {
    return typeof one?.called === "string" && one.called !== "" ? { called: one.called } : {};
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
    const made = Object.assign({ address: String(one?.address ?? ""),
        title: String(one?.title ?? ""), machine: String(one?.machine ?? ""),
        at: Number(one?.at) }, called(one));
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

// `kept` with each cell left at `addresses` said been at, at `at`: the
// window with the keys showed it for a stay. That reads nothing, since
// what he did on purpose counts and what merely happened doesn't (the
// design of 2026-12-18), so it's held still and its row says he was
// there. The same list where it holds none of them.
function wentTo(kept, addresses, at) {
    const those = addresses.map(capitals);
    const there = one => whole(one) && those.includes(capitals(one.address));
    return kept.some(there)
        ? kept.map(one => (there(one) ? Object.assign({}, one, { there: at }) : one)) : kept;
}

// The road a visit told of the cell at `address` came by, which the telling
// doesn't say (Sessions.qml's visited names only whose it was): "row" while
// his Return on its own row goes to the cell at `returning` (StartsLeft.qml's
// goToLeft), a key of his on the row; else "reached", a key of his
// elsewhere than the row, as a Go To from another row or the talk line, a
// Talk, a Wake or an answer to what it asks.
function roadOf(address, returning) {
    const row = capitals(returning);
    return row !== "" && capitals(address) === row ? "row" : "reached";
}

// What the journal says of a row gone with no key of his on it, by the road
// it went, of the cell at `address`: the row named as the lines that count
// For You's rows name it, by its feed and its key (held). The count of
// what's to look at moved in the journal with no line saying why (the row
// that left his count unwritten, 18 December). "ended" is a cell whose
// session stands no more (standing), which no key of his took at all.
const WENT = {
    reached: address => "launcher: the row of a cell he left goes from For You, since a key "
        + `of his elsewhere than the row reached its cell: given:on:waiting:started:${address}`,
    ended: address => "launcher: the row of a cell he left goes from For You, since its "
        + `session has ended: given:on:waiting:started:${address}`
};

// What the journal says of each cell left that `kept` holds and `next` holds
// no more, the oldest first, gone by `road`: a sentence each for a road
// WENT names, and none for any other. "row", his Return or his d on the
// row, is a key of his on it, which the launcher says as it's pressed, and
// "typed", a line in the cell's own window, has a line of its own
// (StartsLeft.qml's typed). One left again at its address is held still.
function goneSaid(kept, next, road) {
    if (!Object.keys(WENT).includes(road)) {
        return [];
    }
    const stays = one => next.some(each => whole(each)
        && capitals(each.address) === capitals(one.address));
    return kept.filter(one => whole(one) && !stays(one)).map(one => WENT[road](one.address));
}

// When he last wrote in a session, in milliseconds, as its `presence` says
// it (`spoken_at`, a time as text, which its harness moves only as he
// writes), or null where it says none: a harness from before the key says
// no time, and a bare count could be any number.
function spokeAt(presence) {
    const said = presence?.spoken_at;
    const at = typeof said === "string" ? Date.parse(said) : Number.NaN;
    return Number.isFinite(at) ? at : null;
}

// The cells left in `kept` he has typed a line in since each was left,
// `spoke` saying when he last wrote at an address, or null: a line he
// types in a cell's own window reads its row, which the keys only staying
// there never does (Joel, 11 December: "i visit this, 20 times, and it
// doesn't go away"). The words he started it with came before it was
// left, so they read none.
function typedIn(kept, spoke) {
    return kept.filter(one => whole(one) && (spoke(one.address) ?? 0) > one.at)
        .map(one => one.address);
}

// What the cell left `one` says at its row's side once he's been at it and
// typed nothing: Start New Work's `leftThere` of `said`, `time` when he was
// there as For You says a moment; "" for one he hasn't been at.
function thereSaid(one, said, time) {
    return Number.isFinite(one?.there)
        ? String(said?.leftThere ?? "").replace("{time}", () => time) : "";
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
            { held: String(how.held), machine: String(how.machine ?? "") }, called(how))]);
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
    return kept.filter(coming).map(one => Object.assign({ key: one.key, held: one.held,
        machine: one.machine, since: now, asked: one.asked, keys: -1, words: one.words,
        on: one.on }, called(one)));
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

// A folder's parts, read without the slashes it ends on.
function partsOf(folder) {
    return String(folder ?? "").replace(ENDS_ON_SLASHES, "").split("/");
}

// `folder` as a row's side says it: by its last part, and by as many of the
// parts before it as tell it from each of `others`, the folders it could be
// taken for, that ends on the same: two checkouts of one name read alike by
// their last parts, and Start Again starts in one of them. Whole where
// another ends on all of it. Past FOLDER_AT_MOST letters it's cut to its
// last part and each part that tells it from one of them, an ellipsis
// where parts between are left out: every such part stays, since two
// told apart only by a part between would read alike again without it,
// and two folders compared with the same others keep the same parts
// below the one that tells them apart, so they never read alike.
function folderSaid(folder, others) {
    const parts = partsOf(folder);
    const ending = (of, deep) => of.slice(-deep).join("/");
    const depths = parts.map((_part, at) => at + 1);
    // How deep from its end each other is first told from it: all of it where never.
    const tells = others.map(partsOf).filter(each => each.join("/") !== parts.join("/"))
        .map(each => depths.find(deep => ending(each, deep) !== ending(parts, deep))
            ?? parts.length);
    const told = parts.slice(-Math.max(1, ...tells));
    if (told.join("/").length <= FOLDER_AT_MOST) {
        return told.join("/");
    }
    const cut = told.map((part, at) => (at === told.length - 1
        || tells.includes(told.length - at) ? part : LEFT_OUT));
    return cut.filter((part, at) => !(part === LEFT_OUT && cut[at - 1] === LEFT_OUT)).join("/");
}

// What a start that failed says at its row's side: which end it came to, in
// `said`, Start New Work's words, then where Start Again starts it, since
// his Return there asks for the folder and the place kept: the folder, told
// from `others` (folderSaid), and the machine, or the cloud, where it isn't
// here.
function sideSaid(one, said, others) {
    return [String(said?.[sideWord(one)] ?? ""), folderSaid(one?.folder, others ?? []),
        String(one?.on ?? "")].filter(part => part !== "").join(" \u00b7 ");
}

// The folders the starts `kept` holds were asked for, which one's folder
// could be taken for at a row's side.
function folders(kept) {
    return kept.filter(begun).map(one => one.folder);
}

// The tokens of the starts this shell hears the end of by a road of its own,
// which it never asks the daemon of as unheard: those it's `asking` Start
// New Work for by `tokens` (Agents' sproutTokens), those it's `checking`
// or putting to the daemon now (`put`), and those the daemon `served` it a
// record of, which ends each. Not one it has only named before: a record
// the daemon served and then let go untold, as it does a day on, leaves a
// start this shell would otherwise pass over for as long as it runs.
function endsHeard(tokens, checking, served, put) {
    return Object.keys(tokens).filter(token => tokens[token] === "asking")
        .concat(Object.keys(checking), served, Object.keys(put));
}

// The starts `kept` holds that no shell hears the end of: with no end and
// no hold to watch, none of `known`, the tokens this shell asked or was
// served, and asked `patience` before `now`, by when the shell that asked,
// if it's still up, has ended it here itself. Their asker went before any
// answer came, so only the daemon may still end one: `ask` is those to ask
// it of, and `next` how long until the soonest of the rest is, or null.
function unheard(kept, known, now, patience) {
    const quiet = kept.filter(one => begun(one) && !failed(one)
        && typeof one.held !== "string" && !known.includes(one.token));
    const waits = quiet.map(one => one.asked + patience - now);
    const yet = waits.filter(wait => wait > 0);
    return { ask: quiet.filter((_one, at) => waits[at] <= 0),
        next: yet.length > 0 ? Math.min(...yet) : null };
}

// Those of `put`, the starts unheard put to the daemon, to end as unanswered
// by its `answer` to sprout-kept, which names the tokens it still keeps:
// each it keeps no more, so no record of it is to come, that is still
// unheard in `kept` as it stands now. None with no answer, or a refusal.
function unkept(put, answer, kept, known) {
    const still = answer?.kept;
    if (!Array.isArray(still)) {
        return [];
    }
    const yet = unheard(kept, known, Infinity, 0).ask;
    return put.filter(one => !still.includes(one.token)
        && yet.some(each => each.asked === one.asked));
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

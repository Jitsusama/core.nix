// The names a session's ask is kept by once Joel cleared it out of For
// You with Agents (ForYouGone.js), and what makes a later ask the same
// one. An ask's name says its session, the kind of ask and since when
// it has stood. The since is no part of what makes it the same ask:
// pi's harness stamps a new one each time a session takes a turn and
// ends wanting him again, the same need in new words, so held to it the
// row he took out was back at every such turn (four times in 106
// minutes from one session, 2026-12-07). A session he cleared stays out
// through those, until he has been to it: from then its name is marked,
// and only the ask that stood as he was last there is the one he
// cleared, so what it asks after is one that wasn't. Apart from the
// view, so tests/for-you.qml holds it in Qt's own engine.
.pragma library

const WANT = "want:";
const VISITED = "visited ";
const CLEARED = "cleared ";
// How many parts of a want's name come before its since, which holds
// colons of its own.
const WANT_PARTS = 3;

// How long a session he cleared and was never seen at stays out through
// its re-raisings, in milliseconds, counted from his d: twelve hours. A
// fail-safe, not the rule: he may have answered it by a way the shell
// can't see (a stay too short, a tab among several, another machine),
// and nothing then marks it, so without an end what it asks would stay
// out for good. A standing need he cleared returns once a working day
// (Y2YBTS, 2026-12-07).
const OUT_FOR = 43_200_000;

// The name a session's ask is kept by: its address, the kind of ask and
// since when.
function wantNamed(address, kind, since) {
    return [`${WANT}${String(address).toUpperCase()}`, kind ?? "", since ?? ""].join(":");
}

// A name as it's kept once he cleared it at `at`, in milliseconds: an
// ask's says when, anything else's is itself, and so is an ask's where
// no time is said.
function clearedAt(name, at) {
    return name.startsWith(WANT) && typeof at === "number" ? `${CLEARED}${at} ${name}` : name;
}

// A kept name without the mark before it, and what the mark said: that
// he has been to its session since he cleared it (`visited`), or when
// he cleared it (`at`), null where it says neither.
function unmarked(name) {
    if (name.startsWith(VISITED)) {
        return { bare: name.slice(VISITED.length), visited: true, at: null };
    }
    if (!name.startsWith(CLEARED)) {
        return { bare: name, visited: false, at: null };
    }
    const rest = name.slice(CLEARED.length);
    const cut = rest.indexOf(" ");
    return { bare: rest.slice(cut + 1), visited: false, at: Number(rest.slice(0, cut)) };
}

// What a name says of a session's ask, or null where it's no such name:
// the session and kind it's the same ask by (`cell`), its `address`,
// `since` when, whether he has been to it since he took it out, and
// `at` when he took it out where the name says.
function wantOf(name) {
    const { bare, visited, at } = unmarked(name);
    if (!bare.startsWith(WANT)) {
        return null;
    }
    const parts = bare.split(":");
    const [, address] = parts;
    return {
        cell: parts.slice(0, WANT_PARTS).join(":"),
        address,
        since: parts.slice(WANT_PARTS).join(":"),
        visited,
        at
    };
}

// What a name is the same thing by: a session's ask its session and
// kind, anything else its whole name.
function cellOf(name) {
    return wantOf(name)?.cell ?? name;
}

// What says whether a name is among `names` by what it's the same thing
// by (cellOf).
function among(names) {
    const cells = Object.create(null);
    for (const one of names) {
        cells[cellOf(one)] = true;
    }
    return name => cells[cellOf(name)] === true;
}

// What says whether a name was among `then`, those a row held as he
// took it out, read once for every name asked of it: the same name, or
// a session's ask of the same kind raised within twelve hours of his d
// (of its own since, where the name says no d), until he has been to
// that session, and after that only the one that stood as he went. An
// ask that says no time is the same whenever.
function thereIn(then) {
    const plain = Object.create(null);
    const until = Object.create(null);
    for (const kept of then) {
        const was = wantOf(kept);
        if (was === null || was.visited) {
            plain[was === null ? kept : `${was.cell}:${was.since}`] = true;
        } else {
            until[was.cell] = (was.at ?? Date.parse(was.since)) + OUT_FOR;
        }
    }
    return name => {
        const now = plain[name] === true ? null : wantOf(name);
        return now === null ? plain[name] === true
            : now.cell in until && !(Date.parse(now.since) > until[now.cell]);
    };
}

// The names `then` once he has been to the session at `address`, the
// row holding `names` now: each ask of that session's among them is
// marked, with the since it stands by now, or its own where it asks
// nothing now. So going there never brings back the ask that stands as
// he goes, and the next it raises does. One marked already keeps its
// mark, or a second look would take in the ask raised since the first.
// `then` itself where it held nothing of that session's he hadn't been
// to.
function marked(then, address, names) {
    const cell = String(address).toUpperCase();
    const asking = Object.create(null);
    for (const name of names ?? []) {
        const now = wantOf(name);
        if (now !== null && now.address === cell) {
            asking[now.cell] = now.since;
        }
    }
    let moved = false;
    const next = then.map(kept => {
        const was = wantOf(kept);
        if (was === null || was.visited || was.address !== cell) {
            return kept;
        }
        moved = true;
        return `${VISITED}${was.cell}:${asking[was.cell] ?? was.since}`;
    });
    return moved ? next : then;
}

// Those of `names` that stood by `at`, in milliseconds: a session's ask
// raised after the keys left its window is none he saw there. A since
// that says no time stood always.
function stoodBy(names, at) {
    return names.filter(name => !(Date.parse(wantOf(name)?.since ?? "") > at));
}

// The addresses of the sessions whose asks are among `then` and that he
// hasn't been to since, for what watches where he goes to ask of those
// alone.
function unvisitedIn(then) {
    const cells = Object.create(null);
    for (const kept of then) {
        const was = wantOf(kept);
        if (was !== null && !was.visited) {
            cells[was.address] = true;
        }
    }
    return Object.keys(cells);
}

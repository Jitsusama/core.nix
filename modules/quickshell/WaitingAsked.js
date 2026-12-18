// What each to-do's row asked Joel to do as its last notice was given,
// for WaitingRises.js, which gives one he never answered a notice for
// each change of it: by key, { doing, changed, at }. `doing` is the
// text of what it asked then (WaitingWord.js's doingOf: its title, its
// steps, how it is known done; never its time or deadline). `changed`
// and `at` stand only where it has changed since, unanswered: which of
// those things, adding up, since he may have seen none of them, and
// when the last did. For You's row says them (launcher/NeedsYou.js)
// until he answers it or it leaves his list. It is written down beside
// when each notice was given (WaitingOnYou.qml), so what a row asked
// outlives a start of the shell. Every function here works on what a
// weighing has `said` so far (WaitingRises.js's weighed): `noticedAs`,
// this memory, and `asMoved`, whether this weighing has copied it.
.pragma library
.import "WaitingWord.js" as Word

// The memory after a weighing: of the keys remembered as said alone,
// and the same object where nothing moved.
function kept(said) {
    const stale = Object.keys(said.noticedAs).filter(key => said.noticed[key] === undefined);
    if (stale.length === 0) {
        return said.noticedAs;
    }
    const next = Object.assign({}, said.noticedAs);
    for (const key of stale) {
        delete next[key];
    }
    return next;
}

// Remembers what the row of `key` asked as `entry`, on a copy made at
// the first of a weighing to move, so what was given stays as it was.
function remembers(said, key, entry) {
    if (!said.asMoved) {
        said.noticedAs = Object.assign({}, said.noticedAs);
        said.asMoved = true;
    }
    said.noticedAs[key] = entry;
}

// Remembers what the row of `key` asks him to do as it stands, nothing
// changed since: of one newly risen, one raised anew, and one back
// under his word, whose return is weighed apart (WaitingWord.js's
// tended) and which he has answered since anything changed.
function asksNow(said, key, item) {
    const doing = Word.doingOf(item);
    const was = said.noticedAs[key];
    if (was?.doing !== doing || was.changed !== undefined) {
        remembers(said, key, { doing });
    }
}

// Which things the row of `key`, remembered and with no word of his on
// it, asks him to do otherwise than as its last notice was given, as
// it is weighed at `at`: none where it asks the same. They are added to
// those changed before, and what it asks now is remembered. One with
// nothing kept of what it asked, as one remembered before that was
// kept or one whose file can't be read, takes it as it stands and has
// none: a bell for every row standing at an update would be a bell for
// the update.
function changed(said, key, item, at) {
    const was = said.noticedAs[key];
    if (typeof was?.doing !== "string") {
        remembers(said, key, { doing: Word.doingOf(item) });
        return [];
    }
    const names = Word.doingOtherwise(was.doing, item);
    if (names.length > 0) {
        const before = was.changed ?? [];
        remembers(said, key, { doing: Word.doingOf(item),
            changed: before.concat(names.filter(name => !before.includes(name))), at });
    }
    return names;
}

// What is kept of the row of `old` goes to `key`, the row it was
// renamed to, which asks the same.
function renamed(said, old, key) {
    if (said.noticedAs[old] !== undefined) {
        remembers(said, key, said.noticedAs[old]);
    }
}

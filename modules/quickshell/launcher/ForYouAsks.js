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
// cleared, so what it asks after is one that wasn't. Anything else he
// took out is the same thing while it says what it did: its name ends
// with a stamp of that (named, below), since a row he takes out stays
// gone until the thing itself changes in a way that matters (Joel,
// 2026-12-06), and one rewritten under its id while never absent kept
// its name, so it stayed out whatever it then said. Apart from the
// view, so tests/for-you.qml holds it in Qt's own engine.
.pragma library

// How much of a digest a stamp keeps: twelve hex digits tell any two
// sayings of one thing apart.
const STAMP_LENGTH = 12;
const STAMPED = / ~[0-9a-f]{12}$/u;

// A session's ask shown as a look is named by that ask (LookWants.js),
// never stamped: a session's words change at every turn it takes.
const WANT_LOOK = "want:";

// Each thing's stamp, kept under its name beside the record it was made
// of: For You's items are named again as often as a session moves, far
// oftener than a thing is said anew, and whoever holds a thing gives a
// new record once it changes. The last two records are kept, since a
// to-do is named from the one For You weighs and from the one its
// source lists, turn about. Making one takes 55 microseconds in Qt's
// engine on a build machine, and fifty are named at a time. A plain
// table, emptied once it keeps this many, and never a WeakMap keyed by
// the record: Qt 6.12's engine falls over once such a key is collected
// (modules/slack/SlackReadThere.js says how that was found).
const STAMPS_KEPT = 2000;
const stamps = new Map();

function stampOf(name, thing, said) {
    const had = stamps.get(name);
    if (had !== undefined && had.of === thing) {
        return had.stamp;
    }
    if (had !== undefined && had.before?.of === thing) {
        return had.before.stamp;
    }
    if (stamps.size >= STAMPS_KEPT) {
        stamps.clear();
    }
    const stamp = Qt.md5(said(thing)).slice(0, STAMP_LENGTH);
    const before = had === undefined ? null : { of: had.of, stamp: had.stamp };
    stamps.set(name, { of: thing, stamp, before });
    return stamp;
}

// `name` with the stamp of `thing`, which `said` gives the words of: a
// to-do's what it says to him (Waiting.js's said, as one he put off comes
// back by). A row another source gives keeps its key alone, that source
// saying what matters of it (forYou.says).
function named(name, thing, said) {
    return `${name} ~${stampOf(name, thing, said)}`;
}

// What a look says that matters: its words, what it asks back, what
// follows each answer and doing nothing, and what it points at, since
// pointing at the same thing again keeps its id and its time. Whether it
// was opened or answered, and when, are no part of it, or opening one
// would be a change.
function lookSaid(look) {
    return JSON.stringify([look.kind ?? null, look.target ?? null, look.title ?? null,
        look.why ?? null, look.ask ?? null, look.choices ?? null, look.happened ?? null,
        look.matters ?? null, look.act ?? null, look.wants ?? null, look.ifNothing ?? null]);
}

// The name a look is kept by.
function lookNamed(look) {
    const name = `look:${look.id}`;
    return String(look.id).startsWith(WANT_LOOK) ? name : named(name, look, lookSaid);
}

// When a notice came and was last raised, as one of Lately's is the same
// notice by (ForYouGone.js's noticeNamed).
function noticeSaid(notice) {
    return `${notice.at ?? ""} ${notice.raisedAt ?? ""}`;
}

// The name a session's notice is kept by.
function noticeNamed(notice) {
    return named(`notice:${notice.id}`, notice, noticeSaid);
}

// A name without its stamp: what names the thing whatever it says, as a
// name kept before names were stamped does, and a link to a look.
function unstamped(name) {
    return String(name).replace(STAMPED, "");
}

function isStamped(name) {
    return STAMPED.test(String(name));
}

// The kept names `then` with each one kept before names were stamped
// given the stamp its thing has now, `listed` the names a whole read of
// its source lists: from then a change to it is one. Until then such a
// name stands for its thing whatever it says (thereIn), as it did. The
// same list where none is to stamp.
function restamped(then, listed) {
    const now = Object.create(null);
    for (const name of listed) {
        if (isStamped(name)) {
            now[unstamped(name)] = name;
        }
    }
    const next = then.map(kept => (!isStamped(kept) && kept in now ? now[kept] : kept));
    return next.some((kept, at) => kept !== then[at]) ? next : then;
}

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
// out for good. A need he cleared and it keeps raising returns once a
// working day (Y2YBTS, 2026-12-07). The end is judged by when an ask
// was raised, never by the clock, so nothing comes back to For You with
// no turn of its session behind it: one raised inside the twelve hours
// and left standing stays out until he goes there.
const OUT_FOR = 43_200_000;

// The name a session's ask is kept by: its address, the kind of ask and
// since when.
function wantNamed(address, kind, since) {
    return [`${WANT}${String(address).toUpperCase()}`, kind ?? "", since ?? ""].join(":");
}

// The most letters a change is named in, as the node holds one (the agents
// daemon's wants/bid.rs).
const BID_CHANGE_MOST = 300;

// The mark of a showing, as the node keeps one: sixty-four lower-case hex
// letters (the daemon's wants/bid.rs).
const BID_SHOWING = /^[0-9a-f]{64}$/;

// Where Unicode's control characters lie (its Cc): none past the first's
// end, and all between the second's two ends.
const CONTROLS_END = 0x1f;
const CONTROLS_AGAIN = 0x7f;
const CONTROLS_AGAIN_END = 0x9f;

// Whether a letter is a control character, as the daemon's `is_control`.
function controls(letter) {
    const at = letter.codePointAt(0);
    return at <= CONTROLS_END || (at >= CONTROLS_AGAIN && at <= CONTROLS_AGAIN_END);
}

// What picking a choice bids of a post in his name on a change, as the
// agents daemon reads one (wants/bid.rs's served), which asks the node to
// keep it before his answer goes: its change and whether the post goes or
// doesn't, with the mark of the showing its row shows where it names one,
// which his answer says back so his pick is held to the showing he read.
// Null where the choice bids nothing, and false where it says a bid that
// can't be read, a showing said in any shape but a mark's among them,
// whose pick the daemon refuses. `choice` is the daemon's or a want's own,
// a session's writing either way.
function bidOf(choice) {
    const bid = choice?.bid;
    if (bid === undefined || bid === null) {
        return null;
    }
    const change = typeof bid.change === "string" ? bid.change : "";
    const letters = [...change];
    const whole = change === change.trim() && letters.length >= 1
        && letters.length <= BID_CHANGE_MOST && !letters.some(controls);
    const shown = bid.showing === undefined
        || (typeof bid.showing === "string" && BID_SHOWING.test(bid.showing));
    return whole && shown && (bid.mode === "post" || bid.mode === "decline")
        ? Object.assign({ change, mode: bid.mode },
            bid.showing === undefined ? {} : { showing: bid.showing })
        : false;
}

// A choice as its row says it. One that bids is said wholly in the
// launcher's words (`said`, on:waiting's): whether it posts or declines as
// its label, the change at its `side`, and what picking it does as what
// follows it (`follows`, and `description`, as the daemon names that). A
// session writes a choice's label and what follows it, and could word a
// post as a no, so none of its words stand on a row whose pick is his say
// on a post in his name (the security desk, 2026-12-16). Any other choice,
// one whose bid can't be read among them, is itself.
function bidWorded(choice, said) {
    const bid = bidOf(choice);
    if (bid === null || bid === false) {
        return choice;
    }
    const posts = bid.mode === "post";
    const follows = String((posts ? said?.bidPosts : said?.bidDeclines) ?? "")
        .replace("{change}", () => bid.change);
    return Object.assign({}, choice, {
        label: String((posts ? said?.bidPost : said?.bidDecline) ?? ""),
        side: bid.change,
        follows,
        description: follows
    });
}

// Since when an ask has waited on him: when it was first asked where its
// session says it asks the same thing again (the harness's `firstSince`,
// on a question or an approval alone and a time earlier than this asking's
// start, as the agents daemon serves it), else its start. For You weighs and ages an ask
// by this, so one he left an hour isn't a minute old for being said again;
// its name is of its start still (wantNamed), which an answer finds it by.
// `kind` is the ask's, `one` the want or the daemon's record of it: a
// session heard is read from its presence, another program's writing, so
// what the daemon drops is dropped here too.
function waitedSince(kind, one) {
    const first = typeof one?.firstSince === "string" ? Date.parse(one.firstSince) : NaN;
    const saidAgain = kind === "question" || kind === "approval";
    const earlier = saidAgain && first < Date.parse(String(one?.since ?? ""));
    return (earlier ? one.firstSince : one?.since) || null;
}

// Those of the things a session asks him beside what it leads with (`things`,
// Sessions.qml's, each one the agents daemon serves in its want record's
// `also`, marked `beside`) that For You lists as rows of their own: every
// one but a thing that lays a look its session lists among its looks, which
// stands there as that look's row already (LookStands.js), but one whose
// look stands among his looks as its want is read (`laid`, that want;
// LookWants.js by ledByLook), and but the one
// its presence now leads with, which is its first's row, as it is for the
// moment the daemon's record trails the presence; one its presence lists as
// standing no more is no row for that moment either, or a look just read
// came back as a row giving its answer. A look is told by the
// want it came in, as the session's `presence` lists everything standing
// (`wanting`), found by its kind and since when, and by its target among
// `presence.looks`: one its session lists nowhere there has no look's row,
// so it keeps this one, with none of the answers served of it: its row
// opens nothing, and an answer given there would say he saw what he was
// never shown. A session that asked a question while a look of its own
// stood first rang for the question and listed it nowhere, and so did one
// whose first ask he had put off (Y2YBTS's council on the bell,
// 2026-12-12).
function beside(things, presence, laid) {
    const standing = Array.isArray(presence?.wanting) ? presence.wanting : [];
    const looks = one => standing.filter(want => sameAsk(want, one) && lookOf(want) !== null);
    const lays = one => looks(one).some(want => lookListed(want, presence));
    const lists = one => !Array.isArray(presence?.wanting)
        || standing.some(want => sameAsk(want, one));
    return (Array.isArray(things) ? things : [])
        .filter(one => one?.beside === true && String(one.known ?? "") !== ""
            && !sameAsk(presence?.wants, one) && !lays(one) && lists(one)
            && !(laid && sameAsk(laid, one)))
        .map(one => (looks(one).length > 0 ? Object.assign({}, one, { answers: null }) : one));
}

// Whether a presence's want and a thing the daemon serves are one ask: of
// one kind, since one instant.
function sameAsk(want, one) {
    return String(want?.kind ?? "") === String(one.wants ?? "")
        && String(want?.since ?? "") === String(one.since ?? "");
}

// A session as the look it raised beside what it leads with would have it:
// led by that look's want, the approval standing in its presence that it
// doesn't lead with, and saying so (`besides`); null where none stands.
// LookWants.js reads a look from what a session leads with, so a look
// raised while a question stood was read by nothing: it rings for nothing,
// and stood in no list (a session's look, 2026-12-12).
function ledByLook(session) {
    const presence = session?.presence;
    const standing = Array.isArray(presence?.wanting) ? presence.wanting : [];
    const laid = presence?.wants?.kind === "approval" ? undefined
        : standing.find(want => want?.kind === "approval");
    return laid === undefined ? null
        : Object.assign({}, session,
            { besides: true, presence: Object.assign({}, presence, { wants: laid }) });
}

// The look a want lays, or null where it lays none.
function lookOf(want) {
    const look = want?.ask?.look;
    return typeof look === "object" && look !== null ? look : null;
}

// Whether a want lays a look that its session's presence lists among its
// looks, by the look's target.
function lookListed(want, presence) {
    const look = lookOf(want);
    return look !== null && (Array.isArray(presence?.looks) ? presence.looks : [])
        .some(listed => String(listed?.target ?? "") === String(look.target ?? ""));
}

// The thing an answer naming `want` is to, among what a session asks as the
// agents daemon serves it (`record`, its want record): one beside its first
// (`also`) where that one's answers say that want, else its first, as the
// daemon finds what an answer is for (wants.rs's offered). His answer is
// held to what that thing asks: held to the first's, one given on a row
// beside it was refused as asking something else than he was shown.
function answersTo(record, want) {
    const also = Array.isArray(record?.also) ? record.also : [];
    return also.find(one => typeof want === "string" && one?.answers?.want === want)
        ?? record ?? null;
}

// What his answer, drawn as `drawn` (TalkAnswers.js's asked, or a row's), is
// held to, of what its session asks as the daemon serves it (`record`): the
// want it names, what the thing so named says now (`asksNow`, by `asksOf`,
// TalkAnswers.js's, handed in since this file imports nothing), what it was
// drawn saying, and where it says none, what that thing says now.
function heldTo(record, drawn, asksOf) {
    const asksNow = asksOf(answersTo(record, drawn?.want));
    return { want: drawn?.want, says: drawn?.says ?? asksNow, drawn, asksNow };
}

// The machine the session of a want lives on, where this machine only hears of that
// session, as its want's record says it (`record`, the agents daemon's; its
// wants/relayed.rs), else "": such a session takes nothing said from here but a pick of a
// choice it shows, so its row gives no way to say anything else to it (Now.qml's wantRow).
function livesOn(record) {
    const on = record?.relayedFrom;
    return typeof on === "string" ? on : "";
}

// The key such a row stands under: its session's, then the kind of ask and
// since when, as a look's id says its want, so two from one session never
// share one and neither shares the first's.
function besideKey(address, one) {
    return `on:waiting:want:${address}:${one.wants ?? ""}@${one.since ?? ""}`;
}

// A name as it's kept once he cleared it at `at`, in milliseconds: an
// ask's says when, anything else's is itself, and so is an ask's where
// no time is said.
function clearedAt(name, at) {
    return name.startsWith(WANT) && Number.isFinite(at) ? `${CLEARED}${at} ${name}` : name;
}

// A kept name without the mark before it, and what the mark said: that
// he has been to its session since he cleared it (`visited`), or when
// he cleared it (`at`), null where it says neither or no time.
function unmarked(name) {
    if (name.startsWith(VISITED)) {
        return { bare: name.slice(VISITED.length), visited: true, at: null };
    }
    if (!name.startsWith(CLEARED)) {
        return { bare: name, visited: false, at: null };
    }
    const rest = name.slice(CLEARED.length);
    const cut = rest.indexOf(" ");
    const at = Number(rest.slice(0, Math.max(cut, 0)) || Number.NaN);
    return { bare: rest.slice(cut + 1), visited: false, at: Number.isFinite(at) ? at : null };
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
// kind, anything else its name without the stamp of what it says, so
// one thing said anew takes the place of what was kept of it.
function cellOf(name) {
    return wantOf(name)?.cell ?? unstamped(name);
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

// When a kept ask he hasn't been to stops standing for what its session
// raises, in milliseconds: twelve hours from his d, or from its own
// since where the name says no d.
function endOf(was) {
    return (was.at ?? Date.parse(was.since)) + OUT_FOR;
}

// What says whether a name was among `then`, those a row held as he
// took it out, read once for every name asked of it: the same name, or
// a session's ask of the same kind raised within twelve hours of his d
// (of its own since, where the name says no d), until he has been to
// that session, and after that only the one that stood as he went. An
// ask that says no time is the same whenever. The very ask he cleared
// is there whatever time it says, or a since far ahead, a session's to
// write, would be one he could never clear. Anything else is the same
// by its whole name, the stamp of what it says with it, and a name kept
// before names were stamped stands for its thing whatever it says.
function thereIn(then) {
    const plain = Object.create(null);
    const until = Object.create(null);
    for (const kept of then) {
        const was = wantOf(kept);
        plain[was === null ? kept : `${was.cell}:${was.since}`] = true;
        if (was !== null && !was.visited) {
            until[was.cell] = endOf(was);
        }
    }
    return name => {
        const now = plain[name] === true ? null : wantOf(name);
        if (now === null) {
            return plain[name] === true || plain[unstamped(name)] === true;
        }
        return now.cell in until && !(Date.parse(now.since) > until[now.cell]);
    };
}

// The names `then` once he has been to the session at `address`, the
// row holding `names` now: each ask of that session's among them is
// marked, with the since it stands by now, or its own where it asks
// nothing now. So going there never brings back the ask that stands as
// he goes, and the next it raises does. One marked already keeps its
// mark, or a second look would take in the ask raised since the first.
// One whose twelve hours the standing ask was raised after keeps its own
// since too: that ask is back, one he never cleared, and being there
// mustn't take it out. `then` itself where it held nothing of that
// session's he hadn't been to.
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
        const stands = asking[was.cell] ?? was.since;
        return `${VISITED}${was.cell}:${Date.parse(stands) > endOf(was) ? was.since : stands}`;
    });
    return moved ? next : then;
}

// Whether `after` holds an ask of the session at `address` he hasn't
// been to that `before` didn't, the two what a row kept before a d and
// after it: whether that d cleared an ask of that session's. Asked by
// the name as kept, so an ask taking the place of an older one of the
// same session's is one that d cleared.
function clearedOf(before, after, address) {
    const cell = String(address).toUpperCase();
    return after.some(kept => {
        const was = wantOf(kept);
        return was?.visited === false && was.address === cell && !before.includes(kept);
    });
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

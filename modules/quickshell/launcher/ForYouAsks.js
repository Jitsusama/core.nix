// The names the things of For You are kept by once Joel took one out
// with the row that held it (ForYouGone.js), and what makes a later
// thing the same one. A session's ask is named by its session, the kind
// of ask and since when it has stood, and is kept out by no row: he
// clears one on its own row, and the record of asks cleared says what
// makes a later ask the same (WantsLeft.js, WantsCleared.js), which
// neither his being at its session nor the clock does. Anything else he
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

// What says whether a name is among `names` as the same thing: by its
// name without the stamp of what it says, so one thing said anew takes
// the place of what was kept of it.
function among(names) {
    const cells = Object.create(null);
    for (const one of names) {
        cells[unstamped(one)] = true;
    }
    return name => cells[unstamped(name)] === true;
}

// What says whether a name was among `then`, those a row held as he
// took it out, read once for every name asked of it: the same by its
// whole name, the stamp of what it says with it, and a name kept before
// names were stamped stands for its thing whatever it says.
function thereIn(then) {
    const plain = Object.create(null);
    for (const kept of then) {
        plain[kept] = true;
    }
    return name => plain[name] === true || plain[unstamped(name)] === true;
}

// When his keys back in use say him back over a mark that he is away
// (MarkedAway.qml's `keyed`), worked out here, where a case reaches it
// (tests/away-keys.qml). It stood in AwayMark.js until that file had
// room for no more.
.pragma library

const MINUTE = 60000;

// How long his keys must have been back in use to say him back: ten
// minutes, the stillness' own measure (Stillness.js), so a stray key
// or two close together never do it.
const IN_USE = 10 * MINUTE;

// In how many minutes a key must have been heard: five. "Here since"
// ten minutes old is met by one touch after a stillness, one more
// inside ten minutes of it and one past the tenth, the pointer
// counting as a key, so a mouse nudged three times in a night would
// have taken the mark off and let every bell ring until morning
// (HBZALA, 2026-12-13). Hands at the keys give five minutes with a
// key in them; a nudge or two don't. Five stray touches, each within
// two minutes of the next, still do it.
const KEYED = 5;

// How many minutes a tally keeps: the ten up to the one last heard.
const AMONG = 10;

// How near each of the five must lie to the next: within two minutes.
// Counted over all the minutes since his keys came back, six touches
// nine minutes apart gave five, and so did five minutes of his own
// keys and one stray touch ten minutes after he left (a council,
// 2026-12-13). Counted among the last ten, the key that asks was
// itself one of the five, so one stray touch in the tenth minute
// still did it; and asked for one more key in the two minutes before
// the newest, two touches a minute or two apart did, five minutes
// after three of his own (two councils, 2026-12-14). Hands at the
// keys are heard minute on minute, or every other; touches after he
// left stand apart from his own. A touch within two minutes of his
// last key, after four minutes of them that follow one another, is
// taken for his.
const NEAR = 2;
const UNHEARD = { since: 0, keyed: [] };

// The tally of his keys once one more is heard at `at`: the coming back
// it counts (`since`, as `back` reads it of `still`) and the minutes a
// key came in (`keyed`, each a count of minutes of his keys' own
// reading, MarkedAway.qml's `read`), those of
// the ten up to this one, none older and none after it, so a key is
// counted once for the minute it comes in, however many come. A
// minute after this one is one a clock set back under a second left,
// which `stepped` lets by: kept, it counted again with no key once
// the clock reached it (a council, 2026-12-14), so such a step
// forgets the one minute and replays none. `before` is the tally
// until now, and one of another coming back starts anew. A key while his keys are said still, with a coming
// back that bears no time, as a shell holds until it has read what
// the one before it kept, or at a time that is none counts for no
// coming back.
function heard(before, still, at) {
    const since = still?.word === "here" ? still.since : 0;
    if (![since, at].every(Number.isFinite) || since <= 0) {
        return UNHEARD;
    }
    const minute = Math.floor(at / MINUTE);
    const kept = before?.since === since && Array.isArray(before.keyed) ? before.keyed : [];
    if (kept.includes(minute) && kept.every(one => one <= minute)) {
        return before;
    }
    const among = kept.filter(one => one > minute - AMONG && one < minute);
    return { since, keyed: among.concat([minute]) };
}

// How far the clock was set back between two readings of it, each the
// clock's own time (`wall`) beside the shell's steady one (`steady`,
// KeyTimes' now, which no setting of the clock moves): what the
// steady time ran on by that the clock's did not, and 0 with no
// reading before, with a time that is none, or under a second. The
// two are read one after the other and may be a few milliseconds
// apart, which summed at every key would wander; a step under a
// second is left to `heard`, which forgets a minute by it at most.
// A clock set on, and a sleep, which the steady time doesn't run
// through, read as time gone by, as his keys always took them. So a
// clock set back while the machine slept is seen only by as far as
// it went back further than the sleep was long.
//
// His keys are read at the clock's time with every such step added
// back (MarkedAway.qml's `read`), so the time they are read at never
// goes back by one. Read at the clock's own, a clock set back left
// the minutes kept reading nearer than they were: nine minutes of
// his keys, the clock set back five, and one touch minutes after he
// left followed them as the next minute. The tally was dropped for
// that at any step back, by however little, with a line in the
// journal, and a time left to ask again at was left anew, each with
// rules of its own that three councils found wrong in turn
// (2026-12-14).
const STEP = 1000;
function stepped(last, now) {
    const times = [last?.wall, last?.steady, now?.wall, now?.steady];
    if (!times.every(Number.isFinite)) {
        return 0;
    }
    const behind = now.steady - last.steady - (now.wall - last.wall);
    return behind >= STEP ? behind : 0;
}

// What is kept of a time the clock gave (`stamp`, a coming back's or
// a mark's) as his keys first read it: the time, and how far the
// clock had been set back by then in all (`behind`). Kept as it was
// (`seen`) while the time is the same one, so a step that comes
// after moves the reading of his keys and never the time.
function sighted(seen, stamp, behind) {
    return seen?.stamp === stamp ? seen : { stamp, behind };
}

// A time so kept (`seen`) as his keys read it: with the steps before
// its sighting added, as their own reading has them. Read bare, a
// coming back first seen an hour's step after the shell started read
// an hour old to keys read an hour on, and a mark said after a step,
// by keys in use since before it, read as said before they came. A
// time that is none, or 0 for no time, stays as it is.
function slid(seen) {
    const real = Number.isFinite(seen?.stamp) && seen.stamp > 0;
    return real ? seen.stamp + seen.behind : seen?.stamp ?? 0;
}

// What the shell keeps of his keys (`still`) with the coming back's
// time as his keys read it (`since`, `slid` of it).
function came(still, since) {
    return still?.word === "here" ? Object.assign({}, still, { since }) : still;
}

// The coming back that stands over a mark said at `marked`, and 0
// where none does: the one his keys are here since (`still`), where
// that is after the mark. A press the door answered is its word for
// this one (`answered`).
function standing(still, marked) {
    const since = still?.word === "here" ? still.since : 0;
    const after = [since, marked].every(Number.isFinite) && marked > 0 && since > marked;
    return after ? since : 0;
}

// The coming back his keys could say him back by over a mark said at
// `marked`, and 0 where none is: the one that stands after the mark
// (`standing`), and a shell's own start that found no line kept
// (`stillFrom` 0, Stillness.js's `started`) only where it came ten
// minutes or more after the mark, as `back` says why.
function begun(still, marked) {
    const since = standing(still, marked);
    const unseen = !(still?.stillFrom > 0) && since - marked < IN_USE;
    return unseen ? 0 : since;
}

// Whether the tally is hands at the keys at `now`: the five newest
// minutes it holds a key in, none after this one, follow one another,
// each within two of the next, and the newest is this minute or the
// one before, since a tick counts the minute a second ago stood in
// (`counts`). Five that follow so lie within nine minutes, so the
// ten a tally keeps hold them all.
function hands(tally, now) {
    const minute = Math.floor(now / MINUTE);
    const newest = tally.keyed.filter(one => one <= minute)
        .sort((one, other) => other - one).slice(0, KEYED);
    return newest.length === KEYED && newest[0] >= minute - 1
        && newest.every((one, at) => at === 0 || newest[at - 1] - one <= NEAR);
}

// The time a key is counted at, heard at `now`, and 0 where none is.
// A key come counts for its own minute. A tick (`ticked`) finds keys
// in use with no second's rest, which is a key in the last second, so
// it counts the minute a second ago stood in, and only for keys in
// use since then or before (`from`, since when they have been):
// counted for the tick's own minute, one touch in a minute's last
// second was two of the five (a council, 2026-12-13).
function counts(ticked, from, now) {
    if (ticked !== true) {
        return now;
    }
    return from <= now - 1000 ? now - 1000 : 0;
}

// Whether his keys, back in use since `since` (`back`'s answer, 0
// where they don't say him back), ask the door at `now`: once for each
// coming back, `asked` being the one last asked for, and again for
// the same one only from the time a door that answered nothing of its
// own left it to (`again`, none while 0).
function asks(since, asked, again, now) {
    if (since === 0) {
        return false;
    }
    return since !== asked || (again > 0 && now >= again);
}

// The time a reading of his keys is weighed at against the time they
// were left to (`asks`): a key's as it comes (`now`), and a tick's
// (`ticked`) at the clock's minute (`clockAt`) where that is the
// later. Quickshell's clock may fire its timer up to half a second
// early and says the minute it was set for all the same
// (../launcher/Now.qml), and his keys are left to a minute's very
// start (`leftTo`), so a tick handled a moment before its minute
// read short of it and asked a tick late (a council, 2026-12-14). A
// clock with no time to give leaves the tick as it was handled.
function weighed(ticked, clockAt, now) {
    return ticked === true && Number.isFinite(clockAt) ? Math.max(clockAt, now) : now;
}

// The door's words for his keys' ask over a mark said at `marked`: a
// press's own (`words`), then the time of the mark his keys were read
// over, which the door takes no later mark off by (../say-back.sh).
// Asked as a press asks, a mark said as he left came off by keys back
// before it, where the node hadn't yet told the shell of it (a
// council, 2026-12-14).
function over(words, marked) {
    return words.concat(["--marked", String(Math.floor(marked))]);
}

// Whether what his keys' ask became (AwayMark.js's pressed) lets the
// same coming back ask again: a door that was gone, a program that
// failed. Any answer of the door's own is its word for that coming
// back, nobody at the keys among them: the door's keeper says to ask
// that again only at his press (AwayMark.js's KINDS). So is the
// door's word that it was asked wrongly (`wrongly`), a fault of ours
// that the same ask a minute on doesn't mend: read as a program that
// failed, it was asked again for as long as he typed (a council,
// 2026-12-14).
function retries(became) {
    return became.doorless === true || (became.kind === "fault" && became.wrongly !== true);
}

// Whether what a press became is an answer of the door's own: the
// mark taken off, or a refusal it said. Such a press is the door's
// word for the coming back that stands (`standing`), his keys' too,
// whether they had asked for it or not. One that found no door and a
// program that failed are none, and neither is the door asked
// wrongly: a press isn't the ask his keys make, which bears the
// mark's time, so one asked wrongly says nothing of what theirs
// would be told. Read by `retries`, which is of his keys' own ask,
// that press ended a retry the words beside it said it left (a
// council, 2026-12-14).
function answered(became) {
    return became.doorless !== true && became.kind !== "fault";
}

// What the journal says beside the exit of an ask of his keys that
// say-back made bare, and nothing where it made none so: a door from
// before it took a mark's time is asked as a press asks, the mark
// coming off unweighed, and the journal's line for that read as a
// weighed ask's (a council, 2026-12-14). say-back says it did on
// stderr (`err`) in a line under its name (../say-back.sh), known by
// how it opens (BARE; tests/say-back-marks-first.sh reads the pattern
// from this file and holds it to the line a run wrote, so it stays on
// the one line and between its slashes).
const BARE = /^say-back:\s+this door takes no mark's time\b/;
const BARELY = "the door takes no mark's time, so it was asked as a press asks";
function bare(err) {
    return String(err ?? "").split("\n").some(one => BARE.test(one.trim())) ? BARELY : "";
}

// From when the same coming back may ask again, its ask having ended
// at `ended`, the `tries`th in a row to end so: a minute on from the
// minute's start nearest its end, then two, four, and so on to an
// hour at most. With a minute between each, a door broken for good
// was started, and the journal told so, at every minute he typed (a
// council, 2026-12-14). It runs from a minute's start so that the
// tick after a tick's ask asks again however soon in its minute it
// is handled: run from the ask to the millisecond, that tick asked
// only where it was handled no sooner than the last, and run from
// the ask at all, a door slower to fail than it was left was asked
// again the moment it ended (a council, 2026-12-14). And from the
// nearest, so a first failure is left half a minute at the least
// and a minute and a half at the most: run from the start of the
// minute it ended in, a door that failed in a minute's last second
// was asked again by the next key, and an ask a tick made a moment
// before its minute was left to the very minute it asked for (a
// later council, that day).
const AGAIN_AT_MOST = 60 * MINUTE;
function leftTo(ended, tries) {
    const doubled = MINUTE * 2 ** (Math.max(tries, 1) - 1);
    return Math.round(ended / MINUTE) * MINUTE + Math.min(AGAIN_AT_MOST, doubled);
}

// How many asks in a row ended so (`tries`) as his keys, back in use
// since `since`, ask again: counted on for the coming back last asked
// for (`asked`), and from none for another, whose first failure is
// left a minute from a minute's start as any first is.
function tried(tries, since, asked) {
    return since === asked ? tries : 0;
}

// Since when his keys have been back in use, where at `now` that says
// him back over a mark said at `marked`, and 0 where it doesn't. `still`
// is what the shell keeps of his keys (Stillness.js): "here" with
// `since`, his first key after ten minutes or more with none, for as
// long as no such stillness has come again, and `tally` is that of the
// keys heard since (`heard`). So `since` after the mark, and ten
// minutes or more ago, with hands at the keys now (`hands`), is keys
// in use that long with no ten minutes' rest among them,
// which began once he had said he's away and then left them: he is back
// (Joel, 2026-12-11: "we need to have logic to auto-discover when i am
// back, and it can't be tied simply to agentic use"). Keys in use from
// before the mark, or from as it was said, say nothing: saying he's
// away and typing on is no coming back. Neither does a mark with no
// time, since nothing tells whether his keys came back before it or
// after, nor a coming back that bears none, nor a tally of another
// coming back or of none.
//
// A shell that found no line kept says him here from its own start,
// with no stillness beside it (`stillFrom` 0, Stillness.js's
// `started`): it has seen none, and can't tell whether he left his
// keys. That start is taken as a coming back only where it came ten
// minutes or more after the mark, as a machine started in the morning
// under last night's mark does. One sooner says nothing: a mark said,
// the machine started again five minutes on and ten more minutes of
// finishing up took the mark off as he left, every bell live (a
// council, 2026-12-14). A start ten minutes or more after the mark
// with his keys in use throughout, as a login anew gives, is still
// taken for a coming back: nothing kept tells otherwise.
//
// Keys a program types are taken for his: nothing here tells the two
// apart. All that it rests on is the compositor's own word of a key
// (Still.qml's monitors). On niri a virtual pointer and keys typed
// through Wayland's protocols were each seen to leave that idle
// (docs/testing.md, tests/desktop/desktop.nix), which is narrower
// than any program: one that makes an input device of the kernel's,
// as uinput gives, is heard as he is.
function back(still, tally, marked, now) {
    const since = begun(still, marked);
    if (since === 0 || !Number.isFinite(now)) {
        return 0;
    }
    if (tally?.since !== since || !Array.isArray(tally.keyed) || !hands(tally, now)) {
        return 0;
    }
    return now - since >= IN_USE ? since : 0;
}

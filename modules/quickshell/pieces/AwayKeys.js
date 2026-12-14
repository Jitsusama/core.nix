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
// key came in (`keyed`, each a count of minutes since 1970), those of
// the ten up to this one, none older and none after it, so a key is
// counted once for the minute it comes in, however many come. A
// minute after this one is one a clock since set back left: kept, it
// counted again with no key once the clock reached it (a council,
// 2026-12-14), so a clock set back forgets minutes and replays none.
// `before` is the tally until now, and one of another coming back
// starts anew. A key while his keys are said still, with a coming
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

// The tally as it stands once the clock reads `now`, having last been
// read at `last`: none where the clock reads behind that, by however
// little. The minutes kept are the clock's own names for them, so a
// clock set back left them reading nearer than they were: nine
// minutes of his keys, the clock set back five, and one touch minutes
// after he left followed them as the next minute (a council,
// 2026-12-14). `heard` sees a clock set back only where the next key
// lands on a kept minute or before one. Dropped so, five minutes of
// keys that follow one another are asked for anew. A time that is
// none drops it too, as `heard` and `back` refuse one: kept through
// one, a clock set back across that reading went unseen (a council,
// 2026-12-14). The piece's own clock gives no such time; a case
// does.
function clocked(tally, last, now) {
    return [last, now].every(Number.isFinite) && now >= last ? tally : null;
}

// What the journal is told where a tally that holds minutes is
// dropped for a clock read behind, and "" where none is, or where
// a time is none and so read behind nothing: the mark then stands
// longer than his keys would have had it, and nothing said why, where
// every other place his keys are held back writes a line (a council,
// 2026-12-14). Whether it is dropped is `clocked`'s own answer, so
// the two can't move apart. It names no count of minutes: the coming
// back's own time stays under the old reading, so his keys wait for
// the clock to pass ten minutes after it again, an hour and more
// where it was set back an hour, and "five more" was untrue of that
// (a council, 2026-12-14). It ends on what does take the mark off.
const BEHIND_SO = ", so the minutes his keys were heard in count for nothing and are asked "
    + "for anew, the longer the further it was set back: Say You're Back takes the mark off";
const BEHIND_NOW = "reads behind where it was last read";
const BEHIND_LATE = "read behind where it was last read, some time before this line";
function behind(tally, last, now) {
    const holds = Array.isArray(tally?.keyed) && tally.keyed.length > 0;
    const read = [last, now].every(Number.isFinite);
    return holds && read && clocked(tally, last, now) === null ? behindSaid(false) : "";
}

// The line for a drop the piece tells: as `behind` says it where the
// drop is told as it happens, and for one told after (`late`, by
// `settled`) in words that say the clock read behind before the line
// was written. Said late in the first's words, the journal dated the
// clock's step to a moment it read on, where whoever lines the mark's
// delay up with the clock's own record finds none (a council,
// 2026-12-14).
function behindSaid(late) {
    return `launcher: the clock ${late ? BEHIND_LATE : BEHIND_NOW}${BEHIND_SO}`;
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
// minutes or more after the mark, as `back` says why. `back` and
// `counting` both ask this: with the start's rule in `back` alone,
// the journal's line for minutes dropped was written for a start
// whose minutes never count (a council, 2026-12-14).
function begun(still, marked) {
    const since = standing(still, marked);
    const unseen = !(still?.stillFrom > 0) && since - marked < IN_USE;
    return unseen ? 0 : since;
}

// The coming back a tally's minutes could still say him back by, and 0
// where there is none: the one his keys could say him back by
// (`begun`), where the tally is of it. The journal's line for minutes
// dropped is for these alone. Keys in use from before the mark, a
// mark with no time and a tally of an older coming back say nothing
// of him whatever the clock reads (`back`), so of those the line said
// minutes were asked for anew where none ever counted (a council,
// 2026-12-14).
function counting(tally, still, marked) {
    const since = begun(still, marked);
    return since !== 0 && tally?.since === since ? since : 0;
}

// Whether his keys, back in use since `since`, may yet ask the door
// for that coming back: one not asked for (`asked`), or one left to
// ask again (`again`, none while 0). One the door answered waits on
// no minutes of theirs.
function yet(since, asked, again) {
    return since !== 0 && (since !== asked || again > 0);
}

// What becomes of minutes dropped that the journal is owed a line
// for: `owed` is the coming back they were of (0 for none), `since`
// the one his keys could say him back by now (`begun`), and `door`
// whether they may ask the door (`may`), may yet ask it for that
// coming back (`yet`) and are asking it (`asking`). Still owed while
// any ask is in flight, theirs or a press's, or the door may not be
// asked: either may turn into a wait, by an ask that fails or a door
// found. Told where they may yet ask and nothing is in flight, since
// his keys then wait on those minutes. Owed no more once the door
// answered, or once another coming back or none stands. Judged only
// as the drop happened, one in either state went unsaid and his keys
// then waited; and weighed for an ask in flight only after `yet`, one
// under a press was told while the press ran, which the door's
// answer then made a wait that never was (councils, 2026-12-14).
// Nothing the piece shows turns on the last line's `yet` today: once
// the door answered for a coming back its `yet` stays false, so a
// drop kept owed there would be told nowhere either. It is let go all
// the same, so a later change to `yet` can't tell it.
function settled(owed, since, door) {
    if (owed === 0 || owed !== since) {
        return { owed: 0, tell: false };
    }
    if (door.asking) {
        return { owed, tell: false };
    }
    if (door.may && door.yet) {
        return { owed: 0, tell: true };
    }
    return { owed: door.yet ? owed : 0, tell: false };
}

// The coming back a drop was last told of (`told`), which withholds
// the line from a further read behind: let go, as 0, once the tally
// of that coming back is hands at the keys again (`hands`), so the
// line is said once for a drop and not once for a coming back. Kept
// for good, it withheld the line at every later clock set back in a
// coming back, which may be a working day (a council, 2026-12-14).
// Short of five minutes heard anew it stays: little was gathered,
// and the line told already says the minutes are asked for anew. A
// drop still owed its line is let go by the same rule: its minutes
// heard anew, his keys wait on none of them, and told all the same
// the line was written in the very call that asked the door by them
// (a later council, that day).
function latched(told, tally, now) {
    const again = told !== 0 && tally?.since === told && Array.isArray(tally.keyed)
        && hands(tally, now);
    return again ? 0 : told;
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

// The time a coming back is left to ask again at (`again`, none
// while 0) once the clock reads `now`, having last been read at
// `last`: as it was, and where the clock reads behind that, as long
// again from the new reading as its count of asks that failed
// (`tries`) leaves it, where that is the sooner. Kept under the old
// reading, his keys asked later by as far as the clock was set back,
// with no ceiling (a council, 2026-12-14). Left anew whichever was
// sooner, a clock stepped back two seconds a minute before an ask
// was due left his keys the whole wait again, up to an hour (a
// later council, that day): a set back never makes the ask later.
function releft(again, tries, last, now) {
    const setBack = [last, now].every(Number.isFinite) && now < last;
    return setBack ? Math.min(again, leftTo(now, tries)) : again;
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

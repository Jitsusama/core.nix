.pragma library

// What waits to be said in the launcher's foot as it next opens
// (Launcher.qml's tellOnOpen): each tell whole, its words [mark, word,
// colour] as the foot's keys are, beside what it's about, when it was told
// and whether it may be cut short (say's `loose`).
//
// A word told while the launcher is shut answers a press made before it
// shut, and may come long after: a viewer come after all is told up to a
// quarter hour on (Sessions.qml's comingPatience). Kept as one list that
// each word replaced whole, a late word about one press took the place
// of a newer press's about another, and a word nothing opened the
// launcher for met whatever Joel opened it for next, hours on (SEYNT2,
// 2026-11-26).
//
// A tell is kept whole and given way by what it's about, never by its
// words' marks, since a tell's words aren't each about something: an act
// refused says its why and then the failed mark every refusal shares
// (Becoming.js's told), and a walk's tallies mark each count by the count
// itself (ReopenTally.js). Given way by mark, a second refusal took the
// first's what and left its why beside the second's (#7116's review).

// A word waits this long for the launcher to open, then lapses, so what
// an act came to is said beside the press it answers rather than hours on.
const LAPSES_MS = 15 * 60 * 1000;

// What a tell is about where its teller doesn't say: the mark its words
// open with, the session a session's word names or a start's own name.
function aboutOf(told) {
    return told.length > 0 ? String(told[0][0]) : "";
}

// The tell kept for the words `told`, told at `at`: about `about` where its
// teller says, else what aboutOf reads, and loose only where it's said to
// be, as Launcher.qml's tellOnOpen keeps it.
function tell(told, loose, about, at) {
    return { told, about: about ?? aboutOf(told), at, loose: loose === true };
}

// What waits once `told` ({told, about, at, loose}) is told: a tell waiting
// about the same gives way to the newer, and the rest stay, older first,
// as they were told.
function waiting(kept, told) {
    return kept.filter(one => one.about !== told.about).concat([told]);
}

// What waits once the tells `more` join `kept`, each where its time puts
// it, older first: what waited for an opening of his own, taken in with
// what waits for any as his chord opens the launcher (Launcher.qml's
// hisToTell). Of two about the same the one told later stays, whichever
// list held it; joined last whatever its age, an older word of his took a
// newer's place and Return's end of the foot (#9498's round).
function joined(kept, more) {
    return more.reduce((all, one) => {
        if (all.some(each => each.about === one.about && each.at > one.at)) {
            return all;
        }
        const rest = all.filter(each => each.about !== one.about);
        const later = rest.findIndex(each => each.at > one.at);
        const place = later < 0 ? rest.length : later;
        return rest.slice(0, place).concat([one], rest.slice(place));
    }, kept);
}

// A tell's words as the foot draws them, Return's end last: the foot moves
// the first word it's given to the far end (Launcher.qml's foot.shown), and
// each tell's words are ordered for that, as a refusal's why comes first
// to stand at the end beside its what (Becoming.js's told).
function drawn(words) {
    return words.length === 0 ? [] : words.slice(1).concat([words[0]]);
}

// The words of `tells`, in the order they were told, as the foot is given
// them: ordered so its one move of the first word to the far end draws each
// tell whole beside itself. Joined end to end, only the first tell's first
// word moved, and every later refusal's why stood beside the one before's
// what, whether they fitted or not (#7116's third stack round, 35 and 36).
function said(tells) {
    const whole = tells.filter(one => one.told.length > 0);
    if (whole.length === 0) {
        return [];
    }
    const newest = whole.slice(-1)[0].told;
    return [newest[0]].concat(...whole.slice(0, -1).map(one => drawn(one.told)),
        newest.slice(1));
}

// Whether the foot's words `told` are the words `words` an opening said:
// the same list, or one holding the same words in the same order, as a
// list handed through a Binding's value may not keep its identity
// (#7116's third stack round, 37).
function sameWords(told, words) {
    return told === words || (Array.isArray(words) && told.length === words.length
        && JSON.stringify(told) === JSON.stringify(words));
}

// The words of `tells` that `fits` lets the foot say, a whole tell giving
// way at a time, the oldest first, so the newest keeps the foot's first
// word, the one Return's place is sized from (Launcher.qml's
// foot.returnPlace), and the word answering the act just made stays. The
// foot gives way a word at a time (Standing.keysFitted), which knows
// nothing of where one tell ends: left to it, a narrow foot dropped a
// refusal's what and left its why beside the next refusal's (#7116's
// second stack round, 34). Given way newest first, the kept words' first
// word was no longer the one Return was sized from, and the act just made
// went unanswered (#7116's stack round of 28 Nov, 40 and 41). The one tell
// left is cut as any words are.
function fitting(tells, fits) {
    let kept = tells;
    while (kept.length > 1 && !fits(said(kept))) {
        kept = kept.slice(1);
    }
    return said(kept);
}

// What's said as the launcher opens at `now`: the tells told no more than
// LAPSES_MS before and their words, loose only where every one of them
// is, and how many words lapsed, which the journal counts without them.
function due(kept, now) {
    const fresh = kept.filter(one => now - one.at <= LAPSES_MS);
    const stale = kept.filter(one => now - one.at > LAPSES_MS);
    return {
        tells: fresh,
        said: said(fresh),
        loose: fresh.length > 0 && fresh.every(one => one.loose),
        lapsed: said(stale).length
    };
}

// What's left of `kept` once the tell whose words are `shown` is taken
// back, by its identity, as a start takes back what it told (Agents.qml's
// footCleared).
function without(kept, shown) {
    return kept.filter(one => one.told !== shown);
}

// What the foot does once the tell whose words are `shown` is taken back,
// given what the opening said, `state` ({tells, said}), the foot's words
// `saying`, and whether the foot `showing` them now: `foot` is null to
// leave it, or the words to say in its place, under the keys it said its
// last under, so a word taken back never says the rest again after a key
// let them go (#7116's stack round, 19). Words no longer shown are cleared,
// so an opening never says them again.
function untold(state, saying, shown, showing) {
    if (saying === shown) {
        return { state, foot: [] };
    }
    const left = state.said === saying ? without(state.tells, shown) : state.tells;
    if (left.length === state.tells.length) {
        return { state, foot: null };
    }
    if (!showing) {
        return { state: { tells: [], said: null }, foot: [] };
    }
    const words = said(left);
    return { state: { tells: left, said: words }, foot: words,
        loose: left.length > 0 && left.every(one => one.loose) };
}

// The tells the foot says once `tells` come due as a kept card fills in,
// given what it said as it was drawn, `state` ({tells, said}), the foot's
// words `saying` and whether it's `showing` them now: beside them, each
// giving way to a newer about the same, while the foot says them still,
// else alone. Said alone, a Go To's why the card said as it was drawn
// left the foot at the fill for any word told in between (#8006's round).
function besides(state, saying, showing, tells) {
    const stood = showing && saying === state.said ? state.tells : [];
    return tells.reduce((all, one) => waiting(all, one), stood);
}

// The tells the foot says still as the launcher shuts, given the tell said
// outright while it was open, `outright` (tell's, null for none), what the
// opening said, `state` ({tells, said}), and the foot's words `saying`:
// the opening's where the foot says those, else the one said outright
// where it says that, else none.
function saidStill({ outright, state }, saying) {
    if (saying === state.said) {
        return state.tells;
    }
    const told = outright ?? null;
    return told !== null && saying === told.told ? [told] : [];
}

// What waits for the next opening once the launcher shuts, given what
// `stood` as it shut: the tell said outright while it was open, `outright`,
// what the opening said, `state`, and the foot a page's offer said,
// `offered` (null for none); the foot's words `saying`, whether it's
// `showing` them, and what waits, `kept`. The tells the foot says still
// (saidStill) wait again as they were told, older first, before what came
// since, each giving way to a newer about the same, so each lapses a
// quarter hour on as any does; where it says none of them, `kept` as it
// stood. Whatever the foot says goes as the launcher shuts (Launcher.qml's
// closing), since only a key the line took let a word go: a tell said by an
// act that shut the launcher a frame on was never read, and stood on
// whichever opening came next, however late (0AC8C136's reading, 2026-12-09
// [dc134cca]). Kept for the one said outright alone, the closing dropped
// unread the tells an opening said and he shut on with no key, which until
// then stood on the next opening (a council, 2026-12-10). One a key let go,
// or another word took the place of, was read or is gone, and isn't said
// again; nor is where a page's words came from, which shut, the line no
// longer holds. A kept card shut before it filled in goes by the same rule
// (Launcher.qml's unopened): what it said as it was drawn stayed in the foot
// to meet whatever opened next (#8006's round), and by a rule of its own,
// so did any other word said while it was up, where a page's words came
// from waiting beside the tells (a council, 2026-12-10).
function shutSaid({ outright, state, offered }, saying, showing, kept) {
    const still = showing
        ? saidStill({ outright, state }, saying).filter(one => one.told !== offered) : [];
    return still.length === 0 ? kept : kept.reduce((all, one) => waiting(all, one), still);
}

// What waits once `given` ({keys, loose}) is said at `at` while the launcher
// is shut, given what waits, `kept`; null where the launcher is `up`, open or
// opening, or the words are none, when the foot takes them itself. Shut, no
// key comes to let a word go, so one said then, as an answer heard after its
// Return shut the launcher, stood on whichever opening came next, however
// late (a council, 2026-12-10): it waits as a tell does, about the mark its
// words open with, and lapses as any tell does. Not one said while an act
// `walked` from outside runs, which waits for no opening, `kept` given as it
// stood (toldShut).
function saidShut(kept, { up, walked }, given, at) {
    if (up || given.keys.length === 0) {
        return null;
    }
    return toldShut(kept, tell(given.keys, given.loose, null, at), walked);
}

// What waits once `one` (tell's) is told while the launcher is shut, given
// what waits, `kept`: it beside them, to lapse as any does. Not one told
// as an act `walked` from outside runs, which waits for no opening: a
// notice would let any program put one on his screen in the launcher's own
// voice, and a walk could tell one again each quarter hour so it never
// lapsed, one for each row it named. The walk's own answer says why it
// wasn't done, and the journal. Held by a word said outright alone, a
// refusal told as the walked act ran, the commoner road, still waited (a
// council, 2026-12-10). Only what's told as the act runs is known for a
// walk's: a daemon's answer heard after the walk has answered is told as
// any is, since nothing says then whose act it answers, so a walk can
// still leave one by that road. An act put off until the launcher is gone
// runs as walked too (Launcher.qml's ranWalkedLater), so what it tells then
// waits for no opening either.
function toldShut(kept, one, walked) {
    return walked ? kept : waiting(kept, one);
}

// The tell kept as said outright on an open launcher, which the closing
// leaves to wait as one unread where no key let it go (saidStill): `one`,
// or none where an act `walked` from outside told it, so a program that
// opens the launcher, walks an act refused there and shuts it again, no
// key of his between, leaves nothing for his next opening (a council,
// 2026-12-10).
function outrightOf(one, walked) {
    return walked ? null : one;
}

// Whether the foot, saying `saying`, says the tell whose words are `told`
// among what the opening said, `state`, as an offer's foot is said beside
// the tells that waited with it (#7116's stack round, 20 and 21).
function among(state, saying, told) {
    return saying === state.said && state.tells.some(one => one.told === told);
}

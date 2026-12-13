// When his keys back in use say him back over a mark that he is away
// (MarkedAway.qml's `keyed`), worked out here, where a case reaches it
// (tests/away-mark.qml). It stood in AwayMark.js until that file had
// room for no more.
.pragma library

const MINUTE = 60000;

// How long his keys must have been back in use to say him back: ten
// minutes, the stillness' own measure (Stillness.js), so a stray key
// or two close together never do it.
const IN_USE = 10 * MINUTE;

// In how many minutes since they came back a key must have been heard:
// five. "Here since" ten minutes old is met by one touch after a
// stillness, one more inside ten minutes of it and one past the tenth,
// the pointer counting as a key, so a mouse nudged three times in a
// night would have taken the mark off and let every bell ring until
// morning (HBZALA, 2026-12-13). Hands at the keys give five minutes of
// ten with a key in them; a nudge or two don't. Five stray touches in
// five minutes, with no ten minutes' rest among them, still do.
const KEYED = 5;
const UNHEARD = { since: 0, minutes: 0, last: 0 };

// The tally of his keys once one more is heard at `now`: the coming back
// it counts (`since`, as `back` reads it of `still`), in how many
// minutes a key has come since (`minutes`) and the last of them (`last`,
// a count of minutes), so a key is counted once for the minute it comes
// in, however many come. `before` is the tally until now, and one of
// another coming back starts anew. A key while his keys are said still,
// in a shell that has seen no stillness, or at a time that is none
// counts for no coming back.
function heard(before, still, now) {
    const since = still?.word === "here" ? still.since : 0;
    if (![since, now].every(Number.isFinite) || since <= 0) {
        return UNHEARD;
    }
    const minute = Math.floor(now / MINUTE);
    if (before?.since !== since) {
        return { since, minutes: 1, last: minute };
    }
    return before.last === minute ? before : { since, minutes: before.minutes + 1, last: minute };
}

// Since when his keys have been back in use, where at `now` that says
// him back over a mark said at `marked`, and 0 where it doesn't. `still`
// is what the shell keeps of his keys (Stillness.js): "here" with
// `since`, his first key after ten minutes or more with none, for as
// long as no such stillness has come again, and `tally` is that of the
// keys heard since (`heard`). So `since` after the mark, and ten
// minutes or more ago, with a key heard in five of the minutes since or
// more, is keys in use that long with no ten minutes' rest among them,
// which began once he had said he's away and then left them: he is back
// (Joel, 2026-12-11: "we need to have logic to auto-discover when i am
// back, and it can't be tied simply to agentic use"). Keys in use from
// before the mark, or from as it was said, say nothing: saying he's
// away and typing on is no coming back. Neither does a mark with no
// time, since nothing tells whether his keys came back before it or
// after, nor a shell that has seen no stillness, which says `since` 0,
// nor a tally of another coming back or of none. Keys a program types
// are taken for his: nothing here tells the two apart.
function back(still, tally, marked, now) {
    const since = still?.word === "here" ? still.since : 0;
    if (![since, marked, now].every(Number.isFinite) || marked <= 0) {
        return 0;
    }
    if (tally?.since !== since || !(tally.minutes >= KEYED)) {
        return 0;
    }
    return since > marked && now - since >= IN_USE ? since : 0;
}

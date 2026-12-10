// Where a start typed on Super+S's talk line begins when his words say no
// place and nothing else does: no session under the window working in one
// that's listed, and no start made from Start New Work. Such a Return used
// to take his words off the line and tell the void the start failed, to say
// which repository (Joel's, 2026-12-09 21:02Z and 22:58Z; KP0L6A [5dda83b0]).
// The line asks him instead, once, his words kept where he typed them: its
// : line opens on `in`, the places the node lists under it for Tab and the
// arrows to choose, and Return starts his words there. Asked rather than
// begun at a place he didn't say, since each place is his own choice and
// none a guess (KP0L6A [67191f00]), and a guessed repository starts a paid
// cell in the wrong tree. What he picks is the place the next such start
// goes by, said on the foot before he presses, so he's asked once; and with
// one place listed there's nothing to ask, so that one is it.
// tests/talk-where.qml holds it to its cases in Qt's own engine.
.pragma library

// The command the line's : runs to say where a start begins, as `:in core.nix`.
const COMMAND = "in";

// The most places listed under the line at once: a screen's worth, the rest
// a letter away, since a node may list 2000.
const MOST = 40;

// The places a start may begin at, each once, by the name another machine
// finds it by: the repositories of `wheres` (Cloud.js's wheres, each
// `{ start }`) first, as the fewer and the likelier, then its zones and the
// node's own names for the rest of them, `zones` (TalkStarts.js's
// zonesNamed).
function listed(wheres, zones) {
    const starts = (Array.isArray(wheres) ? wheres : []).map(row => String(row?.start ?? ""))
        .filter(one => one !== "");
    const all = starts.filter(one => !one.startsWith("//"))
        .concat(starts.filter(one => one.startsWith("//")))
        .concat((Array.isArray(zones) ? zones : []).map(one => String(one)));
    return all.filter((one, at) => all.indexOf(one) === at);
}

// Whether a Return on a start asks where it begins rather than starting it:
// what the foot goes by (`ahead`, TalkStarts.js's aheadOf) holds no place,
// the places are heard and listed, his words named none, which is said as
// unlisted instead, and there's more than one of `places` (listed's) to
// pick among.
function asks(ahead, places) {
    return ahead !== null && ahead !== undefined && String(ahead.place ?? "") === ""
        && ahead.coming !== true && ahead.listed === true && String(ahead.named ?? "") === ""
        && Array.isArray(places) && places.length > 1;
}

// A place's last step, which is what he calls a zone: reef of //system/reef.
function lastStep(place) {
    return place.slice(place.lastIndexOf("/") + 1);
}

// The `places` that go by what's `typed`, case ignored, as he'd look for one:
// those that start as typed, or whose last step does, ahead of those that
// only hold it; all of them for nothing typed.
function matching(places, typed) {
    const word = String(typed ?? "").trim().toLowerCase();
    const all = Array.isArray(places) ? places : [];
    if (word === "") {
        return all;
    }
    const lowered = all.map(one => one.toLowerCase());
    const starting = all.filter((_one, at) => lowered[at].startsWith(word)
        || lastStep(lowered[at]).startsWith(word));
    const holding = all.filter((one, at) => lowered[at].includes(word)
        && !starting.includes(one));
    return starting.concat(holding);
}

// The lines under `in` for what's `typed` after it, as CommandLine.qml's
// `argued` gives them, each `{ value, note }`: the places that go by it
// (matching), MOST at most.
function offered(places, typed) {
    return matching(places, typed).slice(0, MOST).map(value => ({ value, note: "" }));
}

// The place `said` after `in` names among `places`, "" for none: the one
// written so, a repository's capitals his to leave out, else the only one
// that goes by it (matching), so a few letters and Return pick it; never
// one of several, which would be a guess.
function picked(places, said) {
    const word = String(said ?? "").trim();
    if (word === "") {
        return "";
    }
    const all = Array.isArray(places) ? places : [];
    const exact = all.find(one => one === word)
        ?? all.find(one => one.toLowerCase() === word.toLowerCase());
    if (exact !== undefined) {
        return exact;
    }
    const going = matching(all, word);
    return going.length === 1 ? going[0] : "";
}

// The place a start goes by, `at` as TalkStarts.js's placeBy gave it
// (`{ place, named, near }`): the one he `picked` for these words where
// it's among `places` still, his latest word on it; else `at` where it
// holds a place or his words named one that isn't listed, never somewhere
// else he didn't say; else the one he `last` picked, still listed; else the
// only one listed; else none.
function placed(at, { picked: now, last }, places) {
    const all = Array.isArray(places) ? places : [];
    const own = place => ({ place, named: "", near: "" });
    if (String(now ?? "") !== "" && all.includes(now)) {
        return own(now);
    }
    if (String(at?.place ?? "") !== "" || String(at?.named ?? "") !== "") {
        return at;
    }
    if (String(last ?? "") !== "" && all.includes(last)) {
        return own(last);
    }
    return own(all.length === 1 ? all[0] : "");
}

// What the foot says of an `in` that picked nothing, in `words` (the line's
// own): that `said` names no one place listed, or that none was picked
// where nothing was said.
function unpicked(said, words) {
    const word = String(said ?? "").trim();
    return word === "" ? String(words?.startWhereUnsaid ?? "")
        : String(words?.startWhereNone ?? "").replace("{place}", () => word);
}

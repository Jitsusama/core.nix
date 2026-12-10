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
    // Each once, where it first stood; a set keeps that order and reads a node's
    // 2000 once, where looking each up among the rest read them a million times
    // (a council, 2026-12-10).
    return Array.from(new Set(all));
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

// Whether a Return on a start waits for the places rather than starting it:
// what the foot goes by holds no place and his words named none while the
// places are still on their way, so whether there's one to ask him about
// isn't known yet. Begun at once, his words left the line and the start
// failed for want of a place once the list came, which is what asking was
// made to end (a council, 2026-12-10).
function waits(ahead) {
    return ahead !== null && ahead !== undefined && String(ahead.place ?? "") === ""
        && ahead.coming === true && String(ahead.named ?? "") === "";
}

// What becomes of a Return on a start that waited for the places, said as
// one of these: worked out here, apart from the line that draws it, so
// tests/talk-where.qml holds each to its case (a council, 2026-12-10).
const NONE = "none";
const DROP = "drop";
const MOVED = "moved";
const WAIT = "wait";
const LATE = "late";
const NOWHERE = "nowhere";
const ASK = "ask";
const START = "start";

// What becomes of the Return that waits (`kept`, null for none) as the line
// stands `now`, its patience run out or not (`late`). `kept` is the line as
// he pressed: his words with what went with them as the void would be told
// them (`sent`), whom they'd be told (`to`), the address of the session
// they were said over (`at`, "" for none) and what he attached to them
// himself (`own`, his registers as one word), and `now` the same four with
// whether the line is `up`, whether its : line is open (`commanding`), what
// the foot goes by for the words kept (`ahead`, TalkStarts.js's aheadOf,
// null where they begin no start now) and the `places` to pick among
// (listed's).
//
// It's let go where the line isn't as he pressed it; kept as a bare flag
// it was taken up whatever the line held by then, over a : line he'd typed
// in and for a session that came under the line after his press. Let go
// by what he did himself (DROP), nothing is said of it, since he knows:
// the line put away, its : open, which he opened to do something else, a
// thread opened over it, so his words begin no start, or a register he
// attached or took off. Let go by what he didn't do (MOVED), the foot
// says so: what goes with his words changed with none of those, a window
// retitled or a session come under the line, or another hearer. Told
// apart here because both were one DROP the line said its word over, so
// opening a thread or attaching the clipboard over a Return that waited
// put "what goes with your words changed" on the foot in the alert's
// colour, over a change he had just made (a council, 2026-12-10).
// It waits on (WAIT) while the places are coming; its patience out, nothing
// is begun and his words stay (LATE), where it was begun anyway and waited
// as long again for a start that could only fail. Heard, it asks him where
// (ASK) or starts at the place found (START); and with no place to begin at
// and none to ask about, a list that failed or came empty, nothing is begun
// and his words stay (NOWHERE), the foot saying why as it does before any
// Return, where they left the line and the void was told of a start that
// couldn't begin.
function becomes(kept, now, late) {
    if (kept === null || kept === undefined) {
        return NONE;
    }
    const ahead = now?.ahead ?? null;
    const his = now?.up === true && now.commanding !== true && ahead !== null
        && String(now.own ?? "") === String(kept.own ?? "");
    if (!his) {
        return DROP;
    }
    if (now.sent !== kept.sent || now.to !== kept.to || now.at !== kept.at) {
        return MOVED;
    }
    if (waits(ahead)) {
        return late === true ? LATE : WAIT;
    }
    if (asks(ahead, now.places)) {
        return ASK;
    }
    return String(ahead.place ?? "") === "" ? NOWHERE : START;
}

// What the foot says of a Return that waited and began nothing (`what`,
// becomes'), in `words` (the line's own), "" where it began, asked, waits
// on, was let go by what he did himself or says why as it does before any
// Return: that the places weren't heard in time (LATE), or that what goes
// with his words changed as it waited with nothing he did (MOVED): let go
// with nothing said, his Return was gone and the foot went on saying it
// waits (a council, 2026-12-10).
function saidBecame(what, words) {
    if (what === LATE) {
        return String(words?.startWhereLate ?? "");
    }
    return what === MOVED ? String(words?.startWhereMoved ?? "") : "";
}

// Whether the places are still to be heard by an `in` that picked nothing:
// they're coming (`ahead`, aheadOf's) and none of `places` (listed's) is
// held. Read by coming alone, an ask out again over a list already heard
// and offered under the line said they weren't heard yet (a council,
// 2026-12-10).
function unheard(ahead, places) {
    return ahead?.coming === true && !(Array.isArray(places) && places.length > 0);
}

// Whether what the foot says (`refused`) is that the places aren't heard,
// yet or in time, and they no longer are coming (`ahead`): it's taken off
// then, where it stood over a list heard since until his next key (a
// council, 2026-12-10).
function heardSince(refused, words, ahead) {
    const told = String(refused ?? "");
    return told !== "" && ahead !== null && ahead !== undefined && ahead.coming !== true
        && (told === words?.startWhereUnheard || told === words?.startWhereLate);
}

// The mode the keys go back to as the : line is let go or run: the one his
// Return opened it from (`from`) where it was `asked` where a start begins,
// since a Return in normal asks too and was left in insert (a council,
// 2026-12-10); and normal where his : opened it.
function resumed(asked, from) {
    return asked && from === "insert" ? "insert" : "normal";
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
    // Sorted in one pass, as it's run at each letter typed.
    const starting = [];
    const holding = [];
    for (const one of all) {
        const lowered = one.toLowerCase();
        if (lowered.startsWith(word) || lastStep(lowered).startsWith(word)) {
            starting.push(one);
        } else if (lowered.includes(word)) {
            holding.push(one);
        }
    }
    return starting.concat(holding);
}

// The lines under `in` for what's `typed` after it, as CommandLine.qml's
// `argued` gives them, each `{ value, note }`: the places that go by it
// (matching), MOST at most.
function offered(places, typed) {
    return matching(places, typed).slice(0, MOST).map(value => ({ value, note: "" }));
}

// The place `said` after `in` names among `places`, "" for none: the one
// written so, a repository's capitals his to leave out; else the only one
// whose last step is written so, as reef is //system/reef though reefer
// starts the same, which no word of his could pick (a council,
// 2026-12-10); else the only one that goes by it (matching), so a few
// letters and Return pick it, as the lines under `in` show it alone;
// never one of several, which would be a guess.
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
    const stepped = all.filter(one => lastStep(one).toLowerCase() === word.toLowerCase());
    if (stepped.length === 1) {
        return stepped[0];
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
// own): that the places aren't heard yet where they're still `coming` and
// none is held (unheard), since said then as naming no place
// listed, a place he named rightly read as wrong (a council, 2026-12-10);
// else that `said` names no one place listed, or that none was picked where
// nothing was said.
function unpicked(said, words, coming) {
    const word = String(said ?? "").trim();
    if (coming === true) {
        return String(words?.startWhereUnheard ?? "");
    }
    return word === "" ? String(words?.startWhereUnsaid ?? "")
        : String(words?.startWhereNone ?? "").replace("{place}", () => word);
}

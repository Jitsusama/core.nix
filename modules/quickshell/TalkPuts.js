// Where the words of a start typed on Super+S's talk line put a place, for
// TalkStarts.js's placeSaid: the word standing right after the thing they
// start, and a listed zone further on. Read wherever one stood in his words,
// a file's path or a link in the task stopped a start that had a place, and a
// repository's name after any "in" moved one ("in the world", a council,
// 2026-12-10). So these read a place only where his words put it, and what
// that word names is placeSaid's to say. tests/talk-starts.qml holds them to
// its cases through placeSaid, in Qt's own engine.
.pragma library

// A zone's //path as he may type one: its steps plain and two or more, so a
// comment's "//TODO" in his words names none.
const ZONE_SAID = /^\/\/[A-Za-z0-9_.-]+(?:\/[A-Za-z0-9_.-]+)+$/u;

// The words that put a place right after the thing a line starts, as "start
// a cell for the //areas/reef zone", and the two that put one further on, in
// its task: "mend the merge in //areas/reef".
const PUTS = ["in", "at", "on", "for", "inside", "under"];
const PUTS_LATER = ["in", "inside"];

// What may stand between the word that puts a place and the place itself:
// whose it is and what he calls it, as "in the zone //areas/reef" and "in my
// repo world". Put one word later, a place named none, and the start began
// where the session worked (a council, 2026-12-10).
const LEADS = ["the", "my", "our", "this", "that", "a", "zone", "repo", "repository",
    "folder", "directory", "checkout", "place"];

// The slashes a //path may end by as he types it.
const ENDING_SLASHES = /\/+$/u;

// A //path of plain characters alone, none parting words or unseen: what a
// zone's name is, so none spaced or marked reaches the foot or the void.
const PLAIN_PATH = /^\/\/[\x21-\x7e]+$/u;

// What isn't plain in a word, and the most of one that's said: two of that
// length and the words round them fit the one line the void is told a why
// in (TalkStarts.js's LONGEST_WHY), which cut the zone near his off the end
// of it (a council, 2026-12-10).
const UNPLAIN = /[^\x21-\x7e]/gu;
const MOST_SAID = 60;

// A colon he typed after a word, whatever closes round it: it sets what
// follows off as the task.
const SETS_OFF = /:[)\]>"'`.,;!?]*$/u;

// A word of his as a zone's //path, its ending slashes gone, "" for a word
// that's none: one that doesn't open with //, or is nothing after it.
function zoneIn(word) {
    const path = String(word ?? "").replace(ENDING_SLASHES, "");
    return path.startsWith("//") && path.length > 2 ? path : "";
}

// Whether `zone` is the shape of a zone's //path (ZONE_SAID), which alone
// may be passed on to the node unlisted.
function shaped(zone) {
    return ZONE_SAID.test(zone);
}

// Whether `zone` is a //path of plain characters alone (PLAIN_PATH).
function plain(zone) {
    return PLAIN_PATH.test(String(zone ?? ""));
}

// A word of his as it's said back to him and told the void: what isn't
// plain in it a question mark each, and no more than MOST_SAID of it, so a
// path he pasted with a mark unseen or a line's length in it stays a word.
// Of one too long its end is kept behind a mark, since a path's end is what
// tells it from its neighbours.
function told(word) {
    const said = String(word ?? "").replace(UNPLAIN, "?");
    return said.length <= MOST_SAID ? said : `\u2026${said.slice(1 - MOST_SAID)}`;
}

// Where the place his words put right after the thing at `thing` of `typed`
// ends: at the first word from the thing on that he typed a colon after,
// `typed.length` where he typed none. What follows a colon is the task, so
// "start a cell in core.nix: //areas/reef/main.rs won't build" puts the
// repository and never the file (a council, 2026-12-10).
function endsAt(typed, thing) {
    for (let at = Math.max(thing, 0); at < typed.length; at += 1) {
        if (SETS_OFF.test(String(typed[at]))) {
            return at;
        }
    }
    return typed.length;
}

// Where the first of `words` from `from` on that's none of LEADS stands, no
// further than `most`.
function pastLeads(words, from, most) {
    let at = from;
    while (at < most && LEADS.includes(String(words[at]).toLowerCase())) {
        at += 1;
    }
    return at;
}

// Whether `word` is one of `repos`, the listed repositories' names in small
// letters.
function repoIn(word, repos) {
    return repos.includes(String(word ?? "").toLowerCase());
}

// The word of `words` put as the place at `at`, short of `most`: the word
// there, "" for none; the //path a listed repository there leads to past
// what he calls it, as "in the world zone //areas/reef", since only a
// repository's name leads to its zone and any other word before a path is
// the task's; and, where the word there is no place, the repository passed
// over as what he calls one, as one named "checkout" is.
function placeAt(words, at, most, repos) {
    const word = at < most ? String(words[at]) : "";
    if (zoneIn(word) !== "") {
        return word;
    }
    if (repoIn(word, repos)) {
        const next = pastLeads(words, at + 1, most);
        const on = next < most ? String(words[next]) : "";
        return zoneIn(on) === "" ? word : on;
    }
    const before = String(words[at - 1] ?? "");
    return LEADS.includes(before.toLowerCase()) && repoIn(before, repos) ? before : word;
}

// Where his words put a place right after the thing they start, at `thing`
// of `words`: `{ word, by }`, the word standing there and the word that put
// it, "" for none. With none it's the very next word. Past a word that puts
// one it's the first that isn't whose it is or what he calls it (LEADS),
// or what placeAt reads there of `repos`. Nothing past `ends` (endsAt) is
// read, and a colon on the thing or on the word that puts sets all of it
// off as the task.
function putAfter(words, thing, ends, repos) {
    const lead = String(words[thing + 1] ?? "").toLowerCase();
    const puts = PUTS.includes(lead);
    if (ends === thing || (puts && ends === thing + 1)) {
        return { word: "", by: "" };
    }
    if (!puts) {
        return { word: String(words[thing + 1] ?? ""), by: "" };
    }
    const most = Math.min(ends + 1, words.length);
    return { word: placeAt(words, pastLeads(words, thing + 2, most), most, repos), by: lead };
}

// Where the last of `words` before `at` that's none of LEADS stands, no
// further back than the word before `from`.
function beforeLeads(words, at, from) {
    let back = at - 1;
    while (back >= from && LEADS.includes(String(words[back]).toLowerCase())) {
        back -= 1;
    }
    return back;
}

// The listed zone of `known` his `words` put a place at further on than
// `from`, in the task: the first that stands right after "in" or "inside",
// whose it is or what he calls it between them or not (LEADS), "" for none.
// A colon at `ends` between the two sets the path off from the word, so
// it's the task's.
function putLater(words, from, known, ends) {
    for (let at = from; at < words.length; at += 1) {
        const zone = zoneIn(words[at]);
        const back = beforeLeads(words, at, from);
        const by = String(words[back] ?? "").toLowerCase();
        const apart = back <= ends && ends < at;
        if (zone !== "" && known.includes(zone) && PUTS_LATER.includes(by) && !apart) {
            return zone;
        }
    }
    return "";
}

// A zone's //path's last step, which the node also takes for its name.
function lastStep(zone) {
    return String(zone).split("/").pop();
}

// The one zone of `known` that ends as `zone` does, "" for none or several:
// what he may have meant by one that's none listed. A zone listed twice,
// by a checkout here and by the node, is one. Only a zone of plain
// characters is offered, whichever list it came by: the foot and the void
// are told it, and a name with a space in it read there as more words than
// it is.
// Those that end alike are found first and only they are told apart, since
// telling each of 4000 names from every other at each letter of a path he
// types held the line (a council, 2026-12-10).
function nearOf(zone, known) {
    const end = lastStep(zone);
    const alike = known.filter(one => lastStep(one) === end && plain(one));
    return alike.every(one => one === alike[0]) ? alike[0] ?? "" : "";
}

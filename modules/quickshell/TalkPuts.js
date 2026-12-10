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

// A //path of plain characters alone, none parting words or unseen: what
// the zone offered as near his must be (nearOf), since the foot and the
// void are told it. A zone the node lists is his to name whatever its
// letters, so one spaced or marked is said back by told's rule.
const PLAIN_PATH = /^\/\/[\x21-\x7e]+$/u;

// What isn't plain in a word, and the most of one that's said: two of that
// length and the words round them fit the one line the void is told a why
// in (TalkStarts.js's LONGEST_WHY), which cut the zone near his off the end
// of it (a council, 2026-12-10).
const UNPLAIN = /[^\x21-\x7e]/gu;
const MOST_SAID = 60;

// A colon he typed after a word, his keyboard's or the wide one a pasted
// line may bear, whatever plain marks stand after it, a curly quote's
// closing among them: it sets what follows off as the task. Held to the
// marks that close round one, "cell:**" pasted from a note set nothing
// off, and the file its task opened with was put as the place; let run to
// anything but a plain letter or figure, "re:\u00e9" and a colon before an
// ellipsis set a task off too (councils, 2026-12-10).
const SETS_OFF = /[:\uff1a][!-/:-@[-`{-~\u2019\u201d]*$/u;

// How much of a word's end is read for what rounds it: a colon or a mark
// further in than this, behind a run of marks, is none typed after a word.
// Read over the whole word, a pasted run of colons a line long was read
// again from each of them, at every letter typed (a council, 2026-12-10).
const TAIL = 12;

// A face typed against a word, "cell:)" or "cell:-(": its colon is the
// face's eyes and sets nothing off, as a face standing alone sets none
// (MARKS_ALONE). Read as a colon after the thing, "start a cell:) or not?"
// started a paid cell (a council, 2026-12-10). Its eyes his colon or the
// wide one, a nose or a tear or neither, and a mouth of a bracket or a
// stroke: held to five mouths behind his colon, "start a cell:] or not?"
// and "start a cell:') or not?" started one too (a council, 2026-12-10).
// A star and a quote are no mouths, since they close what a note is
// written in.
const FACED = /^[:\uff1a][-'^]?[)(|\\/\][}{><]/u;

// A mark standing alone that is the word before's: one that asks, with what
// stresses it, or a colon. And a word of marks alone that's none of those:
// a face, a dash, an arrow, a picture, whose colon sets no task off, so
// ":)" is no colon typed after a word. His keyboard's marks, and those a
// pasted line may bear: Latin-1's, the dashes, the ellipsis, the arrows and
// the drawn signs, the upright, the wide and the small forms, and the
// pictures with what joins and varies them. Held to his keyboard's, an em
// dash, a picture or a pasted mark that asks was a word where it stood
// alone, and "start a cell now: gate red? \u2014" started a paid cell
// where the same line ending in a hyphen asked (a council, 2026-12-10).
const LONE = /^[?!:\uff1f\uff1a]+$/u;
const PLAIN_MARKS = "!-/:-@[-`{-~";
const PASTED_MARKS = "\u00a1-\u00bf\u00d7\u00f7\u037e\u061f\u2000-\u2bff\u2e00-\u2e7f"
    + "\u3000-\u303f\ufe00-\ufe1f\ufe50-\ufe6f\uff01-\uff0f\uff1a-\uff20\uff3b-\uff40"
    + "\uff5b-\uff65\u{1f000}-\u{1faff}";
const MARKS_ALONE = new RegExp(`^[${PLAIN_MARKS}${PASTED_MARKS}]+$`, "u");

// What ends a place's name where he typed it after one: a comma, a full
// stop, a semicolon, a mark that asks or stresses, or a bracket closing,
// whatever else rounds it. And a bracket opening on the word after, which
// sets that word aside.
const ENDED = /[)\].,;!?][)\]>"'`.,;:!?]*$/u;
const ASIDE = /^[([]/u;

// A word of his as a zone's //path, its ending slashes gone, "" for a word
// that's none: one that doesn't open with //, or is nothing after it. The
// slashes it may end by as he types it are walked off its end: matched as a
// pattern held to the end, a run of slashes further in was read again from
// each of them, over every word at every key (councils, 2026-12-10).
function zoneIn(word) {
    const typed = String(word ?? "");
    let ends = typed.length;
    while (ends > 0 && typed[ends - 1] === "/") {
        ends -= 1;
    }
    const path = typed.slice(0, ends);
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

// Whether `word`, as typed, is a mark standing alone that is the word
// before's (LONE).
function lone(word) {
    return LONE.test(String(word ?? ""));
}

// Whether `word`, as typed, is marks alone and no word (MARKS_ALONE): a
// dash, an arrow, a face, a picture, a mark that asks standing by itself.
function wordless(word) {
    return MARKS_ALONE.test(String(word ?? ""));
}

// Whether `word`, as typed, bears a colon that sets what follows off as the
// task (SETS_OFF): one after a word, or standing alone as the word before's,
// never one in a word of other marks alone (MARKS_ALONE), nor a face's
// (FACED).
function setsOff(word) {
    const typed = String(word ?? "");
    const off = typed.slice(-TAIL).match(SETS_OFF);
    return off !== null && !FACED.test(off[0]) && (lone(typed) || !wordless(typed));
}

// Where the place his words put right after the thing at `thing` of `typed`
// ends: at the first word from the thing on that he typed a colon after,
// `typed.length` where he typed none. What follows a colon is the task, so
// "start a cell in core.nix: //areas/reef/main.rs won't build" puts the
// repository and never the file (a council, 2026-12-10).
function endsAt(typed, thing) {
    for (let at = Math.max(thing, 0); at < typed.length; at += 1) {
        if (setsOff(typed[at])) {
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

// The //path the word at `at` of a `line` (`{ typed, words }`, his words as
// typed and rounded) leads on to past what he calls it, short of `most`,
// "" for none: the word there isn't one, or he ended the name at `at`
// (ENDED) or set the path aside (ASIDE). Read on past any mark but a
// colon, "in core.nix, //areas/reef/main.rs won't build" put the file and
// "in core.nix (//areas/reef is red)" the zone (a council, 2026-12-10).
function ledTo(line, at, most) {
    const next = pastLeads(line.words, at + 1, most);
    const on = next < most ? String(line.words[next]) : "";
    const parted = ENDED.test(String(line.typed[at]).slice(-TAIL))
        || ASIDE.test(String(line.typed[next]));
    return zoneIn(on) === "" || parted ? "" : on;
}

// The last of the words passed over before `at` of `words` as what he calls
// a place (LEADS) that is one of `repos`, "" for none: a repository may be
// named what he calls any, as "checkout" is, and "in the checkout repo"
// names it with another such word after it. Read one word back alone, that
// line started where the session works (a council, 2026-12-10).
function passedOver(words, at, repos) {
    for (let back = at - 1; back >= 0; back -= 1) {
        const word = String(words[back]);
        if (!LEADS.includes(word.toLowerCase())) {
            return "";
        }
        if (repoIn(word, repos)) {
            return word;
        }
    }
    return "";
}

// The word of a `line` put as the place at `at`, short of `most`, by what
// is `listed` (`{ repos, known }`, the repositories' names in small letters
// and the zones'): the word there, "" for none; the //path a listed
// repository there leads to (ledTo), as "in the world zone //areas/reef",
// whatever that path is, so one mistyped is said; where the word there is
// no place, the repository passed over as what he calls one (passedOver);
// and else the listed zone that word leads to, as "in the same zone
// //areas/reef" and after a repository mistyped. Any other path after a
// word that's no repository is the task's. With no listed zone read there,
// those lines started unsaid where the session works (a council,
// 2026-12-10).
function placeAt(line, at, most, listed) {
    const word = at < most ? String(line.words[at]) : "";
    if (zoneIn(word) !== "") {
        return word;
    }
    const on = at < most ? ledTo(line, at, most) : "";
    if (repoIn(word, listed.repos)) {
        return on === "" ? word : on;
    }
    const passed = passedOver(line.words, at, listed.repos);
    if (passed !== "") {
        return passed;
    }
    return listed.known.includes(zoneIn(on)) ? on : word;
}

// Where his words put a place right after the thing they start, at `thing`
// of a `line` (`{ typed, words }`): `{ word, by }`, the word standing there
// and the word that put it, "" for none. With none it's the very next word.
// Past a word that puts one it's the first that isn't whose it is or what
// he calls it (LEADS), or what placeAt reads there of what's `listed`.
// Nothing past `ends` (endsAt) is read, so a colon on the thing, on the
// word that puts or on what he calls it sets all of it off as the task.
function putAfter(line, thing, ends, listed) {
    const words = line.words;
    const lead = String(words[thing + 1] ?? "").toLowerCase();
    if (ends === thing) {
        return { word: "", by: "" };
    }
    if (!PUTS.includes(lead)) {
        return { word: String(words[thing + 1] ?? ""), by: "" };
    }
    const most = Math.min(ends + 1, words.length);
    return { word: placeAt(line, pastLeads(words, thing + 2, most), most, listed), by: lead };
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

// The listed zone of `known` the words of a `line` (`{ typed, words }`) put
// a place at further on than `from`, in the task: the first that stands
// right after "in" or "inside", whose it is or what he calls it between
// them or not (LEADS), "" for none. A colon he typed on any word between
// the two sets the path off from the word, so it's the task's. Weighed by
// the line's first colon alone, "start a cell: the logs are in:
// //areas/reef" put the zone across its second (a council, 2026-12-10).
function putLater(line, from, known) {
    const words = line.words;
    for (let at = from; at < words.length; at += 1) {
        const zone = zoneIn(words[at]);
        const back = beforeLeads(words, at, from);
        const by = String(words[back] ?? "").toLowerCase();
        const apart = line.typed.slice(Math.max(back, 0), at).some(setsOff);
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
// types held the line (a council, 2026-12-10). One longer than is said
// whole (MOST_SAID) is offered as none: cut at its front it named nothing,
// and typed back it started where the session works (a council,
// 2026-12-10).
function nearOf(zone, known) {
    const end = lastStep(zone);
    const alike = known.filter(one => lastStep(one) === end && plain(one));
    const near = alike.every(one => one === alike[0]) ? alike[0] ?? "" : "";
    return near.length <= MOST_SAID ? near : "";
}

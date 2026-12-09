// A line typed on Super+S's talk line that begins a start, as "start a cell to
// review this", which the line starts itself at his Return as a cell of his own
// rather than saying it to the void (Joel, 2026-12-09: "I should not have to type
// post it when I explicitly asked it to review for me"). The void could only pass
// such a line on, and a cell begun from a model's turn is that model's, not his.
// So his Return on the line asks what Start New Work in the cloud asks
// (launcher/Agents.qml's sprout), his words whole as its seed, and the void is
// then told how it went, in the form the void keeps for it (8GYNJ6 [984a4e65]):
// a first line saying it started and the cell's address, or that it failed and
// why, then his words as he typed them and what went with them. Any other line
// goes to the void as it always did. No model reads the line: only how it begins
// decides, and the foot says which before he presses (KP0L6A [e180cbb8]).
// tests/talk-starts.qml holds it to its cases in Qt's own engine.
.pragma library
.import "launcher/Sprouting.js" as Sprouting

// The act a start typed on the line is asked as, among Start New Work's, so how it
// stands is said under a key no row of the launcher's has.
const KEY = "agents:line:start";

// How a line being started is said in the list until the void is told of it.
const STARTING = "starting";

// A word that may lead a start without being part of it.
const POLITE = ["please"];

// The words that begin a start, each as the words it takes, lower-cased.
const VERBS = [["start", "up"], ["spin", "up"], ["start"], ["startup"], ["start-up"],
    ["sprout"], ["spawn"]];

// What a start must name, soon after: a cell or a session, one or several.
const THINGS = ["cell", "cells", "session", "sessions"];

// What may stand between the verb and the thing it starts: how many, and what
// kind of one. Any other word there turns the line elsewhere, so it's the
// void's: "start no cells until I say", "start with session TERN02: ask it
// why it stalled" and "start the session over" each named a cell or a session
// among their first words and were started, a cloud cell of his own from a
// line that was never a task (a council, 2026-12-09).
const KINDS = ["a", "an", "another", "me", "one", "two", "three", "four", "five", "six",
    "new", "fresh", "cloud", "pi"];

// How many, in figures: one or more, so "start 0 cells until I say" forbids as
// "start no cells" does and is the void's (a council, 2026-12-09).
const COUNT = /^[1-9]\d?$/u;

// How many of a line's first words may come before the thing it starts, that
// one counted, so "please spin up a cloud cell" is one and a line that only
// mentions a cell further on isn't.
const WITHIN = 6;

// What rounds a word that isn't part of it, as a comma or a colon after "cell":
// the words that matter are plain letters, read lower-cased.
const ROUND = /^[^a-z0-9]+|[^a-z0-9]+$/gu;

// What parts one word from the next.
const BETWEEN = /\s+/u;

// What rounds a word's end.
const ENDS = /[^a-z0-9]+$/u;

// Whether a word as typed ends by asking, whatever else rounds it: "cell?",
// "cell?!" and a mark standing alone.
function asking(typed) {
    const end = String(typed ?? "").match(ENDS) ?? [""];
    return end[0].includes("?");
}

// Whether a line whose thing to start is its word `at` asks rather than tells:
// the thing asks, a mark alone follows it ("start a cell ?"), or the whole line is
// only how it begins and ends by asking ("start a cell now?"). A longer line that
// asks further on is a start whose task is a question ("start a cell: is the gate
// red?").
function asks(typed, at) {
    const next = String(typed[at + 1] ?? "");
    return asking(typed[at]) || (next !== "" && next.replace(ROUND, "") === "" && asking(next))
        || (typed.length <= WITHIN && asking(typed[typed.length - 1]));
}

// Whether `text` begins a start: its first word, or its second after a polite
// one, is a verb that starts, and the first word after it that isn't how many
// or what kind (KINDS) is a cell or a session, among its first WITHIN words and
// not asked as a question ("start a cell? or wait", `asks`). Only how it begins
// is read, never what it goes on to say.
function begins(text) {
    const typed = String(text ?? "").trim().toLowerCase().split(BETWEEN);
    const words = typed.slice(0, WITHIN).map(word => word.replace(ROUND, ""));
    const from = POLITE.includes(words[0]) ? 1 : 0;
    const verb = VERBS.find(one => one.every((word, at) => words[from + at] === word));
    if (verb === undefined) {
        return false;
    }
    const after = from + verb.length;
    const thing = words.findIndex((word, at) => at >= after && !KINDS.includes(word)
        && !COUNT.test(word));
    return thing >= 0 && THINGS.includes(words[thing]) && !asks(typed, thing);
}

// Whether `folder` is `under` or inside it.
function inside(folder, under) {
    return folder === under || folder.startsWith(`${under}/`);
}

// The folder a Start New Work act's key names, "" where it's no act at a folder.
const AT_FOLDER = /^verb:agents:start-new-work:(?:in|cloud):(\/.*)$/u;

// The place a start typed on the line begins at, by the name another machine
// finds it by, each his own choice and none a guess (KP0L6A [67191f00]): where
// the pi session he said it over works, `session` its record's `{ cwd, repo }`
// or null, the deepest of `wheres` (Cloud.js's wheres, each `{ folder, start }`)
// holding its folder, else the one its repository names; else the place he last
// started work in from Start New Work, the newest of `made` (StartSaid.js's
// made) whose act was at a folder still listed; else "", which starts nothing.
function placeOf(session, made, wheres) {
    const rows = Array.isArray(wheres) ? wheres : [];
    const cwd = String(session?.cwd ?? "");
    const holding = rows.filter(row => cwd !== "" && inside(cwd, String(row.folder)))
        .sort((one, other) => String(other.folder).length - String(one.folder).length)[0];
    const repo = String(session?.repo ?? "");
    const named = holding ?? rows.find(row => repo !== "" && row.start === repo);
    if (named !== undefined) {
        return String(named.start);
    }
    const folders = (Array.isArray(made) ? made : [])
        .map(one => String(one?.key ?? "").match(AT_FOLDER)).filter(found => found !== null)
        .map(found => found[1]).reverse();
    for (const folder of folders) {
        const row = rows.find(one => one.folder === folder);
        if (row !== undefined) {
            return String(row.start);
        }
    }
    return "";
}

// The place Agents is asked to start at: the one the foot `named` as he pressed
// Return, else the one worked out `now` that the places are heard. Worked out
// again when asked, up to its patience later, a start could begin somewhere the
// foot never named (a council, 2026-12-09).
function placeAsked(named, now) {
    const said = String(named ?? "");
    return said !== "" ? said : String(now ?? "");
}

// What the foot says over a line that begins a start, ahead of his Return, in
// `words` (the line's own): that Return starts it and in which `place`, the
// name placeOf gave, since the place is worked out and none of it typed; with
// none, that it starts while the places are `coming`, asked or never yet heard;
// else that nothing would, and whether for want of the places' list, of a
// session to say it over (the places `listed`), or, said `over` one, of a
// listed place that session works in: told to say it over a session's window
// while he was over one, he had nothing left to try (Joel's first start,
// 2026-12-09, over a hosted session, whose folder is his home).
function saidAhead(place, { coming, listed, over }, words) {
    if (place !== "") {
        return String(words?.startsIn ?? "").replace("{place}", () => place);
    }
    if (coming) {
        return String(words?.starts ?? "");
    }
    if (!listed) {
        return String(words?.startsUnlisted ?? "");
    }
    return String((over ? words?.startsUnread : words?.startsNowhere) ?? "");
}

// Why a start with no place to begin at didn't start, as the void is told it,
// in `words`: Agents' own why where the places weren't listed (`unlisted`),
// else, said `over` a session, that it works in no place listed, else that it
// was said over none.
function whyNowhere({ over, unlisted }, words) {
    if (String(unlisted ?? "") !== "") {
        return String(words?.startUnlisted ?? "").replace("{why}", () => String(unlisted));
    }
    return String((over ? words?.startUnread : words?.startUnplaced) ?? "");
}

// The shape of a mesh address, as launcher/Sprouting.js reads one. The void is
// told the address under his name, on a line it reads before his words, so one
// a session gives in any other shape, as with a line break in it, is never said
// (HBZALA [b5b7f73f]): the start then stands as one with nothing to find it by.
const ADDRESS = /^[A-Z0-9]{1,12}$/u;

// What parts two words on a line yet is neither a space nor seen: a tab and the
// next line character, both control characters, and Unicode's line and
// paragraph separators, which nothing here ends a line at though a reader of
// the words may.
const PARTING = /[\t\u0085\u2028\u2029]/gu;

// One line of a seed as the words seen in it: what parts its words a space,
// then its format, blank and control characters left out, as a link's offered
// words are read (Sprouting.offered). A tab went with the controls, so
// tab-indented code and a table's columns reached the cell with their words
// run together (a council, 2026-12-09).
function seedLine(line) {
    return Sprouting.uncontrolled(Sprouting.unformatted(
        String(line ?? "").replace(PARTING, " ")));
}

// The rows that go into a start's seed with his words, of `rows` as the line
// shows them (TalkLine.js's shownRows): each as it is but for the words it
// sends, every line of them read by seedLine, which drops what's never seen. A
// window or a page writes its own title, and the seed is the opening words of a
// cell that stands as him.
function seedRows(rows) {
    return (Array.isArray(rows) ? rows : []).map(row => Object.assign({}, row,
        { sent: String(row.sent ?? row.text ?? "").split("\n").map(seedLine).join("\n") }));
}

// Whether what Agents says on the line's key (`how`, its sproutStood) is of the
// start the line asked, `held` the hold that one started under, "" until it
// has. Every start typed here is asked on the one key, so one that ended
// unanswered and came up late was told as the next line's: its address, under
// words it wasn't started by, and the next one's own end then told to nobody
// (a council, 2026-12-09). A session come up, or lost, names the hold it
// started under and is the line's only by that hold; how the ask itself ended
// is the line's while it holds none yet, since Agents asks one at a time.
function mine(how, held) {
    const under = String(how?.held ?? "");
    const later = how?.up === true || (how?.started !== true && under !== "");
    return later ? held !== "" && under === held : held === "";
}

// How the start stands once Agents says `how` of it (its sproutStood), in
// `words` (the line's own): null while its session is still coming up, since
// the node's answer names a machine and a hold but no address; `{ started:
// true, address }` once it's up, by the address it goes by then; else
// `{ started: false, why }`, the why it was refused or lost by, or that it
// started with nothing to find its session by.
function stood(how, words) {
    if (how?.started !== true) {
        return { started: false, why: String(how?.why ?? "") };
    }
    const address = typeof how.address === "string" ? how.address : "";
    if (how.up === true && ADDRESS.test(address)) {
        return { started: true, address };
    }
    if (how.up !== true && String(how.held ?? "") !== "") {
        return null;
    }
    return { started: false, why: String(words?.startUnnamed ?? "")
        .replace("{machine}", () => String(how.machine ?? "")) };
}

// The most of a why the void is told, in characters: a few words, never a page.
const LONGEST_WHY = 200;

// A why on one line, as the first line of what the void is told must be.
function oneLine(why) {
    const said = String(why ?? "").replace(/\s+/gu, " ").trim();
    return said.length <= LONGEST_WHY ? said : `${said.slice(0, LONGEST_WHY - 1).trim()}\u2026`;
}

// What the void is told of a line the launcher started or couldn't, `stands`
// as stood gives it and `sent` his words with what went with them
// (TalkLine.js's said), never changed: the first line is the void's to read,
// `started` and the cell's address or `start failed:` and why, and the rest
// is his, byte for byte.
function told(stands, sent) {
    const first = stands.started ? `started ${stands.address}`
        : `start failed: ${oneLine(stands.why)}`;
    return `${first}\n${sent}`;
}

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
.import "TalkPuts.js" as Puts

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

// How many words after the thing a line starts may still be only how it
// begins, as "now" and "or not yet": a mark on a fourth asks about its task.
const AFTER = 3;

// A line of so few words in all is only how it begins, however they fall.
const SHORT = 6;

// Whether a word as typed ends with `mark` among what rounds it.
function endsBy(typed, mark) {
    const end = String(typed ?? "").match(ENDS) ?? [""];
    return end[0].includes(mark);
}

// Whether a word as typed ends by asking, whatever else rounds it: "cell?",
// "cell?!" and a mark standing alone.
function asking(typed) {
    return endsBy(typed, "?");
}

// His words `typed` with each mark standing alone joined to the word before
// it, so "start a cell or not yet ?" asks as "yet?" does.
function joined(typed) {
    const said = [];
    for (const word of typed) {
        if (said.length > 0 && word.replace(ROUND, "") === "") {
            said[said.length - 1] += word;
        } else {
            said.push(word);
        }
    }
    return said;
}

// Whether a line whose thing to start is its word `at` asks rather than tells:
// the thing asks, or a word after it does that's still how the line begins,
// one of the AFTER next or any in a line of SHORT words, whatever leads the
// thing: counted from the line's first word, "please spin up a cloud cell or
// not yet?" started a paid cell, and so did "start a cell now? or wait", read
// at its last word alone (a council, 2026-12-10). What a colon sets off is the
// task (TalkPuts.js's endsAt), and a task that asks is still a start, as is
// one that asks further on. A question that starts a paid cell costs more than
// a short task the void is asked to start, so where a line may ask, it asks.
function asks(typed, at) {
    const said = joined(typed);
    const reach = said.length <= SHORT ? said.length : at + AFTER;
    return asking(said[at])
        || said.slice(at + 1, Math.min(Puts.endsAt(said, at), reach) + 1).some(asking);
}

// Where the thing a line starts stands among its words `typed`, lower-cased
// as typed, or -1 for a line that starts none: its first word, or its second
// after a polite one, is a verb that starts, and the first word after it that
// isn't how many or what kind (KINDS) is a cell or a session, among its first
// WITHIN words.
function thingIn(typed) {
    const words = typed.slice(0, WITHIN).map(word => word.replace(ROUND, ""));
    const from = POLITE.includes(words[0]) ? 1 : 0;
    const verb = VERBS.find(one => one.every((word, at) => words[from + at] === word));
    if (verb === undefined) {
        return -1;
    }
    const after = from + verb.length;
    const thing = words.findIndex((word, at) => at >= after && !KINDS.includes(word)
        && !COUNT.test(word));
    return thing >= 0 && THINGS.includes(words[thing]) ? thing : -1;
}

// Whether `text` begins a start: it names a thing to start (thingIn) and
// isn't asked as a question ("start a cell? or wait", `asks`). Only how it
// begins is read, never what it goes on to say.
function begins(text) {
    const typed = String(text ?? "").trim().toLowerCase().split(BETWEEN);
    const thing = thingIn(typed);
    return thing >= 0 && !asks(typed, thing);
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

// What may round a place's name in his words and is no part of it.
const ROUND_PLACE = /^[("'`[<]+|[)\]>"'`.,;:!?]+$/gu;

// The names of the zones among the node's `places`, as launcher/Wheres.js's
// listable left them (`{ kind, name }`): what the node calls a zone and
// names by a //path, which another machine finds by that name alone. In the
// Cloud's rows leave out a zone two checkouts here share, which its folder
// names there (Wheres.js's wheres), so his words are held to these as well.
// Any the node lists is one he may name outright; which of them is offered
// as the zone near his is TalkPuts.js's nearOf's to say.
function zonesNamed(places) {
    return (Array.isArray(places) ? places : [])
        .filter(one => one?.kind === "zone" && Puts.zoneIn(one.name) === one.name)
        .map(one => one.name);
}

// What his words name as the place a start begins at, `{ place, named, near
// }`: `named` what they said, "" for nothing; `place` the one of `wheres`
// (Cloud.js's wheres, each `{ start }`) that is, "" where none is; and
// `near`, where none is, the one zone listed that ends as his does, "" for
// none or several. They name one only where they put it as the place, never
// by a path or a name that only stands in the task: read wherever it stood,
// a file's path or a link in the task stopped a start that had a place, and
// a repository's name after any "in" moved one ("in the world", a council,
// 2026-12-10). So a //path names it right after the thing they start, a word
// that puts a place and whose it is between or not (TalkPuts.js's putAfter),
// whatever its shape, so one mistyped is said and never started somewhere
// else; a repository of `wheres` names it there after "in" alone, since a
// plain word is a place's name only by that list; and further on, only a
// zone that's listed, right after "in" or "inside" (putLater). The node starts
// only at a place it lists (KP0L6A [9aba57d9]), a zone never checked out
// here among them, so a //path that is none of `wheres` nor of `zones`, the
// node's own names for them (zonesNamed), is no place, unless it's the
// shape of one and the node's list was `cut` short (launcher/Wheres.js's
// heard) and may want it, which the node is then left to say. A zone two
// checkouts hold is passed by its name alone, and the node begins it in the
// checkout whose folder sorts first (KP0L6A [de459e3c]). A line that starts
// nothing names no place, and what a colon sets off is all task, after the
// thing or after the place: "start a cell: //areas/reef/main.rs won't
// build" put none (TalkPuts.js's endsAt).
// What's named and isn't a place is kept as it's said (TalkPuts.js's told).
// Said over Slack, a start whose words named its zone's //path outright was
// told to say which repository (Joel's, 2026-12-09 22:58Z).
function placeSaid(text, wheres, cut, zones) {
    const typed = String(text ?? "").trim().split(BETWEEN);
    const words = typed.map(word => word.replace(ROUND_PLACE, ""));
    const thing = thingIn(typed.map(word => word.toLowerCase()));
    if (thing < 0) {
        return { place: "", named: "", near: "" };
    }
    const starts = (Array.isArray(wheres) ? wheres : []).map(row => String(row.start));
    const known = starts.filter(one => one.startsWith("//"))
        .concat(Array.isArray(zones) ? zones : []);
    const repos = starts.filter(one => !one.startsWith("//")).map(one => one.toLowerCase());
    const ends = Puts.endsAt(typed, thing);
    const put = Puts.putAfter(words, thing, ends, repos);
    const zone = Puts.zoneIn(put.word);
    if (zone !== "") {
        if (known.includes(zone) || (cut === true && Puts.shaped(zone))) {
            return { place: zone, named: zone, near: "" };
        }
        return { place: "", named: Puts.told(zone), near: Puts.told(Puts.nearOf(zone, known)) };
    }
    const said = put.by === "in" ? put.word.toLowerCase() : "";
    const repo = starts.find(one => said !== "" && !one.startsWith("//")
        && one.toLowerCase() === said);
    const later = repo ?? Puts.putLater(words, thing + 2, known, ends);
    return { place: later, named: later, near: "" };
}

// The place a start begins at, as placeSaid gives one: the one his words
// name, his choice said outright; where they name none, the one placeOf
// works out from the `session` it's said over and the starts he `made`; and
// where they name one that's no place listed, none, never somewhere else he
// didn't say.
function placeBy({ text, session, made }, wheres, cut, zones) {
    const said = placeSaid(text, wheres, cut, zones);
    return said.named !== "" ? said
        : { place: placeOf(session, made, wheres), named: "", near: "" };
}

// Where a session works as it stood when read, `{ cwd, repo }` of its
// `presence`, null for none: kept at his Return, since a session writes its
// own presence and one that moved between his Return and the ask chose which
// of his repositories a cell standing as him opened in (a council,
// 2026-12-09).
function worked(presence) {
    return presence === null || presence === undefined ? null
        : { cwd: String(presence.cwd ?? ""), repo: String(presence.repo ?? "") };
}

// Whether the foot stands on a places ask that failed (`ahead`, aheadOf's):
// the line then asks again while it stands, so it says a start once the node
// answers rather than holding a failure no longer true until he Returns into
// it (a council, 2026-12-09).
function failed(ahead) {
    return String(ahead?.unlisted ?? "") !== "";
}

// What the foot goes by over a line that begins a start: the `place` placeOf
// gave, whether it's said `over` a session, and how the places stand, of how
// many Agents holds (`places`), whether they're being asked for (`asking`) or
// were since the launcher opened (`asked`), and why the last ask listed none
// (`unlisted`, which counts only while none is held, the last list staying
// through an ask that fails). They are `coming` while asked for or never yet
// asked, and `none` once an ask is answered with no place: read as coming for
// good, the foot said a cell starts where nothing would (a council,
// 2026-12-09). With no place, it keeps what his words `named` that isn't one
// and the listed zone `near` it (placeSaid's).
function aheadOf(place, over, { places, asking: stillAsked, asked, unlisted, named, near }) {
    const listed = places > 0;
    const why = listed ? "" : String(unlisted ?? "");
    const unheard = !listed && why === "";
    const coming = stillAsked === true || (unheard && asked !== true);
    const at = String(place ?? "");
    return { place: at, over: over === true, listed, coming,
        none: unheard && !coming, unlisted: why,
        named: at === "" ? String(named ?? "") : "", near: at === "" ? String(near ?? "") : "" };
}

// What a start goes by where nothing says how the places stood: no place, and
// the places never heard, so its why is to say it again.
const UNSAID = { place: "", over: false, listed: false, coming: true, none: false,
    unlisted: "" };

// The place Agents is asked to start at, and what says so (`by`), null while
// the start still waits: the one the foot named as he pressed Return (`kept`,
// aheadOf's as it stood then, null where the foot said nothing), asked once
// the cloud's `offers` are heard; where the foot said nothing would start,
// none, at once, so a Return the foot answered ahead never starts a cell
// somewhere it didn't name; and where it said the places were coming, the one
// worked out `now` (aheadOf's again) once the places are heard too, which is
// once `now` says they're no longer coming: the one reading the foot goes by,
// where a second one kept here told him they weren't heard in time before any
// time had run. Heard with no place to begin at, it's none at once: nothing
// the cloud offers would change that, and waiting on it he read "starting"
// for most of a minute before the no. Its patience run out, it's asked
// `anyway`. Worked out again at every ask, a start began somewhere the foot
// never named; and with no record of what the foot said it begins nowhere,
// where read as places coming it began wherever was worked out later (a
// council, 2026-12-09).
function askedAt(kept, { offers, anyway }, now) {
    if (kept === null || kept === undefined) {
        return { place: "", by: UNSAID };
    }
    const named = String(kept.place ?? "");
    if (named !== "") {
        return offers || anyway ? { place: named, by: kept } : null;
    }
    if (kept.coming !== true) {
        return { place: "", by: kept };
    }
    const by = now ?? UNSAID;
    const heard = by.coming !== true;
    const place = String(by.place ?? "");
    if (heard && place === "") {
        return { place, by };
    }
    return (offers && heard) || anyway ? { place, by } : null;
}

// What the foot says over a line that begins a start, ahead of his Return, in
// `words` (the line's own): that Return starts it and in which `place`, the
// name placeOf gave, since the place is worked out and none of it typed; with
// none, that it starts while the places are `coming`, asked or never yet heard;
// else that nothing would, and whether for want of the places' list, of any
// place in it (`none`), of a session to say it over (the places `listed`), or,
// said `over` one, of a listed place that session works in: told to say it
// over a session's window while he was over one, he had nothing left to try
// (Joel's first start, 2026-12-09, over a hosted session, whose folder is his
// home).
// Where his words named a place that's none listed, it says that, and the
// listed zone near it where there's one, ahead of anything about a session:
// he said where, so what he needs is the name that would have worked.
function saidAhead(place, { coming, listed, over, none, named, near }, words) {
    if (place !== "") {
        return String(words?.startsIn ?? "").replace("{place}", () => place);
    }
    if (coming) {
        return String(words?.starts ?? "");
    }
    if (!listed) {
        return String((none ? words?.startsNone : words?.startsUnlisted) ?? "");
    }
    if (String(named ?? "") !== "") {
        return unlistedSaid(words?.startsUnknown, words?.startsUnknownNear, { named, near });
    }
    return String((over ? words?.startsUnread : words?.startsNowhere) ?? "");
}

// Where the words that say a place is none listed take its name and the
// zone near it.
const SLOTS = /\{place\}|\{near\}/gu;

// That the place his words `named` is none listed, in `plain`, or in
// `offering` where a listed zone is `near` it: each filled in one pass, so a
// name he typed that holds the other's mark is said as he typed it.
function unlistedSaid(plain, offering, { named, near }) {
    const close = String(near ?? "");
    return String((close === "" ? plain : offering) ?? "")
        .replace(SLOTS, slot => slot === "{place}" ? String(named) : close);
}

// Why a start with no place to begin at didn't start, as the void is told it,
// in `words`: Agents' own why where the places weren't listed (`unlisted`),
// that none is listed where the node answered with `none`, that they weren't
// heard in time where they were still `coming` as its patience ran out (said
// over a session, it blamed a session weighed against no list: a council,
// 2026-12-09), that the place his words `named` is none listed, and which
// zone is `near` it, else, said `over` a session, that it works in no place
// listed, else that it was said over none.
function whyNowhere({ over, unlisted, none, coming, named, near }, words) {
    if (String(unlisted ?? "") !== "") {
        return String(words?.startUnlisted ?? "").replace("{why}", () => String(unlisted));
    }
    if (none) {
        return String(words?.startNone ?? "");
    }
    if (coming) {
        return String(words?.startUnheard ?? "");
    }
    if (String(named ?? "") !== "") {
        return unlistedSaid(words?.startUnknown, words?.startUnknownNear, { named, near });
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
const PARTING = /[\t\v\f\r\u0085\u2028\u2029]/gu;

// One line of a seed as the words seen in it: what parts its words a space,
// then its format, blank and control characters left out, as a link's offered
// words are read (Sprouting.offered). A tab went with the controls, so
// tab-indented code and a table's columns reached the cell with their words
// run together (a council, 2026-12-09).
function seedLine(line) {
    return Sprouting.uncontrolled(Sprouting.unformatted(
        String(line ?? "").replace(PARTING, " ")));
}

// Where a row's words break into lines: a carriage return before the line
// feed is the break's own, where read as parting two words it left each line
// of a row written that way ending in a space (a council, 2026-12-09).
const LINE_BREAK = /\r?\n/u;

// The rows that go into a start's seed with his words, of `rows` as the line
// shows them (TalkLine.js's shownRows): each as it is but for the words it
// sends, every line of them read by seedLine, which drops what's never seen. A
// window or a page writes its own title, and the seed is the opening words of a
// cell that stands as him.
function seedRows(rows) {
    return (Array.isArray(rows) ? rows : []).map(row => Object.assign({}, row,
        { sent: String(row.sent ?? row.text ?? "").split(LINE_BREAK).map(seedLine)
            .join("\n") }));
}

// Whether what Agents says on the line's key (`how`, its sproutStood) is of the
// start the line asked, `held` the hold that one started under and `machine`
// the machine holding it, each "" until it has. Every start typed here is
// asked on the one key, so one that ended unanswered and came up late was told
// as the next line's: its address, under words it wasn't started by, and the
// next one's own end then told to nobody (a council, 2026-12-09). A session
// come up, or lost, names the hold it
// started under and is the line's only by that hold, on the `machine` it was
// held on wherever both name one, as Agents tells its starts apart, since two
// machines may each give a hold the same name; how the ask itself ended is the
// line's while it holds none yet, since Agents asks one at a time.
function mine(how, { held, machine }) {
    const under = String(how?.held ?? "");
    const later = how?.up === true || (how?.started !== true && under !== "");
    const on = String(how?.machine ?? "");
    const there = on === "" || machine === "" || on === machine;
    return later ? held !== "" && under === held && there : held === "";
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

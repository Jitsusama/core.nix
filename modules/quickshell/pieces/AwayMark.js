// What the Marked Away piece says of its mark (MarkedAway.qml), worked
// out here, where a case reaches it (tests/away-mark.qml).
.pragma library
.import "../When.js" as When

// How far ahead of now a mark's time may read and still be one: a
// minute. The piece reads its line against its clock's minute or the time
// as the line is made, whichever is later (`reading` below), so a mark is
// ahead only by two clocks read a moment apart, and the minute is slack
// over that. Past it the time is a wrong clock's, and "since tomorrow" is
// true of nothing.
const AHEAD = 60000;

// The piece's own words, said where the vocabulary gives none: what the
// mark holds among them, since a vocabulary a machine sets whole, written
// before a word was, left the row saying nothing of it (a council,
// 2026-12-12). `outside` is what a walk from outside is told of the
// press it may not make (the press's `said`), and the last four are the
// drawer's sentences (the mark's `tells`): with none of its own the
// drawer of a mark whose node hadn't answered said nothing of that, and
// so vouched for a mark that may have come off (a later council, that
// day). Each is the shipped vocabulary's word, letter for letter, which a
// case holds (tests/marked-away.qml).
const OWN = {
    on: "on",
    since: "since {when}",
    yesterday: "yesterday",
    holds: "no bell rings and no message knocks, but for your safe word",
    soundless: "no bell rings, and this machine has no knock sound set, so not even your "
        + "safe word knocks",
    asking: "saying you're back",
    told: "said back, waiting for this machine's node to say so",
    refused: "still on: the press didn't take it off",
    outside: "the launcher says you're back at your own Return on Say You're Back, or by ten "
        + "minutes back at your keys \u00b7 nothing asked from outside does: a session takes "
        + "the mark off when you tell it you're back",
    unheard: "This machine's node hasn't answered, so the mark is as it was last read and "
        + "may have come off since.",
    off: "The usual way to take the mark off is to tell a session on this machine you're "
        + "back.",
    press: "Say You're Back takes the mark off for every session on this machine. Ten "
        + "minutes back at your keys takes it off too.",
    fault: "The press went wrong by the launcher's own fault, which its journal names."
};

// What a press became, by what the door exited with (the harness's
// scripts/pi-here.ts): 0 marked him back, 20 marked nothing and said
// why, and 21 is a machine that keeps no mark, which is offered no press
// again. Anything else is a fault of ours: 2 is the door asked wrongly,
// 64 say-back asked wrongly, and the rest a program that couldn't run.
const KINDS = { 0: "back", 20: "refused", 21: "never" };

// What an older door exited with for those two, before they had numbers
// of their own: 1 and 3. Node itself ends 1 where the door never ran (a
// parse error, a throw, a file that isn't there), so a crash read as the
// door's refusal, its last line said in the drawer as why (a council,
// 2026-12-12). They are the door's only under its name: each of its
// refusals writes stderr one line that opens so and nothing after, and
// the door catches no error it didn't expect, so a throw is node's own,
// its version line last (XL4N3E read the door at both and ran it,
// 2026-12-13). They go once no machine keeps a door from before the
// harness's 81b3f8f9, the first that ends 20 and 21.
const OLDER = { 1: "refused", 3: "never" };
const DOORS = /^pi-here:\s/;

// What say-back ends with where it found no door to ask, said with its
// line as a refusal is. It is say-back's only where the last line
// stderr bore that says anything opens as its line of a door that isn't
// there does (ABSENT; ../say-back.sh writes it, and
// tests/say-back-marks-first.sh holds it whole and reads this pattern
// from this file to put to it, so it stays on the one line and
// between its slashes): the door's every exit
// passes through say-back as it is, and 69 is any command's for what it
// needs not answering, so by the number alone a door that ended so
// would have the row forget a door that stands there (a council,
// 2026-12-13). By say-back's name alone it did too: say-back writes
// under that name that it couldn't mark someone at the keys, before it
// runs the door, and a door that then ended 69 in silence left that
// line the last (a later council, that day).
const NO_DOOR = 69;
const ABSENT = /^say-back:\s+this machine's pi has no door\b/;

// The word the row's note says for what a press became: a press that
// took nothing off says so whatever stopped it, and the drawer says why.
const NOTED = { back: "told", refused: "refused", never: "refused", fault: "refused" };

// The most of a door's line that is kept. The door's longest, a refusal
// naming a path, runs to some 330 characters. And the most of what a
// fault left, which is every line: a stack of node's runs to some twenty
// lines of eighty. The door reads no credential and is handed none in
// its arguments, so what a throw of its leaves is a path, a line of its
// source and a stack; what it inherits from the account that runs it,
// it doesn't print (XL4N3E's reading of the door, 2026-12-13).
const LINE_AT_MOST = 480;
const FAULT_AT_MOST = 2000;

// How many lines back from a stream's end a press's line is looked
// for. The door says one line and say-back one before it; a door that
// wrote lines without end that say nothing had each walked (a council,
// 2026-12-13).
const BACK_AT_MOST = 40;

// What the journal says of a fault beside what its program left. Where
// the cut left some of it unread, only what was read is said to say
// nothing: the words a fault left may lie past it (a council,
// 2026-12-13).
const SILENT = "it left nothing on stderr or stdout";
const UNSAID = "no character a line says in what it left";
const UNREAD = "no character a line says in the first two thousand it left";
const SIGNALLED = "a signal ended it";

// What the journal says of a press whose door said no line: a line
// that ended at its colon told nobody whether the door was silent or
// its line was lost (a council, 2026-12-13). And of one whose last
// lines say nothing, which is neither.
const LINELESS = "it said no line";
const WORDLESS = "its last lines hold no character a line says";

// The name a program opens its line with: the door's, and say-back's.
// A line is trimmed before it is read, so a name with nothing after it
// ends at its colon, and is a name all the same: read only with a space
// after, it was a line that said something (a council, 2026-12-13).
const NAMED = /^(pi-here|say-back):(\s+|$)/;

// One of the vocabulary's words, or the piece's own where it gives none
// or an empty one.
function own(said, name) {
    const given = said?.[name];
    return typeof given === "string" && given !== "" ? given : OWN[name];
}

// The words a line is said in: the vocabulary's (`said`, the mark's
// `said` in launcher/words/on.json), and the piece's own for each it
// leaves out or leaves empty, as a vocabulary a machine sets whole, written
// before these words, does. An empty word for yesterday is how When.js's
// day says today, so with none last night's mark read as tonight's, and a
// mark with no time had no side at all (a council, 2026-12-12).
function words(said) {
    return { on: own(said, "on"), since: own(said, "since"), yesterday: own(said, "yesterday") };
}

// The sentences the drawer says (`given`, the mark's `tells` in
// launcher/words/on.json), and the piece's own for each it leaves out.
function tells(given) {
    return {
        unheard: own(given, "unheard"),
        off: own(given, "off"),
        press: own(given, "press"),
        fault: own(given, "fault")
    };
}

// The time a mark is read against: the clock's minute (`clockAt`) or
// the time as the line is made (`madeAt`), whichever is later, and the
// second alone where the clock gave no time. A mark said before a late
// tick, or in the minute after the machine wakes, was further ahead of
// the clock's old reading than a mark may be, and said only "on"; and
// the later of a time and none is none, so a clock with no time to give
// threw away the one in hand and was then blamed in the journal (two
// councils, 2026-12-12).
function reading(clockAt, madeAt) {
    return Number.isFinite(clockAt) ? Math.max(clockAt, madeAt) : madeAt;
}

// The lines a stream bore that say anything, each trimmed.
function lines(stream) {
    return String(stream ?? "").split("\n").map(one => one.trim()).filter(one => one !== "");
}

// The characters no line says as written, each range by its first and
// its last. They are what Unicode says is ignored where it can't be
// drawn (Default_Ignorable_Code_Point: the soft hyphen, the marks that
// turn the way text reads, which can make a line seem to say what it
// doesn't, those of no width, the fillers, the selectors that choose a
// form of the character before them, and the tag characters, which lie
// past the first plane), and beside them the controls of either set,
// the separators that break a line where no newline is, half a pair
// with no other half, the marks set round an annotation, the
// characters Unicode keeps for no text, the controls of the
// hieroglyphs and the blank the braille cells open with. The engine
// reads no property of a character, so the list is kept by hand (a
// council and HBZALA, 2026-12-13; two later councils that day found
// the list one character deep and read by half a pair, then eight
// ranges short of the property it follows).
const UNPLAIN = [[0, 31], [127, 159], [0xad, 0xad], [0x34f, 0x34f], [0x61c, 0x61c],
    [0x115f, 0x1160], [0x17b4, 0x17b5], [0x180b, 0x180f], [0x200b, 0x200f], [0x2028, 0x202e],
    [0x2060, 0x206f], [0x2800, 0x2800], [0x3164, 0x3164], [0xd800, 0xdfff], [0xfdd0, 0xfdef],
    [0xfe00, 0xfe0f], [0xfeff, 0xfeff], [0xffa0, 0xffa0], [0xfff0, 0xfffb], [0xfffe, 0xffff],
    [0x13430, 0x1343f], [0x1bca0, 0x1bca3], [0x1d173, 0x1d17a], [0xe0000, 0xe0fff]];

// Whether a character (`code`, the whole of it and not half a pair) is
// none a line says as written.
function unplain(code) {
    return UNPLAIN.some(range => code >= range[0] && code <= range[1]);
}

// A line in plain characters, each other said as a space. It is walked
// by whole characters, a pair read as the one it makes, so half of one
// that a cut left is said as a space too.
function plain(text) {
    let said = "";
    let at = 0;
    while (at < text.length) {
        const high = text.charCodeAt(at);
        const low = text.charCodeAt(at + 1);
        const paired = high >= 0xd800 && high <= 0xdbff && low >= 0xdc00 && low <= 0xdfff;
        const code = paired ? 0x10000 + (high - 0xd800) * 0x400 + (low - 0xdc00) : high;
        const next = at + (paired ? 2 : 1);
        said += unplain(code) ? " " : text.slice(at, next);
        at = next;
    }
    return said.trim();
}

// Whether a press found no door to ask, by its exit (`code`) and the
// last line stderr bore that says anything (`last`). It is asked here
// alone, for the kind and for what the row forgets: read from the exit
// again where the row is told, the two agreed only while no table gave
// 69 a kind (a council, 2026-12-13).
function doorless(code, last) {
    return code === NO_DOOR && ABSENT.test(last);
}

// The kind of what a press became, by its exit (`code`) and the last
// line stderr bore that says anything (`last`). An exit that names a member every object
// has, as "constructor" does, is a fault like any other unknown.
function kindOf(code, last) {
    const named = KINDS[String(code)];
    if (typeof named === "string") {
        return named;
    }
    if (doorless(code, last)) {
        return "refused";
    }
    const older = DOORS.test(last) ? OLDER[String(code)] : undefined;
    return typeof older === "string" ? older : "fault";
}

// The lines of a stream (`left`) that say anything, each made plain, as
// far as the two thousand characters reach. Only what is kept is made
// plain: a program that wrote without end before it failed had every
// character walked for the two thousand kept (a council, 2026-12-13).
// A line that says nothing spends its room all the same, or lines of
// it without end would each be walked. Each line kept is cut to the
// room left, so the whole needs no cut after.
function keeping(left) {
    const kept = [];
    let room = FAULT_AT_MOST;
    for (const one of left) {
        if (room <= 0) {
            break;
        }
        const its = plain(one.slice(0, room));
        if (its !== "") {
            kept.push(its);
        }
        room -= one.length + 3;
    }
    return kept;
}

// What one stream of a fault's (`left`) tells: every line it bore that
// says anything, as the program wrote each, its name kept, and cut
// with the whole length said, or that what was read of it says
// nothing; and whether it counts among what is told, as a stream does
// whose lines say something or whose cut left some of it unread, where
// the words a fault left may lie. The cut and its length count what the
// program wrote, so a character said as a space is among them.
function streamed(left) {
    const kept = keeping(left);
    const length = left.reduce((sum, one) => sum + one.length, 3 * Math.max(0, left.length - 1));
    const cut = length > FAULT_AT_MOST;
    const its = kept.length > 0 ? kept.join(" | ") : UNREAD;
    const text = cut ? `${its} (cut, of ${length} characters)` : its;
    return { counts: kept.length > 0 || cut, text };
}

// What a fault left, for the journal alone: what stderr tells
// (`failed`), then what stdout does (`said`), said as stdout's where
// both tell. One stream was said once and the other dropped: chosen by
// its count of lines, a bell alone on stderr dropped stdout's words (a
// council, 2026-12-13), and chosen by which spoke first, a door's
// reason on stdout was dropped under say-back's line on stderr, and a
// stream passed over was dropped though the cut left most of it unread
// (a later council, that day). That it left nothing, where it did,
// since a line that ended at its colon told nobody so, or that what it
// left says nothing once made plain, a line of that kind among others
// passed by; and first that a signal ended it (`signalled`), which
// tells no exit of the program's. The last line of a crash of node's
// is its version.
function faulted(failed, said, signalled) {
    const parts = [streamed(failed), streamed(said)].filter(one => one.counts)
        .map(one => one.text);
    let all = failed.length + said.length === 0 ? SILENT : UNSAID;
    if (parts.length === 2) {
        all = `${parts[0]}; stdout: ${parts[1]}`;
    } else if (parts.length === 1) {
        all = parts[0];
    }
    return signalled ? `${SIGNALLED}; ${all}` : all;
}

// What a line says: its words once its program's name is taken off and
// it is cut and made plain.
function worded(one) {
    return plain(one.replace(NAMED, "").slice(0, LINE_AT_MOST));
}

// Where the last of the lines (`from`) that says anything is, looked
// for no further back than BACK_AT_MOST, and -1 where none there does:
// the last as written may be a bell alone, after the line the door
// meant (a council, 2026-12-13).
function lastSaid(from) {
    const first = Math.max(0, from.length - BACK_AT_MOST);
    for (let at = from.length - 1; at >= first; at -= 1) {
        if (worded(from[at]) !== "") {
            return at;
        }
    }
    return -1;
}

// What the last of the lines (`from`) that says anything says, and
// nothing where none does.
function closing(from) {
    const at = lastSaid(from);
    return at < 0 ? "" : worded(from[at]);
}

// What a press on the row became: its kind, read from the door's exit
// (`code`), and its line. For a press the door answered that is the last
// line the door or say-back said that says anything in plain characters
// (`closing` above), on stdout (`out`) where it marked him back and on
// stderr (`err`) where it didn't, and on the other stream where that
// one bore none, without the program's name and cut, since it is said
// in the drawer and written in the journal. The kind is read from that
// same line of stderr as written, and never the last as written: read
// from two lines, a crash's stack line above a door's bare name was
// said in the drawer as the door's refusal, and a bell after say-back's
// line kept the row offering a door that was gone (a council,
// 2026-12-13). For a fault it is all stderr bore, then all stdout did
// (`faulted` above), which only the journal says. A program a signal
// ended (`signalled`) is a fault whatever else is told of it: it
// exited with nothing of its own. A press that found no door to ask
// says so (`doorless`), for the row to forget the door by, and one
// whose streams bore lines that say nothing says that (`unsaid`), for
// the journal to tell it from a door that was silent.
function pressed(code, out, err, signalled) {
    const said = lines(out);
    const failed = lines(err);
    const ended = signalled === true;
    const at = lastSaid(failed);
    const last = at < 0 ? "" : failed[at];
    const kind = ended ? "fault" : kindOf(code, last);
    if (kind === "fault") {
        return { kind, line: faulted(failed, said, ended) };
    }
    const its = kind === "back" ? closing(said) || closing(failed)
        : closing(failed) || closing(said);
    const became = { kind, line: its };
    if (doorless(code, last)) {
        became.doorless = true;
    }
    if (its === "" && said.length + failed.length > 0) {
        became.unsaid = true;
    }
    return became;
}

// What the journal says of what a press became (`became`, as `pressed`
// gives it) by its exit (`code`), and whether as a warning, which all
// but a press that marked him back is. A fault is written as one. No
// line of it ends at the colon after its exit: a door that said no
// line is said so, and one whose last lines say nothing is told apart
// from it. What his keys asked with no press (`keys`) is written in
// words of its own, so the journal tells which took a mark off, and a
// door that refused his keys is never said as a press he didn't make.
function written(code, became, keys) {
    const none = became.unsaid === true ? WORDLESS : LINELESS;
    const its = became.line === "" ? none : became.line;
    if (became.kind === "back") {
        const how = keys === true ? "by keys in use ten minutes" : "at the desk";
        return { warns: false, text: `launcher: said back ${how}: ${its}` };
    }
    const ended = became.kind === "fault" ? `${code} by a fault` : code;
    const what = keys === true ? "saying he's back by his keys" : "the press to say he's back";
    return { warns: true, text: `launcher: ${what} ended ${ended}: ${its}` };
}

// How long his keys must have been back in use to say him back: ten
// minutes, the stillness' own measure (Stillness.js), so a stray key
// or two close together never do it.
const KEYS_BACK = 600000;

// In how many minutes since they came back a key must have been heard:
// five. "Here since" ten minutes old is met by one touch after a
// stillness, one more inside ten minutes of it and one past the tenth,
// the pointer counting as a key, so a mouse nudged three times in a
// night would have taken the mark off and let every bell ring until
// morning (HBZALA, 2026-12-13). Hands at the keys give five minutes of
// ten with a key in them; a nudge or two don't. Five stray touches in
// five minutes, with no ten minutes' rest among them, still do.
const KEYS_MINUTES = 5;
const UNHEARD = { since: 0, minutes: 0, last: 0 };

// The tally of his keys once one more is heard at `now`: the coming back
// it counts (`since`, as `keysBack` reads it of `still`), in how many
// minutes a key has come since (`minutes`) and the last of them (`last`,
// a count of minutes), so a key is counted once for the minute it comes
// in, however many come. `before` is the tally until now, and one of
// another coming back starts anew. A key while his keys are said still,
// in a shell that has seen no stillness, or at a time that is none
// counts for no coming back.
function keysHeard(before, still, now) {
    const since = still?.word === "here" ? still.since : 0;
    if (![since, now].every(Number.isFinite) || since <= 0) {
        return UNHEARD;
    }
    const minute = Math.floor(now / 60000);
    if (before?.since !== since) {
        return { since, minutes: 1, last: minute };
    }
    return before.last === minute ? before : { since, minutes: before.minutes + 1, last: minute };
}

// Since when his keys have been back in use, where at `now` that says
// him back over a mark said at `marked`, and 0 where it doesn't. `still`
// is what the shell keeps of his keys (Stillness.js): "here" with
// `since`, his first key after ten minutes or more with none, for as
// long as no such stillness has come again, and `heard` is the tally of
// the keys heard since (`keysHeard`). So `since` after the mark, and ten
// minutes or more ago, with a key heard in five of the minutes since or
// more, is keys in use that long with no ten minutes' rest among them,
// which began once he had said he's away and then left them: he is back
// (Joel, 2026-12-11: "we need to have logic
// to auto-discover when i am back, and it can't be tied simply to
// agentic use"). Keys in use from before the mark, or from as it was
// said, say nothing: saying he's away and typing on is no coming back.
// Neither does a mark with no time, since nothing tells whether his
// keys came back before it or after, nor a shell that has seen no
// stillness, which says `since` 0, nor a tally of another coming back
// or of none. Keys a program types are taken for his: nothing here
// tells the two apart.
function keysBack(still, heard, marked, now) {
    const since = still?.word === "here" ? still.since : 0;
    if (![since, marked, now].every(Number.isFinite) || marked <= 0) {
        return 0;
    }
    if (heard?.since !== since || !(heard.minutes >= KEYS_MINUTES)) {
        return 0;
    }
    return since > marked && now - since >= KEYS_BACK ? since : 0;
}

// The row's note through a press (`press`, whether one is being asked
// and the kind of what the last became, or none): that it is being
// asked, then what it became, since that is what changed under his hand,
// and otherwise what the mark holds, or that it holds no knock where the
// machine sets no knock's sound (`knocks`), each in the piece's own words
// where the vocabulary gives none.
function note(press, said, knocks) {
    const word = press?.asking === true ? "asking" : NOTED[press?.kind ?? ""];
    if (typeof word === "string") {
        return own(said, word);
    }
    return own(said, knocks ? "holds" : "soundless");
}

// A time as the journal says one: its moment in UTC, or the value itself
// where it is past any date.
function stamped(time) {
    const at = new Date(time);
    return Number.isNaN(at.getTime()) ? String(time) : at.toISOString();
}

// Why a mark's day can't be said, none where it can (`line` below then
// says only that the mark is on): for the journal, since "on" alone looks
// the same whatever left it so and each has its own cure (a council,
// 2026-12-12). A mark that bears no time is one the node sent none for,
// or one the shell refused (SessionLines.js's markedSince). The piece
// reads against a time that is always one (`reading` above), so the
// first reason is said only to a caller that gives none.
function undated(since, now) {
    if (!Number.isFinite(now)) {
        return "this shell's clock gave no time to read the mark's against";
    }
    if (since > now + AHEAD) {
        return `the mark's time, ${stamped(since)}, is more than a minute ahead of this clock's`;
    }
    return since > 0 ? ""
        : "the mark bears no time the shell takes: none, no number, or one from before 2020";
}

// What the piece says at its side and what its drawer's fact does, for a
// mark written at `since`, read at `now`, both in milliseconds. The side
// says the moment as the launcher says one (When.js's moment), so a mark a
// week old bears its date where a weekday alone read as last night's (a
// council, 2026-12-12); the fact says the whole day, which the row has no
// room for, with the year once it isn't this one, as launcher/Moment.js's
// day says a full date: a copy of its rule, since that file is the
// launcher's and this one is read by a case that copies no launcher file.
// A time inside the minute's allowance is said as now, so one a moment
// ahead across midnight isn't read as tomorrow's weekday. A time that is
// none, one further ahead, or any read against a now that is no number,
// says only that the mark is on, and why goes beside it (`undated`): the
// two were once worked out apart, each from a reading of its own, so a
// row could say "on" with no reason written (a council, 2026-12-12).
// `said` gives `on`, `since`, "since {when}", and what When.js's day
// takes (`words` above, with a `date`).
function line(since, now, said) {
    const why = undated(since, now);
    if (why !== "") {
        return { value: said.on, whole: "", undated: why };
    }
    const stood = Math.min(since, now);
    const at = new Date(stood);
    const day = at.getFullYear() === new Date(now).getFullYear() ? "dddd d MMMM"
        : "dddd d MMMM yyyy";
    return {
        // Filled by a function, so a word with a pattern's marks in it,
        // "$&", is said as it is.
        value: String(said.since).replace("{when}", () => When.moment(stood, now, said)),
        whole: `${said.date(at, day)}, ${When.clock(stood)}`,
        undated: ""
    };
}

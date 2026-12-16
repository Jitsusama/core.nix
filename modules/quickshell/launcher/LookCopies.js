// The whole file behind a look another machine raised, where its want says a copy of it lies
// under a quest's folder (the harness's look-want.ts `copy`, said where the look's words were
// cut or it has none, as a picture hasn't): the node's share brings a quest's folder home, so
// the file is here under a path this machine makes itself, and Now.qml's Open copies it out
// through look-whole and opens that. A room's look carried only the start of a long file
// and nothing of a picture, and four pictures a room made were carried home by hand (WCJQSG,
// 2026-12-11). What the want says is a session's word, so each part is held to its shape
// here before any is joined to a path, and the bytes are held to their sum by the script.
// Kept apart from the view, so the `a-look-leads-to-its-cell` check runs it in Qt's own engine
// (tests/look-cells.qml).
.pragma library

// A quest's id, as the harness mints one, long under either of its prefixes, or its six
// letters alone (QuestId.js's SHAPE, said again here since look-cells copies this file
// without that one's folder); the only words joined to the quests' folder.
const QUEST = /^(?:(?:QEST|HYPH)-\d{8}-)?[0-9A-Z]{6}$/u;
// A file's sum as the harness says it: SHA-256, in small hex.
const SUM = /^[0-9a-f]{64}$/u;
// The longest path within a quest's folder the harness names.
const PATH_MOST = 2000;
// What a picture's name ends in, as the harness copies one (look-want.ts).
const PICTURE = /\.(?<ending>png|jpe?g|gif|webp|avif|heic|bmp|ico)$/iu;
const MARKDOWN = /\.(?:md|markdown)$/iu;
// How the name of a look's carried copy ends, which its whole file's copy puts aside.
const ENDING = /\.[a-z]+$/u;
// The space a cut leaves at its end; Qt's engine has no trimEnd.
const TRAILING = /\s+$/u;
// The most lines and letters of a look's words its drawer shows before it's opened.
const LINES_SHOWN = 6;
const LETTERS_SHOWN = 480;
// How look-whole ends where the quest's folder or the file isn't here yet (its help).
const NOT_HERE = 66;
// How look-whole ends where the file itself can't be copied: a link or no plain file
// (77), past 5 MiB or of other bytes than its look named (65).
const SUMMED_OTHER = 65;
const OWN_FAULT = [SUMMED_OTHER, 77];
// A step of a path that a line said as the machine's may hold whole.
const SAID_STEP = /^[\w.-]+$/u;
// A page of this machine's own sites (modules/local-sites/home.nix's host and port, which
// serve only on loopback): its address, naming no account and holding no backslash, as a
// page on the web is held to; its path, after the slash that opens it, is read apart from
// what follows a question mark or a hash.
const SITE = /^http:\/\/sites\.localhost:8484\/([^\s\\@?#]*)(?:[?#][^\s\\@]*)?$/u;
// Whether such a path holds a step with nothing in it: it begins with a second slash or
// holds two together. A browser may ask for one as a path begun by two slashes, at once or
// once it has folded the steps of dots ahead of them away, and the sites may answer that by
// sending the browser on to a host named as what follows them. A step of dots alone makes
// no such path: folding takes steps away and leaves none empty but the last, which begins
// nothing, so it opens. An escaped slash opens too, since a browser asks for it as written
// and the sites send it on, where they do, to the path as it was asked.
const EMPTY_STEP = /^\/|\/\//u;
// A pull request's address, as ForYou.js's pointsAt reads one, and what a want may call
// its look.
const PULL = /^[a-z]+:\/\/[^/]+\/[^/]+\/[^/]+\/pull\/\d+/u;
const CALLED = ["pr", "page"];

// Whether `code` is a character no path part or shown word may hold: a control, or one
// that sets how text runs or hides in it, as the marks that turn its direction do.
function unseen(code) {
    return code < 0x20 || (code >= 0x7f && code <= 0x9f) || code === 0xad || code === 0x61c
        || (code >= 0x200b && code <= 0x200f) || (code >= 0x2028 && code <= 0x202e)
        || (code >= 0x2060 && code <= 0x206f) || code === 0xfeff;
}

// Whether `target` is a page of this machine's own sites, which a look from any machine may
// open here as one on the web: a room said "The disk's page is on your laptop", pointing at
// it, and its row led to the room's session, the page unopened (Joel, 2026-12-11: "it just
// goes to the pi session, and does nothing").
function sitePage(target) {
    const read = typeof target === "string" ? SITE.exec(target) : null;
    return read !== null && !EMPTY_STEP.test(read[1]);
}

// What a look at `target` is, which its session called `kind`: a page where the target is
// one of this machine's own sites, whatever it was called, since pages are all they serve;
// else what it was called, a pull request or a page; else what its address reads as.
function kindAt(kind, target) {
    if (sitePage(target)) {
        return "page";
    }
    if (CALLED.includes(kind)) {
        return kind;
    }
    return PULL.test(target) ? "pr" : "page";
}

// Whether `part` is one step of a path within a folder: a name, never empty, a step up or
// in place, nor holding a backslash or a character unseen.
function plainPart(part) {
    return part !== "" && part !== "." && part !== ".." && !part.includes("\\")
        && !Array.from(part).some(letter => unseen(letter.codePointAt(0)));
}

// The whole file a look's `copy` names, for a look raised by a session on `quest`: which
// quest's folder it lies in, its `path` within, the `sum` of its bytes and whether it is a
// `picture` by its name; null where any part is out of shape, or the quest isn't the one
// its session says it is on. That quest is the session's own word too, as the copy is, so
// it fences nothing: what holds is the sum, since only bytes the session could already
// name are ever copied, and the copy never travels back (HBZALA, 2026-12-11). One lying in
// another quest's folder, as its parent's, is left to its carried words by that.
function whole(copy, quest) {
    const path = typeof copy?.path === "string" ? copy.path : "";
    if (typeof copy?.quest !== "string" || !QUEST.test(copy.quest) || copy.quest !== quest
        || typeof copy.sha256 !== "string" || !SUM.test(copy.sha256)
        || path.length > PATH_MOST || !path.split("/").every(plainPart)) {
        return null;
    }
    return { quest: copy.quest, path, sum: copy.sha256, picture: PICTURE.test(path) };
}

// The look a room's picture is, which carries no words: one with only its whole file to
// open, where its want says it isn't text, names a copy in shape for a session on `quest`,
// and that copy is a picture by its name; null for anything else with no words, which
// leads to its session as before, since nothing here is asked to open a file of no
// known kind.
function wordless(given, quest) {
    const called = String(given?.title ?? "").trim();
    const found = whole(given?.copy, quest);
    if (called === "" || given?.binary !== true || found === null || !found.picture) {
        return null;
    }
    return { title: called, target: "", kind: "file", text: "", cut: false, form: "",
        reads: `whole:${found.sum}` };
}

// How the copy of look `one`'s whole file is named and opened, as LookWants.js's copied
// answers for its carried words: a picture keeps its own ending, in small letters, and
// is opened by what the desktop opens pictures with; words are read in the reader where
// they're markdown and it's here (`reader`), else as plain text. `named` is the name
// LookWants.js's copied gives the look's carried copy, whose ending is put aside for
// this one's, behind a word that tells the two files apart.
function wholeCopied(one, named, reader) {
    const stem = String(named).replace(ENDING, "");
    const picture = PICTURE.exec(String(one?.whole?.path ?? ""));
    if (one?.whole?.picture === true && picture !== null) {
        return { name: `${stem}-whole.${picture[1].toLowerCase()}`, by: ["xdg-open"] };
    }
    const reads = MARKDOWN.test(String(one?.whole?.path ?? ""))
        && typeof reader === "string" && reader.trim() !== "";
    return { name: `${stem}-whole.${reads ? "md" : "txt"}`, by: reads ? [reader] : ["xdg-open"] };
}

// Which of the drawer's words say what look `one`'s Open opens where it names a whole
// file: a picture, or the whole of its words; "" for a look naming none.
function opensSaid(one) {
    if (!one?.whole) {
        return "";
    }
    return one.whole.picture ? "opensPicture" : "opensWhole";
}

// What tells look `one` from another raised under its id gains the sum of the whole file
// it names (LookWants.js's saysOf reads `reads`): a long file revised past the start its
// want carries is another look, though every carried word is the same.
function summed(one) {
    const sum = one?.whole?.sum;
    if (typeof sum === "string" && !String(one.reads ?? "").includes(sum)) {
        one.reads = `${one.reads ?? ""} whole:${sum}`;
    }
    return one;
}

// What became of an Open of a look's whole file, by how look-whole ended (`code`) and
// whether the look carries words of its own (`worded`): "whole" where the file opened;
// "start" where it didn't and the carried words open in its place, which are only its
// start where the look was cut; and "none" where nothing can open.
function fellTo(code, worded) {
    if (code === 0) {
        return "whole";
    }
    return worded ? "start" : "none";
}

// Why look-whole left a file unopened, by how it ended, for the journal's line.
function whySaid(code) {
    return { 66: "it isn't in the hypha's folder here yet",
        77: "a part of its path is a link, or it is no plain file",
        65: "it is past 5 MiB, or its bytes aren't the ones the look named",
        1: "it isn't this account's to read, or its copy couldn't be made",
        64: "the copier was asked wrongly",
        124: "its copy took too long and was ended" }[code]
        ?? `the copier ended ${code}`;
}

// What a look's session is told, as the machine's own line, when his Open of the whole
// file it names (`named`, its quest and path) opened nothing, the copier having ended
// `code`: that he was shown nothing and the look stands unseen, why, and what brings the
// file to his machine from where the session stands, or who is told; worded as of his
// press, since a session mid-run reads a machine's line only as that run ends, and one
// whose own panel waits on him only after he answers it (XL4N3E, 2026-12-12). Before, his second
// press led him to the session and answered the look as seen, so a session was told he
// saw a picture that never reached his screen (2026-12-12). No one call brings a file
// home from every room, so each is said with where it holds (G2E0EI, the same day).
// The path is said only where each of its steps is letters, digits, dots, dashes and
// underscores, else as "its file": whole's rule lets a step hold backticks, spaces and
// whole sentences, which would speak to a session in the machine's voice (HBZALA, the
// same day). Only an ending that is the file's own (OWN_FAULT) tells its session to lay
// another: any other is a fault of his machine, which no look of its mends. One whose
// bytes may be other than its look named (65) is told the sum its look names and what
// each answer of summing its file means, since that ending is three the copier's code
// doesn't tell apart: a file written after its look was laid, which no later press opens
// (a session wrote its plan again after pointing him at it, and his press in the portal
// at 17:25Z on 2026-12-12 opened nothing, a 5 KB file); one past 5 MiB; and an older copy
// here, which the quest's share brings. Asked whether it wrote the file, a session
// answers from memory, and one of two that say a quest's look may not be the writer.
function unopenedTold(title, named, code) {
    const plain = String(named?.path ?? "").split("/").every(step => SAID_STEP.test(step));
    const file = `${plain ? named.path : "its file"} of ${named?.quest ?? "its quest"}`;
    const tell = "tell your orchestrator, as a finding,";
    const opened = `The launcher couldn't open the file of your look ${JSON.stringify(
        String(title ?? ""))} when he pressed it: `;
    const stands = "He was shown nothing at that press, and the look stayed on his list "
        + "unseen; a later press of his tries it again.";
    if (code === NOT_HERE) {
        return `${opened}${file} isn't on his machine. ${stands} It may have been on its way, `
            + "and then that press opens it with nothing done. Where the file is yours "
            + "alone to read, `chmod 644` it; where the quest was never shared from your "
            + `machine, \`mycelium share ${named?.quest ?? "QUEST"}\` shares it where your `
            + `machine's node and program are new enough; else ${tell} that ${file} did not `
            + "reach the machine he pressed on.";
    }
    if (!OWN_FAULT.includes(code)) {
        return `${opened}${whySaid(code)}. ${stands} That is his machine's to mend and `
            + `nothing of your look's: ${tell} what this line says.`;
    }
    if (code === SUMMED_OTHER) {
        const sum = SUM.test(String(named?.sum ?? "")) ? `sha256 ${named.sum}`
            : "a sha256 of its file as it was laid";
        return `${opened}${whySaid(code)}. ${stands} The look names ${sum}. Where `
            + "`sha256sum` of the file on your machine gives another, the file was written "
            + "after the look was laid, and no press opens it: once it reads as he should "
            + "read it, lay the look again, so the look names the bytes that stand now. "
            + "Where it gives the same and the file is past 5 MiB, no press opens it "
            + "either: lay a look of a smaller file. Where it gives the same and the file "
            + "is smaller, his machine holds an older copy, which the quest's share brings "
            + `by itself, and a later press opens it; if none does, ${tell} what this line `
            + "says.";
    }
    return `${opened}${whySaid(code)}. ${stands} If it opens at none of his presses, lay a `
        + "look of a file that can be copied there, plain, through no link, 5 MiB at most "
        + `and of the bytes the look names; if that can't be, ${tell} what this line says.`;
}

// Which of the launcher's words tell him what an Open that fell short did (`fell`, as
// fellTo says it), by how the copier ended: only one that found no file (66) says it isn't
// here yet, which waiting may mend; any other says it couldn't be opened here.
function shortSaid(code, fell) {
    return `${fell === "start" ? "start" : "whole"}${code === NOT_HERE ? "Away" : "Unopened"}`;
}

// The first lines of a look's carried words, for its drawer, so what it is can be read
// before it's opened: at most LINES_SHOWN lines with something on them and LETTERS_SHOWN
// letters, each line's unseen characters left out, an ellipsis after where more follows.
function firstLines(text) {
    const lines = String(text ?? "").split("\n")
        .map(line => Array.from(line).filter(letter => !unseen(letter.codePointAt(0)))
            .join("").trim())
        .filter(line => line !== "");
    const shown = lines.slice(0, LINES_SHOWN).join("\n");
    const short = shown.length > LETTERS_SHOWN ? shown.slice(0, LETTERS_SHOWN).replace(TRAILING, "")
        : shown;
    const more = lines.length > LINES_SHOWN || short.length < shown.length;
    return short === "" || !more ? short : `${short}\u2026`;
}

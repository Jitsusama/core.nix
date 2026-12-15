// What the disk piece says of a frozen writer and of a pass that gave
// way, as pieces/DiskWords.js works each out, run in Qt's own
// JavaScript engine, the one the shell runs it in. The
// `the-disk-piece-says-a-writer-as-the-guard-does` check copies it
// beside the files it reads, with the guard's own lists of marks and
// its own cases of a run of them written out of the guard's source as
// GuardMarks.js (tests/guard-marks.py), and runs `qml -platform offscreen
// disk-words.qml`: a name goes through the away mark's list, a
// character past the first plane and half a pair among them, letters of
// other scripts come through as written between the marks that keep
// their direction to themselves, a name is quoted with nothing in it
// that closes the quotation or parts the row, a run of such marks is
// said as one however a mark that takes no room or a narrow space parts
// it, each case the guard holds of such a run is said as the guard says
// it, the piece's lists of marks are the guard's and it goes by them at
// every range's ends, two names read from the right are laid out in their
// order, a name with dots in it leaves the row's side one part, several
// writers are counted before the first name, a writer
// with no name or no disk and a list that is none read whole, and each
// kind of giving way is said in the piece's own words, and a disk is
// unmeasured where its status puts anything but nothing, for as long
// as it says, said by the row once a minute old, the one that leads,
// by its path in plain characters. The piece drawn
// from a guard's status is tests/disk.qml's. It exits 0 once every
// case holds, and otherwise 1, saying which didn't.
import QtQuick
import "Expect.js" as Expect
import "GuardMarks.js" as GuardMarks
import "Reading.js" as Reading
import "pieces/AwayMark.js" as AwayMark
import "pieces/DiskWords.js" as DiskWords

QtObject {
    Component.onCompleted: Expect.run(cases)

    // The engine's own layout of a line, which says where each letter of
    // it is drawn.
    property TextInput laid: TextInput {}

    // `text` with each character past the plain ones as its number, since
    // two names that differ by a mark draw alike in a build's log.
    function shown(text) {
        return [...String(text)].map(one => /[\u0020-\u007e]/.test(one) ? one
            : `\\u{${one.codePointAt(0).toString(16)}}`).join("");
    }

    function says(what, said, meant) {
        Expect.expect(what, said === meant, `said ${shown(said)}, meant ${shown(meant)}`);
    }

    // A name between its quotation marks, as one with a letter past the
    // plain ones is: with its direction kept to itself.
    function quoted(name) {
        return /[^\u0020-\u007e]/.test(name) ? `"\u2068${name}\u2069"` : `"${name}"`;
    }

    function among(ranges, code) {
        return ranges.some(range => code >= range[0] && code <= range[1]);
    }

    // Which characters a line doesn't say as written is the away mark's
    // list, held at each range's edges by its own cases (away-mark.qml):
    // these hold that a name goes through it, with what a list kept here
    // by hand would most likely miss.
    function names() {
        const nameless = "a writer with no name";
        for (const [name, meant] of [
            ["a\u0085b\u061cc\u200fd\u2067e\ufefff\u007fg", "\"a b c d e f g\""],
            ["a\udb40\udc01b\ud83dc\ud80d\udc30d", "\"a b c d\""],
            ["caf\u00e9 \u65e5\u672c \u05d0\u05d1", quoted("caf\u00e9 \u65e5\u672c \u05d0\u05d1")],
            // The name's own such marks are the away mark's to say as spaces.
            ["\u05d0\u2069\u2068\u05d1", quoted("\u05d0  \u05d1")],
            ["x \u00b7 9 GB \u00b7 free", "\"x . 9 GB . free\""],
            ["dd\u201d, \"cargo\uff02\u2033", "\"dd', 'cargo'\""],
            // Two apostrophes side by side draw as the mark they stand for.
            ["dd'', ''cargo", "\"dd', 'cargo\""],
            ["dd\u2019\u2032`, it's", "\"dd', it's\""],
            ["<a href='x'>y</a>", "\"<a href='x'>y</a>\""],
            ["\u3164\u2800\u200b", nameless],
            ["", nameless],
            [undefined, nameless],
            [null, nameless],
            [7, nameless]
        ])
            says(`the name ${shown(name)}`, DiskWords.named(name), meant);
    }

    // The guard's own cases of a run of marks, read out of its source
    // with what each is said as (notices_plain.rs there): the piece says
    // each as the guard does, but for those named here, where what draws
    // nothing is a space to the piece before it is anything else. A
    // case the guard gains reaches the piece with nothing written here.
    function theGuardsRuns() {
        const apart = new Map([
            ["dd \u200d\u0301' ok", "dd  ' ok"],
            ["dd'\u200d\u030bb", "dd' 'b"],
            ["dd\u2800\u030b. All ok", "dd '. All ok"],
            ["dd\u115f\u0301\u0301 ok", "dd ' ok"]
        ]);
        const text = codes => String.fromCodePoint(...codes);
        const held = GuardMarks.cases().map(pair => pair.map(text));
        for (const [name, said] of held)
            says(`the guard's case ${shown(name)}, which its notices_plain.rs holds`,
                DiskWords.named(name), quoted(apart.get(name) ?? said));
        Expect.same("the cases this says another way that the guard holds no longer",
            [...apart.keys()].filter(name => !held.some(pair => pair[0] === name)).map(shown),
            []);
    }

    // A mark needs no character of its own, and two need not touch: what
    // the guard's cases leave to the piece's own. What draws nothing is
    // a space here before it is anything else, so marks either side of
    // a joiner are two with a space between them; an accent that opens
    // a name is one upon the quotation mark, with a space before it or
    // none; and a mark Unicode orders lowest upon its letter takes no
    // room either.
    function runs() {
        for (const [name, within] of [
            ["dd'\u05b0'b", "dd'\u05b0b"],
            ["dd \u0301\u0301' ok", "dd ' ok"],
            // A point of another script takes no room after a space, so the
            // accent past it sits upon the space still.
            ["dd \u05b0\u0301 ok", "dd \u05b0' ok"],
            ["\u030b. All ok", "'. All ok"],
            [" \u030b. All ok", "'. All ok"],
            ["\u0301\u0301'dd", "'dd"],
            ["dd'\ud834\udd67'b", "dd'\ud834\udd67b"],
            ["dd'\u200d'b", "dd' 'b"],
            ["dd'x'b", "dd'x'b"],
            ["dd' 'b", "dd' 'b"],
            // A space as wide as a figure keeps two marks apart, and both.
            ["dd'\u2007'b", "dd'\u2007'b"]
        ])
            says(`the name ${shown(name)}`, DiskWords.named(name), quoted(within));
    }

    // What `ranges` lists that `others` doesn't, each character by its
    // number as both sources write it.
    function only(ranges, others) {
        const held = [];
        for (const [first, last] of ranges) {
            for (let code = first; code <= last; code += 1) {
                if (!among(others, code))
                    held.push(`U+${code.toString(16)}`);
            }
        }
        return held;
    }

    // A list of the piece's and the guard's are the same characters, or
    // the failure names those one holds alone and whose file each is.
    function sameMarks(what, mine, guards) {
        Expect.same(`${what} that pieces/DiskWords.js lists and the guard's`
            + " src/notices.rs doesn't", only(mine, guards), []);
        Expect.same(`${what} that the guard's src/notices.rs lists and`
            + " pieces/DiskWords.js doesn't", only(guards, mine), []);
    }

    // The piece's three lists are the guard's, character for character,
    // and it goes by them: at each range's two ends a character is said as the
    // guard's list has it, and the one before and the one after as
    // written. Between letters a mark that closes a quotation is an
    // apostrophe, after a space an accent is one, and a narrow space
    // between two marks leaves them one. A list here that falls short of
    // the guard's, or reaches past it, fails at the list.
    function theGuardsMarks() {
        const closes = GuardMarks.closes();
        const upon = GuardMarks.upon();
        const narrow = GuardMarks.narrow();
        sameMarks("the marks that close a quotation", DiskWords.CLOSES, closes);
        sameMarks("the accents upon the character before", DiskWords.UPON, upon);
        sameMarks("the spaces narrower than a letter", DiskWords.NARROW, narrow);
        // Each range's ends and the characters either side, less those
        // the away mark says as spaces and those said as another.
        const edges = ranges => ranges
            .reduce((all, [first, last]) => all.concat([first - 1, first, last, last + 1]), [])
            .filter(code => !AwayMark.unplain(code) && code !== 0x149 && code !== 0xb7);
        for (const code of edges(closes)) {
            const one = String.fromCodePoint(code);
            says(`U+${code.toString(16)} between letters`, DiskWords.named(`a${one}b`),
                quoted(`a${among(closes, code) ? "'" : one}b`));
        }
        for (const code of edges(upon).filter(code => !among(closes, code))) {
            const one = String.fromCodePoint(code);
            says(`U+${code.toString(16)} after a space`, DiskWords.named(`a ${one}b`),
                quoted(`a ${among(upon, code) ? "'" : one}b`));
        }
        for (const code of edges(narrow)) {
            const one = String.fromCodePoint(code);
            says(`U+${code.toString(16)} between two marks`, DiskWords.named(`a'${one}'b`),
                quoted(among(narrow, code) ? `a'${one}b` : `a'${one}'b`));
        }
    }

    // Where the engine draws `letter` of `line`, from the line's left.
    function drawnAt(line, letter) {
        laid.text = line;
        return laid.positionToRectangle(line.indexOf(letter)).x;
    }

    // Two names of a script read from the right are drawn in their order,
    // each inside its own quotation: the second letter of each is asked
    // for, since where a run turns the first is drawn at the turn. The
    // same names bare are drawn the second first, which is what the
    // marks round each are for, so a layout that stops trading them
    // fails here too, where the marks have nothing left to prove.
    function namesFromTheRight() {
        const writers = [{ name: "\u05d0\u05d1" }, { name: "\u05d2\u05d3" }];
        const kept = DiskWords.froze(writers);
        says("two writers named from the right", kept,
            "froze 2 writers: \"\u2068\u05d0\u05d1\u2069\", \"\u2068\u05d2\u05d3\u2069\"");
        Expect.expect("two names read from the right, each kept to itself",
            drawnAt(kept, "\u05d1") < drawnAt(kept, "\u05d3"),
            `the first is drawn at ${drawnAt(kept, "\u05d1")}, past the second at`
                + ` ${drawnAt(kept, "\u05d3")}`);
        const bare = kept.replace(/[\u2068\u2069]/g, "");
        Expect.expect("two names read from the right with nothing round them",
            drawnAt(bare, "\u05d1") > drawnAt(bare, "\u05d3"),
            `the first is drawn at ${drawnAt(bare, "\u05d1")}, before the second at`
                + ` ${drawnAt(bare, "\u05d3")}: the engine no longer trades them`);
    }

    // A row parts its side at each middle dot between spaces and draws a
    // side of parts as styled text, giving the parts up from the last
    // back (Reading.js, Choice.qml). Whatever its writers are named, the
    // piece's side is one part to the row, so it is drawn as plain text
    // and whole.
    function oneSideToARow() {
        const side = DiskWords.froze([{ name: "x \u00b7 9 GB \u00b7 free" },
            { name: "<b>y</b> \u00b7 z" }]);
        Expect.same("the parts a row makes of a side whose writers are named with dots",
            Reading.partsOf(side).map(part => part.said), [side]);
    }

    // What the row and its hint say of the writers frozen, each sentence
    // read whole: several are counted before the first name, one named
    // as two is one, one with no name ends no sentence on a colon, a
    // writer the guard took up frozen, with no disk to its name, is
    // frozen for a disk and not for nothing, and one that is no object
    // has neither.
    function frozen() {
        for (const [what, writers, value, hint] of [
            ["two writers frozen, one named as two",
                [{ name: "dd, cargo", path: "/" }, { name: "rsync", path: "/builds" }],
                "froze 2 writers: \"dd, cargo\", \"rsync\"",
                "A writer was frozen for filling /: \"dd, cargo\", and 1 more"],
            ["one writer frozen, named as two quotations",
                [{ name: "dd\", \"cargo", path: "/" }],
                "froze \"dd', 'cargo\"",
                "A writer was frozen for filling /: \"dd', 'cargo\""],
            ["three writers frozen, the first with no name",
                [{ name: "", path: "/" }, { name: "dd", path: "/" }, { name: "cp", path: "/" }],
                "froze 3 writers: a writer with no name, \"dd\", \"cp\"",
                "A writer with no name was frozen for filling /, and 2 more"],
            // Quoted, it is a name: the words for a writer that has none
            // are told from it.
            ["a writer frozen that is named as one with no name is",
                [{ name: "a writer with no name", path: "/" }],
                "froze \"a writer with no name\"",
                "A writer was frozen for filling /: \"a writer with no name\""],
            ["a writer frozen with no name",
                [{ name: "\u3164", path: "/" }],
                "froze a writer with no name",
                "A writer with no name was frozen for filling /"],
            ["a writer the guard took up frozen, with no disk",
                [{ name: "dd", path: "" }],
                "froze \"dd\"",
                "A writer was frozen for filling a disk: \"dd\""],
            ["a writer frozen with neither a name nor a disk said",
                [{}],
                "froze a writer with no name",
                "A writer with no name was frozen for filling a disk"],
            ["a writer frozen that is nothing",
                [null],
                "froze a writer with no name",
                "A writer with no name was frozen for filling a disk"],
            ["a writer frozen that is only a name",
                ["dd"],
                "froze a writer with no name",
                "A writer with no name was frozen for filling a disk"],
            ["a writer frozen for a disk whose path breaks a line",
                [{ name: "dd", path: "/mnt/a\nb" }],
                "froze \"dd\"",
                "A writer was frozen for filling /mnt/a b: \"dd\""]
        ]) {
            says(`${what}, on the row`, DiskWords.froze(writers), value);
            says(`${what}, in the hint`, DiskWords.frozenFor(writers), hint);
        }
    }

    // A status that says no list of the frozen says none are: the piece
    // counts them and reads the first, which a null, a name or a writer
    // by itself would fail.
    function frozenLists() {
        const writers = [{ name: "dd", path: "/" }];
        for (const [what, status, meant] of [
            ["a guard that wrote nothing", null, []],
            ["a status that names none frozen", { version: 1 }, []],
            ["a status whose frozen is null", { frozen: null }, []],
            ["a status whose frozen is a name", { frozen: "dd" }, []],
            ["a status whose frozen is one writer", { frozen: writers[0] }, []],
            ["a status with a writer frozen", { frozen: writers }, writers]
        ])
            Expect.same(what, DiskWords.frozenOf(status), meant);
    }

    // What a pass that reached nothing says of its end: each kind of
    // giving way in the piece's own words, a giving way of no kind known
    // here without the guard's phrase, and a status that names none, by a
    // null or by nothing said, as a stop of the guard's own. A call's is
    // held through the piece itself (disk.qml).
    function ended() {
        for (const [what, last, meant] of [
            ["a pass that gave way to a disk shorter of room",
                { end: "stopped", gave_way: "/builds grown short of room", way: "short" },
                "its last pass gave way to a disk shorter of room"],
            // The writer chose its name, and the guard's phrase holds it:
            // the piece draws neither, only its own words for a thaw.
            ["a pass that gave way to the thaw of a writer named as markup",
                { end: "stopped", gave_way: "the thaw of \"<a href='x'>y</a>\" (app.scope),"
                    + " frozen for /builds, which has room again", way: "thaw" },
                "its last pass gave way to a thaw"],
            ["a pass that gave way to a mark's hold",
                { end: "stopped", gave_way: "the writers' hold /run/holds/build keeps",
                    way: "mark" },
                "its last pass gave way to a writers' hold"],
            ["a pass a guard from before the kinds says gave way",
                { end: "stopped", gave_way: "the writers' hold <b>/run/holds/build</b> keeps" },
                "its last pass gave way"],
            ["a pass that gave way to a kind this piece doesn't know",
                { end: "stopped", gave_way: "the moon", way: "constructor" },
                "its last pass gave way"],
            ["a pass that gave way to a kind this piece doesn't know, with no phrase",
                { end: "stopped", way: "moon" },
                "its last pass gave way"],
            ["a pass whose giving way is null",
                { end: "stopped", gave_way: null, way: null },
                "its last pass stopped"],
            ["a pass whose giving way is said with nothing",
                { end: "stopped", gave_way: "", way: "" },
                "its last pass stopped"],
            ["a pass whose giving way is no text",
                { end: "stopped", gave_way: 7, way: { call: true } },
                "its last pass stopped"]
        ])
            says(what, DiskWords.ended(last), meant);
    }

    // Whether a disk is unmeasured and for how long at 100, by what
    // its status says: nothing there is measured, anything else isn't,
    // and only a time that has come gives an age.
    function unmeasured() {
        for (const [what, disk, meant] of [
            ["a disk unmeasured since a time", { unmeasured: { since: 40, why: "x" } }, "true 60"],
            ["a disk unmeasured since now", { unmeasured: { since: 100 } }, "true 0"],
            ["a disk unmeasured since after now", { unmeasured: { since: 140 } }, "true null"],
            ["a disk unmeasured with no time", { unmeasured: { why: "x" } }, "true null"],
            ["a disk unmeasured since a word", { unmeasured: { since: "40" } }, "true null"],
            ["a disk unmeasured as a list", { unmeasured: [40] }, "true null"],
            ["a disk unmeasured as a number", { unmeasured: 40 }, "true null"],
            ["a disk unmeasured as false", { unmeasured: false }, "true null"],
            ["a disk its status says nothing of", {}, "false null"],
            ["a disk unmeasured as null", { unmeasured: null }, "false null"],
            ["no disk", null, "false null"]
        ])
            says(what, `${DiskWords.unmeasured(disk)} ${DiskWords.unmeasuredFor(disk, 100)}`,
                meant);
    }

    // Which unmeasured disk the row says at 100: each guard's own word
    // of each, one gone a minute or with no time, and of those the one
    // that leads, here the later in the alphabet.
    function unmeasuredDisks() {
        const since = (path, at) => ({ path: path, unmeasured: at === null ? {} : { since: at } });
        const leads = (one, other) => one.path > other.path;
        const among = statuses => DiskWords.unmeasuredAmong(statuses)
            .map(disk => disk.path).join(" ");
        says("each guard's own unmeasured disks", among([
            { filesystems: [since("/a", 40), { path: "/b" }] }, {}, null,
            { filesystems: [since("/a", 30), { path: "/c", unmeasured: null }] }]), "/a /a");
        for (const [what, disks, meant] of [
            ["a disk unmeasured a minute", [since("/a", 40)], "/a"],
            ["a disk unmeasured under a minute", [since("/a", 41)], undefined],
            ["a disk unmeasured with no time", [since("/a", null)], "/a"],
            ["a disk unmeasured since after now", [since("/a", 140)], "/a"],
            ["the one that leads", [since("/a", 0), since("/c", 0), since("/b", 0)], "/c"],
            ["one that leads but under a minute", [since("/a", 0), since("/c", 90)], "/a"],
            ["no disk unmeasured", [], undefined]
        ])
            says(what, DiskWords.unmeasuredLead(disks, 100, leads)?.path, meant);
    }

    // What the row says of an unmeasured disk: its path where the row
    // speaks for another, in plain characters, and of one guard where
    // another measures it.
    function unmeasuredSaid() {
        for (const [what, path, leads, alone, meant] of [
            ["the disk the row speaks for", "/", true, true, "unmeasured"],
            ["another disk", "/boot", false, true, "/boot unmeasured"],
            ["the row's disk another guard measures", "/", true, false,
                "unmeasured by one guard"],
            ["another disk another guard measures", "/boot", false, false,
                "/boot unmeasured by one guard"],
            ["a path with a mark that turns the line", "/bo\u202eot", false, true,
                "/bo ot unmeasured"],
            ["a path that is no text", 7, false, true, "a disk unmeasured"],
            ["a path of marks alone", "\u202e\u202d", false, true, "a disk unmeasured"],
            ["a path of spaces alone", "  ", false, true, "a disk unmeasured"],
            ["a path with spaces about it", " /boot ", false, true, "/boot unmeasured"]
        ])
            says(what, DiskWords.unmeasuredSaid(path, leads, alone), meant);
    }

    // Which disk no guard measures the row says at 100: its own entry
    // where that says so, the other guard's word where a quiet
    // guard's figures speak for it, and none before one word of it
    // has gone its minute.
    function unmeasuredUnseen() {
        const since = (path, at, free) => ({ path: path, free: free,
            unmeasured: { since: at } });
        const quiet = { path: "/", free: 1 };
        const leads = (one, other) => one.path < other.path;
        for (const [what, dark, words, meant] of [
            ["a disk its own entry says unmeasured", [since("/", 30, 2)],
                [since("/", 30, 2)], "/ 2"],
            ["a disk a quiet guard's figures speak for", [quiet], [since("/", 30, 3)], "/ 3"],
            ["a disk no word says unmeasured", [quiet], [], undefined],
            ["a disk whose words are under a minute", [since("/", 50, 2)],
                [since("/", 50, 2), since("/", 45, 3)], undefined],
            ["a disk one of whose words has gone a minute", [since("/", 50, 2)],
                [since("/", 30, 3), since("/", 50, 2)], "/ 2"],
            ["two disks, by the one that leads", [since("/b", 30, 2), since("/a", 30, 4)],
                [since("/b", 30, 2), since("/a", 30, 4)], "/a 4"],
            ["no disk", [], [since("/", 30, 2)], undefined]
        ]) {
            const lead = DiskWords.unmeasuredUnseen(dark, words, 100, leads);
            says(what, lead === null ? undefined : `${lead.path} ${lead.free}`, meant);
        }
    }

    // What the Disks place holds of a disk at 100: how long ago it had
    // its room, once no guard measures it and one word of it has gone its
    // minute, as the row says it, and that nobody knows where the word is
    // another guard's than the entry's; nothing of a disk some guard
    // measures, of one no word says unmeasured or of one inside its
    // minute.
    function heldOf() {
        const since = (path, at, free) => ({ path: path, free: free,
            unmeasured: { since: at } });
        const told = (dark, words) => ({ dark: dark, words: words, now: 100 });
        const quiet = { path: "/", free: 1 };
        const timeless = { path: "/", free: 4, unmeasured: 7 };
        for (const [what, disk, reads, meant] of [
            ["a disk its own entry says unmeasured", since("/", 30, 2),
                told([since("/", 30, 2)], [since("/", 30, 2)]), "70"],
            ["a disk a quiet guard's figures speak for, by the other's word", quiet,
                told([quiet], [since("/", 40, 3)]), "null"],
            ["a disk its own entry says unmeasured with no time", timeless,
                told([timeless], [timeless]), "null"],
            ["a disk some guard measures", { path: "/", free: 9 },
                told([], [since("/", 30, 2)]), undefined],
            ["another disk than the one unmeasured", { path: "/boot", free: 9 },
                told([since("/", 30, 2)], [since("/", 30, 2)]), undefined],
            ["a disk no word says unmeasured", quiet, told([quiet], []), undefined],
            ["a disk inside its minute", since("/", 50, 2),
                told([since("/", 50, 2)], [since("/", 50, 2)]), undefined]
        ]) {
            const held = DiskWords.heldOf(disk, reads);
            says(what, held === null ? undefined : `${held.lasted}`, meant);
        }
    }

    // A disk's room as the Disks place says it beside the disk: as it
    // stands where a guard measures it, and held figures never without
    // the word that they are.
    function roomSaid() {
        for (const [what, held, ago, meant] of [
            ["a disk a guard measures", false, "", "7 GB free"],
            ["a disk a guard measures, whatever age is given", false, "2 days", "7 GB free"],
            ["a disk none measures, since two days", true, "2 days",
                "unmeasured, 7 GB free 2 days ago"],
            ["a disk none measures, since nobody knows when", true, "",
                "unmeasured, last 7 GB free"]
        ])
            says(what, DiskWords.roomSaid("7 GB", held, ago), meant);
    }

    function cases() {
        unmeasured();
        unmeasuredDisks();
        unmeasuredSaid();
        unmeasuredUnseen();
        heldOf();
        roomSaid();
        names();
        theGuardsRuns();
        runs();
        theGuardsMarks();
        namesFromTheRight();
        oneSideToARow();
        frozen();
        frozenLists();
        ended();
    }
}

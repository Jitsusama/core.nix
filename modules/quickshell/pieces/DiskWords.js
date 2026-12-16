// What the disk piece says of a frozen writer, of a pass that gave
// way and of a disk no step can measure (Disk.qml), worked out here,
// where a case reaches it in Qt's own
// engine with no guard, daemon or bus behind it (tests/disk-words.qml).
.pragma library
.import "AwayMark.js" as AwayMark

// What stands for a writer's name that is no text, or has nothing to
// draw.
const NAMELESS = "a writer with no name";

// The marks that read as the one ending a quotation begun `"`, or as
// half of it, each range by its first and its last. It is the guard's
// list, which its notices go by (`closes_a_quotation` in
// modules/disk-guard/src/notices.rs, where each is named), copied here
// since the piece is no part of the guard: the check
// `the-disk-piece-says-a-writer-as-the-guard-does` reads both and fails
// where they differ, as it does for the two lists after this one. Which
// marks look so is the face's to say, so the list is a best effort and
// no proof.
const CLOSES = [[0x22, 0x22], [0x27, 0x27], [0x60, 0x60], [0xa8, 0xa8], [0xb4, 0xb4],
    [0x2b9, 0x2bd], [0x2c8, 0x2c8], [0x2ca, 0x2cb], [0x2dd, 0x2dd], [0x2ee, 0x2ee],
    [0x2f6, 0x2f6], [0x374, 0x374], [0x384, 0x385], [0x55a, 0x55a], [0x5f3, 0x5f4],
    [0x1fbd, 0x1fbd], [0x1fbf, 0x1fbf], [0x1fc1, 0x1fc1], [0x1fcd, 0x1fcf], [0x1fdd, 0x1fdf],
    [0x1fed, 0x1fef], [0x1ffd, 0x1ffe], [0x2018, 0x201f], [0x2032, 0x2037], [0x2057, 0x2057],
    [0x275b, 0x275e], [0x2e42, 0x2e42], [0x3003, 0x3003], [0x301d, 0x301f], [0x309b, 0x309b],
    [0xa78c, 0xa78c], [0xff02, 0xff02], [0xff07, 0xff07], [0xff40, 0xff40], [0x1f676, 0x1f678]];

// The accents drawn upon the character before them, the guard's
// `sits_upon`: Unicode's blocks of combining diacritical marks, less
// the joiner among them, which draws nothing, the Cyrillic and the
// Hebrew accents and the kana's voiced sound marks.
const UPON = [[0x300, 0x34e], [0x350, 0x36f], [0x483, 0x487], [0x591, 0x5af],
    [0x1ab0, 0x1aff], [0x1dc0, 0x1dff], [0x20d0, 0x20ff], [0x3099, 0x309a], [0xfe20, 0xfe2f]];

// The spaces narrower than a letter, which leave two marks as near as
// the two halves of one, the guard's `parts_no_marks`: the six-per-em,
// the punctuation, the thin, the hair and the narrow no-break.
const NARROW = [[0x2006, 0x2006], [0x2008, 0x200a], [0x202f, 0x202f]];

// A space of any width, and a letter past the plain ones.
const SPACE = /\s/;
const PAST_PLAIN = /[^\u0020-\u007e]/;
// How long a guard goes unable to measure a disk before the row says
// so, in seconds: as long as the guard waits before it says a disk
// measures again (`SETTLED` in modules/disk-guard/src/daemon/outage.rs).
// A measure that fails once reads at the next step, and a row that
// turned with each would say nothing.
const SETTLED = 60;

// Whether the character `code` is within one of `ranges`.
function among(ranges, code) {
    return ranges.some(range => code >= range[0] && code <= range[1]);
}

// Whether `one`, a whole character, is drawn in no room of its own, so
// the characters either side of it draw side by side. The guard asks
// its kit how wide a character is; this engine reads no property of
// one, but it puts the marks upon a letter in Unicode's order, so a
// character it moves behind the lowest of them (U+0334), or ahead of
// one above a letter (U+0301), is such a mark. One that Unicode keeps
// in place, a vowel sign or a mark that encloses its letter among
// them, isn't told, so a run such a mark parts is said as two marks
// where the guard says one. What draws nothing at all is a space
// already (AwayMark.js).
function takesNoRoom(one) {
    return (one + "\u0334").normalize("NFD") === "\u0334" + one
        || ("\u0301" + one).normalize("NFD") === one + "\u0301";
}

// A name another process chose, as the piece says it. A writer names
// itself, and the bar joins its pieces' words with line breaks: a line
// break, a control or a mark that turns a run of text about would draw
// a line of the name's own or reverse the piece's words, and one that
// draws nothing would read as no name. Each is said as a space, by the
// list the Marked Away piece keeps of them (AwayMark.js), which a list
// kept here would fall short of. The name is said between quotation
// marks, since said bare its own words read on as the piece's and a
// comma in it as a second writer. A run of marks in it that would
// close the quotation to the eye is said as one apostrophe, as the
// guard's notice says one (`named_by_itself` there): those of the list
// above, the apostrophe and its like among them, since two of those
// side by side draw as the mark, and they draw side by side with only
// what takes no room between them, or a space narrower than a letter.
// An accent upon a space is drawn as a mark by itself and one upon a
// mark with it, so each is of the run, and the letter Unicode spells
// as an apostrophe and an n is said as those two. An accent that opens
// the name has the quotation mark to sit upon, so the name begins as
// after a space. A middle dot is said
// as a full stop, since a row parts its side at one between spaces and
// gives the parts up from the last back. A name with a letter past the
// plain ones is set between marks that keep its direction to itself
// (U+2068, U+2069): two names of a script read from the right would
// else be laid out as one run, the second drawn first and each inside
// the other's quotation. A row draws its words as plain text, so what
// a name holds of markup is said as written.
function named(name) {
    const plain = AwayMark.plain(typeof name === "string" ? name : "");
    if (plain === "") {
        return NAMELESS;
    }
    let within = "";
    // Whether a mark is the last thing in it that takes room, and
    // whether a space is, as at its start.
    let marked = false;
    let spaced = true;
    for (const one of plain) {
        const code = one.codePointAt(0);
        const apostrophised = code === 0x149;
        const mark = apostrophised || among(CLOSES, code)
            || (marked || spaced) && among(UPON, code);
        const letter = apostrophised ? "n" : mark ? "" : one === "\u00b7" ? "." : one;
        if (mark && !marked) {
            within += "'";
        }
        const nearer = letter === "" || takesNoRoom(one) || among(NARROW, code);
        marked = (marked || mark) && nearer;
        spaced = SPACE.test(one) || spaced && takesNoRoom(one);
        within += letter;
    }
    return PAST_PLAIN.test(within) ? `"\u2068${within}\u2069"` : `"${within}"`;
}

// The writers `status`, a guard's, says it froze: its list, and none
// where it says no list, as a status that names none or is itself
// nothing does.
function frozenOf(status) {
    return Array.isArray(status?.frozen) ? status.frozen : [];
}

// What the row says of the `writers` frozen: each by its name, one
// that is no object having none. More than one are counted before the
// first name, where no name reaches: a name that reads as two, for all
// the marks above, is then one with no count before it.
function froze(writers) {
    const names = writers.map(writer => named(writer?.name)).join(", ");
    return writers.length > 1 ? `froze ${writers.length} writers: ${names}` : `froze ${names}`;
}

// What the hint says of the `writers` frozen: the disk the first was
// filling and its name, and how many more there are. A guard that
// takes up a scope found frozen, as one stopped between freezing and
// saving leaves it, names no disk where the writer has no file open on
// a watched one, and a writer with no name is said so in the sentence,
// which then ends on no colon.
function frozenFor(writers) {
    const first = writers[0];
    const path = AwayMark.plain(typeof first?.path === "string" ? first.path : "");
    const disk = path === "" ? "a disk" : path;
    const name = named(first?.name);
    const one = name === NAMELESS ? `A writer with no name was frozen for filling ${disk}`
        : `A writer was frozen for filling ${disk}: ${name}`;
    return writers.length > 1 ? `${one}, and ${writers.length - 1} more` : one;
}

// Whether its guard's status says no step of its can measure `disk`.
// A guard keeps such a disk as last measured, with since when
// (`unmeasured` in modules/disk-guard), so its room and its band are
// that old. The guard writes an object or nothing; whatever else
// stands there says so too, since held figures read as measured are
// the worse mistake.
function unmeasured(disk) {
    const said = disk?.unmeasured;
    return said !== undefined && said !== null;
}

// How long no step has measured `disk`, in seconds at `now`, or null
// where its status gives no time, or one yet to come: an age made up
// would be said as known.
function unmeasuredFor(disk, now) {
    const since = disk?.unmeasured?.since;
    return typeof since === "number" && since <= now ? now - since : null;
}

// Each guard's own word, among `statuses`, of each disk it says it
// can't measure. A disk both watch is here once for each that can't,
// since each clears its own and a pass is due only for a disk its
// guard measured.
function unmeasuredAmong(statuses) {
    return statuses.reduce((all, status) => all.concat(status?.filesystems ?? []), [])
        .filter(unmeasured);
}

// The one of `disks`, each unmeasured, that the row says at `now`:
// of those gone `SETTLED` or with no time given, the one that `leads`,
// or null.
function unmeasuredLead(disks, now, leads) {
    const settled = disk => {
        const lasted = unmeasuredFor(disk, now);
        return lasted === null || lasted >= SETTLED;
    };
    return disks.filter(settled)
        .reduce((first, disk) => first === null || leads(disk, first) ? disk : first, null);
}

// The one of `dark`, the disks no guard measures as the row says
// them, that the row says unmeasured at `now`, or null: of those some
// guard's own word among `words` says so of, with one such word gone
// `SETTLED` or with no time given, the one that `leads`. Each is its
// own entry where that says so, so its room and its age are one
// guard's, and else the word of the guard that does: a guard gone
// quiet left figures with no word.
function unmeasuredUnseen(dark, words, now, leads) {
    const said = disk => {
        const own = words.filter(word => word.path === disk.path);
        const settled = unmeasuredLead(own, now, () => false) !== null;
        return settled ? (unmeasured(disk) ? disk : own[0]) : null;
    };
    return dark.map(said).filter(disk => disk !== null)
        .reduce((first, disk) => first === null || leads(disk, first) ? disk : first, null);
}

// What the Disks place holds of `disk` where no guard measures it, or
// null of one some guard does: how long ago, in seconds, it had the
// room its entry says (`lasted`), null where nobody knows: no status
// says since when, or the entry is a quiet guard's and the word
// another's, whose figures and time are not this entry's. `told` is
// how the piece reads the guards: `dark`, the disks
// none measures, `words`, each guard's own word of a disk it can't
// measure, and `now`. A disk is held so only once one word of it has
// gone its minute, as the row says it (unmeasuredUnseen), so the place
// and the row never disagree about a disk.
function heldOf(disk, told) {
    const held = unmeasuredUnseen(told.dark.filter(one => one.path === disk.path), told.words,
        told.now, () => false);
    if (held === null) {
        return null;
    }
    return { lasted: unmeasured(disk) ? unmeasuredFor(held, told.now) : null };
}

// A disk's room as the Disks place says it beside the disk: `room`
// free as it stands where a guard measures it. Where none does
// (`held`), `room` is what it last had, said as unmeasured with how
// long ago (`ago`, "" where nobody knows), since held figures read as
// the room now are the worse mistake.
function roomSaid(room, held, ago) {
    if (!held) {
        return `${room} free`;
    }
    return ago === "" ? `unmeasured, last ${room} free` : `unmeasured, ${room} free ${ago} ago`;
}

// A disk's `path` as a line says it. It is a status's own text, so it
// is said in plain characters, and one that is no text, or none a
// line shows, as a disk with no name.
function pathSaid(path) {
    const at = typeof path === "string" ? AwayMark.plain(path) : "";
    return at === "" ? "a disk" : at;
}

// What the row says of the unmeasured disk at `path`: which disk,
// unless it is the one the row speaks for (`leads`), and that one
// guard of two can't, unless none measures it (`alone`).
function unmeasuredSaid(path, leads, alone) {
    const where = leads ? "" : `${pathSaid(path)} `;
    return `${where}unmeasured${alone ? "" : " by one guard"}`;
}

// What a pass that reached nothing says of how it ended. One that only
// gave way is no stop of the guard's own, and says what it gave way to
// in the bar's own few words, by the kind its status names: the guard's
// phrase for it is as long as a sentence and, for a thaw, holds a name
// its writer chose, so it is never drawn here. The pass gave way in the
// past, so nothing here says that a hold still stands. A guard from
// before the kinds names only its phrase, and a later one may name a
// kind unknown here: each says only that the pass gave way.
function ended(last) {
    const said = text => typeof text === "string" && text !== "";
    const to = last.way === "short" ? "a disk shorter of room"
        : last.way === "thaw" ? "a thaw"
        : last.way === "mark" ? "a writers' hold"
        : last.way === "call" ? "a call"
        : null;
    return to !== null ? `its last pass gave way to ${to}`
        : said(last.way) || said(last.gave_way) ? "its last pass gave way"
        : `its last pass ${last.end}`;
}

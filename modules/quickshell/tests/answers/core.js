// The cases of core for the launcher's answers, which ../answers.qml runs
// with every other place's; its opening comment says how.
.import "common.js" as Common
.import "../Asking.js" as Asking
.import "../Becoming.js" as Becoming
.import "../Standing.js" as Standing
.import "../Cameras.js" as Cameras
.import "../Seen.js" as Seen
.import "../TalkOn.js" as TalkOn
.import "../SessionRow.js" as SessionRow

function run(failures) {
    let asked = 0;
    const machine = Common.checker(failures, () => asked++);
    // What a URL said stands while it's asked, then for its fresh
    // time after an answer, or the failure's time after a failure, and
    // is asked again after either.
    const standing = [
        ["nothing asked yet", null, 0, false],
        ["still being asked", { pending: true, at: 0 }, 60000, true],
        ["an answer, fresh", { at: 0 }, 59999, true],
        ["an answer, stale", { at: 0 }, 60000, false],
        ["a failure, fresh", { failed: true, at: 0 }, 9999, true],
        ["a failure, stale", { failed: true, at: 0 }, 10000, false]
    ];
    for (const [what, entry, now, stands] of standing) {
        asked++;
        if (Asking.stands(entry, now, 60000, 10000) !== stands) {
            failures.push(`${what} ${stands ? "was asked again" : "wasn't asked again"}`);
        }
    }

    // One still being asked is given up on once its patience has
    // passed, and nothing else ever is.
    const overdue = [
        ["nothing asked yet", null, 0, null],
        ["just asked", { pending: true, at: 1000 }, 1000, 5000],
        ["nearly given up on", { pending: true, at: 1000 }, 5999, 1],
        ["given up on", { pending: true, at: 1000 }, 6000, 0],
        ["long given up on", { pending: true, at: 1000 }, 60000, 0],
        ["answered", { at: 1000 }, 60000, null],
        ["failed", { failed: true, at: 1000 }, 60000, null]
    ];
    for (const [what, entry, now, left] of overdue) {
        asked++;
        const got = Asking.overdueIn(entry, now, 5000);
        if (got !== left) {
            failures.push(`${what} was given up on in ${got}, not ${left}`);
        }
    }

    // What a URL last said stands while it's asked again, and an answer
    // saying the same again is nothing new, so its provider says nothing:
    // a lookup of a public IPv6 address on a machine with no IPv6 route
    // failed each time it was asked, and every closing made Network's 11
    // rows again for it (2026-11-11, 20:08 to 20:19).
    const failure = { pending: false, failed: true, at: 0 };
    const retried = Asking.askedAgain(failure, 10000);
    machine("a failure asked again still says it failed", [retried.pending, retried.failed],
        [true, true]);
    machine("the same failure again is nothing new",
        Asking.heard(retried, { status: 0, text: "" }, 10050), false);
    const address = { pending: false, failed: false, at: 0, value: { ip: "192.0.2.7" } };
    machine("the same answer again is nothing new", Asking.heard(Asking.askedAgain(address, 1),
        { status: 200, text: '{"ip": "192.0.2.7"}' }, 2), false);
    machine("another answer is new", Asking.heard(Asking.askedAgain(address, 1),
        { status: 200, text: '{"ip": "192.0.2.8"}' }, 2), true);
    machine("a failure after an answer is new", Asking.heard(Asking.askedAgain(address, 1),
        { status: 503, text: "" }, 2), true);
    const first = Asking.askedAgain(undefined, 1);
    machine("nothing said yet, while it's asked", [first.value, first.failed], [undefined,
        false]);
    machine("the first answer is new", Asking.heard(first, { status: 200, text: "{}" }, 2), true);
    machine("an answer says when it came", [first.at, first.pending], [2, false]);
    machine("giving up on a failure again is nothing new",
        Asking.gaveUp(Asking.askedAgain(failure, 10000), 15000), false);
    machine("giving up on an answer is new",
        Asking.gaveUp(Asking.askedAgain(address, 1), 5001), true);

    // How things stand in the foot, as room runs short: the least of
    // each, then each its glyph by rank, and no glyph ever gives way,
    // each a character wide here, two between.
    const fact = (sign, glance, least, collapse) => ({ sign, glance, least, entry: { collapse } });
    const facts = [fact("", "17:30", "17:30", null), fact("", "Sat 24 Oct", "Sat 24 Oct", 3),
        fact("B", "50% 0:02 left", "50%", 20), fact("N", "", "", 10), fact("V", "40%", "", 0),
        fact("R", "$9 today", "$9", 5), fact("R", "2 working", "2", 6)];
    const footFor = room => Standing.fitted(facts, told => told.reduce((sum, one) => sum
        + one.said.length, 0) + 2 * Math.max(0, told.length - 1) <= room)
        .map(one => one.said).join("  ");
    for (const [room, said] of [
        [100, "17:30  Sat 24 Oct  B 50% 0:02 left  N  V 40%  R $9 today  2 working"],
        [39, "17:30  Sat 24 Oct  B 50%  N  V  R $9  2"],
        // The date has no glyph, so it gives way where it'd shrink.
        [30, "17:30  B 50%  N  V  R $9  2"],
        // The day's spend and the agents as their glyph are one robot.
        [22, "17:30  B 50%  N  V  R"],
        [17, "17:30  B  N  V  R"],
        // Every glyph stays, however short the room, as the time does.
        [12, "17:30  B  N  V  R"],
        [3, "17:30  B  N  V  R"]
    ]) {
        machine(`how things stand in ${room}`, footFor(room), said);
    }
    // Once the foot has had to read shorter, it reads no longer until
    // the launcher closes, though there's room again.
    const roomy = told => told.reduce((sum, one) => sum + one.said.length, 0)
        + 2 * Math.max(0, told.length - 1) <= 100;
    const tight = Standing.fittedFrom(facts, told => told.reduce((sum, one) => sum
        + one.said.length, 0) + 2 * Math.max(0, told.length - 1) <= 22, 0);
    machine("short of room, the foot reads shorter", tight.told.map(one => one.said).join("  "),
        "17:30  B 50%  N  V  R");
    machine("and with room again, no longer", Standing.fittedFrom(facts, roomy, tight.stage)
        .told.map(one => one.said).join("  "), "17:30  B 50%  N  V  R");
    machine("from the first way, as long as there's room", Standing.fittedFrom(facts, roomy, 0)
        .stage, 0);
    machine("a way past the last is the last", Standing.fittedFrom(facts, roomy, 99)
        .told.map(one => one.said).join("  "), "17:30  B  N  V  R");
    // The keys in the room the facts leave them, Return first as told:
    // those furthest from Return give way first, never Return nor
    // Space ? just before it, each key its letters wide here, two
    // between, as visual's foot over a full list at 2.
    const visualKeys = [["\u21b5", "open 2"], [":", "commands"], ["d", "close"], ["y", "copy"],
        ["Space ?", "keys"]];
    const keysWide = keys => keys.reduce((sum, key) => sum + `${key[0]} ${key[1]}`.length, 0)
        + 2 * Math.max(0, keys.length - 1);
    for (const [room, kept] of [
        [60, "\u21b5 : d y Space ?"],
        [44, "\u21b5 d y Space ?"],
        [33, "\u21b5 y Space ?"],
        [26, "\u21b5 Space ?"],
        [5, "\u21b5 Space ?"]
    ]) {
        machine(`the foot's keys in ${room}`, Standing.keysFitted(visualKeys, keysWide, room)
            .map(key => key[0]).join(" "), kept);
    }
    machine("Return alone stays", Standing.keysFitted([["\u21b5", "open"]], keysWide, 0)
        .length, 1);
    // A tell too wide for its room is cut at whole words behind an
    // ellipsis: its name first, down to its first word, then its words,
    // no dot or space left before the ellipsis; one that fits, and what
    // follows it, stay as told, as does its colour.
    const tell = [["Listening Quest Two", "not opened \u00b7 it runs far away", "alert"]];
    for (const [room, said] of [
        [60, "Listening Quest Two|not opened \u00b7 it runs far away"],
        [49, "Listening Quest Two|not opened \u00b7 it runs far away"],
        [48, "Listening Quest\u2026|not opened \u00b7 it runs far away"],
        [42, "Listening\u2026|not opened \u00b7 it runs far away"],
        [38, "Listening\u2026|not opened \u00b7 it runs far\u2026"],
        [32, "Listening\u2026|not opened \u00b7 it runs\u2026"],
        [24, "Listening\u2026|not opened\u2026"],
        [3, "Listening\u2026|not\u2026"]
    ]) {
        machine(`a tell in ${room}`, Standing.toldCut(tell, keysWide, room)
            .map(key => `${key[0]}|${key[1]}`).join(" "), said);
    }
    machine("a tell cut keeps its colour and what follows it",
        Standing.toldCut(tell.concat([["d", "close"]]), keysWide, 56),
        [["Listening Quest\u2026", "not opened \u00b7 it runs far away", "alert"], ["d", "close"]]);
    machine("a key beside a tell is never cut, with no room at all for either",
        Standing.toldCut(tell.concat([["d", "close"]]), keysWide, 3),
        [["Listening\u2026", "not\u2026", "alert"], ["d", "close"]]);
    machine("nothing told is nothing cut", Standing.toldCut([], keysWide, 0), []);
    // A hold taken back is told as its why and then what wasn't done
    // beside its mark, each said as one text, its spaces no-break
    // (Becoming.told), and what wasn't done says in how many words it
    // names the thing. That goes first, to its name, since he pressed it
    // a moment ago; then the why, which he doesn't know, a word at a
    // time. A why left under three words goes whole, its entry with it,
    // and what wasn't done is said again from its whole in the room that
    // leaves, then cut to its name and at the last through it. The mark
    // is never cut, and each text keeps the space it had. Such a tell
    // was cut at no width: its why read as one word, and its second
    // entry was never looked at.
    const nb = text => text.replace(/ /g, "\u00a0");
    const colours = { what: "alert", why: "muted" };
    const refused = Becoming.told({ mark: "x", what: "Starts Stopped not let start",
        why: "the node's answer couldn't be read, so they may start already", named: 2 }, colours);
    const undone = what => ["x", nb(what), "alert", "alert", false, 2];
    for (const [room, why, what] of [
        [100, "the node's answer couldn't be read, so they may start already",
            "Starts Stopped not let start"],
        [90, "the node's answer couldn't be read, so they may start already",
            "Starts Stopped not let\u2026"],
        [80, "the node's answer couldn't be read, so they may start\u2026", "Starts Stopped\u2026"],
        [60, "the node's answer couldn't be read, so\u2026", "Starts Stopped\u2026"],
        [40, "the node's answer\u2026", "Starts Stopped\u2026"]
    ]) {
        machine(`a refusal's tell in ${room}`, Standing.toldCut(refused, keysWide, room),
            [[nb(why), "", "muted"], undone(what)]);
    }
    // At 37 the why would be two words, so it goes, and all that wasn't
    // done fits again; from 29 that is cut too, and under its name last.
    for (const [room, what] of [[37, "Starts Stopped not let start"],
        [29, "Starts Stopped not let\u2026"], [20, "Starts Stopped\u2026"], [3, "Starts\u2026"]]) {
        machine(`a refusal's tell in ${room}, its why gone`,
            Standing.toldCut(refused, keysWide, room), [undone(what)]);
    }
    machine("a key after a refusal's tell is never cut",
        Standing.toldCut(refused.concat([["d", "close it"]]), keysWide, 3),
        [undone("Starts\u2026"), ["d", "close it"]]);
    // The everyday refusal: a thing named in one word, and a why of two,
    // which can only stay or go.
    const late = Becoming.notDone({ late: "{object} not {did} yet", noAnswer: "no answer",
        done: "done", did: { off: "turned off" } }, "Home-5G", "off", "");
    const unanswered = Becoming.told(Object.assign({ mark: "x" }, late), colours);
    const wifi = what => ["x", nb(what), "alert", "alert", false, 1];
    machine("a short why stays while the name fits beside it",
        Standing.toldCut(unanswered, keysWide, 24),
        [[nb("no answer"), "", "muted"], wifi("Home-5G\u2026")]);
    machine("and goes once it doesn't, for more of what wasn't done",
        Standing.toldCut(unanswered, keysWide, 20), [wifi("Home-5G not\u2026")]);
    // What names nothing, as a link that found no place says, keeps what
    // it says: its why gives way first, and goes before a word of it does.
    const unlisted = Becoming.told({ mark: "x", what: "the link named a machine nothing lists",
        why: "no node of yours has said it holds it, or none has answered" }, colours);
    const link = what => ["x", nb(what), "alert", "alert"];
    machine("a tell that names nothing cuts its why first",
        Standing.toldCut(unlisted, keysWide, 70),
        [[nb("no node of yours has said\u2026"), "", "muted"],
            link("the link named a machine nothing lists")]);
    machine("and lets it go before what it says",
        Standing.toldCut(unlisted, keysWide, 50), [link("the link named a machine nothing lists")]);
    machine("which is cut last", Standing.toldCut(unlisted, keysWide, 30),
        [link("the link named a machine\u2026")]);
    // A tell said with no why gives way in what it says, and its empty
    // why, which would draw a dot before nothing, goes too.
    const whence = Becoming.told({ mark: "x", what: "words from the line above", why: "" },
        { what: "text", why: "muted" });
    machine("a tell with no why is cut in what it says",
        Standing.toldCut(whence, keysWide, 20),
        [["x", nb("words from the\u2026"), "text", "text"]]);
    // A newer word said ahead of an older tell bears no colour, so the
    // two are no hold taken back: only the first entry gives way, as before.
    machine("two tells said together are no hold taken back", Standing.toldCut(
        [["refused words here now", ""], ["Name Of It", "said long words here", "alert"]],
        keysWide, 20), [["refused\u2026", ""], ["Name Of It", "said long words here", "alert"]]);
    // On the find they give way by need instead, the words named first
    // going first, in their order, wherever they're drawn: the
    // completion, whose ghost the line shows, then next time, and
    // Tab in never, though it's drawn furthest from Return so nothing
    // slides as it comes and goes (VKCF3Z, 2026-11-06).
    const findKeys = [["\u21b5", "start"], ["Ctrl+]", "in"], ["Ctrl+Y", "complete"],
        ["Super+\u21b5", "next time"]];
    for (const [room, kept] of [
        [54, "\u21b5 Ctrl+] Ctrl+Y Super+\u21b5"],
        [40, "\u21b5 Ctrl+] Super+\u21b5"],
        [30, "\u21b5 Ctrl+]"],
        [5, "\u21b5 Ctrl+]"]
    ]) {
        machine(`the find's keys in ${room}`, Standing.keysFitted(findKeys, keysWide, room,
            ["complete", "next time"]).map(key => key[0]).join(" "), kept);
    }
    // At rest Tab in gives way first, then d and y, so - up and the colon
    // outlast them; a d that lasts, as For You's Clear It does, gives way
    // after the colon instead, and still before - up. What gives way names
    // each of a row's own keys by the key itself, read here by its word.
    const worded = order => order.map(one => Array.isArray(one) ? one[1] : one);
    const restKeys = verb => [["\u21b5", "open"], ["Tab", "in"], ["-", "up"], ["d", verb],
        ["y", "copy"], [":", "commands"], ["Space ?", "keys"]];
    const dAndY = (verb, ending) => [Standing.endingKey("d", verb, ending), ["y", "copy"]];
    const resting = (verb, ending, room) => Standing.keysFitted(restKeys(verb), keysWide, room,
        Standing.restYielding("in", dAndY(verb, ending), "commands"))
        .map(key => key[0]).join(" ");
    for (const [room, closing, clearing] of [
        [63, "\u21b5 Tab - d y : Space ?", "\u21b5 Tab - d y : Space ?"],
        [55, "\u21b5 - d y : Space ?", "\u21b5 - d y : Space ?"],
        [47, "\u21b5 - y : Space ?", "\u21b5 - d : Space ?"],
        [38, "\u21b5 - : Space ?", "\u21b5 - d Space ?"],
        [32, "\u21b5 : Space ?", "\u21b5 - Space ?"],
        [20, "\u21b5 Space ?", "\u21b5 Space ?"]
    ]) {
        machine(`a row's keys at rest in ${room}`, resting("close", { ends: "close" }, room),
            closing);
        machine(`and with a d that lasts in ${room}`,
            resting("clear", { ends: "clear", lasts: true }, room), clearing);
    }
    // At rest the foot writes an operator's key as it is pressed on one
    // row, doubled; visual's says each once, and no other key is touched.
    machine("an operator's key is written as pressed on one row, and once over rows chosen",
        [Standing.pressed("d"), Standing.pressedOnce([["dd", "close"], ["yy", "copy"],
            ["\u21b5", "open"], ["d", "close"]], { d: "ending", y: "copy" })],
        ["dd", [["d", "close"], ["y", "copy"], ["\u21b5", "open"], ["d", "close"]]]);
    // The mark rides on d's own key, so nothing matches an ending to its
    // key by its word: two rows whose d says the same word differ by it.
    machine("d's key is marked only where its ending says it lasts",
        [Standing.endingKey("d", "clear", { lasts: true }),
            Standing.endingKey("d", "clear", { ends: "clear" }),
            Standing.endingKey("d", "clear", { lasts: "yes" })],
        [["d", "clear", undefined, undefined, true], ["d", "clear"], ["d", "clear"]]);
    // The mark stands past a key's colours, which KeyHints.qml reads third
    // and fourth: stood third, it was taken for the key's colour and the d
    // drawn in none (2026-12-07).
    machine("and a d that lasts names no colour for its key or its word",
        Standing.endingKey("d", "clear", { lasts: true }).slice(2, 4)
            .map(hue => hue === undefined), [true, true]);
    machine("a d that lasts gives way after y and the colon",
        worded(Standing.restYielding("in", dAndY("clear", { lasts: true }), "commands")),
        ["in", "copy", "commands", "clear"]);
    machine("one that doesn't leaves the colon out of what gives way",
        worded(Standing.restYielding("in", dAndY("clear", {}), "commands")),
        ["in", "clear", "copy"]);
    machine("and so does a row with no d at all",
        worded(Standing.restYielding("in", [["y", "copy"]], "commands")), ["in", "copy"]);
    machine("and words a place leaves unsaid are left out",
        worded(Standing.restYielding(undefined, [["d", "close"]], undefined)), ["close"]);
    // ss, the one way to save an entry for later, outlasts the colon as
    // well and gives way just before a d that lasts (Y2YBTS, 2026-12-18:
    // first to go, a look's foot at 1.5 named no way to save it). Each of
    // a row's own keys gives way by itself and never by its word, since
    // an ask's d and its s both say "later".
    const saving = Standing.savingKey("ss", "later");
    const lasting = Standing.endingKey("dd", "later", { lasts: true });
    const owned = [lasting, saving, ["yy", "copy"]];
    machine("a save gives way after y and the colon, and before a d that lasts",
        Standing.restYielding("in", owned, "commands"),
        ["in", ["yy", "copy"], "commands", saving, lasting]);
    machine("and after the colon where no d lasts",
        Standing.restYielding("in", [["dd", "close"], saving], "commands"),
        ["in", ["dd", "close"], "commands", saving]);
    machine("a save's mark names no colour for its key or its word",
        saving.slice(2, 4).map(hue => hue === undefined), [true, true]);
    const asks = [["\u21b5", "answer"], ["Tab", "in"], ["-", "up"]].concat(owned,
        [[":", "commands"], ["Space ?", "keys"]]);
    for (const [room, kept] of [
        [68, "\u21b5 - dd ss : Space ?"],
        [59, "\u21b5 - dd ss Space ?"],
        [47, "\u21b5 - dd Space ?"],
        [37, "\u21b5 - Space ?"]
    ]) {
        machine(`an ask's keys at rest in ${room}`, Standing.keysFitted(asks, keysWide, room,
            Standing.restYielding("in", owned, "commands")).map(key => key[0]).join(" "), kept);
    }
    // The foot is told the selected row's d and y again only where
    // they'd say something new.
    const notes = { name: "Notes" };
    const screens = { name: "Screens" };
    const closes = [["d", "close"]];
    for (const [what, last, row, keys, anew] of [
        ["none before and none now tell nothing", { row: notes, keys: [] }, screens, [], false],
        ["the same row's same keys tell nothing", { row: notes, keys: closes }, notes,
            [["d", "close"]], false],
        ["another row's keys, though alike, are told", { row: notes, keys: closes }, screens,
            closes, true],
        ["keys where none were are told", { row: screens, keys: [] }, notes, closes, true],
        ["and none where keys were", { row: notes, keys: closes }, screens, [], true],
        ["and a key's other word", { row: notes, keys: closes }, notes,
            [["d", "quit"]], true]
    ]) {
        machine(what, Standing.toldAnew(last, row, keys), anew);
    }

    // Whether a provider's rows can be seen, so it watches its daemon
    // only then: never once only asked, and never with the launcher
    // closed unless a terminal just showed them.
    const watcher = {};
    const its = { live: watcher };
    const closed = { open: false, answer: its, held: [], matches: [], placed: ["heat"] };
    const opened = fields => Object.assign({ open: true, answer: null, held: [], matches: [],
        placed: [] }, fields);
    machine("unseen with the launcher closed, whatever it last held",
        Seen.seen(closed, watcher, ["heat"]), false);
    machine("unseen with the launcher open on something else",
        Seen.seen(opened({ answer: { live: {} }, placed: ["power"] }), watcher, ["heat"]),
        false);
    machine("seen as its answer", Seen.seen(opened({ answer: its }), watcher, []), true);
    machine("seen stepped into", Seen.seen(opened({ held: [{ row: its }] }), watcher, []),
        true);
    machine("seen among what's found", Seen.seen(opened({ matches: [its] }), watcher, []),
        true);
    // A collection's own row, and a member of it found from outside,
    // are the collection's (Launcher.qml's into and gathered rows).
    machine("seen stepped into as a collection",
        Seen.seen(opened({ held: [{ row: { from: watcher } }] }), watcher, []), true);
    machine("seen as a collection's member found from outside",
        Seen.seen(opened({ matches: [{ from: watcher }] }), watcher, []), true);
    machine("unseen inside another collection",
        Seen.seen(opened({ held: [{ row: { from: {} } }] }), watcher, []), false);
    machine("seen in a place holding its row",
        Seen.seen(opened({ placed: ["heat"] }), watcher, ["heat"]), true);
    // A place the selection rests on is about to be stepped into, so what it
    // holds is watched ahead, and the step's own frame says how it stands;
    // one only passed over, as an arrow goes by, starts no watch.
    const machinePlace = { category: { id: "machine", holds: ["heat", "power"] } };
    machine("seen in a place the selection rests on",
        Seen.seen(opened({ selected: machinePlace, restsOn: machinePlace }), watcher, ["heat"]),
        true);
    machine("unseen in a place the selection only passes",
        Seen.seen(opened({ selected: machinePlace, restsOn: null }), watcher, ["heat"]), false);
    machine("unseen in a rested place holding others",
        Seen.seen(opened({ restsOn: machinePlace }), watcher, ["windows"]), false);
    machine("seen as the place it says how things stand in",
        Seen.seen(opened({ matches: [{ category: { id: "energy" } }] }), watcher,
            ["energy", "power"]), true);
    machine("seen by a terminal's show with the launcher closed",
        Seen.seen(Object.assign({}, closed, { terminalSees: { walked: [], listed: [its] } }),
            watcher, []), true);
    machine("no launcher sees nothing", Seen.seen(null, watcher, ["heat"]), false);
    // Its answer is made from what the daemon says, so words that ask
    // it watch it first, and a row a condition holds back until the
    // daemon says is still watched where its place holds it.
    const asking = typed => typed === "heat";
    machine("seen as what's typed asks it",
        Seen.seen(opened({ typed: "heat" }), watcher, [], asking), true);
    machine("unseen as what's typed asks another",
        Seen.seen(opened({ typed: "battery" }), watcher, [], asking), false);
    machine("unseen as words ask it with the launcher closed",
        Seen.seen(Object.assign({}, closed, { answer: null, typed: "heat" }), watcher, [],
            asking), false);
    machine("a question is asked whole", Seen.asks(["battery"], "battery"), true);
    machine("a question is asked in the plural", Seen.asks(["fan"], "fans"), true);
    machine("a question is asked by its start", Seen.asks(["battery"], "batt"), true);
    machine("two letters start no question", Seen.asks(["battery"], "ba"), false);
    machine("another word asks nothing", Seen.asks(["battery"], "heat"), false);
    machine("seen in a place holding it before its condition holds it back",
        Seen.seen(opened({ category: { holds: ["energy", "heat"] } }), watcher, ["heat"]),
        true);
    // Every provider that watches asks again on every key, over rows a
    // whole place lists by the thousand, so what's found is read once
    // for all of them rather than once each.
    let rowsRead = 0;
    const counted = Array.from({ length: 100 }, () => ({
        get live() {
            rowsRead += 1;
            return undefined;
        }
    }));
    const listing = opened({ matches: counted });
    for (const provider of [watcher, {}, {}, {}, {}, {}]) {
        Seen.seen(listing, provider, ["heat"]);
    }
    machine("what's found is read once for six providers asking", rowsRead, counted.length);
    // A letter and its Backspace list one place's rows and then its whole
    // list again, which was read afresh on each (2026-11-11).
    rowsRead = 0;
    const whole = counted.slice();
    const letter = whole.slice(0, 10);
    for (const shown of [whole, letter, whole, letter]) {
        Seen.seen(opened({ matches: shown }), watcher, ["heat"]);
    }
    machine("a list shown again is read once", rowsRead, whole.length + letter.length);
    machine("what's found still says whose it is when read once",
        Seen.seen(opened({ matches: [{ from: {} }, its] }), watcher, []), true);
    // What each camera says of itself, from sysfs and desk-facts.
    machine("a loopback's format at a fraction of frames",
        Cameras.loopback("NV12:1920x1080@300000/10000\n"), "NV12 1920 \u00d7 1080 at 30");
    machine("a loopback's format at whole frames", Cameras.loopback("GREY:648x368@30"),
        "GREY 648 \u00d7 368 at 30");
    machine("a loopback's format as usually written", Cameras.loopback("MJPG:640x480@15/1"),
        "MJPEG 640 \u00d7 480 at 15");
    machine("no loopback format", Cameras.loopback(""), "");
    machine("a sensor on the bus", Cameras.sensor("i2c-OVTI08F4:00"),
        { id: "OVTI08F4", lights: "OVTI08F4_00::" });
    machine("not a sensor", Cameras.sensor("i2c-17"), null);
    const cameraColour = "OVTI08F4_00::";
    const cameraInfrared = "HIMX1092_00::";
    machine("a sensor's privacy light",
        Cameras.light(`${cameraColour}privacy_led`, cameraColour), "privacy");
    machine("a sensor's IR light",
        Cameras.light(`${cameraInfrared}ir_flood_led`, cameraInfrared), "flood");
    machine("another sensor's light",
        Cameras.light(`${cameraInfrared}ir_flood_led`, cameraColour), "");
    machine("the keyboard's light", Cameras.light("dell::kbd_backlight", "OVTI08F4_00::"), "");
    machine("where the laptop's cameras sit", Cameras.place({ panel: "front", vertical: "center",
        horizontal: "right", lid: "no" }), "front, centre right");
    machine("a camera dead centre, in the lid", Cameras.place({ panel: "front",
        vertical: "center", horizontal: "center", lid: "yes" }), "front, centre, in the lid");
    machine("a camera the firmware doesn't place", Cameras.place({ panel: "unknown",
        vertical: "", horizontal: "", lid: "" }), "");
    machine("powered a moment", Cameras.lasted(999), "0 s");
    machine("powered for minutes", Cameras.lasted(678291), "11 min");
    machine("powered for hours", Cameras.lasted(7500000), "2 h 5 min");
    machine("powered for whole hours", Cameras.lasted(7200000), "2 h");
    const cameraFacts = [{ name: "streaming", value: "MJPEG 1920 \u00d7 1080 at 30" },
        { name: "MJPEG", value: "3840 \u00d7 2160 at 30; 1920 \u00d7 1080 at 60" },
        { name: "YUYV", value: "640 \u00d7 480 at 30" },
        { name: "H.264", value: "1920 \u00d7 1080 at 30" },
        { name: "field of view", value: "90\u00b0" }, { name: "USB", value: "5 Gbit/s" },
        { name: "firmware", value: "release 3.17" }];
    const cameraSplit = Cameras.formats(cameraFacts);
    machine("a camera's formats", cameraSplit.modes.map(shown => shown.name),
        ["MJPEG", "YUYV", "H.264"]);
    machine("a camera's other facts", cameraSplit.rest.map(shown => shown.name),
        ["streaming", "field of view", "USB", "firmware"]);
    machine("a camera with no facts", Cameras.formats(undefined), { modes: [], rest: [] });

    // Ask talks a question over with the orchestrator running first in how
    // sessions stand, as the agents daemon ranks them, whatever order the
    // Orchestrators place lists them in; one not ranked yet goes last. Each
    // rank is read from a row as the daemon serves it, as Agents reads it.
    const orchestrator = named => ({ one: { address: named }, session: { address: named } });
    const talkTo = (listed, daemonRows) => TalkOn.firstToTalk(listed.map(orchestrator),
        running => SessionRow.rankOf(daemonRows.get(running.address)))?.one.address ?? null;
    const rows = given => new Map(given.map(([named, rank]) => [named, { held: { rank } }]));
    const served = rows([["KELP", 3], ["REEF", 0], ["TERN", 0]]);
    machine("Ask talks to the one needing Joel, though listed after one listening",
        talkTo(["KELP", "REEF", "TERN"], served), "REEF");
    machine("one the daemon hasn't served a row for goes after one it has",
        talkTo(["SKUA", "KELP"], served), "KELP");
    machine("one served with no rank goes after one ranked",
        talkTo(["SKUA", "KELP"], new Map([["SKUA", { held: {} }], ["KELP", { held: { rank: 3 } }]])),
        "KELP");
    machine("one ranked null, empty, false or a word goes after one ranked",
        [null, "", false, "0"].map(odd => talkTo(["SKUA", "KELP"], rows([["SKUA", odd],
            ["KELP", 3]]))), ["KELP", "KELP", "KELP", "KELP"]);
    machine("none ranked, the first listed", talkTo(["SKUA", "GULL"], new Map()), "SKUA");
    machine("none running, none to talk to", talkTo([], served), null);
    return asked;
}

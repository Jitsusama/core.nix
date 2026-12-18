// The cases of the foot's keys for the launcher's answers, which
// ../answers.qml runs with every place's; its opening comment says how.
// They hold which keys give way by need, short of room, on the find and
// on a row at rest, how an operator's key is written and marked, and
// which marks give way to an entry's three keys; the keys that give way
// as drawn, the facts down to their marks and a tell's cut are core.js's.
.import "common.js" as Common
.import "../Standing.js" as Standing

function run(failures) {
    let asked = 0;
    const machine = Common.checker(failures, () => asked++);
    // Each key its letters wide here, two between, as core.js's are.
    const keysWide = keys => keys.reduce((sum, key) => sum + `${key[0]} ${key[1]}`.length, 0)
        + 2 * Math.max(0, keys.length - 1);
    // On the find they give way by need, the words named first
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
    // well and gives way just before a d that lasts (Y2YBTS, 2026-12-18).
    // Each of a row's own keys gives way by itself and never by its word,
    // since an ask's d and its s both say "later".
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
    // On an entry of For You the three keys that say what becomes of it
    // outlast every other: Return with its verb and what comes of it, then
    // dd, then ss, then Space ?, and Tab in, yy, the colon and - up give
    // way before any of them (O3RDTN's ruling of 2026-12-18: a thing is
    // read only by a key whose foot said it would be).
    const entry = { up: "up", keys: "keys" };
    machine("on an entry - up and Space ? give way before the save and the d that lasts",
        Standing.restYielding("in", owned, "commands", entry),
        ["in", ["yy", "copy"], "commands", "up", "keys", saving, lasting]);
    const looks = [["\u21b5", "open, seen"], ["Tab", "in"], ["-", "up"],
        Standing.endingKey("dd", "clear", { lasts: true }), saving, ["yy", "copy"],
        [":", "commands"], ["Space ?", "keys"]];
    for (const [room, kept] of [
        [81, "\u21b5 Tab - dd ss yy : Space ?"],
        [73, "\u21b5 - dd ss yy : Space ?"],
        [64, "\u21b5 - dd ss : Space ?"],
        [52, "\u21b5 - dd ss Space ?"],
        [46, "\u21b5 dd ss Space ?"],
        [32, "\u21b5 dd ss"],
        [22, "\u21b5 dd"],
        [10, "\u21b5 dd"]
    ]) {
        machine(`an entry's keys at rest in ${room}`, Standing.keysFitted(looks, keysWide, room,
            Standing.restYielding("in", looks.slice(3, 6), "commands", entry))
            .map(key => key[0]).join(" "), kept);
    }
    asked += marksYield(failures, looks, keysWide);
    return asked;
}

// Where an entry's Return, dd and ss still lack room beside every mark
// and the time, the marks give way to those three alone, lowest rank
// first and the time last, and stay gone until the launcher closes; no
// other key ever takes a mark's room (O3RDTN's ruling of 2026-12-18,
// beside Joel's of 2026-10-28, "i want icons to be able to be there as
// much as possible"). `looks` is a look's keys at rest, each `keysWide`.
function marksYield(failures, looks, keysWide) {
    let asked = 0;
    const machine = Common.checker(failures, () => asked++);
    const yielding = Standing.restYielding("in", looks.slice(3, 6), "commands",
        { up: "up", keys: "keys" });
    for (const [room, most, kept] of [
        [46, 60, "\u21b5 dd ss Space ?"],
        [30, 32, "\u21b5 dd ss"],
        [30, 60, "\u21b5 dd ss"],
        [30, 31, "\u21b5 dd"]
    ]) {
        machine(`an entry's keys in ${room}, or ${most} with no marks`,
            Standing.entryFitted(looks, keysWide, { room, most }, yielding)
                .map(key => key[0]).join(" "), kept);
    }
    // The facts of core.js's foot, each a character wide, two between.
    const fact = (sign, glance, least, collapse) => ({ sign, glance, least, entry: { collapse } });
    const facts = [fact("", "17:30", "17:30", null), fact("", "Sat 24 Oct", "Sat 24 Oct", 3),
        fact("B", "50% 0:02 left", "50%", 20), fact("N", "", "", 10), fact("V", "40%", "", 0),
        fact("R", "$9 today", "$9", 5), fact("R", "2 working", "2", 6)];
    const within = room => told => told.reduce((sum, one) => sum + one.said.length, 0)
        + 2 * Math.max(0, told.length - 1) <= room;
    const stood = (room, gone, may) => {
        const fit = Standing.fittedFrom(facts, within(room), 0, { gone, may });
        return [fit.told.map(one => one.said).join("  "), fit.gone];
    };
    for (const [room, said, gone] of [
        [100, "17:30  Sat 24 Oct  B 50% 0:02 left  N  V 40%  R $9 today  2 working", 0],
        [17, "17:30  B  N  V  R", 0],
        // The volume's mark ranks lowest; the robot is the spend's and the
        // agents', and stays while either does.
        [14, "17:30  B  N  R", 1],
        [11, "17:30  B  N", 2],
        [8, "17:30  B", 3],
        [5, "17:30", 4],
        [3, "", 5]
    ]) {
        machine(`the facts beside an entry's three keys in ${room}`, stood(room, 0, true),
            [said, gone]);
    }
    machine("no mark gives way where none may", stood(3, 0, false), ["17:30  B  N  V  R", 0]);
    machine("marks gone stay gone, though there's room again and none may go",
        stood(100, 2, false), ["17:30  B  N", 2]);
    machine("and more go from there where they may", stood(8, 2, true), ["17:30  B", 3]);
    machine("more gone than there are is all of them", stood(100, 99, false), ["", 5]);
    return asked;
}

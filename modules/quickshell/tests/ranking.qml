// How the launcher must order what it finds, run in Qt's own JavaScript
// engine, the one the shell runs it in. The `the-launcher-lands-where-it-did`
// check copies Rank.js beside this file and runs `qml -platform offscreen
// ranking.qml`. Each case is a promise Joel leans on without looking: the
// same letters land on the same row, a thing is one row, and one slip
// teaches nothing.
import QtQuick
import "Expect.js" as Expect
import "Fading.js" as Fading
import "Joined.js" as Joined
import "Member.js" as Member
import "Parts.js" as Parts
import "Rank.js" as Rank

QtObject {
    function row(key, name, fields) {
        return Object.assign({ key: key, name: name }, fields ?? {});
    }

    function f(key, name, tier, score) {
        return { choice: row(key, name), tier: tier, score: score ?? 0 };
    }

    function keys(rows) {
        return rows.map(one => one.choice ? one.choice.key : one.key).join(" ");
    }

    // Picks as Picks.qml keeps them, from { query -> { key -> picks } }: each
    // made at `t`, in milliseconds.
    function picks(table, t) {
        const out = {};
        for (const query of Object.keys(table)) {
            out[query] = {};
            for (const key of Object.keys(table[query]))
                out[query][key] = { n: table[query][key], c: table[query][key], t: t ?? 0 };
        }
        return out;
    }

    // What's latched, as Picks.qml asks Rank.js.
    function latched(kept, typed, there, whole, held) {
        return Rank.latched(kept, typed, { there: there, whole: whole, held: held ?? "" });
    }

    // One more pick of `key` for `typed`, as a new table.
    function pick(kept, typed, key) {
        const out = JSON.parse(JSON.stringify(kept));
        const answers = out[typed] ?? (out[typed] = {});
        const was = answers[key] ?? { n: 0, c: 0, t: 0 };
        answers[key] = { n: was.n + 1, c: was.c + 1, t: 0 };
        return out;
    }

    // Every case is asked and each failure kept, so one run says all that
    // went wrong. A throw before the last case ends as a failure at once,
    // rather than leaving qml running until the check's timeout ends it
    // with nothing said, and says first the failures kept before it, then
    // what threw and where from, as Expect.js says a thrown case: in words
    // even when the throw's own can't be said, its exit after the warning.
    Component.onCompleted: {
        const tally = { failures: [], asked: 0 };
        try {
            run(tally);
        } catch (error) {
            warned(tally.failures);
            Expect.fail(`the test threw after ${tally.asked} cases, ${tally.failures.length} `
                + `gone wrong: ${Expect.thrown(error)}\n${stackOf(error)}`);
            return;
        }
        warned(tally.failures);
        console.warn(tally.failures.length > 0
            ? `${tally.failures.length} went wrong of ${tally.asked}` : `all ${tally.asked} held`);
        Qt.exit(tally.failures.length > 0 ? 1 : 0);
    }

    // Said as warnings, since Qt keeps ordinary logging quiet.
    function warned(failures) {
        for (const failure of failures)
            console.warn(failure);
    }

    // Where a throw came from, as the engine says it, or that it can't be
    // said, as a thrown value's stack may itself throw.
    function stackOf(error) {
        try {
            return String(error?.stack || "with no stack said");
        } catch (unsaid) {
            return "with a stack that can't be said";
        }
    }

    // The cases, each counted in `tally.asked` and each failure kept in
    // `tally.failures`, which outlive a throw.
    function run(tally) {
        const expect = (what, got, wanted) => {
            tally.asked += 1;
            if (JSON.stringify(got) !== JSON.stringify(wanted))
                tally.failures.push(
                    `${what} gave ${JSON.stringify(got)}, not ${JSON.stringify(wanted)}`);
        };

        // A thing found three ways is one row, where the first was, saying
        // what the richest says.
        const window = row("window:kitty:pi", "\u03c0 - TESTQA", { is: "window:7" });
        const quest = row("quest:QEST-1", "A quest", { is: "window:7", rich: 1 });
        const agent = row("agent:TESTQA", "A quest", { is: "window:7", rich: 2 });
        const slack = row("program:slack", "Slack");
        expect("one row a thing", keys(Rank.once([window, slack, quest, agent])),
            "agent:TESTQA program:slack");
        // Two windows titled alike are two things.
        expect("alike but two", keys(Rank.once([
            row("window:kitty:zsh", "zsh", { is: "window:1" }),
            row("window:kitty:zsh", "zsh", { is: "window:2" })
        ])), "window:kitty:zsh window:kitty:zsh");

        // A collection's parts after its own rows, or before them where they
        // lead, are each one row: a part it lists itself stands where it
        // lists it, as Agents listed Spec twice, once among its rows and
        // once as a part, and the cursor, found by key, left one for the
        // other as the rows were laid out again (Joel, 2026-11-18).
        const members = [row("agent:A", "A"), row("agents:spec", "Spec")];
        const parts = [row("collection:runs", "Runs"), row("agents:spec", "Spec")];
        expect("a part listed already is one row", keys(Parts.withParts(members, parts, false)),
            "agent:A agents:spec collection:runs");
        expect("parts that lead are one row each too",
            keys(Parts.withParts(members, parts, true)),
            "collection:runs agent:A agents:spec");
        expect("rows with no key are never taken for each other",
            Parts.withParts([row(undefined, "x")], [row(undefined, "y")], false).length, 2);

        // A program's own keys named as it is are one Neovim; a layer named
        // otherwise, or with no program beside it, stays.
        const neovim = row("program:nvim", "Neovim", { ownLayer: "neovim" });
        const kitty = row("program:kitty", "kitty", { ownLayer: "terminal" });
        const keysOfNeovim = row("shortcut-level:shortcuts:neovim", "Neovim", { layer: "neovim" });
        const keysOfTerminal = row("shortcut-level:shortcuts:terminal", "Terminal",
            { layer: "terminal" });
        expect("one Neovim", keys(Rank.keysHeld([keysOfNeovim, neovim, kitty, keysOfTerminal])),
            "program:nvim program:kitty shortcut-level:shortcuts:terminal");
        expect("its keys alone", keys(Rank.keysHeld([keysOfNeovim, kitty])),
            "shortcut-level:shortcuts:neovim program:kitty");

        // Tiers: the name typed whole, then its start, then a later word's,
        // then a synonym, whatever the score.
        expect("the name itself first", Rank.tier("Slack", " slack ", false), 0);
        expect("the name's start", Rank.tier("Power off the machine", "pow", false), 0.5);
        expect("a later word's start", Rank.tier("Use power saver", "pow", false), 1);
        expect("a word start", Rank.tier("Google Chrome", "chro", false), 1);
        expect("by another word", Rank.tier("Suspend", "sleep", true), 2);
        // Another word typed whole before one only started.
        expect("another word whole", Rank.wordTier("Turn on do not disturb dnd quiet", "quiet"), 2);
        expect("another word started", Rank.wordTier("Turn the volume down quieter", "quiet"),
            2.5);
        // A later word typed whole before one only started (VKCF3Z,
        // 2026-11-12: "void" put Roxanne Voidonicolas over The Void).
        expect("a later word whole", Rank.tier("The Void", "void", false) < Rank.tier(
            "Roxanne Voidonicolas", "void", false), true);
        expect("a later word whole, after the name's start", Rank.tier("Voids", "void", false)
            < Rank.tier("The Void", "void", false), true);
        expect("every later word whole", Rank.tier("The Void Says It", "void says", false),
            Rank.tier("The Void", "void", false));
        expect("a later word only started", Rank.tier("The Void", "voi", false), 1);
        // A name it had is a name: "caffe" is Keep Awake, once called
        // Caffeinate, as a name's start, over a person found by a later
        // word, rather than among the words it's known by (VKCF3Z,
        // 2026-11-12).
        expect("an old name's start", Rank.wordTier("let it sleep Caffeinate", "caffe",
            ["Caffeinate"]), 0.5);
        expect("an old name typed", Rank.wordTier("Caffeinate", "caffeinate", ["Caffeinate"]), 0);
        expect("an old name's later word", Rank.wordTier("Tall Thing", "thing", ["Tall Thing"]),
            Rank.tier("The Void", "void", false));
        expect("a word that's no old name", Rank.wordTier("let it sleep Caffeinate", "sleep",
            ["Caffeinate"]), 2);
        // What a collection gathered says how it was found: its best by its
        // name in the name's tiers, and by what it holds (a screenshot's
        // words, a person's mail) after every name, old names and other
        // words included (VKCF3Z, 2026-11-12: a screenshot found by the
        // words in it sat at the top in 7 searches).
        expect("gathered by its name", Rank.gatheredTier(row("person:r", "Roxanne Voidonicolas"),
            "void", true), 1);
        expect("gathered by its name whole", Rank.gatheredTier(row("session:v", "The Void"),
            "void", true), Rank.tier("The Void", "void", false));
        expect("gathered by what it holds", Rank.gatheredTier(row("file:shot",
            "Screenshot from 2026-11-12"), "void", false) > Rank.wordTier("quieter", "quiet", []),
            true);
        expect("every word whole", Rank.says("Clipboard copies pictures", "pi"), false);
        expect("a short word whole", Rank.says("Agents sessions pi ai", "pi"), true);

        // Return's verb: an act's first word, and the way a turn goes.
        expect("a first word", Rank.verbIn("Switch to it"), "switch");
        expect("a turn's way", Rank.verbIn("Turn the volume down"), "turn down");
        expect("a turn's way first", Rank.verbIn("Turn on do not disturb"), "turn on");
        expect("a turn's way last", Rank.verbIn("Turn the keyboard's lights off"), "turn off");
        expect("a way only for a turn", Rank.verbIn("Power off the machine"), "power");
        const found = [f("session:suspend", "Suspend", 2, 900), f("program:slack", "Slack", 1, 10),
            f("action:sl", "Sl", 0, 1)];
        expect("a tier wins over a score", keys(Rank.order(found, {})),
            "action:sl program:slack session:suspend");

        // The latch, worked out from the picks. Every row is there unless a
        // case says, each learned from one letter.
        const all = Rank.maybeThere({});
        const at = (kept, typed, held) => latched(kept, typed, all, [], held);
        // A lead of two: one pick latches nothing, so one stray pick can't
        // take a word; two latch it at every start of the word.
        expect("one pick, nothing", at(picks({ slack: { "program:slack": 1 } }), "slack"), "");
        const twice = picks({ slack: { "program:slack": 2 } });
        for (const typed of ["s", "sl", "sla", "slac", "slack"])
            expect(`latched at ${typed}`, at(twice, typed), "program:slack");
        expect("not past it", at(twice, "slacks"), "");
        expect("one ahead, nothing", at(picks({ sl: { "program:slack": 3, "session:sleep": 2 } }),
            "sl"), "");
        expect("two ahead", at(picks({ sl: { "program:slack": 4, "session:sleep": 2 } }), "sl"),
            "program:slack");
        // What it was left on holds until another leads it by two, so one
        // slip neither takes it nor loosens it.
        const slip = picks({ sl: { "program:slack": 2, "session:sleep": 1 } });
        expect("one slip", at(slip, "sl", "program:slack"), "program:slack");
        const close = picks({ sl: { "program:slack": 3, "session:sleep": 4 } });
        expect("held, one behind", at(close, "sl", "program:slack"), "program:slack");
        expect("taken, two ahead", at(pick(close, "sl", "session:sleep"), "sl", "program:slack"),
            "session:sleep");
        // A latch seeded from one pick isn't honoured.
        expect("a seed of one", at(picks({ slack: { "byhand:slack": 1 } }), "slack", "byhand:slack"),
            "");
        // As picks come, the latch moves only when another leads by two.
        let kept = {};
        let latches = {};
        const picking = (typed, key) => {
            kept = pick(kept, typed, key);
            latches = Rank.relatch(latches, kept, typed, all);
        };
        picking("slack", "program:slack");
        expect("first pick, no latch", Rank.heldAt(latches, "sl"), "");
        picking("slack", "program:slack");
        expect("second pick, latched", [Rank.heldAt(latches, "s"), Rank.heldAt(latches, "slack")],
            ["program:slack", "program:slack"]);
        for (let n = 0; n < 3; n++)
            picking("sl", "session:sleep");
        expect("three slips, one ahead", Rank.heldAt(latches, "sl"), "program:slack");
        picking("sl", "session:sleep");
        expect("two ahead, moved", Rank.heldAt(latches, "sl"), "session:sleep");
        expect("the longer kept", at(kept, "slack", Rank.heldAt(latches, "slack")),
            "program:slack");
        // The latches a launcher before kept read as the row each was on.
        expect("kept before", Rank.heldAt({ sl: { on: "program:slack", rival: "", times: 0 } },
            " SL "), "program:slack");
        // What's learned inside a step is kept apart from the top: "n" in
        // kitty's page meaning New Window Below lends nothing to "n" typed
        // at the top, and latches nothing, so it only orders that page.
        const inKitty = Rank.stepped("program:kitty", "n");
        expect("a step's query", [Rank.stepped("Program:Kitty", " N ") === inKitty,
            Rank.stepped("program:kitty", " "), Rank.isStepped(inKitty), Rank.isStepped("n")],
            [true, "", true, false]);
        const apart = picks({ [inKitty]: { "act:kitty:below": 4 }, n: { "program:notes": 2 } });
        expect("a step lends the top nothing", at(apart, "n"), "program:notes");
        expect("a step latches nothing", Rank.relatch({ n: "program:notes" }, apart, inKitty,
            all), { n: "program:notes" });
        // A category reads what was picked in it held alone, under what's
        // typed, and in it reached from another step, under its stepped
        // query, added together.
        expect("a category's picks joined", Rank.joined(
            { "part:cpu": { weight: 2, times: 2 } },
            { "part:cpu": { weight: 1, times: 1 }, "part:disk": { weight: 3, times: 3 } }), {
            "part:cpu": { weight: 3, times: 3 }, "part:disk": { weight: 3, times: 3 }
        });
        expect("a category's picks, none", Rank.joined({}, undefined), {});
        // Words typed together latch whole, not by their starts, and lend
        // nothing to their first word.
        const words = picks({ "vol up": { "action:up": 2 }, "time in gmt": { "notice:x": 3 } });
        expect("words whole", [at(words, "vol up"), at(words, "vol"), at(words, "time")],
            ["action:up", "", ""]);
        // What can't be taken back latches only past its first word.
        const off = Rank.foundNow({
            "session:off": Rank.leastOf({ confirm: true, name: "Power off" })
        });
        const powering = picks({ pow: { "session:off": 3 }, power: { "session:off": 2 } });
        expect("never short", [latched(powering, "pow", off, []),
            latched(powering, "power", off, [])], ["", "session:off"]);
        expect("learned from one letter", Rank.leastOf({ name: "Slack" }), 1);

        // A word typed whole: the row it names is first over another latched,
        // unless that one was picked for exactly it at least twice.
        const named = ["program:slack"];
        const theme = picks({ sla: { "program:slack": 16 }, slack: { "program:slack": 1,
            "byhand:slack": 1, "window:slack:Now": 1 } });
        expect("slack is Slack", latched(theme, "slack", all, named, "byhand:slack"), "");
        expect("its name first", keys(Rank.order([f("byhand:slack", "Slack's Theme", 0.5),
            f("program:slack", "Slack", 0)], { latched: "" })), "program:slack byhand:slack");
        expect("sla is still Slack", latched(theme, "sla", all, named), "program:slack");
        const longer = picks({ slackers: { "byhand:slack": 5 } });
        expect("a longer word's picks", [latched(longer, "slack", all, named),
            latched(longer, "slack", all, [])], ["", "byhand:slack"]);
        const meant = picks({ slack: { "byhand:slack": 2 } });
        expect("twice for it exactly", latched(meant, "slack", all, named),
            "byhand:slack");

        // A row that's gone counts for nothing: it can't hold a latch, nor
        // keep one from another.
        const keyed = picks({ time: { "keyboard:key:Numb:49": 3 } });
        expect("a key renamed", [latched(keyed, "time", Rank.foundNow({}), []),
            latched(keyed, "time", Rank.foundNow({ "keyboard:key:Numb:49": 1 }), [])],
            ["", "keyboard:key:Numb:49"]);
        const windowed = picks({ slac: { "program:slack": 6, "window:slack:Unread": 9 } });
        expect("a window closed", latched(windowed, "slac", Rank.foundNow({
            "program:slack": 1 }), [], "window:slack:Unread"), "program:slack");
        // And its picks are dropped when picks are next written: one not
        // among the rows there, of a kind that is, not picked for a while.
        // A kind not there at all (not read yet, or off) keeps its own.
        const day = 24 * 60 * 60 * 1000;
        const known = { "program:slack": 1, "window:slack:Now": 1, "notice:Slack:Hi": 1,
            "tuple:open": 1 };
        const old = picks({ slac: { "program:slack": 6, "window:slack:Unread": 1 },
            "time in gmt": { "notice:Slack:Gone": 1 }, shrim: { "emoji:shrimp": 1 } });
        const recent = picks({ leave: { "tuple:leave": 1 } }, 30 * day);
        const forgotten = Rank.forget(Object.assign(old, recent), known, 31 * day, 14 * day);
        expect("gone, forgotten", Object.keys(forgotten).sort(), ["leave", "shrim", "slac"]);
        expect("the rest kept", Object.keys(forgotten.slac), ["program:slack"]);
        const standing = Rank.standing(known);
        expect("who stands", [standing("window:slack:Unread"), standing("emoji:shrimp"),
            standing("program:slack")], [0, 1, 1]);
        expect("a latch with no picks left", Rank.relatch({ "time in gmt": "notice:Slack:Gone",
            slac: "program:slack" }, forgotten, "leave", standing), { slac: "program:slack" });

        // What's typed can name a member every object has. Kept in a plain
        // object, a pick for "__proto__" was written onto the prototype every
        // object shares, and one for "constructor" onto Object itself (a
        // council, 2026-12-09). Each is a query as any is, in the table
        // Picks.qml keeps, through a pick, its file, a forgetting and a latch.
        const typedAny = Rank.byTyped({});
        for (const query of ["__proto__", "__proto__", "constructor", "constructor"])
            Fading.pickedFor(typedAny, query, "program:members",
                { now: 5, halfLife: 14 * day });
        const shared = "program:members" in ({});
        delete Object.prototype["program:members"];
        delete Object["program:members"];
        expect("a pick for a member's name is kept in its table alone, as any is",
            [shared, Object.keys(typedAny), typedAny.constructor["program:members"]],
            [false, ["__proto__", "constructor"], { n: 2, c: 2, t: 5 }]);
        // And the pick itself keeps the query as the table's own whatever
        // table it is given: made on a plain one, as a slip where Picks.qml
        // makes its tables would hand over, it went onto Object itself.
        const plainTable = {};
        for (const query of ["__proto__", "constructor"])
            Fading.pickedFor(plainTable, query, "program:members",
                { now: 5, halfLife: 14 * day });
        const plainShared = "program:members" in ({}) || Object["program:members"] !== undefined;
        delete Object.prototype["program:members"];
        delete Object["program:members"];
        expect("a pick made in a plain table is the table's own too",
            [plainShared, Object.keys(plainTable), plainTable.constructor["program:members"]],
            [false, ["__proto__", "constructor"], { n: 1, c: 1, t: 5 }]);
        // Read as Picks.qml reads its files (Fading.js's readTyped). The case
        // made the table itself before, so the shell's own read could be made
        // plain and every case stood: what a plain one loses is the first pick
        // for a member's name after a start, so each file's table takes one
        // and says what its file would then keep.
        const told = [];
        const says = (rows, into) => ({
            keeps: rows,
            unread: error => into.push(`unread ${error.name}`),
            dropped: queries => into.push(`dropped ${queries.join(" ")}`)
        });
        const reread = Fading.readTyped(JSON.stringify(typedAny), says(Fading.isPicked, told));
        expect("and read back from its file",
            [Object.keys(reread), reread["__proto__"]["program:members"], told],
            [["__proto__", "constructor"], { n: 2, c: 2, t: 5 }, []]);
        // A file that holds no table, a list being none, is told as a torn
        // one is, each with its kind: read as an empty one in silence, the
        // first pick wrote one query over whatever the file held.
        const afresh = ["", "{}", "null", "7", "\"abc\"", "[7]", "{ torn"].map(text => {
            const table = Fading.readTyped(text, says(Fading.isPicked, told));
            Fading.pickedFor(table, "constructor", "program:members",
                { now: 5, halfLife: 14 * day });
            return JSON.stringify(table);
        });
        const keeps = JSON.stringify({ constructor: { "program:members": { n: 1, c: 1, t: 5 } } });
        const onObject = Object["program:members"] !== undefined;
        delete Object["program:members"];
        expect("a file empty starts afresh unsaid, one holding no table or torn told its kind",
            [afresh, told, onObject], [Array(7).fill(keeps),
                Array(4).fill("unread TypeError").concat(["unread SyntaxError"]), false]);
        // A row a search or a pick would throw on is left out and the rest
        // kept, each file by its own rows: kept, a query whose row was null
        // threw at every search of it, and at every pick before the file was
        // written again, so the launcher never healed.
        const rowsTold = [];
        const somePicks = Fading.readTyped(JSON.stringify({ sl: null,
            s: { "program:slack": { n: 1, c: 1, t: 5 } }, t: { "program:slack": 7 }, u: [],
            v: "program:slack" }), says(Fading.isPicked, rowsTold));
        const someLatches = Fading.readTyped(JSON.stringify({ sl: "program:slack",
            s: { on: "program:slack" }, gone: 7, none: null, on: { on: 7 }, list: [] }),
            says(Fading.isLatch, rowsTold));
        expect("a row no pick or latch reads is left out of its file's table, and said",
            [Object.keys(somePicks), Object.keys(someLatches),
                ["sl", "s", "gone"].map(typed => Rank.heldAt(someLatches, typed)), rowsTold],
            [["s"], ["sl", "s"], ["program:slack", "program:slack", ""],
                ["dropped sl t u v", "dropped gone none on list"]]);
        // A pick a half-life after the last counts those before it half, and
        // every pick whole: all at one instant, as the picks above are, the
        // count read the same with the fading left out. Two half-lives on
        // they count a quarter: a half-life on, a count halved once whatever
        // time went by reads the same as one halved for each.
        const fading = Rank.byTyped({});
        for (const now of [5, 5, 5 + 14 * day])
            Fading.pickedFor(fading, "fade", "program:members",
                { now: now, halfLife: 14 * day });
        for (const now of [5, 5, 5 + 28 * day])
            Fading.pickedFor(fading, "fades", "program:members",
                { now: now, halfLife: 14 * day });
        expect("a pick a half-life on counts those before it half, two on a quarter",
            [fading.fade["program:members"], fading.fades["program:members"]],
            [{ n: 2, c: 3, t: 5 + 14 * day }, { n: 1.5, c: 3, t: 5 + 28 * day }]);
        const memberRows = { "program:members": 1 };
        expect("kept through a forgetting",
            Object.keys(Rank.forget(reread, memberRows, 6, 14 * day)),
            ["__proto__", "constructor"]);
        const relatched = Rank.relatch(Rank.byTyped({ constructor: "program:members" }),
            reread, "__proto__", Rank.standing(memberRows));
        expect("latched at its own name, the latch of another member's left where it was",
            [relatched["__proto__"], relatched.constructor, Object.keys(relatched).length],
            ["program:members", "program:members", 10]);
        // Asked as a search asks, with the keys of the rows named what's typed
        // read from a joining's own names (Joined.js) by the one read the
        // launcher makes, none named so here: the names are a table with no
        // prototype too, where a plain one gave Object itself for them and
        // the latch threw on it.
        const joinedNames = rows => Joined.indexes(rows, Rank.plainly, new Map()).namedAs;
        const noneNamed = joinedNames([{ key: "program:members", name: "Members" }]);
        expect("and a learnt member's name says its latch, no row named it",
            ["constructor", "__proto__"].map(typed => latched(reread, typed,
                Rank.standing(memberRows), Joined.rowsNamed(noneNamed, typed))),
            ["program:members", "program:members"]);
        // And with another row named the word whole, the read gives that row,
        // as the latch is asked with it.
        const oneNamed = joinedNames([{ key: "program:members", name: "Members" },
            { key: "program:whole", name: "Constructor" }]);
        expect("a row named a member's name is the one read as named it",
            ["constructor", "__proto__"].map(typed => Joined.rowsNamed(oneNamed, typed)),
            [["program:whole"], []]);

        // A shorter start counts every word it starts together, so a stray
        // pick for "light" holds neither "light" nor "l", and "l" is what
        // its words were picked for most.
        const ell = picks({ light: { "program:virt-manager": 1 } });
        expect("one light", [at(ell, "l"), at(ell, "light")], ["", ""]);
        const locks = picks({ light: { "program:virt-manager": 1 }, lo: { "session:Lock": 1 },
            loc: { "session:Lock": 2 }, lock: { "session:Lock": 2 } });
        expect("l is Lock", at(locks, "l", "program:virt-manager"), "session:Lock");
        const even = picks({ light: { "program:virt-manager": 2 }, lock: { "session:Lock": 3 } });
        expect("l, no lead", at(even, "l"), "");
        expect("lock, its own", at(even, "lock"), "session:Lock");

        // What's latched comes first, over a better tier, and nothing
        // learned leaves a row out.
        const both = [f("action:sl", "Sl", 0), f("program:slack", "Slack", 1)];
        expect("the latch first", keys(Rank.order(both, { latched: at(twice, "sl") })),
            "program:slack action:sl");
        expect("every match shows", Rank.order(both, { latched: "session:gone" }).length, 2);

        // Within a tier: picked for what's typed, then picked most, then the
        // better match, the shorter name and the alphabet.
        const tied = [f("program:b", "Bb", 1, 5), f("program:a", "Aa", 1, 5), f("program:c", "C", 1, 5),
            f("program:d", "Dd", 1, 9)];
        expect("ties by score, length, name", keys(Rank.order(tied, {})),
            "program:d program:c program:a program:b");
        expect("picked for it first", keys(Rank.order(tied, {
            picked: { "program:b": { weight: 0.5 } },
            often: { "program:a": 40 }
        })), "program:b program:a program:d program:c");

        // The thing itself before rows about it, and a program Joel opens
        // before a person whose name only starts the same (VKCF3Z,
        // 2026-11-15: at 22:27 "ch" and "chr" led with a person, and "chro"
        // and "chrome" with Camera's notice that chrome had the camera open,
        // so he went down and opened Chrome from a row below).
        const chrome = row("program:google-chrome", "Google Chrome");
        const christa = row("person:christa", "Christa Chung");
        const camera = row("notice:1214", "chrome has MX Brio 705 for Business open");
        const opened = { "program:google-chrome": 30 };
        const leads = typed => keys(Rank.placed(Rank.order([{ choice: chrome,
            tier: Rank.rowTier(chrome, typed, opened), score: 0 }], { often: opened })
            .map(one => Object.assign({ tier: one.tier }, one.choice)),
            [christa, camera].filter(one => Rank.startsEvery(one.name, typed)).map(one =>
                Object.assign({ tier: Rank.gatheredTier(one, typed, true) }, one)), ""))
            .split(" ")[0];
        expect("the thing before rows about it", ["ch", "chr", "chro", "chrome"].map(leads),
            [chrome.key, chrome.key, chrome.key, chrome.key]);
        expect("a program not opened by its later word", Rank.rowTier(chrome, "chro", {}), 1);
        expect("a program opened by its name's start", Rank.rowTier(chrome, "chro", opened),
            Rank.tier("Chrome", "chro", false));
        expect("a notice after its thing", Rank.rowTier(camera, "chrome", {}), 1);
        expect("a person by the name's start", Rank.rowTier(christa, "ch", opened),
            Rank.tier("Christa Chung", "ch", false));

        // A program is known by its later words only while Joel opens it:
        // "opened twice" counts picks halved every 14 days, as Picks.qml
        // weighs them, so ten picks two months back count as half of one
        // (VKCF3Z, 2026-11-15: every pick ever made would hold a program
        // over a person for good). Picks for any query add up, and picks
        // inside a step don't count, as Picks.qml's counts() has it.
        const today = 100 * day;
        const lately = (table, daysAgo) => Fading.lately(picks(table, today - daysAgo * day),
            today, 14 * day);
        expect("a program opened long ago by its later word", Rank.rowTier(chrome, "chro",
            lately({ chrome: { [chrome.key]: 10 } }, 60)), 1);
        expect("a program opened lately by its name's start", Rank.rowTier(chrome, "chro",
            lately({ chrome: { [chrome.key]: 2 }, gc: { [chrome.key]: 1 } }, 2)),
            Rank.tier("Chrome", "chro", false));
        expect("a pick inside a step not counted", lately({
            [Rank.stepped("program:kitty", "n")]: { [chrome.key]: 3 }
        }, 0), {});
        expect("a pick a half-life back counts half", lately({ chrome: { [chrome.key]: 4 } }, 14),
            { [chrome.key]: 2 });

        // Later rows go after their tier, never above it, but for the latched.
        const ordered = [f("program:a", "A", 0), f("program:b", "B", 1), f("program:c", "C", 2)]
            .map(one => Object.assign({ tier: one.tier }, one.choice));
        expect("late below", keys(Rank.placed(ordered, [row("copy:x", "X", { tier: 1 })], "")),
            "program:a program:b copy:x program:c");
        expect("late but latched", keys(Rank.placed(ordered, [row("copy:x", "X", { tier: 1 })],
            "copy:x")), "copy:x program:a program:b program:c");
        // A screenshot found by its words comes after every name, a spot
        // found by its name too, and before what's only meant, which comes
        // after everything found (Joel, 2026-11-07: "never over
        // truthfulness").
        const spotted = ordered.concat([row("spot:x", "X", { tier: 2 }),
            row("meant:y", "Y", { byMeaning: true })]);
        const shot = row("file:shot", "Screenshot", { tier: Rank.gatheredTier(
            row("file:shot", "Screenshot"), "void", false) });
        expect("its contents after every name", keys(Rank.placed(spotted, [shot], "")),
            "program:a program:b program:c spot:x file:shot meant:y");
        // The Void, gathered from Agents after Roxanne from People, still
        // goes ahead of her, its later word typed whole.
        const roxanne = row("person:r", "Roxanne Voidonicolas", { tier: Rank.gatheredTier(
            row("person:r", "Roxanne Voidonicolas"), "void", true) });
        const theVoid = row("session:v", "The Void", { tier: Rank.gatheredTier(
            row("session:v", "The Void"), "void", true) });
        expect("a whole word gathered later first", keys(Rank.placed(ordered,
            [roxanne, theVoid], "")), "program:a session:v program:b person:r program:c");

        // A program's own act found from the top comes after anything else
        // found, whatever its tier, unless Joel picked it for what's typed
        // (docs/design.md): "image" is the Clipboard's picture before
        // GIMP's New Image from the Copied Picture.
        const act = (tier, fields) => ({
            choice: row("program-act:gimp:paste", "New Image from the Copied Picture",
                { sinks: true }),
            tier: tier, score: 9
        });
        const among = [act(0.5), f("program:magick", "Image Magick", 1, 1)];
        expect("an act after the rest", keys(Rank.order(among, {})),
            "program:magick program-act:gimp:paste");
        expect("an act picked keeps its tier", keys(Rank.order(among, {
            picked: { "program-act:gimp:paste": { weight: 0.5 } }
        })), "program-act:gimp:paste program:magick");
        const sinking = [row("program:a", "A", { tier: 0 }),
            row("program-act:gimp:paste", "New Image", { tier: 0.5, sinks: true })];
        expect("late above an act", keys(Rank.placed(sinking,
            [row("copy:image", "Image", { tier: 1 })], "")),
            "program:a copy:image program-act:gimp:paste");
        const picked = sinking.map(one => Object.assign({}, one, { kept: true }));
        expect("late below an act picked", keys(Rank.placed(picked,
            [row("copy:image", "Image", { tier: 1 })], "")),
            "program:a program-act:gimp:paste copy:image");

        // A collection's best find, gathered into the main search, says
        // what it belongs to and how many more it found, and its
        // collection's noun only where no kind says what it is already, so
        // a notice found at home reads "notice" once, never "notices"
        // beside it too (VKCF3Z, 2026-11-08).
        expect("one of a kind says no noun", Rank.gatheredSide("", 1, "notices", true), "");
        expect("one with no kind says where it's from",
            Rank.gatheredSide("", 1, "actions", false), "actions");
        expect("more found say how many", Rank.gatheredSide("", 3, "notices", true),
            "2 more notices");
        expect("what it belongs to leads", Rank.gatheredSide("REEF", 3, "sessions", true),
            "REEF \u00b7 2 more sessions");
        expect("and stands alone for one", Rank.gatheredSide("REEF", 1, "sessions", true),
            "REEF");

        // Home's likeliest picks, most first, ties by name.
        expect("likeliest", Rank.likeliest({ "b": 3, "a": 3, "c": 9, "gone": 50 },
            { a: "Alpha", b: "Beta", c: "Gamma" }), ["c", "a", "b"]);

        // The rows found are made in their order, each kind timed apart:
        // a clock that moves 1 ms a read and 3 more for each password made.
        let now = 0;
        const twoKinds = [row("p1", "Pass", { what: "password" }),
            row("a1", "Ada", { what: "person" }), row("p2", "Pin", { what: "password" })];
        const byKind = Member.madeByKind(twoKinds, one => one.what, one => {
            now += one.what === "password" ? 3 : 0;
            return Object.assign({ copied: true }, one);
        }, () => now++);
        expect("made in the order found", byKind.made.map(one => one.copied && one.key),
            ["p1", "a1", "p2"]);
        expect("each kind's time", byKind.took, { password: 7, person: 1 });

        // A program's row reads what it holds, its note and count, and
        // every act it has, only when something asks, as Provider's gotten
        // makes it. Over a whole search's ranking, ordering, making, being
        // one row and placing, only keysHeld reads one of them, its own
        // layer, once a row: making them read each one of all 96 programs
        // "m" found, for the nine drawn (2026-11-12).
        const reads = { note: 0, count: 0, actsOnly: 0, ownLayer: 0 };
        let windows = 0;
        const program = (key, name) => {
            const fields = Object.getOwnPropertyDescriptors(row(key, name,
                { what: "program", tier: 1 }));
            for (const field of Object.keys(reads))
                fields[field] = {
                    enumerable: true,
                    configurable: true,
                    get: () => {
                        reads[field] += 1;
                        return field === "count" ? `${windows} windows` : "";
                    }
                };
            return Object.defineProperties({}, fields);
        };
        const programs = [program("program:mail", "Mail"), program("program:maps", "Maps"),
            program("program:music", "Music")];
        const searched = Rank.order(programs.map(one => ({ choice: one, tier: 1, score: 1 })),
            {});
        const madeRows = Member.madeByKind(searched, one => one.choice.what,
            one => Member.copied(one.choice, { grade: 1, tier: one.tier, kept: false }),
            () => 0).made;
        const listedRows = Rank.keysHeld(Rank.once(Rank.placed(madeRows, [], "")));
        expect("a search lists every program", keys(listedRows),
            "program:mail program:maps program:music");
        expect("and reads only each one's own layer", reads,
            { note: 0, count: 0, actsOnly: 0, ownLayer: 3 });
        windows = 2;
        expect("what a row holds is read as it's asked", listedRows[0].count, "2 windows");
        expect("its making's own fields beside its own", [listedRows[0].grade,
            listedRows[0].kept, listedRows[0].name], [1, false, "Mail"]);
        expect("its own field over its making's", Member.copied(row("a", "A", { tier: 1 }),
            { tier: 4 }).tier, 1);

        // A row found again by the next letter, from the same choice over
        // the same fields, is the very row made last time, so the launcher's
        // row showing it has nothing new to read: made afresh, every row
        // kept across a letter ran each of its bindings again, as many as
        // the rows' laying took (the keys lab's "co", 2026-11-15).
        const chosen = row("mail", "Mail");
        const making = { grade: 1, tier: 1, kept: false };
        const first = Member.copiedAgain(undefined, chosen, making);
        expect("found again alike, the row made last time",
            Member.copiedAgain(first, chosen, { grade: 1, tier: 1, kept: false }).made
                === first.made, true);
        expect("found again otherwise, made afresh", [
            Member.copiedAgain(first, chosen, { grade: 2, tier: 1, kept: false }).made.grade,
            Member.copiedAgain(first, row("mail", "Mail"), making).made === first.made,
            Member.copiedAgain(first, chosen, { grade: 1, tier: 1 }).made === first.made
        ], [2, false, false]);

        // A key named as Object's own is a key like any other, so a thing
        // named so is one row, said as what it threw where it throws so a
        // failure doesn't end the run.
        const tried = work => {
            try {
                return work();
            } catch (e) {
                return `threw ${e}`;
            }
        };
        expect("a thing named as Object's own is one row", tried(() => keys(Rank.once([
            row("constructor", "A"), row("__proto__", "B"), row("constructor", "A", { rich: 1 })
        ]))), "constructor __proto__");

        // Latching a pick costs walks over the rows picked, never a walk
        // for each latch: a Set in Qt's engine looks a key up by walking
        // every key it holds (H6EDLC, 2026-11-11). It's held to twenty
        // walks making and reading an object of the keys: in batches timing
        // a walk and the latching back to back, healthy latching took 5 to
        // 14 walks on busy lenders, and a Set 46 to 63 (#6941's lent runs,
        // 2026-11-27), so twenty leaves room for a healthy run's spread and
        // fails a Set in every batch, though at the slow end of that spread
        // a latching half again as slow would fail. Those batches timed a
        // walk over about 4 ms with one collection before; a walk is now
        // timed over fifty rounds, about 20 ms, so the clock's millisecond
        // and one stall weigh as little on it as on a latching's ten. Those
        // fifty rounds leave fifty objects of every key behind, so the
        // collector runs twice before each timing, as member-light's
        // weighing does, and neither pays to collect the other's garbage.
        // Timed apart, as the fastest of the walks against the fastest of
        // the latchings, a quiet walk could be held against latchings
        // that were all busy: 5.2 ms against 0.4 on a lender running 315
        // builds, and 2.5 alone (A4315520, 2026-11-26). It holds when
        // three of the five batches do, so one stall raising its batch's
        // bound can't let a slow latching through.
        const timed = (work, rounds) => {
            gc();
            gc();
            const began = Date.now();
            for (let round = 0; round < rounds; round += 1) {
                work();
            }
            return (Date.now() - began) / rounds;
        };
        const everyRow = Array.from({ length: 1914 }, (_, at) =>
            row(`emoji:${at}`, `Emoji ${at}`));
        const everyKey = {};
        everyRow.forEach((one, at) => { everyKey[one.key] = at; });
        const walking = () => {
            const places = Object.create(null);
            everyRow.forEach((one, at) => { places[one.key] = at; });
            return everyRow.filter(one => places[one.key] !== undefined).length;
        };
        const pickedOf = {};
        everyRow.forEach((one, at) => {
            const asked = `q${at % 40}`;
            (pickedOf[asked] ?? (pickedOf[asked] = {}))[one.key] = { n: 1, c: 1, t: 0 };
        });
        const latchedAt = {};
        everyRow.forEach((one, at) => { latchedAt[`r${at}`] = one.key; });
        const there = Rank.standing(everyKey);
        const batches = Array.from({ length: 5 }, () => {
            const walk = timed(walking, 50);
            return { walk, took: timed(() => Rank.relatch(latchedAt, pickedOf, "em", there), 10) };
        });
        const said = batches.map(one => `${one.took} against ${one.walk}`).join(", ");
        console.info(`latching a pick took, in ms against a walk's: ${said}`);
        const held = batches.filter(one => one.took <= 20 * one.walk + 1).length;
        expect(`latching a pick takes at most twenty walks and a ms in three batches, `
            + `${held} held, in ms: ${said}`, held >= 3, true);
    }
}

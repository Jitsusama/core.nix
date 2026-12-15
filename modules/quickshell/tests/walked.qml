// What the launcher holds of a walk asked from outside
// (modules/quickshell/launcher/Reached.js), run in Qt's own JavaScript
// engine, the one the shell runs it in. The
// `the-launcher-catalogues-what-it-does` check lays Reached.js and
// Catalogue.js by this file as the shell's folder holds them, with the key
// language's commands as commands.json and Agents' words and On's as
// agents.json and on.json, and tests/lib's Beside.js and Expect.js, and
// runs `qml walked.qml` offscreen, after catalogue.qml beside it. Each
// case is a promise pi-ask's tool leans on:
// a place asked open is said opened only where the walk got, an act is his
// own Return's alone by the one rule both walks from outside ask
// (hisAlone), weighed by its cost as d weighs it (Operators.js) under the
// command its key's words name (CommandBinding.js), or else its verb's
// (Commands.js), and a walk is told why an act did nothing.
import QtQuick
import "launcher/Catalogue.js" as Catalogue
import "launcher/Reached.js" as Reached
import "Operators.js" as Operators
import "CommandBinding.js" as CommandBinding
import "Commands.js" as Commands
import "Beside.js" as Beside
import "Expect.js" as Expect

QtObject {
    // Every case is run and each that doesn't hold is said, so one run
    // names all a change broke, where Expect's own run stops at the first.
    Component.onCompleted: {
        try {
            run();
            told();
        } catch (error) {
            unheld.push(`a case threw: ${Expect.thrown(error)}`);
        }
        if (unheld.length === 0)
            Qt.exit(0);
        else
            Expect.fail(unheld.join("\nFAIL "));
    }

    // What each case that didn't hold said.
    readonly property var unheld: []

    function expect(what, got, wanted) {
        try {
            Expect.same(what, got, wanted);
        } catch (error) {
            unheld.push(Expect.thrown(error));
        }
    }

    // What the launcher's vocabulary says of the thing named `id` among a
    // place's words, which the check writes beside this file from
    // launcher/words (`file`, as agents.json).
    function wordIn(file, id) {
        return Beside.json(Qt.resolvedUrl(file)).things.find(thing => thing.id === id) ?? {};
    }

    function run() {
        // A place asked open from outside is said opened only where the
        // walk got: one that refused its step, as Passwords does while
        // it's walked from outside, leaves the launcher short of it.
        const passwords = ["category:secrets", "collection:passwords"];
        expect("walked all the way, it's reached",
            Reached.reached(["category:secrets", "collection:passwords"], passwords), true);
        expect("stopped short, it isn't", Reached.reached(["category:secrets"], passwords),
            false);
        expect("left at home, it isn't", Reached.reached([], passwords), false);
        expect("somewhere else as deep, it isn't",
            Reached.reached(["category:secrets", "collection:keys"], passwords), false);
        // A walk from outside offers what d would ask before, by the command
        // the row is named by, whatever word the row shows: a review taken
        // back served as "Withdraw the Review", or renamed on a machine,
        // wears a verb the catalogue's guess doesn't know.
        // The key language's commands by their whole names, as the shell's
        // Options.commands holds them, which the check writes beside this
        // file from modules/keys/language.toml.
        const table = Beside.json(Qt.resolvedUrl("commands.json"));
        const does = () => {};
        const withdraw = wordIn("agents.json", "verb:agents:landed:withdraw");
        const costs = (act, command) => Operators.asks(Reached.weighed(act, command), table);
        const served = { verb: "withdraw the review", run: does };
        expect("the catalogue's guess passes a verb it doesn't hold",
            Catalogue.disruptive(served), false);
        expect("yet the act costs by its command, as the vocabulary names it",
            costs(served, Catalogue.named(withdraw.command, "", table).command), true);
        expect("an act that says how it's put back doesn't, costly command or not",
            costs({ run: does, undo: does }, withdraw.command), false);
        expect("nor one its source says doesn't cost",
            costs({ run: does, costly: false }, withdraw.command), false);
        expect("one its source says costs does, under a command that costs nothing",
            costs({ run: does, costly: true }, "open"), true);
        expect("and so does one saying what it leaves",
            costs({ run: does, leaves: "3 unsaved" }, "open"), true);
        expect("an act that only opens costs nothing", costs({ run: does }, "open"), false);
        // Whether an act is his own Return's alone, whole, as both walks
        // from outside ask it of a row (Launcher.qml's onlyHis): of the act
        // its Return does, never the row holding it, and by the word it
        // shows, its cost, what it ends and a step that asked him to be
        // sure alike. Held in the launcher's own lines, the rule was run
        // only on a machine (a council, 2026-12-14).
        const how = { table, off: false };
        const his = (row, command) =>
            Reached.hisAlone(row, Catalogue.named(command, "", table), how);
        expect("a row whose Return's act costs is his alone",
            his({ name: "Tide", returns: { run: does, costly: true } }, "open"), true);
        expect("one that says it costs, its Return's act costing nothing, isn't",
            his({ name: "Tide", costly: true, returns: { run: does } }, "open"), false);
        expect("a lock is his by the word it shows, under a command that costs nothing",
            his({ verb: "lock", run: does }, "open"), true);
        expect("and an act that only opens isn't his alone", his({ run: does }, "open"), false);
        // The row a step shows to ask him to be sure is done by Return
        // there, since stepping in was the asking. A walk from outside
        // steps in for him, so that row is his alone: a folder's Clear was
        // done so with no Return of his (a council, 2026-12-14).
        expect("a row asking him to be sure is his alone, under a command that costs nothing",
            his({ verb: "clear", sure: true, stays: true, run: does }, "open"), true);
        expect("the same row asking nothing isn't",
            his({ verb: "clear", stays: true, run: does }, "open"), false);
        // An act that ends something is his alone though it says how it's
        // put back: d skips its ask since u then puts it back, and a walk
        // keeps nothing for u. A device's Disconnect It, its row wearing no
        // verb, was done from outside (a council, 2026-12-14).
        const leaving = { act: "ending", ends: "disconnect", stays: true, run: does,
            undo: does };
        expect("the weighing passes an ending act that says how it's put back",
            costs(leaving, "disconnect"), false);
        expect("yet it's his alone, by what its command ends", his(leaving, "disconnect"), true);
        expect("so is :set's no form of an option whose off ends what it holds",
            Reached.hisAlone({ run: does, undo: does }, Catalogue.named("set", "", table),
                { table, off: true }), true);
        expect("where :set's other forms aren't", his({ run: does, undo: does }, "set"), false);
        // A choice answering what was asked (the language's :answer) is
        // his alone, marked sure or not: a meeting's Going answers in his
        // name. Only an act whose maker marks it as refusing a walk in
        // its own words (`refusesWalks`) is left to run, so the walk is
        // told what works and nothing opens on his screen. Held by the
        // command's name instead, whatever else was named :answer was
        // done from outside (a council, 2026-12-14).
        const answers = wordIn("on.json", "verb:on:waiting:answer").command;
        expect("a session's choice and a look's answer are named :answer",
            [answers, wordIn("on.json", "verb:on:look:answer").command], ["answer", "answer"]);
        const choice = { verb: "answer", sure: true, stays: true, run: does };
        const refusing = Object.assign({ refusesWalks: true }, choice);
        expect("a choice answering what was asked is his alone, marked sure or not",
            [his(choice, answers), his({ verb: "going", stays: true, run: does }, answers)],
            [true, true]);
        expect("one whose act refuses a walk itself is left to it, whatever it is named",
            [his(refusing, answers), his(refusing, "release"), his(refusing, "open")],
            [false, false, false]);
        // The mark is the act's, as its maker sets it: a row holding an
        // unmarked act can't excuse it.
        expect("the mark is read of Return's act, never of the row holding it",
            [his({ name: "Tide", returns: refusing }, answers),
                his({ name: "Tide", refusesWalks: true, returns: choice }, answers)],
            [false, true]);
        // The mark of a step that asked him to be sure is read of the row
        // and of Return's act alike, as the launcher's own ask is.
        expect("a row marked sure, its Return's act plain, is his alone",
            his({ name: "Tide", sure: true, returns: { run: does } }, "open"), true);
        expect("so is a plain row whose Return's act is marked sure",
            his({ name: "Tide", returns: { sure: true, run: does } }, "open"), true);
        expect("so is a row the launcher asks before, its Return's act plain",
            his({ name: "Tide", confirm: true, returns: { run: does } }, "open"), true);
        // What a walk ends or starts is read of the command, whatever the
        // act takes or holds. Return on a row asking its words first only
        // asks, and on a thing holding acts only steps in, so for Return
        // neither ends anything (Catalogue.js's endsSomething); a walk
        // gives the words and does the act in one ask, so a reply was
        // sent in his name from outside (a council, 2026-12-14).
        const taking = { run: does, given: does, ask: "what to say" };
        expect("an act taking words is his alone under a command that ends or starts",
            [his(taking, "reply"), his(taking, "meet")], [true, true]);
        expect("and not under one that does neither", his(taking, "talk"), false);
        expect("an act its row doesn't mark is his alone by its command's flags",
            [his({ run: does, undo: does }, "disconnect"), his({ run: does }, "meet"),
                his({ run: does }, "speedtest")],
            [true, true, true]);
        const holding = { run: does, undo: does, verbs: () => [] };
        expect("a thing holding acts of its own is his alone under such a command",
            [his(holding, "disconnect"), his(holding, "meet")], [true, true]);
        expect("and not under one that only opens", his(holding, "open"), false);
        expect("one gone, a figure and one someone else holds end nothing for a walk",
            [{ gone: true }, { figure: true }, { heldBy: "an organisation" }]
                .map(more => his(Object.assign({ run: does }, more), "disconnect")),
            [false, false, false]);
        // A command the language doesn't name has no flags to read, so
        // what the act's own words mark an ending holds it, whatever it
        // takes or holds, as a daemon's act under a verb of its own does.
        expect("an act its words mark an ending is his alone under a command unnamed",
            [his({ run: does, given: does, act: "ending" }, "ebb"),
                his({ run: does, ends: "clear", verbs: () => [] }, "ebb"),
                his({ run: does }, "ebb")],
            [true, true, false]);
        expect("an ending act under the row holding it is his alone",
            his({ name: "Tide", returns: { run: does, undo: does } }, "disconnect"), true);
        // The command is the one the vocabulary names the act's key by,
        // whatever name a daemon served it under (CommandBinding.js's
        // wordsFor, as Launcher.qml's commandWords reads it).
        const wordsOf = act => CommandBinding.wordsFor(act, id => wordIn("agents.json", id));
        const keyed = Object.assign({ key: "verb:agents:landed:withdraw:9" }, served);
        expect("the vocabulary names a served act's command by its key",
            wordsOf(keyed).command, "withdraw");
        expect("so one served under another name is his alone",
            his(keyed, wordsOf(keyed).command), true);
        // Known and kept until each daemon says what its acts cost: a key
        // the vocabulary doesn't hold is named by its verb's first word,
        // as the launcher names it (Commands.js's commandOf), so one the
        // language names costs by it, and a word neither the guess nor
        // the language knows weighs nothing.
        const launched = act =>
            Catalogue.named(wordsOf(act).command, Commands.commandOf(act), table);
        const unkeyed = Object.assign({ key: "verb:tide:ebb" }, served);
        expect("the vocabulary names no command for a key it doesn't hold",
            wordsOf(unkeyed).command, undefined);
        expect("so such an act is named by its verb's first word, and is his alone by it",
            [launched(unkeyed).command, Reached.hisAlone(unkeyed, launched(unkeyed), how)],
            ["withdraw", true]);
        const unknown = Object.assign({}, unkeyed, { verb: "ebb the review" });
        expect("and one whose word neither the guess nor the language knows isn't",
            [launched(unknown).command, Reached.hisAlone(unknown, launched(unknown), how)],
            ["ebb", false]);
    }

    // What a walk is told of an act that did nothing, who hears it, and
    // what `launcher do` is answered.
    function told() {
        // An act walked from outside is said done only where nothing it ran
        // refused it, as a yes to a secret ask is withheld rather than sent.
        expect("an act nothing refused is done", Reached.refused([]), "");
        expect("one withheld says why", Reached.refused(["not without your own key press"]),
            "not without your own key press");
        expect("one told late, and then refused, says the refusal",
            Reached.refused(["", "the daemon isn't answering"]), "the daemon isn't answering");
        expect("one only told late isn't refused", Reached.refused([""]), "");
        expect("two refusals say the first", Reached.refused(["", "couldn't", "no answer"]),
            "couldn't");
        // What a walk is answered of an act offered for his own Return.
        // Return on one taking words only asks him for them, and the
        // walk's own are not kept: said ready for Return and no more, an
        // asker read a reply it drafted as waiting on one key (a council,
        // 2026-12-14).
        expect("an act offered is said ready for his Return",
            Reached.offeredSaid("Home \u203a Speed Test", false, false),
            "Home \u203a Speed Test, ready for Return");
        expect("one taking words says Return asks him for them",
            Reached.offeredSaid("Mail \u203a Reply", true, false),
            "Mail \u203a Reply, ready for Return, which asks him for its words");
        expect("and that the words a walk gave were not kept",
            Reached.offeredSaid("Mail \u203a Reply", true, true),
            "Mail \u203a Reply, ready for Return, which asks him for its words; "
                + "the words given were not kept");
        expect("words given to one that takes none are said not kept too",
            Reached.offeredSaid("Home \u203a Speed Test", false, true),
            "Home \u203a Speed Test, ready for Return; the words given were not kept");
        // Where his own Ask doesn't wait on it, an act is not offered, shut
        // or open, and the walk is told the call that works, as every
        // refusal of a walk ends. Neither half says his Return alone does
        // it or that he is the one asked: a terminal's do asks whoever
        // types there, and does it once sure (HBZALA, 2026-12-14).
        const unasked = Reached.offeredUnasked("Home \u203a Speed Test");
        expect("an act his Ask didn't ask for names its act and why it wasn't offered",
            unasked.split(" \u00b7 ")[0],
            "Home \u203a Speed Test: a run never does it, and offers it only where "
                + "he waits on Ask for it, so it wasn't offered");
        expect("and ends, after a middle dot, by the call that works",
            unasked.split(" \u00b7 ").slice(1),
            ["from a terminal, `launcher do` asks before it"]);
        // Where his Ask does wait and he has gone on from the question,
        // the walk is told that instead: told he doesn't wait on Ask,
        // Ask's own tool passed on a cause untrue of the one caller that
        // meets this ground (a council, 2026-12-14).
        expect("an act asked for and gone on from says he has gone on",
            Reached.offeredUnasked("Home \u203a Speed Test", true),
            "Home \u203a Speed Test: a run offers it only on the question he put to Ask, and he"
            + " has gone on from it, so it wasn't offered"
            + " \u00b7 from a terminal, `launcher do` asks before it");
        // While his own Ask answers, an offer comes over the launcher he
        // asked in and waits in, Ask's tool making the walk for him; at
        // any other stage of Ask's nothing is offered.
        expect("an offer comes only while Ask answers",
            ["", "asking", "answering", "answered", "stopped", "failed"]
                .map(stage => Reached.awaited(stage)),
            [false, true, true, false, false, false]);
        // And only where he still stands on what he asked: at home, the
        // line holding the question as he put it, Ask's reply to it the
        // row under his Return. Gone from it, by a letter more, a step
        // into anything or a move to another row his words found, an
        // offer took his place while the question he had left still
        // answered (two councils, 2026-12-14). His talk line up over the
        // launcher has his keys, so he stands on nothing under it.
        expect("an offer comes only where he stands on the question he put",
            [["why so?", "why so?", 0, true, false], ["why so?", " why so? ", 0, true, false],
                ["why so?", "why so? x", 0, true, false], ["why so?", "", 0, true, false],
                ["why so?", "why so?", 1, true, false], ["", "", 0, true, false],
                ["why so?", "why so?", 0, false, false], ["why so?", "why so?", 0, true, true],
                ["why so?", "why so?", 0, true, undefined]]
                .map(one => ({ posed: one[0], typed: one[1], deep: one[2], onReply: one[3],
                    talking: one[4] }))
                .map(stood => Reached.stoodOnAsked(stood)),
            [true, true, false, false, false, false, false, false, false]);
        // Ask's reply is the row under his Return where the answer that
        // stands is Ask's own and the row selected is one Ask itself
        // answered, by the asker the row names: a row another source
        // answered, listed beside it, passed as Ask's on the mark every
        // answered row bears (a council, 2026-12-14). The line's head is
        // no row of Ask's, whose reply always has parts. Each term was
        // written into the launcher with no case of its own, where a
        // fault of it stayed green (a hand fault, 2026-12-14). An answer
        // or a row that isn't there at all is no reply either, said so
        // and not thrown: thrown inside a walk from outside, its asker
        // got nothing where a refusal and its reason were owed (a
        // council, 2026-12-15).
        const asks = { name: "ask" };
        const reply = { asker: asks };
        const row = { answered: true, asker: asks };
        expect("Ask's reply is under his Return only as a row Ask itself answered",
            [[reply, row], [reply, { answered: true, asker: { name: "battery" } }],
                [reply, { answered: true }], [reply, { asker: asks }],
                [reply, { name: "head" }], [{ asker: { name: "meaning" } }, row],
                [null, row], [reply, null], [undefined, row], [reply, undefined]]
                .map(one => Reached.onAsksReply(one[0], asks, one[1])),
            [true, false, false, false, false, false, false, false, false, false]);
        // A caller that hands in no Ask stands on no reply of Ask's,
        // though the answer and the row it hands in name no asker
        // either: absent reads equal to absent. No shape the launcher
        // makes reaches that, since its answers name their source
        // (Launcher.qml's heard) and its answered rows an asker or null
        // (answered); with Ask off it said no already, as the last row
        // holds (a council, 2026-12-15).
        expect("with no Ask, an answer and a row that name no asker are not Ask's reply",
            [[{}, undefined, { answered: true }],
                [{ asker: null }, null, { answered: true, asker: null }],
                [{ asker: { name: "battery" } }, undefined, { answered: true, asker: null }]]
                .map(one => Reached.onAsksReply(one[0], one[1], one[2])),
            [false, false, false]);
        // Said offered only where the walk got and the act's row is the
        // one under his Return: a place reached whose rows lack it leaves
        // another selected, or none, which the answer would have him
        // press Return on. No row there is said "".
        expect("an offer stands where the walk got with its row under his Return",
            [[["home", "net"], ["home", "net"], "speed", "speed"],
                [["home", "net"], ["home", "net"], "other", "speed"],
                [["home", "net"], ["home", "net"], "", "speed"],
                [["home"], ["home", "net"], "speed", "speed"]]
                .map(one => Reached.offeredAt(one[0], one[1], one[2], one[3])),
            [true, false, false, false]);
        // Who hears that an act did nothing: a walk before what is up, a
        // launcher up or opening before his talk line, and shut last.
        const standing = flags => Reached.heard(Object.assign({ walking: false, late: false,
            why: "a why", open: false, opening: false, talk: false }, flags)).by;
        expect("a walk hears, whatever is up",
            [{}, { open: true }, { opening: true }, { talk: true },
                { open: true, opening: true, talk: true }]
                .map(up => standing(Object.assign({ walking: true }, up))),
            Array(5).fill("walk"));
        expect("one whose act ran after it answered is said late, and one with no word "
            + "to be told is said unworded, late or not",
            [{ late: true }, { why: "" }, { late: true, why: "" },
                { late: true, open: true }]
                .map(how => standing(Object.assign({ walking: true }, how))),
            ["late", "unworded", "unworded", "late"]);
        expect("a launcher open or still opening stays, over his talk line too",
            [{ open: true }, { opening: true }, { open: true, talk: true },
                { opening: true, talk: true }, { open: true, late: true, why: "" }]
                .map(standing),
            Array(5).fill("stayed"));
        expect("over his talk line alone the word waits, and shut the launcher opens",
            [{ talk: true }, {}, { late: true }, { why: "" }].map(standing),
            ["waits", "opened", "opened", "opened"]);
        // A launcher a link opened, no key of his taken since, isn't his
        // yet: the word waits and its foot stands (Y2YBTS's ruling,
        // 2026-12-10 [fe2dd214]). Shut, what opened one before is nothing.
        expect("over a launcher up that a link opened the word waits, a walk's still "
            + "its walk's, and shut the launcher opens as ever",
            [{ open: true, linked: true }, { opening: true, linked: true },
                { open: true, talk: true, linked: true },
                { open: true, linked: true, walking: true }, { linked: true },
                { talk: true, linked: true }].map(standing),
            ["waits", "waits", "waits", "walk", "opened", "waits"]);
        // Where the word is said to him, by who hears: a walk's nowhere.
        expect("a word is said as the launcher is or comes open where it stayed or "
            + "opens, at his next opening where it waits, and nowhere for a walk's",
            ["stayed", "opened", "waits", "walk", "late", "unworded", "", undefined]
                .map(by => Reached.saidAt(by)),
            ["open", "open", "next", "", "", "", "", ""]);
        // The word a walk is told: why it did nothing, or what it was
        // where no why is said, so a walk is never told nothing for an
        // act that has a word (#9472's round).
        const word = (why, what) => Reached.heard({ walking: true, late: false, why, what,
            open: false, opening: false, talk: false });
        expect("a walk is told why, what it was where no why is said or none is a word, "
            + "and nothing, said unworded, where neither is",
            [word("a why", "an act"), word("", "an act"), word(undefined, "an act"),
                word(7, "an act"), word("", ""), word(undefined, undefined), word("a why")]
                .map(one => `${one.by}:${one.word}`),
            ["walk:a why", "walk:an act", "walk:an act", "walk:an act", "unworded:",
                "unworded:", "walk:a why"]);
        // What `launcher do` is answered: done, refused, or unavailable where
        // the act's daemon had no answer to give, which may be asked again.
        const names = ["Asks", "Whimbrel"];
        expect("a walk nothing refused answers done",
            JSON.stringify(Reached.answered("", names, "no answer")),
            JSON.stringify({ done: true, in: names }));
        expect("a withheld walk answers refused",
            JSON.stringify(Reached.answered("not without your own key press", names, "no answer")),
            JSON.stringify({ refused: "not without your own key press", in: names }));
        expect("a walk whose daemon had no answer answers unavailable",
            JSON.stringify(Reached.answered("no answer", names, "no answer")),
            JSON.stringify({ unavailable: "no answer", in: names }));
    }
}

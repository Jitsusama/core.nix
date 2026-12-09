// What Carry Back asks the realm's node and how its answer ends, run in
// Qt's own JavaScript engine, the one the shell runs it in. The
// `carry-back-asks-the-node-only-a-carry` check copies
// modules/quickshell/launcher/CarryBack.js and tests/lib/Expect.js beside
// this file and runs it offscreen. That Return on a carried row sends it
// is tests/agents-on-niri-test.py's, whose carries' things claim no kind of
// the launcher's own and match their keys, so the key a carried row reads
// as carrying back under, and has its refusal said on, is pinned here,
// through CarryBack.carry, which Agents.qml's carryBack hands everything
// to but the provider's and the node's calls.
import QtQuick
import "Expect.js" as Expect
import "launcher/CarryBack.js" as CarryBack

QtObject {
    // A case that doesn't hold throws, and ends the test as a failure.
    Component.onCompleted: {
        try {
            cases();
            Qt.exit(0);
        } catch (error) {
            Expect.fail(error.message ?? String(error));
        }
    }

    readonly property var said: ({
        unanswered: "its machine didn't answer",
        unread: "its refusal couldn't be read"
    })

    function cases() {
        Expect.same("a carry of a quest back to a machine is asked as served",
            CarryBack.asked({ ask: "carry", quest: "QEST-20261115-HARBOR", to: "skiff" }),
            { ask: "carry", quest: "QEST-20261115-HARBOR", to: "skiff" });
        Expect.same("and nothing else it holds is sent",
            CarryBack.asked({ ask: "carry", quest: "QEST-20261115-HARBOR", to: "skiff",
                checked: true, by: "KELP01" }),
            { ask: "carry", quest: "QEST-20261115-HARBOR", to: "skiff" });
        Expect.same("a quest minted bare is carried too",
            CarryBack.asked({ ask: "carry", quest: "HARBOR", to: "skiff" }),
            { ask: "carry", quest: "HARBOR", to: "skiff" });
        Expect.same("any other ask of the node is never sent",
            CarryBack.asked({ ask: "update", quest: "QEST-20261115-HARBOR", to: "skiff" }), null);
        Expect.same("nor one naming no quest",
            CarryBack.asked({ ask: "carry", quest: "", to: "skiff" }), null);
        Expect.same("nor a quest's id it can't be",
            CarryBack.asked({ ask: "carry", quest: "QEST-1 --all", to: "skiff" }), null);
        Expect.same("nor a machine's name it can't be",
            CarryBack.asked({ ask: "carry", quest: "QEST-20261115-HARBOR", to: "-skiff" }),
            null);
        Expect.same("nor nothing", CarryBack.asked(undefined), null);

        Expect.same("a carry that ended carried is done",
            CarryBack.ended({ id: 3, carried: { step: "carried", state: "done",
                machine: "skiff", sessions: [] } }, said), { done: true });
        Expect.same("a refusal says the node's own why",
            CarryBack.ended({ id: 3, refused: true, error: {
                message: "Q's sessions run on a and b, so which machine to carry it from can't be told"
            } }, said),
            { done: false,
                why: "Q's sessions run on a and b, so which machine to carry it from can't be told" });
        Expect.same("one whose why can't be read says so",
            CarryBack.ended({ id: 3, refused: true }, said),
            { done: false, why: "its refusal couldn't be read" });
        Expect.same("a carry that ended otherwise is no carry back",
            CarryBack.ended({ id: 3, carried: { step: "started", state: "failed" } }, said),
            { done: false, why: "its refusal couldn't be read" });
        Expect.same("no answer at all says its machine didn't answer",
            CarryBack.ended(null, said), { done: false, why: "its machine didn't answer" });

        Expect.same("a carried row is keyed by its thing, as ReadyRows keyed it",
            CarryBack.keyed({ thing: "carry:7", key: "carry:other" }, "carry:other"),
            "carry:7");
        Expect.same("one with no thing by its record's key, not the key it was served with",
            CarryBack.keyed({ key: "carry:served" }, "carry:7"), "carry:7");
        Expect.same("and one whose thing claims the launcher's own place stays under row:",
            CarryBack.keyed({ thing: "place:Harbour" }, "carry:7"), "row:place:Harbour");
        Expect.same("as does one the agents daemon serves claiming a program",
            CarryBack.keyed({ thing: "program:firefox" }, "carry:7", "daemons/agents.sock"),
            "row:program:firefox");

        carrying();
        carryingHome();
    }

    // A shell's calls recorded in order, and the node's answer held to be
    // given when a case says, the Return Joel's own unless a case says not.
    function recording() {
        const shell = { told: [], until: null, answer: null, own: () => true };
        shell.becomes = (shown, side, name, doing, until) => {
            shell.told.push(["becomes", shown, side, name, doing]);
            shell.until = until;
        };
        shell.refused = (shown, why, named) => {
            shell.told.push(["refused", shown, why]);
            shell.named = named;
        };
        shell.find = (asked, answered) => {
            shell.told.push(["find", asked]);
            shell.answer = answered;
        };
        return shell;
    }

    // A session's own row carries its quest home by the ask its row was
    // served, on the key the shell made its row with, and says where it
    // went once the node has carried it.
    function carryingHome() {
        const ask = { ask: "carry", quest: "QEST-20261115-HARBOR", to: "skiff" };
        const acts = [{ key: "verb:agent:talk", ask: { ask: "talk", address: "P" } },
            { key: "verb:agent:carry", ask }];
        Expect.same("a session's Carry Home is asked as its row served it",
            CarryBack.servedWith(acts, "verb:agent:carry"), ask);
        Expect.same("and a row serving none has none to ask",
            [CarryBack.servedWith(acts.slice(0, 1), "verb:agent:carry"),
                CarryBack.servedWith(undefined, "verb:agent:carry")], [undefined, undefined]);
        const words = { carrying: "carrying home", carried: "carried home to {machine}",
            unasked: "its row named no carry to send" };
        const side = { side: "carrying home", sideItems: [{ said: "carrying home", keep: 4 }] };

        const home = recording();
        const went = [];
        const letGo = [];
        home.says = tells => went.push(tells);
        home.settled = () => letGo.push(home.until.done());
        // The session's address is served beside the ask, to name its
        // row, and is never sent.
        CarryBack.carry({ row: { name: "Harbour" }, shown: "agent:P",
            ask: Object.assign({ address: "P" }, ask) }, words, home);
        Expect.same("its row reads as carrying home under the key the shell made it with",
            home.told, [["becomes", "agent:P", side, "Harbour", "carry"], ["find", ask]]);
        // Its own row reads as carrying a step out from the act pressed,
        // so the foot says it went where he stands.
        Expect.same("the foot says it went, and nothing of where while the node hasn't answered",
            went, [[["Harbour", "carrying home"]]]);
        home.answer({ id: 3, carried: { step: "carried", state: "done", machine: "skiff",
            sessions: [{ address: "P", held: "h-1", attach: [] }] } });
        Expect.same("and once carried, where it went is said, as the node names it",
            [home.until.done(), went.slice(1)], [true, [[["Harbour", "carried home to skiff"]]]]);
        // Its row read as carrying until Agents next made its rows, up to
        // its fifteen minutes, though the node had said it was home.
        Expect.same("and its row is let go then, once it reads as done", letGo, [true]);

        // Only his own Return carries: a walk from outside, which any
        // program of his can ask, sends the node nothing and is told why,
        // and so is a shell that doesn't say whose Return it was.
        const walked = recording();
        const walkedAsking = {};
        const refusals = [];
        walked.own = () => false;
        walked.outside = why => refusals.push(why);
        CarryBack.carry({ row: { name: "Harbour" }, shown: "agent:P", ask, asking: walkedAsking },
            Object.assign({ outside: "a quest is carried only from your own Return" }, words),
            walked);
        Expect.same("a walk from outside carries nothing, and is told why",
            [walked.told, refusals, Object.keys(walkedAsking)],
            [[], ["a quest is carried only from your own Return"], []]);
        const unsaid = recording();
        delete unsaid.own;
        CarryBack.carry({ row: { name: "Harbour" }, shown: "agent:P", ask }, words, unsaid);
        Expect.same("and a shell that doesn't say whose Return it was carries nothing",
            unsaid.told, []);

        const unnamed = recording();
        const nowhere = [];
        unnamed.says = tells => nowhere.push(tells);
        CarryBack.carry({ row: { name: "Harbour" }, shown: "agent:P", ask }, words, unnamed);
        unnamed.answer({ id: 3, carried: { step: "carried", state: "done",
            machine: "skiff\u001b[2J" } });
        Expect.same("a machine's name it can't be is never said",
            [unnamed.until.done(), nowhere.slice(1)], [true, []]);

        const unserved = recording();
        CarryBack.carry({ row: { name: "Harbour" }, shown: "agent:P",
            ask: CarryBack.servedWith([], "verb:agent:carry") }, words, unserved);
        Expect.same("a row served no carry asks the node nothing, and says so on its row",
            unserved.told, [["becomes", "agent:P", side, "Harbour", "carry"],
                ["refused", "agent:P", "its row named no carry to send"]]);
        // The act is one the vocabulary's `did` words ("carried"): as
        // "carry back", which it never held, one refused read "not done".
        Expect.same("named by its row and act, so a refusal is said where its row is held no more",
            unserved.named, { name: "Harbour", act: "carry" });

        // What he presses is what goes: its row says the quest and the
        // machine the rebuilt ask names, and nothing for what's never sent.
        const says = { sends: "{quest} to {machine}" };
        Expect.same("a Carry Home says the quest and the machine it sends",
            [CarryBack.sends(ask, says), CarryBack.sends({ ask: "update", quest: ask.quest,
                to: "skiff" }, says), CarryBack.sends(undefined, says)],
            ["QEST-20261115-HARBOR to skiff", "", ""]);

        // Home is this machine as the node names it, and a row naming any
        // other sends nothing, whatever made the row.
        const away = recording();
        const unsent = {};
        CarryBack.carry({ row: { name: "Harbour" }, shown: "agent:P", ask, home: ["tern"],
            asking: unsent },
            Object.assign({ elsewhere: "its row named another machine than this one" }, words),
            away);
        Expect.same("a Carry Home to any machine but this one is never sent, nor held as asked",
            [away.told, Object.keys(unsent)], [[["becomes", "agent:P", side, "Harbour", "carry"],
                ["refused", "agent:P", "its row named another machine than this one"]], []]);
        const here = recording();
        CarryBack.carry({ row: { name: "Harbour" }, shown: "agent:P", ask,
            home: ["tern", "skiff"] }, words, here);
        Expect.same("and one to this machine is", here.told.slice(1), [["find", ask]]);
        // With no session here the node gives this machine no name, and
        // nothing is carried: its row says that, not that it named another.
        const homeWords = Object.assign({ elsewhere: "its row named another machine than this one",
            unnamed: "the node hasn't named this machine yet" }, words);
        const nameless = recording();
        CarryBack.carry({ row: { name: "Harbour" }, shown: "agent:P", ask, home: [] },
            homeWords, nameless);
        Expect.same("and with this machine unnamed none is sent", nameless.told.slice(1),
            [["refused", "agent:P", "the node hasn't named this machine yet"]]);
        // A caller that says home is held to it, whatever it gave: one
        // that isn't a list of names carries nowhere, not anywhere.
        const shapeless = ["skiff", null, { skiff: true }].map(home => {
            const shell = recording();
            CarryBack.carry({ row: { name: "Harbour" }, shown: "agent:P", ask, home },
                homeWords, shell);
            return shell.told.slice(1);
        });
        Expect.same("a home that is no list of names sends none either", shapeless,
            [1, 2, 3].map(() => nameless.told.slice(1)));

        // Asked once: a Return held, or pressed again while the node
        // carries, asks no second carry until the first is answered.
        const asking = {};
        const first = recording();
        const again = recording();
        const minutes = 60000;
        let firstAt = minutes;
        first.now = () => firstAt;
        again.now = () => 15 * minutes;
        CarryBack.carry({ row: { name: "Harbour" }, shown: "agent:P", ask, asking }, words, first);
        // Another row of its quest offers the same carry and reads as it
        // did, so the foot says why its Return did nothing.
        const swallowed = [];
        again.says = tells => swallowed.push(tells);
        CarryBack.carry({ row: { name: "Tides" }, shown: "agent:Q", ask, asking },
            Object.assign({ already: "its quest is already being carried home" }, words), again);
        Expect.same("a carry still unanswered is not asked again, and its press is told why",
            [first.told.length, again.told, swallowed],
            [2, [], [[["Tides", "its quest is already being carried home"]]]]);
        // The node limits no carry, so its row reads as carrying for
        // fifteen minutes, not the five seconds an act is given, and one
        // never answered can be asked again only after them.
        Expect.same("its row is given the carry's minutes before no answer is said",
            first.until.within, 15 * minutes);
        const unanswered = recording();
        unanswered.now = () => 16 * minutes;
        CarryBack.carry({ row: { name: "Harbour" }, shown: "agent:P", ask, asking }, words,
            unanswered);
        Expect.same("and one the node never answered is asked again after them",
            unanswered.told.slice(1), [["find", ask]]);
        // The first, answered after its minutes, leaves the later ask's
        // record standing.
        firstAt = 16 * minutes;
        first.answer({ id: 3, refused: true, error: { message: "skiff is out of reach" } });
        const meanwhile = recording();
        meanwhile.now = () => 16 * minutes + 1;
        CarryBack.carry({ row: { name: "Harbour" }, shown: "agent:P", ask, asking }, words,
            meanwhile);
        Expect.same("an answer come after its minutes lets go of no later ask", meanwhile.told, []);
        // Its own hold lapsed with its minutes, so whatever holds its row
        // now is another act's, the later ask's here: its refusal is said
        // by its name under no key, and takes back no hold.
        Expect.same("and its refusal is said by its row's name, taking back no hold on its row",
            [first.told[first.told.length - 1], first.named],
            [["refused", "", "skiff is out of reach"], { name: "Harbour", act: "carry" }]);
        unanswered.answer({ id: 3, refused: true, error: { message: "skiff is out of reach" } });
        const later = recording();
        later.now = () => 16 * minutes + 1;
        CarryBack.carry({ row: { name: "Harbour" }, shown: "agent:P", ask, asking }, words, later);
        Expect.same("and once answered, refused or carried, it can be asked again",
            later.told.slice(1), [["find", ask]]);

        // The link to this machine's node gone once it was asked is not
        // the node's no: the carry may still run there, so it stays asked
        // for its minutes, and its row says the link went.
        const linkWords = Object.assign({ unanswered: "its machine didn't answer",
            dropped: "the link to this machine's node went" }, words);
        const held = {};
        const dropped = recording();
        dropped.now = () => minutes;
        CarryBack.carry({ row: { name: "Harbour" }, shown: "agent:P", ask, asking: held },
            linkWords, dropped);
        dropped.answer(null);
        const pressed = recording();
        pressed.now = () => 2 * minutes;
        CarryBack.carry({ row: { name: "Harbour" }, shown: "agent:P", ask, asking: held },
            linkWords, pressed);
        Expect.same("a link gone mid-carry is said as that, and its carry is not asked again",
            [dropped.told[dropped.told.length - 1], pressed.told],
            [["refused", "agent:P", "the link to this machine's node went"], []]);
        // A node not there to ask answers nothing at once, before anything
        // was sent, so nothing is held as asked.
        const absent = recording();
        const unheld = {};
        absent.find = (asked, answered) => answered(null);
        CarryBack.carry({ row: { name: "Harbour" }, shown: "agent:P", ask, asking: unheld },
            linkWords, absent);
        Expect.same("a node not there to ask is said as unanswered, and nothing is held as asked",
            [absent.told[absent.told.length - 1], Object.keys(unheld)],
            [["refused", "agent:P", "its machine didn't answer"], []]);
    }

    function carrying() {
        const ask = { ask: "carry", quest: "QEST-20261115-HARBOR", to: "skiff" };
        const words = { carrying: "carrying back", unread: said.unread };
        const side = { side: "carrying back", sideItems: [{ said: "carrying back", keep: 4 }] };

        const done = recording();
        CarryBack.carry({
            row: { thing: "carry:7", key: "carry:other", name: "Harbour" },
            key: "carry:other",
            ask
        }, words, done);
        Expect.same("Carry Back has its row, keyed by its thing, read as carrying back, then asks",
            done.told, [["becomes", "carry:7", side, "Harbour", "carry"], ["find", ask]]);
        Expect.same("which stays carrying back while the node hasn't answered",
            done.until.done(), false);
        done.answer({ id: 3, carried: { step: "carried", state: "done" } });
        Expect.same("and is done once the carry ended carried", done.until.done(), true);
        Expect.same("with no refusal said", done.told.length, 2);

        const refused = recording();
        CarryBack.carry({ row: { thing: "place:Harbour", name: "Harbour" }, key: "carry:7", ask },
            words, refused);
        refused.answer({ id: 3, refused: true, error: { message: "skiff is out of reach" } });
        Expect.same("a refusal is said on the row it read as carrying back, row: kept",
            refused.told.slice(0, 1).concat(refused.told.slice(2)),
            [["becomes", "row:place:Harbour", side, "Harbour", "carry"],
                ["refused", "row:place:Harbour", "skiff is out of reach"]]);
        Expect.same("and never ends carrying back as done", refused.until.done(), false);

        const kept = recording();
        CarryBack.carry({
            row: { thing: "carry:7", name: "Harbour" },
            key: "carry:7",
            ask: { ask: "carry", quest: "QEST-20261115-HARBOR", to: "skiff",
                checked: true, by: "KELP01" }
        }, words, kept);
        Expect.same("a served ask is sent as asked rebuilds it, nothing else it holds",
            kept.told.slice(1), [["find", ask]]);

        const unasked = recording();
        CarryBack.carry({
            row: { thing: "carry:7", name: "Harbour" },
            key: "carry:7",
            ask: { ask: "update", quest: "QEST-20261115-HARBOR", to: "skiff" }
        }, { carrying: "carrying back", unasked: "it named no carry to send" }, unasked);
        Expect.same("one that is no carry is never sent, and is refused on its row",
            unasked.told,
            [["becomes", "carry:7", side, "Harbour", "carry"],
                ["refused", "carry:7", "it named no carry to send"]]);
        Expect.same("nor ever ends carrying back as done", unasked.until.done(), false);

        const served = recording();
        CarryBack.carry({
            row: { thing: "program:firefox", name: "Firefox" },
            key: "carry:7",
            ask,
            daemon: "daemons/programs.sock"
        }, words, served);
        Expect.same("a carried row is keyed by the daemon that served it, as ReadyRows keyed it",
            served.told.slice(0, 1),
            [["becomes", "program:firefox", side, "Firefox", "carry"]]);
        walks();
    }

    // The rows a link's walk takes to a session's Carry Home, as `qs ipc
    // call launcher carryTo` asks them (Launcher.qml's carryTo), over
    // the rows the agents daemon serves Agents' top level: an
    // orchestration, a fold in it, and sessions here and on a room.
    function walks() {
        const carry = { key: "verb:agent:carry",
            ask: { ask: "carry", quest: "QEST-20261115-HARBOR", to: "skiff", address: "AWAY01" } };
        const talk = { key: "verb:agent:talk", ask: { ask: "talk", address: "HERE01" } };
        const more = { key: "verb:more", step: "rows" };
        const rows = {
            // An orchestration's own row with sessions under it steps into rows, where the
            // daemon serves each of its acts as a row (top.rs's acts_inside), as it does
            // one with talks; a session inside one that has sessions under it is served
            // none (top.rs's members).
            "row:agents-top:HEAD02": { acts: [talk, more, carry] },
            "row:agents-top:HEAD02:carry": { parent: "row:agents-top:HEAD02", acts: [carry] },
            // Rows the daemon serves none like: an act's row inside another's, and one
            // keyed as Carry Home's that serves another act.
            "row:agents-top:STRAY1": { acts: [more, carry] },
            "row:agents-top:STRAY1:carry": { parent: "row:agents-top:HEAD02", acts: [carry] },
            "row:agents-top:BARE01": { acts: [more, carry] },
            "row:agents-top:BARE01:carry": { parent: "row:agents-top:BARE01", acts: [talk] },
            "row:agents-top:DEEP01": { parent: "row:agents-top:HEAD02", acts: [more, carry] },
            "row:agents-top:LEAF01": { parent: "row:agents-top:DEEP01", acts: [talk] },
            "row:agents-top:HEAD01": { acts: [talk] },
            "row:agents-top:fold:HEAD01": { parent: "row:agents-top:HEAD01", acts: [] },
            "row:agents-top:AWAY01": { parent: "row:agents-top:fold:HEAD01", acts: [talk, carry] },
            "row:agents-top:HERE01": { parent: "row:agents-top:HEAD01", acts: [talk] },
            "row:agents-top:LONE01": { acts: [carry] },
            "row:agents-top:LOOP01": { parent: "row:agents-top:LOOP02", acts: [carry] },
            "row:agents-top:LOOP02": { parent: "row:agents-top:LOOP01", acts: [] },
            "row:agents-top:LOST01": { parent: "row:agents-top:GONE", acts: [carry] }
        };
        const served = key => rows[key] ?? null;
        const to = address => CarryBack.walkedTo(address, "agents-top", served);
        Expect.same("a session its row serves Carry Home is walked to from the top, itself last",
            to("AWAY01"), ["row:agents-top:HEAD01", "row:agents-top:fold:HEAD01",
                "row:agents-top:AWAY01"]);
        Expect.same("one at the top is its own row alone", to("LONE01"),
            ["row:agents-top:LONE01"]);
        Expect.same("a session here, served no Carry Home, is walked to by no row",
            to("HERE01"), []);
        Expect.same("nor is one the top level serves no row of", to("GONE42"), []);
        Expect.same("nor one served under a row that is none, which no step would reach",
            to("LOST01"), []);
        Expect.same("rows that name each other as parent end the walk where it began",
            to("LOOP01"), []);
        Expect.same("one that steps into rows is walked to where its act is a row inside it",
            to("HEAD02"), ["row:agents-top:HEAD02"]);
        Expect.same("and by no row where it isn't: a step into it would list no Carry Home",
            to("DEEP01"), []);
        Expect.same("nor where the row keyed as its act's is inside another, or serves none",
            [to("STRAY1"), to("BARE01")], [[], []]);
        const offered = address => CarryBack.offered(address, "agents-top", served);
        Expect.same("one served a Carry Home no walk reaches is told from one served none",
            [offered("DEEP01"), offered("AWAY01"), offered("HERE01"), offered("GONE42"),
                offered("")], [true, true, false, false, false]);
        Expect.same("only its own address names it: no part of another's, nor an act's row",
            [to("AWAY"), to("AWAY01:carry"), to("HEAD02:carry"), to("")], [[], [], [], []]);
    }
}

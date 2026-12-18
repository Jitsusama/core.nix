pragma ComponentBehavior: Bound
// Hands Sessions (modules/quickshell/Sessions.qml) five sessions to open, as
// the harness's quest spawn does, with niri stood in and the harness's
// spawn-decide too (modules/quickshell/tests/stand-ins/spawn-decide.sh). Each fresh one is asked of
// the decider first: the one it hosts opens no window, the one it keeps out
// opens told why, the one it says nothing of in three seconds opens once
// it's ended, and the one it fails on opens as before; a saved one opens
// at once, never asked; the hosted one, handed over twice in the list, is
// asked of its decider once, and the one kept out, handed over again as
// its decider gives it back, is asked once and begun once. Begun
// moments ago, the saved one is begun
// by neither a row's Reopen nor a resume, and of two Reopens of one
// within one look only the first begins it, each counted by its start
// against one asked after them. Then, with the harness's config saying sessions start
// in its host, nine are started on quests: the one hosted opens only a
// viewer, the ones kept out open their windows, four hosted under an id or
// host no viewer could carry open neither, and are said, and of two the
// host answers with one session, the second is said opening, as started,
// while the first's viewer comes; started again once its viewer is listed,
// the first raises it. Once the config says nothing, one on no quest opens
// its window never asked, and one on a quest is asked all the same, for who
// holds the quest, and opens its window once its decider leaves it. Last, with the machine's node stood in, one whose pi the node says
// runs here as its decider is asked is given back and passed by, never
// begun, its give-back spent all the same and the mark it set let go. It
// exits 0 once that holds, and
// otherwise 1, saying what didn't.
import qs
import Quickshell
import Quickshell.Io
import QtQuick
import "Expect.js" as Expect
import "Watch.js" as Watch

ShellRoot {
    id: root

    property string stage: "handing"
    property real handedAt: 0
    // Each session Sessions left alone as begun moments ago, with how.
    property var leftBegun: []
    // What handing s-stayed over again as its decider gave it back said.
    property string handedAgain: ""
    // Whether s-ran's decider gave it back, whether the walk was handed
    // its mark then, and whether a walk has begun since.
    property bool ranGiven: false
    property bool ranHanded: false
    property bool ranWalked: false
    property var opened: ({})
    // Why Sessions said each start by its quest wasn't viewed, and the
    // name it gave each, which the launcher's foot says it by.
    property var unhosted: ({})
    property var unhostedNames: ({})
    property real startedAt: 0
    // When QEST-HOSTED's session was started again, once its viewer was
    // listed, or 0 before.
    property real againAt: 0
    // How many acts niri had been asked for then, so only a raise asked
    // for after counts as the start's.
    property int actsAgain: 0
    // How long a start the host runs may go unsaid, well past the stand-in
    // decider's answer and well inside the check's 60 s.
    readonly property int unsaidFor: 10000
    readonly property string folder: Quickshell.env("HOME")

    // The pi the check's environment names (MACHINES_PI), as a login
    // shell is given it: every start here runs it, read as the shell's
    // unit would tell it.
    readonly property string pi: "'/a/machine'\\''s own/pi'"
    // Whatever program it runs, so a start under a bare pi is seen too.
    function spawned(id) {
        return Niri.spawns.filter(command => command.includes(` --session-id ${id}`)
            || `${command} `.includes(` --session ${id} `));
    }

    // Each window the shell spawns opens, as niri would say it, so the
    // walk goes on to the next rather than waiting out its patience; but
    // s-late's viewer, which niri is slow to list. Each is drawn by the one
    // sessions' kitty, whose pid the check writes, as its unit does.
    function openSpawned() {
        for (const command of Niri.spawns) {
            const classed = /\/pi-sessions\/kitty\.sock (\S+) /.exec(command)?.[1] ?? "";
            if (classed === "" || classed === "pi-hosted.s-late" || root.opened[classed])
                continue;
            const id = 100 + Object.keys(root.opened).length;
            root.opened = Object.assign({}, root.opened, { [classed]: Date.now() });
            const window = { id, pid: 4242, workspace_id: 40, session: true,
                opened: classed, layout: { pos_in_scrolling_layout: [2, 1] } };
            Niri.windows = Object.assign({}, Niri.windows, { [String(id)]: window });
            Niri.revision += 1;
            Niri.windowOpenedOrChanged(window);
        }
    }

    function one(id, fresh) {
        return { id, cwd: root.folder, fresh, quest: "QEST-1-KELP", model: "m-1" };
    }

    function check() {
        try {
            openSpawned();
            if (stage === "handing")
                handing();
            else if (stage === "deciding")
                deciding();
            else if (stage === "refusing")
                refusing();
            else if (stage === "starting")
                starting();
            else if (stage === "unset")
                unset();
            else if (stage === "quiet")
                quiet();
            else if (stage === "named")
                named();
            else if (stage === "byPath")
                byPath();
            else if (stage === "byName")
                byName();
            else if (stage === "skipping")
                skipping();
            else if (stage === "asking")
                asking();
            else if (stage === "telling")
                telling();
            else if (stage === "passing")
                passing();
        } catch (error) {
            Expect.fail(error.message);
        }
    }

    function handing() {
        try {
            Sessions.decider = ["bash", Quickshell.env("SPAWN_DECIDE")];
        } catch (error) {
            console.log(`no decider to stand in: ${error.message}`);
        }
        Expect.expect("the sessions' kitty's pid is known, so its windows are judged by it",
            Sessions.sessionsKittyPid === "4242", Sessions.sessionsKittyPid);
        // An id whose own toString is no function is left out, never asked
        // for its text, so it can't throw and lose the hand-over.
        const shaped = Sessions.handedOver('[{"id":{"toString":0},"cwd":"/tmp"}]');
        Expect.expect("an id shaped to throw as text is only left out",
            shaped === "refused: no session with an id and a folder", shaped);
        // A name from outside that isn't a viewer's whole is let be, so
        // its words are never said and nothing is kept for it.
        const caused = JSON.stringify(Sessions.causedAsks);
        Sessions.untaken("pi-hosted.x\nsessions: forged", String(Date.now()), "refused");
        Sessions.untaken("pi-hosted.a.b", String(Date.now()), "refused");
        Expect.expect("a give-up for a name no viewer carries is let be",
            JSON.stringify(Sessions.causedAsks) === caused, JSON.stringify(Sessions.causedAsks));
        root.handedAt = Date.now();
        // Handed among the others, one shaped to throw and one with a yes
        // or no for an id are left out, and the rest are all taken. The one
        // its decider fails on is handed over to open no window, a word left
        // for one never saved.
        const taken = Sessions.handedOver(JSON.stringify({ sessions: [one("s-saved", false),
            { id: JSON.parse('{"toString":0}'), cwd: "/tmp" }, { id: true, cwd: "/tmp" },
            one("s-hosted", true), one("s-stayed", true),
            Object.assign(one("s-broken", true), { window: false }),
            one("s-slow", true), one("s-hosted", true)] }));
        Expect.expect("the rest are all taken", taken === "taken 6 of 8", taken);
        // Marked as its decider is asked, the second of the hosted one is
        // left alone, so it's never begun twice, in a host or a window; its
        // decider's asks are counted once all of them have answered.
        Expect.expect("one fresh handed over twice is said left alone",
            JSON.stringify(root.leftBegun) === '["s-hosted reopened"]',
            JSON.stringify(root.leftBegun));
        stage = "deciding";
    }

    // Every one but the hosted opens, the slow one once ended. The hosted
    // one is looked for on every look, since it would open at any point of
    // the walk.
    function deciding() {
        Expect.expect("the one kept in the background opens no window", spawned("s-hosted").length === 0,
            Niri.spawns.join("\n"));
        // Read afresh on each look, since a change notice for the last
        // line written can be missed, and nothing would be written after.
        decided.reload();
        const lines = decided.text().split("\n").filter(line => line !== "");
        const ended = lines.find(line => line.startsWith("ended s-slow at "));
        if (!ended
            || ["s-saved", "s-stayed", "s-broken", "s-slow"].some(id => spawned(id).length === 0))
            return;
        Expect.expect("the one kept out of a host is told why",
            spawned("s-stayed")[0].includes(" QUEST_WORKFLOW_SPAWN_STAYED=the host is full "),
            spawned("s-stayed")[0]);
        // Given back to the walk with the word still on it, it was begun
        // held with no window, though the journal had said the word left.
        Expect.expect("one never saved, handed over to open no window, opens its window once"
            + " its decider gives it back", spawned("s-broken").length === 1
                && !spawned("s-broken")[0].includes("--detached")
                && spawned("s-broken")[0].includes("/pi-sessions/kitty.sock "),
            spawned("s-broken").join("\n"));
        Expect.expect("the others aren't told any such thing",
            ["s-saved", "s-broken", "s-slow"].every(id => !spawned(id)[0].includes("STAYED")),
            Niri.spawns.join("\n"));
        // Ended as it's given up on, which the walk's pace doesn't touch.
        const waited = Number(ended.split(" ").pop()) - root.handedAt;
        Expect.expect("the one its decider says nothing of is ended at three seconds",
            waited >= 3000 && waited < 4500, `${waited} ms`);
        const asked = id => `asked ${id} in ${root.folder} quest=QEST-1-KELP model=m-1`;
        Expect.expect("each fresh one is asked in its folder, with its quest and model",
            ["s-hosted", "s-stayed", "s-broken", "s-slow"].every(id => lines.includes(asked(id))),
            lines.join("\n"));
        // Each decider is asked as the list is handed over, the slow one's
        // ending three seconds after, so a second ask would be written by now.
        Expect.expect("one fresh handed over twice is asked of its decider once",
            lines.filter(line => line === asked("s-hosted")).length === 1, lines.join("\n"));
        Expect.expect("one handed over again as its decider gives it back is asked once",
            root.handedAgain === "taken"
                && lines.filter(line => line === asked("s-stayed")).length === 1,
            `${root.handedAgain}\n${lines.join("\n")}`);
        Expect.expect("and is said left alone", root.leftBegun[1] === "s-stayed reopened",
            JSON.stringify(root.leftBegun));
        Expect.expect("a saved one is never asked", !lines.some(line => line.includes("s-saved")),
            lines.join("\n"));
        // Begun by the walk, its pi not yet saying it runs, the saved one is
        // left alone by a row's Reopen and by an orchestrator's resume, and
        // of two Reopens of one within one look, the second waits for the
        // first's look and is left alone then. A Reopen of one never begun
        // is asked after them, and looks are answered in the order asked,
        // so once it's begun, any of them that began would have too.
        Sessions.reopen({ id: "s-saved", cwd: root.folder }, () => {});
        Sessions.resumed({ id: "s-saved", folder: root.folder },
            JSON.stringify({ cwd: root.folder }));
        Sessions.reopen({ id: "s-twice", cwd: root.folder }, () => {});
        Sessions.reopen({ id: "s-twice", cwd: root.folder }, () => {});
        // One whose id holds a shell's words, as a Recent row's may, its
        // presence having written it, opens nothing and its row says so by
        // the name it showed. One another machine holds is joined by its
        // entry's own words, which never say its id, so whatever its id.
        // A model is said as a name, and never one that's a flag or a
        // shell's words.
        Sessions.reopen({ id: "s;row", name: "A Row", cwd: root.folder }, () => {});
        Sessions.reopen({ id: "s;far", cwd: "", machine: "lighthouse", address: "FARBAD",
            attach: ["ssh", "-t", "lighthouse", "mycelium", "attach", "FARBAD"] }, () => {});
        // Nor is one worded where its words are made, whoever asks.
        Sessions.resumed({ id: "s;found", folder: root.folder },
            JSON.stringify({ cwd: root.folder }));
        Sessions.reopen({ id: "s-named", cwd: root.folder, model: "anthropic/m-1:high" },
            () => {});
        Sessions.reopen({ id: "s-flagged", cwd: root.folder, model: "-e" }, () => {});
        Sessions.reopen({ id: "s-shelled", cwd: root.folder, model: "m; touch x" }, () => {});
        Sessions.reopen({ id: "s-after", cwd: root.folder }, () => {});
        // A resume of an id that's no text goes on as its JSON, so nothing
        // after asks its own toString.
        let resumeThrew = null;
        try {
            Sessions.resume(JSON.parse('{"toString":0}'), "QEST-X", root.folder, () => {});
        } catch (error) {
            resumeThrew = error.message;
        }
        Expect.expect("a resume of an id that's no text is taken as its JSON",
            resumeThrew === null && Sessions.beginning.includes('{"toString":0}'),
            `${resumeThrew} ${JSON.stringify(Sessions.beginning)}`);
        Expect.expect("begun moments ago, a row's Reopen and a resume are said left alone",
            JSON.stringify(root.leftBegun.slice(2))
                === '["s-saved reopened","s-saved resumed"]',
            JSON.stringify(root.leftBegun));
        Expect.expect("and the row's Reopen is told its window was asked for already",
            root.unhosted["s-saved"] === "opening", JSON.stringify(root.unhosted));
        stage = "refusing";
    }

    function refusing() {
        if (spawned("s-after").length === 0)
            return;
        Expect.expect("begun moments ago, a row's Reopen and a resume begin it no more",
            spawned("s-saved").length === 1, Niri.spawns.join("\n"));
        Expect.expect("of two Reopens within one look, only the first begins it",
            spawned("s-twice").length === 1, Niri.spawns.join("\n"));
        Expect.expect("and the second is left alone once the first has begun it",
            root.leftBegun[4] === "s-twice reopened", JSON.stringify(root.leftBegun));
        Expect.expect("one whose id is no plain word opens nothing, and its row says so",
            !Niri.spawns.some(command => command.includes("s;row") || command.includes("s;found"))
                && root.unhosted["A Row"] === "unworded",
            `${JSON.stringify(root.unhosted)}\n${Niri.spawns.join("\n")}`);
        // The resume of an id that's no text has no record to read, so its
        // quest starts afresh in its folder (resumed); the id itself is let
        // go once its look is told, so a later one isn't left alone.
        Expect.expect("and the resume of one that's no text is let go once its look is told",
            !Sessions.beginning.includes('{"toString":0}'), JSON.stringify(Sessions.beginning));
        Expect.expect("one another machine holds is joined by its own words, whatever its id",
            Niri.spawns.filter(command => command.endsWith(" mycelium attach FARBAD")).length === 1,
            Niri.spawns.join("\n"));
        Expect.expect("a model that's a name is said to pi as it was written",
            spawned("s-named").length === 1 && spawned("s-named")[0].includes(
                ` ${pi} --session s-named --model anthropic/m-1:high`), Niri.spawns.join("\n"));
        Expect.expect("and one that's a flag or a shell's words is never said",
            ["s-flagged", "s-shelled"].every(id => spawned(id).length === 1
                && !spawned(id)[0].includes("--model"))
                && !Niri.spawns.some(command => command.includes("touch")),
            Niri.spawns.join("\n"));
        Expect.expect("the one handed back is begun once, by the walk",
            spawned("s-stayed").length === 1, Niri.spawns.join("\n"));
        Expect.expect("and its give-back is spent as the walk takes it up",
            Object.keys(Sessions.handedBack).length === 0, JSON.stringify(Sessions.handedBack));
        Expect.expect("the config says sessions start in pi's host", Sessions.startsHosted, "");
        Sessions.start("QEST-HOSTED", root.folder, "Kelp Harbour");
        // With two realms linked a start whose row showed no realm's name
        // leaves the pi it begins no word that he chose its realm, and one
        // whose row showed the realm it starts in leaves it; with one, his
        // press could have meant no other, and it is left it.
        Sessions.realmsLinked = 2;
        Sessions.start("QEST-AWAY", root.folder);
        Sessions.start("QEST-DREW", root.folder, "", { noted: "harbour \u00b7 this machine" });
        Sessions.realmsLinked = 1;
        Sessions.start("QEST-PLAIN", root.folder);
        Sessions.realmsLinked = 0;
        Sessions.start("QEST-DOTTED", root.folder, "Dotted Reef");
        Sessions.start("QEST-BADHOST", root.folder);
        Sessions.start("QEST-DASHID", root.folder);
        Sessions.start("QEST-DASHHOST", root.folder);
        Sessions.start("QEST-LATE", root.folder, "Late Reef");
        Sessions.start("QEST-LATER", root.folder, "Later Reef");
        root.startedAt = Date.now();
        stage = "starting";
    }

    function startedOn(quest) {
        const told = `QUEST_WORKFLOW_AUTOLOAD_ID=${quest} `;
        return Niri.spawns.filter(command => command.includes(told));
    }

    // Hosted, a viewer of it opens and no window of pi; kept out, a window
    // opens as it always did.
    function starting() {
        Expect.expect("one started in pi's host opens no window",
            startedOn("QEST-HOSTED").length === 0, Niri.spawns.join("\n"));
        // Hosted under an id no viewer's app id could carry, or a host
        // mycelium couldn't be given, it has no viewer to open, nor a
        // window, which would begin a second pi on its quest: it's said
        // started instead.
        const unviewed = ["QEST-DOTTED", "QEST-BADHOST", "QEST-DASHID", "QEST-DASHHOST"];
        Expect.expect("one hosted under an id or host no viewer can carry opens neither",
            !Niri.spawns.some(command => /--session (s\.dotted|s-badhost|-s-x|s-y)/.test(command))
            && unviewed.every(quest => startedOn(quest).length === 0), Niri.spawns.join("\n"));
        const late = ["QEST-LATE", "QEST-LATER"];
        if (!unviewed.every(quest => quest in root.unhosted)
            || !late.some(quest => quest in root.unhosted)) {
            // The decider answers within moments, so one still unsaid
            // after a few seconds was let go with nothing said.
            if (Date.now() - root.startedAt > unsaidFor)
                Expect.fail(`started but never said: ${JSON.stringify(root.unhosted)}`);
            return;
        }
        // Said by which held: its id, or its host's name, which mycelium
        // couldn't be given.
        const why = { "QEST-DOTTED": "unviewable", "QEST-DASHID": "unviewable",
            "QEST-BADHOST": "unviewableHost", "QEST-DASHHOST": "unviewableHost" };
        Expect.expect("and each is said started, though it can't be viewed, by which held",
            unviewed.every(quest => root.unhosted[quest] === why[quest]),
            JSON.stringify(root.unhosted));
        // By its quest's name where the launcher gave one, never its id.
        Expect.expect("one started by its quest's name is said by that name",
            root.unhostedNames["QEST-DOTTED"] === "Dotted Reef",
            JSON.stringify(root.unhostedNames));
        // The host answers both with one session: the first's viewer opens
        // and, while niri is slow to list it, the second is said opening, as
        // a start rather than a press.
        Expect.expect("of two started on one session, one viewer opens and the second says so",
            late.filter(quest => root.unhosted[quest] === "startedOpening").length === 1
            && Niri.spawns.filter(command => command.includes("/kitty.sock pi-hosted.s-late "))
                .length === 1, `${JSON.stringify(root.unhosted)}\n${Niri.spawns.join("\n")}`);
        // Held back, it's said by its quest's name too, never its id.
        const titled = { "QEST-LATE": "Late Reef", "QEST-LATER": "Later Reef" };
        Expect.expect("the one held back is said by its quest's name",
            late.every(quest => root.unhosted[quest] !== "startedOpening"
                || root.unhostedNames[quest] === titled[quest]),
            JSON.stringify(root.unhostedNames));
        const viewer = Niri.spawns.filter(command => command.includes(
            " mycelium --realm harbour attach --host harbour-attended --session s-begun"));
        if (viewer.length === 0 || startedOn("QEST-AWAY").length === 0
            || startedOn("QEST-PLAIN").length === 0 || startedOn("QEST-DREW").length === 0)
            return;
        Expect.expect("one kept out of pi's host says he chose its realm where one is linked",
            startedOn("QEST-PLAIN").every(command => command.includes(
                " env QUEST_WORKFLOW_AUTOLOAD_ID=QEST-PLAIN PI_REALM_CHOSEN_BY=launcher "
                    + "zsh -lic ")),
            startedOn("QEST-PLAIN").join("\n"));
        Expect.expect("and says nothing of its realm where two are linked",
            startedOn("QEST-AWAY").every(command => command.includes(
                " env QUEST_WORKFLOW_AUTOLOAD_ID=QEST-AWAY zsh -lic ")),
            startedOn("QEST-AWAY").join("\n"));
        Expect.expect("but says he chose it where the row he pressed showed that realm",
            startedOn("QEST-DREW").every(command => command.includes(
                " env QUEST_WORKFLOW_AUTOLOAD_ID=QEST-DREW PI_REALM_CHOSEN_BY=launcher "
                    + "zsh -lic ")),
            startedOn("QEST-DREW").join("\n"));
        // The opening takes the sessions kitty's socket, then the class
        // its window is named by.
        Expect.expect("its viewer is named for it",
            viewer[0].includes("/kitty.sock pi-hosted.s-begun "), viewer[0]);
        // Titled for its quest's name before its words run, not "mycelium"
        // nor its id.
        Expect.expect("and titled for its quest's name before its words run",
            viewer[0].includes('sh -c printf "\\033]2;%s\\007" "$0"; exec "$@" '
                + `\u03c0 - Kelp Harbour - ${root.folder.slice(root.folder.lastIndexOf("/") + 1)}`
                + " mycelium "), viewer[0]);
        decided.reload();
        const lines = decided.text().split("\n");
        const started = quest => `started ${quest} in ${root.folder}`;
        // Each is asked in its folder, which is looked for again until
        // it's read, as the first stage's are.
        if (![started("QEST-HOSTED"), started("QEST-AWAY"), started("QEST-PLAIN")]
            .every(line => lines.includes(line)))
            return;
        // Started again once niri lists its viewer, that viewer is raised,
        // never a second.
        const shown = Object.values(Niri.windows).find(window => window.opened
            === "pi-hosted.s-begun");
        if (!shown)
            return;
        if (root.againAt === 0) {
            root.actsAgain = Niri.acts.length;
            Sessions.start("QEST-AGAIN", root.folder);
            root.againAt = Date.now();
            return;
        }
        if (!Niri.acts.slice(root.actsAgain).some(act => act.FocusWindow?.id === shown.id)) {
            if (Date.now() - root.againAt > unsaidFor)
                Expect.fail("started again but its viewer wasn't raised: "
                    + JSON.stringify(Niri.acts));
            return;
        }
        Expect.expect("started again, its listed viewer is raised, never a second",
            Niri.spawns.filter(command => command.includes("/kitty.sock pi-hosted.s-begun "))
                .length === 1, Niri.spawns.join("\n"));
        // Said outside sections, where the harness never reads it, is said
        // nothing of.
        config.setText('{"quest-workflow": {"startHost": "attended"}}');
        stage = "unset";
    }

    // Said nothing of where the harness reads it, a start on no quest
    // opens its window at once, never asking.
    function unset() {
        // Waits until the old shape is what's read, so a moment's empty
        // file as it's written can't pass for it.
        if (Sessions.startsHosted || !config.text().includes("quest-workflow"))
            return;
        Sessions.start("", root.folder);
        Expect.expect("said outside sections, a start on no quest opens its window at once",
            startedOn("").length === 1, Niri.spawns.join("\n"));
        decided.reload();
        Expect.expect("and its decider is never asked", !decided.text().includes("started  in"),
            decided.text());
        Sessions.start("QEST-QUIET", root.folder);
        stage = "quiet";
    }

    // One on a quest is asked of its decider all the same, for who holds
    // the quest (sessions-start-goes-to-holder.qml), and opens its window
    // once the decider leaves it.
    function quiet() {
        // What its decider noted is looked for again until it's read, as
        // the starts before it are.
        decided.reload();
        if (startedOn("QEST-QUIET").length === 0
            || !decided.text().includes(`started QEST-QUIET in ${root.folder}`))
            return;
        Expect.expect("a start on a quest is asked of its decider though no host is named, "
            + "and opens one window once it's left", startedOn("QEST-QUIET").length === 1,
            Niri.spawns.join("\n"));
        // The machine's pi is named in the shell's environment, so every
        // start of a session here runs that path, quoted for the shell
        // that reads it, and none the bare name: a window's first start,
        // one told words as the Ask row carries a question on, with no
        // program of its own or an empty one, and one resumed with a
        // window or without, which is asked of the node first, by the
        // path as it is, each word the node's own, and begun by a holder
        // of its own where the node, as here, begins none. A start told
        // words under a program of its own runs that.
        root.before = Niri.spawns.length;
        Sessions.asksNode = (command, then) => {
            root.nodeAsked = root.nodeAsked.concat([command]);
            then("");
        };
        Sessions.start("QEST-NAMED", root.folder);
        stage = "named";
    }
    // The rest once the start's window is asked for, its decider having
    // left it, so each is found where it was begun.
    function named() {
        if (Niri.spawns.length === root.before)
            return;
        Sessions.tell("say hi", root.folder, undefined);
        Sessions.tell("say hi", root.folder, "");
        Sessions.reopened({ id: "s-by-path" }, root.folder);
        Sessions.reopenedHeld({ id: "s-by-path-held", fresh: true }, root.folder);
        stage = "byPath";
    }
    // Each ask the node was put, as its words, and where the starts by
    // the machine's pi begin among what was spawned.
    property var nodeAsked: []
    property int before: 0
    function byPath() {
        const byPath = Niri.spawns.slice(root.before);
        if (byPath.length < 5)
            return;
        const bare = Quickshell.env("MACHINES_PI");
        const starts = root.nodeAsked.filter(command => command.includes("start"))
            .map(command => command.slice(command.indexOf("--") + 1));
        Expect.expect("the node is asked to begin each by the machine's pi, a word of its own",
            JSON.stringify(starts) === JSON.stringify([[bare, "--session", "s-by-path"],
                [bare, "--session-id", "s-by-path-held"]]), JSON.stringify(root.nodeAsked));
        Expect.expect("each start of a session here runs the pi the machine names, none a "
            + "bare pi",
            byPath.length === 5 && byPath.every(one => `${one} `.includes(` ${pi} `)
                && !`${one} `.includes(" pi "))
            && byPath[3].endsWith(` ${pi} --session s-by-path`)
            && byPath[4].includes(` ${pi} --session-id s-by-path-held `),
            byPath.join("\n"));
        Sessions.tell("say hi", root.folder, "another-pi");
        Sessions.machinesPi = "";
        Sessions.start("QEST-UNNAMED", root.folder);
        stage = "byName";
    }
    // Judged once the start's window is asked for, the machine's pi named
    // none until then.
    function byName() {
        const byName = Niri.spawns.slice(root.before + 5);
        if (byName.length < 2)
            return;
        Expect.expect("a start told words under a program of its own runs that, and with no "
            + "pi named a start runs pi by name",
            byName.length === 2 && byName[0].includes(" another-pi -- ")
                && !byName[0].includes(pi) && byName[1].endsWith(" pi"), byName.join("\n"));
        Sessions.machinesPi = Quickshell.env("MACHINES_PI");
        stage = "skipping";
        node.active = true;
    }

    // Once the node watches sessions and no walk is out, one more fresh
    // one is handed over, whose decider says it's opening it and then
    // waits to be let go (spawn-decide.sh).
    function skipping() {
        if (root.watch === null || Sessions.reopening !== null)
            return;
        const taken = Sessions.handedOver(JSON.stringify({ sessions: [one("s-ran", true)] }));
        Expect.expect("one more fresh one is taken", taken === "taken", taken);
        stage = "asking";
    }

    // As its decider is asked, the node tells of its pi running here.
    function asking() {
        decided.reload();
        if (!decided.text().includes("asked s-ran "))
            return;
        Watch.tell(root.watch, { changed: [root.ranHere()] });
        stage = "telling";
    }

    // Once its pi is said to run here, its decider is let go, and fails, so
    // it gives the session back to the walk to open in a window.
    function telling() {
        if (!Sessions.running.some(session => session.here
            && session.presence?.session === "s-ran"))
            return;
        release.setText("go\n");
        stage = "passing";
    }

    // The walk passes it by, since its pi runs here, and its give-back,
    // spent as the walk takes it up, outlasts its turn no more than a
    // begun one's does (1OGSE7's round on #8055). Nor does the mark the
    // give-back set, its pi having said it runs before it: left, and the
    // session ended before anything else here moved, nothing could reopen
    // it for five minutes (the rooms' round on #8055).
    function passing() {
        if (!root.ranWalked || Sessions.reopening !== null || Sessions.piRuns === null)
            return;
        // The pi this check names is no file, which the shell found as it
        // started and says, rather than each start failing unsaid.
        Expect.expect("a pi named that can't be run is found so as the shell starts",
            Sessions.piRuns === false, JSON.stringify(Sessions.piRuns));
        Expect.expect("one its pi runs is given back to the walk under a mark", root.ranHanded,
            JSON.stringify(Sessions.handedBack));
        Expect.expect("and is never begun, as its pi runs here", spawned("s-ran").length === 0,
            Niri.spawns.join("\n"));
        Expect.expect("and its give-back is spent as the walk passes it by",
            !("s-ran" in Sessions.handedBack), JSON.stringify(Sessions.handedBack));
        Expect.expect("nor is it left marked as begun, which its pi running here won't clear",
            !("s-ran" in Sessions.begunAt), JSON.stringify(Sessions.begunAt));
        console.log("a spawn kept in the background opens no window");
        Qt.exit(0);
    }

    // s-ran's record as the node tells it, its pi held in kitty 600's
    // window 9, its told moved as a new session's is, so the shell takes
    // it.
    function ranHere() {
        const terminal = { driverId: "kitty", kind: "kitty-window", hostId: "here",
            value: "9", scope: "unix:@kitty-600" };
        return { key: "session:s-ran", kind: "session", heard: Date.now(), id: "s-ran",
            state: "idle", standing: "running", here: true, machine: Sessions.machine,
            at: new Date().toISOString(), window: null, held: null,
            told: "0000000000000001",
            presence: { session: "s-ran", addresses: ["RANHER"], terminal } };
    }

    // The shell's watch of sessions, as it asked the node, so the node can
    // tell it more, saying only what differs.
    property var watch: null

    // The node's answer to one ask on `socket`: a watch of sessions is
    // kept to be told more, every watch begins with nothing, and any other
    // ask is answered as the node says hello.
    function answer(socket, line) {
        const ask = JSON.parse(line);
        const asker = { id: ask.id, socket };
        if (ask.ask === "watch" && ask.kind === "session")
            root.watch = asker;
        Watch.tell(asker, ask.ask === "watch" ? { records: [] }
            : { version: 1, domain: "node", state: "running" });
    }

    // A stand-in for the machine's node, over the daemon interface,
    // listening only from the last stage, so every stage before runs with
    // no node, as it always has; it holds no session until told one.
    SocketServer {
        id: node

        active: false
        path: `${Quickshell.env("XDG_RUNTIME_DIR")}/mycelium/harbour.sock`
        handler: Socket {
            id: asked

            parser: SplitParser {
                onRead: line => root.answer(asked, line)
            }
        }
    }

    Connections {
        target: Sessions

        function onLeftBegun(id, done) {
            root.leftBegun = root.leftBegun.concat([`${id} ${done}`]);
        }

        // The one kept out of a host is handed over again as its decider
        // gives it back, before the walk has begun it.
        function onDecidedWindow(id) {
            if (id === "s-ran") {
                root.ranGiven = true;
                root.ranHanded = "s-ran" in Sessions.handedBack;
            }
            if (id === "s-stayed" && root.handedAgain === "")
                root.handedAgain = Sessions.handedOver(JSON.stringify({ sessions: [
                    root.one("s-stayed", true)] }));
        }

        function onReopeningChanged() {
            if (root.ranGiven && Sessions.reopening !== null)
                root.ranWalked = true;
        }

        function onUnhosted(session, why) {
            root.unhosted = Object.assign({}, root.unhosted, { [session.address]: why });
            root.unhostedNames = Object.assign({}, root.unhostedNames,
                { [session.address]: session.name ?? "" });
        }
    }

    FileView {
        id: config

        path: `${Quickshell.env("HOME")}/.config/pi/agentic-harness.pi/config.json`
        blockLoading: true
    }

    FileView {
        id: decided

        path: Quickshell.env("DECIDED")
        // Every read waits, so one after a reload says what's written now.
        blockAllReads: true
    }

    // Lets s-ran's decider go once written (spawn-decide.sh).
    FileView {
        id: release

        path: `${Quickshell.env("DECIDED")}.ran`
        blockWrites: true
    }

    // Every step waits on a timer of Sessions' own or the decider, so
    // each is looked at often rather than heard.
    Timer {
        running: true
        repeat: true
        interval: 100
        onTriggered: root.check()
    }

    Timer {
        running: true
        interval: 40000
        onTriggered: Expect.fail(`still at ${root.stage}: ${Niri.spawns.join("\n")}`
            + `\ndecided:\n${decided.text()}`)
    }
}

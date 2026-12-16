// Drives the launcher's queue (modules/quickshell/launcher/Queue.qml)
// through Quickshell itself, with the machine's queue, pi's sessions, niri,
// Quests and a slice's memory stood in. Its row says how many run and wait,
// and the machine's room below; the running jobs come first, then those in
// line; each is named in words rather than a check's identifier, wears the
// stage it's at, says how long it's run against its last run or what it
// waits for, and below it its quest, kind, memory held or needed and
// marks; Return goes to its session's window, or copies its name with
// none; a step in lists its quest, session, command and the rest, the
// quest opening as Quests opens it; typing finds a job by its name or its
// quest; a job's row is made again only for a change to it, never for the
// sessions said anew, and Return still goes to its session's window as it
// is then; shut it lists no job; opened while it waits its turn to wake it
// lists none by itself and all of them for an ask; woken it lists them and
// its minute turns; and a queue that stopped saying says so. It exits 0 once every
// case holds, and otherwise 1, saying which didn't.
import qs
import Quickshell
import QtQuick
import "launcher" as Launcher
import "launcher/Catalogue.js" as Catalogue
import "launcher/Doors.js" as Doors

ShellRoot {
    id: root

    readonly property real now: Date.now()
    property bool questOpened: false

    function expect(what, holds, said) {
        if (!holds)
            throw new Error(`${what}: ${said}`);
    }

    function fail(message) {
        console.warn(`FAIL ${message}`);
        Qt.callLater(() => Qt.exit(1));
    }

    function ago(minutes) {
        return new Date(root.now - minutes * 60000 - 5000).toISOString();
    }

    // Quests' own row for the quest, whose Return the queue's reuses.
    QtObject {
        id: quests

        readonly property var settings: ({ name: "quests" })
        readonly property var all: [{
            key: "quest:QEST-1",
            name: "Make Tea",
            verb: "open",
            run: () => {
                root.questOpened = true;
            }
        }]
    }

    QtObject {
        id: theLauncher

        property bool open: true
        property var sources: [quests]
    }

    Launcher.Queue {
        id: queue

        launcher: theLauncher
        settings: ({ name: "jobs" })
        cgroups: Quickshell.env("CGROUPS")
    }

    // Nothing here waits forever: a case that never comes fails, by name.
    Timer {
        running: true
        interval: 30000
        onTriggered: root.fail("never came: the cases")
    }

    function names(rows) {
        return rows.map(row => row.name).join(", ");
    }

    Component.onCompleted: {
        Jobs.said = {
            v: 1,
            machine: { availableGib: 3, pressure: { cpu: 12.5 } },
            wasted: { today: 4 },
            jobs: [
                { id: "w2", kind: "vm-test", state: "waiting", place: 2, owner: { session: "gone" },
                    since: ago(1), what: "nix build .#checks.x86_64-linux.vm-desktop-launcher-answers",
                    name: "vm-desktop-launcher-answers" },
                { id: "r1", kind: "build", class: "bulk", state: "running", owner: { session: "s1" },
                    since: ago(21), lastRanS: 1500, memoryGib: 6, slice: "/work.scope",
                    quest: "QEST-1", capped: true, what: "nix build .#lighthouse", name: "lighthouse" },
                { id: "w1", kind: "vm-test", state: "waiting", place: 1, owner: { session: "s1" },
                    since: ago(2), memoryGib: 6, waitingOn: "memory", quest: "QEST-1", first: true,
                    what: "nix build .#checks.x86_64-linux.vm-zathura-opens-a-pdf",
                    name: "vm-zathura-opens-a-pdf" },
                { id: "r2", kind: "vm-check", state: "running", owner: { session: "gone" },
                    since: ago(30), lastRanS: 1500, what: "changed-checks",
                    name: "a-theme-changes-everything and 57 more" },
                { id: "r3", kind: "build", state: "running", owner: { session: "gone" },
                    since: ago(6), what: "changed-checks --no-vm", name: "x86_64-linux" },
                { id: "w3", kind: "vm-test", state: "waiting", place: 3, owner: { session: "gone" },
                    since: ago(1), waitingOn: "behind", what: "nix build .#checks.x86_64-linux.vm-x" },
                { id: "w4", kind: "benchmark", state: "waiting", place: 4, owner: { session: "gone" },
                    since: ago(1), waitingOn: "vms", what: "bench", name: "changed-checks" }
            ]
        };
        // As the minute turns over, once the queue's written.
        queue.tick();
        Qt.callLater(root.cases);
    }

    function cases() {
        try {
            expect("its row says how many run and wait", queue.counted() === "3 running, 4 waiting",
                queue.counted());
            expect("and below it, the machine's room",
                queue.noted() === "3 GiB to spare \u00b7 the processors 13% held up"
                + " \u00b7 4 min waited with room today", queue.noted());

            const all = queue.everything();
            expect("running first, then in line, each named in words",
                names(all) === "Lighthouse, A Theme Changes Everything, Checks, Zathura Opens a PDF,"
                + " Desktop Launcher Answers, VM Test, Changed Checks", names(all));
            const [house, theme, checks, zathura, answers, unnamed, bench] = all;

            expect("a running job wears the active stage", house.glyph === Theme.glyph.active,
                house.glyph);
            expect("a waiting one wears queued", zathura.glyph === Theme.glyph.queued, zathura.glyph);
            expect("how long it's run against its last run", house.side === "21 of 25 min", house.side);
            expect("past its last run, by how much", theme.side === "5 min over", theme.side);
            expect("with no run before, for how long", checks.side === "for 6 min", checks.side);
            expect("what a waiting one waits for", zathura.side === "waits for memory", zathura.side);
            expect("behind a VM test", unnamed.side === "behind a VM test", unnamed.side);
            expect("for a VM", bench.side === "waits for a VM", bench.side);
            expect("its place, waiting only its turn", answers.side === "2nd in line", answers.side);

            expect("below a running one: its quest, kind, memory held and marks",
                house.note === "Make Tea \u00b7 build \u00b7 holds 5.8 GiB \u00b7 capped", house.note);
            expect("below a waiting one: what it needs, and put first",
                zathura.note === "Make Tea \u00b7 VM test \u00b7 needs 6 GiB \u00b7 put first",
                zathura.note);
            expect("how many more a list runs with",
                theme.note === "and 57 more \u00b7 VM check", theme.note);

            expect("Return goes to its session's window", house.verb === "go to", house.verb);
            house.run();
            expect("that window", JSON.stringify(Niri.acted) === "{\"FocusWindow\":{\"id\":7}}",
                JSON.stringify(Niri.acted));
            expect("with no window, Return copies its name", answers.verb === "copy", answers.verb);

            const parts = house.verbs();
            expect("a step in says what the queue knows of it",
                names(parts) === "Hypha, Session, Command, Class, Needs, Memory, Since, Last Run",
                names(parts));
            // The doors into Agents, stood in, naming the cell a row would open
            // and placing it by the doors' own rule and the verb it's told.
            const cell = (acts, address, _name, verb) =>
                Doors.withAct(acts, { name: `Its Cell ${address}` }, verb);
            theLauncher.sources = [quests, { settings: { name: "doors" }, withCell: cell }];
            expect("in a launcher that holds the doors, its cell is ahead of all but the Session "
                + "row the launcher leads its step with, as what Return does",
                names(house.verbs()).startsWith("Its Cell QUEUE1, Hypha, Session, Command, "),
                names(house.verbs()));
            const stepped = names(Catalogue.leading(house, house.verbs(), ""));
            expect("and second in the step once the launcher leads it with that row",
                stepped.startsWith("Session, Its Cell QUEUE1, Hypha, Command, "), stepped);
            // A running job's quest most often has its session up, and Quests
            // then says "go to" of its row, the verb the Session row says
            // too: the step leads with the first of them, and the cell is
            // still second.
            quests.all[0].verb = "go to";
            const up = names(Catalogue.leading(house, house.verbs(), ""));
            expect("and second where its quest's row goes to a session too",
                up.startsWith("Hypha, Its Cell QUEUE1, Session, Command, "), up);
            quests.all[0].verb = "open";
            theLauncher.sources = [quests];
            expect("its quest by its title", parts[0].side === "Make Tea", parts[0].side);
            parts[0].run();
            expect("opened as Quests opens it", root.questOpened, "not opened");
            expect("its session by its address", parts[1].side === "QUEUE1", parts[1].side);
            expect("the command, copied", parts[2].side === "nix build .#lighthouse"
                && parts[2].verb === "copy", `${parts[2].side} ${parts[2].verb}`);
            expect("what it needs and holds", parts[4].side === "6 GiB" && parts[5].side === "5.8 GiB",
                `${parts[4].side} ${parts[5].side}`);
            expect("its last run", parts[7].side === "25 min", parts[7].side);
            expect("a waiting one holds nothing yet",
                !names(zathura.verbs()).includes("Memory"), names(zathura.verbs()));

            const found = queue.search("zathura").rows;
            expect("found by its name", found.length === 1 && found[0] === zathura, names(found));
            const byQuest = queue.search("make tea").rows;
            expect("found by its quest", names(byQuest) === "Lighthouse, Zathura Opens a PDF",
                names(byQuest));

            // The sessions are said anew at each step and focus move, and
            // the queue each time it's written: a row is made again only
            // for a job they changed, as remaking all of them made 150 to
            // 204 rows an opening on Joel's shell (2026-11-09).
            const madeBefore = queue.tally.rows;
            Sessions.running = [{ presence: { session: "s1" }, window: { id: 9 },
                address: "QUEUE1" }];
            const moved = queue.everything();
            expect("the sessions said anew make no job's row again",
                moved.every((row, at) => row === all[at]) && queue.tally.rows === madeBefore,
                JSON.stringify([moved.map((row, at) => row === all[at]),
                    queue.tally.rows - madeBefore]));
            moved[0].run();
            expect("and Return goes to its session's window as it is now",
                JSON.stringify(Niri.acted) === "{\"FocusWindow\":{\"id\":9}}",
                JSON.stringify(Niri.acted));
            expect("its session's step too", moved[0].verbs()[1].side === "QUEUE1",
                moved[0].verbs()[1].side);
            const written = JSON.parse(JSON.stringify(Jobs.said));
            written.jobs.find(job => job.id === "w3").waitingOn = "memory";
            Jobs.said = written;
            const rewritten = queue.everything();
            expect("the queue written again makes again only the job it changed",
                rewritten.every((row, at) => (row === all[at]) === (at !== 5))
                    && rewritten[5].side === "waits for memory",
                JSON.stringify(rewritten.map((row, at) => [row.side, row === all[at]])));
            Sessions.running = [];
            Niri.acted = null;
            moved[0].run();
            expect("its session gone, a row kept from before goes to no window",
                Niri.acted === null, JSON.stringify(Niri.acted));
            expect("and the job's row is made again", queue.everything()[0] !== moved[0], "");

            // It follows the launcher's open as it wakes (Provider.qml's
            // followsOpen), in the order a kept opening runs: listed on
            // the launcher's own open, every job was read in the turn that
            // opening's list waits on.
            const awake = queue.everything();
            theLauncher.open = false;
            const madeShut = queue.tally.rows;
            const shut = JSON.parse(JSON.stringify(Jobs.said));
            shut.jobs.find(job => job.id === "w3").waitingOn = "vms";
            Jobs.said = shut;
            expect("shut, it lists no job and the queue written again makes no row",
                queue.all.length === 0 && queue.everything().length === 0
                    && queue.tally.rows === madeShut,
                JSON.stringify([names(queue.everything()), queue.tally.rows - madeShut]));
            queue.followsOpen = false;
            const stamped = queue.minute;
            theLauncher.open = true;
            expect("opened while it waits its turn to wake, it lists none by itself",
                queue.all.length === 0 && queue.tally.rows === madeShut
                    && queue.minute === stamped,
                JSON.stringify([names(queue.all), queue.tally.rows - madeShut,
                    queue.minute - stamped]));
            // Agents' place asks its parts as its chord fills it in, before
            // any slice: read as none, its row said the queue held none.
            const asked = queue.everything();
            expect("asked then, it lists them for the ask, making only the job written",
                names(asked) === names(awake) && asked[5]?.side === "waits for a VM"
                    && queue.tally.rows === madeShut + 1,
                JSON.stringify([names(asked), asked[5]?.side, queue.tally.rows - madeShut]));
            queue.minute = 0;
            queue.followsOpen = true;
            const woken = queue.all;
            expect("woken, it lists them, a waiting job's row the one made for the ask",
                woken.length === asked.length
                    && woken.slice(3).every((row, at) => row === asked[at + 3]),
                JSON.stringify(woken.map((row, at) => row === asked[at])));
            expect("and its minute turns as it follows", queue.minute > 0, queue.minute);

            Jobs.said = null;
            // In the words every place's own row says it (VKCF3Z, 2026-11-10).
            expect("a queue that stopped saying says so",
                queue.counted() === "not answering", queue.counted());
        } catch (error) {
            root.fail(error.message);
            return;
        }
        console.log("the queue says what each job is");
        Qt.callLater(() => Qt.exit(0));
    }
}

pragma ComponentBehavior: Bound
// Drives Reopen Them All over sessions pi's host runs
// (modules/quickshell/Sessions.qml), with the machine's node and niri stood
// in, and the windows daemon told as its watch is. Their host brought each
// conversation back as the machine started, so only a viewer is opened,
// never a pi: one the host serves opens quietly where the last boot kept
// it, on the screen's empty workspace, and holds there; one no host serves
// yet has its place kept, for its viewer to open once one does, unless its
// restore entry says the words its viewer runs, when that viewer opens at
// once to wait there for its host, once however often he asks, a place
// kept for it before let go only once its window comes; one the boot kept
// no place of opens none. One bound for the workspace Joel is on waits
// until he leaves it, then opens there, by those words while its host is
// still away. One whose viewer was asked for moments ago and hasn't come
// is asked for no second time, the walk going on, and its place, kept
// with words, stays kept; one kept with words whose viewer is open opens
// no second. Asked to reopen as a plain pi
// one its host's own list names, it begins none; one whose hosted presence
// outlived its host's list is begun; and one parked in its holder here is
// woken, told to carry on, its place kept for its window to open there as it
// wakes. One whose folder is gone starts its quest afresh, under an id of its
// own, in the folder the harness's quest index says a new one starts in. A
// viewer or plain pi goes back where the boot kept it, ahead of its
// orchestrator's workspace; a plain pi kept nowhere comes back held, with no
// window, its folder gone or not, the walk going on at its pace; and with
// no boot's places known, one kept nowhere opens in a window. One kept on a
// workspace named for its orchestrator goes back to the one named so now,
// whatever its number, and one whose name no workspace has names the empty
// one it opens on. One kept as unplaced waits for Joel to leave, and once
// all is settled, nothing has moved the named one's window or workspace.
// Last, a plain pi begun again goes through the node: left to the hold
// that resumes it, asked of the node, or begun by a holder of its own
// where the node begins none, and joined where it runs held in no window.
// Then his press where an Ostiole is installed: it opens no window on any
// it reaches, whichever way each comes back, and one ostiole for them all.
// It exits 0 once that holds, and otherwise 1, saying what didn't. Long
// because its
// stages run in turn on one walk, one stand-in niri and node, and one
// windows daemon, each stage's workspaces and windows the next one's
// ground, so a split would build that world again for each half.
import qs
import Quickshell
import Quickshell.Io
import QtQuick
import "Expect.js" as Expect
import "Watch.js" as Watch

ShellRoot {
    id: root

    property string stage: "listed"
    // When the case began, so its end says how long it ran, which the
    // check's timeout is set by.
    readonly property real begunAt: Date.now()

    function find(address) {
        return Sessions.running.find(session => session.address === address);
    }

    // The node's words to view one, as it gives them for a hosted session.
    function viewing(id) {
        return ["mycelium", "--realm", "harbour", "attach", "--host", "harbour-background",
            "--session", id];
    }
    // The words a hosted session's restore entry says its viewer runs, the
    // harness's join, which looks again until the host its roster names
    // shows the conversation.
    function waitingView(id) {
        return ["node", "/lasting/scripts/host-join.ts", "--view", "--session", id, "--",
            "pi", "--session", id];
    }
    // What titles a viewer's window before its words run, as niri's
    // stand-in records a spawn.
    readonly property string titling: 'sh -c printf "\\033]2;%s\\007" "$0"; exec "$@"'

    // A session pi's host runs here, as the node tells of it, its owner the
    // host's process, whose own list the state script lays out naming
    // s-viewed alone.
    function hosted(id, address) {
        return { key: `session:${id}`, kind: "session", heard: Date.now(), id,
            state: "idle", standing: "running", here: true, machine: Sessions.machine,
            at: new Date().toISOString(), window: null, held: null, attach: viewing(id),
            presence: { session: id, addresses: [address],
                owner: { pid: 4100, startedAt: 17, bootId: "b1", startTicks: 7,
                    session: id, host: "harbour-background" },
                hosted: { host: "harbour-background", conversation: id } } };
    }
    // A session parked in its holder here, its window closed as it slept.
    function napping(id, address) {
        return { key: `session:${id}`, kind: "session", heard: Date.now(), id,
            state: "ended", standing: "parked", here: true, machine: Sessions.machine,
            at: new Date().toISOString(), window: null, held: "hold-n", attach: null,
            presence: { session: id, addresses: [address], state: "parked" } };
    }

    // Where the last boot kept each window, by session id, on the monitor.
    function kept(places) {
        return id => places[id] ?? null;
    }
    function keptOn(workspace) {
        return { screen: "HP Z27k", output: "DP-4", workspace, column: 1, tile: 1 };
    }

    function viewerSpawns(id) {
        return Niri.spawns.filter(command => command.includes(`/pi-sessions/kitty.sock pi-hosted.${id} `));
    }
    function opensOn(id) {
        return Niri.acts.filter(act => act.OpenNextWindowOn?.app_id === `pi-hosted.${id}`)
            .map(act => act.OpenNextWindowOn);
    }

    // The pid that drew a window: a viewer's, the one sessions' kitty's, as
    // the check writes it beside its socket, so each is judged by it as on
    // Joel's desktop; any other window, its own.
    function drawnBy(id, opened) {
        return String(opened).startsWith("pi-hosted.") ? 4242 : id * 10;
    }
    function windowRecord(id, opened, workspace) {
        return { key: `window:${id}`, id, pid: drawnBy(id, opened), opened, workspace, column: null,
            down: null, order: 0 };
    }
    function windowsTell(said) {
        Sessions.windowsFrom.said(JSON.stringify(Object.assign({ id: "all" }, said)));
    }
    // niri's workspaces with Joel on `focused`.
    function joelOn(focused) {
        const now = {};
        for (const one of Object.values(Niri.workspaces))
            now[one.id] = Object.assign({}, one, { is_focused: one.id === focused });
        Niri.workspaces = now;
        Niri.revision += 1;
    }

    Component.onCompleted: {
        root.realAsks = Sessions.asksNode;
        Sessions.asksNode = root.node;
        // Each look of the ask's patience is made by hand below, so its
        // own clock is put out of every case's reach, once read, and so
        // are the pace the holds are listed again at, the ticker a late
        // start's wait is counted by and the look for one begun that
        // ended unseen.
        root.paced = Sessions.relistTimer.interval === Sessions.reopenPace
            && Sessions.askTimer.interval === Sessions.askSpan
            && Sessions.lateTimer.interval === Sessions.reopenPace
            && Sessions.lateTimer.repeat
            && Sessions.endsTimer.interval === Sessions.endsPace && Sessions.endsTimer.repeat;
        Sessions.askTimer.interval = 3600000;
        Sessions.relistTimer.interval = 3600000;
        Sessions.lateTimer.interval = 3600000;
        Sessions.endsTimer.interval = 3600000;
        windowsTell({ records: [windowRecord(90, "firefox", 40)] });
    }

    function never(one, cwd) {
        Expect.fail(`${one.id} was looked for in ${cwd}, as a pi to start`);
    }

    function check() {
        try {
            if (stage === "listed")
                listed();
            else if (stage === "opening")
                opening();
            else if (stage === "walked")
                walked();
            else if (stage === "unlisting")
                unlisting();
            else if (stage === "unlisted")
                unlisted();
            else if (stage === "relisted")
                relisted();
            else if (stage === "joel")
                joel();
            else if (stage === "waiting")
                waiting();
            else if (stage === "left")
                left();
            else if (stage === "present")
                present();
            else if (stage === "back")
                back();
            else if (stage === "told")
                told();
            else if (stage === "asked")
                asked();
            else if (stage === "adrift")
                adrift();
            else if (stage === "unserved")
                unserved();
            else if (stage === "settled")
                settled();
            else if (stage === "refused")
                refused();
            else if (stage === "rested")
                rested();
            else if (stage === "again")
                again();
            else if (stage === "leaves")
                leaves();
            else if (stage === "asking")
                asking();
            else if (stage === "raised")
                raised();
            else if (stage === "guarded")
                guarded();
            else if (stage === "chief")
                chief();
            else if (stage === "led")
                led();
            else if (stage === "unarranged")
                unarranged();
            else if (stage === "naming")
                naming();
            else if (stage === "named")
                named();
            else if (stage === "cornered")
                cornered();
            else if (stage === "leaving")
                leaving();
            else if (stage === "quiet")
                quiet();
            else if (stage === "through")
                through();
            else if (stage === "joining")
                joining();
            else if (stage === "joined")
                joined();
            else if (stage === "ordered")
                ordered();
            else if (stage === "homed")
                homed();
            else if (stage === "tardy")
                tardy();
            else if (stage === "pressed")
                pressed();
            else if (stage === "ostioled")
                ostioled();
            else if (stage === "renamed")
                renamed();
        } catch (error) {
            Expect.fail(error.message);
        }
    }

    // The session its host serves is listed with the words to view it,
    // and the last boot's three are reopened.
    function listed() {
        const viewed = find("VIEWED");
        if (!viewed)
            return;
        Expect.expect("one hosted here keeps the node's words to view it",
            JSON.stringify(viewed.attach) === JSON.stringify(viewing("s-viewed")),
            JSON.stringify(viewed));
        stage = "opening";
        Sessions.reopenAll([{ id: "s-viewed", cwd: "/tmp", hosted: true },
            { id: "s-unserved", cwd: "/tmp", hosted: true },
            { id: "s-placeless", cwd: "/tmp", hosted: true }], root.never,
            kept({ "s-viewed": keptOn(2), "s-unserved": keptOn(3) }), "");
    }

    // Its viewer opens alone, held, quietly on the monitor's empty
    // workspace, where its kept workspace isn't yet; then niri opens it.
    function opening() {
        const spawned = viewerSpawns("s-viewed");
        if (spawned.length === 0)
            return;
        Expect.expect("its viewer opens by the node's words, held, titled, without the focus",
            spawned[0].startsWith("env -u XDG_ACTIVATION_TOKEN -u DESKTOP_STARTUP_ID ")
            && spawned[0].includes("/pi-sessions/kitty.sock pi-hosted.s-viewed ")
            && spawned[0].includes("mycelium --realm harbour holds add -- "
                + `${titling} \u03c0 - VIEWED ` + viewing("s-viewed").join(" ")), spawned[0]);
        Expect.expect("niri is told where it opens: the monitor's empty workspace",
            JSON.stringify(opensOn("s-viewed")) === JSON.stringify([{
                app_id: "pi-hosted.s-viewed", reference: { Id: 41 }, column: 1 }]),
            JSON.stringify(Niri.acts));
        Expect.expect("the sessions' kitty's pid is known, so its viewers are judged by it",
            Sessions.sessionsKittyPid === "4242", Sessions.sessionsKittyPid);
        const window = { id: 50, pid: 4242, workspace_id: 41, session: true,
            opened: "pi-hosted.s-viewed", layout: { pos_in_scrolling_layout: [1, 1] } };
        Niri.windows = Object.assign({}, Niri.windows, { "50": window });
        Niri.workspaces = Object.assign({}, Niri.workspaces, {
            "41": Object.assign({}, Niri.workspaces["41"], { active_window_id: 50 }),
            "42": { id: 42, idx: 3, output: "DP-4", is_focused: false, active_window_id: null }
        });
        Niri.revision += 1;
        windowsTell({ changed: [windowRecord(50, "pi-hosted.s-viewed", 41)] });
        stage = "walked";
        Niri.windowOpenedOrChanged(window);
    }

    // The walk goes on past it: the one no host serves has its place kept,
    // the one kept nowhere opens nothing, and no pi is started for any.
    function walked() {
        const unserved = Sessions.keptPlaces["s-unserved"];
        if (!unserved || (Sessions.reopening?.queue.length ?? 0) > 0)
            return;
        Expect.expect("one no host serves yet has its place kept, on the next empty workspace",
            unserved.workspace === 42 && unserved.column === 1, JSON.stringify(unserved));
        Expect.expect("one kept nowhere opens nothing and keeps nothing",
            viewerSpawns("s-placeless").length === 0
            && Sessions.keptPlaces["s-placeless"] === undefined,
            JSON.stringify(Sessions.keptPlaces));
        Expect.expect("no pi started, one viewer opened", viewerSpawns("s-viewed").length === 1
            && !Niri.spawns.some(command => / pi( |$)/.test(command)
                || command.includes("s-unserved")), Niri.spawns.join("\n"));
        Expect.expect("its viewer holds where it opened, and nothing took the focus",
            !Niri.acts.some(act => act.MoveWindowToWorkspace || act.MoveColumnToIndex
                || act.FocusWindow || act.FocusWorkspace || act.FocusMonitor
                || act.FocusColumnLast), JSON.stringify(Niri.acts));
        // Its viewer the windows daemon's index still names, which niri no
        // longer lists, as in a gap of the daemon's, is no viewer open
        // (listedNow), so a walk asked again, once this one is done, opens
        // it rather than taking it as open.
        stage = "unlisting";
    }

    function unlisting() {
        if (Sessions.reopening !== null)
            return;
        const listing = Object.assign({}, Niri.windows);
        delete listing["50"];
        Niri.windows = listing;
        Niri.revision += 1;
        stage = "unlisted";
        Sessions.reopenAll([{ id: "s-viewed", cwd: "/tmp", hosted: true }], root.never,
            kept({ "s-viewed": keptOn(2) }), "");
    }

    // Its viewer asked for, the walk waits for its window; taken as open,
    // it ends with none asked. The walk begins only once the screens are
    // looked at, which niri answers late (lookAtScreens), so it's waited
    // on while they're asked of too.
    function unlisted() {
        if (viewerSpawns("s-viewed").length < 2
            && (Sessions.reopening !== null || Sessions.screensWaiting.length > 0))
            return;
        Expect.expect("a viewer niri no longer lists, the index still naming it, opens again",
            viewerSpawns("s-viewed").length === 2, Niri.spawns.join("\n"));
        // It comes back as niri lists it, so it's coming no more.
        const window = { id: 50, pid: 4242, workspace_id: 41, session: true,
            opened: "pi-hosted.s-viewed", layout: { pos_in_scrolling_layout: [1, 1] } };
        Niri.windows = Object.assign({}, Niri.windows, { "50": window });
        Niri.revision += 1;
        Niri.windowOpenedOrChanged(window);
        stage = "relisted";
    }

    function relisted() {
        if (Sessions.reopening !== null)
            return;
        // Joel goes to the empty workspace, and another host serves one,
        // told with a new digest, since the launcher is shut.
        joelOn(42);
        stage = "joel";
        Watch.tell(root.watch, { changed: [Object.assign(hosted("s-second", "SECOND"),
            { told: "0000000000000001" })] });
    }

    function joel() {
        if (!find("SECOND"))
            return;
        stage = "waiting";
        Sessions.reopenAll([{ id: "s-second", cwd: "/tmp", hosted: true }], root.never,
            kept({ "s-second": keptOn(5) }), "");
    }

    // Bound for the workspace Joel is on, it waits, kept, until he leaves.
    function waiting() {
        const second = Sessions.keptPlaces["s-second"];
        if (!second)
            return;
        Expect.expect("one bound for Joel's workspace is kept there", second.workspace === 42,
            JSON.stringify(second));
        Expect.expect("and opens nothing while he's there", viewerSpawns("s-second").length === 0,
            Niri.spawns.join("\n"));
        // He leaves it for another at the machine, not going away, which
        // is what opens it: kept for him to go away, it would open hours
        // later, on a workspace he moved on from.
        Away.now = false;
        stage = "left";
        joelOn(40);
    }

    function left() {
        if (viewerSpawns("s-second").length === 0)
            return;
        Expect.expect("once he leaves, it opens where it was kept",
            JSON.stringify(opensOn("s-second")) === JSON.stringify([{
                app_id: "pi-hosted.s-second", reference: { Id: 42 }, column: 1 }]),
            JSON.stringify(Niri.acts));
        Expect.expect("and is kept no more", Sessions.keptPlaces["s-second"] === undefined,
            JSON.stringify(Sessions.keptPlaces));
        // Joel comes back to the machine with three places kept on a
        // workspace he isn't on: one now, one by a shell before this one,
        // as a switch's restart finds, and one now for a session parked in
        // its host. Then the host serves all three.
        Away.now = false;
        const place = at => ({ workspace: 41, column: 2, at });
        Sessions.keepPlaces(Object.assign({}, Sessions.keptPlaces, {
            "s-third": place(Date.now()), "s-old": place(Sessions.startedAt - 1),
            "s-parked": place(Date.now()) }));
        const parked = hosted("s-parked", "PARKED");
        parked.presence.parked = { since: new Date().toISOString() };
        stage = "present";
        Watch.tell(root.watch, { changed: [
            Object.assign(hosted("s-third", "THIRD"), { told: "0000000000000002" }),
            Object.assign(hosted("s-old", "OLD"), { told: "0000000000000003" }),
            Object.assign(parked, { told: "0000000000000004" })] });
    }

    // While Joel is at the machine none opens by itself (OSPHT4
    // [0762284c], 13:41:38 on 11 November): each is still kept.
    function present() {
        if (!find("THIRD") || !find("OLD") || !find("PARKED"))
            return;
        Expect.expect("with Joel there, none opens", ["s-third", "s-old", "s-parked"]
            .every(id => viewerSpawns(id).length === 0
                && Sessions.keptPlaces[id] !== undefined),
            `${Niri.spawns.join("\n")} ${JSON.stringify(Sessions.keptPlaces)}`);
        stage = "back";
        Away.now = true;
    }

    // Once he's away, the one kept this shell opens where it was kept; the
    // one kept before it and the parked one, which viewing would wake, wait.
    function back() {
        if (viewerSpawns("s-third").length === 0)
            return;
        Expect.expect("it opens where it was kept",
            opensOn("s-third").some(one => one.reference.Id === 41 && one.column === 2),
            JSON.stringify(Niri.acts));
        Expect.expect("the one kept before this shell and the parked one still wait",
            ["s-old", "s-parked"].every(id => viewerSpawns(id).length === 0
                && Sessions.keptPlaces[id] !== undefined),
            `${Niri.spawns.join("\n")} ${JSON.stringify(Sessions.keptPlaces)}`);
        // The node tells of one whose hosted presence its host no longer
        // lists, as XUBK2E's after the drill of 15 November (OSPHT4
        // [58d7fa8e]), and one parked in its holder, as 2RCBOJ was.
        stage = "told";
        Watch.tell(root.watch, { changed: [
            Object.assign(hosted("s-stale", "STALE"), { told: "0000000000000005" }),
            Object.assign(napping("s-napped", "NAPPED"), { told: "0000000000000006" })] });
    }

    // Each is asked to reopen as a plain pi, as Reopen Them All asks the last
    // boot's, telling each to carry on; with them, one carried here from
    // another machine, which no boot here kept, and two the boot kept as
    // unplaced, a window it couldn't place, one plain and one hosted.
    function told() {
        if (!find("STALE") || !Sessions.parkedAs("NAPPED"))
            return;
        stage = "asked";
        // NAPLED's workspace, with a window of its own, is there to be
        // sent to, so a walk that sent a sleeper it leads there, or named
        // one for it, is caught. The walk only steers a sleeper, so this
        // guards a change rather than pinning what decides where it wakes.
        Niri.workspaces = Object.assign({}, Niri.workspaces, { "46": { id: 46, idx: 1,
            name: "NAPLED", output: "eDP-1", is_focused: false, active_window_id: 86 } });
        Niri.windows = Object.assign({}, Niri.windows, { "86": { id: 86, pid: 860,
            workspace_id: 46, opened: "foot", layout: { pos_in_scrolling_layout: [1, 1] } } });
        Niri.revision += 1;
        Sessions.reopenAll([{ id: "s-viewed", cwd: "/tmp", way: "boot" },
            { id: "s-stale", cwd: "/tmp", way: "boot" },
            { id: "s-napped", cwd: "/tmp", way: "boot", orchestratedBy: "NAPLED" },
            { id: "s-carried", cwd: "/tmp", way: "carried" },
            { id: "s-drifted", cwd: "/tmp", way: "boot" }, waitingEntry("s-floated")],
            (one, cwd) => Expect.fail(`${one.id}'s ${cwd} gone`),
            kept({ "s-napped": keptOn(2), "s-drifted": { unplaced: true },
                "s-floated": { unplaced: true } }), Sessions.carryOn);
    }
    // The windows niri opens for those the walk waits on, beside Joel.
    readonly property var openedFor: ({ "s-carried": 59, "s-drifted": 68, "s-floated": 69 })

    // The id as a whole word, since a viewer's words end in its own pi's,
    // and s-led-viewer's would be read as s-led's.
    function piFor(id) {
        return Niri.spawns.filter(command => `${command} `.includes(` pi --session ${id} `));
    }
    function asked() {
        // niri opens the one carried here as its kitty does, beside Joel,
        // since no place was kept for it, so the walk goes on without
        // waiting out its patience, and once the rest are back it is done,
        // with no window it gave up on left to come.
        const carried = Sessions.reopening?.waiting;
        const opens = root.openedFor[carried?.id] ?? 0;
        if (opens > 0 && carried.classed && carried.opened === null) {
            const window = { id: opens, pid: drawnBy(opens, carried.classed), workspace_id: 40,
                session: true,
                opened: carried.classed, layout: { pos_in_scrolling_layout: [1, 1] } };
            Niri.windows = Object.assign({}, Niri.windows, { [opens]: window });
            Niri.revision += 1;
            Niri.windowOpenedOrChanged(window);
        }
        const napped = steers.filter(one => one.address === "NAPPED");
        const woken = napped[0];
        const floated = viewerSpawns("s-floated").length > 0
            || Sessions.keptPlaces["s-floated"] !== undefined;
        if (piFor("s-stale").length === 0 || piFor("s-carried").length === 0 || !woken
            || piFor("s-drifted").length === 0 || (!floated && Sessions.reopening !== null))
            return;
        // Kept as unplaced, floating or drawn beside another in its kitty,
        // it had a window, so it comes back in one, going home, never held
        // as one kept nowhere; a hosted one's viewer opens, or waits for
        // Joel to leave, rather than none.
        Expect.expect("one kept as unplaced comes back in a window, not held",
            piFor("s-drifted").length === 1
            && piFor("s-drifted")[0].includes("/pi-sessions/kitty.sock")
            && !piFor("s-drifted")[0].includes("holds add --detached"),
            Niri.spawns.join("\n"));
        Expect.expect("a hosted one kept as unplaced has its viewer asked for",
            viewerSpawns("s-floated").length === 1
            || Sessions.keptPlaces["s-floated"] !== undefined,
            `${Niri.spawns.join("\n")}\n${JSON.stringify(Sessions.keptPlaces)}`);
        Expect.expect("one its host lists is begun no more", piFor("s-viewed").length === 0,
            Niri.spawns.join("\n"));
        // Told as the machine's word, not his: laid as his, the line was kept
        // among his own and listed as an ask of his (J7XHQN, 2026-12-11).
        // And as no talk: an id would open one at the node, listed as what he said.
        Expect.expect("one parked is woken, told once to carry on as the machine's word, with no "
            + "header of its own and as no talk, never begun",
            napped.length === 1 && woken.steer.text === Sessions.carryOnSteered
            && JSON.stringify(Object.keys(woken.steer).sort()) === '["at","from","text"]'
            && woken.steer.from === "machine" && !woken.steer.text.startsWith("[")
            && woken.steer.text.endsWith(Sessions.carryOn.split("] ")[1])
            && piFor("s-napped").length === 0,
            JSON.stringify(napped));
        Expect.expect("and the shell's own carry-on is no going there of Joel's",
            !root.visits.includes("NAPPED"), root.visits.join(" "));
        const place = Sessions.keptPlaces["s-napped"];
        Expect.expect("its place kept for its window as it wakes", place?.slept === true
            && place?.asleep === true && typeof place?.workspace === "number",
            JSON.stringify(Sessions.keptPlaces));
        // Led by an orchestrator, its place is kept off its orchestrator's
        // workspace, and the walk names none for it, as Reopen Them All
        // puts back the rest of what it kept. It never wakes in this walk,
        // so where its viewer opens is the sleepers' cases' to say.
        Expect.expect("one led keeps no place on its orchestrator's workspace, naming none",
            !Niri.acts.some(act => act.SetWorkspaceName?.name === "NAPLED")
            && place?.workspace !== 46 && Niri.workspaces[place?.workspace]?.name !== "NAPLED",
            `${JSON.stringify(place)} ${JSON.stringify(Niri.acts)}`);
        const unled = Object.assign({}, Niri.workspaces);
        delete unled["46"];
        Niri.workspaces = unled;
        const unfooted = Object.assign({}, Niri.windows);
        delete unfooted["86"];
        Niri.windows = unfooted;
        Niri.revision += 1;
        // Kept nowhere as the boot ended, it had no window, so it comes back
        // held without one, and the walk goes on without waiting for one.
        // Its folder and its carry-on go as the shell's own `$1` and `$0`,
        // after its words, so neither is read as the shell's.
        const held = piFor("s-stale")[0] ?? "";
        Expect.expect("one kept nowhere comes back held, with no window",
            piFor("s-stale").length === 1
            && held.includes("holds add --detached --folder \"$1\" -- pi --session s-stale")
            && (held.endsWith(` -- "$0" ${Sessions.carryOn} /tmp`)
                || held.endsWith(" pi --session s-stale zsh /tmp"))
            && !held.includes("/pi-sessions/kitty.sock"),
            Niri.spawns.join("\n"));
        Expect.expect("one carried here, though kept nowhere, still opens in a window",
            piFor("s-carried").length === 1
            && piFor("s-carried")[0].includes("/pi-sessions/kitty.sock")
            && !piFor("s-carried")[0].includes("holds add --detached"),
            Niri.spawns.join("\n"));
        stage = "adrift";
        Sessions.reopenAll([{ id: "s-adrift", cwd: "/given-back", quest: "QEST-ADRIFT" }],
            (one, cwd) => Expect.fail(`${one.id}'s ${cwd} gone, and nothing started afresh`),
            kept({ "s-adrift": keptOn(2) }), Sessions.carryOn);
    }

    // Its folder given back, its quest starts afresh where the harness says,
    // under an id of its own, since pi resumes a session only in its own
    // folder; the one it stands in for is never begun.
    function adrift() {
        const started = Niri.spawns.filter(command =>
            command.includes(" env QUEST_WORKFLOW_AUTOLOAD_ID=QEST-ADRIFT "));
        if (started.length === 0)
            return;
        const start = `${Quickshell.env("XDG_STATE_HOME")}/trees/keel`;
        Expect.expect("its quest started afresh in its start, under an id of its own",
            started.length === 1 && started[0].includes(`--directory ${start} env `)
            && /pi --session-id [0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab]/u.test(started[0])
            && !Niri.spawns.some(command => command.includes("s-adrift")), Niri.spawns.join("\n"));
        // niri opens it, so the walk goes on without waiting it out.
        const classed = Sessions.reopening?.waiting?.classed ?? "";
        if (classed !== "") {
            // Kept on a workspace of its own, it leaves the next its place.
            const window = { id: 60, pid: drawnBy(60, classed), workspace_id: 41, session: true,
                opened: classed, layout: { pos_in_scrolling_layout: [1, 1] } };
            Niri.windows = Object.assign({}, Niri.windows, { "60": window });
            Niri.revision += 1;
            Niri.windowOpenedOrChanged(window);
        }
        // After a crash its host is still coming back, so it serves nothing
        // yet, but the restore entry says the words its viewer runs.
        // A place kept for it before, as the cutover keeps one, is let go.
        Sessions.keepPlaces(Object.assign({}, Sessions.keptPlaces,
            { "s-waiting": { workspace: 41, column: 2, at: Date.now() } }));
        stage = "unserved";
        Sessions.reopenAll([waitingEntry("s-waiting")], root.never,
            kept({ "s-waiting": keptOn(3) }), "");
    }
    function waitingEntry(id) {
        return { id, cwd: "/home/skiff/harbour", title: "Reef", hosted: true, way: "boot",
            view: waitingView(id) };
    }

    // Its viewer opens at once, where its window was, quietly, held and
    // titled as its host will title it, to wait there for its host; its
    // place isn't kept for a viewer to open later by itself, and no pi is
    // started for it (20 November: three viewers opened unasked at 15:03,
    // nearly two hours after the walk, titled "mycelium").
    function unserved() {
        const spawned = viewerSpawns("s-waiting");
        if (spawned.length === 0)
            return;
        Expect.expect("it opens by its entry's words, held and titled, without the focus",
            spawned.length === 1
            && spawned[0].startsWith("env -u XDG_ACTIVATION_TOKEN -u DESKTOP_STARTUP_ID ")
            && spawned[0].includes("mycelium --realm harbour holds add -- "
                + `${titling} \u03c0 - Reef - harbour ` + waitingView("s-waiting").join(" ")),
            spawned[0]);
        // Its boot kept it on DP-4. A kept workspace's number names none
        // after a boot, so with nothing kept beside it, it opens on that
        // screen's empty workspace, 42 (walked).
        Expect.expect("niri is told it opens on the screen the boot kept it on, on its empty one",
            opensOn("s-waiting").length === 1
            && opensOn("s-waiting")[0].reference.Id === 42
            && opensOn("s-waiting")[0].column === 1, JSON.stringify(Niri.acts));
        const on = opensOn("s-waiting")[0].reference.Id;
        Expect.expect("it opens off the workspace Joel is on",
            Niri.workspaces[on]?.is_focused !== true, JSON.stringify(Niri.workspaces));
        Expect.expect("a place kept for it before stays until its window comes",
            Sessions.keptPlaces["s-waiting"]?.workspace === 41,
            JSON.stringify(Sessions.keptPlaces));
        Expect.expect("nothing but its viewer is started for it",
            Niri.spawns.filter(command => command.includes("s-waiting")).length === 1,
            Niri.spawns.join("\n"));
        // niri opens it, and the place kept before is let go, so viewKept
        // never opens a second one by itself once its host serves it.
        const window = { id: 61, pid: 4242, workspace_id: on, session: true,
            opened: "pi-hosted.s-waiting", layout: { pos_in_scrolling_layout: [1, 1] } };
        Niri.windows = Object.assign({}, Niri.windows, { "61": window });
        Niri.revision += 1;
        Niri.windowOpenedOrChanged(window);
        Expect.expect("its window come, the place kept before is let go",
            Sessions.keptPlaces["s-waiting"] === undefined, JSON.stringify(Sessions.keptPlaces));
        waitedOn = on;
        stage = "settled";
    }
    property int waitedOn: -1
    property real walkedAt: 0

    // Asked again once that walk is done, before the windows daemon lists
    // its window, the walk finds it open by niri's own list, and goes
    // straight on to the next rather than waiting out its patience for it.
    // Each walk here begins once the one before is done, since a list
    // handed over meanwhile passes over those it began.
    function settled() {
        if (Sessions.reopening !== null)
            return;
        walkedAt = Date.now();
        stage = "refused";
        Sessions.reopenAll([waitingEntry("s-waiting"), waitingEntry("s-after")], root.never,
            kept({ "s-waiting": keptOn(3), "s-after": keptOn(3) }), "");
    }

    function refused() {
        if (viewerSpawns("s-after").length === 0)
            return;
        Expect.expect("one open, waiting for its host, isn't asked for again",
            viewerSpawns("s-waiting").length === 1, Niri.spawns.join("\n"));
        Expect.expect("the next opens without waiting out the walk's patience",
            Date.now() - walkedAt < 10000, `${Date.now() - walkedAt} ms`);
        Expect.expect("nor is a place kept for it, for a second to open later",
            Sessions.keptPlaces["s-waiting"] === undefined, JSON.stringify(Sessions.keptPlaces));
        const window = { id: 62, pid: 4242, workspace_id: waitedOn, session: true,
            opened: "pi-hosted.s-after", layout: { pos_in_scrolling_layout: [2, 1] } };
        Niri.windows = Object.assign({}, Niri.windows, { "62": window });
        Niri.revision += 1;
        windowsTell({ changed: [windowRecord(61, "pi-hosted.s-waiting", waitedOn),
            windowRecord(62, "pi-hosted.s-after", waitedOn)] });
        stage = "rested";
        Niri.windowOpenedOrChanged(window);
    }

    function rested() {
        if (Sessions.reopening !== null)
            return;
        // The daemon lists them, Joel goes to their workspace, and the
        // moments a viewer is waited for pass; asked again while the host
        // is still coming back, as its row is still offered, the walk finds
        // the one waiting open by its app id alone, and keeps another bound
        // there for him to leave.
        joelOn(waitedOn);
        Sessions.attaching = ({});
        stage = "again";
        Sessions.reopenAll([waitingEntry("s-waiting"), waitingEntry("s-watched")], root.never,
            kept({ "s-waiting": keptOn(3), "s-watched": keptOn(3) }), "");
    }

    function again() {
        const watched = Sessions.keptPlaces["s-watched"];
        if (!watched || (Sessions.reopening?.queue.length ?? 0) > 0)
            return;
        Expect.expect("one open, waiting for its host, opens no second viewer",
            viewerSpawns("s-waiting").length === 1, Niri.spawns.join("\n"));
        Expect.expect("nor is a place kept for it, for a second to open later",
            Sessions.keptPlaces["s-waiting"] === undefined, JSON.stringify(Sessions.keptPlaces));
        Expect.expect("one bound for Joel's workspace is kept there, with its words, not opened",
            watched.workspace === waitedOn && viewerSpawns("s-watched").length === 0
            && JSON.stringify(watched.waiting) === JSON.stringify(waitingView("s-watched"))
            && watched.named === "pi-hosted.s-watched"
            && watched.title === "\u03c0 - Reef - harbour",
            `${JSON.stringify(watched)} ${Niri.spawns.join("\n")}`);
        // Joel leaves for another workspace, its host still away.
        const other = Object.values(Niri.workspaces).find(one => one.id !== waitedOn);
        stage = "leaves";
        joelOn(other.id);
    }

    // It opens by its words where it was kept, without the focus, and its
    // place is done with, rather than waiting for its host to serve it.
    function leaves() {
        const spawned = viewerSpawns("s-watched");
        if (spawned.length === 0)
            return;
        Expect.expect("it opens once, by its words, titled", spawned.length === 1
            && spawned[0].includes(`${titling} \u03c0 - Reef - harbour `
                + waitingView("s-watched").join(" ")), spawned[0]);
        Expect.expect("where it was kept", opensOn("s-watched").length === 1
            && opensOn("s-watched")[0].reference.Id === waitedOn, JSON.stringify(Niri.acts));
        Expect.expect("its place done with", Sessions.keptPlaces["s-watched"] === undefined,
            JSON.stringify(Sessions.keptPlaces));
        // One whose viewer was asked for moments ago, by Go To or viewKept,
        // and hasn't opened yet, is opening: the walk asks for no second
        // and goes on.
        Sessions.attaching = ({ "pi-hosted.s-asked": Date.now() });
        walkedAt = Date.now();
        stage = "asking";
        Sessions.reopenAll([waitingEntry("s-asked"), waitingEntry("s-next")], root.never,
            kept({ "s-asked": keptOn(3), "s-next": keptOn(3) }), "");
    }

    function asking() {
        if (viewerSpawns("s-next").length === 0)
            return;
        Expect.expect("one asked for moments ago isn't asked for again",
            viewerSpawns("s-asked").length === 0, Niri.spawns.join("\n"));
        Expect.expect("and the walk goes on without waiting out its patience for it",
            Date.now() - walkedAt < 10000, `${Date.now() - walkedAt} ms`);
        // niri opens s-next's viewer, so the walk is done with it rather
        // than waiting out its patience behind the stages after.
        const next = { id: 66, pid: 4242, workspace_id: waitedOn, session: true,
            opened: "pi-hosted.s-next", layout: { pos_in_scrolling_layout: [5, 1] } };
        Niri.windows = Object.assign({}, Niri.windows, { "66": next });
        Niri.revision += 1;
        Niri.windowOpenedOrChanged(next);
        // Two kept with words to wait by on a workspace Joel isn't on: one
        // whose viewer is open already, which viewKept leaves be, and one
        // whose viewer was asked for moments ago, which stays kept, so a
        // viewer that never opens still leaves its place to open by.
        const place = id => ({ workspace: waitedOn, column: 1, at: Date.now(),
            waiting: waitingView(id), named: `pi-hosted.${id}`, title: "\u03c0 - Reef" });
        Sessions.attaching = Object.assign({}, Sessions.attaching,
            { "pi-hosted.s-held": Date.now() });
        stage = "guarded";
        Sessions.keepPlaces(Object.assign({}, Sessions.keptPlaces,
            { "s-waiting": place("s-waiting"), "s-held": place("s-held") }));
        Niri.revision += 1;
    }

    function guarded() {
        if (Sessions.keptPlaces["s-waiting"] !== undefined)
            return;
        Expect.expect("one kept whose viewer is open opens no second",
            viewerSpawns("s-waiting").length === 1, Niri.spawns.join("\n"));
        Expect.expect("one kept whose viewer was asked for moments ago stays kept, unopened",
            Sessions.keptPlaces["s-held"]?.named === "pi-hosted.s-held"
            && viewerSpawns("s-held").length === 0,
            `${JSON.stringify(Sessions.keptPlaces)} ${Niri.spawns.join("\n")}`);
        // A session its host serves whose viewer niri lists, as just after
        // a crash, before the windows daemon does.
        const window = { id: 63, pid: 4242, workspace_id: waitedOn, session: true,
            opened: "pi-hosted.s-goto", layout: { pos_in_scrolling_layout: [3, 1] } };
        Niri.windows = Object.assign({}, Niri.windows, { "63": window });
        Niri.revision += 1;
        stage = "raised";
        Watch.tell(root.watch, { changed: [Object.assign(hosted("s-goto", "GOTO"),
            { told: "0000000000000009" })] });
    }

    // Go To raises the viewer niri lists, rather than opening a second or
    // doing nothing.
    function raised() {
        const session = find("GOTO");
        if (!session)
            return;
        Sessions.goTo(session);
        Expect.expect("Go To raises the viewer niri lists, opening no second",
            Niri.acts.some(act => act.FocusWindow?.id === 63)
            && viewerSpawns("s-goto").length === 0,
            `${JSON.stringify(Niri.acts)} ${Niri.spawns.join("\n")}`);
        // An orchestrator its host serves, its viewer on the third
        // workspace, where the sessions it leads go home to. niri says
        // that workspace holds a window now, and keeps an empty one after
        // it, as it always does, so a place kept elsewhere can't land on
        // the orchestrator's workspace by chance.
        const window = { id: 65, pid: 4242, workspace_id: waitedOn, session: true,
            opened: "pi-hosted.s-chief", layout: { pos_in_scrolling_layout: [4, 1] } };
        Niri.windows = Object.assign({}, Niri.windows, { "65": window });
        Niri.workspaces = Object.assign({}, Niri.workspaces, {
            [waitedOn]: Object.assign({}, Niri.workspaces[waitedOn], { active_window_id: 65 }),
            "43": { id: 43, idx: 4, output: "DP-4", is_focused: false, active_window_id: null }
        });
        Niri.revision += 1;
        stage = "chief";
        // A session's window is the one the windows daemon says is its,
        // so the daemon tells it too, or the orchestrator has none.
        windowsTell({ changed: [windowRecord(65, "pi-hosted.s-chief", waitedOn)] });
        Watch.tell(root.watch, { changed: [Object.assign(hosted("s-chief", "CHIEF"),
            { told: "0000000000000010" })] });
    }

    // Reopen Them All brings back a viewer and three plain pis that sat
    // here as the boot ended: the viewer and one pi it leads, kept off its
    // workspace, and two pis kept nowhere, one in a folder given back since.
    function chief() {
        if (find("CHIEF")?.window?.id !== 65 || Sessions.reopening !== null)
            return;
        actsFrom = Niri.acts.length;
        heldBefore = Object.keys(Sessions.begunAt);
        adriftBefore = startedOn("QEST-ADRIFT").length;
        stage = "led";
        const viewer = Object.assign(waitingEntry("s-led-viewer"), { orchestratedBy: "CHIEF" });
        Sessions.reopenAll([viewer,
            { id: "s-led", cwd: "/tmp", way: "boot", orchestratedBy: "CHIEF" },
            { id: "s-unwindowed", cwd: "/tmp", way: "boot" },
            { id: "s-lost", cwd: "/given-back", quest: "QEST-ADRIFT", way: "boot" }],
            (one, cwd) => Expect.fail(`${one.id}'s ${cwd} gone, and nothing started afresh`),
            kept({ "s-led-viewer": keptOn(2), "s-led": keptOn(2) }), Sessions.carryOn);
    }
    property int actsFrom: 0
    // The sessions started held before this walk, so the one it starts
    // afresh is told by its new id.
    property var heldBefore: []
    // How many were started on QEST-ADRIFT before it, s-adrift's in a window.
    property int adriftBefore: 0
    property bool unarrangedAsked: false
    function startedOn(quest) {
        return Niri.spawns.filter(command =>
            command.includes(`QUEST_WORKFLOW_AUTOLOAD_ID=${quest} `));
    }

    // niri opens a walk's window on the workspace it was asked for, as
    // its kitty does, so the walk goes on without waiting out its patience.
    function opensAsked(window, classed) {
        const asked = Niri.acts.filter(act => act.OpenNextWindowOn?.app_id === classed);
        if (asked.length === 0 || Niri.windows[window])
            return;
        opensOnly(window, classed, asked[asked.length - 1].OpenNextWindowOn.reference.Id);
    }
    // niri opens a window on the workspace given, and tells the shell.
    function opensOnly(window, classed, workspace) {
        const opened = { id: window, pid: drawnBy(window, classed), workspace_id: workspace,
            session: true,
            opened: classed, layout: { pos_in_scrolling_layout: [5, 1] } };
        Niri.windows = Object.assign({}, Niri.windows, { [window]: opened });
        Niri.workspaces = Object.assign({}, Niri.workspaces, { [workspace]:
            Object.assign({}, Niri.workspaces[workspace], { active_window_id: window }) });
        Niri.revision += 1;
        windowsTell({ changed: [windowRecord(window, classed, workspace)] });
        Niri.windowOpenedOrChanged(opened);
    }
    function opensWaiting(id, window) {
        const waiting = Sessions.reopening?.waiting;
        if (waiting?.id === id && waiting.classed && waiting.opened === null)
            opensAsked(window, waiting.classed);
    }
    function heldFor(word) {
        return Niri.spawns.filter(command => command.includes(word)
            && command.includes('holds add --detached --folder "$1" -- '));
    }

    // The viewer and the pi it leads open where they were kept, on their
    // screen's empty workspace, ahead of its orchestrator's; each kept
    // nowhere comes back held, with no window, the
    // second begun at the walk's pace after the first rather than waiting
    // out its patience; and the one whose folder went starts its quest
    // afresh, held too.
    function led() {
        if (viewerSpawns("s-led-viewer").length > 0)
            opensAsked(67, "pi-hosted.s-led-viewer");
        opensWaiting("s-led", 64);
        // Opened in a window, it would never be stamped held, and the stage
        // would wait out the timer rather than say so.
        if (piFor("s-unwindowed").some(command => command.includes("/pi-sessions/kitty.sock")))
            Expect.fail(`one kept nowhere opened in a window: ${Niri.spawns.join("\n")}`);
        // When each held one began, as the walk stamps every start, the one
        // in a window too.
        const unwindowedAt = Sessions.begunAt["s-unwindowed"] ?? 0;
        const fresh = Object.keys(Sessions.begunAt).filter(id => id !== "s-unwindowed"
            && id !== "s-led" && !heldBefore.includes(id));
        const lostAt = fresh.length === 1 ? Sessions.begunAt[fresh[0]] : 0;
        if (viewerSpawns("s-led-viewer").length === 0 || piFor("s-led").length === 0
            || unwindowedAt === 0 || startedOn("QEST-ADRIFT").length === adriftBefore)
            return;
        // 42 holds the orchestrator's window, so its screen's empty
        // workspace is 43, where nothing but a kept place sends them.
        Expect.expect("a viewer it leads, kept off its workspace, opens on its kept screen's "
            + "empty workspace, not its orchestrator's",
            opensOn("s-led-viewer").length === 1
            && opensOn("s-led-viewer")[0].reference.Id === 43 && waitedOn === 42,
            JSON.stringify(Niri.acts));
        const classed = asOpened(piFor("s-led")[0]);
        const acts = Niri.acts.slice(actsFrom);
        const opens = acts.filter(act => act.OpenNextWindowOn?.app_id === classed);
        Expect.expect("one kept where its orchestrator isn't opens on its kept screen's empty "
            + "workspace, not its orchestrator's",
            classed !== "" && opens.length === 1 && opens[0].OpenNextWindowOn.reference.Id === 43,
            `${classed} ${JSON.stringify(Niri.acts)}`);
        const lost = heldFor("QEST-ADRIFT");
        Expect.expect("one kept nowhere whose folder went starts its quest afresh, held",
            lost.length === 1 && lost[0].startsWith("env QUEST_WORKFLOW_AUTOLOAD_ID=QEST-ADRIFT ")
            && /pi --session-id [0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab]/u.test(lost[0])
            && lost[0].endsWith(`${Quickshell.env("XDG_STATE_HOME")}/trees/keel`)
            && !Niri.spawns.some(command => command.includes("s-lost")),
            Niri.spawns.join("\n"));
        // A walk that stops pacing after a held start never gets here: no
        // patience is left running to start the next, so the case timer
        // names the stage and what the walk still holds.
        Expect.expect("one kept nowhere after another begins at the walk's pace, not its patience",
            lostAt - unwindowedAt >= Sessions.reopenPace - 200
            && lostAt - unwindowedAt < 10000, `${lostAt - unwindowedAt} ms`);
        // Asked as the launcher asks, with no places of its own, and no
        // boot's places kept here, one that sat here kept nowhere can't be
        // told from one whose place went unrecorded, so it opens in a window.
        // Asked once this walk is done, as the launcher's press comes.
        // 43 took windows, so niri keeps an empty workspace after it.
        Niri.workspaces = Object.assign({}, Niri.workspaces, {
            "45": { id: 45, idx: 5, output: "DP-4", is_focused: false, active_window_id: null }
        });
        Niri.revision += 1;
        stage = "unarranged";
    }
    // The app id a spawn opens its window with, or "".
    function asOpened(command) {
        return / (pi-session\.\d+) /.exec(command)?.[1] ?? "";
    }

    function unarranged() {
        if (!unarrangedAsked) {
            if (Sessions.reopening !== null)
                return;
            unarrangedAsked = true;
            Sessions.reopenAll([{ id: "s-unarranged", cwd: "/tmp", way: "boot" }],
                (one, cwd) => Expect.fail(`${one.id}'s ${cwd} gone`), undefined,
                Sessions.carryOn);
            return;
        }
        const started = piFor("s-unarranged");
        if (started.length === 0)
            return;
        if (!Niri.windows[91]) {
            Expect.expect("with no boot's places known, one kept nowhere opens in a window",
                started.length === 1 && started[0].includes("/pi-sessions/kitty.sock")
                && heldFor("s-unarranged").length === 0, Niri.spawns.join("\n"));
            // With no place kept nor kin, it opens on its screen's empty
            // workspace, 45, niri's last there, and the walk ends with it
            // rather than waiting out its patience.
            const waiting = Sessions.reopening?.waiting;
            if (waiting?.id !== "s-unarranged" || !waiting.classed)
                return;
            const asked = Niri.acts.filter(act => act.OpenNextWindowOn?.app_id === waiting.classed)
                .map(act => act.OpenNextWindowOn);
            Expect.expect("one with no place known is asked to open on its screen's empty "
                + "workspace", asked.length === 1 && asked[0].reference?.Id === 45,
                JSON.stringify(Niri.acts));
            opensOnly(91, waiting.classed, 45);
            return;
        }
        // KELP's workspace, named for its orchestrator, comes back fifth
        // this boot on the laptop's screen, not the one kept, with a window
        // of its own; 45 took s-unarranged's, so niri keeps an empty one
        // after it.
        Niri.workspaces = Object.assign({}, Niri.workspaces, {
            "44": { id: 44, idx: 5, name: "KELP", output: "eDP-1", is_focused: false,
                active_window_id: 92 },
            "46": { id: 46, idx: 6, output: "DP-4", is_focused: false, active_window_id: null }
        });
        Niri.windows = Object.assign({}, Niri.windows, { "92": { id: 92, pid: 4242,
            workspace_id: 44, opened: "pi-hosted.s-lead",
            layout: { pos_in_scrolling_layout: [1, 1] } } });
        Niri.revision += 1;
        refusedUnnamed();
        stage = "naming";
        Watch.tell(root.watch, { changed: [
            Object.assign(hosted("s-kelp", "KELPER"), { told: "0000000000000011" }),
            Object.assign(hosted("s-reef", "REEFER"), { told: "0000000000000012" })] });
    }

    // A row's Reopen refused, or held back as its viewer comes, is said
    // before any place is worked out (reopenWaiting), so none names a
    // workspace for its orchestrator for a window that isn't asked for:
    // one led by NOBODY, whose workspace no one has, would name the quiet
    // one niri keeps last, were its place worked out.
    function refusedUnnamed() {
        const before = Niri.acts.length;
        const quiet = Sessions.quietSpace();
        const goingTo = Sessions.goingTo;
        root.unhostedSaid = [];
        Sessions.attaching = Object.assign({}, Sessions.attaching,
            { "pi-hosted.s-coming": Date.now() });
        for (const lost of [waitingEntry("s.unnamed"),
            Object.assign(waitingEntry("s-wordless"), { view: undefined }),
            waitingEntry("s-coming")])
            Sessions.reopen(Object.assign(lost, { orchestratedBy: "NOBODY" }), root.never);
        const acted = Niri.acts.slice(before);
        Expect.expect("a row's Reopen refused or held back names no workspace, nor opens one",
            quiet !== null && !acted.some(act => act.SetWorkspaceName || act.OpenNextWindowOn),
            `${JSON.stringify(quiet)} ${JSON.stringify(acted)}`);
        Expect.expect("and each is said, by why: no app id, no words, its viewer coming",
            JSON.stringify(root.unhostedSaid) === JSON.stringify(["s.unnamed unnamed",
                "s-wordless hostless", "s-coming opening"]), JSON.stringify(root.unhostedSaid));
        // What the held-back one left is put back, its ask and the press it
        // took over gone, so no later stage takes a viewer as coming, a
        // give-up as said to a press, nor a window as Go To's.
        Sessions.forgetAsk("pi-hosted.s-coming");
        Expect.expect("and nothing of the held-back one's ask is left",
            !Sessions.viewerComing("pi-hosted.s-coming")
            && !("pi-hosted.s-coming" in Sessions.pressedFor),
            `${JSON.stringify(Sessions.attaching)} ${JSON.stringify(Sessions.pressedFor)}`);
        Sessions.goingTo = goingTo;
    }

    // One kept on a workspace named for its orchestrator goes back to the
    // one named so now, though niri numbers it otherwise this boot
    // (2026-11-21 10:08: WM4KSZ's sessions came back on workspace 3 by
    // number), naming nothing.
    function naming() {
        if (!find("KELPER") || !find("REEFER") || Sessions.reopening !== null)
            return;
        stage = "named";
        Sessions.reopenAll([{ id: "s-kelp", cwd: "/tmp", hosted: true }], root.never,
            kept({ "s-kelp": Object.assign(keptOn(3), { workspaceName: "KELP" }) }), "");
    }
    function named() {
        const opens = opensOn("s-kelp");
        if (opens.length === 0)
            return;
        Expect.expect("one kept on a named workspace goes back to the one named so now",
            opens[0].reference?.Id === 44 && opens[0].column === 2, JSON.stringify(opens));
        Expect.expect("naming nothing, since one has the name",
            !Niri.acts.some(act => act.SetWorkspaceName), JSON.stringify(Niri.acts));
        const window = { id: 93, pid: 4242, workspace_id: 44, session: true,
            opened: "pi-hosted.s-kelp", layout: { pos_in_scrolling_layout: [2, 1] } };
        Niri.windows = Object.assign({}, Niri.windows, { "93": window });
        Niri.revision += 1;
        windowsTell({ changed: [windowRecord(93, "pi-hosted.s-kelp", 44)] });
        stage = "renamed";
        Niri.windowOpenedOrChanged(window);
        Sessions.reopenAll([{ id: "s-reef", cwd: "/tmp", hosted: true }], root.never,
            kept({ "s-reef": Object.assign(keptOn(4), { workspaceName: "REEF" }) }), "");
    }

    // One whose name no workspace has now opens on the screen's empty
    // workspace and names it, once.
    function renamed() {
        const opens = opensOn("s-reef");
        if (opens.length === 0)
            return;
        const naming = Niri.acts.filter(act => act.SetWorkspaceName)
            .map(act => act.SetWorkspaceName);
        Expect.expect("one whose name no workspace has names the empty one it opens on, once",
            naming.length === 1 && naming[0].name === "REEF"
            && naming[0].workspace?.Id === opens[0].reference?.Id
            && Niri.workspaces[opens[0].reference?.Id]?.active_window_id === null,
            `${JSON.stringify(naming)} ${JSON.stringify(opens)}`);
        const reef = opens[0].reference?.Id;
        const window = { id: 94, pid: 4242, workspace_id: reef, session: true,
            opened: "pi-hosted.s-reef", layout: { pos_in_scrolling_layout: [1, 1] } };
        Niri.windows = Object.assign({}, Niri.windows, { "94": window });
        // It took a window, so niri keeps an empty workspace after it.
        const took = Object.assign({}, Niri.workspaces[reef], { active_window_id: 94 });
        Niri.workspaces = Object.assign({}, Niri.workspaces, { [reef]: took,
            "47": { id: 47, idx: 7, output: "DP-4", is_focused: false, active_window_id: null }
        });
        Niri.revision += 1;
        windowsTell({ changed: [windowRecord(94, "pi-hosted.s-reef", reef)] });
        Niri.windowOpenedOrChanged(window);
        // Joel goes to the screen's empty workspace, niri's last, so there's
        // nowhere quiet for a viewer kept as unplaced, with no home or kin.
        const its = Object.values(Niri.workspaces).filter(one => one.output === "DP-4")
            .sort((a, b) => a.idx - b.idx);
        cornerOn = its[its.length - 1].id;
        joelOn(cornerOn);
        corneredAt = Date.now();
        stage = "cornered";
        Sessions.reopenAll([waitingEntry("s-cornered")], root.never,
            kept({ "s-cornered": { unplaced: true } }), "");
    }
    property int cornerOn: -1
    property real corneredAt: 0

    // Its viewer waits for Joel to leave, as one bound for his workspace
    // does, rather than being dropped from the walk. Looked at once its
    // place is kept, or a walk's few paces after: its own wait keeps the
    // reopening going, so the walk never ends to wait on.
    function cornered() {
        const place = Sessions.keptPlaces["s-cornered"];
        if (place === undefined && Date.now() - corneredAt < 10000)
            return;
        Expect.expect("one kept as unplaced, with nowhere quiet, waits for Joel to leave",
            place?.workspace === cornerOn && place?.there === true
            && viewerSpawns("s-cornered").length === 0,
            `${JSON.stringify(Sessions.keptPlaces)} ${Niri.spawns.join("\n")}`);
        // He leaves it for another at the machine, which opens it there.
        Away.now = false;
        stage = "leaving";
        joelOn(40);
    }
    function leaving() {
        if (viewerSpawns("s-cornered").length === 0)
            return;
        const opens = opensOn("s-cornered");
        if (!Niri.windows[95]) {
            Expect.expect("once he leaves, it opens where it waited",
                opens.length === 1 && opens[0].reference?.Id === cornerOn,
                JSON.stringify(Niri.acts));
            opensOnly(95, "pi-hosted.s-cornered", cornerOn);
            return;
        }
        stage = "quiet";
    }
    // Looked at once the walk's settle pass is done and nothing's being
    // placed: every move of s-kelp's window names it by id, or focuses it
    // first to move its column, and its workspace stays on the screen
    // it's named on. No screen went, so no workspace waits to go home
    // (comeHome), and Reopen Them All wasn't asked, so nothing waits to
    // be put back open (putBackOpen): the arranging tick the walk's end
    // starts, which comes after this, has nothing it could move.
    function quiet() {
        if (Sessions.placingNow())
            return;
        Expect.expect("no workspace waits to go home, nor any window to be put back open, "
            + "so arranging moves none",
            Object.keys(Sessions.awayFrom).length === 0 && Sessions.puttingBack === null,
            `${JSON.stringify(Sessions.awayFrom)} ${JSON.stringify(Sessions.puttingBack)}`);
        Expect.expect("one sent by name to a workspace on another screen than kept "
            + "stays there once the walk settled",
            !Niri.acts.some(act => act.MoveWindowToWorkspace?.window_id === 93
                || act.MoveWindowToMonitor?.id === 93
                || act.FocusWindow?.id === 93
                || act.ConsumeOrExpelWindowLeft?.id === 93
                || act.MoveWorkspaceToIndex?.reference?.Id === 44
                || act.MoveWorkspaceToMonitor?.reference?.Id === 44),
            JSON.stringify(Niri.acts));
        stage = "through";
    }

    // The node, for the starts and the holds asked of it: each ask in
    // order, the holds it lists, a listing an ask, and its answer to a
    // start, to one session's where `saidOf` names it. With nothing set
    // it answers nothing, as a node that's down, so every walk above
    // begins its pis by a holder of its own. While `silent` it takes each
    // ask and answers none, as a node that hangs; `nodeWords` keeps each
    // ask's words apart, as the node is handed them.
    property var nodeAsks: []
    // Every ask of the whole case, which no step empties.
    property var askedEver: []
    property var nodeWords: []
    property var listings: []
    property string startSaid: ""
    property var saidOf: ({})
    property bool silent: false
    // Silent to a start alone, as a node waiting for room is, and what
    // each ask it left unanswered would have been told.
    property bool silentStarts: false
    property var unanswered: []
    // Slow to a listing alone: each one's answer is kept until its step
    // gives it, as a node that answers late does.
    property bool slow: false
    property var slowed: []
    // How many asks the node had been given as the first of a step's two
    // late starts was begun, and whether its second is asked yet.
    property int firstAt: 0
    property bool second: false
    // How many listings fail as they're asked, as an ask the shell can't
    // make would; and how many asks the node had been given once the
    // tick one failed in was over.
    property int breaks: 0
    property int afterBreak: 0
    // The process each unanswered ask is handed, as the shell's own gives
    // one, which the ask's patience ends.
    property var hung: []
    // Whether the timers a late start's wait is paced and counted by ran
    // at their spans, read before they were put out of reach.
    property bool paced: false
    // What Go To's join answered for each hold id of no plain word.
    property var attached: []
    // How many asks the node had been given at each look of the ask's
    // patience, in the step whose node answers none.
    property var lookedAt: []
    // The shell's own way of asking, which the first step below leaves in.
    property var realAsks: null
    function node(command, then) {
        root.nodeAsks = root.nodeAsks.concat([command.join(" ")]);
        root.askedEver = root.askedEver.concat([command.join(" ")]);
        root.nodeWords = root.nodeWords.concat([command]);
        if (root.breaks > 0 && !command.includes("start")) {
            root.breaks -= 1;
            throw new Error("the node's program couldn't be made");
        }
        if (root.slow && !command.includes("start")) {
            root.slowed = root.slowed.concat([then]);
            return { running: true };
        }
        if (root.silent || root.silentStarts && command.includes("start")) {
            root.unanswered = root.unanswered.concat([then]);
            const process = { running: true };
            root.hung = root.hung.concat([process]);
            return process;
        }
        if (command.includes("start")) {
            const named = command.findIndex(word => word.startsWith("--session"));
            then(root.saidOf[command[named + 1]] ?? root.startSaid);
            return;
        }
        const now = root.listings[0] ?? "";
        root.listings = root.listings.slice(1);
        then(now);
    }
    // A hold as the node lists it, a line a hold, resuming `session`.
    function holdOf(id, session, more) {
        return JSON.stringify(Object.assign({ id, folder: "/tmp",
            command: ["/nix/store/x-pi/bin/pi", "--session", session] }, more ?? {}));
    }
    // A viewer's hold, as the node lists one: its command joins a host's
    // session by its id, and its window is joined to it.
    function viewedIn(id, session) {
        return holdOf(id, session, { joined: 1, command: ["mycelium", "--realm", "harbour",
            "attach", "--host", "harbour-background", "--session", session] });
    }
    // The node's yes to a start, begun in the hold `held`: each step its
    // own, since a hold a window joined moments ago is joined by no second.
    function beganIn(held) {
        return JSON.stringify({ Ok: { Started: { machine: "skiff", held, folder: "/tmp",
            attach: [] } } });
    }
    function nodeRefuses(why) {
        return JSON.stringify({ Err: why });
    }
    readonly property string startAsked: "mycelium --realm harbour start --need "
        + `machine=${Sessions.machine} --folder /tmp -- `
    // What opens the window named `classed`, as it's spawned, and what a
    // holder of its own then begins `id` by.
    function opens(classed) {
        return `/pi-sessions/kitty.sock ${classed} `;
    }
    function ownHolder(id) {
        return `mycelium --realm harbour holds add -- pi --session ${id}`;
    }
    // What joins the hold `held` in the window named `classed`.
    function joins(classed, held) {
        return `/pi-sessions/kitty.sock ${classed} --directory /tmp zsh -lic `
            + `exec mycelium --realm "$0" attach "$1" harbour ${held}`;
    }

    // A session begun again goes through the node (Sessions.qml's
    // begunAgain), each step asked on one look and judged on the next,
    // by what the node was asked and what was spawned since.
    property int step: 0
    property bool stepped: false
    property int spawnedBefore: 0
    property string classed: ""
    readonly property var steps: [{
        // The shell's own asking, with no mycelium to run: each of its
        // three asks is told nothing, and the session is begun as before.
        asks() {
            Sessions.asksNode = root.realAsks;
            root.classed = Sessions.reopened({ id: "s-unfound" }, "/tmp", "", null);
        },
        holds(spawned) {
            if (spawned.length === 0)
                return false;
            Sessions.asksNode = root.node;
            Expect.expect("a mycelium that can't be run leaves it begun by a holder of its own",
                spawned.length === 1 && spawned[0].includes(opens(root.classed))
                && spawned[0].endsWith(ownHolder("s-unfound")),
                spawned.join("\n"));
            return true;
        }
    }, {
        // Held already, by its log's path, as most of Joel's holds name
        // theirs: no start is asked, and its window joins that hold.
        asks() {
            root.listings = [[holdOf("h-other", "s-other"), holdOf("h-7",
                "/home/joel/.pi/agent/sessions/--tmp--/2026-11-30T18-12-07-028Z_s-held.jsonl")]
                .join("\n")];
            // Counted as told, as a carry-on counts one before it reopens.
            Sessions.carryingOn.told.push({ id: "s-held", at: Date.now() / 1000 });
            root.classed = Sessions.reopened({ id: "s-held" }, "/tmp", "carry on", null);
        },
        holds(spawned) {
            Expect.expect("one a hold here resumes is begun by nobody, its window joining it",
                root.nodeAsks.join("; ") === "mycelium --realm harbour holds"
                && spawned.length === 1 && spawned[0].endsWith(joins(root.classed, "h-7")),
                `${root.nodeAsks.join("; ")}\n${spawned.join("\n")}`);
            Expect.expect("and it counts as told nothing, being told nothing",
                !Sessions.carryingOn.told.some(told => told.id === "s-held")
                && Sessions.carryingOn.pending.length === 0,
                JSON.stringify(Sessions.carryingOn));
            return true;
        }
    }, {
        // Held already, at his press, which tells every one it reaches: it
        // is begun by nobody still, and waits to be told to carry on once
        // it runs here, where it was told nothing (KP0L6A, 2026-12-11).
        asks() {
            root.listings = [holdOf("h-8", "s-pressed")];
            Sessions.carryingOn.told.push({ id: "s-pressed", at: Date.now() / 1000 });
            root.classed = Sessions.reopened({ id: "s-pressed" }, "/tmp", Sessions.carryOn,
                null);
        },
        holds(spawned) {
            // Asked to wait a second time, and one told already asked to
            // wait: neither is queued, since none is told twice and an
            // entry that can't come due would wait for ever.
            Sessions.carryOnLater({ id: "s-pressed" }, null);
            Sessions.carryingOn.told.push({ id: "s-told", at: Date.now() / 1000 });
            Sessions.carryOnLater({ id: "s-told" }, null);
            Sessions.carryingOn.told = Sessions.carryingOn.told.filter(
                told => told.id !== "s-told");
            const waits = Sessions.carryingOn.pending.map(one => one.id);
            // It never runs in this case, so it's taken off before the next.
            Sessions.carryingOn.pending = [];
            Expect.expect("one a hold here resumes, at his press, is begun by nobody, joined, "
                + "and waits to be told to carry on once it runs",
                root.nodeAsks.join("; ") === "mycelium --realm harbour holds"
                && spawned.length === 1 && spawned[0].endsWith(joins(root.classed, "h-8"))
                && waits.join() === "s-pressed"
                && !Sessions.carryingOn.told.some(told => told.id === "s-pressed"),
                `${waits.join()} ${root.nodeAsks.join("; ")}\n${spawned.join("\n")}`);
            return true;
        }
    }, {
        // Held by none: the node is asked to start it, in its folder, told
        // what it's told, and its window joins what the node began.
        asks() {
            root.startSaid = beganIn("h-new");
            root.classed = Sessions.reopened({ id: "s-new" }, "/tmp", "carry on", null);
        },
        holds(spawned) {
            Expect.expect("one no hold resumes is begun through the node, its window joining that",
                root.nodeAsks.join("; ") === "mycelium --realm harbour holds; "
                    + `${root.startAsked}pi --session s-new -- carry on`
                && spawned.length === 1 && spawned[0].endsWith(joins(root.classed, "h-new")),
                `${root.nodeAsks.join("; ")}\n${spawned.join("\n")}`);
            Expect.expect("and what it's told is one word of its own after the node's --",
                JSON.stringify(root.nodeWords[1].slice(-4))
                    === JSON.stringify(["--session", "s-new", "--", "carry on"]),
                JSON.stringify(root.nodeWords[1]));
            return true;
        }
    }, {
        // One never saved starts under its own id, on its quest and model.
        // Kept from before the launcher's Orchestrate left, it says it
        // orchestrates, and is begun told nothing of it.
        asks() {
            root.startSaid = beganIn("h-fresh");
            root.classed = Sessions.reopened({ id: "s-fresh", fresh: true, quest: "QEST-A",
                orchestrates: true, model: "m-1:high" }, "/tmp", "", null);
        },
        holds(spawned) {
            Expect.expect("a fresh one is begun through the node under its id, quest and model, "
                + "and told nothing of leading its quest though kept saying it does",
                root.nodeAsks[1] === `${root.startAsked}env QUEST_WORKFLOW_AUTOLOAD_ID=QEST-A `
                    + "pi --session-id s-fresh --model m-1:high"
                && spawned.length === 1 && spawned[0].endsWith(joins(root.classed, "h-fresh")),
                `${root.nodeAsks.join("; ")}\n${spawned.join("\n")}`);
            return true;
        }
    }, {
        // The node says another start of it is landing: the holds are
        // read again, and its window joins the hold that start made.
        asks() {
            root.startSaid = nodeRefuses("s-racing is being reopened on skiff already");
            root.listings = ["", holdOf("h-3", "s-racing")];
            root.classed = Sessions.reopened({ id: "s-racing" }, "/tmp", "", null);
        },
        holds(spawned) {
            Expect.expect("one the node says stands is begun by nobody, its window joining it",
                root.nodeAsks.length === 3 && root.nodeAsks[2] === "mycelium --realm harbour holds"
                && spawned.length === 1 && spawned[0].endsWith(joins(root.classed, "h-3")),
                `${root.nodeAsks.join("; ")}\n${spawned.join("\n")}`);
            return true;
        }
    }, {
        // The same at his press, as when he presses while the node begins
        // what it kept: the start refused, its hold listed after, it is
        // joined and waits to be told to carry on, as one a hold resumed
        // at the first listing does. A council found it told nothing.
        asks() {
            root.startSaid = nodeRefuses("s-raced is being reopened on skiff already");
            root.listings = ["", holdOf("h-9", "s-raced")];
            Sessions.carryingOn.told.push({ id: "s-raced", at: Date.now() / 1000 });
            root.classed = Sessions.reopened({ id: "s-raced" }, "/tmp", Sessions.carryOn,
                null);
        },
        holds(spawned) {
            const waits = Sessions.carryingOn.pending.map(one => one.id);
            Sessions.carryingOn.pending = [];
            Expect.expect("one the node says stands, at his press, is joined and waits to be "
                + "told to carry on once it runs",
                spawned.length === 1 && spawned[0].endsWith(joins(root.classed, "h-9"))
                && waits.join() === "s-raced"
                && !Sessions.carryingOn.told.some(told => told.id === "s-raced"),
                `${waits.join()} ${root.nodeAsks.join("; ")}\n${spawned.join("\n")}`);
            return true;
        }
    }, {
        // The node refused in words and a hold of it is listed after, at
        // his press: begun by another, it waits to be told all the same.
        asks() {
            root.startSaid = nodeRefuses("no machine can take it");
            root.listings = ["", holdOf("h-10", "s-anothers")];
            root.classed = Sessions.reopened({ id: "s-anothers" }, "/tmp", Sessions.carryOn,
                null);
        },
        holds(spawned) {
            const waits = Sessions.carryingOn.pending.map(one => one.id);
            Sessions.carryingOn.pending = [];
            Expect.expect("one the node refused in words, held by another's start since, at "
                + "his press is joined and waits to be told to carry on",
                spawned.length === 1 && spawned[0].endsWith(joins(root.classed, "h-10"))
                && waits.join() === "s-anothers",
                `${waits.join()} ${root.nodeAsks.join("; ")}\n${spawned.join("\n")}`);
            return true;
        }
    }, {
        // One offered by its hold alone, as the daemon makes an entry of
        // one the node holds in no window, whose hold is listed no more:
        // its entry names no fence, so no start is asked and none begun.
        asks() {
            root.listings = [holdOf("h-other", "s-other")];
            root.classed = Sessions.reopened({ id: "s-unfenced", held: "h-gone" }, "/tmp",
                Sessions.carryOn, null);
        },
        holds(spawned) {
            Expect.expect("one offered by a hold that is listed no more is begun by nobody, "
                + "no start asked of the node and no holder of its own",
                root.nodeAsks.join("; ") === "mycelium --realm harbour holds"
                && spawned.length === 0 && Sessions.carryingOn.pending.length === 0,
                `${root.nodeAsks.join("; ")}\n${spawned.join("\n")}`);
            return true;
        }
    }, {
        // The start before it hasn't made its hold yet: the holds are
        // listed again at the walk's pace until it has.
        asks() {
            root.startSaid = nodeRefuses("s-slow is being reopened on skiff already");
            root.listings = ["", "", "", holdOf("h-4", "s-slow")];
            root.lookedAt = [];
            root.classed = Sessions.reopened({ id: "s-slow" }, "/tmp", "", null);
        },
        holds(spawned) {
            if (spawned.length === 0 && root.nodeAsks.length < 5) {
                root.lookedAt = root.lookedAt.concat([
                    Sessions.relistTimer.running ? root.nodeAsks.length : -1]);
                root.relistFires();
                return false;
            }
            Expect.expect("one being reopened whose hold is listed late still has its window "
                + "join, each listing waiting on the pace's timer, which runs",
                root.lookedAt.join() === "3,4" && root.nodeAsks.length === 5
                && spawned.length === 1
                && spawned[0].endsWith(joins(root.classed, "h-4")),
                `${root.nodeAsks.join("; ")}\n${spawned.join("\n")}`);
            return true;
        }
    }, {
        // A begin that outlasts every look: the node says it is being
        // begun for as long as it is, so with no hold listed after the
        // looks the node is asked again, rather than the window given up
        // by their count, and it joins the hold listed then (KP0L6A,
        // 2026-12-11: the shell waits on that word ending, not on five tries).
        // Asked a second time it says the same, so the looks go round again;
        // asked a third it refuses in other words, and still no holder of the
        // shell's own begins it, since the begin its node spoke of may yet land.
        asks() {
            root.startSaid = nodeRefuses("s-long is being reopened on skiff already");
            root.listings = [];
            root.classed = Sessions.reopened({ id: "s-long" }, "/tmp", "", null);
        },
        holds(spawned) {
            if (spawned.length === 0 && Sessions.relistTimer.running) {
                // Each round is a listing, a start and six looks: sixteen asks in, two
                // starts have said it is being begun, and the third says otherwise.
                if (root.nodeAsks.length === 16)
                    root.startSaid = nodeRefuses("no machine can take it");
                // Its hold is listed only after the third round's looks.
                if (root.nodeAsks.length === 24)
                    root.listings = [holdOf("h-5", "s-long")];
                root.relistFires();
                return false;
            }
            Expect.expect("one still being begun after every look has its node asked again, "
                + "round after round, begun by no holder of its own whatever a later ask "
                + "is answered, and its window joins the hold listed then",
                root.nodeAsks.length === 25
                && root.nodeAsks.filter(ask => ask.includes(" start ")).length === 3
                && spawned.length === 1
                && spawned[0].endsWith(joins(root.classed, "h-5")),
                `${root.nodeAsks.join("; ")}\n${spawned.join("\n")}`);
            return true;
        }
    }, {
        // The node's words are of another session: they stand for nothing
        // of this one, which is begun as where the node began none.
        asks() {
            root.startSaid = nodeRefuses("s-else is held on skiff already, so it isn't reopened");
            root.classed = Sessions.reopened({ id: "s-mine" }, "/tmp", "", null);
        },
        holds(spawned) {
            Expect.expect("a refusal that names another session doesn't stand for this one",
                spawned.length === 1 && spawned[0].endsWith(ownHolder("s-mine")),
                `${root.nodeAsks.join("; ")}\n${spawned.join("\n")}`);
            return true;
        }
    }, {
        // It stands in no hold listed, as one still live in another's
        // terminal: nothing opens and nothing is begun.
        asks() {
            root.startSaid = nodeRefuses(
                "s-ghost is still live on skiff, so it isn't reopened");
            root.classed = Sessions.reopened({ id: "s-ghost" }, "/tmp", "", null);
        },
        holds(spawned) {
            Expect.expect("one that stands in no hold listed opens nothing and is begun by nobody",
                root.nodeAsks.length === 3 && spawned.length === 0,
                `${root.nodeAsks.join("; ")}\n${spawned.join("\n")}`);
            return true;
        }
    }, {
        // A window is joined to its hold already: no second one opens.
        asks() {
            root.listings = [holdOf("h-w", "s-windowed", { joined: 1 })];
            root.classed = Sessions.reopened({ id: "s-windowed" }, "/tmp", "", null);
        },
        holds(spawned) {
            Expect.expect("one whose hold a window is joined to opens no second window",
                root.nodeAsks.length === 1 && spawned.length === 0,
                `${root.nodeAsks.join("; ")}\n${spawned.join("\n")}`);
            return true;
        }
    }, {
        // A viewer's hold names its session and runs no pi: with no host
        // here running that session, it resumes nothing, so it's begun.
        asks() {
            root.listings = [viewedIn("h-v", "s-ghost")];
            root.startSaid = beganIn("h-ghost");
            root.classed = Sessions.reopened({ id: "s-ghost" }, "/tmp", "", null);
        },
        holds(spawned) {
            Expect.expect("one only a viewer's hold names, its host gone, is begun by the node",
                root.nodeAsks.join("; ") === "mycelium --realm harbour holds; "
                    + `${root.startAsked}pi --session s-ghost`
                && spawned.length === 1 && spawned[0].endsWith(joins(root.classed, "h-ghost")),
                `${root.nodeAsks.join("; ")}\n${spawned.join("\n")}`);
            return true;
        }
    }, {
        // The same of one whose hosted presence outlived it, its host's
        // own list naming it no longer: the walk calls it stale and
        // begins it, so its viewer's hold mustn't keep that shut.
        asks() {
            root.listings = [viewedIn("h-s", "s-reef")];
            root.startSaid = beganIn("h-reef");
            root.classed = Sessions.reopened({ id: "s-reef" }, "/tmp", "", null);
        },
        holds(spawned) {
            Expect.expect("one whose host's list says it's gone is begun by the node, whatever "
                + "a viewer's hold names",
                find("REEFER")?.presence?.hosted
                && root.nodeAsks.join("; ") === "mycelium --realm harbour holds; "
                    + `${root.startAsked}pi --session s-reef`
                && spawned.length === 1 && spawned[0].endsWith(joins(root.classed, "h-reef")),
                `${root.nodeAsks.join("; ")}\n${spawned.join("\n")}`);
            return true;
        }
    }, {
        // And where a host here runs it, by its own list, its viewer's
        // hold stands for it: nothing is begun, and no second window
        // opens on the viewer's.
        asks() {
            root.listings = [viewedIn("h-r", "s-viewed")];
            root.classed = Sessions.reopened({ id: "s-viewed" }, "/tmp", "", null);
        },
        holds(spawned) {
            Expect.expect("one a host here runs is begun by nobody while its viewer's hold stands",
                find("VIEWED")?.presence?.hosted && spawned.length === 0
                && root.nodeAsks.join("; ") === "mycelium --realm harbour holds",
                `${root.nodeAsks.join("; ")}\n${spawned.join("\n")}`);
            return true;
        }
    }, {
        // The node began none and doesn't say it stands: it's begun as
        // before, in the window named for it, so no Reopen is refused.
        asks() {
            root.startSaid = nodeRefuses("no machine can take it");
            root.classed = Sessions.reopened({ id: "s-refused" }, "/tmp", "", null);
        },
        holds(spawned) {
            Expect.expect("one the node refuses to place is begun by a holder of its own",
                spawned.length === 1 && spawned[0].includes(opens(root.classed))
                && spawned[0].endsWith(ownHolder("s-refused"))
                && root.nodeAsks[2] === "mycelium --realm harbour holds",
                `${root.nodeAsks.join("; ")}\n${spawned.join("\n")}`);
            return true;
        }
    }, {
        // The node's answer can't be read, yet a hold now resumes it: the
        // node took the start, and a holder of its own would be a second
        // pi on its log.
        asks() {
            root.startSaid = "mycelium: lost the node as it answered";
            root.listings = ["", holdOf("h-took", "s-took")];
            Sessions.carryingOn.told.push({ id: "s-took", at: Date.now() / 1000 });
            root.classed = Sessions.reopened({ id: "s-took" }, "/tmp", "carry on", null);
        },
        holds(spawned) {
            Expect.expect("an answer unread, with its hold listed after, begins no second pi, "
                + "and the pi the node began stays counted as told what the start carried",
                spawned.length === 1 && spawned[0].endsWith(joins(root.classed, "h-took"))
                && root.nodeAsks[1].endsWith("pi --session s-took -- carry on")
                && Sessions.carryingOn.told.some(told => told.id === "s-took"),
                `${root.nodeAsks.join("; ")}\n${spawned.join("\n")}`);
            return true;
        }
    }, {
        // The node refused in words, so it began none: a hold listed
        // after was begun by another, told nothing, and counts so.
        asks() {
            root.startSaid = nodeRefuses("no machine can take it");
            root.listings = ["", holdOf("h-others", "s-others")];
            Sessions.carryingOn.told.push({ id: "s-others", at: Date.now() / 1000 });
            root.classed = Sessions.reopened({ id: "s-others" }, "/tmp", "carry on", null);
        },
        holds(spawned) {
            Expect.expect("one the node refused in words, held by another's start since, is "
                + "joined and counts as told nothing",
                spawned.length === 1 && spawned[0].endsWith(joins(root.classed, "h-others"))
                && !Sessions.carryingOn.told.some(told => told.id === "s-others"),
                `${JSON.stringify(Sessions.carryingOn.told)}\n${spawned.join("\n")}`);
            return true;
        }
    }, {
        // A hold that resumes it whose id is no plain word is a hold all
        // the same: nothing is begun beside it, and no window joins it.
        asks() {
            root.listings = [holdOf("--host", "s-flagged")];
            root.classed = Sessions.reopened({ id: "s-flagged" }, "/tmp", "", null);
        },
        holds(spawned) {
            Expect.expect("one resumed by a hold of no plain id is begun by nobody, and no "
                + "window joins that hold",
                root.nodeAsks.join("; ") === "mycelium --realm harbour holds"
                && spawned.length === 0,
                `${root.nodeAsks.join("; ")}\n${spawned.join("\n")}`);
            return true;
        }
    }, {
        // Nor is one begun beside such a hold listed only after the node
        // refused its start in words.
        asks() {
            root.startSaid = nodeRefuses("no machine can take it");
            root.listings = ["", holdOf("--host", "s-flagged-late")];
            root.classed = Sessions.reopened({ id: "s-flagged-late" }, "/tmp", "", null);
        },
        holds(spawned) {
            if (root.nodeAsks.length < 3)
                return false;
            Expect.expect("one a hold of no plain id resumes once its node refused is begun "
                + "by no holder of its own",
                root.nodeAsks.length === 3 && spawned.length === 0,
                `${root.nodeAsks.join("; ")}\n${spawned.join("\n")}`);
            return true;
        }
    }, {
        // And a yes naming no hold, with such a hold listed, is listed
        // no more: the hold is found, though no window may join it.
        asks() {
            root.startSaid = JSON.stringify({ Ok: { Started: { machine: "skiff" } } });
            root.listings = ["", holdOf("--host", "s-flagged-yes")];
            root.classed = Sessions.reopened({ id: "s-flagged-yes" }, "/tmp", "", null);
        },
        holds(spawned) {
            if (root.nodeAsks.length < 3)
                return false;
            Expect.expect("a yes whose hold has no plain id is listed once, and no window "
                + "joins it",
                root.nodeAsks.length === 3 && spawned.length === 0
                && Sessions.relisting.length === 0 && !Sessions.relistTimer.running,
                `${root.nodeAsks.join("; ")}\n${spawned.join("\n")}`);
            return true;
        }
    }, {
        // Nor does Go To join a hold a record names by no plain word,
        // and it says so to what asked.
        asks() {
            root.attached = [Sessions.attach("--host=x", null), Sessions.attach("h x", null)];
        },
        holds(spawned) {
            Expect.expect("Go To joins no hold whose id is no plain word, and says it didn't",
                spawned.length === 0 && Sessions.attaching["--host=x"] === undefined
                && root.attached.join() === "false,false",
                `${root.attached.join()}\n${spawned.join("\n")}`);
            return true;
        }
    }, {
        // A yes that names no hold is still a pi begun: the holds say
        // which it runs in, listed again where it isn't there yet.
        asks() {
            root.startSaid = JSON.stringify({ Ok: { Started: { machine: "skiff" } } });
            root.listings = ["", "", holdOf("h-yes", "s-yes")];
            root.classed = Sessions.reopened({ id: "s-yes" }, "/tmp", "", null);
        },
        holds(spawned) {
            if (spawned.length === 0)
                return root.looksOn();
            Expect.expect("a yes naming no hold begins no second pi, its window joining the "
                + "hold listed",
                root.nodeAsks.length === 4 && spawned.length === 1
                && spawned[0].endsWith(joins(root.classed, "h-yes")),
                `${root.nodeAsks.join("; ")}\n${spawned.join("\n")}`);
            return true;
        }
    }, {
        // A node that answers each listing twenty seconds on: the time
        // its listings take counts, ten ticks each, from the end of the
        // start's ask. The sixth ask, a listing asked 64 s into the wait
        // and answered 84 s into it, doesn't end it, since a hold begun
        // in between needn't be in it: the seventh, asked with the wait
        // over, does, where a wait counted a pace a listing would have
        // run to the 39th.
        asks() {
            root.silentStarts = true;
            root.slow = true;
            root.classed = Sessions.reopened({ id: "s-sluggish" }, "/tmp", "", null);
        },
        holds(spawned) {
            if (spawned.length === 0 && root.slowed.length > 0) {
                const answers = root.slowed[0];
                root.slowed = root.slowed.slice(1);
                root.passes(10);
                answers("");
                return false;
            }
            if (spawned.length === 0)
                return root.looksOn();
            root.silentStarts = false;
            root.slow = false;
            root.unanswered = [];
            Expect.expect("a late start behind a node slow to answer each listing waits "
                + "the time those listings took, not a pace for each",
                root.nodeAsks.length === 7 && spawned.length === 1
                && spawned[0].endsWith(ownHolder("s-sluggish"))
                && !Sessions.lateTimer.running,
                `${root.nodeAsks.length}: ${spawned.join("\n")}`);
            return true;
        }
    }, {
        // A node that takes each ask and answers none: each ask ends at
        // its patience's second look, its process with it. Each listing
        // after the start, unanswered too, is one more look within the
        // late start's wait, whose ticker counts the time it took. Its
        // wait is over at a listing with no answer, the sixth ask, which
        // says nothing of the holds, so they are listed once more, and
        // only once: the session is begun as where the node is down,
        // rather than left unbegun and unsaid.
        asks() {
            root.silent = true;
            root.lookedAt = [];
            root.hung = [];
            root.classed = Sessions.reopened({ id: "s-unanswered" }, "/tmp", "", null);
        },
        holds(spawned) {
            if (spawned.length === 0 && Sessions.nodeAsking.length === 0
                && Sessions.relisting.length > 0)
                return root.looksOn();
            if (spawned.length === 0) {
                if (root.nodeAsks.length > 0)
                    root.lookedAt = root.lookedAt.concat([
                        Sessions.askTimer.running ? root.nodeAsks.length : -1]);
                root.passes(7);
                Sessions.askTimer.triggered();
                return false;
            }
            root.silent = false;
            // Each ask answered after it was ended is heard by nobody.
            for (const late of root.unanswered)
                late(beganIn("h-too-late"));
            root.unanswered = [];
            Expect.expect("a node that never answers leaves it begun by a holder of its own "
                + "once its wait is over, each of its seven asks ended at its second look "
                + "and no sooner, its process with it, its patience's timer running, and "
                + "an answer after that begins nothing",
                root.lookedAt.join() === "1,1,2,2,3,3,4,4,5,5,6,6,7,7" && spawned.length === 1
                && spawned[0].endsWith(ownHolder("s-unanswered"))
                && Sessions.nodeAsking.length === 0 && root.nodeAsks.length === 7
                && root.hung.length === 7 && root.hung.every(ask => !ask.running)
                && Sessions.lateStarts.length === 0 && !Sessions.lateTimer.running
                && Niri.spawns.length - root.spawnedBefore === 1,
                `${root.lookedAt.join()}: ${root.nodeAsks.join("; ")}\n${spawned.join("\n")}`);
            return true;
        }
    }, {
        // A start the node took and hasn't answered, as one waiting for
        // room: its ask is ended, and the holds are listed again at the
        // walk's pace, so the hold it begins late is joined and no
        // holder of its own puts a second pi on its log. That pi was told
        // what the start carried, so it stays counted as told.
        asks() {
            root.silentStarts = true;
            root.listings = ["", "", "", holdOf("h-after", "s-late-start")];
            Sessions.carryingOn.told.push({ id: "s-late-start", at: Date.now() / 1000 });
            root.classed = Sessions.reopened({ id: "s-late-start" }, "/tmp", "carry on", null);
        },
        holds(spawned) {
            if (spawned.length === 0)
                return root.looksOn();
            root.silentStarts = false;
            Expect.expect("a start ended unanswered whose hold is listed later is joined, no "
                + "holder of its own begun, and the pi its node began stays counted as told",
                root.nodeAsks.length === 5 && spawned.length === 1
                && spawned[0].endsWith(joins(root.classed, "h-after"))
                && Sessions.lateStarts.length === 0 && !Sessions.lateTimer.running
                && Sessions.carryingOn.told.some(told => told.id === "s-late-start"),
                `${root.nodeAsks.join("; ")}\n${spawned.join("\n")}`);
            return true;
        }
    }, {
        // And where no hold of it is ever listed, by a node that answers
        // each listing at once, it is listed at the walk's pace for its
        // whole wait, 75 s by its ticker, which begins a pace behind: so
        // 39 times after the first, and begun by a holder of its own at
        // the listing that ends it, and no sooner. The mark its ask set,
        // put far back here, is set anew as that holder begins.
        asks() {
            root.silentStarts = true;
            root.classed = Sessions.reopened({ id: "s-never-begun" }, "/tmp", "", null);
            Sessions.begunAt = Object.assign(Object.create(null), Sessions.begunAt,
                { "s-never-begun": 1 });
        },
        holds(spawned) {
            if (spawned.length === 0)
                return root.looksOn();
            root.silentStarts = false;
            root.unanswered = [];
            Expect.expect("a start ended unanswered that no listing ever shows is begun by a "
                + "holder of its own only once its wait is over, each look a pace apart",
                root.nodeAsks.length === 42 && root.paced && spawned.length === 1
                && spawned[0].endsWith(ownHolder("s-never-begun"))
                && Sessions.begunAt["s-never-begun"] > 1
                && Sessions.lateStarts.length === 0 && !Sessions.lateTimer.running,
                `${root.nodeAsks.length} ${Sessions.begunAt["s-never-begun"]}: `
                + spawned.join("\n"));
            return true;
        }
    }, {
        // Two late starts, the second asked as the first's twentieth ask
        // is answered: one ticker counts each one's own wait, so the
        // first is begun at its time and the second 31 listings on, its
        // own wait whole. Their looks fall together here, the one way
        // this case runs them.
        asks() {
            root.silentStarts = true;
            root.second = false;
            root.firstAt = 0;
            root.classed = Sessions.reopened({ id: "s-elder" }, "/tmp", "", null);
        },
        holds(spawned) {
            if (!root.second && root.nodeAsks.length === 20) {
                root.second = true;
                Sessions.reopened({ id: "s-younger" }, "/tmp", "", null);
                return false;
            }
            if (spawned.length === 1 && root.firstAt === 0)
                root.firstAt = root.nodeAsks.length;
            if (spawned.length < 2)
                return root.looksOn();
            root.silentStarts = false;
            root.unanswered = [];
            Expect.expect("two late starts each wait their own 75 s by the one ticker",
                root.firstAt === 39 && root.nodeAsks.length === 70 && spawned.length === 2
                && spawned[0].endsWith(ownHolder("s-elder"))
                && spawned[1].endsWith(ownHolder("s-younger"))
                && Sessions.lateStarts.length === 0 && !Sessions.lateTimer.running,
                `${root.firstAt} ${root.nodeAsks.length}: ${spawned.join("\n")}`);
            return true;
        }
    }, {
        // Two late starts whose looks fall together, the first's listing
        // failing as it is asked at one of them: the second is listed at
        // that look all the same, and the first goes on once the ask it
        // left standing is ended.
        asks() {
            root.silentStarts = true;
            root.afterBreak = 0;
            root.classed = Sessions.reopened({ id: "s-thrown" }, "/tmp", "", null);
            Sessions.reopened({ id: "s-beside" }, "/tmp", "", null);
        },
        holds(spawned) {
            if (root.afterBreak === 0 && root.nodeAsks.length === 10) {
                root.breaks = 1;
                root.relistFires();
                root.afterBreak = root.nodeAsks.length;
                Expect.expect("a listing that fails as it's asked leaves the one due beside "
                    + "it still listed at that look",
                    root.afterBreak === 12 && root.breaks === 0,
                    `${root.afterBreak} ${root.breaks}: ${root.nodeAsks.slice(10).join("; ")}`);
                return false;
            }
            if (spawned.length < 2)
                return root.looksOn();
            root.silentStarts = false;
            root.unanswered = [];
            Expect.expect("and both are begun, the one that failed once its ask was ended",
                spawned.filter(one => one.endsWith(ownHolder("s-thrown"))).length === 1
                && spawned.filter(one => one.endsWith(ownHolder("s-beside"))).length === 1
                && Sessions.lateStarts.length === 0 && !Sessions.lateTimer.running,
                `${root.nodeAsks.length}: ${spawned.join("\n")}`);
            return true;
        }
    }, {
        // Go To has just asked a window to join its hold, which the node
        // hasn't named yet: a Reopen opens no second.
        asks() {
            root.attached = [Sessions.attach("h-a", null)];
            root.listings = [holdOf("h-a", "s-gone-to")];
            root.classed = Sessions.reopened({ id: "s-gone-to" }, "/tmp", "", null);
        },
        holds(spawned) {
            Expect.expect("a Reopen opens no window on a hold Go To joined moments ago",
                spawned.length === 1 && spawned[0].endsWith("harbour h-a")
                && !spawned[0].includes(root.classed) && root.attached[0] === true,
                `${root.attached[0]}\n${spawned.join("\n")}`);
            return true;
        }
    }, {
        // And Go To none on a hold a Reopen joined moments ago.
        asks() {
            root.listings = [holdOf("h-b", "s-rejoined")];
            root.classed = Sessions.reopened({ id: "s-rejoined" }, "/tmp", "", null);
        },
        holds(spawned) {
            const joined = Sessions.attach("h-b", null);
            const now = Niri.spawns.slice(root.spawnedBefore);
            Expect.expect("Go To opens no window on a hold a Reopen joined moments ago, and "
                + "answers that one joins it",
                now.length === 1 && now[0].endsWith(joins(root.classed, "h-b"))
                && joined === true, `${joined}\n${now.join("\n")}`);
            return spawned.length === 1;
        }
    }, {
        // A join asked for longer ago than its patience stands in no
        // window's way: one closed since is opened again.
        asks() {
            Sessions.attaching = Object.assign({}, Sessions.attaching,
                { "h-old": Date.now() - Sessions.attachPatience - 1 });
            root.listings = [holdOf("h-old", "s-old")];
            root.classed = Sessions.reopened({ id: "s-old" }, "/tmp", "", null);
        },
        holds(spawned) {
            Expect.expect("a Reopen joins a hold whose last join was asked longer ago than "
                + "its patience",
                spawned.length === 1 && spawned[0].endsWith(joins(root.classed, "h-old")),
                spawned.join("\n"));
            return true;
        }
    }, {
        // One that comes back with no window is begun through the node
        // too, and nothing is spawned for it.
        asks() {
            root.startSaid = beganIn("h-quiet");
            Sessions.reopenedHeld({ id: "s-quiet" }, "/tmp", "");
        },
        holds(spawned) {
            Expect.expect("one with no window is begun through the node, with nothing spawned",
                root.nodeAsks[1] === `${root.startAsked}pi --session s-quiet`
                && spawned.length === 0,
                `${root.nodeAsks.join("; ")}\n${spawned.join("\n")}`);
            return true;
        }
    }, {
        // And left to nobody where a hold resumes it already.
        asks() {
            root.listings = [holdOf("h-q", "s-kept")];
            Sessions.reopenedHeld({ id: "s-kept" }, "/tmp", "");
        },
        holds(spawned) {
            Expect.expect("one with no window that a hold resumes is begun by nobody",
                root.nodeAsks.length === 1 && spawned.length === 0,
                `${root.nodeAsks.join("; ")}\n${spawned.join("\n")}`);
            return true;
        }
    }, {
        // And by a holder of its own, detached, where the node began none.
        asks() {
            root.startSaid = "";
            Sessions.reopenedHeld({ id: "s-own" }, "/tmp", "");
        },
        holds(spawned) {
            Expect.expect("one with no window the node began none of is held detached, as before",
                spawned.length === 1 && !spawned[0].includes("/pi-sessions/kitty.sock")
                && spawned[0].includes('holds add --detached --folder "$1" -- pi --session s-own'),
                `${root.nodeAsks.join("; ")}\n${spawned.join("\n")}`);
            return true;
        }
    }, {
        // One its node begins (SessionReturns.js), at his press: its
        // holds are listed, no start is asked and no holder begun, it
        // waits to be told to carry on, and its window waits on its
        // record. Told again of a record that says the same, nothing
        // moves; once its record says the hold its node began it in, its
        // walk long gone on, it is placed by a walk of its own and told
        // nothing more, never joined by the place its first walk asked,
        // which that walk found with nothing of its own open (the boot's
        // machine test with the word off, 2026-12-11).
        asks() {
            root.entries = { "s-nodes": root.returns("s-nodes", { state: "waits", by: "node" }) };
            Sessions.reopenEntry = id => root.entries[id];
            root.classed = Sessions.reopened(root.entries["s-nodes"], "/tmp", Sessions.carryOn,
                null);
        },
        holds(spawned) {
            const waits = Sessions.carryingOn.pending.map(one => one.id);
            Sessions.carryingOn.pending = [];
            Expect.same("one its node begins is asked no start and begun by no holder, waits "
                + "to be told to carry on, and its window waits on its record",
                [root.nodeAsks, spawned, waits, Sessions.nodeBegins.map(each => each.one.id)],
                [["mycelium --realm harbour holds"], [], ["s-nodes"], ["s-nodes"]]);
            Sessions.nodeBegan();
            Expect.same("told again while its record says the same, it waits on",
                [root.nodeAsks.length, root.since().length,
                    Sessions.nodeBegins.map(each => each.one.id)], [1, 0, ["s-nodes"]]);
            root.entries = { "s-nodes": root.returns("s-nodes",
                { state: "asked", by: "node", hold: "h-node" }) };
            const later = root.placedLaterBy(() => Sessions.nodeBegan());
            Expect.same("once its record says the hold its node began it in, its walk gone "
                + "on, it is placed by a walk of its own, joined by no place its first walk "
                + "asked, and its node is asked nothing more",
                [later.map(one => [one.id, one.returning?.hold]), root.since(),
                    root.nodeAsks.length, Sessions.nodeBegins.length],
                [[["s-nodes", "h-node"]], [], 1, 0]);
            // Unhanded, that walk left it alone as begun moments ago, and no window came
            // (the boot's machine test with the word off, 2026-12-11).
            const mark = Sessions.begunAt["s-nodes"];
            Expect.expect("that walk is handed the mark its first walk set, so it may join",
                typeof mark === "number" && Sessions.handedBack["s-nodes"] === mark,
                JSON.stringify([mark, Sessions.handedBack["s-nodes"]]));
            return true;
        }
    }, {
        // One its node begins that comes to be listed by its hold alone,
        // as one running here in no window is once its presence stands:
        // placed the same way, by the hold it is listed by.
        asks() {
            root.entries = { "s-stood": root.returns("s-stood", { state: "waits", by: "node" }) };
            root.classed = Sessions.reopened(root.entries["s-stood"], "/tmp", "", null);
        },
        holds() {
            root.entries = { "s-stood": { id: "s-stood", held: "h-stood" } };
            const later = root.placedLaterBy(() => Sessions.nodeBegan());
            Expect.same("one listed by its hold alone once its node began it is placed by a "
                + "walk of its own, by that hold",
                [later.map(one => [one.id, one.held]), root.since(), root.nodeAsks.length],
                [[["s-stood", "h-stood"]], [], 1]);
            return true;
        }
    }, {
        // One whose record names its hold as its walk reaches it, its
        // node's list not yet saying that hold: its window joins it by
        // the place that walk asks, and no walk of its own is begun.
        asks() {
            root.entries = { "s-named": root.returns("s-named",
                { state: "asked", by: "node", hold: "h-named" }) };
            // Stood in for until its holds, since its node answers after this step.
            root.later = [];
            root.placing = Sessions.placedLater;
            Sessions.placedLater = one => {
                root.later = root.later.concat([one]);
            };
            root.classed = Sessions.reopened(root.entries["s-named"], "/tmp", "", null);
        },
        holds() {
            Sessions.placedLater = root.placing;
            const joined = root.since();
            Expect.expect("one named as its walk reaches it joins that hold by the place its "
                + "walk asked, with no walk of its own",
                joined.length === 1 && joined[0].endsWith(joins(root.classed, "h-named"))
                && root.later.length === 0 && Sessions.nodeBegins.length === 0,
                `${root.later.length}; ${root.nodeAsks.join("; ")}\n${joined.join("\n")}`);
            return true;
        }
    }, {
        // One its node comes to leave to the shell, as a start its node
        // gave up on is: it is begun then as any its node doesn't begin,
        // through the node's start, and its window joins what that began.
        asks() {
            root.entries = { "s-given": root.returns("s-given", { state: "waits", by: "node" }) };
            root.startSaid = beganIn("h-given");
            root.classed = Sessions.reopened(root.entries["s-given"], "/tmp", "", null);
        },
        holds(spawned) {
            Expect.same("while its node begins it, nothing is asked but its holds",
                [root.nodeAsks.length, spawned], [1, []]);
            root.entries = { "s-given": root.returns("s-given", { state: "failed", by: "shell" }) };
            Sessions.nodeBegan();
            const begun = root.since();
            Expect.expect("one its node leaves to the shell after all is begun through the "
                + "node then, its window joining what that began",
                begun.length === 1 && begun[0].endsWith(joins(root.classed, "h-given"))
                && root.nodeAsks.length === 3 && Sessions.nodeBegins.length === 0
                && root.nodeAsks[2] === `${root.startAsked}pi --session s-given`,
                `${root.nodeAsks.join("; ")}\n${begun.join("\n")}`);
            return true;
        }
    }, {
        // One its node comes to leave to his press alone, since it ran in
        // a fence: a boot's own walk, which tells none, begins it not;
        // and one listed no more is let go. Neither is asked of the node.
        asks() {
            root.entries = { "s-fenced": root.returns("s-fenced", { state: "waits", by: "node" }),
                "s-back": root.returns("s-back", { state: "waits", by: "node" }) };
            Sessions.reopened(Object.assign({ untold: true, quiet: true },
                root.entries["s-fenced"]), "/tmp", "", null);
            Sessions.reopened(Object.assign({ untold: true, quiet: true },
                root.entries["s-back"]), "/tmp", "", null);
        },
        holds(spawned) {
            if (Sessions.nodeBegins.length < 2)
                return false;
            root.entries = { "s-fenced": root.returns("s-fenced",
                { state: "failed", by: "press" }) };
            Sessions.nodeBegan();
            Expect.same("one left to his press alone is begun by no boot's walk, and one "
                + "listed no more is let go, neither asked of the node again",
                [root.nodeAsks.length, spawned, root.since(), Sessions.nodeBegins], [2, [], [], []]);
            return true;
        }
    }, {
        // One its node begins that had no window is left to it whole:
        // nothing is asked but its holds, and nothing waits on it here.
        asks() {
            Sessions.reopenedHeld(root.returns("s-windowless", { state: "waits", by: "node" }),
                "/tmp", "");
        },
        holds(spawned) {
            Expect.same("one its node begins that had no window is asked no start either",
                [root.nodeAsks, spawned, Sessions.nodeBegins],
                [["mycelium --realm harbour holds"], [], []]);
            return true;
        }
    }, {
        // His press on the row of one nothing here may begin: it is said,
        // by the name its row showed, and neither asked of the node nor
        // begun.
        asks() {
            root.unhostedSaid = [];
            Sessions.reopen(root.returns("s-odd", { state: "waits", by: "none" }), never);
        },
        holds(spawned) {
            Expect.same("a press on one nothing here may begin says so, and begins none",
                [root.unhostedSaid, root.nodeAsks, spawned], [["s-odd unbegun"], [], []]);
            return true;
        }
    }, {
        // Who brings one back is asked where it is begun, not only where
        // a walk gathers them: one that reaches the begin by another road
        // whose record says nothing here may begin it, or says a return
        // with no verdict the shell knows, is asked no start (#9897's
        // round: until then such a one was begun under the list's fence).
        // Its record is read as it is listed now: the second came as
        // the shell's to begin and its record says no verdict since.
        asks() {
            root.entries = { "s-sunk": root.returns("s-sunk", { state: "waits", by: "none" }),
                "s-bare": root.returns("s-bare", { state: "waits" }) };
            root.startSaid = beganIn("h-sunk");
            root.unhostedSaid = [];
            Sessions.reopened(root.entries["s-sunk"], "/tmp", "", null);
            Sessions.reopened(root.returns("s-bare", { state: "waits", by: "shell" }), "/tmp",
                "", null);
        },
        holds(spawned) {
            if (root.nodeAsks.length < 2)
                return false;
            Expect.same("one nothing here may begin, and one whose return says no verdict, "
                + "are asked no start where they are begun, no window joins either, "
                + "neither is left marked as begun, and the foot says each",
                [root.nodeAsks, spawned, root.since(),
                    ["s-sunk", "s-bare"].filter(id => Sessions.begunAt[id] !== undefined),
                    root.unhostedSaid],
                [["mycelium --realm harbour holds", "mycelium --realm harbour holds"], [], [],
                    [], ["s-sunk unbegun", "s-bare unbegun"]]);
            return true;
        }
    }, {
        // One only his press begins, reaching the begin in the boot's own
        // walk, which tells none: asked no start, and the foot is told
        // nothing. His press begins it, through the node, under the fence
        // its entry was started with, though the road that reached the
        // begin brought none, as a resume does (#9926's round).
        asks() {
            const pressed = { state: "waits", begins: "hand", ran: "fence", by: "press" };
            const fenced = id => Object.assign(root.returns(id, pressed),
                { env: { PI_SANDBOX: "fence" } });
            root.entries = { "s-walked": fenced("s-walked"), "s-pressed": fenced("s-pressed") };
            root.startSaid = beganIn("h-pressed");
            root.unhostedSaid = [];
            Sessions.reopened(Object.assign({ untold: true, quiet: true },
                root.entries["s-walked"]), "/tmp", "", null);
            root.classed = Sessions.reopened({ id: "s-pressed", env: null }, "/tmp", "", null);
        },
        holds() {
            if (root.nodeAsks.length < 3)
                return false;
            const begun = root.since();
            Expect.expect("one only his press begins is asked no start by a boot's own walk, "
                + "and is begun through the node at his press",
                root.nodeAsks.length === 3 && begun.length === 1
                && root.nodeAsks.filter(ask => ask.endsWith("pi --session s-walked")).length === 0
                && root.nodeAsks[2]
                    === `${root.startAsked}env PI_SANDBOX=fence pi --session s-pressed`
                && begun[0].endsWith(joins(root.classed, "h-pressed"))
                && root.unhostedSaid.length === 0,
                `${root.nodeAsks.join("; ")}\n${begun.join("\n")}\n${root.unhostedSaid}`);
            return true;
        }
    }, {
        // One whose row names a hold that resumes it, whoever began that
        // and whatever else its row says (Q6MSGA and KP0L6A, 2026-12-11):
        // asked no start, and its window joins that hold by the place its
        // walk asked, as one its node named does.
        asks() {
            root.entries = { "s-joined": root.returns("s-joined",
                { state: "failed", begins: "hand", hold: "h-hand", by: "hold" }) };
            root.later = [];
            root.placing = Sessions.placedLater;
            Sessions.placedLater = one => {
                root.later = root.later.concat([one]);
            };
            root.classed = Sessions.reopened(root.entries["s-joined"], "/tmp", "", null);
        },
        holds() {
            Sessions.placedLater = root.placing;
            const joined = root.since();
            Expect.expect("one whose row names a hold is asked no start and joins that hold",
                joined.length === 1 && joined[0].endsWith(joins(root.classed, "h-hand"))
                && root.nodeAsks.length === 1 && root.later.length === 0
                && Sessions.nodeBegins.length === 0,
                `${root.later.length}; ${root.nodeAsks.join("; ")}\n${joined.join("\n")}`);
            return true;
        }
    }]
    // What the agents daemon lists of each session to reopen, by its id, as
    // the steps above say it (Sessions.qml's reopenEntry).
    property var entries: ({})
    // An entry to reopen that says its return, as the daemon lays it.
    function returns(id, returning) {
        return { id, way: "boot", returning };
    }
    // Those handed to a walk of their own while `run` runs, the walk
    // itself stood in for (Sessions.qml's placedLater), and what a step
    // keeps of them for its holds.
    property var later: []
    property var placing: null
    function placedLaterBy(run) {
        const placing = Sessions.placedLater;
        const handed = [];
        Sessions.placedLater = one => handed.push(one);
        try {
            run();
        } finally {
            Sessions.placedLater = placing;
        }
        return handed;
    }
    // What was spawned since the step began, as it stands now.
    function since() {
        return Niri.spawns.slice(root.spawnedBefore);
    }
    // One look more for a step whose start goes unanswered: of the ask's
    // patience while an ask stands, else of the pace the holds are listed
    // again at. False, as a step not yet done says.
    // The relist's timer fires once, and a firing ends its run before its
    // handler is told. So a look made by hand stops it first: a handler
    // that starts it no more leaves it stopped, as the real firing would.
    function relistFires() {
        root.passes(1);
        Sessions.relistTimer.stop();
        Sessions.relistTimer.triggered();
    }
    // So many paces pass: the late starts' ticker ticks so often, while
    // any start waits. A look of an ask's patience is seven, the whole
    // paces its 15 s hold.
    function passes(paces) {
        for (let pace = 0; pace < paces && Sessions.lateTimer.running; pace += 1)
            Sessions.lateTimer.triggered();
    }
    function askLooks() {
        root.passes(7);
        Sessions.askTimer.triggered();
    }
    function looksOn() {
        if (root.nodeAsks.length > 90)
            Expect.fail(`a step asked the node ${root.nodeAsks.length} times and goes on`);
        else if (Sessions.nodeAsking.length > 0 && Sessions.askTimer.running)
            root.askLooks();
        else if (Sessions.relistTimer.running)
            root.relistFires();
        else
            Expect.fail("a step waits on a listing that no timer will make: "
                + root.nodeAsks.join("; "));
        return false;
    }
    function through() {
        const now = root.steps[root.step];
        if (now === undefined) {
            stage = "joining";
            return;
        }
        if (!root.stepped) {
            root.nodeAsks = [];
            root.nodeWords = [];
            root.listings = [];
            root.startSaid = "";
            root.spawnedBefore = Niri.spawns.length;
            now.asks();
            root.stepped = true;
        } else if (now.holds(Niri.spawns.slice(root.spawnedBefore))) {
            root.stepped = false;
            root.step += 1;
        }
    }

    // A session the node began after a boot, held in no window, as the
    // node tells of it.
    function begunHeld(id, address, held) {
        return { key: `session:${id}`, kind: "session", heard: Date.now(), id,
            state: "idle", standing: "running", here: true, machine: Sessions.machine,
            at: new Date().toISOString(), window: null, held, attach: null,
            presence: { session: id, addresses: [address] } };
    }
    // The walk meets one the node began, running here held in no window,
    // one the node says another start is landing, in no hold yet, and one
    // a hold's command still names though the one begun sits in it now,
    // its pi having moved on, which is asked of the node as any other.
    // Before them, one whose hold Go To asked a window to join moments
    // ago, which the walk leaves to that window.
    function joining() {
        Watch.tell(root.watch, { changed: [
            Object.assign(begunHeld("s-begun", "BEGUN", "hold-b"),
                { told: "0000000000000013" }),
            Object.assign(begunHeld("s-going", "GOING", "hold-g"),
                { told: "0000000000000014" }),
            Object.assign(begunHeld("s-homed", "HOMED", "hold-h"),
                { told: "0000000000000015" }),
            Object.assign(begunHeld("s-odd", "ODD", "--host=x"),
                { told: "0000000000000016" })] });
        stage = "joined";
    }
    property bool goingWalked: false
    property bool walkedThrough: false
    property bool lateJudged: false
    function joined() {
        if (!find("BEGUN") || !find("GOING"))
            return;
        // A walk of its own for the one Go To joined, which ends at once:
        // the walk sorts its list, and the three behind are judged by
        // the order they are asked in.
        if (!root.goingWalked) {
            root.goingWalked = true;
            Sessions.attach("hold-g", null);
            Sessions.reopenAll([{ id: "s-going", cwd: "/tmp", way: "carried" }],
                (one, cwd) => Expect.fail(`${one.id}'s ${cwd} gone`), kept({}), "");
            return;
        }
        if (!root.walkedThrough) {
            if (Sessions.reopening !== null)
                return;
            root.walkedThrough = true;
            root.nodeAsks = [];
            // None for s-late, before its start and six times after; then
            // the stale hold that still names s-moved, at every look from
            // there, since s-late's node is asked again once the walk has
            // gone on, before s-moved's look or after it.
            root.listings = Array(7).fill("").concat(Array(6).fill(holdOf("hold-b", "s-moved")));
            root.saidOf = { "s-late": nodeRefuses("s-late is being reopened on skiff already"),
                "s-moved": beganIn("h-moved") };
            root.spawnedBefore = Niri.spawns.length;
            Sessions.reopenAll([{ id: "s-begun", cwd: "/tmp", way: "carried" },
                { id: "s-late", cwd: "/tmp", way: "carried" },
                { id: "s-moved", cwd: "/tmp", way: "carried" }],
                (one, cwd) => Expect.fail(`${one.id}'s ${cwd} gone`), kept({}), "");
            return;
        }
        // niri opens the window that joins each one begun, beside Joel.
        const waiting = Sessions.reopening?.waiting;
        const drawn = { "s-begun": 72, "s-moved": 73 }[waiting?.id];
        if (drawn && waiting.classed && waiting.opened === null
            && Niri.spawns.some(spawn => spawn.includes(waiting.classed))) {
            const window = { id: drawn, pid: drawnBy(drawn, waiting.classed), workspace_id: 40,
                session: true, opened: waiting.classed,
                layout: { pos_in_scrolling_layout: [1, drawn - 71] } };
            Niri.windows = Object.assign({}, Niri.windows, { [drawn]: window });
            Niri.revision += 1;
            Niri.windowOpenedOrChanged(window);
        }
        // The hold of the start before s-late's is listed again at the
        // walk's pace, here on each look.
        if (Sessions.relistTimer.running)
            root.relistFires();
        if (root.nodeAsks.length < 8)
            return;
        if (!root.lateJudged) {
            root.lateJudged = true;
            Expect.expect("the walk waits for no window of one the node says stands in no hold, "
                + "and holds it begun no longer, so a later ask of it joins the walk",
                Sessions.reopening?.waiting?.id !== "s-late"
                && Sessions.reopening?.begun.includes("s-late") === false,
                JSON.stringify([Sessions.reopening?.waiting, Sessions.reopening?.begun]));
            // Its node, asked again from here for as long as it says s-late is being
            // begun, now says it stands, in no hold listed: the asking ends there.
            root.saidOf = Object.assign({}, root.saidOf, { "s-late":
                nodeRefuses("s-late is still live on skiff, so it isn't reopened") });
        }
        if (Sessions.reopening !== null || Sessions.relisting.length > 0)
            return;
        // The sessions' own windows: s-held's kept viewer, of a stage
        // before, opens once none asked for is opening, and isn't judged.
        const spawned = Niri.spawns.slice(root.spawnedBefore)
            .filter(spawn => spawn.includes("/pi-sessions/kitty.sock pi-session.")
                && !spawn.endsWith("harbour hold-g"));
        Expect.expect("the walk opens no second window on a hold Go To joined moments ago",
            Niri.spawns.filter(spawn => spawn.endsWith("harbour hold-g")).length === 1,
            Niri.spawns.filter(spawn => spawn.endsWith("harbour hold-g")).join("\n"));
        Expect.expect("one running here held in no window has a window opened that joins it",
            spawned.length === 2
            && spawned[0].endsWith('exec mycelium --realm "$0" attach "$1" harbour hold-b'),
            spawned.join("\n"));
        const listing = "mycelium --realm harbour holds";
        // s-late's second ask and s-moved's own, in whichever order the walk's pace and
        // the look's left them.
        const late = [listing, `${root.startAsked}pi --session s-late`, listing];
        const moved = [listing, `${root.startAsked}pi --session s-moved`];
        const first = [listing, `${root.startAsked}pi --session s-late`]
            .concat(Array(6).fill(listing));
        Expect.expect("and the node is asked for those that don't run: one being reopened is "
            + "listed again a few times and then asked again until its node says it stands, "
            + "and one a stale hold names is begun, its window joining",
            [first.concat(late, moved).join("; "), first.concat(moved, late).join("; ")]
                .includes(root.nodeAsks.join("; "))
            && spawned[1].endsWith('exec mycelium --realm "$0" attach "$1" harbour h-moved'),
            `${root.nodeAsks.join("; ")}\n${spawned.join("\n")}`);
        stage = "ordered";
    }
    // Four with no kept place, each standing already by the node's word,
    // so the walk asks of each in turn and waits on no window: in the
    // order listed, which a sort of equals alone doesn't keep.
    property bool orderedAsked: false
    function ordered() {
        const listed = ["s-first", "s-second-up", "s-third-up", "s-fourth"];
        if (!root.orderedAsked) {
            root.orderedAsked = true;
            root.nodeAsks = [];
            root.listings = [];
            const said = {};
            for (const id of listed)
                said[id] = nodeRefuses(`${id} is still live on skiff, so it isn't reopened`);
            root.saidOf = said;
            Sessions.reopenAll(listed.map(id => ({ id, cwd: "/tmp", way: "carried" })),
                (one, cwd) => Expect.fail(`${one.id}'s ${cwd} gone`), kept({}), "");
            return;
        }
        const started = root.nodeAsks.filter(ask => ask.includes(" start "))
            .map(ask => ask.slice(ask.lastIndexOf(" ") + 1));
        if (started.length < listed.length || Sessions.reopening !== null)
            return;
        Expect.expect("those no kept place tells apart are walked in the order listed",
            started.join() === listed.join(), started.join());
        stage = "homed";
    }
    // One running here held in no window that comes back with none, as a
    // hand-over asking for no window does, has none opened to join its
    // hold, and is begun by nobody: the walk leaves it as it runs. Judged
    // as the case ends (tardy), since a start of it would be asked of the
    // node turns after the walk had ended.
    property bool homedWalked: false
    property int homedFrom: 0
    function homed() {
        if (!find("HOMED") || !find("ODD"))
            return;
        if (!root.homedWalked) {
            root.homedWalked = true;
            root.homedFrom = Niri.spawns.length;
            // Go To on one whose record names a hold by no plain word
            // says it can't open it, rather than answer a press that
            // did nothing.
            const went = Sessions.goTo(find("ODD"));
            Expect.expect("Go To on one whose hold has no plain id opens nothing and says "
                + "so", went === false && root.unopenedSaid.join() === "ODD"
                && Niri.spawns.length === root.homedFrom,
                `${went} ${root.unopenedSaid.join()}\n${Niri.spawns.slice(root.homedFrom)}`);
            Sessions.reopenAll([{ id: "s-homed", cwd: "/tmp", way: "carried", windowless: true }],
                (one, cwd) => Expect.fail(`${one.id}'s ${cwd} gone`), kept({}), "");
            return;
        }
        if (Sessions.reopening === null)
            stage = "tardy";
    }
    function homedJudged() {
        const joined = Niri.spawns.slice(root.homedFrom)
            .filter(spawn => spawn.endsWith("harbour hold-h"));
        const asked = root.askedEver.filter(ask => ask.endsWith("--session s-homed"));
        Expect.expect("one held in no window that comes back with none has none opened on "
            + "its hold, and no start of it is asked of the node",
            joined.length === 0 && asked.length === 0,
            `${asked.join("; ")}\n${joined.join("\n")}`);
    }
    // The node answers only after the walk's patience gave up on the
    // window: that it stands, in no hold listed. No window can come to
    // end the wait, so the walk lets it go and ends.
    property bool tardyAsked: false
    function tardy() {
        if (!root.tardyAsked) {
            root.tardyAsked = true;
            root.nodeAsks = [];
            root.listings = [];
            root.silent = true;
            root.saidOf = { "s-tardy":
                nodeRefuses("s-tardy is still live on skiff, so it isn't reopened") };
            Sessions.reopenAll([{ id: "s-tardy", cwd: "/tmp", way: "carried" }],
                (one, cwd) => Expect.fail(`${one.id}'s ${cwd} gone`), kept({}), "");
            return;
        }
        if (root.silent) {
            if (Sessions.reopening?.waiting?.id !== "s-tardy" || root.nodeAsks.length === 0)
                return;
            Sessions.patienceTimer.triggered();
            Expect.expect("a wait the walk's patience gave up on is late",
                Sessions.reopening?.late.map(one => one.id).join() === "s-tardy",
                JSON.stringify(Sessions.reopening?.late));
            // The ask of the holds ends unanswered; the rest is answered.
            root.silent = false;
            Sessions.askTimer.triggered();
            Sessions.askTimer.triggered();
            return;
        }
        if (root.nodeAsks.length < 3 || Sessions.reopening !== null)
            return;
        homedJudged();
        Expect.expect("the walk ends once the node says no window comes for one given up on",
            root.nodeAsks.length === 3, root.nodeAsks.join("; "));
        stage = "pressed";
    }
    // His press reaches those the node began after a boot, held here in no
    // window: each is joined in a window and told to carry on through its
    // inbox, as his press tells one it begins, while one a boot's own walk
    // brings is joined in a window classed as spawned and told nothing
    // (KP0L6A, 2026-12-11). Each had a window as the boot ended, kept as
    // unplaced, so it comes back in one.
    property bool pressedTold: false
    property bool pressedWalked: false
    property bool pressedBegun: false
    property int pressedFrom: 0
    function pressed() {
        if (!root.pressedTold) {
            root.pressedTold = true;
            Watch.tell(root.watch, { changed: [
                Object.assign(begunHeld("s-press", "PRESS", "hold-p"),
                    { told: "0000000000000021" }),
                Object.assign(begunHeld("s-rest", "REST", "hold-r"),
                    { told: "0000000000000022" })] });
            return;
        }
        if (!find("PRESS") || !find("REST"))
            return;
        if (!root.pressedWalked) {
            root.pressedWalked = true;
            root.pressedFrom = Niri.spawns.length;
            root.steers = [];
            Sessions.reopenAll([{ id: "s-press", cwd: "/tmp", way: "boot" },
                { id: "s-rest", cwd: "/tmp", way: "boot", quiet: true, focused: false,
                    untold: true }],
                (one, cwd) => Expect.fail(`${one.id}'s ${cwd} gone`),
                kept({ "s-press": { unplaced: true }, "s-rest": { unplaced: true } }),
                Sessions.carryOn);
            return;
        }
        // niri opens the window that joins each, beside Joel.
        const waiting = Sessions.reopening?.waiting;
        const drawn = { "s-press": 76, "s-rest": 77 }[waiting?.id];
        if (drawn && waiting.classed && waiting.opened === null
            && Niri.spawns.some(spawn => spawn.includes(waiting.classed))) {
            const window = { id: drawn, pid: drawnBy(drawn, waiting.classed), workspace_id: 40,
                session: true, opened: waiting.classed,
                layout: { pos_in_scrolling_layout: [1, drawn - 71] } };
            Niri.windows = Object.assign({}, Niri.windows, { [drawn]: window });
            Niri.revision += 1;
            Niri.windowOpenedOrChanged(window);
        }
        // The walk begins once the screens are looked at, and what it
        // tells may wait its turn on the uplink, so it's judged once it
        // has begun and ended with none left to tell.
        root.pressedBegun = root.pressedBegun || Sessions.reopening !== null;
        if (!root.pressedBegun || Sessions.reopening !== null
            || Sessions.carryingOn.pending.length > 0)
            return;
        const classed = spawn => ["pi-spawned", "pi-session"]
            .filter(kind => spawn.includes(` ${kind}.`)).join();
        const joins = hold => Niri.spawns.slice(root.pressedFrom)
            .filter(spawn => spawn.endsWith(`harbour ${hold}`)).map(classed);
        // Every steer since the press, so one to the other in any shape is seen.
        const carried = root.steers.map(one => [one.address, one.steer?.text, one.steer?.from,
            one.steer?.id ?? null]);
        Expect.expect("his press joins one the node holds in no window and tells it to carry on, "
            + "and one a boot's own walk brings is joined unfocused and told nothing",
            JSON.stringify([joins("hold-p"), joins("hold-r"), carried,
                piFor("s-press").length + piFor("s-rest").length])
            === JSON.stringify([["pi-session"], ["pi-spawned"],
                [["PRESS", Sessions.carryOnSteered, "machine", null]], 0]),
            `${JSON.stringify([joins("hold-p"), joins("hold-r"), carried])}\n`
            + Niri.spawns.slice(root.pressedFrom).join("\n"));
        // It never stopped, and the press gave it a window: what it is told,
        // and what one the press begins is told as its first prompt, name
        // no restart and no reopening, by any spelling of either.
        const told = [String(carried[0]?.[1] ?? ""), Sessions.carryOn];
        Expect.expect("and what it tells that one, as what it tells one it begins, says "
            + "nothing of a restart or a reopening, as it never stopped and no restart need "
            + "have listed it",
            told.every(line => line.includes("Reopen Them All") && !/restart|reopen/i.test(
                line.replace("Reopen Them All", ""))), told.join("\n"));
        stage = "ostioled";
    }
    // His press where an Ostiole is installed opens no window on any it
    // reaches (Joel, 2026-12-14: "i want launcher integrations to bring
    // things up in ostiole instead of a new pi window"), each of which had
    // one as the boot ended: one that runs here held is joined by none, one
    // parked in its holder is woken with no place asked for it, one that
    // doesn't run is begun through the node held, one pi's host serves has
    // no viewer opened and one another machine holds is joined by none.
    // One parked that no holder keeps this boot, which the node can't
    // wake, is begun through the node held as well, where it left off.
    // The one held here, each it wakes and each it begins are still told
    // to carry on, now or at its turn; the one pi's host serves and the
    // one another machine holds are told nothing by it. One ostiole is
    // opened for them all, as his press on its row opens one: in a
    // terminal of its own, which a later Go To can tell and turn. A place
    // kept as one went to sleep is marked unasked, so no viewer opens as it
    // wakes, and one asleep in pi's host, which only a view wakes, is left
    // asleep and asked nothing.
    property bool ostioleTold: false
    property bool ostioleWalked: false
    property bool ostioleBegun: false
    property int ostioleFrom: 0
    readonly property var ostioleWords: ["portal", "--hold", "--wait"]
    // What the node says of a wake of one no holder keeps, as mycelium's
    // steer_here words it, which Sessions knows it by (its `unheld`).
    readonly property string unkeptSaid: `UNKEPT ${Sessions.unheld}`
    function ostioled() {
        if (!root.ostioleTold) {
            root.ostioleTold = true;
            const unkept = Object.assign(napping("s-unkept", "UNKEPT"), { held: null });
            unkept.presence.fence = "none";
            const hush = napping("s-hush", "HUSH");
            hush.presence.hosted = { host: "harbour-background", conversation: "s-hush" };
            // The words its viewer would run, so a wake that views it is seen to ask.
            hush.attach = viewing("s-hush");
            Watch.tell(root.watch, { changed: [
                Object.assign(unkept, { told: "0000000000000034" }),
                Object.assign(hush, { told: "0000000000000035" }),
                Object.assign(napping("s-bare", "BARE"), { told: "0000000000000036" }),
                Object.assign(begunHeld("s-reach", "REACH", "hold-o"),
                    { told: "0000000000000031" }),
                Object.assign(napping("s-doze", "DOZE"), { told: "0000000000000032" }),
                Object.assign(hosted("s-served", "SERVED"), { told: "0000000000000033" })] });
            return;
        }
        if (!find("REACH") || !Sessions.parkedAs("DOZE") || !find("SERVED")
            || !Sessions.parkedAs("UNKEPT") || !Sessions.parkedAs("HUSH")
            || !Sessions.parkedAs("BARE"))
            return;
        if (!root.ostioleWalked) {
            root.ostioleWalked = true;
            root.ostioleFrom = Niri.spawns.length;
            root.steers = [];
            root.nodeAsks = [];
            root.listings = [];
            root.saidOf = { "s-lost": beganIn("h-lost"), "s-unkept": beganIn("h-unkept") };
            Sessions.portalWords = root.ostioleWords;
            // A place kept as each went to sleep, asked for as a press before left
            // it; the third sleeper, s-bare, went to sleep with none kept.
            const slept = { workspace: 41, column: 2, at: Date.now(), slept: true,
                asleep: true, asked: true };
            Sessions.keepPlaces(Object.assign({}, Sessions.keptPlaces,
                { "s-doze": slept, "s-unkept": slept }));
            Sessions.reopenThemAll([{ id: "s-reach", cwd: "/tmp", way: "boot" },
                { id: "s-doze", cwd: "/tmp", way: "boot" },
                { id: "s-hush", cwd: "/tmp", way: "boot" },
                { id: "s-unkept", cwd: "/tmp", way: "boot" },
                { id: "s-bare", cwd: "/tmp", way: "boot" },
                { id: "s-lost", cwd: "/tmp", way: "boot" },
                Object.assign(waitingEntry("s-served"), { cwd: "/tmp" }),
                { id: "s-far", address: "FAR", cwd: "", way: "boot", machine: "lighthouse",
                    attach: ["ssh", "-t", "lighthouse", "mycelium", "attach", "s-far"] }],
                undefined, kept({ "s-reach": { unplaced: true }, "s-doze": keptOn(2),
                    "s-unkept": keptOn(2), "s-lost": keptOn(2), "s-served": keptOn(3),
                    "s-hush": keptOn(3), "s-bare": keptOn(3) }));
            return;
        }
        // niri opens any window the walk asks its kitty for, as it would,
        // so a walk that asks for one goes on and is judged by its asking
        // rather than by waiting out its patience.
        const waiting = Sessions.reopening?.waiting;
        const drawn = { "s-reach": 181, "s-doze": 182, "s-lost": 183, "s-served": 184,
            "s-far": 185, "s-unkept": 186, "s-hush": 187, "s-bare": 188 }[waiting?.id];
        if (drawn && waiting.classed && waiting.opened === null && !Niri.windows[drawn]
            && Niri.spawns.some(spawn => spawn.includes(waiting.classed))) {
            const window = { id: drawn, pid: drawnBy(drawn, waiting.classed), workspace_id: 40,
                session: true, opened: waiting.classed,
                layout: { pos_in_scrolling_layout: [1, drawn - 171] } };
            Niri.windows = Object.assign({}, Niri.windows, { [drawn]: window });
            Niri.revision += 1;
            Niri.windowOpenedOrChanged(window);
        }
        root.ostioleBegun = root.ostioleBegun || Sessions.reopening !== null;
        if (!root.ostioleBegun || Sessions.reopening !== null)
            return;
        const since = Niri.spawns.slice(root.ostioleFrom);
        // The one no holder keeps is begun once its session file is read,
        // which no walk waits for: it's judged once it is begun either
        // way, or told words as its wake, which begin nothing.
        const unkeptBegun = ask => ask.startsWith(`${root.startAsked}pi --session s-unkept`);
        const unkeptAsked = root.steers.filter(one => one.address === "UNKEPT")
            .map(one => one.steer?.text ?? one.steer?.act);
        if (!root.nodeAsks.some(unkeptBegun) && unkeptAsked.every(asked => asked === "wake")
            && !since.some(spawn => spawn.includes("--session s-unkept")))
            return;
        Expect.same("the one parked that no hold keeps is asked its wake alone, never told to "
            + "carry on as its wake, which the node would take as put and wake nothing by",
            unkeptAsked, ["wake"]);
        // Any window the sessions' kitty is asked for: a pi's, a join's or
        // a viewer's, each of which is spawned by its socket.
        Expect.same("his press with an Ostiole installed asks the sessions' kitty for no "
            + "window, of one held here, parked, to begin, hosted or elsewhere",
            since.filter(spawn => spawn.includes("/pi-sessions/kitty.sock")), []);
        Expect.same("and opens one ostiole for them all, in a terminal of its own, by the "
            + "words its entry runs",
            since.filter(spawn => spawn.includes(root.ostioleWords.join(" "))),
            [["kitty"].concat(root.ostioleWords).join(" ")]);
        const begins = id => root.nodeAsks
            .filter(ask => ask.startsWith(`${root.startAsked}pi --session ${id}`)).length;
        Expect.same("the one that doesn't run and the one parked that no holder keeps are "
            + "each begun through the node, once, and none that runs, sleeps in its holder "
            + "or its host, or is served is begun at all",
            ["s-lost", "s-unkept", "s-reach", "s-doze", "s-served", "s-far", "s-hush", "s-bare"]
                .map(begins)
                .concat([since.filter(spawn => spawn.includes(" pi --session ")).length]),
            [1, 1, 0, 0, 0, 0, 0, 0, 0]);
        // Told at once while the uplink has room, else at its turn, which
        // this case doesn't wait out.
        const waits = Sessions.carryingOn.pending.map(one => one.id);
        Sessions.carryingOn.pending = [];
        const steered = address => root.steers.filter(one => one.address === address)
            .map(one => one.steer?.text ?? one.steer?.act);
        const toldNow = said => said.includes(Sessions.carryOnSteered);
        Expect.same("the one held here in no window is told to carry on, now or at its turn, "
            + "though no window joins it",
            toldNow(steered("REACH")) || waits.includes("s-reach"), true);
        Expect.same("the one parked here is woken, by the carry-on or by a wake with the "
            + "carry-on at its turn, and no place is asked for its window",
            [toldNow(steered("DOZE")) || (steered("DOZE").includes("wake")
                && waits.includes("s-doze")), Sessions.keptPlaces["s-doze"]?.asked === true],
            [true, false]);
        Expect.same("a place kept as one went to sleep is marked unasked by his press, of the "
            + "one woken by its carry-on and of the one asked its wake alone, so no viewer "
            + "opens as either wakes",
            ["s-doze", "s-unkept"].map(id => Sessions.keptPlaces[id]?.asked), [false, false]);
        // With none kept as it slept, a place made for it at his press would
        // be marked asked, and its window would open as it woke.
        Expect.same("the one parked with no place kept as it slept is woken, and his press "
            + "keeps no place for a window of it",
            [toldNow(steered("BARE")) || (steered("BARE").includes("wake")
                && waits.includes("s-bare")), Sessions.keptPlaces["s-bare"] === undefined],
            [true, true]);
        // Begun through the node it is told nothing, so only its turn tells it.
        Expect.same("the one parked that no hold keeps waits to be told to carry on at its "
            + "turn, since the start its wake's refusal begins tells it nothing",
            waits.includes("s-unkept"), true);
        // A wake by viewing steers nothing, so its steers alone would read
        // empty were it viewed: left asleep, it isn't queued to be told either.
        Expect.same("the one asleep in pi's host, which only a view wakes, is left asleep: "
            + "asked nothing, and not queued to be told as one woken is",
            [steered("HUSH"), waits.includes("s-hush")], [[], false]);
        Expect.same("the one begun is told as it begins or at its turn",
            root.nodeAsks.some(ask => ask.endsWith(`pi --session s-lost -- ${Sessions.carryOn}`))
                || waits.includes("s-lost"), true);
        console.log("a hosted viewer reopens where it was, and a pi is begun through the node, in "
            + `${Math.round((Date.now() - root.begunAt) / 1000)} s`);
        Qt.exit(0);
    }
    // Each steer the node was asked.
    property var steers: []
    // Each press Sessions said it couldn't answer, as who and why, in order.
    property var unhostedSaid: []
    // Each session Go To said it couldn't open, by its address.
    property var unopenedSaid: []
    // Each session Sessions said Joel was at, in order.
    property var visits: []
    Connections {
        target: Sessions
        function onVisited(address) {
            root.visits = root.visits.concat([address]);
        }
        function onUnhosted(session, why) {
            root.unhostedSaid = root.unhostedSaid.concat([`${session.address} ${why}`]);
        }
        function onUnopened(session) {
            root.unopenedSaid = root.unopenedSaid.concat([session.address]);
        }
    }

    // Every step waits on niri's stand-in, the node or a timer of Sessions'
    // own, so each is looked at often rather than heard.
    Timer {
        running: true
        repeat: true
        interval: 100
        onTriggered: root.check()
    }

    // The shell's watch of sessions, as it asked the node, so it can be
    // told more.
    property var watch: null

    // A stand-in for the machine's node, over the daemon interface, holding
    // the one session its host serves at first.
    SocketServer {
        active: true
        path: `${Quickshell.env("XDG_RUNTIME_DIR")}/mycelium/harbour.sock`
        handler: Socket {
            id: asked
            parser: SplitParser {
                onRead: line => {
                    const ask = JSON.parse(line);
                    let answer = { id: ask.id, version: 1, domain: "node", state: "running" };
                    if (ask.ask === "watch" && ask.kind === "session") {
                        root.watch = { id: ask.id, socket: asked };
                        answer = { id: ask.id, records: [root.hosted("s-viewed", "VIEWED")] };
                    } else if (ask.ask === "watch") {
                        answer = { id: ask.id, records: [] };
                    } else if (ask.ask === "steer") {
                        root.steers = root.steers.concat([ask]);
                        answer = ask.address === "UNKEPT" && ask.steer?.act === "wake"
                            ? { id: ask.id, error: { message: root.unkeptSaid } }
                            : { id: ask.id, steered: { machine: Sessions.machine } };
                    }
                    asked.write(`${JSON.stringify(answer)}\n`);
                    asked.flush();
                }
            }
        }
    }

    // Long enough for each walk to be done before the next begins, and
    // short of the check's own 180 s timeout, so a stage that never ends
    // says which it is rather than the check ending with no word. The
    // named stages run after the led ones' walks, so it's longer than one
    // set of walks needs.
    Timer {
        running: true
        interval: 170000
        onTriggered: Expect.fail(`still at ${root.stage}, the walk holding `
            + JSON.stringify((Sessions.reopening?.queue ?? []).map(next => next.one?.id))
            + ` and waiting on ${Sessions.reopening?.waiting?.id ?? "none"}, held starts `
            + `${JSON.stringify(Sessions.begunAt)}: ${JSON.stringify(Niri.acts)} `
            + JSON.stringify(Sessions.keptPlaces))
    }
}
